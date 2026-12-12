//! Capability-gated subprocess plugins.
//!
//! A plugin is a directory with `plugin.json`:
//!
//! ```json
//! {
//!   "id": "subtitle-lint", "name": "Subtitle Lint",
//!   "version": "0.1.0", "api_version": 1,
//!   "capabilities": ["read"],
//!   "entry": ["python3", "subtitle_lint.py"]
//! }
//! ```
//!
//! The host spawns `entry` (working directory = plugin dir) and
//! speaks newline-delimited JSON-RPC over stdio. The host sends
//! one request, `{"id":1,"method":"run","params":{"project_dir":
//! …, "args": …}}`. While running, the plugin may call back with
//! `{"id":n,"method":"session_command","params":{"command":…,
//! "args":{…}}}`; the host executes the command through the
//! caller's session callback **only if the plugin's declared
//! capabilities allow that command** (see
//! [`required_capability`]), otherwise it answers with a
//! structured `capability_denied` error and audit-logs the
//! attempt. The plugin finishes by answering request `1` with a
//! result or an error. A timeout kills the process.
//!
//! Isolation honesty: this is a subprocess plus a capability
//! gate on the *session API*, not an OS sandbox. A plugin runs
//! with the user's full filesystem/network access if it chooses
//! to ignore the protocol — the gate protects the project model
//! from undeclared writes through RustMotion, it does not make
//! untrusted code safe. Only run plugins you trust; the
//! capability list is a contract and an audit trail, not a jail.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{append_audit, invalid, io, read_json, write_json_pretty, CollabError, CollabResult};

pub const PLUGIN_MANIFEST_NAME: &str = "plugin.json";
/// Plugin protocol version this host speaks. Manifests declaring
/// a different `api_version` are listed with a warning and
/// refused at run time.
pub const PLUGIN_API_VERSION: u32 = 1;
/// Default plugin run timeout.
pub const DEFAULT_PLUGIN_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_LINE_BYTES: usize = 1024 * 1024;
const MAX_STDERR_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginCapability {
    Read,
    Write,
    Export,
}

impl PluginCapability {
    pub fn as_str(&self) -> &'static str {
        match self {
            PluginCapability::Read => "read",
            PluginCapability::Write => "write",
            PluginCapability::Export => "export",
        }
    }

    pub fn parse(text: &str) -> CollabResult<PluginCapability> {
        match text {
            "read" => Ok(PluginCapability::Read),
            "write" => Ok(PluginCapability::Write),
            "export" => Ok(PluginCapability::Export),
            other => Err(invalid(format!(
                "unknown plugin capability '{other}' (read|write|export)"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: u32,
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
    /// Command array: program + arguments, spawned directly
    /// (no shell). Relative program paths resolve against the
    /// plugin directory (the child's working directory).
    pub entry: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PluginInfo {
    #[serde(flatten)]
    pub manifest: PluginManifest,
    /// Plugin directory path as discovered.
    pub dir: String,
    /// Which discovery root it came from (first root wins on
    /// duplicate ids, so project plugins shadow repo plugins
    /// when the project root is passed first).
    pub source: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PluginDiscovery {
    pub plugins: Vec<PluginInfo>,
    /// Manifests that failed to parse/validate, named by path.
    /// One broken plugin never hides the rest.
    pub warnings: Vec<String>,
}

/// Persisted enable/disable state. Plugins are enabled by
/// default; the registry only records disabled ids.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginRegistry {
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled: Vec<String>,
}

impl Default for PluginRegistry {
    fn default() -> Self {
        PluginRegistry {
            schema_version: 1,
            disabled: Vec::new(),
        }
    }
}

pub fn load_registry(path: &Path) -> CollabResult<PluginRegistry> {
    if !path.is_file() {
        return Ok(PluginRegistry::default());
    }
    read_json(path)
}

/// Enable or disable a plugin id in the registry file (created
/// if needed, written atomically).
pub fn set_plugin_enabled(path: &Path, id: &str, enabled: bool) -> CollabResult<PluginRegistry> {
    if id.trim().is_empty() {
        return Err(invalid("plugin id must not be empty"));
    }
    let mut registry = load_registry(path)?;
    registry.disabled.retain(|d| d != id);
    if !enabled {
        registry.disabled.push(id.to_string());
        registry.disabled.sort();
    }
    write_json_pretty(path, &registry)?;
    Ok(registry)
}

fn check_manifest(dir: &Path, manifest: &PluginManifest) -> CollabResult<()> {
    for (field, value) in [
        ("id", &manifest.id),
        ("name", &manifest.name),
        ("version", &manifest.version),
    ] {
        if value.trim().is_empty() {
            return Err(invalid(format!(
                "plugin manifest {} has an empty '{field}'",
                dir.display()
            )));
        }
    }
    if manifest.entry.is_empty() || manifest.entry[0].trim().is_empty() {
        return Err(invalid(format!(
            "plugin '{}' has an empty entry command",
            manifest.id
        )));
    }
    Ok(())
}

/// Discover plugins under each root in `roots` (priority order:
/// first root wins on duplicate ids). Missing roots are skipped
/// silently (a project without a `plugins/` directory is
/// normal); broken manifests land in `warnings`.
pub fn discover_plugins(roots: &[PathBuf], registry_path: &Path) -> CollabResult<PluginDiscovery> {
    let registry = load_registry(registry_path)?;
    let mut plugins: Vec<PluginInfo> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let entries = match std::fs::read_dir(root) {
            Ok(entries) => entries,
            Err(e) => {
                warnings.push(format!("cannot read {}: {e}", root.display()));
                continue;
            }
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.join(PLUGIN_MANIFEST_NAME).is_file())
            .collect();
        dirs.sort();
        for dir in dirs {
            let manifest: PluginManifest = match read_json(&dir.join(PLUGIN_MANIFEST_NAME)) {
                Ok(manifest) => manifest,
                Err(e) => {
                    warnings.push(e.to_string());
                    continue;
                }
            };
            if let Err(e) = check_manifest(&dir, &manifest) {
                warnings.push(e.to_string());
                continue;
            }
            if manifest.api_version != PLUGIN_API_VERSION {
                warnings.push(format!(
                    "plugin '{}' declares api_version {} but this host speaks {}; it will be refused at run time",
                    manifest.id, manifest.api_version, PLUGIN_API_VERSION
                ));
            }
            if plugins.iter().any(|p| p.manifest.id == manifest.id) {
                continue;
            }
            let enabled = !registry.disabled.contains(&manifest.id);
            plugins.push(PluginInfo {
                manifest,
                dir: dir.display().to_string(),
                source: root.display().to_string(),
                enabled,
            });
        }
    }
    plugins.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    Ok(PluginDiscovery { plugins, warnings })
}

/// Map a plugin-facing command name (alias or canonical session
/// command) to the canonical session command. `None` = the
/// command is not available to plugins at all (fail closed:
/// e.g. `plugin_run` itself, `project_open`, `project_close`).
pub fn canonical_command(command: &str) -> Option<&'static str> {
    Some(match command {
        // Friendly aliases named in the Wave 5 brief.
        "state" => "project_state",
        "validate" => "project_validate",
        "diff" => "project_diff",
        "edit" => "edit_apply",
        "export" => "export_mp4",
        "render" => "render_frames",
        // Canonical session commands.
        "project_state" => "project_state",
        "project_validate" => "project_validate",
        "scene_summary" => "scene_summary",
        "timeline_summary" => "timeline_summary",
        "asset_list" => "asset_list",
        "subtitles_list" => "subtitles_list",
        "comments_list" => "comments_list",
        "review_report" => "review_report",
        "approvals_list" => "approvals_list",
        "project_diff" => "project_diff",
        "templates_list" => "templates_list",
        "template_validate" => "template_validate",
        "plugins_list" => "plugins_list",
        "job_status" => "job_status",
        "audio_analyze" => "audio_analyze",
        "edit_apply" => "edit_apply",
        "edit_apply_batch" => "edit_apply_batch",
        "undo" => "undo",
        "redo" => "redo",
        "comment_add" => "comment_add",
        "comment_reply" => "comment_reply",
        "comment_resolve" => "comment_resolve",
        "comment_reopen" => "comment_reopen",
        "comment_assign" => "comment_assign",
        "approval_set" => "approval_set",
        "project_save" => "project_save",
        "project_save_as" => "project_save_as",
        "template_instantiate" => "template_instantiate",
        "export_mp4" => "export_mp4",
        "render_frames" => "render_frames",
        "preview_frame" => "preview_frame",
        "preview_start" => "preview_start",
        "subtitles_export" => "subtitles_export",
        "audio_mix" => "audio_mix",
        _ => return None,
    })
}

/// Capability a plugin must declare to call `command`.
/// Read: state/validate/comments_list/diff and other inspection.
/// Write: edit/comment_add and other mutations. Export:
/// export/render and artifact-producing commands.
pub fn required_capability(command: &str) -> Option<PluginCapability> {
    let canonical = canonical_command(command)?;
    Some(match canonical {
        "project_state" | "project_validate" | "scene_summary" | "timeline_summary"
        | "asset_list" | "subtitles_list" | "comments_list" | "review_report"
        | "approvals_list" | "project_diff" | "templates_list" | "template_validate"
        | "plugins_list" | "job_status" | "audio_analyze" => PluginCapability::Read,
        "edit_apply"
        | "edit_apply_batch"
        | "undo"
        | "redo"
        | "comment_add"
        | "comment_reply"
        | "comment_resolve"
        | "comment_reopen"
        | "comment_assign"
        | "approval_set"
        | "project_save"
        | "project_save_as"
        | "template_instantiate" => PluginCapability::Write,
        "export_mp4" | "render_frames" | "preview_frame" | "preview_start" | "subtitles_export"
        | "audio_mix" => PluginCapability::Export,
        _ => return None,
    })
}

/// Structured error a session callback returns to the plugin.
#[derive(Debug, Clone, Serialize)]
pub struct CallbackError {
    pub code: String,
    pub message: String,
}

impl CallbackError {
    pub fn new(code: &str, message: impl Into<String>) -> CallbackError {
        CallbackError {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DeniedCall {
    pub command: String,
    /// Capability the command required, or `"none"` when the
    /// command is not available to plugins at all.
    pub required_capability: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PluginRunOutcome {
    pub plugin_id: String,
    pub result: Value,
    /// Session commands the plugin called (allowed ones).
    pub calls: usize,
    /// Calls refused by the capability gate, in order. The
    /// plugin still receives the structured denial and may
    /// finish normally — a denial is not a host failure.
    pub denied_calls: Vec<DeniedCall>,
}

/// Audit sink for denied calls: `(audit_log_path, session_id)`.
/// The caller audits the run itself (the session dispatch does);
/// the host audits every denial as it happens, so a plugin that
/// later hangs still leaves its denial trail.
pub type AuditSink<'a> = Option<(&'a Path, &'a str)>;

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Run one plugin against an open project.
///
/// `callback` executes an allowed canonical session command with
/// JSON args. It is only invoked after the capability gate
/// passes. `timeout` bounds the whole run; on expiry the child
/// is killed and [`CollabError::Timeout`] returned.
pub fn run_plugin(
    plugin: &PluginInfo,
    project_dir: &Path,
    args: &Value,
    timeout: Duration,
    audit: AuditSink<'_>,
    callback: &mut dyn FnMut(&str, &Value) -> Result<Value, CallbackError>,
) -> CollabResult<PluginRunOutcome> {
    let manifest = &plugin.manifest;
    if !plugin.enabled {
        return Err(CollabError::CapabilityDenied(format!(
            "plugin '{}' is disabled in the registry",
            manifest.id
        )));
    }
    if manifest.api_version != PLUGIN_API_VERSION {
        return Err(invalid(format!(
            "plugin '{}' declares api_version {} but this host speaks {}",
            manifest.id, manifest.api_version, PLUGIN_API_VERSION
        )));
    }
    let (program, program_args) = manifest.entry.split_first().ok_or_else(|| {
        invalid(format!(
            "plugin '{}' has an empty entry command",
            manifest.id
        ))
    })?;
    let mut child = Command::new(program)
        .args(program_args)
        .current_dir(&plugin.dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            io(
                &format!(
                    "cannot spawn plugin '{}' entry {:?}",
                    manifest.id, manifest.entry
                ),
                e,
            )
        })?;

    let mut stdin = match child.stdin.take() {
        Some(stdin) => stdin,
        None => {
            kill(&mut child);
            return Err(CollabError::Plugin("plugin stdin unavailable".into()));
        }
    };
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            kill(&mut child);
            return Err(CollabError::Plugin("plugin stdout unavailable".into()));
        }
    };
    // Drain stderr on a thread (capped) so a chatty plugin
    // cannot deadlock on a full pipe.
    let stderr_thread = child.stderr.take().map(|mut stderr| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                match stderr.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        if buf.len() < MAX_STDERR_BYTES {
                            let take = n.min(MAX_STDERR_BYTES - buf.len());
                            buf.extend_from_slice(&chunk[..take]);
                        }
                    }
                    Err(_) => break,
                }
            }
            String::from_utf8_lossy(&buf).into_owned()
        })
    });
    // Read stdout lines on a thread so the host can enforce the
    // timeout with recv_timeout instead of blocking forever.
    let (line_tx, line_rx) = mpsc::channel::<Result<String, String>>();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if line.len() > MAX_LINE_BYTES {
                        let _ = line_tx.send(Err(format!(
                            "plugin sent a line over the {MAX_LINE_BYTES}-byte cap"
                        )));
                        break;
                    }
                    if line_tx.send(Ok(line)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = line_tx.send(Err(format!("cannot read plugin stdout: {e}")));
                    break;
                }
            }
        }
    });

    let deadline = Instant::now() + timeout;
    let run_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "run",
        "params": {
            "project_dir": project_dir.display().to_string(),
            "args": args,
        },
    });
    if writeln!(stdin, "{run_request}").is_err() || stdin.flush().is_err() {
        kill(&mut child);
        return Err(CollabError::Plugin(format!(
            "plugin '{}' closed stdin before the run request",
            manifest.id
        )));
    }

    let mut calls = 0usize;
    let mut denied_calls: Vec<DeniedCall> = Vec::new();
    let outcome = loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break Err(CollabError::Timeout(format!(
                "plugin '{}' exceeded its {}s timeout and was killed",
                manifest.id,
                timeout.as_secs()
            )));
        }
        let line = match line_rx.recv_timeout(remaining) {
            Ok(Ok(line)) => line,
            Ok(Err(message)) => break Err(CollabError::Plugin(message)),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                break Err(CollabError::Timeout(format!(
                    "plugin '{}' exceeded its {}s timeout and was killed",
                    manifest.id,
                    timeout.as_secs()
                )));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break Err(CollabError::Plugin(format!(
                    "plugin '{}' exited without answering the run request",
                    manifest.id
                )));
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let message: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(e) => {
                break Err(CollabError::Plugin(format!(
                    "plugin '{}' sent non-JSON on stdout: {e}",
                    manifest.id
                )));
            }
        };
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        if method == "session_command" {
            let id = message.get("id").cloned().unwrap_or(Value::Null);
            let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
            let command = params
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let command_args = params.get("args").cloned().unwrap_or_else(|| json!({}));
            let response = match required_capability(&command) {
                Some(required) if manifest.capabilities.contains(&required) => {
                    // canonical_command is Some whenever
                    // required_capability is.
                    let canonical = canonical_command(&command).unwrap_or("");
                    calls += 1;
                    match callback(canonical, &command_args) {
                        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
                        Err(error) => json!({
                            "jsonrpc": "2.0", "id": id,
                            "error": {"code": error.code, "message": error.message},
                        }),
                    }
                }
                required => {
                    let required_label = required
                        .map(|c| c.as_str().to_string())
                        .unwrap_or_else(|| "none".to_string());
                    if let Some((audit_path, session_id)) = audit {
                        append_audit(
                            audit_path,
                            session_id,
                            &format!("plugin:{}:session_command", manifest.id),
                            &json!({"command": command, "args": command_args}),
                            "error:capability_denied",
                        );
                    }
                    denied_calls.push(DeniedCall {
                        command: command.clone(),
                        required_capability: required_label.clone(),
                    });
                    let detail = if required.is_some() {
                        format!(
                            "plugin '{}' did not declare the '{required_label}' capability required by '{command}'",
                            manifest.id
                        )
                    } else {
                        format!("command '{command}' is not available to plugins")
                    };
                    json!({
                        "jsonrpc": "2.0", "id": id,
                        "error": {"code": "capability_denied", "message": detail},
                    })
                }
            };
            if writeln!(stdin, "{response}").is_err() || stdin.flush().is_err() {
                break Err(CollabError::Plugin(format!(
                    "plugin '{}' closed stdin mid-run",
                    manifest.id
                )));
            }
            continue;
        }
        // Anything else must be the answer to request id 1.
        if message.get("id") == Some(&json!(1)) {
            if let Some(error) = message.get("error") {
                let code = error.get("code").map(|c| c.to_string()).unwrap_or_default();
                let text = error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("plugin reported an error");
                break Err(CollabError::Plugin(format!(
                    "plugin '{}' failed ({code}): {text}",
                    manifest.id
                )));
            }
            let result = message.get("result").cloned().unwrap_or(Value::Null);
            break Ok(PluginRunOutcome {
                plugin_id: manifest.id.clone(),
                result,
                calls,
                denied_calls,
            });
        }
        break Err(CollabError::Plugin(format!(
            "plugin '{}' sent an unexpected message (method '{method}')",
            manifest.id
        )));
    };

    // Close stdin and give the child a short grace period to
    // exit; a plugin that lingers after answering is killed.
    drop(stdin);
    let grace_deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= grace_deadline {
                    kill(&mut child);
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                kill(&mut child);
                break;
            }
        }
    }
    let stderr_text = stderr_thread
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default();
    match outcome {
        Ok(outcome) => Ok(outcome),
        Err(error) => {
            let tail = stderr_text.trim();
            if tail.is_empty() {
                Err(error)
            } else {
                let tail: String = tail
                    .chars()
                    .rev()
                    .take(500)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                Err(match error {
                    CollabError::Timeout(message) => {
                        CollabError::Timeout(format!("{message}; stderr tail: {tail}"))
                    }
                    other => CollabError::Plugin(format!("{other}; stderr tail: {tail}")),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unix_now;

    fn repo_plugins() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins")
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rm-collab-plugins-{tag}-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn capability_mapping_fails_closed() {
        assert_eq!(required_capability("state"), Some(PluginCapability::Read));
        assert_eq!(
            required_capability("comments_list"),
            Some(PluginCapability::Read)
        );
        assert_eq!(required_capability("diff"), Some(PluginCapability::Read));
        assert_eq!(required_capability("edit"), Some(PluginCapability::Write));
        assert_eq!(
            required_capability("comment_add"),
            Some(PluginCapability::Write)
        );
        assert_eq!(
            required_capability("export"),
            Some(PluginCapability::Export)
        );
        assert_eq!(
            required_capability("render"),
            Some(PluginCapability::Export)
        );
        // No nested plugins, no project switching, no unknowns.
        assert_eq!(required_capability("plugin_run"), None);
        assert_eq!(required_capability("project_open"), None);
        assert_eq!(required_capability("rm_rf"), None);
    }

    #[test]
    fn subtitle_lint_runs_and_write_is_denied() {
        let root = temp_dir("lint");
        let registry = root.join("registry.json");
        let discovery = discover_plugins(&[repo_plugins()], &registry).expect("discover");
        let plugin = discovery
            .plugins
            .iter()
            .find(|p| p.manifest.id == "subtitle-lint")
            .expect("subtitle-lint discovered")
            .clone();
        assert_eq!(plugin.manifest.capabilities, [PluginCapability::Read]);
        assert!(plugin.enabled);

        // Fake session: subtitles_list returns one long, fast cue;
        // anything else must never reach the callback.
        let audit = root.join("audit.jsonl");
        let mut callback = |command: &str, _args: &Value| -> Result<Value, CallbackError> {
            match command {
                "subtitles_list" => Ok(json!({
                    "fps": 30,
                    "cues": [
                        {"start_frame": 0, "end_frame": 30, "start_seconds": 0.0,
                         "end_seconds": 1.0, "language": "en",
                         "text": "This subtitle line is far too long for one second of screen time"},
                        {"start_frame": 60, "end_frame": 150, "start_seconds": 2.0,
                         "end_seconds": 5.0, "language": "bn", "text": "ঠিক আছে"},
                    ],
                })),
                other => Err(CallbackError::new(
                    "unexpected",
                    format!("callback must not see '{other}'"),
                )),
            }
        };
        let outcome = run_plugin(
            &plugin,
            &root,
            &json!({"try_write": true}),
            Duration::from_secs(20),
            Some((&audit, "test")),
            &mut callback,
        )
        .expect("plugin run");
        assert_eq!(outcome.calls, 1);
        assert_eq!(outcome.denied_calls.len(), 1);
        assert_eq!(outcome.denied_calls[0].command, "comment_add");
        assert_eq!(outcome.denied_calls[0].required_capability, "write");
        let findings = outcome.result["findings"]
            .as_array()
            .expect("findings array");
        assert!(!findings.is_empty(), "lint must flag the long fast cue");
        assert_eq!(outcome.result["write_attempt"], "denied");
        // The denial was audit-logged.
        let audit_text = std::fs::read_to_string(&audit).expect("audit log");
        assert!(audit_text.contains("capability_denied"), "{audit_text}");

        // Disabled plugins are refused before spawn.
        set_plugin_enabled(&registry, "subtitle-lint", false).expect("disable");
        let discovery = discover_plugins(&[repo_plugins()], &registry).expect("rediscover");
        let disabled = discovery
            .plugins
            .iter()
            .find(|p| p.manifest.id == "subtitle-lint")
            .expect("still listed")
            .clone();
        assert!(!disabled.enabled);
        let err = run_plugin(
            &disabled,
            &root,
            &json!({}),
            Duration::from_secs(5),
            None,
            &mut callback,
        )
        .expect_err("disabled refused");
        assert_eq!(err.code(), "capability_denied");
        let _ = std::fs::remove_dir_all(&root);
    }
}
