//! MCP conformance test: spawn the real `rustmotion-mcp`
//! binary and drive a full agent session over stdio —
//! initialize, open, inspect, edit, preview, undo, save,
//! export, verify — plus the negative paths (scope escape,
//! unknown tool, malformed JSON-RPC, atomic batch failure,
//! overwrite approval). Runs headlessly in CI on llvmpipe.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
    notifications: Vec<Value>,
}

impl Client {
    fn spawn(root: &Path, audit: &Path) -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rustmotion-mcp"))
            .arg("--workspace-root")
            .arg(root)
            .arg("--audit-log")
            .arg(audit)
            .arg("--force-fallback-adapter")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn rustmotion-mcp");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        Client {
            child,
            stdin: Some(stdin),
            stdout,
            next_id: 1,
            notifications: Vec::new(),
        }
    }

    fn send_raw(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().expect("stdin open");
        writeln!(stdin, "{line}").expect("write to server");
        stdin.flush().expect("flush");
    }

    fn read_message(&mut self) -> Value {
        let mut line = String::new();
        let read = self.stdout.read_line(&mut line).expect("read from server");
        assert!(read > 0, "server closed stdout unexpectedly");
        serde_json::from_str(line.trim())
            .unwrap_or_else(|e| panic!("server sent non-JSON {line:?}: {e}"))
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send_raw(
            &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string(),
        );
        loop {
            let message = self.read_message();
            if message.get("id").and_then(Value::as_u64) == Some(id) {
                return message;
            }
            self.notifications.push(message);
        }
    }

    fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let response = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        response["result"].clone()
    }

    fn tool_ok(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.tool(name, arguments);
        assert_eq!(
            result["isError"], false,
            "tool {name} failed: {}",
            result["content"]
        );
        result
    }

    fn wait_job(&mut self, job_id: &str) -> Value {
        let deadline = Instant::now() + Duration::from_secs(600);
        loop {
            let result = self.tool_ok("job_status", json!({"job_id": job_id}));
            let status = result["structuredContent"]["status"]
                .as_str()
                .unwrap_or("")
                .to_string();
            if status != "running" && status != "queued" {
                return result["structuredContent"].clone();
            }
            assert!(Instant::now() < deadline, "job {job_id} timed out");
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create copy dir");
    for entry in std::fs::read_dir(from).expect("read example dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

#[test]
fn mcp_conformance_full_session() {
    let root = repo_root();
    let work = root.join("target/mcp-conformance");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).expect("work dir");
    let fox_copy = work.join("fox-copy");
    copy_dir(&root.join("projects/examples/fox-dialogue"), &fox_copy);
    let audit = work.join("audit.jsonl");

    let mut client = Client::spawn(&root, &audit);

    // Malformed JSON-RPC: parse error, server stays alive.
    client.send_raw("this is not json");
    let message = client.read_message();
    assert_eq!(message["error"]["code"], -32700);

    // Initialize handshake.
    let response = client.request(
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "conformance", "version": "0"}
        }),
    );
    assert_eq!(response["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(
        response["result"]["serverInfo"]["name"],
        "rustmotion-studio"
    );
    client.send_raw(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);

    // Tool catalog.
    let response = client.request("tools/list", json!({}));
    let tools = response["result"]["tools"].as_array().expect("tools");
    assert!(
        tools.len() >= 28,
        "expected full catalog, got {}",
        tools.len()
    );
    for expected in [
        "project_open",
        "edit_apply_batch",
        "preview_frame",
        "export_mp4",
        "job_status",
        "job_cancel",
    ] {
        assert!(
            tools.iter().any(|t| t["name"] == expected),
            "missing tool {expected}"
        );
    }

    // Unknown tool is a structured tool error.
    let result = client.tool("no_such_tool", json!({}));
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "unknown_tool");

    // Workspace scope: escaping the root is refused.
    let result = client.tool("project_open", json!({"path": "/etc"}));
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["structuredContent"]["error"]["code"],
        "path_outside_workspace"
    );

    // Open the fox-dialogue copy and inspect.
    let result = client.tool_ok(
        "project_open",
        json!({"path": "target/mcp-conformance/fox-copy"}),
    );
    let state = &result["structuredContent"];
    assert_eq!(state["project_name"], "fox-dialogue");
    assert_eq!(state["counts"]["dialogue_lines"], 4);
    assert_eq!(state["validation"]["valid"], true);

    let result = client.tool_ok("scene_summary", json!({}));
    assert_eq!(result["structuredContent"]["characters"][0]["id"], "fox");
    let result = client.tool_ok("timeline_summary", json!({}));
    let original_start = result["structuredContent"]["dialogue"][0]["start_frame"]
        .as_u64()
        .expect("dialogue start");
    let result = client.tool_ok("asset_list", json!({}));
    let assets = result["structuredContent"]["assets"]
        .as_array()
        .expect("assets");
    assert!(assets.iter().all(|a| a["exists"] == true), "{assets:?}");
    assert!(assets
        .iter()
        .all(|a| a["sha256"].as_str().map(|h| h.len()) == Some(64)));

    // Atomic batch failure leaves state untouched.
    let result = client.tool(
        "edit_apply_batch",
        json!({"edits": [
            {"type": "moveDialogue", "index": 0, "start_frame": 30},
            {"type": "deleteAction", "index": 99}
        ]}),
    );
    assert_eq!(result["isError"], true);
    let result = client.tool_ok("timeline_summary", json!({}));
    assert_eq!(
        result["structuredContent"]["dialogue"][0]["start_frame"],
        original_start
    );

    // Real edit, then preview the affected frame as an image block.
    client.tool_ok(
        "edit_apply",
        json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}),
    );
    client.tool_ok("playhead_set", json!({"frame": 90}));
    let result = client.tool_ok("preview_frame", json!({"frame": 90}));
    let content = result["content"].as_array().expect("content");
    let image = content
        .iter()
        .find(|c| c["type"] == "image")
        .expect("image content block");
    assert_eq!(image["mimeType"], "image/png");
    let png_base64 = image["data"].as_str().expect("png data");
    assert!(png_base64.len() > 10_000, "preview PNG suspiciously small");
    assert_eq!(result["structuredContent"]["width"], 640);
    assert!(
        result["structuredContent"].get("png_base64").is_none(),
        "base64 must not be duplicated in structured content"
    );

    // Async preview job with non-blank proof.
    let result = client.tool_ok("preview_start", json!({"frame": 150}));
    let job_id = result["structuredContent"]["job_id"]
        .as_str()
        .expect("job id")
        .to_string();
    let job = client.wait_job(&job_id);
    assert_eq!(job["status"], "completed", "{job}");
    let stddev = job["result"]["luminance_stddev"].as_f64().expect("stddev");
    assert!(stddev > 5.0, "preview frame looks blank: stddev {stddev}");

    // Undo the edit, redo it, save.
    client.tool_ok("undo", json!({}));
    let result = client.tool_ok("timeline_summary", json!({}));
    assert_eq!(
        result["structuredContent"]["dialogue"][0]["start_frame"],
        original_start
    );
    client.tool_ok("redo", json!({}));
    let result = client.tool_ok("project_save", json!({}));
    assert_eq!(result["structuredContent"]["dirty"], false);

    // Resources.
    let response = client.request(
        "resources/read",
        json!({"uri": "rustmotion://session/state"}),
    );
    let text = response["result"]["contents"][0]["text"]
        .as_str()
        .expect("resource text");
    assert!(text.contains("fox-dialogue"), "{text}");

    // Export MP4 as a job and verify the probe result.
    let result = client.tool_ok(
        "export_mp4",
        json!({
            "output": "target/mcp-conformance/fox-mcp.mp4",
            "quality": "draft"
        }),
    );
    let job_id = result["structuredContent"]["job_id"]
        .as_str()
        .expect("export job id")
        .to_string();
    let job = client.wait_job(&job_id);
    assert_eq!(job["status"], "completed", "{job}");
    let probe = &job["result"]["probe"];
    let duration = probe["duration_seconds"].as_f64().expect("duration");
    assert!((11.5..=12.5).contains(&duration), "duration {duration}");
    let streams: Vec<(String, String)> = probe["streams"]
        .as_array()
        .expect("streams")
        .iter()
        .map(|s| {
            (
                s["codec_type"].as_str().unwrap_or("").to_string(),
                s["codec_name"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    assert!(
        streams.contains(&("video".into(), "h264".into())),
        "{streams:?}"
    );
    assert!(
        streams.contains(&("audio".into(), "aac".into())),
        "{streams:?}"
    );
    assert_eq!(
        job["result"]["validation_failures"]
            .as_array()
            .map(|a| a.len()),
        Some(0)
    );
    let mp4 = work.join("fox-mcp.mp4");
    assert!(std::fs::metadata(&mp4).expect("mp4 exists").len() > 100_000);

    // Overwrite without approval is refused.
    let result = client.tool(
        "export_mp4",
        json!({"output": "target/mcp-conformance/fox-mcp.mp4", "quality": "draft"}),
    );
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["structuredContent"]["error"]["code"],
        "approval_required"
    );

    // The other two examples open and preview in named sessions.
    for (session, path, frame) in [
        ("cube", "projects/examples/spinning-cube", 15),
        ("walk", "projects/examples/character-walk", 50),
    ] {
        client.tool_ok("project_open", json!({"session_id": session, "path": path}));
        let result = client.tool_ok(
            "preview_frame",
            json!({"session_id": session, "frame": frame}),
        );
        assert_eq!(result["structuredContent"]["width"], 640);
        client.tool_ok("project_close", json!({"session_id": session}));
    }

    // Wave 2: the three-scene v4 example opens, summarizes its
    // scenes, previews a transition-overlap global frame, and
    // accepts scene + byUid edits with undo.
    client.tool_ok(
        "project_open",
        json!({"session_id": "story", "path": "projects/examples/three-scene-story"}),
    );
    let result = client.tool_ok("scene_summary", json!({"session_id": "story"}));
    let summary = &result["structuredContent"];
    assert_eq!(summary["format_version"], 4);
    assert_eq!(summary["duration_frames"], 330);
    let scenes = summary["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 3);
    assert_eq!(scenes[1]["id"], "forest");
    assert_eq!(scenes[1]["start_frame"], 105);
    assert_eq!(
        summary["sequence_transitions"].as_array().map(|a| a.len()),
        Some(2)
    );
    assert_eq!(summary["assets"].as_array().map(|a| a.len()), Some(7));
    let result = client.tool_ok("timeline_summary", json!({"session_id": "story"}));
    // Scene 2 dialogue is reported at global frames.
    assert_eq!(
        result["structuredContent"]["scenes"][1]["dialogue"][0]["start_frame"],
        117
    );
    // Global frame 112 is inside the morning->forest fade overlap.
    let result = client.tool_ok(
        "preview_frame",
        json!({"session_id": "story", "frame": 112}),
    );
    assert_eq!(result["structuredContent"]["width"], 640);
    client.tool_ok(
        "edit_apply",
        json!({"session_id": "story", "edit": {"type": "renameScene", "index": 1, "name": "Deep Forest"}}),
    );
    let result = client.tool_ok("scene_summary", json!({"session_id": "story"}));
    assert_eq!(
        result["structuredContent"]["scenes"][1]["name"],
        "Deep Forest"
    );
    client.tool_ok("undo", json!({"session_id": "story"}));
    let result = client.tool_ok("scene_summary", json!({"session_id": "story"}));
    assert_eq!(result["structuredContent"]["scenes"][1]["name"], "Forest");
    client.tool_ok(
        "project_close",
        json!({"session_id": "story", "confirm_discard": true}),
    );

    // Cancellation request is accepted for a running job; the
    // job then ends cancelled or (if it raced to completion)
    // completed — never failed, never stuck.
    let result = client.tool_ok(
        "render_frames",
        json!({"output": "target/mcp-conformance/cancel-frames"}),
    );
    let job_id = result["structuredContent"]["job_id"]
        .as_str()
        .expect("render job id")
        .to_string();
    let _ = client.tool("job_cancel", json!({"job_id": job_id}));
    let job = client.wait_job(&job_id);
    assert!(
        job["status"] == "cancelled" || job["status"] == "completed",
        "unexpected final status: {job}"
    );

    // Audit log recorded the session.
    let audit_text = std::fs::read_to_string(&audit).expect("audit log");
    assert!(
        audit_text.lines().count() >= 15,
        "audit lines: {}",
        audit_text.lines().count()
    );
    assert!(audit_text.contains("\"command\":\"export_mp4\""));
    assert!(audit_text.contains("error:path_outside_workspace"));

    // Clean shutdown on EOF.
    drop(client.stdin.take());
    let status = client.child.wait().expect("server exit");
    assert!(status.success(), "server exit status {status}");
}
