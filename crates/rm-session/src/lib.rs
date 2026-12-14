//! Live control plane for RustMotion Studio (10,000-item program,
//! Wave 1; execution-plan Phase 1).
//!
//! `rm-editor-bridge` owns the editing operations on one open
//! project. This crate is the session layer above it that both
//! the MCP server (`rm-mcp`) and, later, the editor UI drive:
//!
//! - named sessions, each with an open project, playhead,
//!   selection, dirty state and undo/redo (via the bridge),
//! - typed commands dispatched by name with JSON arguments —
//!   the exact contract the MCP tools expose,
//! - asynchronous jobs (preview / render / export) with progress,
//!   cooperative cancellation and stable IDs,
//! - a workspace-root capability scope: every file operation is
//!   canonicalized and rejected if it escapes the root,
//! - read/write/export capability scopes per server,
//! - an append-only audit log (JSON lines) of every command,
//! - an opt-in crash-recovery journal of successful mutating
//!   commands, replayable after a crash (see `journal`),
//! - structured errors with stable codes and hints (registry
//!   in `error_codes`, mirrored in `docs/ERROR_CODES.md`).
//!
//! Determinism contract: renders remain a pure function of
//! project data + frame + explicit options. Wall-clock time
//! appears only in audit records and job elapsed reporting, never
//! in rendered output.
#![forbid(unsafe_code)]

mod collab;
mod error_codes;
mod journal;
mod registry;
mod scripting;
mod viewport;
mod wave11;
mod wave12;
mod wave13;
mod wave14;
mod wave15;
mod wave18;
mod wave19;
mod wave20;
mod world;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod agent_approval;
pub mod agent_commands;
pub mod agent_coordination;
pub mod agent_critique;
pub mod agent_eval;
pub mod agent_grounding;
pub mod agent_intent;
pub mod agent_planning;
pub mod agent_routing;
pub mod agent_safety;
pub mod partial_session;
pub mod security_audit;
pub mod security_auth;
pub mod security_capability;
pub mod security_injection;
pub mod security_limits;
pub mod security_paths;
pub mod security_redact;
pub mod surface_catalog;
pub mod surface_command;
pub mod surface_docs;
pub mod surface_io;
pub mod surface_matrix;
pub mod surface_script_editor;

// Phase C wiring: pack command surfaces (docs/mega/c-session-cells.md).
pub mod cmdpack_agent;
pub mod cmdpack_common;
pub mod cmdpack_editor;
pub mod cmdpack_index;
pub mod cmdpack_perf;
pub mod cmdpack_pipeline;
pub mod cmdpack_plugin;
pub mod cmdpack_production;
pub mod cmdpack_proof;
pub mod cmdpack_render;
pub mod cmdpack_rig;
pub mod cmdpack_script;
pub mod cmdpack_security;
pub mod cmdpack_trust;
pub mod cmdpack_web;

// Phase D wiring: effect-plan actuators + deep session gates
// (docs/mega/d-act-cells.md, docs/mega/d-deep-cells.md).
pub mod actuator_agent;
pub mod actuator_common;
pub mod actuator_grants;
pub mod actuator_pipeline;
pub mod actuator_production;
pub mod actuator_project;
pub mod bind_delivery_encoder;
pub mod bind_grant_enforcement;
pub mod bind_worker_lease;
pub mod deep_domains;
pub mod deep_session;
pub mod evidence_ab_catalog;
pub mod evidence_ab_validate;

// Phase F wiring: remaining-dimension evidence + real hosts
// (docs/mega/f-ab-cells.md, docs/mega/f-gh-cells.md).
pub mod bind2_encoder_adapter;
pub mod bind2_pack_job_status;
pub mod bind2_server_config;
pub mod evidence2_ab_catalog;
pub mod evidence2_ab_validate;

// Phase G wiring: A+B seeded-envelope models (audited, see
// docs/mega/g-ab-cells.md) + G+H adoption/catalog
// (docs/mega/g-gh-cells.md).
pub mod bind3_pack_job_adoption;
pub mod bind3_ws16_20_catalog;

// Domain G fix phase (docs/mega/fix-g-audit.md): live pack
// state adoption + WS16-20 partial routing (mega/h-gh).
pub mod bind4_live_pack_state;
pub mod bind4_ws16_20_partials;
pub mod evidence3_ab_catalog;
pub mod evidence3_ab_hosts;
pub mod evidence3_ab_models;
pub mod evidence3_ab_validate;

// Domain A fix phase (docs/mega/fix-a-audit.md): Phase H
// per-workstream real proofs (mega/h-a) + write-only
// remaining-dimension engines (mega/w-a), wired in the
// documented order. `domain_a_registry` is the reachable
// registry surface over the write_a profiles/subjects and
// the proof_a partition validator.
pub mod adopt_a_surfaces;
pub mod adopt_a_wave3;
pub mod adopt_ab_wave5;
pub mod adopt_ah_wave9;
pub mod adopt_b_surfaces;
pub mod adopt_c_surfaces;
pub mod adopt_c_wave3;
pub mod adopt_cd_wave5;
pub mod adopt_d50_wave6;
pub mod adopt_d_wave3;
pub mod adopt_e_surfaces;
pub mod adopt_e_wave4;
pub mod adopt_ef_wave5;
pub mod adopt_f_surfaces;
pub mod adopt_f_wave4;
pub mod adopt_final_wave7;
pub mod adopt_g_surfaces;
pub mod adopt_g_wave4;
pub mod adopt_gh_wave5;
pub mod adopt_h_surfaces;
pub mod adopt_h_wave4;
pub mod adopt_plan12_wave8;
pub mod adopt_plan12_wave9;
pub mod adopt_shared_wave8;
pub mod adopt_surfaces_wave6;
pub mod domain_a_registry;
pub mod proof_a_01_05;
pub mod proof_a_06_10;
pub mod proof_a_11_15;
pub mod proof_a_16_20;
pub mod proof_a_common;
pub mod proof_a_validate;
pub mod write_a_01_05;
pub mod write_a_06_10;
pub mod write_a_11_15;
pub mod write_a_16_20;
pub mod write_a_common;

use std::collections::HashMap;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use rm_compositor::{render_global_frame, subtitles};
use rm_core::{Project, RenderProfile};
use rm_editor_bridge::{Edit, EditorError, EditorSession};
use rm_render::{LoadedAssets, Renderer};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub use error_codes::{error_code_info, ErrorCodeInfo, ERROR_CODES};
pub use journal::{
    is_journaled_command, recover_from_journal, JournalEntry, RecoveryError, RecoveryReport,
    EXCLUDED_COMMANDS, JOURNAL_COMMANDS,
};
pub use registry::{
    command_info, ApprovalClass, CapabilityClass, CommandInfo, JournalExclusion, COMMAND_REGISTRY,
};
pub use rm_editor_bridge::{
    base64_encode, inspect_asset, list_examples, ExampleProject, ExportOutcome, ExportProgress,
    InspectReport, PreviewFrame, SessionState, ValidationReport,
};

/// Stable structured error returned by every command. `code` is
/// machine-readable and stable; `message` is human prose; `hint`
/// tells the caller the smallest safe fix when one is known.
#[derive(Debug, Clone, Serialize)]
pub struct StructuredError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    pub details: Value,
}

impl StructuredError {
    pub fn new(code: &str, message: impl Into<String>) -> StructuredError {
        StructuredError {
            code: code.to_string(),
            message: message.into(),
            hint: None,
            details: json!({}),
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> StructuredError {
        self.hint = Some(hint.into());
        self
    }

    pub fn details(mut self, details: Value) -> StructuredError {
        self.details = details;
        self
    }
}

impl std::fmt::Display for StructuredError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for StructuredError {}

impl From<EditorError> for StructuredError {
    fn from(e: EditorError) -> StructuredError {
        let code = match &e {
            EditorError::Project(_) => "project_error",
            EditorError::Edit(_) => "validation_failed",
            EditorError::NoProject => "no_project_open",
            EditorError::Io(_) => "io_error",
            EditorError::Render(_) => "render_failed",
            EditorError::Export(_) => "export_failed",
            EditorError::Asset(_) => "asset_error",
            EditorError::Collab(_) => "collab_error",
            EditorError::Script(_) => "script_error",
        };
        StructuredError::new(code, e.to_string())
    }
}

pub type SessionResult<T> = Result<T, StructuredError>;

fn invalid(message: impl Into<String>) -> StructuredError {
    StructuredError::new("invalid_argument", message)
}

/// Capability scopes granted to this server process. Read covers
/// inspection; write covers edits and saving project files;
/// export covers rendering/encoding and writing artifacts.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Capabilities {
    pub read: bool,
    pub write: bool,
    pub export: bool,
}

impl Default for Capabilities {
    fn default() -> Self {
        Capabilities {
            read: true,
            write: true,
            export: true,
        }
    }
}

impl Capabilities {
    pub fn read_only() -> Capabilities {
        Capabilities {
            read: true,
            write: false,
            export: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// Every file operation must stay inside this root.
    pub workspace_root: PathBuf,
    /// Append-only JSON-lines audit log; `None` disables it
    /// (only sensible in tests).
    pub audit_log: Option<PathBuf>,
    /// Opt-in crash-recovery journal (JSON lines of successful
    /// mutating commands, arguments included); `None` disables
    /// it. The journal contains project content, so it is off
    /// unless explicitly configured — see `journal` module docs
    /// and `docs/ERROR_CODES.md`.
    pub journal_log: Option<PathBuf>,
    pub capabilities: Capabilities,
    /// Force the software (fallback) GPU adapter for previews,
    /// renders and exports — CI sets this for llvmpipe.
    pub force_fallback_adapter: bool,
}

impl SessionConfig {
    pub fn new(workspace_root: PathBuf) -> SessionConfig {
        SessionConfig {
            workspace_root,
            audit_log: None,
            journal_log: None,
            capabilities: Capabilities::default(),
            force_fallback_adapter: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Selection {
    pub kind: String,
    pub id: String,
}

/// One entry in the session event stream. `sequence` is
/// monotonically increasing across the whole manager.
#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub sequence: u64,
    pub session_id: String,
    pub kind: String,
    pub data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobState {
    pub job_id: String,
    pub session_id: String,
    pub kind: String,
    pub status: JobStatus,
    pub stage: String,
    pub frame: u64,
    pub total_frames: u64,
    pub message: String,
    pub started_unix: u64,
    pub elapsed_ms: u64,
    pub progress_sequence: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<StructuredError>,
}

struct JobHandle {
    state: Arc<Mutex<JobState>>,
    cancel: Arc<AtomicBool>,
    last_notified_sequence: u64,
}

impl JobHandle {
    fn snapshot(&self) -> JobState {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        state.elapsed_ms = unix_now()
            .saturating_sub(state.started_unix)
            .saturating_mul(1000);
        state
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

struct Session {
    id: String,
    editor: Option<EditorSession>,
    playhead_frame: u64,
    selection: Option<Selection>,
    jobs: HashMap<String, JobHandle>,
    /// Last script-applied batch, for `script_reload`
    /// (src/scripting.rs). `None` until a script run applies
    /// (or collects) edits in this session.
    script_reload: Option<scripting::ScriptReloadState>,
    /// Phase C pack-command effect plans applied in this
    /// session (cmdpack_*): validated plans recorded verbatim,
    /// in apply order. This is the session state pack applies
    /// mutate today; domain actuators (delivery scheduling,
    /// grants, layout) consume these records as they land —
    /// a recorded plan is never presented as executed I/O.
    pack_records: Vec<Value>,
    /// Phase D actuated pack state (actuator_common): the
    /// typed state the 16 mutating pack commands execute
    /// against (task plans, queued jobs, deliveries, grants,
    /// layout, poses, ...). Hosts consume it; an actuated
    /// plan is state, never presented as executed I/O.
    pack_state: actuator_common::PackState,
    /// Domain G live adoption (bind4): status-2 pack state
    /// derived from `pack_state` on every pack commit and
    /// published beside it in state JSON, so consumers see
    /// leased/completed-capable rows. The legacy field stays
    /// the actuator's mutator target until the full field
    /// swap; this mirror is never presented as that swap.
    adopted_pack_state: bind4_live_pack_state::AdoptedPackState,
}

impl Session {
    fn new(id: &str) -> Session {
        Session {
            id: id.to_string(),
            editor: None,
            playhead_frame: 0,
            selection: None,
            jobs: HashMap::new(),
            script_reload: None,
            pack_records: Vec::new(),
            pack_state: actuator_common::PackState::default(),
            adopted_pack_state: bind4_live_pack_state::AdoptedPackState::new(),
        }
    }

    fn editor(&self) -> SessionResult<&EditorSession> {
        self.editor.as_ref().ok_or_else(|| {
            StructuredError::new("no_project_open", "no project is open in this session")
                .hint("call project_open or project_create first")
        })
    }

    fn editor_mut(&mut self) -> SessionResult<&mut EditorSession> {
        self.editor.as_mut().ok_or_else(|| {
            StructuredError::new("no_project_open", "no project is open in this session")
                .hint("call project_open or project_create first")
        })
    }
}

/// Owns all sessions for one control-plane process (one MCP
/// server, or one editor backend).
pub struct SessionManager {
    root: PathBuf,
    audit_log: Option<PathBuf>,
    journal_log: Option<PathBuf>,
    /// Next journal sequence number (see `journal` module).
    journal_seq: u64,
    capabilities: Capabilities,
    force_fallback_adapter: bool,
    sessions: HashMap<String, Session>,
    /// Live RMScript debug sessions: debug_id -> (owner
    /// session_id, session). Wave 8.
    debug_sessions: HashMap<String, (String, rm_script::DebugSession)>,
    next_debug: u64,
    sequence: u64,
    next_job: u64,
    events: Vec<Event>,
    notified_event_sequence: u64,
}

impl SessionManager {
    pub fn new(config: SessionConfig) -> SessionResult<SessionManager> {
        let root = std::fs::canonicalize(&config.workspace_root).map_err(|e| {
            StructuredError::new(
                "workspace_root_invalid",
                format!(
                    "workspace root {} cannot be resolved: {e}",
                    config.workspace_root.display()
                ),
            )
        })?;
        if let Some(audit) = &config.audit_log {
            if let Some(parent) = audit.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        StructuredError::new(
                            "audit_log_unwritable",
                            format!("cannot create audit log directory: {e}"),
                        )
                    })?;
                }
            }
            // Fail closed at startup if the audit log is not
            // writable, rather than after a mutation.
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(audit)
                .map_err(|e| {
                    StructuredError::new(
                        "audit_log_unwritable",
                        format!("cannot open audit log {}: {e}", audit.display()),
                    )
                })?;
        }
        let journal_seq = match &config.journal_log {
            Some(journal) => journal::prepare_journal(journal)?,
            None => 1,
        };
        Ok(SessionManager {
            root,
            audit_log: config.audit_log,
            journal_log: config.journal_log,
            journal_seq,
            capabilities: config.capabilities,
            force_fallback_adapter: config.force_fallback_adapter,
            sessions: HashMap::new(),
            debug_sessions: HashMap::new(),
            next_debug: 0,
            sequence: 0,
            next_job: 1,
            events: Vec::new(),
            notified_event_sequence: 0,
        })
    }

    pub fn workspace_root(&self) -> &Path {
        &self.root
    }

    pub fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    /// The configured crash-recovery journal, if enabled.
    pub fn journal_log(&self) -> Option<&Path> {
        self.journal_log.as_deref()
    }

    fn session_mut(&mut self, id: &str) -> &mut Session {
        self.sessions
            .entry(id.to_string())
            .or_insert_with(|| Session::new(id))
    }

    fn emit(&mut self, session_id: &str, kind: &str, data: Value) {
        self.sequence += 1;
        self.events.push(Event {
            sequence: self.sequence,
            session_id: session_id.to_string(),
            kind: kind.to_string(),
            data,
        });
        if self.events.len() > 512 {
            let excess = self.events.len() - 512;
            self.events.drain(..excess);
        }
    }

    /// Notifications not yet delivered to the transport: session
    /// events plus job-progress changes, each with a monotonic
    /// sequence. The MCP layer drains these before each response.
    pub fn take_notifications(&mut self) -> Vec<Value> {
        let mut out = Vec::new();
        for event in &self.events {
            if event.sequence > self.notified_event_sequence {
                out.push(json!({
                    "method": format!("rustmotion/{}", event.kind),
                    "params": {
                        "sequence": event.sequence,
                        "session_id": event.session_id,
                        "data": event.data,
                    }
                }));
            }
        }
        self.notified_event_sequence = self.sequence;
        for session in self.sessions.values_mut() {
            for job in session.jobs.values_mut() {
                let snapshot = job.snapshot();
                if snapshot.progress_sequence > job.last_notified_sequence {
                    job.last_notified_sequence = snapshot.progress_sequence;
                    let method = match snapshot.status {
                        JobStatus::Completed => "rustmotion/job_completed",
                        JobStatus::Failed => "rustmotion/job_failed",
                        JobStatus::Cancelled => "rustmotion/job_cancelled",
                        _ => "rustmotion/job_progress",
                    };
                    out.push(json!({
                        "method": method,
                        "params": {
                            "session_id": snapshot.session_id,
                            "job_id": snapshot.job_id,
                            "status": snapshot.status,
                            "stage": snapshot.stage,
                            "frame": snapshot.frame,
                            "total_frames": snapshot.total_frames,
                            "message": snapshot.message,
                            "progress_sequence": snapshot.progress_sequence,
                        }
                    }));
                }
            }
        }
        out
    }

    fn audit(&self, session_id: &str, command: &str, args: &Value, outcome: &str) {
        let Some(path) = &self.audit_log else {
            return;
        };
        let args_digest = {
            let mut hasher = Sha256::new();
            hasher.update(args.to_string().as_bytes());
            hex(&hasher.finalize())
        };
        let record = json!({
            "timestamp_unix": unix_now(),
            "session_id": session_id,
            "command": command,
            "args_sha256": args_digest,
            "outcome": outcome,
        });
        if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(path) {
            let _ = writeln!(file, "{record}");
        }
    }

    /// Resolve a caller-supplied path inside the workspace root.
    /// Relative paths join the root; the result is canonicalized
    /// (nearest existing ancestor for not-yet-created paths, so
    /// symlink escapes are caught) and must stay under the root.
    pub fn resolve_in_root(&self, raw: &str) -> SessionResult<PathBuf> {
        if raw.trim().is_empty() {
            return Err(invalid("path must not be empty"));
        }
        let candidate = if Path::new(raw).is_absolute() {
            PathBuf::from(raw)
        } else {
            self.root.join(raw)
        };
        // Lexically normalize `.` / `..` before touching the fs.
        let mut normalized = PathBuf::new();
        for component in candidate.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    normalized.pop();
                }
                other => normalized.push(other.as_os_str()),
            }
        }
        // Canonicalize the nearest existing ancestor (resolves
        // symlinks), then re-append the non-existing tail.
        let mut ancestor = normalized.clone();
        let mut tail: Vec<std::ffi::OsString> = Vec::new();
        let canonical_ancestor = loop {
            match std::fs::canonicalize(&ancestor) {
                Ok(path) => break path,
                Err(_) => {
                    let Some(name) = ancestor.file_name().map(|n| n.to_os_string()) else {
                        return Err(StructuredError::new(
                            "path_outside_workspace",
                            format!("path {raw} cannot be resolved inside the workspace root"),
                        ));
                    };
                    tail.push(name);
                    if !ancestor.pop() {
                        return Err(StructuredError::new(
                            "path_outside_workspace",
                            format!("path {raw} cannot be resolved inside the workspace root"),
                        ));
                    }
                }
            }
        };
        let mut resolved = canonical_ancestor;
        for part in tail.iter().rev() {
            resolved.push(part);
        }
        if !resolved.starts_with(&self.root) {
            return Err(StructuredError::new(
                "path_outside_workspace",
                format!(
                    "path {raw} resolves to {} which is outside the workspace root {}",
                    resolved.display(),
                    self.root.display()
                ),
            )
            .hint("stay inside the approved workspace root")
            .details(json!({ "path": raw, "workspace_root": self.root.display().to_string() })));
        }
        Ok(resolved)
    }

    fn require(&self, scope: &str) -> SessionResult<()> {
        let granted = match scope {
            "read" => self.capabilities.read,
            "write" => self.capabilities.write,
            "export" => self.capabilities.export,
            _ => false,
        };
        if granted {
            Ok(())
        } else {
            Err(StructuredError::new(
                "capability_denied",
                format!("this server was not granted the '{scope}' capability"),
            )
            .hint("restart the server with the required capability scope"))
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

// ---- argument helpers -------------------------------------------------

fn arg_str<'a>(args: &'a Value, key: &str) -> SessionResult<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("missing string argument '{key}'")))
}

fn arg_str_opt<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn arg_u64(args: &Value, key: &str) -> SessionResult<u64> {
    args.get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid(format!("missing unsigned integer argument '{key}'")))
}

fn arg_u64_opt(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(Value::as_u64)
}

fn arg_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(default)
}

// ---- command dispatch -------------------------------------------------

impl SessionManager {
    /// Execute one typed command by name. This is the contract
    /// the MCP tools expose 1:1; every call is audit-logged.
    pub fn dispatch(&mut self, command: &str, args: &Value) -> SessionResult<Value> {
        let session_id = arg_str_opt(args, "session_id")
            .unwrap_or("default")
            .to_string();
        let result = self.dispatch_inner(command, &session_id, args);
        let outcome = match &result {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("error:{}", e.code),
        };
        self.audit(&session_id, command, args, &outcome);
        result
    }

    /// Dispatch plus crash-recovery journaling. Journaling
    /// lives here, below both `dispatch` and the plugin
    /// session-command callback, so mutating commands a plugin
    /// makes are journaled individually even though `plugin_run`
    /// itself is not. Only successful allowlisted commands are
    /// recorded; see the `journal` module.
    fn dispatch_inner(
        &mut self,
        command: &str,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let result = self.dispatch_command(command, session_id, args);
        if result.is_ok() && journal::should_journal(command, args) {
            self.append_journal(session_id, command, args)?;
        }
        result
    }

    fn dispatch_command(
        &mut self,
        command: &str,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        // Central capability gate (adoption D14 live-path
        // enforcement): registry write/export commands are
        // denied before handler argument validation when the
        // server lacks the grant. Dry runs, query-only script
        // runs, and non-applying viewport framing stay read.
        let canonical = if command == "preview_cancel" {
            "job_cancel"
        } else {
            command
        };
        if let Some(info) = registry::COMMAND_REGISTRY
            .iter()
            .find(|info| info.name == canonical)
        {
            let scope = match info.capability {
                registry::CapabilityClass::Write => Some("write"),
                registry::CapabilityClass::Export => Some("export"),
                _ => None,
            };
            let action = arg_str_opt(args, "action").unwrap_or("");
            let dry = arg_bool(args, "dry_run", false)
                || command == "script_run"
                || (command == "viewport_frame" && !arg_bool(args, "apply", false))
                || (command == "viewport_state" && action == "get")
                || (command == "viewport_bookmark" && action == "list")
                || (command == "viewport_snapshot" && matches!(action, "list" | "get"));
            if let Some(scope) = scope {
                if !dry {
                    self.require(scope)?;
                }
            }
        }
        match command {
            "project_open" => self.cmd_project_open(session_id, args),
            "project_create" => self.cmd_project_create(session_id, args),
            "project_close" => self.cmd_project_close(session_id, args),
            "project_state" => self.cmd_project_state(session_id, args),
            "project_validate" => self.cmd_project_validate(session_id),
            "command_registry" => self.cmd_command_registry(args),
            "project_save" => self.cmd_project_save(session_id),
            "project_save_as" => self.cmd_project_save_as(session_id, args),
            "scene_summary" => self.cmd_scene_summary(session_id),
            "timeline_summary" => self.cmd_timeline_summary(session_id),
            "asset_list" => self.cmd_asset_list(session_id),
            "asset_inspect" => self.cmd_asset_inspect(args),
            // Wave 18: assets & DCC interchange (src/wave18.rs).
            "asset_probe" => self.cmd_asset_probe(args),
            "asset_matrix" => self.cmd_asset_matrix(args),
            "asset_import_plan" => self.cmd_asset_import_plan(session_id, args),
            "asset_import" => self.cmd_asset_import(session_id, args),
            "asset_relink" => self.cmd_asset_relink(session_id, args),
            "asset_replace" => self.cmd_asset_replace(session_id, args),
            "asset_deps" => self.cmd_asset_reports(session_id, "deps"),
            "asset_credits" => self.cmd_asset_reports(session_id, "credits"),
            "asset_preflight" => self.cmd_asset_reports(session_id, "preflight"),
            "asset_usage" => self.cmd_asset_reports(session_id, "usage"),
            "asset_export_scene" => self.cmd_asset_export_scene(session_id, args),
            "asset_import_scene" => self.cmd_asset_import_scene(args),
            "asset_pack" => self.cmd_asset_pack(session_id, args),
            "asset_unpack" => self.cmd_asset_unpack(args),
            // Wave 19: web runtime (src/wave19.rs).
            "web_capabilities" => self.cmd_web_capabilities(args),
            "web_bundle_plan" => self.cmd_web_bundle_plan(session_id, args),
            "web_embed_code" => self.cmd_web_embed_code(args),
            // Adoption Wave 8 D04 (src/adopt_shared_wave8.rs):
            // F13 Three.js conversion, H19 adoption
            // metrics, H20 untrusted-text scan. Read-only.
            "web_three_convert" => {
                crate::adopt_shared_wave8::command_by_name(command, args).map_err(invalid)
            }
            "adoption_metrics" => {
                crate::adopt_shared_wave8::command_by_name(command, args).map_err(invalid)
            }
            "research_scan" => {
                crate::adopt_shared_wave8::command_by_name(command, args).map_err(invalid)
            }
            // Wave 20: production finishing (src/wave20.rs).
            "finish_profiles" => self.cmd_finish_profiles(args),
            "finish_caption_qa" => self.cmd_finish_caption_qa(session_id, args),
            "finish_audio_qa" => self.cmd_finish_audio_qa(session_id),
            "finish_preflight" => self.cmd_finish_preflight(session_id, args),
            "finish_plan" => self.cmd_finish_plan(session_id, args),
            "finish_verify" => self.cmd_finish_verify(args),
            "finish_export" => self.cmd_finish_export(session_id, args),
            "examples_list" => self.cmd_examples_list(args),
            "edit_apply" => self.cmd_edit_apply(session_id, args, false),
            "edit_apply_batch" => self.cmd_edit_apply(session_id, args, true),
            "undo" => self.cmd_undo_redo(session_id, true),
            "redo" => self.cmd_undo_redo(session_id, false),
            "selection_set" => self.cmd_selection_set(session_id, args),
            "playhead_set" => self.cmd_playhead_set(session_id, args),
            "preview_frame" => self.cmd_preview_frame(session_id, args),
            "preview_start" => self.cmd_preview_start(session_id, args),
            "render_frames" => self.cmd_render_frames(session_id, args),
            "export_mp4" => self.cmd_export_mp4(session_id, args),
            "job_status" => self.cmd_job_status(session_id, args),
            "job_cancel" | "preview_cancel" => self.cmd_job_cancel(session_id, args),
            "job_events" => self.cmd_job_events(session_id),
            "subtitles_export" => self.cmd_subtitles_export(session_id, args),
            "audio_mix" => self.cmd_audio_mix(session_id, args),
            "audio_analyze" => self.cmd_audio_analyze(session_id),
            // Wave 5: collaboration & ecosystem (src/collab.rs).
            "comments_list" => self.cmd_comments_list(session_id, args),
            "comment_add" => self.cmd_comment_add(session_id, args),
            "comment_reply" => self.cmd_comment_reply(session_id, args),
            "comment_resolve" => self.cmd_comment_resolve(session_id, args),
            "comment_reopen" => self.cmd_comment_reopen(session_id, args),
            "comment_assign" => self.cmd_comment_assign(session_id, args),
            "review_report" => self.cmd_review_report(session_id),
            "approval_set" => self.cmd_approval_set(session_id, args),
            "approvals_list" => self.cmd_approvals_list(session_id),
            "project_diff" => self.cmd_project_diff(session_id, args),
            "subtitles_list" => self.cmd_subtitles_list(session_id),
            "templates_list" => self.cmd_templates_list(args),
            "template_validate" => self.cmd_template_validate(args),
            "template_instantiate" => self.cmd_template_instantiate(session_id, args),
            "plugins_list" => self.cmd_plugins_list(session_id, args),
            "plugin_enable" => self.cmd_plugin_set_enabled(session_id, args, true),
            "plugin_disable" => self.cmd_plugin_set_enabled(session_id, args, false),
            "plugin_run" => self.cmd_plugin_run(session_id, args),
            // Wave 9: scene graph & world model (src/world.rs).
            "node_create" => self.cmd_node_create(session_id, args),
            "node_delete" => self.cmd_node_delete(session_id, args),
            "node_duplicate" => self.cmd_node_duplicate(session_id, args),
            "node_move" => self.cmd_node_move(session_id, args),
            "node_reparent" => self.cmd_node_reparent(session_id, args),
            "node_group" => self.cmd_node_group(session_id, args),
            "node_ungroup" => self.cmd_node_ungroup(session_id, args),
            "node_tag" => self.cmd_node_tag(session_id, args),
            "node_set_flags" => self.cmd_node_set_flags(session_id, args),
            "node_set_layers" => self.cmd_node_set_layers(session_id, args),
            "node_set_metadata" => self.cmd_node_set_metadata(session_id, args),
            "node_rename" => self.cmd_node_rename(session_id, args),
            "node_component_set" => self.cmd_node_component_set(session_id, args),
            "node_component_remove" => self.cmd_node_component_remove(session_id, args),
            "prefab_create" => self.cmd_prefab_create(session_id, args),
            "prefab_delete" => self.cmd_prefab_delete(session_id, args),
            "prefab_instantiate" => self.cmd_prefab_instantiate(session_id, args),
            "scene_ref_create" => self.cmd_scene_ref_create(session_id, args),
            "active_layers_set" => self.cmd_active_layers_set(session_id, args),
            "scene_nodes" => self.cmd_scene_nodes(session_id, args),
            "node_query" => self.cmd_node_query(session_id, args),
            "node_get" => self.cmd_node_get(session_id, args),
            "node_world_transform" => self.cmd_node_world_transform(session_id, args),
            "node_bounds" => self.cmd_node_bounds(session_id, args),
            "node_pick" => self.cmd_node_pick(session_id, args),
            "scene_stats" => self.cmd_scene_stats(session_id, args),
            "scene_snapshot" => self.cmd_scene_snapshot(session_id, args),
            "node_debug" => self.cmd_node_debug(session_id, args),
            "prefab_list" => self.cmd_prefab_list(session_id, args),
            "prefab_diagnostics" => self.cmd_prefab_diagnostics(session_id, args),
            // Wave 7: RMScript. Wave 8: runtime/debugger.
            "script_run" => self.cmd_script_run_v2(session_id, args),
            "script_reload" => self.cmd_script_reload(session_id, args),
            "script_diagnostics" => self.cmd_script_diagnostics(session_id, args),
            "script_compile" => self.cmd_script_compile(session_id, args),
            "script_debug_start" => self.cmd_script_debug_start(session_id, args),
            "script_debug_step" => self.cmd_script_debug_step(session_id, args),
            "script_debug_state" => self.cmd_script_debug_state(session_id, args),
            "script_debug_watch" => self.cmd_script_debug_watch(session_id, args),
            "script_debug_stop" => self.cmd_script_debug_stop(session_id, args),
            // Wave 10: renderer architecture.
            "renderer_capabilities" => self.cmd_renderer_capabilities(args),
            "render_graph" => self.cmd_render_graph(session_id, args),
            "renderer_contract" => self.cmd_renderer_contract(args),
            // Wave 11: materials, lighting & post (src/wave11.rs).
            "material_presets" => self.cmd_material_presets(args),
            "material_inspect" => self.cmd_material_inspect(session_id, args),
            "material_set" => self.cmd_material_set(session_id, args),
            "material_library_set" => self.cmd_material_library_set(session_id, args),
            "visual_validate" => self.cmd_visual_validate(session_id, args),
            "light_mixer" => self.cmd_light_mixer(session_id, args),
            "light_mixer_set" => self.cmd_light_mixer_set(session_id, args),
            "lighting_preset_apply" => self.cmd_lighting_preset_apply(session_id, args),
            "post_stack_set" => self.cmd_post_stack_set(session_id, args),
            "material_thumbnail" => self.cmd_material_thumbnail(session_id, args),
            "pass_outputs" => self.cmd_pass_outputs(session_id, args),
            "frame_compare" => self.cmd_frame_compare(args),
            "shader_inspect" => self.cmd_shader_inspect(args),
            // Wave 12: animation, curves, timeline, state
            // machines (src/wave12.rs).
            "animation_state" => self.cmd_animation_state(session_id, args),
            "animation_set" => self.cmd_animation_set(session_id, args),
            "animation_evaluate" => self.cmd_animation_evaluate(session_id, args),
            "animation_track_set" => self.cmd_animation_track_set(session_id, args),
            "animation_clip_set" => self.cmd_animation_clip_set(session_id, args),
            "animation_state_machine_set" => self.cmd_animation_state_machine_set(session_id, args),
            "animation_parameter_set" => self.cmd_animation_parameter_set(session_id, args),
            "animation_event_add" => self.cmd_animation_event_add(session_id, args),
            "animation_timeline_op" => self.cmd_animation_timeline_op(session_id, args),
            "animation_bake" => self.cmd_animation_bake(session_id, args),
            "animation_export" => self.cmd_animation_export(session_id, args),
            "animation_import" => self.cmd_animation_import(session_id, args),
            "animation_diff" => self.cmd_animation_diff(session_id, args),
            "animation_pose_hash" => self.cmd_animation_pose_hash(session_id, args),
            // Wave 13: rigging engine & skinning (src/wave13.rs).
            "rig_state" => self.cmd_rig_state(session_id, args),
            "rig_inspect" => self.cmd_rig_inspect(session_id, args),
            "rig_validate" => self.cmd_rig_validate(session_id, args),
            "rig_set" => self.cmd_rig_set(session_id, args),
            "rig_delete" => self.cmd_rig_delete(session_id, args),
            "rig_template" => self.cmd_rig_template(session_id, args),
            "rig_pose_set" => self.cmd_rig_pose_set(session_id, args),
            "rig_ik_set" => self.cmd_rig_ik_set(session_id, args),
            "rig_evaluate" => self.cmd_rig_evaluate(session_id, args),
            "rig_retarget" => self.cmd_rig_retarget(session_id, args),
            "rig_build" => self.cmd_rig_build(session_id, args),
            "rig_auto" => self.cmd_rig_auto(session_id, args),
            "rig_export" => self.cmd_rig_export(session_id, args),
            "rig_import" => self.cmd_rig_import(session_id, args),
            "rig_diff" => self.cmd_rig_diff(session_id, args),
            "rig_weights" => self.cmd_rig_weights(session_id, args),
            // Wave 14: character acting (src/wave14.rs).
            "character_state" => self.cmd_character_state(session_id, args),
            "character_inspect" => self.cmd_character_inspect(session_id, args),
            "character_validate" => self.cmd_character_validate(session_id, args),
            "character_evaluate" => self.cmd_character_evaluate(session_id, args),
            "character_set" => self.cmd_character_set(session_id, args),
            "character_profile_set" => self.cmd_character_profile_set(session_id, args),
            "character_profile_delete" => self.cmd_character_profile_delete(session_id, args),
            "character_gesture_set" => self.cmd_character_gesture_set(session_id, args),
            "character_dialogue_block" => self.cmd_character_dialogue_block(session_id, args),
            "character_lipsync" => self.cmd_character_lipsync(session_id, args),
            "character_crowd_set" => self.cmd_character_crowd_set(session_id, args),
            "character_clip_library" => self.cmd_character_clip_library(session_id, args),
            "character_compress" => self.cmd_character_compress(session_id, args),
            "character_export" => self.cmd_character_export(session_id, args),
            "character_import" => self.cmd_character_import(session_id, args),
            "character_health" => self.cmd_character_health(session_id, args),
            "character_template" => self.cmd_character_template(session_id, args),
            // Wave 15: simulation (src/wave15.rs).
            "sim_state" => self.cmd_sim_state(session_id, args),
            "sim_inspect" => self.cmd_sim_inspect(session_id, args),
            "sim_validate" => self.cmd_sim_validate(session_id, args),
            "sim_evaluate" => self.cmd_sim_evaluate(session_id, args),
            "sim_set" => self.cmd_sim_set(session_id, args),
            "sim_body_set" => self.cmd_sim_body_set(session_id, args),
            "sim_body_delete" => self.cmd_sim_body_delete(session_id, args),
            "sim_joint_set" => self.cmd_sim_joint_set(session_id, args),
            "sim_emitter_set" => self.cmd_sim_emitter_set(session_id, args),
            "sim_bake" => self.cmd_sim_bake(session_id, args),
            "sim_replay" => self.cmd_sim_replay(session_id, args),
            "sim_metrics" => self.cmd_sim_metrics(session_id, args),
            "sim_explain" => self.cmd_sim_explain(session_id, args),
            "sim_ground" => self.cmd_sim_ground(session_id, args),
            "sim_export" => self.cmd_sim_export(session_id, args),
            "sim_import" => self.cmd_sim_import(session_id, args),
            "sim_health" => self.cmd_sim_health(session_id, args),
            // Wave 16: editor viewport & direct manipulation
            // (src/viewport.rs).
            "viewport_state" => self.cmd_viewport_state(session_id, args),
            "viewport_bookmark" => self.cmd_viewport_bookmark(session_id, args),
            "viewport_frame" => self.cmd_viewport_frame(session_id, args),
            "viewport_pick" => self.cmd_viewport_pick(session_id, args),
            "viewport_marquee" => self.cmd_viewport_marquee(session_id, args),
            "viewport_transform" => self.cmd_viewport_transform(session_id, args),
            "viewport_measure" => self.cmd_viewport_measure(session_id, args),
            "viewport_stats" => self.cmd_viewport_stats(session_id, args),
            "viewport_placement" => self.cmd_viewport_placement(session_id, args),
            "viewport_snapshot" => self.cmd_viewport_snapshot(session_id, args),
            "viewport_compare" => self.cmd_viewport_compare(session_id, args),
            "viewport_agent_presence" => self.cmd_viewport_agent_presence(session_id, args),
            "viewport_invariants" => self.cmd_viewport_invariants(session_id, args),
            // Phase C pack commands (cmdpack_index).
            "agent_intent_inspect" => self.cmd_cmdpack(session_id, "agent_intent_inspect", args),
            "agent_plan_inspect" => self.cmd_cmdpack(session_id, "agent_plan_inspect", args),
            "agent_plan_apply" => self.cmd_cmdpack(session_id, "agent_plan_apply", args),
            "agent_safety_inspect" => self.cmd_cmdpack(session_id, "agent_safety_inspect", args),
            "agent_script_lint_inspect" => {
                self.cmd_cmdpack(session_id, "agent_script_lint_inspect", args)
            }
            "agent_skill_apply" => self.cmd_cmdpack(session_id, "agent_skill_apply", args),
            "pipeline_job_inspect" => self.cmd_cmdpack(session_id, "pipeline_job_inspect", args),
            "pipeline_job_apply" => self.cmd_cmdpack(session_id, "pipeline_job_apply", args),
            "pipeline_queue_inspect" => {
                self.cmd_cmdpack(session_id, "pipeline_queue_inspect", args)
            }
            "pipeline_dag_inspect" => self.cmd_cmdpack(session_id, "pipeline_dag_inspect", args),
            "pipeline_job_cancel_apply" => {
                self.cmd_cmdpack(session_id, "pipeline_job_cancel_apply", args)
            }
            "perf_profiles_inspect" => self.cmd_cmdpack(session_id, "perf_profiles_inspect", args),
            "perf_frame_budget_inspect" => {
                self.cmd_cmdpack(session_id, "perf_frame_budget_inspect", args)
            }
            "perf_skinning_inspect" => self.cmd_cmdpack(session_id, "perf_skinning_inspect", args),
            "perf_profile_apply" => self.cmd_cmdpack(session_id, "perf_profile_apply", args),
            "security_action_inspect" => {
                self.cmd_cmdpack(session_id, "security_action_inspect", args)
            }
            "security_path_inspect" => self.cmd_cmdpack(session_id, "security_path_inspect", args),
            "security_content_inspect" => {
                self.cmd_cmdpack(session_id, "security_content_inspect", args)
            }
            "security_redact_inspect" => {
                self.cmd_cmdpack(session_id, "security_redact_inspect", args)
            }
            "security_grant_apply" => self.cmd_cmdpack(session_id, "security_grant_apply", args),
            "plugin_manifest_inspect" => {
                self.cmd_cmdpack(session_id, "plugin_manifest_inspect", args)
            }
            "plugin_lifecycle_apply" => {
                self.cmd_cmdpack(session_id, "plugin_lifecycle_apply", args)
            }
            "plugin_grant_apply" => self.cmd_cmdpack(session_id, "plugin_grant_apply", args),
            "trust_license_inspect" => self.cmd_cmdpack(session_id, "trust_license_inspect", args),
            "trust_features_inspect" => {
                self.cmd_cmdpack(session_id, "trust_features_inspect", args)
            }
            "trust_license_decision_apply" => {
                self.cmd_cmdpack(session_id, "trust_license_decision_apply", args)
            }
            "proof_claim_inspect" => self.cmd_cmdpack(session_id, "proof_claim_inspect", args),
            "proof_evidence_inspect" => {
                self.cmd_cmdpack(session_id, "proof_evidence_inspect", args)
            }
            "proof_golden_inspect" => self.cmd_cmdpack(session_id, "proof_golden_inspect", args),
            "proof_claim_apply" => self.cmd_cmdpack(session_id, "proof_claim_apply", args),
            "production_delivery_inspect" => {
                self.cmd_cmdpack(session_id, "production_delivery_inspect", args)
            }
            "production_bundle_inspect" => {
                self.cmd_cmdpack(session_id, "production_bundle_inspect", args)
            }
            "production_schedule_inspect" => {
                self.cmd_cmdpack(session_id, "production_schedule_inspect", args)
            }
            "production_delivery_apply" => {
                self.cmd_cmdpack(session_id, "production_delivery_apply", args)
            }
            "script_pack_builtins_inspect" => {
                self.cmd_cmdpack(session_id, "script_pack_builtins_inspect", args)
            }
            "script_pack_compile_inspect" => {
                self.cmd_cmdpack(session_id, "script_pack_compile_inspect", args)
            }
            "script_pack_names_inspect" => {
                self.cmd_cmdpack(session_id, "script_pack_names_inspect", args)
            }
            "script_pack_sandbox_apply" => {
                self.cmd_cmdpack(session_id, "script_pack_sandbox_apply", args)
            }
            "render_pack_color_inspect" => {
                self.cmd_cmdpack(session_id, "render_pack_color_inspect", args)
            }
            "render_pack_camera_inspect" => {
                self.cmd_cmdpack(session_id, "render_pack_camera_inspect", args)
            }
            "render_pack_shadow_inspect" => {
                self.cmd_cmdpack(session_id, "render_pack_shadow_inspect", args)
            }
            "render_pack_settings_apply" => {
                self.cmd_cmdpack(session_id, "render_pack_settings_apply", args)
            }
            "rig_pack_facial_inspect" => {
                self.cmd_cmdpack(session_id, "rig_pack_facial_inspect", args)
            }
            "rig_pack_retarget_inspect" => {
                self.cmd_cmdpack(session_id, "rig_pack_retarget_inspect", args)
            }
            "rig_pack_control_inspect" => {
                self.cmd_cmdpack(session_id, "rig_pack_control_inspect", args)
            }
            "rig_pack_facial_apply" => self.cmd_cmdpack(session_id, "rig_pack_facial_apply", args),
            "web_pack_tier_inspect" => self.cmd_cmdpack(session_id, "web_pack_tier_inspect", args),
            "web_pack_abi_inspect" => self.cmd_cmdpack(session_id, "web_pack_abi_inspect", args),
            "web_pack_embed_inspect" => {
                self.cmd_cmdpack(session_id, "web_pack_embed_inspect", args)
            }
            "web_pack_quality_apply" => {
                self.cmd_cmdpack(session_id, "web_pack_quality_apply", args)
            }
            "editor_pack_palette_inspect" => {
                self.cmd_cmdpack(session_id, "editor_pack_palette_inspect", args)
            }
            "editor_pack_layout_apply" => {
                self.cmd_cmdpack(session_id, "editor_pack_layout_apply", args)
            }
            "editor_pack_a11y_inspect" => {
                self.cmd_cmdpack(session_id, "editor_pack_a11y_inspect", args)
            }
            other => Err(StructuredError::new(
                "unknown_tool",
                format!("unknown command '{other}'"),
            )
            .hint("call tools/list for the supported command set")),
        }
    }

    /// Pack commands (cmdpack_index): capability gate from
    /// the PackSpec, handler validation + effect plan, and —
    /// for a non-dry-run apply — Phase D actuation: the plan
    /// is validated against typed session state
    /// (`actuator_common::plan_actuation`), its project edits
    /// (if any) apply through the editor bridge first, and
    /// only then is the state committed
    /// (`commit_actuation`) and the record kept for audit
    /// (`pack_records`, journaled via dispatch_inner when the
    /// registry row says so). A blocked actuation (unknown
    /// job, stale plugin state, unrepresentable tone mapper,
    /// no project for a project-bound op) is a structured
    /// error: nothing is recorded, nothing mutates, and the
    /// apply never claims success it did not execute. A
    /// duplicate replay actuates and records nothing.
    /// Inspect commands and dry runs record nothing.
    fn cmd_cmdpack(&mut self, session_id: &str, name: &str, args: &Value) -> SessionResult<Value> {
        let spec = cmdpack_index::spec_for(name).ok_or_else(|| {
            StructuredError::new("unknown_tool", format!("unknown pack command '{name}'"))
        })?;
        self.require(spec.capability.as_str())?;
        let mut out = cmdpack_index::handle(name, args)?;
        if spec.mutating {
            if out["applied"] == json!(true) {
                let record = json!({
                    "command": name,
                    "pack": spec.pack,
                    "plan_digest": out["plan_digest"].clone(),
                    "effects": out["effects"].clone(),
                    "result": out["result"].clone(),
                });
                let session = self.session_mut(session_id);
                let project = session
                    .editor
                    .as_ref()
                    .map(|editor| editor.project().clone());
                let plan = actuator_common::plan_actuation(
                    &session.pack_state,
                    &record,
                    project.as_ref(),
                )?;
                let actuation = plan.to_json();
                let duplicate = plan.duplicate;
                if !plan.edits.is_empty() {
                    session.editor_mut()?.apply_batch(&plan.edits)?;
                }
                actuator_common::commit_actuation(&mut session.pack_state, plan);
                session.adopted_pack_state = bind4_live_pack_state::AdoptedPackState::from_legacy(
                    &session.pack_state,
                    &bind_worker_lease::LeaseBook::new(),
                )
                .0;
                if duplicate {
                    out["recorded"] = json!(false);
                } else {
                    session.pack_records.push(record);
                    out["recorded"] = json!(true);
                }
                out["pack_record_count"] = json!(session.pack_records.len());
                out["actuation"] = actuation;
                out["pack_state"] = session.pack_state.to_json();
                out["adopted_pack_state"] = session.adopted_pack_state.to_json();
                self.emit(
                    session_id,
                    "pack_command_applied",
                    json!({"command": name, "pack": spec.pack}),
                );
            } else {
                out["recorded"] = json!(false);
            }
        }
        Ok(out)
    }

    fn state_json(&self, session: &Session, full: bool) -> SessionResult<Value> {
        let editor = session.editor()?;
        let state = editor.state();
        let project = &state.project;
        let mut value = json!({
            "session_id": session.id,
            "project_name": project.name,
            "format_version": project.format_version,
            "project_dir": state.project_dir,
            "project_file": state.project_file,
            "width": project.width,
            "height": project.height,
            "fps": project.fps,
            "duration_frames": project.duration_frames,
            "dirty": state.dirty,
            "can_undo": state.can_undo,
            "can_redo": state.can_redo,
            "undo_depth": editor.undo_depth(),
            "redo_depth": editor.redo_depth(),
            "playhead_frame": session.playhead_frame,
            "selection": session.selection,
            "counts": {
                "objects": project.objects.len(),
                "characters": project.characters.len(),
                "actions": project.actions.len(),
                "audio_clips": project.audio_clips.len(),
                "dialogue_lines": project.dialogue.len(),
                "subtitle_cues": subtitles::cues_from_project(project).len(),
                "layers": project.layers.len(),
                "transitions": project.transitions.len(),
                "nodes": if project.is_multi_scene() {
                    project.scenes.iter().map(|s| s.nodes.len()).sum::<usize>()
                } else {
                    project.nodes.len()
                },
                "prefabs": project.prefabs.len(),
            },
            "validation": state.validation,
            "pack_records": session.pack_records,
            "pack_state": session.pack_state.to_json(),
            "adopted_pack_state": session.adopted_pack_state.to_json(),
            "jobs": session.jobs.values().map(|j| {
                let s = j.snapshot();
                json!({"job_id": s.job_id, "kind": s.kind, "status": s.status})
            }).collect::<Vec<_>>(),
        });
        if full {
            value["project"] = serde_json::to_value(project)
                .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))?;
        }
        Ok(value)
    }

    fn state_json_for(&self, session_id: &str, full: bool) -> SessionResult<Value> {
        let session = self.sessions.get(session_id).ok_or_else(|| {
            StructuredError::new("not_found", format!("no session '{session_id}'"))
        })?;
        self.state_json(session, full)
    }

    fn cmd_project_open(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let editor = EditorSession::open(&path)?;
        let session = self.session_mut(session_id);
        session.editor = Some(editor);
        session.script_reload = None;
        session.pack_records.clear();
        session.pack_state = actuator_common::PackState::default();
        session.adopted_pack_state = bind4_live_pack_state::AdoptedPackState::new();
        session.playhead_frame = 0;
        session.selection = None;
        let value = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "project_open"}),
        );
        Ok(value)
    }

    fn cmd_project_create(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("write")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let name = arg_str_opt(args, "name").unwrap_or("my-film");
        let editor = EditorSession::create(&path, name)?;
        let session = self.session_mut(session_id);
        session.editor = Some(editor);
        session.script_reload = None;
        session.pack_records.clear();
        session.pack_state = actuator_common::PackState::default();
        session.adopted_pack_state = bind4_live_pack_state::AdoptedPackState::new();
        session.playhead_frame = 0;
        session.selection = None;
        let value = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "project_create"}),
        );
        Ok(value)
    }

    fn cmd_project_close(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let session = self.session_mut(session_id);
        if let Some(editor) = &session.editor {
            if editor.is_dirty() && !arg_bool(args, "confirm_discard", false) {
                return Err(StructuredError::new(
                    "approval_required",
                    "session has unsaved changes",
                )
                .hint("save first, or pass confirm_discard=true"));
            }
        }
        session.editor = None;
        session.script_reload = None;
        session.pack_records.clear();
        session.pack_state = actuator_common::PackState::default();
        session.adopted_pack_state = bind4_live_pack_state::AdoptedPackState::new();
        session.selection = None;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "project_close"}),
        );
        Ok(json!({"session_id": session_id, "closed": true}))
    }

    fn cmd_project_state(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let full = arg_str_opt(args, "mode") == Some("full");
        self.session_mut(session_id);
        self.state_json_for(session_id, full)
    }

    fn cmd_project_validate(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let report = session.editor_mut()?.validate();
        serde_json::to_value(report)
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
    }

    fn cmd_project_save(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("write")?;
        let session = self.session_mut(session_id);
        session.editor_mut()?.save()?;
        // Read-back verification: the file on disk must parse to
        // exactly the in-memory model.
        let editor = session.editor()?;
        let on_disk = std::fs::read_to_string(editor.project_file())
            .map_err(|e| StructuredError::new("io_error", format!("save read-back failed: {e}")))?;
        let reparsed = Project::from_ron(&on_disk).map_err(|e| {
            StructuredError::new("io_error", format!("save read-back parse failed: {e}"))
        })?;
        // Saved form is canonical (node DFS order, prefab sort);
        // compare against the canonicalized model.
        if reparsed != editor.project().canonicalized() {
            return Err(StructuredError::new(
                "io_error",
                "save read-back mismatch: file on disk differs from session model",
            ));
        }
        let value = self.state_json_for(session_id, false)?;
        self.emit(session_id, "state_changed", json!({"reason": "save"}));
        Ok(value)
    }

    fn cmd_project_save_as(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("write")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let copy_assets = arg_bool(args, "copy_assets", false);
        let session = self.session_mut(session_id);
        let editor = session.editor_mut()?;
        let referenced = referenced_assets(editor.project());
        let source_dir = editor.project_dir().to_path_buf();
        editor.save_as(&path)?;
        let mut copied = Vec::new();
        let mut missing = Vec::new();
        if copy_assets {
            for asset in &referenced {
                let from = source_dir.join(asset);
                let to = path.join(asset);
                if from.is_file() {
                    if let Some(parent) = to.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| {
                            StructuredError::new("io_error", format!("cannot create dir: {e}"))
                        })?;
                    }
                    std::fs::copy(&from, &to).map_err(|e| {
                        StructuredError::new("io_error", format!("cannot copy asset: {e}"))
                    })?;
                    copied.push(asset.clone());
                } else {
                    missing.push(asset.clone());
                }
            }
            // Re-validate now that assets may have landed.
            let session = self.session_mut(session_id);
            if let Some(editor) = &mut session.editor {
                editor.validate();
            }
        }
        let mut value = self.state_json_for(session_id, false)?;
        value["asset_copy"] = json!({
            "policy": if copy_assets { "copy" } else { "none" },
            "copied": copied,
            "missing": missing,
        });
        self.emit(session_id, "state_changed", json!({"reason": "save_as"}));
        Ok(value)
    }

    fn cmd_renderer_capabilities(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        let preference = rm_core::render_graph::AdapterPreference {
            force_fallback: force,
            name_contains: arg_str_opt(args, "adapter").map(|s| s.to_string()),
            backend: arg_str_opt(args, "backend").map(|s| s.to_string()),
            power: None,
        };
        let renderer = Renderer::new_with_preference(preference)
            .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        let report = renderer.capability_report();
        Ok(json!({
            "selected": report.selected,
            "limits": report.limits,
            "features": report.features,
            "tier": report.tier,
            "candidates": report.candidates,
            "feature_matrix": rm_core::render_graph::feature_matrix(),
        }))
    }

    fn cmd_render_graph(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project().clone();
        let frame = arg_u64_opt(args, "frame").unwrap_or(session.playhead_frame);
        let scene = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
        let materialized = if project.is_multi_scene() {
            if scene >= project.scenes.len() {
                return Err(invalid(format!("scene index {scene} out of range")));
            }
            project.materialize_scene(scene)
        } else {
            project
        };
        let graph = rm_core::render_graph::graph_for_project(
            &materialized,
            frame,
            materialized.width,
            materialized.height,
        )
        .map_err(|e| StructuredError::new(e.code, e.message.clone()))?;
        Ok(json!({
            "project_name": materialized.name,
            "frame": frame,
            "graph": graph,
            "text": graph.to_text(),
        }))
    }

    fn cmd_renderer_contract(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let backend = rm_core::render_graph::BackendTier::parse(
            arg_str_opt(args, "backend").unwrap_or("native"),
        )
        .map_err(invalid)?;
        let post = match args.get("post").and_then(Value::as_array) {
            Some(items) => items
                .iter()
                .map(|item| match item.as_str().unwrap_or("") {
                    "bloom" => Ok(rm_core::render_graph::PostEffect::Bloom),
                    "depth_of_field" => Ok(rm_core::render_graph::PostEffect::DepthOfField),
                    "motion_blur" => Ok(rm_core::render_graph::PostEffect::MotionBlur),
                    "grading" => Ok(rm_core::render_graph::PostEffect::Grading),
                    "vignette" => Ok(rm_core::render_graph::PostEffect::Vignette),
                    other => Err(invalid(format!("unknown post effect '{other}'"))),
                })
                .collect::<SessionResult<Vec<_>>>()?,
            None => Vec::new(),
        };
        let contract = rm_core::render_graph::RendererContract {
            backend,
            width: arg_u64_opt(args, "width").unwrap_or(640) as u32,
            height: arg_u64_opt(args, "height").unwrap_or(360) as u32,
            msaa_samples: arg_u64_opt(args, "msaa_samples").unwrap_or(1) as u32,
            hdr: arg_bool(args, "hdr", false),
            shadow_cascades: arg_u64_opt(args, "shadow_cascades").unwrap_or(1) as u32,
            post,
            premultiplied_alpha: arg_bool(args, "premultiplied_alpha", false),
            storage_buffers: arg_bool(args, "storage_buffers", false),
            tone_mapping: rm_core::ToneMapping::parse(
                arg_str_opt(args, "tone_mapping").unwrap_or("none"),
            )
            .map_err(invalid)?,
        };
        match contract.validate() {
            Ok(()) => Ok(json!({"ok": true, "contract": contract})),
            Err(error) => Err(StructuredError::new(error.code, error.message.clone())),
        }
    }

    fn cmd_scene_summary(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        Ok(json!({
            "project_name": project.name,
            "format_version": project.format_version,
            "resolution": [project.width, project.height],
            "fps": project.fps,
            "duration_frames": project.duration_frames,
            "scenes": project.scenes.iter().enumerate().map(|(i, scene)| json!({
                "index": i, "uid": scene.uid, "id": scene.id, "name": scene.name,
                "duration_frames": scene.duration_frames,
                "start_frame": project.scene_starts()[i],
                "objects": scene.objects.len(),
                "characters": scene.characters.len(),
                "actions": scene.actions.len(),
                "dialogue_lines": scene.dialogue.len(),
                "layers": scene.layers.len(),
                "groups": scene.groups.len(),
            })).collect::<Vec<_>>(),
            "sequence_transitions": project.sequence_transitions.iter().map(|t| json!({
                "uid": t.uid, "after_scene": t.after_scene,
                "kind": format!("{:?}", t.kind),
                "duration_frames": t.duration_frames,
            })).collect::<Vec<_>>(),
            "assets": project.assets.iter().map(|a| json!({
                "uid": a.uid, "id": a.id, "path": a.path, "sha256": a.sha256,
            })).collect::<Vec<_>>(),
            "objects": project.objects.iter().map(|o| json!({
                "uid": o.uid, "id": o.id, "kind": format!("{:?}", o.kind),
                "visible": o.visible, "locked": o.locked, "parent": o.parent,
            })).collect::<Vec<_>>(),
            "characters": project.characters.iter().map(|c| json!({
                "uid": c.uid, "id": c.id, "asset": c.asset, "root_motion": c.root_motion,
                "visible": c.visible, "locked": c.locked, "parent": c.parent,
            })).collect::<Vec<_>>(),
            "camera": {
                "position": [project.camera.position.x, project.camera.position.y, project.camera.position.z],
                "look_at": [project.camera.look_at.x, project.camera.look_at.y, project.camera.look_at.z],
                "has_track": project.camera_track.is_some(),
            },
            "layers": project.layers.iter().map(|l| json!({
                "id": l.id, "start_frame": l.start_frame,
                "duration_frames": l.duration_frames,
            })).collect::<Vec<_>>(),
            "counts": {
                "tracks": project.tracks.len(),
                "actions": project.actions.len(),
                "audio_clips": project.audio_clips.len(),
                "dialogue_lines": project.dialogue.len(),
                "subtitle_cues": subtitles::cues_from_project(project).len(),
                "transitions": project.transitions.len(),
            },
        }))
    }

    fn cmd_timeline_summary(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let mut warnings = Vec::new();
        let mut actions: Vec<_> = project.actions.iter().collect();
        actions.sort_by_key(|a| a.start_frame);
        for pair in actions.windows(2) {
            if pair[1].start_frame < pair[0].end_frame() && pair[1].character == pair[0].character {
                warnings.push(format!(
                    "actions for {} overlap at frame {} (blend {} frames)",
                    pair[0].character, pair[1].start_frame, pair[1].blend_in_frames
                ));
            }
        }
        let mut dialogue: Vec<_> = project.dialogue.iter().collect();
        dialogue.sort_by_key(|d| d.start_frame);
        for pair in dialogue.windows(2) {
            if pair[1].start_frame < pair[0].end_frame() {
                warnings.push(format!(
                    "dialogue lines overlap at frame {}",
                    pair[1].start_frame
                ));
            }
        }
        let starts = project.scene_starts();
        Ok(json!({
            "duration_frames": project.duration_frames,
            "fps": project.fps,
            "scenes": project.scenes.iter().enumerate().map(|(i, scene)| json!({
                "index": i, "uid": scene.uid, "id": scene.id,
                "start_frame": starts[i],
                "duration_frames": scene.duration_frames,
                "actions": scene.actions.iter().enumerate().map(|(j, a)| json!({
                    "index": j, "uid": a.uid, "character": a.character, "clip": a.clip,
                    "start_frame": starts[i] + a.start_frame,
                    "local_start_frame": a.start_frame,
                    "end_frame": starts[i] + a.end_frame(),
                })).collect::<Vec<_>>(),
                "dialogue": scene.dialogue.iter().enumerate().map(|(j, d)| json!({
                    "index": j, "uid": d.uid, "character": d.character,
                    "text": d.text, "language": d.language,
                    "start_frame": starts[i] + d.start_frame,
                    "local_start_frame": d.start_frame,
                    "end_frame": starts[i] + d.end_frame(),
                })).collect::<Vec<_>>(),
                "audio_clips": scene.audio_clips.iter().enumerate().map(|(j, c)| json!({
                    "index": j, "uid": c.uid, "id": c.id,
                    "start_frame": starts[i] + c.start_frame,
                })).collect::<Vec<_>>(),
                "layers": scene.layers.iter().enumerate().map(|(j, l)| json!({
                    "index": j, "uid": l.uid, "id": l.id,
                    "start_frame": starts[i] + l.start_frame,
                    "end_frame": starts[i] + l.end_frame(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "actions": project.actions.iter().enumerate().map(|(i, a)| json!({
                "index": i, "character": a.character, "clip": a.clip,
                "start_frame": a.start_frame, "end_frame": a.end_frame(),
                "blend_in_frames": a.blend_in_frames,
            })).collect::<Vec<_>>(),
            "audio_clips": project.audio_clips.iter().enumerate().map(|(i, c)| json!({
                "index": i, "id": c.id, "file": c.file,
                "start_frame": c.start_frame, "duration_frames": c.duration_frames,
            })).collect::<Vec<_>>(),
            "dialogue": project.dialogue.iter().enumerate().map(|(i, d)| json!({
                "index": i, "character": d.character, "text": d.text,
                "language": d.language,
                "start_frame": d.start_frame, "end_frame": d.end_frame(),
            })).collect::<Vec<_>>(),
            "layers": project.layers.iter().enumerate().map(|(i, l)| json!({
                "index": i, "id": l.id,
                "start_frame": l.start_frame, "end_frame": l.end_frame(),
            })).collect::<Vec<_>>(),
            "warnings": warnings,
        }))
    }

    fn cmd_asset_list(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let dir = editor.project_dir().to_path_buf();
        let assets: Vec<Value> = referenced_assets(editor.project())
            .iter()
            .map(|asset| {
                let path = dir.join(asset);
                let (exists, size, hash) = match std::fs::read(&path) {
                    Ok(bytes) => (true, bytes.len() as u64, Some(sha256_hex(&bytes))),
                    Err(_) => (false, 0, None),
                };
                json!({
                    "path": asset,
                    "type": asset_type(asset),
                    "exists": exists,
                    "size_bytes": size,
                    "sha256": hash,
                })
            })
            .collect();
        Ok(json!({"assets": assets}))
    }

    fn cmd_asset_inspect(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let report = inspect_asset(&path)?;
        serde_json::to_value(report)
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
    }

    fn cmd_examples_list(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let root =
            self.resolve_in_root(arg_str_opt(args, "root").unwrap_or("projects/examples"))?;
        let examples = list_examples(&root)?;
        Ok(json!({"examples": examples}))
    }

    fn cmd_edit_apply(
        &mut self,
        session_id: &str,
        args: &Value,
        batch: bool,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let edits: Vec<Edit> = if batch {
            let raw = args
                .get("edits")
                .cloned()
                .ok_or_else(|| invalid("missing array argument 'edits'"))?;
            serde_json::from_value(raw).map_err(|e| invalid(format!("invalid edit batch: {e}")))?
        } else {
            let raw = args
                .get("edit")
                .cloned()
                .ok_or_else(|| invalid("missing object argument 'edit'"))?;
            vec![serde_json::from_value(raw).map_err(|e| invalid(format!("invalid edit: {e}")))?]
        };
        let session = self.session_mut(session_id);
        session.editor_mut()?.apply_batch(&edits)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "edit", "edits": edits.len()}),
        );
        Ok(value)
    }

    fn cmd_undo_redo(&mut self, session_id: &str, undo: bool) -> SessionResult<Value> {
        self.require("write")?;
        let session = self.session_mut(session_id);
        if undo {
            session.editor_mut()?.undo()?;
        } else {
            session.editor_mut()?.redo()?;
        }
        let value = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": if undo { "undo" } else { "redo" }}),
        );
        Ok(value)
    }

    fn cmd_selection_set(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let kind = arg_str(args, "kind")?.to_string();
        let id = arg_str(args, "id")?.to_string();
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let exists = match kind.as_str() {
            "object" => project.objects.iter().any(|o| o.id == id),
            "character" => project.characters.iter().any(|c| c.id == id),
            "layer" => project.layers.iter().any(|l| l.id == id),
            "action" => id
                .parse::<usize>()
                .map(|i| i < project.actions.len())
                .unwrap_or(false),
            "audio" => project.audio_clips.iter().any(|c| c.id == id),
            "dialogue" => id
                .parse::<usize>()
                .map(|i| i < project.dialogue.len())
                .unwrap_or(false),
            "cue" => id
                .parse::<usize>()
                .map(|i| i < subtitles::cues_from_project(project).len())
                .unwrap_or(false),
            "scene" => project
                .scenes
                .iter()
                .any(|s| s.id == id || s.uid == id),
            "uid" => project.all_uids().contains(&id.as_str()),
            "node" => {
                project.nodes.iter().any(|n| n.uid == id || n.name == id)
                    || project.scenes.iter().any(|scene| {
                        scene.nodes.iter().any(|n| n.uid == id || n.name == id)
                    })
            }
            _ => {
                return Err(invalid(format!(
                    "unknown selection kind '{kind}' (object|character|layer|action|audio|dialogue|cue|scene|uid|node)"
                )))
            }
        };
        if !exists {
            return Err(StructuredError::new(
                "not_found",
                format!("no {kind} with id '{id}' in the open project"),
            ));
        }
        let selection = Selection { kind, id };
        session.selection = Some(selection.clone());
        self.emit(
            session_id,
            "selection_changed",
            json!({"selection": selection}),
        );
        Ok(json!({
            "session_id": session_id,
            "selection": selection,
        }))
    }

    fn cmd_playhead_set(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let frame = arg_u64(args, "frame")?;
        let session = self.session_mut(session_id);
        let duration = session.editor()?.project().duration_frames;
        if frame >= duration {
            return Err(StructuredError::new(
                "validation_failed",
                format!("playhead frame {frame} is outside the project ({duration} frames)"),
            )
            .details(json!({"frame": frame, "duration_frames": duration})));
        }
        session.playhead_frame = frame;
        Ok(json!({"session_id": session_id, "playhead_frame": frame}))
    }

    fn cmd_preview_frame(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let frame = arg_u64_opt(args, "frame");
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        let profile = match arg_str_opt(args, "render_profile") {
            Some(text) => Some(
                RenderProfile::parse(text)
                    .map_err(|e| StructuredError::new("validation_failed", e))?,
            ),
            None => None,
        };
        let session = self.session_mut(session_id);
        let frame = frame.unwrap_or(session.playhead_frame);
        let preview = session
            .editor_mut()?
            .preview_frame_with_profile(frame, force, profile)?;
        Ok(json!({
            "frame": preview.frame,
            "width": preview.width,
            "height": preview.height,
            "mime_type": "image/png",
            "png_base64": preview.png_base64,
            "adapter": preview.adapter,
        }))
    }
}

/// Optional render_profile arg (preview|standard|film, Wave 3):
/// applied to a clone, never mutating the session project.
fn apply_render_profile_arg(
    args: &Value,
    project: &mut Project,
) -> Result<Option<RenderProfile>, StructuredError> {
    match arg_str_opt(args, "render_profile") {
        Some(text) => {
            let profile = RenderProfile::parse(text)
                .map_err(|e| StructuredError::new("validation_failed", e))?;
            project.look.render_profile = profile;
            for scene in &mut project.scenes {
                scene.look.render_profile = profile;
            }
            Ok(Some(profile))
        }
        None => Ok(None),
    }
}

fn referenced_assets(project: &Project) -> Vec<String> {
    project.referenced_asset_paths()
}

fn asset_type(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".glb") || lower.ends_with(".gltf") {
        "model"
    } else if lower.ends_with(".wav")
        || lower.ends_with(".mp3")
        || lower.ends_with(".ogg")
        || lower.ends_with(".flac")
    {
        "audio"
    } else if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image"
    } else if lower.ends_with(".ttf") || lower.ends_with(".otf") {
        "font"
    } else {
        "other"
    }
}

impl SessionManager {
    /// Read-only MCP resources. URIs:
    /// `rustmotion://session/state`, `rustmotion://project/ron`,
    /// `rustmotion://project/timeline`,
    /// `rustmotion://project/validation` — all for the default
    /// session, or `?session=<id>` for a named one.
    pub fn resource_read(&mut self, uri: &str) -> SessionResult<Value> {
        self.require("read")?;
        let (base, session_id) = match uri.split_once("?session=") {
            Some((base, id)) => (base, id.to_string()),
            None => (uri, "default".to_string()),
        };
        let (mime, text) = match base {
            "rustmotion://session/state" => {
                self.session_mut(&session_id);
                let value = self.state_json_for(&session_id, false)?;
                ("application/json", value.to_string())
            }
            "rustmotion://project/ron" => {
                let session = self.session_mut(&session_id);
                let editor = session.editor()?;
                let text = editor
                    .project()
                    .to_ron()
                    .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))?;
                ("text/plain", text)
            }
            "rustmotion://project/timeline" => {
                let value = self.cmd_timeline_summary(&session_id)?;
                ("application/json", value.to_string())
            }
            "rustmotion://project/validation" => {
                let value = self.cmd_project_validate(&session_id)?;
                ("application/json", value.to_string())
            }
            other => {
                return Err(StructuredError::new(
                    "not_found",
                    format!("unknown resource '{other}'"),
                ))
            }
        };
        Ok(json!({
            "contents": [{
                "uri": uri,
                "mimeType": mime,
                "text": text,
            }]
        }))
    }
}

// ---- jobs ---------------------------------------------------------------

fn set_job(state: &Arc<Mutex<JobState>>, stage: &str, frame: u64, total: u64, message: &str) {
    if let Ok(mut guard) = state.lock() {
        guard.stage = stage.to_string();
        guard.frame = frame;
        guard.total_frames = total;
        guard.message = message.to_string();
        guard.progress_sequence += 1;
    }
}

fn finish_job(
    state: &Arc<Mutex<JobState>>,
    result: Result<Value, StructuredError>,
    cancelled: bool,
) {
    if let Ok(mut guard) = state.lock() {
        match result {
            Ok(value) => {
                guard.status = JobStatus::Completed;
                guard.stage = "done".into();
                guard.message = "complete".into();
                guard.result = Some(value);
            }
            Err(e) => {
                guard.status = if cancelled || e.code == "job_cancelled" {
                    JobStatus::Cancelled
                } else {
                    JobStatus::Failed
                };
                guard.stage = "done".into();
                guard.message = e.message.clone();
                guard.error = Some(e);
            }
        }
        guard.progress_sequence += 1;
    }
}

impl SessionManager {
    fn spawn_job<F>(
        &mut self,
        session_id: &str,
        kind: &str,
        total_frames: u64,
        work: F,
    ) -> SessionResult<Value>
    where
        F: FnOnce(Arc<Mutex<JobState>>, Arc<AtomicBool>) -> Result<Value, StructuredError>
            + Send
            + 'static,
    {
        let job_id = format!("job-{}", self.next_job);
        self.next_job += 1;
        let state = Arc::new(Mutex::new(JobState {
            job_id: job_id.clone(),
            session_id: session_id.to_string(),
            kind: kind.to_string(),
            status: JobStatus::Running,
            stage: "queued".into(),
            frame: 0,
            total_frames,
            message: "queued".into(),
            started_unix: unix_now(),
            elapsed_ms: 0,
            progress_sequence: 1,
            result: None,
            error: None,
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let session = self.session_mut(session_id);
        session.jobs.insert(
            job_id.clone(),
            JobHandle {
                state: state.clone(),
                cancel: cancel.clone(),
                last_notified_sequence: 0,
            },
        );
        std::thread::spawn(move || {
            let result = work(state.clone(), cancel.clone());
            let cancelled = cancel.load(Ordering::SeqCst);
            finish_job(&state, result, cancelled);
        });
        self.emit(
            session_id,
            "job_started",
            json!({"job_id": job_id, "kind": kind}),
        );
        Ok(json!({
            "job_id": job_id,
            "session_id": session_id,
            "kind": kind,
            "status": "running",
        }))
    }

    fn job_snapshot(&mut self, session_id: &str, job_id: &str) -> SessionResult<JobState> {
        let session = self.session_mut(session_id);
        session
            .jobs
            .get(job_id)
            .map(|job| job.snapshot())
            .ok_or_else(|| {
                StructuredError::new("not_found", format!("no job '{job_id}' in this session"))
            })
    }

    fn cmd_preview_start(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let frame = arg_u64_opt(args, "frame");
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        let session = self.session_mut(session_id);
        let frame = frame.unwrap_or(session.playhead_frame);
        let editor = session.editor()?;
        let project = editor.project().clone();
        let project_dir = editor.project_dir().to_path_buf();
        if frame >= project.duration_frames {
            return Err(StructuredError::new(
                "validation_failed",
                format!(
                    "frame {frame} is outside the project ({} frames)",
                    project.duration_frames
                ),
            ));
        }
        self.spawn_job(session_id, "preview", 1, move |state, cancel| {
            set_job(&state, "render", 0, 1, "rendering preview frame");
            let rendered = render_one_frame(&project, &project_dir, frame, force, &cancel)?;
            set_job(&state, "done", 1, 1, "preview ready");
            Ok(rendered)
        })
    }

    fn cmd_render_frames(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let start = arg_u64_opt(args, "start_frame").unwrap_or(0);
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let mut project = editor.project().clone();
        apply_render_profile_arg(args, &mut project)?;
        let project_dir = editor.project_dir().to_path_buf();
        let end = arg_u64_opt(args, "end_frame").unwrap_or(project.duration_frames);
        if start >= end || end > project.duration_frames {
            return Err(StructuredError::new(
                "validation_failed",
                format!(
                    "frame range {start}..{end} is outside the project ({} frames)",
                    project.duration_frames
                ),
            ));
        }
        let total = end - start;
        self.spawn_job(session_id, "render_frames", total, move |state, cancel| {
            render_range_job(
                &project,
                &project_dir,
                start,
                end,
                &output,
                force,
                &state,
                &cancel,
            )
        })
    }

    fn cmd_export_mp4(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let quality = arg_str_opt(args, "quality")
            .unwrap_or("standard")
            .to_string();
        let keep_frames = arg_bool(args, "keep_frames", false);
        let codec = arg_str_opt(args, "codec").unwrap_or("h264").to_string();
        let loudnorm = arg_bool(args, "loudnorm", false);
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        if output.exists() && !arg_bool(args, "confirm_overwrite", false) {
            return Err(StructuredError::new(
                "approval_required",
                format!("output {} already exists", output.display()),
            )
            .hint("pass confirm_overwrite=true to replace it"));
        }
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let mut project = editor.project().clone();
        apply_render_profile_arg(args, &mut project)?;
        let project_dir = editor.project_dir().to_path_buf();
        let total = project.duration_frames;
        self.spawn_job(session_id, "export_mp4", total, move |state, cancel| {
            export_job(
                &project,
                &project_dir,
                &output,
                &quality,
                &codec,
                loudnorm,
                keep_frames,
                force,
                &state,
                &cancel,
            )
        })
    }

    fn cmd_job_status(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let job_id = arg_str(args, "job_id")?.to_string();
        let snapshot = self.job_snapshot(session_id, &job_id)?;
        serde_json::to_value(snapshot)
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
    }

    fn cmd_job_cancel(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let job_id = arg_str(args, "job_id")?.to_string();
        let session = self.session_mut(session_id);
        let job = session.jobs.get(&job_id).ok_or_else(|| {
            StructuredError::new("not_found", format!("no job '{job_id}' in this session"))
        })?;
        let before = job.snapshot();
        if matches!(
            before.status,
            JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
        ) {
            return Err(StructuredError::new(
                "job_already_finished",
                format!(
                    "job {job_id} already finished with status {:?}",
                    before.status
                ),
            ));
        }
        job.cancel.store(true, Ordering::SeqCst);
        Ok(json!({
            "job_id": job_id,
            "cancellation_requested": true,
            "note": "cancellation is cooperative: the job stops at the next frame boundary",
        }))
    }

    fn cmd_job_events(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let events: Vec<Value> = self
            .events
            .iter()
            .filter(|e| e.session_id == session_id)
            .map(|e| {
                json!({
                    "sequence": e.sequence,
                    "kind": e.kind,
                    "data": e.data,
                })
            })
            .collect();
        let session = self.session_mut(session_id);
        let jobs: Vec<Value> = session
            .jobs
            .values()
            .map(|job| {
                let s = job.snapshot();
                json!({
                    "job_id": s.job_id, "kind": s.kind, "status": s.status,
                    "stage": s.stage, "frame": s.frame,
                    "total_frames": s.total_frames, "message": s.message,
                    "progress_sequence": s.progress_sequence,
                })
            })
            .collect();
        Ok(json!({"events": events, "jobs": jobs}))
    }

    fn cmd_subtitles_export(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let format = arg_str_opt(args, "format").unwrap_or("srt").to_string();
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        if output.exists() && !arg_bool(args, "confirm_overwrite", false) {
            return Err(StructuredError::new(
                "approval_required",
                format!("output {} already exists", output.display()),
            )
            .hint("pass confirm_overwrite=true to replace it"));
        }
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let cues = subtitles::cues_from_project(project);
        let text = match format.as_str() {
            "srt" => subtitles::to_srt(&cues),
            "vtt" => subtitles::to_vtt(&cues),
            "json" => subtitles::to_json(&cues)
                .map_err(|e| StructuredError::new("export_failed", e.to_string()))?,
            other => {
                return Err(invalid(format!(
                    "unknown subtitle format '{other}' (srt|vtt|json)"
                )))
            }
        };
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("io_error", format!("cannot create dir: {e}")))?;
        }
        std::fs::write(&output, &text).map_err(|e| {
            StructuredError::new("io_error", format!("cannot write subtitles: {e}"))
        })?;
        Ok(json!({
            "output": output.display().to_string(),
            "format": format,
            "cues": cues.len(),
            "bytes": text.len(),
            "sha256": sha256_hex(text.as_bytes()),
        }))
    }

    fn cmd_audio_mix(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("export")?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        if output.exists() && !arg_bool(args, "confirm_overwrite", false) {
            return Err(StructuredError::new(
                "approval_required",
                format!("output {} already exists", output.display()),
            )
            .hint("pass confirm_overwrite=true to replace it"));
        }
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let mix = rm_audio::mix_project(editor.project(), editor.project_dir())
            .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("io_error", format!("cannot create dir: {e}")))?;
        }
        rm_audio::write_wav(
            &output,
            &mix.samples,
            rm_audio::MIX_SAMPLE_RATE,
            rm_audio::MIX_CHANNELS,
        )
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        Ok(json!({
            "output": output.display().to_string(),
            "stats": mix_stats_json(&mix.stats),
        }))
    }

    fn cmd_audio_analyze(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let mix = rm_audio::mix_project(editor.project(), editor.project_dir())
            .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        Ok(json!({"stats": mix_stats_json(&mix.stats)}))
    }
}

fn mix_stats_json(stats: &rm_audio::MixStats) -> Value {
    let dbfs = |x: f32| {
        if x > 0.0 {
            20.0 * (x as f64).log10()
        } else {
            -120.0
        }
    };
    json!({
        "sample_rate": stats.sample_rate,
        "channels": stats.channels,
        "frames": stats.frames,
        "duration_seconds": stats.duration_seconds,
        "peak_before_limiter": stats.peak_before_limiter,
        "peak": stats.peak,
        "peak_dbfs": dbfs(stats.peak),
        "rms": stats.rms,
        "rms_dbfs": dbfs(stats.rms),
        "limited_samples": stats.limited_samples,
        "clipping": stats.limited_samples > 0,
        "clips_mixed": stats.clips_mixed,
        "loudness_note": "rms_dbfs is an RMS level, not a BS.1770 LUFS measurement",
    })
}

// ---- rendering workers ----------------------------------------------------

fn cancelled_error() -> StructuredError {
    StructuredError::new("job_cancelled", "job was cancelled")
}

fn render_one_frame(
    project: &Project,
    project_dir: &Path,
    frame: u64,
    force_fallback: bool,
    cancel: &AtomicBool,
) -> Result<Value, StructuredError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(cancelled_error());
    }
    let renderer = Renderer::new(force_fallback)
        .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
    let assets = LoadedAssets::load(project, project_dir)
        .map_err(|e| StructuredError::new("asset_error", e.to_string()))?;
    let mut compositors = std::collections::HashMap::new();
    let rendered = render_global_frame(
        &renderer,
        &assets,
        &mut compositors,
        project,
        project_dir,
        frame,
        project.width,
        project.height,
    )
    .map_err(|e| StructuredError::new("render_failed", e))?;
    let stddev = luminance_stddev(&rendered.rgba);
    let png = encode_png_bytes(&rendered.rgba, rendered.width, rendered.height)?;
    Ok(json!({
        "frame": frame,
        "width": rendered.width,
        "height": rendered.height,
        "mime_type": "image/png",
        "png_base64": base64_encode(&png),
        "png_bytes": png.len(),
        "luminance_stddev": stddev,
        "adapter": renderer.adapter_info(),
    }))
}

fn luminance_stddev(rgba: &[u8]) -> f64 {
    let pixels = rgba.len() / 4;
    if pixels == 0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    for px in rgba.chunks_exact(4) {
        let lum = 0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64;
        sum += lum;
        sum_sq += lum * lum;
    }
    let mean = sum / pixels as f64;
    (sum_sq / pixels as f64 - mean * mean).max(0.0).sqrt()
}

fn encode_png_bytes(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, StructuredError> {
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| StructuredError::new("render_failed", "frame buffer size mismatch"))?;
    let mut bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Png,
    )
    .map_err(|e| StructuredError::new("render_failed", format!("cannot encode PNG: {e}")))?;
    Ok(bytes)
}

#[allow(clippy::too_many_arguments)]
fn render_range_job(
    project: &Project,
    project_dir: &Path,
    start: u64,
    end: u64,
    output: &Path,
    force_fallback: bool,
    state: &Arc<Mutex<JobState>>,
    cancel: &AtomicBool,
) -> Result<Value, StructuredError> {
    std::fs::create_dir_all(output)
        .map_err(|e| StructuredError::new("io_error", format!("cannot create output dir: {e}")))?;
    let renderer = Renderer::new(force_fallback)
        .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
    let assets = LoadedAssets::load(project, project_dir)
        .map_err(|e| StructuredError::new("asset_error", e.to_string()))?;
    let mut compositors = std::collections::HashMap::new();
    let total = end - start;
    let mut files = Vec::new();
    for frame in start..end {
        if cancel.load(Ordering::SeqCst) {
            return Err(cancelled_error());
        }
        set_job(
            state,
            "render",
            frame - start,
            total,
            &format!("rendering frame {frame}"),
        );
        let rendered = render_global_frame(
            &renderer,
            &assets,
            &mut compositors,
            project,
            project_dir,
            frame,
            project.width,
            project.height,
        )
        .map_err(|e| StructuredError::new("render_failed", e))?;
        let name = format!("frame_{frame:06}.png");
        rendered
            .save_png(&output.join(&name))
            .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        files.push(name);
    }
    let manifest = json!({
        "project_name": project.name,
        "project_sha256": project_hash(project),
        "start_frame": start,
        "end_frame": end,
        "fps": project.fps,
        "width": project.width,
        "height": project.height,
        "adapter": renderer.adapter_info(),
        "render_profile": project.look.render_profile.as_str(),
        "frames": files,
    });
    std::fs::write(
        output.join("render-manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
    )
    .map_err(|e| StructuredError::new("io_error", format!("cannot write manifest: {e}")))?;
    set_job(state, "done", total, total, "render complete");
    Ok(json!({
        "output": output.display().to_string(),
        "frames_rendered": total,
        "manifest": manifest,
    }))
}

#[allow(clippy::too_many_arguments)]
fn export_job(
    project: &Project,
    project_dir: &Path,
    output: &Path,
    quality: &str,
    codec: &str,
    loudnorm: bool,
    keep_frames: bool,
    force_fallback: bool,
    state: &Arc<Mutex<JobState>>,
    cancel: &AtomicBool,
) -> Result<Value, StructuredError> {
    let quality = rm_encoding::Quality::parse(quality)
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    let codec = rm_encoding::Codec::parse(codec)
        .map_err(|e| StructuredError::new("validation_failed", e.to_string()))?;
    rm_encoding::ffmpeg_version()
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    let total = project.duration_frames;
    let frames_dir = std::env::temp_dir().join(format!(
        "rustmotion-session-export-{}-{}",
        std::process::id(),
        unix_now()
    ));
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| StructuredError::new("io_error", format!("cannot create temp dir: {e}")))?;
    let result = export_inner(
        project,
        project_dir,
        output,
        quality,
        codec,
        loudnorm,
        force_fallback,
        &frames_dir,
        state,
        cancel,
        total,
    );
    if !keep_frames {
        let _ = std::fs::remove_dir_all(&frames_dir);
    }
    let mut value = result?;
    if keep_frames {
        value["frames_dir"] = json!(frames_dir.display().to_string());
    }
    Ok(value)
}

#[allow(clippy::too_many_arguments)]
fn export_inner(
    project: &Project,
    project_dir: &Path,
    output: &Path,
    quality: rm_encoding::Quality,
    codec: rm_encoding::Codec,
    loudnorm: bool,
    force_fallback: bool,
    frames_dir: &Path,
    state: &Arc<Mutex<JobState>>,
    cancel: &AtomicBool,
    total: u64,
) -> Result<Value, StructuredError> {
    set_job(state, "audio", 0, total, "mixing audio");
    let mix = rm_audio::mix_project(project, project_dir)
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    let mix_path = frames_dir.join("mix.wav");
    rm_audio::write_wav(
        &mix_path,
        &mix.samples,
        rm_audio::MIX_SAMPLE_RATE,
        rm_audio::MIX_CHANNELS,
    )
    .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    let cues = subtitles::cues_from_project(project);
    let srt_path = if cues.is_empty() {
        None
    } else {
        let path = frames_dir.join("subtitles.srt");
        std::fs::write(&path, subtitles::to_srt(&cues))
            .map_err(|e| StructuredError::new("io_error", format!("cannot write srt: {e}")))?;
        Some(path)
    };
    let renderer = Renderer::new(force_fallback)
        .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
    let assets = LoadedAssets::load(project, project_dir)
        .map_err(|e| StructuredError::new("asset_error", e.to_string()))?;
    let mut compositors = std::collections::HashMap::new();
    for frame in 0..total {
        if cancel.load(Ordering::SeqCst) {
            return Err(cancelled_error());
        }
        set_job(
            state,
            "render",
            frame,
            total,
            &format!("rendering frame {frame} of {total}"),
        );
        let rendered = render_global_frame(
            &renderer,
            &assets,
            &mut compositors,
            project,
            project_dir,
            frame,
            project.width,
            project.height,
        )
        .map_err(|e| StructuredError::new("render_failed", e))?;
        rendered
            .save_png(&frames_dir.join(format!("frame_{frame:06}.png")))
            .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    }
    set_job(state, "encode", total, total, "encoding MP4");
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("io_error", format!("cannot create dir: {e}")))?;
        }
    }
    let probe = rm_encoding::encode_mp4(&rm_encoding::EncodeRequest {
        frames_dir: frames_dir.to_path_buf(),
        start_frame: 0,
        frame_count: total,
        fps: project.fps,
        audio_wav: Some(mix_path),
        subtitles_srt: srt_path,
        output: output.to_path_buf(),
        quality,
        codec,
        loudnorm,
        chapters: project
            .chapters()
            .into_iter()
            .map(|(start_seconds, title)| rm_encoding::Chapter {
                start_seconds,
                title,
            })
            .collect(),
        threads: 4,
    })
    .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    set_job(state, "validate", total, total, "validating MP4");
    let expected_duration = total as f64 / project.fps as f64;
    let validation_failures = rm_encoding::validate_report_for_codec(
        &probe,
        codec,
        project.width,
        project.height,
        project.fps,
        expected_duration,
        true,
    );
    Ok(json!({
        "output": output.display().to_string(),
        "quality": format!("{quality:?}"),
        "project_sha256": project_hash(project),
        "adapter": renderer.adapter_info(),
        "probe": probe,
        "validation_failures": validation_failures,
        "audio_stats": mix_stats_json(&mix.stats),
    }))
}

fn project_hash(project: &Project) -> String {
    match project.to_ron() {
        Ok(text) => sha256_hex(text.as_bytes()),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager() -> SessionManager {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        SessionManager::new(config).expect("manager")
    }

    #[test]
    fn cmdpack_dispatch_records_applied_plans_only() {
        let mut mgr = manager();
        // Inspect: read capability, no record, no project needed.
        let out = mgr
            .dispatch("perf_profiles_inspect", &json!({}))
            .expect("inspect");
        assert_eq!(out["pack"], "perf");
        assert!(out.get("recorded").is_none());
        // Dry-run apply: plan returned, nothing recorded.
        let profiles = out["report"]["profiles"]
            .as_array()
            .expect("profiles")
            .clone();
        let profile = profiles[0]["name"]
            .as_str()
            .expect("profile name")
            .to_string();
        let dry = mgr
            .dispatch(
                "perf_profile_apply",
                &json!({"profile": profile, "dry_run": true}),
            )
            .expect("dry run");
        assert_eq!(dry["applied"], false);
        assert_eq!(dry["recorded"], false);
        // Real apply: recorded in session state, count grows.
        let applied = mgr
            .dispatch("perf_profile_apply", &json!({"profile": profile}))
            .expect("apply");
        assert_eq!(applied["applied"], true);
        assert_eq!(applied["recorded"], true);
        assert_eq!(applied["pack_record_count"], 1);
        let applied2 = mgr
            .dispatch(
                "editor_pack_layout_apply",
                &json!({"visible_panels": ["viewport", "timeline", "inspector"]}),
            )
            .expect("layout apply");
        assert_eq!(applied2["pack_record_count"], 2);
        // Unknown args are rejected by the handler schema.
        let err = mgr
            .dispatch(
                "perf_profile_apply",
                &json!({"profile": profile, "bogus": 1}),
            )
            .expect_err("unknown arg");
        assert_eq!(err.code, "invalid_argument");
    }

    #[test]
    fn cmdpack_capability_gate_is_enforced() {
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        let mut mgr = SessionManager::new(config).expect("manager");
        // Inspect passes with read; write apply is denied.
        assert!(mgr.dispatch("perf_profiles_inspect", &json!({})).is_ok());
        let err = mgr
            .dispatch(
                "editor_pack_layout_apply",
                &json!({"visible_panels": ["viewport", "timeline"]}),
            )
            .expect_err("write denied");
        assert_eq!(err.code, "capability_denied");
        // Export-class apply is denied too (before confirm gate).
        let err = mgr
            .dispatch(
                "production_delivery_apply",
                &json!({"platform": "youtube", "total_frames": 90, "confirm_delivery": true}),
            )
            .expect_err("export denied");
        assert_eq!(err.code, "capability_denied");
    }

    #[test]
    fn scope_rejects_paths_outside_root() {
        let mut mgr = manager();
        let err = mgr
            .dispatch("project_open", &json!({"path": "/etc"}))
            .expect_err("outside root rejected");
        assert_eq!(err.code, "path_outside_workspace");
        let err = mgr
            .dispatch(
                "project_open",
                &json!({"path": "projects/examples/../../.."}),
            )
            .expect_err("traversal rejected");
        assert_eq!(err.code, "path_outside_workspace");
    }

    #[test]
    fn open_state_edit_undo_flow() {
        let mut mgr = manager();
        let state = mgr
            .dispatch(
                "project_open",
                &json!({"path": "projects/examples/fox-dialogue"}),
            )
            .expect("open");
        assert_eq!(state["project_name"], "fox-dialogue");
        assert_eq!(state["counts"]["dialogue_lines"], 4);
        let edited = mgr
            .dispatch(
                "edit_apply",
                &json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}),
            )
            .expect("edit");
        assert_eq!(edited["dirty"], true);
        assert_eq!(edited["undo_depth"], 1);
        let summary = mgr
            .dispatch("timeline_summary", &json!({}))
            .expect("timeline");
        assert_eq!(summary["dialogue"][0]["start_frame"], 30);
        mgr.dispatch("undo", &json!({})).expect("undo");
        let summary = mgr
            .dispatch("timeline_summary", &json!({}))
            .expect("timeline after undo");
        assert_ne!(summary["dialogue"][0]["start_frame"], 30);
    }

    #[test]
    fn batch_is_atomic_on_failure() {
        let mut mgr = manager();
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open");
        let err = mgr
            .dispatch(
                "edit_apply_batch",
                &json!({"edits": [
                    {"type": "moveDialogue", "index": 0, "start_frame": 30},
                    {"type": "deleteAction", "index": 99}
                ]}),
            )
            .expect_err("batch fails");
        assert_eq!(err.code, "validation_failed");
        let summary = mgr
            .dispatch("timeline_summary", &json!({}))
            .expect("timeline");
        assert_ne!(
            summary["dialogue"][0]["start_frame"], 30,
            "first edit must not land when the batch fails"
        );
    }

    #[test]
    fn read_only_capability_denies_edits() {
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open is read");
        let err = mgr
            .dispatch(
                "edit_apply",
                &json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 1}}),
            )
            .expect_err("edit denied");
        assert_eq!(err.code, "capability_denied");
    }

    #[test]
    fn audit_log_records_commands() {
        let dir = std::env::temp_dir().join(format!("rm-session-audit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let audit = dir.join("audit.jsonl");
        let mut config = SessionConfig::new(repo_root());
        config.audit_log = Some(audit.clone());
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open");
        let _ = mgr.dispatch("project_open", &json!({"path": "/etc"}));
        let text = std::fs::read_to_string(&audit).expect("audit log");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        let first: Value = serde_json::from_str(lines[0]).expect("json line");
        assert_eq!(first["command"], "project_open");
        assert_eq!(first["outcome"], "ok");
        assert!(first["args_sha256"].as_str().expect("hash").len() == 64);
        let second: Value = serde_json::from_str(lines[1]).expect("json line");
        assert_eq!(second["outcome"], "error:path_outside_workspace");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn multiple_named_sessions_are_independent() {
        let mut mgr = manager();
        mgr.dispatch(
            "project_open",
            &json!({"session_id": "a", "path": "projects/examples/spinning-cube"}),
        )
        .expect("open a");
        mgr.dispatch(
            "project_open",
            &json!({"session_id": "b", "path": "projects/examples/fox-dialogue"}),
        )
        .expect("open b");
        let a = mgr
            .dispatch("project_state", &json!({"session_id": "a"}))
            .expect("state a");
        let b = mgr
            .dispatch("project_state", &json!({"session_id": "b"}))
            .expect("state b");
        assert_eq!(a["project_name"], "spinning-cube");
        assert_eq!(b["project_name"], "fox-dialogue");
    }

    #[test]
    fn script_run_applies_atomically_and_undoes_as_one_step() {
        let mut mgr = manager();
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open");
        let outcome = mgr
            .dispatch(
                "script_run",
                &json!({"source": "add_scene({id: \"forest\", duration_frames: 90}); add_dialogue({scene: 1, text: \"ক্ষমা করো…\", start_frame: 5, duration_frames: 40}); \"done\";"}),
            )
            .expect("script runs");
        assert_eq!(outcome["output"], "done");
        assert_eq!(outcome["edits_applied"], 2);
        let state = mgr.dispatch("project_state", &json!({})).expect("state");
        assert_eq!(state["undo_depth"], 1);
        mgr.dispatch("undo", &json!({})).expect("undo");
        let state = mgr
            .dispatch("project_state", &json!({}))
            .expect("state after undo");
        assert_eq!(state["can_undo"], false);
    }

    #[test]
    fn script_run_dry_run_and_read_only_capability() {
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open");
        // Query-only script is allowed read-only.
        let outcome = mgr
            .dispatch("script_run", &json!({"source": "state().project_name;"}))
            .expect("query script");
        assert_eq!(outcome["output"], "spinning-cube");
        // Dry run collects without applying, also allowed.
        let outcome = mgr
            .dispatch(
                "script_run",
                &json!({"source": "add_scene({id: \"x\", duration_frames: 30});", "dry_run": true}),
            )
            .expect("dry run");
        assert_eq!(outcome["edits_collected"], 1);
        assert_eq!(outcome["edits_applied"], 0);
        // Applying edits is denied without the write capability.
        let err = mgr
            .dispatch(
                "script_run",
                &json!({"source": "add_scene({id: \"x\", duration_frames: 30});"}),
            )
            .expect_err("write denied");
        assert_eq!(err.code, "capability_denied");
        // Script errors carry the script_error code + span.
        let err = mgr
            .dispatch("script_run", &json!({"source": "let x = ;"}))
            .expect_err("parse error");
        assert_eq!(err.code, "script_error");
        assert!(
            err.message.contains("1:"),
            "span in message: {}",
            err.message
        );
    }

    #[test]
    fn node_commands_create_query_pick_and_cycle_error() {
        let mut mgr = manager();
        let dir =
            std::env::temp_dir().join(format!("rustmotion-session-nodes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Workspace root is the repo; create under target-like tmp
        // inside root is not allowed, so open fox and edit in memory.
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open");
        mgr.dispatch(
            "node_create",
            &json!({"name": "set", "kind": "group", "tags": ["stage"]}),
        )
        .expect("create group");
        mgr.dispatch(
            "node_create",
            &json!({
                "name": "tower", "kind": "mesh", "parent": "set",
                "position": [0.0, 1.0, 0.0], "scale": [1.0, 2.0, 1.0],
                "tags": ["prop"], "color": [1.0, 0.2, 0.1, 1.0],
            }),
        )
        .expect("create mesh");
        let query = mgr
            .dispatch("node_query", &json!({"tag": "prop"}))
            .expect("query");
        assert_eq!(query["count"], 1);
        assert_eq!(query["nodes"][0]["name"], "tower");
        assert_eq!(query["nodes"][0]["world_position"]["y"], 1.0);
        let pick = mgr
            .dispatch(
                "node_pick",
                &json!({"origin": [0.0, 1.0, 5.0], "direction": [0.0, 0.0, -1.0]}),
            )
            .expect("pick");
        assert_eq!(pick["hit"]["name"], "tower");
        let stats = mgr.dispatch("scene_stats", &json!({})).expect("stats");
        assert_eq!(stats["stats"]["authored_nodes"], 2);
        // Cycle reparent carries the stable world code.
        let err = mgr
            .dispatch("node_reparent", &json!({"uid": "set", "parent": "tower"}))
            .expect_err("cycle rejected");
        assert_eq!(err.code, "world_cycle", "{}", err.message);
        // Selection kind node.
        mgr.dispatch("selection_set", &json!({"kind": "node", "id": "tower"}))
            .expect("select node");
        // Prefab flow.
        mgr.dispatch(
            "prefab_create",
            &json!({
                "id": "lamp",
                "nodes": [{"name": "bulb", "kind": {"Mesh": {"geometry": "Sphere"}}}],
            }),
        )
        .expect("prefab");
        mgr.dispatch(
            "prefab_instantiate",
            &json!({"prefab": "lamp", "name": "lamp-1", "position": [2.0, 0.0, 0.0]}),
        )
        .expect("instantiate");
        let nodes = mgr.dispatch("scene_nodes", &json!({})).expect("nodes");
        assert!(nodes["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["name"] == "bulb"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
