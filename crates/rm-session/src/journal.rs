//! Crash-recovery journal (Wave 6).
//!
//! Opt-in via [`SessionConfig::journal_log`](crate::SessionConfig):
//! when set, every *successful* mutating command on the
//! [`JOURNAL_COMMANDS`] allowlist is appended as one JSON line
//! `{seq, timestamp, session_id, command, args}`. Unlike the
//! audit log (which stores only a SHA-256 of the arguments and
//! therefore cannot replay), the journal stores the arguments
//! verbatim so [`recover_from_journal`] can rebuild session
//! state after a crash by replaying them in order.
//!
//! That makes the journal sensitive: it contains project
//! content (dialogue text, comment bodies, paths). It is off by
//! default, never written unless explicitly configured, and
//! should be treated like the project files themselves.
//!
//! Honest limits:
//! - The journal entry is appended *after* the command succeeds,
//!   so a crash between the mutation and the append loses that
//!   one command. This is recovery, not a write-ahead log.
//! - Replay stops at the first failure (corrupt line, sequence
//!   regression, or a command that no longer applies) and
//!   reports it; later entries are counted as skipped, never
//!   silently applied out of order.
//! - `project_create` / `template_instantiate` refuse a
//!   non-empty destination, so replaying them into a workspace
//!   where the destination already exists stops recovery at
//!   that entry. Recover into the workspace as it was, or
//!   remove the destination first.
//! - `plugin_run` is not journaled (it executes code; replaying
//!   it would re-run the plugin). Mutating session commands a
//!   plugin makes through its callback *are* journaled
//!   individually, because journaling happens in
//!   `dispatch_inner`, below both entry points. Likewise
//!   `script_debug_stop` itself is not journaled (debugger
//!   sessions are not replayable), but edits it applies are
//!   appended as the equivalent `edit_apply_batch`.
//! - Viewport sidecar mutations (`viewport_state` set/reset,
//!   `viewport_bookmark` add/apply/delete, `viewport_frame`
//!   apply) and `viewport_transform` are journaled (Wave 17):
//!   they are editor working state, like selection/playhead,
//!   and replay deterministically against the recovered
//!   project. `viewport_snapshot` records are excluded as
//!   review artifacts (wall-clock ids would duplicate on
//!   replay); `viewport_agent_presence` is a read.
//! - Multi-action commands are journaled only for their
//!   mutating actions (see [`should_journal`]): read actions
//!   and dry runs of journaled commands are not recorded.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{unix_now, SessionConfig, SessionManager, SessionResult, StructuredError};

/// Mutating commands recorded in the crash-recovery journal,
/// derived at compile time from the shared command registry
/// (`registry::COMMAND_REGISTRY`, the single source of truth —
/// RM-1552/1600). Everything else is in [`EXCLUDED_COMMANDS`]
/// with its exclusion reason: reads, preview/render/export
/// jobs and artifacts, job control, `plugin_run`, debugger
/// sessions — those either do not change session/project state
/// or must not be silently regenerated during recovery.
///
/// `project_close` is included even though it only changes
/// session state: without it, replay would leave a project open
/// that the original session had closed, and a later journaled
/// edit could land on the wrong project.
///
/// The array lengths are literal so adding a registry row
/// without updating them is a compile error (overflow) or a
/// registry-test failure (shortfall), never silent drift.
pub const JOURNAL_COMMANDS: &[&str] = &journaled_names();

/// Commands excluded from the journal, with the reason
/// category (`read_only`, `job_control`, `artifact`,
/// `code_exec`, `debug_session`), derived from the registry.
/// `JOURNAL_COMMANDS` and `EXCLUDED_COMMANDS` partition the
/// full dispatch command set; a registry test asserts it.
pub const EXCLUDED_COMMANDS: &[(&str, &str)] = &excluded_names();

const fn journaled_names() -> [&'static str; 95] {
    let mut names = [""; 95];
    let mut index = 0;
    let mut i = 0;
    while i < crate::registry::COMMAND_REGISTRY.len() {
        let info = &crate::registry::COMMAND_REGISTRY[i];
        if info.journaled {
            names[index] = info.name;
            index += 1;
        }
        i += 1;
    }
    names
}

const fn excluded_names() -> [(&'static str, &'static str); 165] {
    let mut names = [("", ""); 165];
    let mut index = 0;
    let mut i = 0;
    while i < crate::registry::COMMAND_REGISTRY.len() {
        let info = &crate::registry::COMMAND_REGISTRY[i];
        if let Some(reason) = info.journal_exclusion {
            names[index] = (info.name, reason.as_str());
            index += 1;
        }
        i += 1;
    }
    names
}

/// Whether `command` is on the journal allowlist at all. This
/// is the replay gate: journal files may only ever execute
/// allowlisted commands.
pub fn is_journaled_command(command: &str) -> bool {
    JOURNAL_COMMANDS.contains(&command)
}

/// Whether this successful call should be appended to the
/// journal. Allowlist membership plus argument refinement for
/// multi-action commands, so read actions and dry runs are not
/// recorded (replaying them would be a no-op, but they would
/// bloat the journal and, for `viewport_bookmark` apply-style
/// actions, risk side effects out of context):
/// - `viewport_state`: only `set`/`reset`
/// - `viewport_bookmark`: only `add`/`apply`/`delete`
/// - `viewport_frame`: only `apply=true`
/// - `viewport_transform`, `script_run`: only non-dry-run
/// - `rig_auto`: only `apply=true`; `rig_build`: unless
///   `apply=false`
pub(crate) fn should_journal(command: &str, args: &Value) -> bool {
    if !is_journaled_command(command) {
        return false;
    }
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    match command {
        "viewport_state" => matches!(action.as_str(), "set" | "reset"),
        "viewport_bookmark" => matches!(action.as_str(), "add" | "apply" | "delete"),
        "viewport_frame" => args.get("apply").and_then(Value::as_bool) == Some(true),
        "viewport_transform" | "script_run" => {
            args.get("dry_run").and_then(Value::as_bool) != Some(true)
        }
        // Phase C pack applies: dry runs only plan, never record.
        name if crate::cmdpack_index::spec_for(name).is_some() => {
            args.get("dry_run").and_then(Value::as_bool) != Some(true)
        }
        "rig_auto" => args.get("apply").and_then(Value::as_bool) == Some(true),
        "rig_build" => args.get("apply").and_then(Value::as_bool) != Some(false),
        _ => true,
    }
}

/// One journal line. `seq` is strictly increasing across the
/// whole file, including across process restarts (startup scans
/// the existing file). `timestamp` is Unix seconds, recorded
/// for humans; replay order comes from `seq`/file order only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub seq: u64,
    #[serde(default)]
    pub timestamp: u64,
    #[serde(default = "default_session_id")]
    pub session_id: String,
    pub command: String,
    #[serde(default = "empty_args")]
    pub args: Value,
}

fn default_session_id() -> String {
    "default".to_string()
}

fn empty_args() -> Value {
    json!({})
}

/// One replay failure. Replay stops at the first failure, so a
/// report holds at most one replay error, plus possibly a
/// journal re-enable failure (`line: 0`) after a clean replay.
#[derive(Debug, Clone, Serialize)]
pub struct RecoveryError {
    /// 1-based journal line, or 0 when not tied to a line.
    pub line: usize,
    pub seq: Option<u64>,
    pub command: Option<String>,
    pub error: StructuredError,
}

/// Outcome of [`recover_from_journal`]. `skipped` counts
/// entries that were not replayed: non-allowlisted commands
/// found in the file, plus every entry after the first failure.
/// Blank lines are ignored and counted nowhere.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RecoveryReport {
    pub replayed: usize,
    pub skipped: usize,
    pub errors: Vec<RecoveryError>,
}

impl RecoveryReport {
    /// True when every journaled entry replayed cleanly.
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Prepare a journal file for appending: create parent
/// directories, fail closed if it cannot be opened for append,
/// terminate a torn final line (crash mid-append) so the next
/// entry is not merged into it, and return the next sequence
/// number (max existing `seq` + 1, or 1 for a fresh journal).
pub(crate) fn prepare_journal(path: &Path) -> SessionResult<u64> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| {
                StructuredError::new(
                    "journal_log_unwritable",
                    format!("cannot create journal directory: {e}"),
                )
            })?;
        }
    }
    // Fail closed at startup if the journal is not writable,
    // rather than after a mutation (same rule as the audit log).
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| {
            StructuredError::new(
                "journal_log_unwritable",
                format!("cannot open journal log {}: {e}", path.display()),
            )
        })?;
    let text = std::fs::read_to_string(path).map_err(|e| {
        StructuredError::new(
            "journal_unreadable",
            format!("cannot read journal log {}: {e}", path.display()),
        )
    })?;
    let mut next_seq = 1u64;
    for line in text.lines() {
        if let Ok(entry) = serde_json::from_str::<JournalEntry>(line) {
            next_seq = next_seq.max(entry.seq.saturating_add(1));
        }
    }
    if !text.is_empty() && !text.ends_with('\n') {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(path)
            .map_err(|e| {
                StructuredError::new(
                    "journal_log_unwritable",
                    format!(
                        "cannot terminate torn journal line in {}: {e}",
                        path.display()
                    ),
                )
            })?;
        file.write_all(b"\n").map_err(|e| {
            StructuredError::new(
                "journal_log_unwritable",
                format!(
                    "cannot terminate torn journal line in {}: {e}",
                    path.display()
                ),
            )
        })?;
    }
    Ok(next_seq)
}

impl SessionManager {
    /// Append one successful mutating command to the journal.
    /// Called from `dispatch_inner` after success only. A write
    /// failure is reported honestly: the mutation already
    /// applied, so the error carries `mutation_applied: true`
    /// and the caller must not blindly retry the command.
    pub(crate) fn append_journal(
        &mut self,
        session_id: &str,
        command: &str,
        args: &Value,
    ) -> SessionResult<()> {
        let Some(path) = self.journal_log.clone() else {
            return Ok(());
        };
        let entry = JournalEntry {
            seq: self.journal_seq,
            timestamp: unix_now(),
            session_id: session_id.to_string(),
            command: command.to_string(),
            args: args.clone(),
        };
        let line = serde_json::to_string(&entry).map_err(|e| {
            StructuredError::new(
                "serialize_failed",
                format!("cannot serialize journal entry: {e}"),
            )
            .details(json!({"mutation_applied": true, "command": command}))
        })?;
        let write = (|| -> std::io::Result<()> {
            let mut file = std::fs::OpenOptions::new().append(true).open(&path)?;
            writeln!(file, "{line}")
        })();
        write.map_err(|e| {
            StructuredError::new(
                "journal_log_unwritable",
                format!(
                    "command {command} applied but its journal append to {} failed: {e}",
                    path.display()
                ),
            )
            .hint("the mutation is live in this session but will not survive a crash; fix the journal path before continuing")
            .details(json!({"mutation_applied": true, "command": command}))
        })?;
        self.journal_seq = self.journal_seq.saturating_add(1);
        Ok(())
    }
}

/// Rebuild a session manager by replaying a crash-recovery
/// journal in order.
///
/// The journal is disabled while replaying (entries are not
/// re-appended, and replayed commands are not audit-logged; one
/// `journal_recover` audit marker records the attempt). After
/// replay, if `config.journal_log` is set, journaling is
/// re-enabled on the returned manager with sequence numbers
/// continuing past both the file and the replayed entries; a
/// re-enable failure is reported in the report (line 0) and the
/// recovered manager is returned with journaling disabled,
/// rather than losing the recovered state.
///
/// Returns `Err` only when recovery cannot start at all: the
/// config is invalid (workspace root, audit log) or the journal
/// file cannot be read (`journal_unreadable`). Per-entry
/// failures stop replay and land in [`RecoveryReport::errors`].
pub fn recover_from_journal(
    mut config: SessionConfig,
    journal_path: &Path,
) -> SessionResult<(SessionManager, RecoveryReport)> {
    let text = std::fs::read_to_string(journal_path).map_err(|e| {
        StructuredError::new(
            "journal_unreadable",
            format!("cannot read journal log {}: {e}", journal_path.display()),
        )
    })?;
    // Journaling stays off during replay even when the config
    // points at the same file, so entries are never duplicated.
    let journal_log: Option<PathBuf> = config.journal_log.take();
    let mut manager = SessionManager::new(config)?;
    let lines: Vec<&str> = text.lines().collect();
    let mut report = RecoveryReport::default();
    let mut last_seq = 0u64;
    for (index, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let remaining = lines[index + 1..]
            .iter()
            .filter(|later| !later.trim().is_empty())
            .count();
        let entry: JournalEntry = match serde_json::from_str(line) {
            Ok(entry) => entry,
            Err(e) => {
                report.skipped += remaining;
                report.errors.push(RecoveryError {
                    line: index + 1,
                    seq: None,
                    command: None,
                    error: StructuredError::new(
                        "journal_corrupt",
                        format!("journal line {} does not parse: {e}", index + 1),
                    )
                    .hint("replay stopped here; entries after this line were not applied"),
                });
                break;
            }
        };
        if entry.seq <= last_seq {
            report.skipped += remaining;
            report.errors.push(RecoveryError {
                line: index + 1,
                seq: Some(entry.seq),
                command: Some(entry.command.clone()),
                error: StructuredError::new(
                    "journal_corrupt",
                    format!(
                        "journal sequence {} at line {} does not increase past {last_seq}",
                        entry.seq,
                        index + 1
                    ),
                )
                .hint("replay stopped here; entries after this line were not applied"),
            });
            break;
        }
        last_seq = entry.seq;
        if !is_journaled_command(&entry.command) {
            // Never execute non-allowlisted commands from a
            // journal file, however they got there (hand edit,
            // future version): a journal must not become a way
            // to smuggle preview/export/plugin execution into
            // recovery.
            report.skipped += 1;
            continue;
        }
        match manager.dispatch_inner(&entry.command, &entry.session_id, &entry.args) {
            Ok(_) => report.replayed += 1,
            Err(error) => {
                report.skipped += remaining;
                report.errors.push(RecoveryError {
                    line: index + 1,
                    seq: Some(entry.seq),
                    command: Some(entry.command.clone()),
                    error,
                });
                break;
            }
        }
    }
    if let Some(path) = journal_log {
        match prepare_journal(&path) {
            Ok(next_seq) => {
                manager.journal_seq = next_seq.max(last_seq.saturating_add(1));
                manager.journal_log = Some(path);
            }
            Err(error) => {
                report.errors.push(RecoveryError {
                    line: 0,
                    seq: None,
                    command: None,
                    error,
                });
            }
        }
    }
    let outcome = match report.errors.first() {
        Some(first) => format!("error:{}", first.error.code),
        None => "ok".to_string(),
    };
    manager.audit(
        "default",
        "journal_recover",
        &json!({
            "journal_path": journal_path.display().to_string(),
            "replayed": report.replayed,
            "skipped": report.skipped,
        }),
        &outcome,
    );
    Ok((manager, report))
}
