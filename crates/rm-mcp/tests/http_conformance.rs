//! Streamable-HTTP MCP conformance test: spawn the real
//! `rustmotion-mcp` binary with `--http` on an ephemeral
//! loopback port and drive it with raw HTTP over `TcpStream`
//! (no new dependencies) — health probe, bearer auth, session
//! lifecycle + isolation, tools, scope escape, and the HTTP
//! error surface (401/404/405/413/415), plus fail-closed
//! startup (no token, non-loopback bind).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

const TOKEN: &str = "http-conformance-test-token";
const TOKEN_ENV: &str = "RM_MCP_HTTP_TEST_TOKEN";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

struct Server {
    child: Child,
    addr: SocketAddr,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Spawn with a freshly picked ephemeral port; retry a few
/// times in case the port is taken between probe and bind.
fn spawn_server(root: &Path, audit: &Path) -> Server {
    for attempt in 0..5 {
        let probe = TcpListener::bind("127.0.0.1:0").expect("probe port");
        let addr = probe.local_addr().expect("probe addr");
        drop(probe);
        let mut child = Command::new(env!("CARGO_BIN_EXE_rustmotion-mcp"))
            .arg("--http")
            .arg(addr.to_string())
            .arg("--token-env")
            .arg(TOKEN_ENV)
            .env(TOKEN_ENV, TOKEN)
            .arg("--workspace-root")
            .arg(root)
            .arg("--audit-log")
            .arg(audit)
            .arg("--force-fallback-adapter")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn rustmotion-mcp --http");
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                assert!(attempt < 4, "server exited early: {status}");
                break; // port race; retry with a new port
            }
            if let Ok((200, _, _)) = try_http(addr, "GET /healthz HTTP/1.1\r\nHost: x\r\n\r\n") {
                return Server { child, addr };
            }
            assert!(Instant::now() < deadline, "server did not become healthy");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    unreachable!("spawn retries exhausted")
}

type Response = (u16, Vec<(String, String)>, String);

fn try_http(addr: SocketAddr, raw: &str) -> std::io::Result<Response> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    stream.set_write_timeout(Some(Duration::from_secs(15)))?;
    stream.write_all(raw.as_bytes())?;
    let mut text = String::new();
    stream.read_to_string(&mut text)?;
    let (head, body) = text
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("malformed HTTP response: {text:?}"));
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("bad status line {status_line:?}"));
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    Ok((status, headers, body.to_string()))
}

fn http(addr: SocketAddr, raw: &str) -> Response {
    try_http(addr, raw).expect("HTTP request")
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// POST a JSON-RPC message to /mcp. `token: None` sends no
/// Authorization header at all.
fn post_mcp(
    addr: SocketAddr,
    token: Option<&str>,
    session: Option<&str>,
    body: &Value,
) -> Response {
    post_raw(addr, token, session, "application/json", &body.to_string())
}

fn post_raw(
    addr: SocketAddr,
    token: Option<&str>,
    session: Option<&str>,
    content_type: &str,
    body: &str,
) -> Response {
    let mut raw = format!(
        "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nContent-Type: {content_type}\r\n\
         Accept: application/json, text/event-stream\r\nContent-Length: {}\r\n",
        body.len()
    );
    if let Some(token) = token {
        raw.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if let Some(session) = session {
        raw.push_str(&format!("Mcp-Session-Id: {session}\r\n"));
    }
    raw.push_str("\r\n");
    raw.push_str(body);
    http(addr, &raw)
}

fn initialize(addr: SocketAddr) -> (String, Value) {
    let (status, headers, body) = post_mcp(
        addr,
        Some(TOKEN),
        None,
        &json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "http-conformance", "version": "0"}
            }
        }),
    );
    assert_eq!(status, 200, "initialize body: {body}");
    let session = header(&headers, "mcp-session-id")
        .expect("Mcp-Session-Id header")
        .to_string();
    assert!(!session.is_empty());
    let message: Value = serde_json::from_str(&body).expect("initialize JSON");
    assert_eq!(message["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(message["result"]["serverInfo"]["name"], "rustmotion-studio");
    // notifications/initialized -> 202, empty body.
    let (status, _, body) = post_mcp(
        addr,
        Some(TOKEN),
        Some(&session),
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    );
    assert_eq!(status, 202, "notification body: {body}");
    assert!(body.is_empty(), "202 must have no body: {body:?}");
    (session, message)
}

fn request(addr: SocketAddr, session: &str, id: u64, method: &str, params: Value) -> Value {
    let (status, _, body) = post_mcp(
        addr,
        Some(TOKEN),
        Some(session),
        &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
    );
    assert_eq!(status, 200, "{method} body: {body}");
    let message: Value = serde_json::from_str(&body).expect("response JSON");
    // Notifications drained before the response arrive as a
    // JSON array with the response last; normalize to it.
    let message = match &message {
        Value::Array(messages) => messages.last().cloned().expect("non-empty array"),
        single => single.clone(),
    };
    assert_eq!(message["id"], id, "{method} response id");
    message
}

fn tool(addr: SocketAddr, session: &str, id: u64, name: &str, arguments: Value) -> Value {
    request(
        addr,
        session,
        id,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    )["result"]
        .clone()
}

#[test]
fn http_mcp_full_session() {
    let root = repo_root();
    let work = root.join("target/mcp-http-conformance");
    std::fs::create_dir_all(&work).expect("work dir");
    let audit = work.join("audit.jsonl");
    let _ = std::fs::remove_file(&audit);
    let server = spawn_server(&root, &audit);
    let addr = server.addr;

    // Health probe: auth-free, liveness only.
    let (status, headers, body) = http(addr, "GET /healthz HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status, 200);
    assert_eq!(header(&headers, "content-type"), Some("application/json"));
    let health: Value = serde_json::from_str(&body).expect("health JSON");
    assert_eq!(health, json!({"status": "ok"}));

    // Unknown path 404; wrong method on /healthz and /mcp 405.
    let (status, _, _) = http(addr, "GET /nope HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status, 404);
    let (status, headers, _) = http(
        addr,
        "POST /healthz HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\n\r\n",
    );
    assert_eq!(status, 405);
    assert_eq!(header(&headers, "allow"), Some("GET"));
    let (status, headers, _) = http(
        addr,
        &format!("GET /mcp HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {TOKEN}\r\n\r\n"),
    );
    assert_eq!(status, 405, "no SSE stream: GET /mcp is 405");
    assert_eq!(header(&headers, "allow"), Some("POST, DELETE"));

    // Auth: missing and wrong tokens are 401, with challenge.
    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2025-06-18", "capabilities": {}}
    });
    for token in [None, Some("wrong-token-that-is-long-enough")] {
        let (status, headers, _) = post_mcp(addr, token, None, &init);
        assert_eq!(status, 401, "token {token:?}");
        assert_eq!(header(&headers, "www-authenticate"), Some("Bearer"));
        assert!(header(&headers, "mcp-session-id").is_none());
    }

    // Non-initialize without a session is refused, not served.
    let (status, _, _) = post_mcp(
        addr,
        Some(TOKEN),
        None,
        &json!({"jsonrpc": "2.0", "id": 9, "method": "tools/list", "params": {}}),
    );
    assert_eq!(status, 400);

    // Initialize creates an isolated session.
    let (session_a, _) = initialize(addr);

    // Unknown session id is 404 (spec: terminated/unknown).
    let (status, _, _) = post_mcp(
        addr,
        Some(TOKEN),
        Some("00000000000000000000000000000000"),
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    );
    assert_eq!(status, 404);

    // Tool catalog over HTTP.
    let response = request(addr, &session_a, 2, "tools/list", json!({}));
    let tools = response["result"]["tools"].as_array().expect("tools");
    assert!(tools.len() >= 28, "tool catalog: {}", tools.len());
    assert!(tools.iter().any(|t| t["name"] == "project_open"));

    // examples_list + project_open against the repo root.
    let result = tool(addr, &session_a, 3, "examples_list", json!({}));
    assert_eq!(result["isError"], false, "{result}");
    let examples = result["structuredContent"]["examples"]
        .as_array()
        .expect("examples");
    assert!(
        examples.iter().any(|e| e["name"] == "spinning-cube"),
        "{examples:?}"
    );
    let result = tool(
        addr,
        &session_a,
        4,
        "project_open",
        json!({"path": "projects/examples/spinning-cube"}),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["project_name"], "spinning-cube");

    // Workspace scope escape is a tool error, same as stdio.
    let result = tool(addr, &session_a, 5, "project_open", json!({"path": "/etc"}));
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["structuredContent"]["error"]["code"],
        "path_outside_workspace"
    );

    // Session isolation: a second initialize gets a different
    // id and does not see session A's open project.
    let (session_b, _) = initialize(addr);
    assert_ne!(session_a, session_b);
    let result = tool(addr, &session_b, 2, "project_state", json!({}));
    assert_eq!(
        result["isError"], true,
        "B must not see A's project: {result}"
    );
    assert_eq!(
        result["structuredContent"]["error"]["code"],
        "no_project_open"
    );
    let result = tool(addr, &session_a, 6, "project_state", json!({}));
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["project_name"], "spinning-cube");

    // Wrong Content-Type is 415.
    let (status, _, _) = post_raw(
        addr,
        Some(TOKEN),
        Some(&session_a),
        "text/plain",
        &json!({"jsonrpc": "2.0", "id": 7, "method": "ping", "params": {}}).to_string(),
    );
    assert_eq!(status, 415);

    // Oversized body is 413 (1 MiB cap), session unharmed.
    let big = "x".repeat(1024 * 1024 + 1024);
    let (status, _, _) = post_raw(
        addr,
        Some(TOKEN),
        Some(&session_a),
        "application/json",
        &big,
    );
    assert_eq!(status, 413);
    let response = request(addr, &session_a, 8, "ping", json!({}));
    assert_eq!(response["result"], json!({}));

    // DELETE terminates; later use and re-DELETE are 404.
    let delete = format!(
        "DELETE /mcp HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {TOKEN}\r\n\
         Mcp-Session-Id: {session_b}\r\nContent-Length: 0\r\n\r\n"
    );
    let (status, _, body) = http(addr, &delete);
    assert_eq!(status, 204, "delete body: {body}");
    assert!(body.is_empty());
    let (status, _, _) = post_mcp(
        addr,
        Some(TOKEN),
        Some(&session_b),
        &json!({"jsonrpc": "2.0", "id": 3, "method": "ping", "params": {}}),
    );
    assert_eq!(status, 404);
    let (status, _, _) = http(addr, &delete);
    assert_eq!(status, 404);
    // Session A is unaffected by B's termination.
    let response = request(addr, &session_a, 9, "ping", json!({}));
    assert_eq!(response["result"], json!({}));

    // Audit log recorded HTTP tool calls, token nowhere in it.
    let audit_text = std::fs::read_to_string(&audit).expect("audit log");
    assert!(
        audit_text.contains("\"command\":\"project_open\""),
        "{audit_text}"
    );
    assert!(!audit_text.contains(TOKEN));
}

/// Run the binary with `args`, expecting it to exit on its
/// own (fail-closed startup) with a non-zero code.
fn expect_startup_refusal(args: &[&str], envs: &[(&str, &str)]) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rustmotion-mcp"));
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for (name, value) in envs {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("spawn rustmotion-mcp");
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            assert!(!status.success(), "expected refusal, got {status}");
            return;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("server kept running; expected fail-closed startup refusal");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn http_startup_fails_closed() {
    // No token configured at all.
    expect_startup_refusal(&["--http", "127.0.0.1:0"], &[]);
    // Token env var named but unset.
    expect_startup_refusal(
        &[
            "--http",
            "127.0.0.1:0",
            "--token-env",
            "RM_MCP_UNSET_TOKEN_VAR",
        ],
        &[],
    );
    // Token too short.
    expect_startup_refusal(
        &["--http", "127.0.0.1:0", "--token-env", TOKEN_ENV],
        &[(TOKEN_ENV, "short")],
    );
    // Non-loopback bind without --allow-remote.
    expect_startup_refusal(
        &["--http", "0.0.0.0:0", "--token-env", TOKEN_ENV],
        &[(TOKEN_ENV, TOKEN)],
    );
    // Token flags without --http (stdio is not authenticated;
    // refuse rather than imply otherwise).
    expect_startup_refusal(&["--token-env", TOKEN_ENV], &[(TOKEN_ENV, TOKEN)]);
}
