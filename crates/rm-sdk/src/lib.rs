//! Typed automation client for RustMotion Studio (RM-0096).
//!
//! `rm-session` is the live control plane: named sessions, typed
//! commands dispatched by name with JSON arguments, asynchronous
//! render/export jobs, a workspace-root capability scope, and
//! structured errors with stable codes. The MCP server
//! (`rm-mcp`) exposes that contract over stdio for external
//! agents. This crate is the same contract for Rust programs
//! that embed the studio in-process: no JSON hand-assembly, no
//! stringly-typed command names at call sites, and responses
//! decoded into typed structs.
//!
//! ```no_run
//! use std::path::PathBuf;
//! use rm_sdk::{Client, SdkConfig};
//!
//! let mut client =
//!     Client::connect(SdkConfig::new(PathBuf::from("."))).unwrap();
//! let state = client.open_project("projects/examples/spinning-cube").unwrap();
//! assert_eq!(state.project_name, "spinning-cube");
//! let report = client.validate().unwrap();
//! assert!(report.valid);
//! ```
//!
//! Determinism and safety are inherited from `rm-session`, not
//! re-implemented here: every file operation must stay inside
//! the configured workspace root, capability scopes gate
//! read/write/export commands, and renders remain a pure
//! function of project data + frame + explicit options. The
//! [`Client::dispatch`] escape hatch reaches any session
//! command this typed surface does not wrap yet; it goes through
//! the same capability gate and audit log.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rm_session::{SessionConfig, SessionManager};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

/// One typed project edit, the same contract the editor and
/// MCP `edit_apply` use. Re-exported from `rm-editor-bridge`.
pub use rm_editor_bridge::Edit;
/// Capability scopes granted to the embedded session
/// (read / write / export). Re-exported from `rm-session`.
pub use rm_session::Capabilities;
/// Structured session error with a stable machine-readable
/// `code`. Re-exported from `rm-session`.
pub use rm_session::StructuredError;
/// Structural + asset validation report. Re-exported from
/// `rm-session` (defined by `rm-editor-bridge`).
pub use rm_session::ValidationReport;

/// Errors returned by every SDK call.
///
/// Session failures keep their stable `code` (see
/// `docs/ERROR_CODES.md`); match on [`SdkError::code`] rather
/// than on message prose.
#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    /// The session rejected or failed the command.
    #[error("[{code}] {message}", code = .0.code, message = .0.message)]
    Session(#[from] StructuredError),
    /// The caller passed an argument the SDK can reject before
    /// dispatch (empty path, empty edit batch, ...).
    #[error("invalid SDK argument: {0}")]
    InvalidArgument(String),
    /// A session response did not match the typed shape this
    /// SDK version expects — a version-skew bug, never a user
    /// error. The raw command name is included for diagnosis.
    #[error("cannot decode '{command}' response: {message}")]
    Decode { command: String, message: String },
    /// An asynchronous job finished as failed or cancelled.
    #[error("job {job_id} {status}: [{code}] {message}")]
    JobFailed {
        job_id: String,
        status: String,
        code: String,
        message: String,
    },
    /// [`Client::wait_job`] gave up polling; the job itself is
    /// still running and can be polled or cancelled by id.
    #[error("job {job_id} did not finish within {timeout_ms} ms")]
    JobTimeout { job_id: String, timeout_ms: u64 },
}

impl SdkError {
    /// Stable machine-readable code: the session error code for
    /// [`SdkError::Session`], otherwise a fixed SDK code.
    pub fn code(&self) -> &str {
        match self {
            SdkError::Session(e) => &e.code,
            SdkError::InvalidArgument(_) => "invalid_argument",
            SdkError::Decode { .. } => "decode_failed",
            SdkError::JobFailed { code, .. } => code,
            SdkError::JobTimeout { .. } => "job_timeout",
        }
    }

    /// True when the session denied the command for lack of a
    /// capability scope (see [`SdkConfig::read_only`]).
    pub fn is_capability_denied(&self) -> bool {
        self.code() == "capability_denied"
    }
}

pub type SdkResult<T> = Result<T, SdkError>;

/// How to embed a session. Mirrors `rm_session::SessionConfig`
/// plus the session id this client drives.
#[derive(Debug, Clone)]
pub struct SdkConfig {
    /// Every file operation must stay inside this root.
    pub workspace_root: PathBuf,
    /// Named session this client drives (`"default"` unless
    /// set). Independent clients with different ids share one
    /// workspace without sharing project state only when they
    /// also use separate [`Client`]s; one client = one session.
    pub session_id: String,
    /// Read/write/export capability scopes.
    pub capabilities: Capabilities,
    /// Append-only JSON-lines audit log; `None` disables it.
    pub audit_log: Option<PathBuf>,
    /// Opt-in crash-recovery journal; `None` disables it.
    pub journal_log: Option<PathBuf>,
    /// Force the software (fallback) GPU adapter for previews,
    /// renders and exports — CI sets this for llvmpipe.
    pub force_fallback_adapter: bool,
}

impl SdkConfig {
    /// Full read/write/export capabilities, default session.
    pub fn new(workspace_root: PathBuf) -> SdkConfig {
        SdkConfig {
            workspace_root,
            session_id: "default".to_string(),
            capabilities: Capabilities::default(),
            audit_log: None,
            journal_log: None,
            force_fallback_adapter: false,
        }
    }

    /// Inspection only: edits, saves and exports are denied by
    /// the session capability gate.
    pub fn read_only(workspace_root: PathBuf) -> SdkConfig {
        let mut config = SdkConfig::new(workspace_root);
        config.capabilities = Capabilities::read_only();
        config
    }

    pub fn with_session_id(mut self, session_id: impl Into<String>) -> SdkConfig {
        self.session_id = session_id.into();
        self
    }

    pub fn with_audit_log(mut self, audit_log: PathBuf) -> SdkConfig {
        self.audit_log = Some(audit_log);
        self
    }

    pub fn with_force_fallback_adapter(mut self, force: bool) -> SdkConfig {
        self.force_fallback_adapter = force;
        self
    }
}

/// One typed session command. [`Client`] convenience methods
/// are thin wrappers over these variants; constructing a
/// `Command` directly is useful for batching/logging automation
/// plans before executing them.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)] // typed automation command; Edit payload is the point
pub enum Command {
    OpenProject {
        path: String,
    },
    CreateProject {
        path: String,
        name: Option<String>,
    },
    CloseProject {
        confirm_discard: bool,
    },
    ProjectState {
        full: bool,
    },
    Validate,
    Save,
    SaveAs {
        path: String,
        copy_assets: bool,
    },
    SceneSummary,
    TimelineSummary,
    AssetList,
    ExamplesList {
        root: Option<String>,
    },
    ApplyEdit {
        edit: Edit,
    },
    ApplyBatch {
        edits: Vec<Edit>,
    },
    Undo,
    Redo,
    SetSelection {
        kind: String,
        id: String,
    },
    SetPlayhead {
        frame: u64,
    },
    PreviewFrame {
        frame: Option<u64>,
    },
    RenderFrames {
        options: RenderOptions,
    },
    ExportMp4 {
        options: ExportOptions,
    },
    JobStatus {
        job_id: String,
    },
    JobCancel {
        job_id: String,
    },
    SubtitlesExport {
        output: String,
        format: String,
        confirm_overwrite: bool,
    },
    AudioMix {
        output: String,
        confirm_overwrite: bool,
    },
}

impl Command {
    /// The session/MCP command name this variant dispatches to.
    pub fn name(&self) -> &'static str {
        match self {
            Command::OpenProject { .. } => "project_open",
            Command::CreateProject { .. } => "project_create",
            Command::CloseProject { .. } => "project_close",
            Command::ProjectState { .. } => "project_state",
            Command::Validate => "project_validate",
            Command::Save => "project_save",
            Command::SaveAs { .. } => "project_save_as",
            Command::SceneSummary => "scene_summary",
            Command::TimelineSummary => "timeline_summary",
            Command::AssetList => "asset_list",
            Command::ExamplesList { .. } => "examples_list",
            Command::ApplyEdit { .. } => "edit_apply",
            Command::ApplyBatch { .. } => "edit_apply_batch",
            Command::Undo => "undo",
            Command::Redo => "redo",
            Command::SetSelection { .. } => "selection_set",
            Command::SetPlayhead { .. } => "playhead_set",
            Command::PreviewFrame { .. } => "preview_frame",
            Command::RenderFrames { .. } => "render_frames",
            Command::ExportMp4 { .. } => "export_mp4",
            Command::JobStatus { .. } => "job_status",
            Command::JobCancel { .. } => "job_cancel",
            Command::SubtitlesExport { .. } => "subtitles_export",
            Command::AudioMix { .. } => "audio_mix",
        }
    }

    fn into_args(self, session_id: &str) -> SdkResult<Value> {
        let mut args = match self {
            Command::OpenProject { path } => json!({ "path": path }),
            Command::CreateProject { path, name } => {
                let mut args = json!({ "path": path });
                if let Some(name) = name {
                    args["name"] = json!(name);
                }
                args
            }
            Command::CloseProject { confirm_discard } => {
                json!({ "confirm_discard": confirm_discard })
            }
            Command::ProjectState { full } => {
                if full {
                    json!({ "mode": "full" })
                } else {
                    json!({})
                }
            }
            Command::Validate
            | Command::Save
            | Command::SceneSummary
            | Command::TimelineSummary
            | Command::AssetList
            | Command::Undo
            | Command::Redo => json!({}),
            Command::SaveAs { path, copy_assets } => {
                json!({ "path": path, "copy_assets": copy_assets })
            }
            Command::ExamplesList { root } => match root {
                Some(root) => json!({ "root": root }),
                None => json!({}),
            },
            Command::ApplyEdit { edit } => {
                let edit = serde_json::to_value(&edit).map_err(|e| SdkError::Decode {
                    command: "edit_apply".to_string(),
                    message: format!("cannot serialize edit: {e}"),
                })?;
                json!({ "edit": edit })
            }
            Command::ApplyBatch { edits } => {
                if edits.is_empty() {
                    return Err(SdkError::InvalidArgument(
                        "edit batch must contain at least one edit".to_string(),
                    ));
                }
                let edits = serde_json::to_value(&edits).map_err(|e| SdkError::Decode {
                    command: "edit_apply_batch".to_string(),
                    message: format!("cannot serialize edits: {e}"),
                })?;
                json!({ "edits": edits })
            }
            Command::SetSelection { kind, id } => json!({ "kind": kind, "id": id }),
            Command::SetPlayhead { frame } => json!({ "frame": frame }),
            Command::PreviewFrame { frame } => match frame {
                Some(frame) => json!({ "frame": frame }),
                None => json!({}),
            },
            Command::RenderFrames { options } => options.into_args(),
            Command::ExportMp4 { options } => options.into_args(),
            Command::JobStatus { job_id } | Command::JobCancel { job_id } => {
                json!({ "job_id": job_id })
            }
            Command::SubtitlesExport {
                output,
                format,
                confirm_overwrite,
            } => json!({
                "output": output,
                "format": format,
                "confirm_overwrite": confirm_overwrite,
            }),
            Command::AudioMix {
                output,
                confirm_overwrite,
            } => json!({ "output": output, "confirm_overwrite": confirm_overwrite }),
        };
        args["session_id"] = json!(session_id);
        Ok(args)
    }
}

/// Options for [`Client::render_frames`] (async job).
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Output directory, inside the workspace root. Frames are
    /// written as `frame_XXXXXX.png` plus `render-manifest.json`.
    pub output: String,
    /// First frame (inclusive); default 0.
    pub start_frame: Option<u64>,
    /// End frame (exclusive); default the project duration.
    pub end_frame: Option<u64>,
    /// `preview | standard | film`; applied to a clone, never
    /// mutating the session project.
    pub render_profile: Option<String>,
}

impl RenderOptions {
    pub fn new(output: impl Into<String>) -> RenderOptions {
        RenderOptions {
            output: output.into(),
            start_frame: None,
            end_frame: None,
            render_profile: None,
        }
    }

    pub fn frames(mut self, start_frame: u64, end_frame: u64) -> RenderOptions {
        self.start_frame = Some(start_frame);
        self.end_frame = Some(end_frame);
        self
    }

    fn into_args(self) -> Value {
        let mut args = json!({ "output": self.output });
        if let Some(start) = self.start_frame {
            args["start_frame"] = json!(start);
        }
        if let Some(end) = self.end_frame {
            args["end_frame"] = json!(end);
        }
        if let Some(profile) = self.render_profile {
            args["render_profile"] = json!(profile);
        }
        args
    }
}

/// Options for [`Client::export_mp4`] (async job).
#[derive(Debug, Clone)]
pub struct ExportOptions {
    /// Output MP4 path, inside the workspace root.
    pub output: String,
    /// `draft | standard | high`.
    pub quality: String,
    /// `h264 | hevc | av1`.
    pub codec: String,
    /// Keep the intermediate frame sequence after encoding.
    pub keep_frames: bool,
    /// Two-pass loudness normalization to -14 LUFS.
    pub loudnorm: bool,
    /// Required when `output` already exists; without it the
    /// session returns `approval_required` instead of
    /// overwriting.
    pub confirm_overwrite: bool,
    /// `preview | standard | film`.
    pub render_profile: Option<String>,
}

impl ExportOptions {
    pub fn new(output: impl Into<String>) -> ExportOptions {
        ExportOptions {
            output: output.into(),
            quality: "standard".to_string(),
            codec: "h264".to_string(),
            keep_frames: false,
            loudnorm: false,
            confirm_overwrite: false,
            render_profile: None,
        }
    }

    fn into_args(self) -> Value {
        let mut args = json!({
            "output": self.output,
            "quality": self.quality,
            "codec": self.codec,
            "keep_frames": self.keep_frames,
            "loudnorm": self.loudnorm,
            "confirm_overwrite": self.confirm_overwrite,
        });
        if let Some(profile) = self.render_profile {
            args["render_profile"] = json!(profile);
        }
        args
    }
}

/// Entity counts in [`ProjectState`].
#[derive(Debug, Clone, Deserialize)]
pub struct StateCounts {
    pub objects: usize,
    pub characters: usize,
    pub actions: usize,
    pub audio_clips: usize,
    pub dialogue_lines: usize,
    pub subtitle_cues: usize,
    pub layers: usize,
    pub transitions: usize,
    pub nodes: usize,
    pub prefabs: usize,
}

/// Summary state of the open project (the `project_open` /
/// `project_state` / edit / undo / save response shape).
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectState {
    pub session_id: String,
    pub project_name: String,
    pub format_version: u32,
    pub project_dir: String,
    pub project_file: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_frames: u64,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_depth: usize,
    pub redo_depth: usize,
    pub playhead_frame: u64,
    pub counts: StateCounts,
    pub validation: ValidationReport,
}

impl ProjectState {
    /// Timeline length in seconds (`duration_frames / fps`).
    pub fn duration_seconds(&self) -> f64 {
        if self.fps == 0 {
            0.0
        } else {
            self.duration_frames as f64 / self.fps as f64
        }
    }
}

/// One scene row in [`SceneSummary`].
#[derive(Debug, Clone, Deserialize)]
pub struct SceneSummaryEntry {
    pub index: usize,
    pub uid: String,
    pub id: String,
    pub name: String,
    pub duration_frames: u64,
    pub start_frame: u64,
    pub objects: usize,
    pub characters: usize,
    pub actions: usize,
    pub dialogue_lines: usize,
    pub layers: usize,
    pub groups: usize,
}

/// Typed `scene_summary` response (counts + scene table; the
/// full object/character tables stay available via
/// [`Client::dispatch`]).
#[derive(Debug, Clone, Deserialize)]
pub struct SceneSummary {
    pub project_name: String,
    pub format_version: u32,
    pub resolution: [u32; 2],
    pub fps: u32,
    pub duration_frames: u64,
    pub scenes: Vec<SceneSummaryEntry>,
}

/// One action row in [`TimelineSummary`].
#[derive(Debug, Clone, Deserialize)]
pub struct TimelineAction {
    pub index: usize,
    pub character: String,
    pub clip: String,
    pub start_frame: u64,
    pub end_frame: u64,
    pub blend_in_frames: u64,
}

/// One dialogue row in [`TimelineSummary`].
#[derive(Debug, Clone, Deserialize)]
pub struct TimelineDialogue {
    pub index: usize,
    pub character: String,
    pub text: String,
    pub language: String,
    pub start_frame: u64,
    pub end_frame: u64,
}

/// Typed `timeline_summary` response.
#[derive(Debug, Clone, Deserialize)]
pub struct TimelineSummary {
    pub duration_frames: u64,
    pub fps: u32,
    #[serde(default)]
    pub actions: Vec<TimelineAction>,
    #[serde(default)]
    pub dialogue: Vec<TimelineDialogue>,
    /// Overlap warnings computed by the session.
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// One row in [`Client::asset_list`].
#[derive(Debug, Clone, Deserialize)]
pub struct AssetEntry {
    pub path: String,
    /// `model | audio | image | font | other`.
    #[serde(rename = "type")]
    pub kind: String,
    pub exists: bool,
    pub size_bytes: u64,
    pub sha256: Option<String>,
}

/// One row in [`Client::examples_list`].
#[derive(Debug, Clone, Deserialize)]
pub struct ExampleEntry {
    pub name: String,
    pub path: String,
}

/// One rendered preview frame (PNG, base64) plus the adapter
/// that rendered it — adapter honesty applies to SDK callers
/// too: check `adapter` before claiming GPU rendering.
#[derive(Debug, Clone, Deserialize)]
pub struct PreviewImage {
    pub frame: u64,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    pub png_base64: String,
    pub adapter: Value,
}

/// Async job lifecycle states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            JobStatus::Queued => "queued",
            JobStatus::Running => "running",
            JobStatus::Completed => "completed",
            JobStatus::Failed => "failed",
            JobStatus::Cancelled => "cancelled",
        }
    }
}

/// Handle returned when an async job starts.
#[derive(Debug, Clone, Deserialize)]
pub struct JobRef {
    pub job_id: String,
    pub session_id: String,
    pub kind: String,
    pub status: JobStatus,
}

/// Structured error attached to a failed job.
#[derive(Debug, Clone, Deserialize)]
pub struct JobErrorInfo {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub hint: Option<String>,
}

/// Full job snapshot (`job_status` response).
#[derive(Debug, Clone, Deserialize)]
pub struct JobInfo {
    pub job_id: String,
    pub session_id: String,
    pub kind: String,
    pub status: JobStatus,
    pub stage: String,
    pub frame: u64,
    pub total_frames: u64,
    pub message: String,
    pub elapsed_ms: u64,
    pub progress_sequence: u64,
    #[serde(default)]
    pub result: Option<Value>,
    #[serde(default)]
    pub error: Option<JobErrorInfo>,
}

/// Typed `subtitles_export` response.
#[derive(Debug, Clone, Deserialize)]
pub struct SubtitleExport {
    pub output: String,
    pub format: String,
    pub cues: usize,
    pub bytes: usize,
    pub sha256: String,
}

/// Typed `audio_mix` response; `stats` is the session mix
/// statistics object (peak/RMS/limiter counts).
#[derive(Debug, Clone, Deserialize)]
pub struct AudioMix {
    pub output: String,
    pub stats: Value,
}

fn require_path(path: &str, what: &str) -> SdkResult<()> {
    if path.trim().is_empty() {
        return Err(SdkError::InvalidArgument(format!(
            "{what} path must not be empty"
        )));
    }
    Ok(())
}

/// In-process typed client over one `rm-session` session.
///
/// Paths passed to methods are resolved by the session inside
/// the configured workspace root (relative paths join the
/// root; anything escaping it is rejected with
/// `path_outside_workspace`).
pub struct Client {
    manager: SessionManager,
    session_id: String,
}

impl Client {
    /// Embed a session with the given configuration. Fails
    /// closed when the workspace root cannot be resolved or a
    /// configured audit log is unwritable.
    pub fn connect(config: SdkConfig) -> SdkResult<Client> {
        let session_id = config.session_id.clone();
        let manager = SessionManager::new(SessionConfig {
            workspace_root: config.workspace_root,
            audit_log: config.audit_log,
            journal_log: config.journal_log,
            capabilities: config.capabilities,
            force_fallback_adapter: config.force_fallback_adapter,
        })?;
        Ok(Client {
            manager,
            session_id,
        })
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    pub fn workspace_root(&self) -> &Path {
        self.manager.workspace_root()
    }

    pub fn capabilities(&self) -> Capabilities {
        self.manager.capabilities()
    }

    /// Drain session/job notifications (the same stream the MCP
    /// transport forwards as `rustmotion/*` notifications).
    pub fn take_notifications(&mut self) -> Vec<Value> {
        self.manager.take_notifications()
    }

    /// Escape hatch: dispatch any session command by name with
    /// raw JSON arguments. `session_id` is injected when the
    /// caller did not set one. Capability gating and audit
    /// logging apply exactly as for typed commands.
    pub fn dispatch(&mut self, command: &str, mut args: Value) -> SdkResult<Value> {
        if !args.is_object() {
            return Err(SdkError::InvalidArgument(
                "command arguments must be a JSON object".to_string(),
            ));
        }
        if args.get("session_id").is_none() {
            args["session_id"] = json!(self.session_id);
        }
        Ok(self.manager.dispatch(command, &args)?)
    }

    /// Execute one typed [`Command`], returning the raw JSON
    /// response. Prefer the typed convenience methods when one
    /// exists for the command.
    pub fn execute(&mut self, command: Command) -> SdkResult<Value> {
        let name = command.name();
        let args = command.into_args(&self.session_id.clone())?;
        Ok(self.manager.dispatch(name, &args)?)
    }

    fn execute_typed<T: DeserializeOwned>(&mut self, command: Command) -> SdkResult<T> {
        let name = command.name();
        let value = self.execute(command)?;
        serde_json::from_value(value).map_err(|e| SdkError::Decode {
            command: name.to_string(),
            message: e.to_string(),
        })
    }

    /// Open a project directory or `project.ron` file.
    pub fn open_project(&mut self, path: &str) -> SdkResult<ProjectState> {
        require_path(path, "project")?;
        self.execute_typed(Command::OpenProject {
            path: path.to_string(),
        })
    }

    /// Create a new project in a directory that must not
    /// already contain files.
    pub fn create_project(&mut self, path: &str, name: Option<&str>) -> SdkResult<ProjectState> {
        require_path(path, "project")?;
        self.execute_typed(Command::CreateProject {
            path: path.to_string(),
            name: name.map(str::to_string),
        })
    }

    /// Close the open project. Unsaved changes require
    /// `confirm_discard = true`, otherwise the session returns
    /// `approval_required`.
    pub fn close_project(&mut self, confirm_discard: bool) -> SdkResult<Value> {
        self.execute(Command::CloseProject { confirm_discard })
    }

    pub fn project_state(&mut self) -> SdkResult<ProjectState> {
        self.execute_typed(Command::ProjectState { full: false })
    }

    /// Structural + asset validation of the open project.
    pub fn validate(&mut self) -> SdkResult<ValidationReport> {
        self.execute_typed(Command::Validate)
    }

    /// Save atomically; the session verifies the written file
    /// parses back to exactly the in-memory model.
    pub fn save(&mut self) -> SdkResult<ProjectState> {
        self.execute_typed(Command::Save)
    }

    pub fn save_as(&mut self, path: &str, copy_assets: bool) -> SdkResult<Value> {
        require_path(path, "save-as")?;
        self.execute(Command::SaveAs {
            path: path.to_string(),
            copy_assets,
        })
    }

    pub fn scene_summary(&mut self) -> SdkResult<SceneSummary> {
        self.execute_typed(Command::SceneSummary)
    }

    pub fn timeline_summary(&mut self) -> SdkResult<TimelineSummary> {
        self.execute_typed(Command::TimelineSummary)
    }

    pub fn asset_list(&mut self) -> SdkResult<Vec<AssetEntry>> {
        #[derive(Deserialize)]
        struct Assets {
            assets: Vec<AssetEntry>,
        }
        let value: Assets = self.execute_typed(Command::AssetList)?;
        Ok(value.assets)
    }

    /// List example projects under `root` (default
    /// `projects/examples` inside the workspace).
    pub fn examples_list(&mut self, root: Option<&str>) -> SdkResult<Vec<ExampleEntry>> {
        #[derive(Deserialize)]
        struct Examples {
            examples: Vec<ExampleEntry>,
        }
        let value: Examples = self.execute_typed(Command::ExamplesList {
            root: root.map(str::to_string),
        })?;
        Ok(value.examples)
    }

    /// Apply one typed edit (one undo step).
    pub fn apply_edit(&mut self, edit: Edit) -> SdkResult<ProjectState> {
        self.execute_typed(Command::ApplyEdit { edit })
    }

    /// Apply edits atomically: either every edit lands (one
    /// undo step) or none does.
    pub fn apply_batch(&mut self, edits: Vec<Edit>) -> SdkResult<ProjectState> {
        self.execute_typed(Command::ApplyBatch { edits })
    }

    pub fn undo(&mut self) -> SdkResult<ProjectState> {
        self.execute_typed(Command::Undo)
    }

    pub fn redo(&mut self) -> SdkResult<ProjectState> {
        self.execute_typed(Command::Redo)
    }

    /// Select an entity by kind (`object`, `character`,
    /// `layer`, `scene`, `uid`, `node`, ...) and id. Existence
    /// is validated by the session.
    pub fn set_selection(&mut self, kind: &str, id: &str) -> SdkResult<Value> {
        self.execute(Command::SetSelection {
            kind: kind.to_string(),
            id: id.to_string(),
        })
    }

    pub fn set_playhead(&mut self, frame: u64) -> SdkResult<u64> {
        let value = self.execute(Command::SetPlayhead { frame })?;
        Ok(value["playhead_frame"].as_u64().unwrap_or(frame))
    }

    /// Render one preview frame synchronously (PNG base64).
    /// `None` renders at the playhead.
    pub fn preview_frame(&mut self, frame: Option<u64>) -> SdkResult<PreviewImage> {
        self.execute_typed(Command::PreviewFrame { frame })
    }

    /// Start an async frame-range render job.
    pub fn render_frames(&mut self, options: RenderOptions) -> SdkResult<JobRef> {
        require_path(&options.output, "render output")?;
        self.execute_typed(Command::RenderFrames { options })
    }

    /// Start an async MP4 export job (render + mix + encode +
    /// ffprobe validation inside the session worker).
    pub fn export_mp4(&mut self, options: ExportOptions) -> SdkResult<JobRef> {
        require_path(&options.output, "export output")?;
        self.execute_typed(Command::ExportMp4 { options })
    }

    pub fn job_status(&mut self, job_id: &str) -> SdkResult<JobInfo> {
        self.execute_typed(Command::JobStatus {
            job_id: job_id.to_string(),
        })
    }

    /// Request cooperative cancellation (stops at the next
    /// frame boundary).
    pub fn job_cancel(&mut self, job_id: &str) -> SdkResult<Value> {
        self.execute(Command::JobCancel {
            job_id: job_id.to_string(),
        })
    }

    /// Poll a job until it completes, fails, is cancelled, or
    /// `timeout` elapses. Completion returns the final
    /// snapshot (including its `result` payload); failure and
    /// cancellation are [`SdkError::JobFailed`] carrying the
    /// session error code.
    pub fn wait_job(&mut self, job_id: &str, timeout: Duration) -> SdkResult<JobInfo> {
        self.wait_job_with_poll(job_id, timeout, Duration::from_millis(50))
    }

    pub fn wait_job_with_poll(
        &mut self,
        job_id: &str,
        timeout: Duration,
        poll_interval: Duration,
    ) -> SdkResult<JobInfo> {
        let deadline = Instant::now() + timeout;
        loop {
            let info = self.job_status(job_id)?;
            match info.status {
                JobStatus::Completed => return Ok(info),
                JobStatus::Failed | JobStatus::Cancelled => {
                    let (code, message) = match &info.error {
                        Some(error) => (error.code.clone(), error.message.clone()),
                        None => (
                            if info.status == JobStatus::Cancelled {
                                "job_cancelled".to_string()
                            } else {
                                "job_failed".to_string()
                            },
                            info.message.clone(),
                        ),
                    };
                    return Err(SdkError::JobFailed {
                        job_id: job_id.to_string(),
                        status: info.status.as_str().to_string(),
                        code,
                        message,
                    });
                }
                JobStatus::Queued | JobStatus::Running => {
                    if Instant::now() >= deadline {
                        return Err(SdkError::JobTimeout {
                            job_id: job_id.to_string(),
                            timeout_ms: timeout.as_millis() as u64,
                        });
                    }
                    std::thread::sleep(poll_interval);
                }
            }
        }
    }

    /// Export subtitle cues (`srt | vtt | json`).
    pub fn subtitles_export(
        &mut self,
        output: &str,
        format: &str,
        confirm_overwrite: bool,
    ) -> SdkResult<SubtitleExport> {
        require_path(output, "subtitle output")?;
        self.execute_typed(Command::SubtitlesExport {
            output: output.to_string(),
            format: format.to_string(),
            confirm_overwrite,
        })
    }

    /// Mix the project audio timeline to a 48 kHz stereo WAV.
    pub fn audio_mix(&mut self, output: &str, confirm_overwrite: bool) -> SdkResult<AudioMix> {
        require_path(output, "mix output")?;
        self.execute_typed(Command::AudioMix {
            output: output.to_string(),
            confirm_overwrite,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn client() -> Client {
        Client::connect(SdkConfig::new(repo_root()).with_force_fallback_adapter(true))
            .expect("client")
    }

    #[test]
    fn open_validate_summarize_example_project() {
        let mut client = client();
        let state = client
            .open_project("projects/examples/fox-dialogue")
            .expect("open");
        assert_eq!(state.project_name, "fox-dialogue");
        assert_eq!((state.width, state.height, state.fps), (640, 360, 30));
        assert_eq!(state.duration_frames, 360);
        assert!(!state.dirty);
        assert_eq!(state.counts.dialogue_lines, 4);
        assert!(state.validation.valid, "{:?}", state.validation.errors);

        let report = client.validate().expect("validate");
        assert!(report.valid);
        assert_eq!(report.dialogue_lines, 4);

        let scene = client.scene_summary().expect("scene summary");
        assert_eq!(scene.resolution, [640, 360]);
        assert_eq!(scene.duration_frames, 360);

        let timeline = client.timeline_summary().expect("timeline");
        assert_eq!(timeline.dialogue.len(), 4);
        assert_eq!(timeline.duration_frames, 360);

        let assets = client.asset_list().expect("assets");
        assert!(!assets.is_empty());
        assert!(assets.iter().all(|a| a.exists), "{assets:?}");

        let examples = client.examples_list(None).expect("examples");
        assert!(examples.iter().any(|e| e.name == "spinning-cube"));
        assert!(examples.iter().any(|e| e.name == "fox-dialogue"));
    }

    #[test]
    fn typed_edit_undo_redo_and_playhead_selection() {
        let mut client = client();
        client
            .open_project("projects/examples/fox-dialogue")
            .expect("open");
        let before = client.timeline_summary().expect("timeline");
        let original_start = before.dialogue[0].start_frame;

        let edited = client
            .apply_edit(Edit::MoveDialogue {
                index: 0,
                start_frame: 30,
            })
            .expect("edit");
        assert!(edited.dirty);
        assert_eq!(edited.undo_depth, 1);
        let after = client.timeline_summary().expect("timeline after edit");
        assert_eq!(after.dialogue[0].start_frame, 30);

        let undone = client.undo().expect("undo");
        assert!(undone.can_redo);
        let restored = client.timeline_summary().expect("timeline after undo");
        assert_eq!(restored.dialogue[0].start_frame, original_start);

        client.redo().expect("redo");
        let redone = client.timeline_summary().expect("timeline after redo");
        assert_eq!(redone.dialogue[0].start_frame, 30);
        client.undo().expect("undo again");

        assert_eq!(client.set_playhead(42).expect("playhead"), 42);
        let err = client.set_playhead(360).expect_err("playhead range");
        assert_eq!(err.code(), "validation_failed");

        client.set_selection("object", "ground").expect("selection");
        let err = client
            .set_selection("object", "no-such-object")
            .expect_err("selection existence");
        assert_eq!(err.code(), "not_found");
    }

    #[test]
    fn batch_is_atomic_and_empty_batch_rejected() {
        let mut client = client();
        client
            .open_project("projects/examples/fox-dialogue")
            .expect("open");
        let err = client.apply_batch(Vec::new()).expect_err("empty batch");
        assert_eq!(err.code(), "invalid_argument");

        let err = client
            .apply_batch(vec![
                Edit::MoveDialogue {
                    index: 0,
                    start_frame: 30,
                },
                Edit::DeleteAction { index: 99 },
            ])
            .expect_err("batch fails atomically");
        assert_eq!(err.code(), "validation_failed");
        let timeline = client.timeline_summary().expect("timeline");
        assert_ne!(timeline.dialogue[0].start_frame, 30);
    }

    #[test]
    fn read_only_client_is_denied_edits_and_exports() {
        let mut client =
            Client::connect(SdkConfig::read_only(repo_root())).expect("read-only client");
        client
            .open_project("projects/examples/spinning-cube")
            .expect("open is read");
        let err = client
            .apply_edit(Edit::MoveDialogue {
                index: 0,
                start_frame: 1,
            })
            .expect_err("edit denied");
        assert!(err.is_capability_denied(), "{err}");
        let err = client
            .export_mp4(ExportOptions::new("output/sdk-denied.mp4"))
            .expect_err("export denied");
        assert!(err.is_capability_denied(), "{err}");
    }

    #[test]
    fn paths_outside_workspace_and_unknown_commands_are_typed_errors() {
        let mut client = client();
        let err = client.open_project("/etc").expect_err("outside root");
        assert_eq!(err.code(), "path_outside_workspace");
        let err = client
            .dispatch("no_such_command", json!({}))
            .expect_err("unknown command");
        assert_eq!(err.code(), "unknown_tool");
        let err = client.open_project("  ").expect_err("empty path");
        assert_eq!(err.code(), "invalid_argument");
    }

    #[test]
    fn render_and_export_helpers_validate_before_spawning_jobs() {
        // Argument validation happens in the session before any
        // worker thread (or GPU) is involved, so these execute
        // real session commands without rendering.
        let mut client = client();
        client
            .open_project("projects/examples/spinning-cube")
            .expect("open");
        let err = client
            .render_frames(RenderOptions::new("output/sdk-frames").frames(50, 999))
            .expect_err("range outside project");
        assert_eq!(err.code(), "validation_failed");

        // project.ron exists inside the root: export must refuse
        // to overwrite it without confirm_overwrite.
        let err = client
            .export_mp4(ExportOptions::new(
                "projects/examples/spinning-cube/project.ron",
            ))
            .expect_err("overwrite approval");
        assert_eq!(err.code(), "approval_required");

        let err = client.job_status("job-999").expect_err("unknown job");
        assert_eq!(err.code(), "not_found");
    }

    #[test]
    fn save_round_trips_through_a_temp_workspace() {
        let dir = std::env::temp_dir().join(format!("rm-sdk-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let project_dir = dir.join("cube");
        std::fs::create_dir_all(&project_dir).expect("mkdir");
        std::fs::copy(
            repo_root().join("projects/examples/spinning-cube/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy example");

        let mut client = Client::connect(SdkConfig::new(dir.clone())).expect("client");
        let state = client.open_project("cube").expect("open copy");
        assert_eq!(state.project_name, "spinning-cube");
        client
            .apply_edit(Edit::SetProjectSettings {
                name: "sdk-renamed".to_string(),
                width: state.width,
                height: state.height,
                fps: state.fps,
                duration_frames: state.duration_frames,
                background: None,
            })
            .expect("rename edit");
        let saved = client.save().expect("save");
        assert!(!saved.dirty);
        client.close_project(false).expect("close");

        let reopened = client.open_project("cube").expect("reopen");
        assert_eq!(reopened.project_name, "sdk-renamed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn command_names_match_session_contract() {
        assert_eq!(
            Command::OpenProject {
                path: "x".to_string()
            }
            .name(),
            "project_open"
        );
        assert_eq!(Command::Validate.name(), "project_validate");
        assert_eq!(
            Command::ExportMp4 {
                options: ExportOptions::new("out.mp4")
            }
            .name(),
            "export_mp4"
        );
        assert_eq!(
            Command::JobStatus {
                job_id: "job-1".to_string()
            }
            .name(),
            "job_status"
        );
    }
}
