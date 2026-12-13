//! Collaboration and ecosystem layer for RustMotion Studio
//! (10,000-item program, Wave 5).
//!
//! Why a new crate instead of modules in `rm-core` or
//! `rm-session`:
//!
//! - `rm-core` is the versioned project model only. It has no
//!   `serde_json` dependency and no subprocess or filesystem
//!   policy; comments, templates, and plugins would drag all of
//!   that into every consumer of the model (renderer included).
//! - `rm-session` and `rm-editor-bridge` both need comments,
//!   diff, templates, and plugins, and `rm-session` already
//!   depends on the bridge — putting this code in either one
//!   would create a dependency cycle or duplicate it.
//! - The plugin host therefore lives here and is generic over a
//!   session-command callback: the session layer passes a closure
//!   that dispatches into itself, the editor bridge passes a
//!   closure over its open project. Capability gating happens in
//!   this crate, before the callback is ever invoked.
//!
//! Everything here is file-based and git-friendly on purpose:
//! review state is a pretty-printed JSON sidecar next to
//! `project.ron`, templates and plugins are plain directories
//! with JSON manifests, and every write is atomic (temp file in
//! the same directory + rename), matching the editor save path.
#![forbid(unsafe_code)]

pub mod comments;
pub mod diff;
pub mod plugins;
pub mod templates;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod collab_acceptance;
pub mod collab_merge;
pub mod collab_presence;
pub mod collab_review;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{de::DeserializeOwned, Serialize};

/// Typed error for every collaboration operation. `code()` is the
/// stable machine-readable spelling the session/MCP layer and the
/// plugin protocol forward to callers.
#[derive(Debug, thiserror::Error)]
pub enum CollabError {
    #[error("invalid argument: {0}")]
    Invalid(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("capability denied: {0}")]
    CapabilityDenied(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("plugin error: {0}")]
    Plugin(String),
    #[error("timeout: {0}")]
    Timeout(String),
}

impl CollabError {
    pub fn code(&self) -> &'static str {
        match self {
            CollabError::Invalid(_) => "invalid_argument",
            CollabError::NotFound(_) => "not_found",
            CollabError::Conflict(_) => "conflict",
            CollabError::CapabilityDenied(_) => "capability_denied",
            CollabError::Io(_) => "io_error",
            CollabError::Parse(_) => "parse_error",
            CollabError::Plugin(_) => "plugin_error",
            CollabError::Timeout(_) => "timeout",
        }
    }
}

pub type CollabResult<T> = Result<T, CollabError>;

pub(crate) fn invalid(message: impl Into<String>) -> CollabError {
    CollabError::Invalid(message.into())
}

pub(crate) fn io(context: &str, source: std::io::Error) -> CollabError {
    CollabError::Io(format!("{context}: {source}"))
}

/// Wall-clock seconds since the Unix epoch. Review/plugin/worker
/// records are the only places wall-clock time appears; rendered
/// output never depends on it.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Atomically write `bytes` to `path`: write a uniquely named
/// temp file in the same directory, fsync-free rename over the
/// target (rename is atomic on POSIX; a crash leaves either the
/// old or the new file, never a torn one). Parent directories
/// are created.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> CollabResult<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&parent)
        .map_err(|e| io(&format!("cannot create {}", parent.display()), e))?;
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let unique = TMP_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp = parent.join(format!(".{file_name}.tmp-{}-{unique}", std::process::id()));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.flush()
    })();
    if let Err(e) = write_result {
        let _ = std::fs::remove_file(&tmp);
        return Err(io(&format!("cannot write {}", tmp.display()), e));
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        io(&format!("cannot rename to {}", path.display()), e)
    })
}

/// Serialize `value` as pretty JSON (2-space indent, trailing
/// newline — diffs stay readable in git) and write it atomically.
pub fn write_json_pretty<T: Serialize>(path: &Path, value: &T) -> CollabResult<()> {
    let mut text = serde_json::to_string_pretty(value)
        .map_err(|e| CollabError::Parse(format!("cannot serialize {}: {e}", path.display())))?;
    text.push('\n');
    atomic_write(path, text.as_bytes())
}

/// Read and parse a JSON file, naming the path in every error.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> CollabResult<T> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| io(&format!("cannot read {}", path.display()), e))?;
    serde_json::from_str(&text)
        .map_err(|e| CollabError::Parse(format!("cannot parse {}: {e}", path.display())))
}

/// Append one record to the shared JSON-lines audit log. The
/// record shape matches `rm-session`'s audit log exactly
/// (`timestamp_unix`, `session_id`, `command`, `args_sha256`,
/// `outcome`) so plugin-host entries and session entries can live
/// in the same file. Best-effort: audit failure never blocks the
/// operation, mirroring the session layer.
pub fn append_audit(
    path: &Path,
    session_id: &str,
    command: &str,
    args: &serde_json::Value,
    outcome: &str,
) {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(parent);
    }
    let record = serde_json::json!({
        "timestamp_unix": unix_now(),
        "session_id": session_id,
        "command": command,
        "args_sha256": rm_core::sha256_hex(args.to_string().as_bytes()),
        "outcome": outcome,
    });
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{record}");
    }
}
