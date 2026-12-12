//! MCP server for RustMotion Studio (10,000-item program,
//! Waves 1 + 6).
//!
//! Implements the Model Context Protocol wire format directly:
//! JSON-RPC 2.0 over stdio (newline-delimited, the default)
//! or streamable HTTP (`--http`, see [`http`]), `initialize`
//! handshake with honest protocol-version negotiation,
//! `tools/list` / `tools/call`, `resources/list` /
//! `resources/read` / `resources/templates/list`, `ping`, and
//! server notifications for state changes and job progress.
//!
//! The server is a thin transport over `rm-session`: every tool
//! maps 1:1 to a session command, so MCP and the editor share
//! one control contract (ADR-002). No arbitrary shell execution
//! tool exists. All file access is confined to the workspace
//! root by the session layer.
#![forbid(unsafe_code)]

use std::io::{BufRead, Write};
use std::net::SocketAddr;
use std::path::PathBuf;

use rm_session::{Capabilities, SessionConfig, SessionManager};
use serde_json::{json, Value};

pub mod http;

/// MCP protocol revisions this server speaks. Negotiation echoes
/// the client's version when supported, otherwise answers with
/// the newest supported revision (per MCP spec, the client then
/// decides whether to continue).
pub const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

pub struct McpServer {
    manager: SessionManager,
    initialized: bool,
}

impl McpServer {
    pub fn new(manager: SessionManager) -> McpServer {
        McpServer {
            manager,
            initialized: false,
        }
    }

    /// True after the client sent `notifications/initialized`.
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Handle one newline-delimited JSON-RPC message. Returns
    /// zero or more messages to write back (notifications first,
    /// then the response). Malformed input yields a JSON-RPC
    /// parse error, never a panic or a dead server.
    pub fn handle_line(&mut self, line: &str) -> Vec<Value> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        let message: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(e) => {
                return vec![error_response(
                    Value::Null,
                    -32700,
                    &format!("parse error: {e}"),
                )];
            }
        };
        if message.is_array() {
            return vec![error_response(
                Value::Null,
                -32600,
                "batch requests are not supported by this MCP revision",
            )];
        }
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications (no id) never get a response.
        if id.is_none() {
            if method == "notifications/initialized" {
                self.initialized = true;
            }
            return Vec::new();
        }
        let id = id.unwrap_or(Value::Null);

        let mut out: Vec<Value> = self
            .manager
            .take_notifications()
            .into_iter()
            .map(|n| {
                json!({
                    "jsonrpc": "2.0",
                    "method": n["method"],
                    "params": n["params"],
                })
            })
            .collect();

        let response = match method {
            "initialize" => self.handle_initialize(&id, &params),
            "ping" => result_response(&id, json!({})),
            "tools/list" => result_response(&id, json!({"tools": tool_definitions()})),
            "tools/call" => self.handle_tool_call(&id, &params),
            "resources/list" => result_response(&id, json!({"resources": resource_definitions()})),
            "resources/templates/list" => {
                result_response(&id, json!({"resourceTemplates": resource_templates()}))
            }
            "resources/read" => self.handle_resource_read(&id, &params),
            "prompts/list" => result_response(&id, json!({"prompts": []})),
            other => error_response(id.clone(), -32601, &format!("method not found: {other}")),
        };
        out.push(response);
        out
    }

    fn handle_initialize(&mut self, id: &Value, params: &Value) -> Value {
        let requested = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("");
        let negotiated = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
            requested
        } else {
            SUPPORTED_PROTOCOL_VERSIONS[0]
        };
        result_response(
            id,
            json!({
                "protocolVersion": negotiated,
                "capabilities": {
                    "tools": {"listChanged": false},
                    "resources": {"subscribe": false, "listChanged": false},
                    "logging": {},
                },
                "serverInfo": {
                    "name": "rustmotion-studio",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "instructions": "Live control of RustMotion Studio projects. \
                    Open a project with project_open, inspect with project_state / \
                    scene_summary / timeline_summary, edit with edit_apply or \
                    edit_apply_batch, preview with preview_frame, export with \
                    export_mp4 and poll job_status. All paths must stay inside \
                    the workspace root. Validate after edits and preview before export.",
            }),
        )
    }

    fn handle_tool_call(&mut self, id: &Value, params: &Value) -> Value {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        let arguments = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if !arguments.is_object() {
            return result_response(
                id,
                tool_error(&json!({
                    "code": "invalid_argument",
                    "message": "tool arguments must be a JSON object",
                    "details": {},
                })),
            );
        }
        match self.manager.dispatch(name, &arguments) {
            Ok(mut data) => {
                let mut content = Vec::new();
                // Preview frames travel as MCP image blocks; the
                // base64 payload is removed from structured
                // content so it is not duplicated.
                if let Some(png) = data
                    .as_object_mut()
                    .and_then(|obj| obj.remove("png_base64"))
                    .and_then(|v| v.as_str().map(str::to_string))
                {
                    content.push(json!({
                        "type": "image",
                        "data": png,
                        "mimeType": "image/png",
                    }));
                }
                content.push(json!({
                    "type": "text",
                    "text": summarize(name, &data),
                }));
                result_response(
                    id,
                    json!({
                        "content": content,
                        "structuredContent": data,
                        "isError": false,
                    }),
                )
            }
            Err(e) => {
                let error = serde_json::to_value(&e).unwrap_or_else(
                    |_| json!({"code": "internal_error", "message": e.to_string(), "details": {}}),
                );
                result_response(id, tool_error(&error))
            }
        }
    }

    fn handle_resource_read(&mut self, id: &Value, params: &Value) -> Value {
        let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
        match self.manager.resource_read(uri) {
            Ok(contents) => result_response(id, contents),
            Err(e) => error_response(id.clone(), -32002, &format!("[{}] {}", e.code, e.message)),
        }
    }
}

fn summarize(tool: &str, data: &Value) -> String {
    match tool {
        "project_open" | "project_create" | "project_state" | "project_save"
        | "project_save_as" | "edit_apply" | "edit_apply_batch" | "undo" | "redo" => {
            let name = data["project_name"].as_str().unwrap_or("project");
            let dirty = data["dirty"].as_bool().unwrap_or(false);
            format!(
                "{tool}: {name} ({} frames @ {}fps, dirty={dirty})",
                data["duration_frames"], data["fps"]
            )
        }
        "preview_frame" => format!(
            "preview_frame: frame {} ({}x{}) rendered",
            data["frame"], data["width"], data["height"]
        ),
        "export_mp4" | "render_frames" | "preview_start" => format!(
            "{tool}: job {} started",
            data["job_id"].as_str().unwrap_or("?")
        ),
        "job_status" => format!(
            "job_status: {} is {} ({}/{})",
            data["job_id"].as_str().unwrap_or("?"),
            data["status"].as_str().unwrap_or("?"),
            data["frame"],
            data["total_frames"]
        ),
        _ => format!("{tool}: ok"),
    }
}

fn tool_error(error: &Value) -> Value {
    let code = error["code"].as_str().unwrap_or("error");
    let message = error["message"].as_str().unwrap_or("tool failed");
    let hint = error["hint"].as_str().unwrap_or("");
    let text = if hint.is_empty() {
        format!("[{code}] {message}")
    } else {
        format!("[{code}] {message} Hint: {hint}")
    };
    json!({
        "content": [{"type": "text", "text": text}],
        "structuredContent": {"error": error},
        "isError": true,
    })
}

fn result_response(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": message},
    })
}

fn resource_definitions() -> Vec<Value> {
    vec![
        json!({
            "uri": "rustmotion://session/state",
            "name": "Session state",
            "description": "Open project summary, dirty flag, history depth, validation",
            "mimeType": "application/json",
        }),
        json!({
            "uri": "rustmotion://project/ron",
            "name": "Project RON",
            "description": "Current in-memory project model serialized as RON",
            "mimeType": "text/plain",
        }),
        json!({
            "uri": "rustmotion://project/timeline",
            "name": "Timeline summary",
            "description": "Action/audio/dialogue/layer tracks with overlap warnings",
            "mimeType": "application/json",
        }),
        json!({
            "uri": "rustmotion://project/validation",
            "name": "Validation report",
            "description": "Structural and asset validation diagnostics",
            "mimeType": "application/json",
        }),
    ]
}

fn resource_templates() -> Vec<Value> {
    vec![
        json!({
            "uriTemplate": "rustmotion://session/state?session={session_id}",
            "name": "Named session state",
            "description": "Session state for a named session",
            "mimeType": "application/json",
        }),
        json!({
            "uriTemplate": "rustmotion://project/ron?session={session_id}",
            "name": "Named session project RON",
            "description": "Project RON for a named session",
            "mimeType": "text/plain",
        }),
    ]
}

/// Parsed `rustmotion-mcp` command line. Stdio is the
/// default transport; `--http` selects streamable HTTP.
#[derive(Debug, Default)]
struct CliArgs {
    workspace_root: Option<PathBuf>,
    audit_log: Option<PathBuf>,
    journal_log: Option<PathBuf>,
    no_audit: bool,
    read_only: bool,
    force_fallback: bool,
    http: Option<SocketAddr>,
    token_env: Option<String>,
    token_file: Option<PathBuf>,
    allow_remote: bool,
}

impl CliArgs {
    fn session_config(&self) -> SessionConfig {
        let root = self
            .workspace_root
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        let audit = if self.no_audit {
            None
        } else {
            Some(
                self.audit_log
                    .clone()
                    .unwrap_or_else(|| root.join(".rustmotion").join("audit.jsonl")),
            )
        };
        let mut config = SessionConfig::new(root);
        config.audit_log = audit;
        config.journal_log = self.journal_log.clone();
        config.force_fallback_adapter = self.force_fallback;
        if self.read_only {
            config.capabilities = Capabilities::read_only();
        }
        config
    }
}

const HELP: &str = "\
rustmotion-mcp — MCP server for RustMotion Studio
Usage: rustmotion-mcp [--workspace-root PATH] [--audit-log PATH]
                      [--no-audit] [--journal-log PATH] [--read-only] [--force-fallback-adapter]
                      [--http IP:PORT (--token-env VAR | --token-file PATH)
                       [--allow-remote]]

Default transport: newline-delimited JSON-RPC 2.0 (MCP) on stdin/stdout.
With --http: streamable-HTTP MCP at POST /mcp (DELETE /mcp ends a
session, GET /healthz is an auth-free liveness probe). HTTP requires a
bearer token (never logged); binds loopback unless --allow-remote is
given. Plain HTTP only — use a TLS reverse proxy for remote exposure.
All file access is confined to the workspace root (default: cwd).";

/// Parse arguments. `Err(code)` means a message was already
/// printed and the process should exit with `code`.
fn parse_args(args: &[String]) -> Result<CliArgs, i32> {
    let mut cli = CliArgs::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        // Value-taking flags share one missing-value path.
        let mut value = |flag: &str| -> Result<String, i32> {
            iter.next().cloned().ok_or_else(|| {
                eprintln!("rustmotion-mcp: {flag} needs a value");
                2
            })
        };
        match arg.as_str() {
            "--workspace-root" => cli.workspace_root = Some(PathBuf::from(value(arg)?)),
            "--audit-log" => cli.audit_log = Some(PathBuf::from(value(arg)?)),
            "--journal-log" => cli.journal_log = Some(PathBuf::from(value(arg)?)),
            "--no-audit" => cli.no_audit = true,
            "--read-only" => cli.read_only = true,
            "--force-fallback-adapter" => cli.force_fallback = true,
            "--http" => {
                let raw = value(arg)?;
                cli.http = Some(raw.parse::<SocketAddr>().map_err(|_| {
                    eprintln!(
                        "rustmotion-mcp: --http needs an IP:PORT address \
                         (e.g. 127.0.0.1:8765), got {raw}"
                    );
                    2
                })?);
            }
            "--token-env" => cli.token_env = Some(value(arg)?),
            "--token-file" => cli.token_file = Some(PathBuf::from(value(arg)?)),
            "--allow-remote" => cli.allow_remote = true,
            "--help" | "-h" => {
                eprintln!("{HELP}");
                return Err(0);
            }
            "--version" | "-V" => {
                eprintln!("rustmotion-mcp {}", env!("CARGO_PKG_VERSION"));
                return Err(0);
            }
            other => {
                eprintln!("rustmotion-mcp: unknown argument {other} (try --help)");
                return Err(2);
            }
        }
    }
    if cli.http.is_none()
        && (cli.token_env.is_some() || cli.token_file.is_some() || cli.allow_remote)
    {
        eprintln!("rustmotion-mcp: --token-env/--token-file/--allow-remote only apply with --http");
        return Err(2);
    }
    Ok(cli)
}

/// Parse server arguments and run the selected transport
/// (stdio by default, streamable HTTP with `--http`) until
/// EOF / process termination. Returns a process exit code.
pub fn run_from_args(args: &[String]) -> i32 {
    let cli = match parse_args(args) {
        Ok(cli) => cli,
        Err(code) => return code,
    };
    if let Some(addr) = cli.http {
        let token = match http::resolve_token(cli.token_env.as_deref(), cli.token_file.as_deref()) {
            Ok(token) => token,
            Err(message) => {
                eprintln!("rustmotion-mcp: {message}");
                return 2;
            }
        };
        return http::run_http(http::HttpConfig {
            addr,
            token,
            session_config: cli.session_config(),
            allow_remote: cli.allow_remote,
        });
    }
    let manager = match SessionManager::new(cli.session_config()) {
        Ok(manager) => manager,
        Err(e) => {
            eprintln!("rustmotion-mcp: {e}");
            return 2;
        }
    };
    let mut server = McpServer::new(manager);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        for message in server.handle_line(&line) {
            if writeln!(out, "{message}").is_err() {
                return 0;
            }
        }
        let _ = out.flush();
    }
    0
}

/// Historical name kept for existing callers; identical to
/// [`run_from_args`] (stdio unless `--http` is passed).
pub fn run_stdio_from_args(args: &[String]) -> i32 {
    run_from_args(args)
}

fn tool(
    name: &str,
    description: &str,
    properties: Value,
    required: &[&str],
    read_only: bool,
) -> Value {
    let mut props = properties;
    if let Some(obj) = props.as_object_mut() {
        obj.insert(
            "session_id".into(),
            json!({"type": "string", "description": "Named session (default: \"default\")"}),
        );
    }
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "x-schema-version": 1,
            "properties": props,
            "required": required,
            "additionalProperties": true,
        },
        "annotations": {
            "readOnlyHint": read_only,
            "destructiveHint": false,
            "openWorldHint": false,
        },
    })
}

fn s(description: &str) -> Value {
    json!({"type": "string", "description": description})
}

fn u(description: &str) -> Value {
    json!({"type": "integer", "minimum": 0, "description": description})
}

fn b(description: &str) -> Value {
    json!({"type": "boolean", "description": description})
}

/// The tool catalog. Names and arguments mirror the rm-session
/// dispatch contract 1:1.
pub fn tool_definitions() -> Vec<Value> {
    vec![
        tool("project_open", "Open a project directory or .ron file in the session", json!({"path": s("Project path inside the workspace root")}), &["path"], false),
        tool("project_create", "Create a new scaffold project (refuses a non-empty directory) and open it", json!({"path": s("New project directory"), "name": s("Project name")}), &["path"], false),
        tool("project_close", "Close the open project; dirty sessions need confirm_discard", json!({"confirm_discard": b("Discard unsaved changes")}), &[], false),
        tool("project_state", "Session state: summary (default) or full project model", json!({"mode": {"type": "string", "enum": ["summary", "full"]}}), &[], true),
        tool("project_validate", "Structural + asset validation report for the open project", json!({}), &[], true),
        tool("project_save", "Atomically save the project back to its RON file", json!({}), &[], false),
        tool("project_save_as", "Save into another directory; copy_assets copies referenced asset files", json!({"path": s("Target directory"), "copy_assets": b("Copy referenced assets")}), &["path"], false),
        tool("scene_summary", "Objects, characters, camera, layers and counts", json!({}), &[], true),
        tool("timeline_summary", "Action/audio/dialogue/layer tracks with overlap warnings", json!({}), &[], true),
        tool("asset_list", "Referenced assets with existence, size and SHA-256", json!({}), &[], true),
        tool("asset_inspect", "Inspect a GLB/glTF asset: joints, clips, meshes, materials", json!({"path": s("Asset path inside the workspace root")}), &["path"], true),
        tool("examples_list", "List example projects under a root directory", json!({"root": s("Examples root (default projects/examples)")}), &[], true),
        tool("edit_apply", "Apply one typed edit (see docs/MCP.md for the Edit JSON shapes); validated before commit", json!({"edit": {"type": "object", "description": "Typed edit, e.g. {\"type\":\"moveDialogue\",\"index\":0,\"start_frame\":30}"}}), &["edit"], false),
        tool("edit_apply_batch", "Apply typed edits atomically as one undo step; any failure leaves state untouched", json!({"edits": {"type": "array", "items": {"type": "object"}}}), &["edits"], false),
        tool("undo", "Undo the last edit or batch", json!({}), &[], false),
        tool("redo", "Redo the last undone edit", json!({}), &[], false),
        tool("selection_set", "Set the session selection (kind: object|character|layer|action|audio|dialogue|cue)", json!({"kind": s("Selection kind"), "id": s("Entity id or index")}), &["kind", "id"], false),
        tool("playhead_set", "Move the session playhead to an exact frame", json!({"frame": u("Frame number")}), &["frame"], false),
        tool("preview_frame", "Render one exact frame; returns an MCP image block plus metadata", json!({"frame": u("Frame (default: playhead)"), "force_fallback_adapter": b("Force software adapter"), "render_profile": {"type": "string", "enum": ["preview", "standard", "film"]}}), &[], true),
        tool("preview_start", "Start a cancellable asynchronous preview job", json!({"frame": u("Frame (default: playhead)"), "force_fallback_adapter": b("Force software adapter")}), &[], false),
        tool("render_frames", "Start a job rendering a frame range to PNGs plus render-manifest.json", json!({"output": s("Output directory"), "start_frame": u("First frame"), "end_frame": u("End frame (exclusive)"), "force_fallback_adapter": b("Force software adapter"), "render_profile": {"type": "string", "enum": ["preview", "standard", "film"]}}), &["output"], false),
        tool("export_mp4", "Start an MP4 export job (audio mix + frames + FFmpeg + probe validation); poll job_status", json!({"output": s("Output .mp4 path"), "quality": {"type": "string", "enum": ["draft", "standard", "high"]}, "keep_frames": b("Keep rendered frames"), "confirm_overwrite": b("Replace existing output"), "force_fallback_adapter": b("Force software adapter"), "render_profile": {"type": "string", "enum": ["preview", "standard", "film"]}, "codec": {"type": "string", "enum": ["h264", "hevc", "av1"]}, "loudnorm": b("Loudness normalization (two-pass loudnorm)")}), &["output"], false),
        tool("job_status", "Job status, progress, result or structured error", json!({"job_id": s("Job id from a start call")}), &["job_id"], true),
        tool("job_cancel", "Request cooperative cancellation of a running job", json!({"job_id": s("Job id")}), &["job_id"], false),
        tool("preview_cancel", "Alias of job_cancel for preview jobs", json!({"job_id": s("Job id")}), &["job_id"], false),
        tool("job_events", "Session event log plus current job progress snapshots", json!({}), &[], true),
        tool("subtitles_export", "Export subtitles as SRT, VTT or JSON", json!({"output": s("Output file"), "format": {"type": "string", "enum": ["srt", "vtt", "json"]}, "confirm_overwrite": b("Replace existing output")}), &["output"], false),
        tool("audio_mix", "Mix the project audio timeline to a deterministic WAV", json!({"output": s("Output .wav path"), "confirm_overwrite": b("Replace existing output")}), &["output"], false),
        tool("audio_analyze", "Peak/RMS/clipping analysis of the project audio mix", json!({}), &[], true),
        // Wave 5: collaboration & ecosystem.
        tool("comments_list", "List review comments from the open project's comments.json sidecar (filter status open|resolved, author, assignee) plus approvals", json!({"status": {"type": "string", "enum": ["open", "resolved"]}, "author": s("Filter by author"), "assignee": s("Filter by assignee")}), &[], true),
        tool("comment_add", "Add a review comment anchored to a frame, entity UID, and/or frame range; @mentions are parsed", json!({"author": s("Comment author"), "body": s("Comment text"), "frame": u("Anchor frame"), "entity_uid": s("Anchor entity UID"), "range_start": u("Anchor range start frame"), "range_end": u("Anchor range end frame"), "assignee": s("Assignee")}), &["author", "body"], false),
        tool("comment_reply", "Reply to a review comment", json!({"id": s("Comment id"), "author": s("Reply author"), "body": s("Reply text")}), &["id", "author", "body"], false),
        tool("comment_resolve", "Resolve a review comment (idempotent)", json!({"id": s("Comment id"), "author": s("Resolver")}), &["id", "author"], false),
        tool("comment_reopen", "Reopen a resolved review comment", json!({"id": s("Comment id")}), &["id"], false),
        tool("comment_assign", "Assign or unassign (assignee null) a review comment", json!({"id": s("Comment id"), "assignee": {"type": ["string", "null"]}}), &["id"], false),
        tool("review_report", "Markdown review report: approvals, open and resolved comments with frame timecodes", json!({}), &[], true),
        tool("approval_set", "Record an approval verdict (approved|changes_requested) for the project or a scene scope", json!({"author": s("Reviewer"), "state": {"type": "string", "enum": ["approved", "changes_requested"]}, "scope": s("project (default) or scene id/UID"), "note": s("Optional note")}), &["author", "state"], false),
        tool("approvals_list", "List approval verdicts for the open project", json!({}), &[], true),
        tool("project_diff", "Entity-level diff: open project vs other_path, or path_a vs path_b; structured JSON plus human text", json!({"other_path": s("Other project inside the workspace root"), "path_a": s("Before project"), "path_b": s("After project")}), &[], true),
        tool("subtitles_list", "Subtitle cues with frame and second timings (dialogue + explicit cues)", json!({}), &[], true),
        tool("templates_list", "List project templates under a root (default templates/)", json!({"root": s("Templates root inside the workspace")}), &[], true),
        tool("template_validate", "Validate one template (template_id) or all templates under the root", json!({"template_id": s("Template id"), "root": s("Templates root")}), &[], true),
        tool("template_instantiate", "Instantiate a template into a new empty destination with variable overrides; result is validated", json!({"template_id": s("Template id"), "dest": s("Destination directory inside the workspace"), "variables": {"type": "object", "description": "Variable name -> string value"}, "root": s("Templates root")}), &["template_id", "dest"], false),
        tool("plugins_list", "Discover plugins (project plugins/ shadows workspace plugins/) with enable state and manifest warnings", json!({}), &[], true),
        tool("plugin_enable", "Enable a plugin in the registry", json!({"id": s("Plugin id")}), &["id"], false),
        tool("plugin_disable", "Disable a plugin in the registry (refused at run time)", json!({"id": s("Plugin id")}), &["id"], false),
        tool("plugin_run", "Run a capability-gated subprocess plugin against the open project; undeclared session commands are denied and audit-logged", json!({"id": s("Plugin id"), "args": {"type": "object", "description": "Plugin args object"}, "timeout_seconds": u("Run timeout (default 30)")}), &["id"], false),
        // Wave 7: RMScript. Wave 8: VM runtime + debugger.
        tool("script_run", "Run RMScript source against the open project on the bytecode VM (engine: vm|interpreter): deterministic, capability-scoped (capabilities array narrows read/write/export/query grants; max_steps/deadline_ms/max_heap_bytes/max_stack bound the run; modules map provides importable packages; profile returns instruction counts); scene builtins collect typed edits applied atomically as one undo step; dry_run collects without applying; read-only servers may run query-only scripts", json!({"source": s("RMScript source code"), "dry_run": b("Collect edits without applying them"), "engine": {"type": "string", "enum": ["vm", "interpreter"]}, "capabilities": {"type": "array", "items": {"type": "string", "enum": ["read", "write", "export", "query"]}}, "max_steps": u("Instruction budget"), "deadline_ms": u("Wall-clock deadline"), "max_heap_bytes": u("Heap allocation budget"), "max_stack": u("Operand stack budget"), "profile": b("Return execution profile"), "modules": {"type": "object", "description": "Importable modules: name -> {source, capabilities}"}}), &["source"], false),
        tool("script_diagnostics", "RMScript diagnostics with stable codes and spans, plus document symbols, without running the script", json!({"source": s("RMScript source code")}), &["source"], true),
        tool("script_compile", "Compile RMScript to bytecode and return the disassembly with source spans", json!({"source": s("RMScript source code")}), &["source"], true),
        tool("script_debug_start", "Start an RMScript debug session paused before the first instruction; breakpoints is an array of line numbers; returns debug_id and state (line, call stack, locals)", json!({"source": s("RMScript source code"), "breakpoints": {"type": "array", "items": {"type": "integer"}}, "capabilities": {"type": "array", "items": {"type": "string"}}, "modules": {"type": "object"}}), &["source"], false),
        tool("script_debug_step", "Advance a debug session: mode into|over|out|continue; pauses at breakpoints; returns state", json!({"debug_id": s("Debug session id"), "mode": {"type": "string", "enum": ["into", "over", "out", "continue"]}}), &["debug_id"], false),
        tool("script_debug_state", "Read debug session state; optionally replace breakpoints first", json!({"debug_id": s("Debug session id"), "breakpoints": {"type": "array", "items": {"type": "integer"}}}), &["debug_id"], true),
        tool("script_debug_watch", "Evaluate a read-only watch expression in the innermost debug frame (write capability revoked during evaluation)", json!({"debug_id": s("Debug session id"), "expression": s("RMScript expression")}), &["debug_id", "expression"], true),
        tool("script_debug_stop", "Stop a debug session; with apply=true and a finished run, collected edits land as one atomic batch (write capability required)", json!({"debug_id": s("Debug session id"), "apply": b("Apply collected edits")}), &["debug_id"], false),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> McpServer {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut config = SessionConfig::new(root);
        config.force_fallback_adapter = true;
        McpServer::new(SessionManager::new(config).expect("manager"))
    }

    fn call(server: &mut McpServer, line: &str) -> Vec<Value> {
        server.handle_line(line)
    }

    #[test]
    fn initialize_negotiates_protocol() {
        let mut server = server();
        let out = call(
            &mut server,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
        );
        let response = out.last().expect("response");
        assert_eq!(response["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(
            response["result"]["serverInfo"]["name"],
            "rustmotion-studio"
        );
        let out = call(
            &mut server,
            r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
        );
        assert_eq!(
            out.last().expect("response")["result"]["protocolVersion"],
            SUPPORTED_PROTOCOL_VERSIONS[0]
        );
    }

    #[test]
    fn malformed_and_unknown_method_are_jsonrpc_errors() {
        let mut server = server();
        let out = call(&mut server, "this is not json");
        assert_eq!(out[0]["error"]["code"], -32700);
        let out = call(
            &mut server,
            r#"{"jsonrpc":"2.0","id":7,"method":"no/such","params":{}}"#,
        );
        assert_eq!(out.last().expect("response")["error"]["code"], -32601);
        assert_eq!(out.last().expect("response")["id"], 7);
    }

    #[test]
    fn tools_list_and_unknown_tool() {
        let mut server = server();
        let out = call(
            &mut server,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#,
        );
        let tools = out.last().expect("response")["result"]["tools"]
            .as_array()
            .expect("tools array")
            .clone();
        assert!(tools.len() >= 28, "tool catalog: {}", tools.len());
        assert!(tools.iter().any(|t| t["name"] == "preview_frame"));
        let out = call(
            &mut server,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#,
        );
        let result = &out.last().expect("response")["result"];
        assert_eq!(result["isError"], true);
        assert_eq!(result["structuredContent"]["error"]["code"], "unknown_tool");
    }
}
