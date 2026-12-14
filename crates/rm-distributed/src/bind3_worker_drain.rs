//! Phase G adoption model: live worker drain signal
//! (Plan 2 WS16 RM-1753/RM-1764; Plan 3 G07 worker
//! fleet, G19 pipeline automation, D16 observability).
//!
//! Phase F's `host worker drain` journals a durable
//! drain request and says plainly that no live signal
//! channel to a running worker exists. Phase F's ledger
//! left "live drain signal channel" as host adoption.
//!
//! This module is that channel, deliberately boring: a
//! signal file beside the worker journal, written
//! atomically (temp + rename) by the drain command and
//! polled by the running worker between iterations. A
//! file is the right transport here — the worker is
//! loopback-only by design (no TLS/auth yet), the
//! operator already shares a filesystem with it, and a
//! signal that survives the drain command exiting is a
//! feature, not a bug. What it must not do is drain a
//! *different* worker or a *later* run:
//!
//! - The signal carries the target `worker_id`, a
//!   caller-supplied nonce, and `requested_at_ms`. A
//!   worker honours only a signal naming itself.
//! - [`DrainWatcher`] remembers the nonce it started
//!   with: a signal already present at worker start is
//!   stale (it drained, or meant to drain, a previous
//!   run) and is reported as such, not obeyed. Only a
//!   signal that appears or changes after start drains
//!   this run. Clearing the signal before start is the
//!   operator's explicit reset ([`clear_drain_signal`]).
//! - Polling is injected-time and side-effect free apart
//!   from the read; a corrupt or unreadable signal is an
//!   error the caller logs, never a silent drain and
//!   never a silent ignore-forever (the watcher keeps
//!   reporting it until it is fixed or cleared).
//! - [`DrainGate`] adapts the watcher to the worker
//!   loop: the integrator polls it where `WorkerHost`
//!   checks limits and calls `request_drain()` on
//!   [`DrainDecision::Drain`]. Until that one call site
//!   lands, this module is the tested specification.
//!
//! Honesty boundary: no socket, no OS signal handling,
//! no cross-host drain. Remote drain waits for the
//! authenticated transport, like every other remote
//! worker surface. Unverified until CI runs the tests.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DRAIN_SIGNAL_VERSION: u32 = 1;

/// The signal file content. Written by `host worker
/// drain`, read by the running worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrainSignal {
    pub version: u32,
    pub worker_id: String,
    /// Caller nonce distinguishing one drain request
    /// from the next; the watcher keys staleness on it.
    pub nonce: String,
    pub requested_at_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl DrainSignal {
    pub fn new(worker_id: &str, nonce: &str, requested_at_ms: u64) -> Result<Self, String> {
        if worker_id.trim().is_empty() {
            return Err("drain signal worker_id must not be empty".to_string());
        }
        if nonce.is_empty()
            || nonce.len() > 64
            || !nonce
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(
                "drain signal nonce must be a short [A-Za-z0-9_-] token".to_string(),
            );
        }
        Ok(Self {
            version: DRAIN_SIGNAL_VERSION,
            worker_id: worker_id.to_string(),
            nonce: nonce.to_string(),
            requested_at_ms,
            reason: None,
        })
    }

    pub fn with_reason(mut self, reason: &str) -> Self {
        self.reason = Some(reason.to_string());
        self
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != DRAIN_SIGNAL_VERSION {
            return Err(format!(
                "drain signal version {} != {DRAIN_SIGNAL_VERSION}",
                self.version
            ));
        }
        if self.worker_id.trim().is_empty()
            || self.nonce.is_empty()
            || self.nonce.len() > 64
            || !self
                .nonce
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err("drain signal has empty worker_id or unsafe nonce".to_string());
        }
        Ok(())
    }
}

/// Where the signal lives for a worker journal:
/// `<journal>.drain.json`, beside the journal the drain
/// command already names.
pub fn drain_signal_path(journal_path: &Path) -> PathBuf {
    let mut name = journal_path.as_os_str().to_owned();
    name.push(".drain.json");
    PathBuf::from(name)
}

/// Atomically write the signal (temp file in the same
/// directory + rename), so a polling worker never reads
/// a torn signal.
pub fn write_drain_signal(path: &Path, signal: &DrainSignal) -> Result<(), String> {
    signal.validate()?;
    let bytes = serde_json::to_vec_pretty(signal)
        .map_err(|e| format!("drain signal encode: {e}"))?;
    let directory = path.parent().unwrap_or_else(|| Path::new("."));
    let temp = directory.join(format!(
        ".drain-signal-{}-{}.tmp",
        std::process::id(),
        signal.nonce
    ));
    std::fs::write(&temp, &bytes)
        .map_err(|e| format!("drain signal write {}: {e}", temp.display()))?;
    std::fs::rename(&temp, path).map_err(|e| {
        let _ = std::fs::remove_file(&temp);
        format!("drain signal rename to {}: {e}", path.display())
    })
}

/// Read the signal if present. Absence is `Ok(None)`;
/// a present-but-corrupt signal is an error, never
/// treated as absence.
pub fn read_drain_signal(path: &Path) -> Result<Option<DrainSignal>, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!("drain signal read {}: {error}", path.display()));
        }
    };
    let signal: DrainSignal = serde_json::from_slice(&bytes)
        .map_err(|e| format!("drain signal {} is corrupt: {e}", path.display()))?;
    signal.validate()?;
    Ok(Some(signal))
}

/// Operator reset: remove the signal so the next worker
/// start is clean. Absence is success (idempotent).
pub fn clear_drain_signal(path: &Path) -> Result<bool, String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("drain signal clear {}: {error}", path.display())),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrainDecision {
    /// No signal for this worker; keep claiming.
    Continue,
    /// A fresh signal names this worker: finish current
    /// work, claim nothing new.
    Drain { nonce: String, reason: Option<String> },
    /// A signal was already present at start (or names
    /// another worker): reported once per distinct
    /// nonce, never obeyed by this run.
    Stale { nonce: String, worker_id: String },
}

/// Polling watcher for one worker run. Construct at
/// start (records any pre-existing signal as stale),
/// poll between loop iterations.
#[derive(Debug, Clone)]
pub struct DrainWatcher {
    path: PathBuf,
    worker_id: String,
    /// Nonce present at construction, if it named this
    /// worker: stale for this run.
    stale_nonce: Option<String>,
    /// Nonce already reported stale, so the operator
    /// log is not spammed every poll.
    reported_stale: Option<String>,
    drained: bool,
}

impl DrainWatcher {
    /// Start watching. A corrupt pre-existing signal is
    /// an error at startup, when the operator can still
    /// fix it, not a surprise mid-run.
    pub fn start(path: PathBuf, worker_id: &str) -> Result<Self, String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        let existing = read_drain_signal(&path)?;
        let stale_nonce = existing
            .filter(|signal| signal.worker_id == worker_id)
            .map(|signal| signal.nonce);
        Ok(Self {
            path,
            worker_id: worker_id.to_string(),
            stale_nonce,
            reported_stale: None,
            drained: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn poll(&mut self) -> Result<DrainDecision, String> {
        if self.drained {
            return Ok(DrainDecision::Drain {
                nonce: String::new(),
                reason: Some("drain already requested".to_string()),
            });
        }
        let Some(signal) = read_drain_signal(&self.path)? else {
            return Ok(DrainDecision::Continue);
        };
        if signal.worker_id != self.worker_id {
            if self.reported_stale.as_deref() == Some(signal.nonce.as_str()) {
                return Ok(DrainDecision::Continue);
            }
            self.reported_stale = Some(signal.nonce.clone());
            return Ok(DrainDecision::Stale {
                nonce: signal.nonce,
                worker_id: signal.worker_id,
            });
        }
        if self.stale_nonce.as_deref() == Some(signal.nonce.as_str()) {
            if self.reported_stale.as_deref() == Some(signal.nonce.as_str()) {
                return Ok(DrainDecision::Continue);
            }
            self.reported_stale = Some(signal.nonce.clone());
            return Ok(DrainDecision::Stale {
                nonce: signal.nonce,
                worker_id: signal.worker_id,
            });
        }
        self.drained = true;
        Ok(DrainDecision::Drain {
            nonce: signal.nonce,
            reason: signal.reason,
        })
    }
}

/// Loop adapter: owns the watcher and answers the one
/// question the worker loop asks each iteration. The
/// integrator calls `request_drain()` on the host when
/// this returns `true`, and logs `last_decision`.
#[derive(Debug, Clone)]
pub struct DrainGate {
    watcher: DrainWatcher,
    pub last_decision: DrainDecision,
    pub last_error: Option<String>,
}

impl DrainGate {
    pub fn start(journal_path: &Path, worker_id: &str) -> Result<Self, String> {
        Ok(Self {
            watcher: DrainWatcher::start(drain_signal_path(journal_path), worker_id)?,
            last_decision: DrainDecision::Continue,
            last_error: None,
        })
    }

    /// True exactly when this run should drain. Poll
    /// errors are recorded, not swallowed, and never
    /// drain the worker by themselves.
    pub fn should_drain(&mut self) -> bool {
        match self.watcher.poll() {
            Ok(decision) => {
                self.last_error = None;
                let drain = matches!(decision, DrainDecision::Drain { .. });
                self.last_decision = decision;
                drain
            }
            Err(error) => {
                self.last_error = Some(error);
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_signal_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rustmotion-drain-test-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("worker.journal.drain.json")
    }

    #[test]
    fn fresh_signal_drains_named_worker_only() {
        let path = temp_signal_path("fresh");
        let mut watcher = DrainWatcher::start(path.clone(), "w1").unwrap();
        assert_eq!(watcher.poll().unwrap(), DrainDecision::Continue);

        // Signal for another worker: stale report, no drain.
        write_drain_signal(
            &path,
            &DrainSignal::new("w2", "n1", 1_000).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            watcher.poll().unwrap(),
            DrainDecision::Stale { .. }
        ));
        assert_eq!(watcher.poll().unwrap(), DrainDecision::Continue);

        // Fresh signal for this worker drains, and sticks.
        write_drain_signal(
            &path,
            &DrainSignal::new("w1", "n2", 2_000)
                .unwrap()
                .with_reason("deploy"),
        )
        .unwrap();
        match watcher.poll().unwrap() {
            DrainDecision::Drain { nonce, reason } => {
                assert_eq!(nonce, "n2");
                assert_eq!(reason.as_deref(), Some("deploy"));
            }
            other => panic!("expected drain, got {other:?}"),
        }
        assert!(matches!(
            watcher.poll().unwrap(),
            DrainDecision::Drain { .. }
        ));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn pre_existing_signal_is_stale_for_new_run() {
        let path = temp_signal_path("stale");
        write_drain_signal(&path, &DrainSignal::new("w1", "old", 500).unwrap())
            .unwrap();
        let mut watcher = DrainWatcher::start(path.clone(), "w1").unwrap();
        assert!(matches!(
            watcher.poll().unwrap(),
            DrainDecision::Stale { .. }
        ));
        assert_eq!(watcher.poll().unwrap(), DrainDecision::Continue);
        // A new nonce after start is a fresh request.
        write_drain_signal(&path, &DrainSignal::new("w1", "new", 900).unwrap())
            .unwrap();
        assert!(matches!(
            watcher.poll().unwrap(),
            DrainDecision::Drain { .. }
        ));
        // Clearing is idempotent and re-arms a clean start.
        assert!(clear_drain_signal(&path).unwrap());
        assert!(!clear_drain_signal(&path).unwrap());
        let mut watcher = DrainWatcher::start(path.clone(), "w1").unwrap();
        assert_eq!(watcher.poll().unwrap(), DrainDecision::Continue);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn corrupt_signal_errors_never_silently_drains() {
        let path = temp_signal_path("corrupt");
        std::fs::write(&path, b"{not json").unwrap();
        // Startup refuses a corrupt pre-existing signal.
        assert!(DrainWatcher::start(path.clone(), "w1").is_err());
        // Corruption appearing mid-run is reported, not obeyed.
        clear_drain_signal(&path).unwrap();
        let mut gate = DrainGate::start(
            &path.with_file_name("worker.journal"),
            "w1",
        )
        .unwrap();
        std::fs::write(&path, b"{not json").unwrap();
        assert!(!gate.should_drain());
        assert!(gate.last_error.is_some());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn signal_path_and_validation() {
        assert_eq!(
            drain_signal_path(Path::new("/tmp/worker.journal")),
            PathBuf::from("/tmp/worker.journal.drain.json")
        );
        assert!(DrainSignal::new("", "n", 0).is_err());
        assert!(DrainSignal::new("w1", "", 0).is_err());
        let path = temp_signal_path("roundtrip");
        let signal = DrainSignal::new("w1", "n1", 42).unwrap();
        write_drain_signal(&path, &signal).unwrap();
        assert_eq!(read_drain_signal(&path).unwrap(), Some(signal));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
