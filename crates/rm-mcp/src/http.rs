//! Streamable-HTTP MCP transport (10,000-item program, Wave 6).
//!
//! A std-only HTTP/1.1 server (`TcpListener` + one thread per
//! connection, no new dependencies) exposing the same
//! [`McpServer`] JSON-RPC core as the stdio transport:
//!
//! - `POST /mcp` — one JSON-RPC message per request. Requests
//!   get `200 application/json`; notifications (no `id`) get
//!   `202` with an empty body. When the core returns several
//!   messages (server notifications drained before the
//!   response), they are returned as a JSON array in order,
//!   response last.
//! - `DELETE /mcp` — terminate the session named by the
//!   `Mcp-Session-Id` header (`204`).
//! - `GET /healthz` — auth-free liveness probe; returns only
//!   `{"status":"ok"}`, no session or workspace data.
//! - Everything else: `404`; wrong method on a known path:
//!   `405`. `GET /mcp` is `405`: there is no server-push SSE
//!   stream (see docs/MCP.md "honest limits").
//!
//! Security posture, fail closed:
//! - `/mcp` requires `Authorization: Bearer <token>`. The
//!   token comes from `--token-env` / `--token-file`, is never
//!   logged or echoed, and is compared in constant time. No
//!   token configured means the HTTP server refuses to start.
//! - Loopback bind by default; a non-loopback bind needs the
//!   explicit `--allow-remote` flag and prints a warning.
//!   Plain HTTP only — TLS is a reverse proxy's job.
//! - Sessions are isolated: `initialize` without a session
//!   header creates a fresh `McpServer` + `SessionManager`
//!   and returns a random `Mcp-Session-Id`; later requests
//!   must present it (unknown id: `404`). At most
//!   [`MAX_SESSIONS`] live sessions; idle sessions are reaped
//!   after [`SESSION_IDLE_TIMEOUT`].
//! - Bounds: [`MAX_BODY_BYTES`] request body (`413`),
//!   [`MAX_HEADER_BYTES`] header block (`431`), read timeout,
//!   per-session fixed-window rate limit (`429`),
//!   `Content-Type: application/json` required (`415`),
//!   foreign `Origin` headers refused (`403`, DNS-rebinding
//!   guard), unsupported `MCP-Protocol-Version` refused
//!   (`400`).
//!
//! One request per connection (`Connection: close`); no
//! chunked transfer encoding, no keep-alive.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rm_session::{SessionConfig, SessionManager};
use serde_json::{json, Value};

use crate::{McpServer, SUPPORTED_PROTOCOL_VERSIONS};

/// Largest accepted request body (1 MiB).
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// Largest accepted header block, request line included.
pub const MAX_HEADER_BYTES: usize = 16 * 1024;
/// Most simultaneously live MCP sessions.
pub const MAX_SESSIONS: usize = 16;
/// Shortest accepted bearer token. Short tokens are refused
/// at startup rather than silently weakening auth.
pub const MIN_TOKEN_LEN: usize = 16;
/// Sessions idle longer than this are reaped (lazily, when a
/// new session is created).
pub const SESSION_IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/// Per-session request budget per [`RATE_LIMIT_WINDOW`].
pub const RATE_LIMIT_REQUESTS: u32 = 600;
/// Fixed rate-limit window.
pub const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);

const MAX_HEADERS: usize = 64;
const MAX_CONNECTIONS: usize = 64;
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
/// When rejecting a request before reading its body, drain at
/// most this much so the error response is not lost to a TCP
/// reset caused by closing with unread data.
const DRAIN_CAP_BYTES: usize = 8 * 1024 * 1024;

/// HTTP transport configuration. `token` is redacted from
/// `Debug` output and never logged.
pub struct HttpConfig {
    pub addr: SocketAddr,
    pub token: String,
    /// Template cloned for every new session's manager. All
    /// sessions share the workspace root and audit-log path;
    /// each owns its session state.
    pub session_config: SessionConfig,
    /// Permit a non-loopback bind (plaintext HTTP warning is
    /// printed). Without this, non-loopback refuses to start.
    pub allow_remote: bool,
}

impl std::fmt::Debug for HttpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpConfig")
            .field("addr", &self.addr)
            .field("token", &"<redacted>")
            .field("workspace_root", &self.session_config.workspace_root)
            .field("allow_remote", &self.allow_remote)
            .finish()
    }
}

/// Resolve the bearer token from `--token-env VAR` or
/// `--token-file PATH`. Exactly one source is required;
/// missing/empty/short tokens are errors (fail closed). The
/// token value never appears in error messages.
pub fn resolve_token(token_env: Option<&str>, token_file: Option<&Path>) -> Result<String, String> {
    match (token_env, token_file) {
        (Some(_), Some(_)) => Err("pass only one of --token-env and --token-file".to_string()),
        (None, None) => Err(
            "HTTP transport requires a bearer token: pass --token-env VAR or --token-file PATH"
                .to_string(),
        ),
        (Some(var), None) => {
            let raw =
                std::env::var(var).map_err(|_| format!("environment variable {var} is not set"))?;
            validate_token(&raw, &format!("environment variable {var}"))
        }
        (None, Some(path)) => {
            let raw = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read token file {}: {e}", path.display()))?;
            validate_token(&raw, &format!("token file {}", path.display()))
        }
    }
}

fn validate_token(raw: &str, source: &str) -> Result<String, String> {
    let token = raw.trim();
    if token.is_empty() {
        return Err(format!("bearer token from {source} is empty"));
    }
    if token.chars().count() < MIN_TOKEN_LEN {
        return Err(format!(
            "bearer token from {source} is too short (minimum {MIN_TOKEN_LEN} characters)"
        ));
    }
    if token.chars().any(char::is_whitespace) {
        return Err(format!(
            "bearer token from {source} must not contain whitespace"
        ));
    }
    Ok(token.to_string())
}

/// Constant-time-ish byte comparison: the loop always runs
/// over the longer input and folds the length difference in,
/// so timing reveals neither the matching prefix nor (beyond
/// total work) the expected length.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff: u64 = (a.len() ^ b.len()) as u64;
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        diff |= u64::from(x ^ y);
    }
    diff == 0
}

/// Extract the token from an `Authorization: Bearer <token>`
/// header value. Scheme match is case-insensitive (RFC 9110).
fn bearer_token(header_value: &str) -> Option<&str> {
    let (scheme, token) = header_value.split_once(char::is_whitespace)?;
    if scheme.eq_ignore_ascii_case("bearer") {
        let token = token.trim();
        if token.is_empty() {
            None
        } else {
            Some(token)
        }
    } else {
        None
    }
}

fn authorized(headers: &[(String, String)], token: &str) -> bool {
    match header(headers, "authorization").and_then(bearer_token) {
        Some(presented) => constant_time_eq(presented.as_bytes(), token.as_bytes()),
        None => false,
    }
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// DNS-rebinding guard: a browser `Origin` header, when
/// present, must name a loopback host. Non-browser MCP
/// clients normally send no `Origin` at all.
fn origin_allowed(headers: &[(String, String)]) -> bool {
    let Some(origin) = header(headers, "origin") else {
        return true;
    };
    let Some((_scheme, rest)) = origin.split_once("://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    // Strip userinfo and port; keep IPv6 brackets for compare.
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if let Some(end) = host_port.find(']') {
        &host_port[..=end]
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

fn content_type_is_json(headers: &[(String, String)]) -> bool {
    match header(headers, "content-type") {
        Some(value) => value
            .split(';')
            .next()
            .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json")),
        None => false,
    }
}

/// Lenient `Accept` check: absent is fine; present must allow
/// JSON (this transport never streams SSE).
fn accept_allows_json(headers: &[(String, String)]) -> bool {
    match header(headers, "accept") {
        None => true,
        Some(value) => value.split(',').any(|part| {
            let media = part.split(';').next().unwrap_or("").trim();
            media == "*/*" || media.eq_ignore_ascii_case("application/json")
        }),
    }
}

fn protocol_version_supported(headers: &[(String, String)]) -> bool {
    match header(headers, "mcp-protocol-version") {
        None => true,
        Some(value) => SUPPORTED_PROTOCOL_VERSIONS.contains(&value.trim()),
    }
}

/// Fixed-window per-session rate limiter.
struct RateLimiter {
    limit: u32,
    window: Duration,
    window_start: Instant,
    count: u32,
}

impl RateLimiter {
    fn new(limit: u32, window: Duration, now: Instant) -> RateLimiter {
        RateLimiter {
            limit,
            window,
            window_start: now,
            count: 0,
        }
    }

    /// Record one request at `now`. `Err(retry_after)` when
    /// the window budget is exhausted.
    fn check(&mut self, now: Instant) -> Result<(), Duration> {
        if now.duration_since(self.window_start) >= self.window {
            self.window_start = now;
            self.count = 0;
        }
        if self.count >= self.limit {
            let elapsed = now.duration_since(self.window_start);
            return Err(self.window.saturating_sub(elapsed));
        }
        self.count += 1;
        Ok(())
    }
}

struct SessionEntry {
    server: McpServer,
    rate: RateLimiter,
}

struct LiveSession {
    entry: Arc<Mutex<SessionEntry>>,
    last_seen: Instant,
}

struct HttpState {
    token: String,
    session_config: SessionConfig,
    sessions: Mutex<HashMap<String, LiveSession>>,
    connections: AtomicUsize,
}

impl HttpState {
    /// Look up a session, refreshing its idle timer. The map
    /// lock is released before the entry lock is taken.
    fn lookup(&self, id: &str) -> Option<Arc<Mutex<SessionEntry>>> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let live = sessions.get_mut(id)?;
        live.last_seen = Instant::now();
        Some(Arc::clone(&live.entry))
    }

    fn terminate(&self, id: &str) -> bool {
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        sessions.remove(id).is_some()
    }
}

static SESSION_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Random 128-bit session id, hex encoded. Reads
/// `/dev/urandom` where available; falls back to a
/// time/pid/counter-seeded xorshift (ids are routing keys,
/// not credentials — the bearer token is the credential —
/// but they should still be unguessable).
fn generate_session_id() -> String {
    let mut bytes = [0u8; 16];
    let filled = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .is_ok();
    if !filled {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let mut state = nanos
            ^ (u64::from(std::process::id()) << 32)
            ^ SESSION_COUNTER
                .fetch_add(1, Ordering::Relaxed)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        if state == 0 {
            state = 0x2545_F491_4F6C_DD1D;
        }
        for chunk in bytes.chunks_mut(8) {
            // xorshift64*
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let value = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
            chunk.copy_from_slice(&value.to_le_bytes()[..chunk.len()]);
        }
    }
    let mut id = String::with_capacity(32);
    for byte in bytes {
        id.push_str(&format!("{byte:02x}"));
    }
    id
}

/// An HTTP-layer error: status plus a short JSON message.
/// Messages never contain the token or request body.
#[derive(Debug)]
struct HttpError {
    status: u16,
    message: String,
    extra_headers: Vec<(&'static str, String)>,
}

impl HttpError {
    fn new(status: u16, message: impl Into<String>) -> HttpError {
        HttpError {
            status,
            message: message.into(),
            extra_headers: Vec::new(),
        }
    }

    fn with_header(mut self, name: &'static str, value: String) -> HttpError {
        self.extra_headers.push((name, value));
        self
    }
}

struct RequestHead {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
}

/// Parse a complete header block (without the terminating
/// blank line). Pure, for unit tests.
fn parse_head(block: &[u8]) -> Result<RequestHead, HttpError> {
    let text = std::str::from_utf8(block)
        .map_err(|_| HttpError::new(400, "request head is not valid UTF-8"))?;
    let mut lines = text.split("\r\n").flat_map(|line| line.split('\n'));
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("");
    if method.is_empty()
        || target.is_empty()
        || !version.starts_with("HTTP/1.")
        || parts.next().is_some()
    {
        return Err(HttpError::new(400, "malformed request line"));
    }
    let path = target.split('?').next().unwrap_or("").to_string();
    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if headers.len() >= MAX_HEADERS {
            return Err(HttpError::new(431, "too many headers"));
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(HttpError::new(400, "malformed header line"));
        };
        let name = name.trim().to_ascii_lowercase();
        if name.is_empty() || name.chars().any(char::is_whitespace) {
            return Err(HttpError::new(400, "malformed header name"));
        }
        headers.push((name, value.trim().to_string()));
    }
    Ok(RequestHead {
        method: method.to_string(),
        path,
        headers,
    })
}

/// Find the end of the header block; returns
/// `(head_len, total_len_including_terminator)`.
fn head_boundary(buffer: &[u8]) -> Option<(usize, usize)> {
    let crlf = buffer
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| (i, i + 4));
    let lf = buffer
        .windows(2)
        .position(|w| w == b"\n\n")
        .map(|i| (i, i + 2));
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(if a.1 <= b.1 { a } else { b }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Read until the header block is complete. Returns the head
/// and any body bytes already buffered.
fn read_head(stream: &mut TcpStream) -> Result<(RequestHead, Vec<u8>), HttpError> {
    let mut buffer: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    loop {
        if let Some((head_len, total_len)) = head_boundary(&buffer) {
            if head_len > MAX_HEADER_BYTES {
                return Err(HttpError::new(431, "header block too large"));
            }
            let head = parse_head(&buffer[..head_len])?;
            return Ok((head, buffer.split_off(total_len)));
        }
        if buffer.len() > MAX_HEADER_BYTES {
            return Err(HttpError::new(431, "header block too large"));
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Err(HttpError::new(400, "connection closed before request")),
            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            Err(e) => return Err(HttpError::new(400, format!("read failed: {e}"))),
        }
    }
}

/// Declared body length, enforcing the transport's framing
/// rules (no chunked encoding, no conflicting duplicates).
fn content_length(headers: &[(String, String)]) -> Result<usize, HttpError> {
    if header(headers, "transfer-encoding").is_some() {
        return Err(HttpError::new(
            501,
            "chunked transfer encoding is not supported; send Content-Length",
        ));
    }
    let mut length: Option<usize> = None;
    for (name, value) in headers {
        if name == "content-length" {
            let parsed: usize = value
                .trim()
                .parse()
                .map_err(|_| HttpError::new(400, "invalid Content-Length"))?;
            match length {
                Some(existing) if existing != parsed => {
                    return Err(HttpError::new(400, "conflicting Content-Length headers"));
                }
                _ => length = Some(parsed),
            }
        }
    }
    Ok(length.unwrap_or(0))
}

/// Discard up to `count` already-declared body bytes (bounded
/// by [`DRAIN_CAP_BYTES`]) before an early error response.
fn drain(stream: &mut TcpStream, buffered: usize, declared: usize) {
    let mut remaining = declared.saturating_sub(buffered).min(DRAIN_CAP_BYTES);
    let mut chunk = [0u8; 8192];
    while remaining > 0 {
        let want = remaining.min(chunk.len());
        match stream.read(&mut chunk[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => remaining -= n,
        }
    }
}

fn read_body(
    stream: &mut TcpStream,
    mut buffered: Vec<u8>,
    declared: usize,
) -> Result<Vec<u8>, HttpError> {
    buffered.truncate(declared);
    let mut chunk = [0u8; 8192];
    while buffered.len() < declared {
        let want = (declared - buffered.len()).min(chunk.len());
        match stream.read(&mut chunk[..want]) {
            Ok(0) => return Err(HttpError::new(400, "connection closed mid-body")),
            Ok(n) => buffered.extend_from_slice(&chunk[..n]),
            Err(e) => return Err(HttpError::new(400, format!("read failed: {e}"))),
        }
    }
    Ok(buffered)
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        503 => "Service Unavailable",
        _ => "Error",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: Option<&str>,
    extra_headers: &[(&str, String)],
    body: &[u8],
) {
    let mut head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n",
        reason_phrase(status),
        body.len()
    );
    if let Some(content_type) = content_type {
        head.push_str(&format!("Content-Type: {content_type}\r\n"));
    }
    for (name, value) in extra_headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn write_error(stream: &mut TcpStream, error: &HttpError) {
    let body = json!({"error": error.message}).to_string();
    write_response(
        stream,
        error.status,
        Some("application/json"),
        &error.extra_headers,
        body.as_bytes(),
    );
}

/// Serve one connection: exactly one request, then close.
fn handle_connection(state: &HttpState, mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
    let _ = stream.set_nodelay(true);

    let (head, buffered) = match read_head(&mut stream) {
        Ok(pair) => pair,
        Err(error) => {
            // Head never completed; nothing reliable to drain.
            write_error(&mut stream, &error);
            return;
        }
    };
    let declared = match content_length(&head.headers) {
        Ok(declared) => declared,
        Err(error) => {
            write_error(&mut stream, &error);
            return;
        }
    };
    // Header-only rejections first; drain the declared body
    // (bounded) so the error response survives the close.
    // With `Expect: 100-continue` the client has not sent the
    // body yet: answer finally instead of draining, and send
    // the interim `100` only when the request proceeds.
    let expect_continue = header(&head.headers, "expect")
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("100-continue"));
    let early = early_rejection(state, &head, declared);
    if let Some(error) = early {
        if !expect_continue {
            drain(&mut stream, buffered.len(), declared);
        }
        write_error(&mut stream, &error);
        return;
    }
    if expect_continue {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
        let _ = stream.flush();
    }
    let body = match read_body(&mut stream, buffered, declared) {
        Ok(body) => body,
        Err(error) => {
            write_error(&mut stream, &error);
            return;
        }
    };
    dispatch(state, &head, &body, &mut stream);
}

/// Checks decidable from the head alone. `None` means the
/// request may proceed to body read + dispatch.
fn early_rejection(state: &HttpState, head: &RequestHead, declared: usize) -> Option<HttpError> {
    if declared > MAX_BODY_BYTES {
        return Some(HttpError::new(
            413,
            format!("request body exceeds {MAX_BODY_BYTES} bytes"),
        ));
    }
    match head.path.as_str() {
        "/healthz" => {
            if head.method != "GET" {
                return Some(
                    HttpError::new(405, "method not allowed")
                        .with_header("Allow", "GET".to_string()),
                );
            }
            None
        }
        "/mcp" => {
            if !origin_allowed(&head.headers) {
                return Some(HttpError::new(403, "origin not allowed"));
            }
            if !authorized(&head.headers, &state.token) {
                return Some(
                    HttpError::new(401, "missing or invalid bearer token")
                        .with_header("WWW-Authenticate", "Bearer".to_string()),
                );
            }
            match head.method.as_str() {
                "POST" => {
                    if !content_type_is_json(&head.headers) {
                        return Some(HttpError::new(415, "Content-Type must be application/json"));
                    }
                    if !accept_allows_json(&head.headers) {
                        return Some(HttpError::new(
                            406,
                            "this transport returns application/json only (no SSE stream)",
                        ));
                    }
                    if !protocol_version_supported(&head.headers) {
                        return Some(HttpError::new(400, "unsupported MCP-Protocol-Version"));
                    }
                    None
                }
                "DELETE" => None,
                _ => Some(
                    HttpError::new(
                        405,
                        "method not allowed (no server-push SSE stream; use POST)",
                    )
                    .with_header("Allow", "POST, DELETE".to_string()),
                ),
            }
        }
        _ => Some(HttpError::new(404, "not found")),
    }
}

fn dispatch(state: &HttpState, head: &RequestHead, body: &[u8], stream: &mut TcpStream) {
    match head.path.as_str() {
        "/healthz" => {
            let body = json!({"status": "ok"}).to_string();
            write_response(stream, 200, Some("application/json"), &[], body.as_bytes());
        }
        "/mcp" if head.method == "DELETE" => {
            let Some(id) = header(&head.headers, "mcp-session-id") else {
                write_error(
                    stream,
                    &HttpError::new(400, "missing Mcp-Session-Id header"),
                );
                return;
            };
            if state.terminate(id) {
                write_response(stream, 204, None, &[], &[]);
            } else {
                write_error(stream, &HttpError::new(404, "unknown session"));
            }
        }
        "/mcp" => dispatch_post(state, head, body, stream),
        // early_rejection already refused every other case.
        _ => write_error(stream, &HttpError::new(404, "not found")),
    }
}

fn dispatch_post(state: &HttpState, head: &RequestHead, body: &[u8], stream: &mut TcpStream) {
    let Ok(text) = std::str::from_utf8(body) else {
        write_error(
            stream,
            &HttpError::new(400, "request body is not valid UTF-8"),
        );
        return;
    };
    // Peek only to decide session creation; the core re-parses
    // and owns all JSON-RPC error semantics.
    let peek: Option<Value> = serde_json::from_str(text.trim()).ok();
    let is_initialize = peek.as_ref().is_some_and(|v| {
        v.get("method").and_then(Value::as_str) == Some("initialize") && v.get("id").is_some()
    });

    let session_id = header(&head.headers, "mcp-session-id").map(str::to_string);
    let (entry, created_id) = match session_id {
        Some(id) => match state.lookup(&id) {
            Some(entry) => (entry, None),
            None => {
                write_error(stream, &HttpError::new(404, "unknown session"));
                return;
            }
        },
        None if is_initialize => match create_session(state) {
            Ok((id, entry)) => (entry, Some(id)),
            Err(error) => {
                write_error(stream, &error);
                return;
            }
        },
        None => {
            write_error(
                stream,
                &HttpError::new(400, "missing Mcp-Session-Id header; send initialize first"),
            );
            return;
        }
    };

    let messages = {
        let mut entry = entry.lock().unwrap_or_else(|p| p.into_inner());
        if let Err(retry_after) = entry.rate.check(Instant::now()) {
            let seconds = retry_after.as_secs().max(1);
            write_error(
                stream,
                &HttpError::new(429, "rate limit exceeded for this session")
                    .with_header("Retry-After", seconds.to_string()),
            );
            return;
        }
        entry.server.handle_line(text)
    };

    let extra: Vec<(&str, String)> = match &created_id {
        Some(id) => vec![("Mcp-Session-Id", id.clone())],
        None => Vec::new(),
    };
    if messages.is_empty() {
        // Notification: accepted, nothing to return.
        write_response(stream, 202, None, &extra, &[]);
    } else if messages.len() == 1 {
        let body = messages[0].to_string();
        write_response(
            stream,
            200,
            Some("application/json"),
            &extra,
            body.as_bytes(),
        );
    } else {
        // Server notifications drained before the response,
        // then the response itself, as one JSON array.
        let body = Value::Array(messages).to_string();
        write_response(
            stream,
            200,
            Some("application/json"),
            &extra,
            body.as_bytes(),
        );
    }
}

/// Create an isolated session (own `McpServer` +
/// `SessionManager`), reaping idle sessions first and
/// enforcing [`MAX_SESSIONS`].
fn create_session(state: &HttpState) -> Result<(String, Arc<Mutex<SessionEntry>>), HttpError> {
    {
        let mut sessions = state.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        sessions.retain(|_, live| now.duration_since(live.last_seen) < SESSION_IDLE_TIMEOUT);
        if sessions.len() >= MAX_SESSIONS {
            return Err(HttpError::new(
                503,
                format!("too many concurrent sessions (max {MAX_SESSIONS})"),
            ));
        }
    }
    // Manager construction does file IO (audit log open);
    // keep it outside the map lock.
    let manager = SessionManager::new(state.session_config.clone())
        .map_err(|e| HttpError::new(500, format!("cannot create session: {}", e.message)))?;
    let entry = Arc::new(Mutex::new(SessionEntry {
        server: McpServer::new(manager),
        rate: RateLimiter::new(RATE_LIMIT_REQUESTS, RATE_LIMIT_WINDOW, Instant::now()),
    }));
    let mut sessions = state.sessions.lock().unwrap_or_else(|p| p.into_inner());
    if sessions.len() >= MAX_SESSIONS {
        return Err(HttpError::new(
            503,
            format!("too many concurrent sessions (max {MAX_SESSIONS})"),
        ));
    }
    let mut id = generate_session_id();
    while sessions.contains_key(&id) {
        id = generate_session_id();
    }
    sessions.insert(
        id.clone(),
        LiveSession {
            entry: Arc::clone(&entry),
            last_seen: Instant::now(),
        },
    );
    Ok((id, entry))
}

/// Run the HTTP transport until the process is killed.
/// Returns a process exit code; startup validation failures
/// (bad token, non-loopback without `--allow-remote`,
/// unwritable audit log, bind failure) exit `2` before
/// listening — fail closed, like stdio startup.
pub fn run_http(config: HttpConfig) -> i32 {
    if config.token.trim().is_empty() {
        eprintln!("rustmotion-mcp: HTTP transport requires a bearer token");
        return 2;
    }
    if !config.addr.ip().is_loopback() {
        if !config.allow_remote {
            eprintln!(
                "rustmotion-mcp: refusing non-loopback bind {} without --allow-remote",
                config.addr
            );
            return 2;
        }
        eprintln!(
            "rustmotion-mcp: WARNING binding {} over plaintext HTTP; \
             put a TLS reverse proxy in front before exposing this beyond a trusted network",
            config.addr
        );
    }
    // Validate workspace root + audit log once at startup so a
    // bad config fails here, not on the first initialize.
    if let Err(e) = SessionManager::new(config.session_config.clone()) {
        eprintln!("rustmotion-mcp: {e}");
        return 2;
    }
    let listener = match TcpListener::bind(config.addr) {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("rustmotion-mcp: cannot bind {}: {e}", config.addr);
            return 2;
        }
    };
    let bound = listener.local_addr().unwrap_or(config.addr);
    eprintln!(
        "rustmotion-mcp: streamable-HTTP MCP on http://{bound}/mcp \
         (health: /healthz, bearer auth required, max {MAX_SESSIONS} sessions)"
    );
    let state = Arc::new(HttpState {
        token: config.token,
        session_config: config.session_config,
        sessions: Mutex::new(HashMap::new()),
        connections: AtomicUsize::new(0),
    });
    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            continue;
        };
        if state.connections.fetch_add(1, Ordering::Relaxed) >= MAX_CONNECTIONS {
            state.connections.fetch_sub(1, Ordering::Relaxed);
            let mut stream = stream;
            write_error(
                &mut stream,
                &HttpError::new(503, "too many concurrent connections"),
            );
            continue;
        }
        let state = Arc::clone(&state);
        std::thread::spawn(move || {
            handle_connection(&state, stream);
            state.connections.fetch_sub(1, Ordering::Relaxed);
        });
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq_matches_equality() {
        assert!(constant_time_eq(b"", b""));
        assert!(constant_time_eq(b"secret-token", b"secret-token"));
        assert!(!constant_time_eq(b"secret-token", b"secret-tokeN"));
        assert!(!constant_time_eq(b"secret-token", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secret-token"));
        assert!(!constant_time_eq(b"", b"x"));
    }

    #[test]
    fn bearer_token_parsing() {
        assert_eq!(bearer_token("Bearer abc123"), Some("abc123"));
        assert_eq!(bearer_token("bearer abc123"), Some("abc123"));
        assert_eq!(bearer_token("BEARER  abc123 "), Some("abc123"));
        assert_eq!(bearer_token("Basic abc123"), None);
        assert_eq!(bearer_token("Bearer"), None);
        assert_eq!(bearer_token("Bearer   "), None);
        assert_eq!(bearer_token(""), None);
    }

    #[test]
    fn token_validation_fails_closed() {
        assert!(validate_token("", "test").is_err());
        assert!(validate_token("   \n", "test").is_err());
        assert!(validate_token("short", "test").is_err());
        assert!(validate_token("has whitespace inside it", "test").is_err());
        assert_eq!(
            validate_token("  a-long-enough-token\n", "test").expect("valid"),
            "a-long-enough-token"
        );
        // Neither source / both sources are startup errors.
        assert!(resolve_token(None, None).is_err());
        assert!(resolve_token(Some("X"), Some(Path::new("y"))).is_err());
        assert!(resolve_token(Some("RM_MCP_DEFINITELY_UNSET_VAR"), None).is_err());
    }

    #[test]
    fn parse_head_request_and_headers() {
        let head = parse_head(
            b"POST /mcp?x=1 HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json; charset=utf-8\r\nMcp-Session-Id: abc",
        )
        .expect("head");
        assert_eq!(head.method, "POST");
        assert_eq!(head.path, "/mcp");
        assert_eq!(header(&head.headers, "mcp-session-id"), Some("abc"));
        assert!(content_type_is_json(&head.headers));
        assert!(parse_head(b"GARBAGE\r\n\r\n").is_err());
        assert!(parse_head(b"POST /mcp HTTP/1.1\r\nNoColonHere").is_err());
        assert!(parse_head(b"POST /mcp HTTP/2.0").is_err());
    }

    #[test]
    fn content_length_rules() {
        let headers = vec![("content-length".to_string(), "42".to_string())];
        assert_eq!(content_length(&headers).expect("length"), 42);
        assert_eq!(content_length(&[]).expect("absent"), 0);
        let conflicting = vec![
            ("content-length".to_string(), "1".to_string()),
            ("content-length".to_string(), "2".to_string()),
        ];
        assert_eq!(
            content_length(&conflicting).err().map(|e| e.status),
            Some(400)
        );
        let chunked = vec![("transfer-encoding".to_string(), "chunked".to_string())];
        assert_eq!(content_length(&chunked).err().map(|e| e.status), Some(501));
    }

    #[test]
    fn origin_guard() {
        let none: Vec<(String, String)> = Vec::new();
        assert!(origin_allowed(&none));
        for allowed in [
            "http://localhost:3000",
            "http://127.0.0.1:8080",
            "https://[::1]:443",
        ] {
            let headers = vec![("origin".to_string(), allowed.to_string())];
            assert!(origin_allowed(&headers), "{allowed}");
        }
        for refused in [
            "https://evil.example",
            "http://localhost.evil.example",
            "null",
        ] {
            let headers = vec![("origin".to_string(), refused.to_string())];
            assert!(!origin_allowed(&headers), "{refused}");
        }
    }

    #[test]
    fn rate_limiter_fixed_window() {
        let start = Instant::now();
        let mut limiter = RateLimiter::new(2, Duration::from_secs(60), start);
        assert!(limiter.check(start).is_ok());
        assert!(limiter.check(start).is_ok());
        assert!(limiter.check(start).is_err());
        let later = start + Duration::from_secs(61);
        assert!(limiter.check(later).is_ok());
    }

    #[test]
    fn session_ids_are_unguessable_shape() {
        let a = generate_session_id();
        let b = generate_session_id();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
