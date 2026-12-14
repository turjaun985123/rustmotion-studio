//! Phase H live adoption: drain poll in the worker loop
//! (Plan 2 WS16 RM-1753/RM-1764/RM-1765; Plan 3 G07
//! worker fleet, G19 pipeline automation, D16
//! observability).
//!
//! Phase G (`bind3_worker_drain`) built the signal file
//! and `DrainGate`, and exercised it in `host check`, but
//! nothing polled it inside a running worker: the loop
//! (`host_worker::WorkerHost::run`) is monolithic, so an
//! operator's drain request waited for the run to end on
//! its own limits. This module is the poll, without
//! editing the loop:
//!
//! - [`DrainPoller`] wraps the gate with an injected
//!   clock and a minimum poll interval, so polling is
//!   throttled (a signal file read per loop iteration is
//!   waste) and deterministic in tests. Decisions and
//!   errors are kept in a bounded log ring for the
//!   operator surface; a corrupt signal is logged and
//!   never drains, exactly as the gate promises.
//! - [`run_with_drain_poll`] drives a `WorkerHost` in
//!   bounded iteration slices and polls between slices.
//!   On a fresh drain signal it calls `request_drain()`
//!   and runs the final slice, so current work finishes,
//!   nothing new is claimed, and the outcome says
//!   `drained` with the signal nonce. Slice bounds are
//!   the caller's poll cadence: smaller slices drain
//!   sooner, larger slices poll less.
//! - Limits stay honest across slices: total iterations,
//!   completed-job cap and idle-claim cap are cumulative,
//!   not per-slice, so slicing cannot extend a bounded
//!   run. Outcome counters aggregate every slice; the
//!   stop reason is the real one (drained / limits /
//!   idle), never a slice artefact.
//!
//! Honesty boundary: new file only, same-host signal
//! file as Phase G. The integrator calls
//! `run_with_drain_poll` from `host worker run` (with a
//! `DrainGate` beside the worker journal) and writes the
//! signal from `host worker drain`; remote/cross-host
//! drain still waits for authenticated transport.
//! Unverified until CI runs the tests.

use std::collections::VecDeque;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::bind3_worker_drain::{DrainDecision, DrainGate};
use crate::exec_worker::WorkerState;
use crate::host_worker::{
    Clock, HResult, JobExecutor, JobSource, RunLimits, RunOutcome, Sleeper, WorkerHost,
};

pub const DEFAULT_POLL_INTERVAL_MS: u64 = 250;
pub const MAX_DRAIN_LOG_ENTRIES: usize = 32;

/// One poll observation for the operator log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrainLogEntry {
    pub at_ms: u64,
    /// `continue`, `drain`, `stale`, or `error`.
    pub decision: String,
    pub detail: String,
}

/// Throttled, logged polling over a [`DrainGate`].
pub struct DrainPoller {
    gate: DrainGate,
    poll_interval_ms: u64,
    last_poll_ms: Option<u64>,
    drained: bool,
    log: VecDeque<DrainLogEntry>,
}

impl DrainPoller {
    pub fn start(
        journal_path: &Path,
        worker_id: &str,
        poll_interval_ms: u64,
    ) -> Result<Self, String> {
        Ok(Self {
            gate: DrainGate::start(journal_path, worker_id)?,
            poll_interval_ms,
            last_poll_ms: None,
            drained: false,
            log: VecDeque::new(),
        })
    }

    pub fn from_gate(gate: DrainGate, poll_interval_ms: u64) -> Self {
        Self {
            gate,
            poll_interval_ms,
            last_poll_ms: None,
            drained: false,
            log: VecDeque::new(),
        }
    }

    pub fn log(&self) -> &VecDeque<DrainLogEntry> {
        &self.log
    }

    pub fn drained(&self) -> bool {
        self.drained
    }

    fn push_log(&mut self, entry: DrainLogEntry) {
        if self.log.len() >= MAX_DRAIN_LOG_ENTRIES {
            self.log.pop_front();
        }
        self.log.push_back(entry);
    }

    /// Poll if the interval has elapsed (first poll is
    /// immediate). Returns true exactly when this run
    /// should drain; once true it stays true. Throttled
    /// polls return the latched answer without touching
    /// the filesystem.
    pub fn poll(&mut self, now_ms: u64) -> bool {
        if self.drained {
            return true;
        }
        if let Some(last) = self.last_poll_ms {
            if now_ms.saturating_sub(last) < self.poll_interval_ms {
                return false;
            }
        }
        self.last_poll_ms = Some(now_ms);
        let drain = self.gate.should_drain();
        if let Some(error) = self.gate.last_error.clone() {
            self.push_log(DrainLogEntry {
                at_ms: now_ms,
                decision: "error".to_string(),
                detail: error,
            });
            return false;
        }
        match self.gate.last_decision.clone() {
            DrainDecision::Drain { nonce, reason } => {
                self.drained = true;
                self.push_log(DrainLogEntry {
                    at_ms: now_ms,
                    decision: "drain".to_string(),
                    detail: match reason {
                        Some(reason) => format!("nonce {nonce}: {reason}"),
                        None => format!("nonce {nonce}"),
                    },
                });
                true
            }
            DrainDecision::Stale { nonce, worker_id } => {
                self.push_log(DrainLogEntry {
                    at_ms: now_ms,
                    decision: "stale".to_string(),
                    detail: format!("signal for '{worker_id}' nonce {nonce} not obeyed"),
                });
                false
            }
            DrainDecision::Continue => drain,
        }
    }

    pub fn log_json(&self) -> Value {
        json!({
            "drained": self.drained,
            "poll_interval_ms": self.poll_interval_ms,
            "log": self.log.iter().collect::<Vec<_>>(),
        })
    }
}

/// Slice cadence for [`run_with_drain_poll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainPollConfig {
    /// Iterations per slice; the poll happens between
    /// slices, so this bounds drain latency in loop
    /// iterations. Must be > 0.
    pub slice_iterations: u64,
}

impl Default for DrainPollConfig {
    fn default() -> Self {
        Self {
            slice_iterations: 64,
        }
    }
}

/// Aggregated outcome of a drain-polled run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrainRunOutcome {
    pub outcome: RunOutcome,
    pub slices: u64,
    pub drain_requested: bool,
}

impl DrainRunOutcome {
    pub fn to_json(&self, poller: &DrainPoller) -> Value {
        json!({
            "iterations": self.outcome.iterations,
            "claimed": self.outcome.claimed,
            "completed": self.outcome.completed,
            "failed": self.outcome.failed,
            "empty_claims": self.outcome.empty_claims,
            "stop_reason": self.outcome.stop_reason,
            "slices": self.slices,
            "drain_requested": self.drain_requested,
            "drain": poller.log_json(),
        })
    }
}

fn aggregate(total: &mut RunOutcome, slice: RunOutcome) {
    total.iterations += slice.iterations;
    total.claimed += slice.claimed;
    total.completed += slice.completed;
    total.failed += slice.failed;
    total.leases_lost += slice.leases_lost;
    total.expired_at_grant += slice.expired_at_grant;
    total.empty_claims += slice.empty_claims;
    total.heartbeats += slice.heartbeats;
    total.executor_panics += slice.executor_panics;
    total.report_failures += slice.report_failures;
    total.final_state = slice.final_state;
    total.stop_reason = slice.stop_reason;
}

/// Drive `host` to completion, polling `poller` between
/// bounded slices. `now_ms` is the injected clock the
/// integrator shares with the host, so poll throttling
/// and lease time agree.
///
/// Termination is the host's own: drained, a cumulative
/// limit, or idle. Slicing never extends a bound —
/// remaining iterations/completions/idle-claims are
/// recomputed from the aggregate before every slice.
pub fn run_with_drain_poll<S, E, C, Z>(
    host: &mut WorkerHost<S, E, C, Z>,
    poller: &mut DrainPoller,
    limits: RunLimits,
    config: DrainPollConfig,
    now_ms: &dyn Fn() -> u64,
) -> HResult<DrainRunOutcome>
where
    S: JobSource,
    E: JobExecutor,
    C: Clock,
    Z: Sleeper,
{
    let slice_iterations = config.slice_iterations.max(1);
    let mut total = RunOutcome::default();
    let mut slices = 0u64;
    let mut drain_requested = false;
    // WorkerHost::run reports completed/failed/leases_lost
    // as cumulative host totals, not per-slice deltas;
    // aggregate only the delta or slicing double-counts.
    let mut prev_cumulative = (0u64, 0u64, 0u64);
    loop {
        if poller.poll(now_ms()) && !drain_requested {
            host.request_drain();
            drain_requested = true;
        }
        let remaining_iterations = limits.max_iterations.saturating_sub(total.iterations);
        if remaining_iterations == 0 {
            total.stop_reason = "max_iterations".to_string();
            break;
        }
        let remaining_completed = if limits.max_completed > 0 {
            limits
                .max_completed
                .saturating_sub(total.completed + total.failed)
        } else {
            0
        };
        if limits.max_completed > 0 && remaining_completed == 0 {
            host.request_drain();
        }
        let remaining_idle = if limits.idle_claim_limit > 0 {
            limits.idle_claim_limit.saturating_sub(total.empty_claims)
        } else {
            0
        };
        if limits.idle_claim_limit > 0 && remaining_idle == 0 {
            host.request_drain();
        }
        let slice_limits = RunLimits {
            max_iterations: remaining_iterations.min(slice_iterations),
            max_completed: remaining_completed,
            idle_claim_limit: remaining_idle,
        };
        let mut slice = host.run(slice_limits)?;
        slices += 1;
        let cumulative = (slice.completed, slice.failed, slice.leases_lost);
        slice.completed = cumulative.0.saturating_sub(prev_cumulative.0);
        slice.failed = cumulative.1.saturating_sub(prev_cumulative.1);
        slice.leases_lost = cumulative.2.saturating_sub(prev_cumulative.2);
        prev_cumulative = cumulative;
        let stopped = slice.final_state == Some(WorkerState::Stopped)
            || slice.stop_reason == "drained"
            || slice.stop_reason.starts_with("faulted")
            || slice.stop_reason == "idle: no action";
        aggregate(&mut total, slice);
        if stopped {
            break;
        }
        if total.iterations >= limits.max_iterations {
            total.stop_reason = "max_iterations".to_string();
            break;
        }
        // A slice that made no progress and did not stop
        // would spin: the host's own idle handling should
        // have stopped it, so treat this as idle rather
        // than looping forever on a misbehaving source.
        if slices > limits.max_iterations {
            total.stop_reason = "max_iterations".to_string();
            break;
        }
    }
    if drain_requested && total.stop_reason == "drained" {
        total.stop_reason = "drained (signal)".to_string();
    }
    Ok(DrainRunOutcome {
        outcome: total,
        slices,
        drain_requested,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind3_worker_drain::{drain_signal_path, write_drain_signal, DrainSignal};
    use crate::host_worker::{ClaimedJob, LocalQueueSource};
    use std::cell::Cell;
    use std::path::PathBuf;
    use std::rc::Rc;

    struct FakeClock {
        now: Rc<Cell<u64>>,
    }

    impl Clock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.now.get()
        }
    }

    struct FakeSleeper {
        now: Rc<Cell<u64>>,
    }

    impl Sleeper for FakeSleeper {
        fn sleep_ms(&mut self, ms: u64) {
            self.now.set(self.now.get() + ms);
        }
    }

    fn temp_journal(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rustmotion-drain-poll-test-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("worker.journal")
    }

    fn job(job_id: &str) -> ClaimedJob {
        ClaimedJob {
            job_id: job_id.to_string(),
            lease_expires_ms: 600_000,
            payload: b"work".to_vec(),
        }
    }

    #[test]
    fn signal_mid_run_drains_after_current_work() {
        let journal = temp_journal("mid-run");
        let signal_path = drain_signal_path(&journal);
        let now = Rc::new(Cell::new(1_000u64));
        let source = LocalQueueSource::new([job("job-1"), job("job-2"), job("job-3")]);
        // Executor writes the drain signal while job-1
        // runs: job-1 must finish and report, job-2/3
        // must never be claimed.
        let signal_for_executor = signal_path.clone();
        let executor = move |claimed: &ClaimedJob, _progress: &mut dyn FnMut(u16)| {
            if claimed.job_id == "job-1" {
                write_drain_signal(
                    &signal_for_executor,
                    &DrainSignal::new("w1", "drain-1", 1_500)
                        .unwrap()
                        .with_reason("deploy"),
                )
                .unwrap();
            }
            Ok::<Vec<u8>, String>(b"done".to_vec())
        };
        let mut host = WorkerHost::new(
            "w1",
            1,
            60_000,
            source,
            executor,
            FakeClock { now: now.clone() },
            FakeSleeper { now: now.clone() },
        )
        .unwrap();
        let mut poller = DrainPoller::start(&journal, "w1", 0).unwrap();
        let clock = {
            let now = now.clone();
            move || now.get()
        };
        let result = run_with_drain_poll(
            &mut host,
            &mut poller,
            RunLimits {
                max_iterations: 10_000,
                max_completed: 0,
                idle_claim_limit: 3,
            },
            DrainPollConfig {
                slice_iterations: 2,
            },
            &clock,
        )
        .unwrap();
        assert!(result.drain_requested);
        assert_eq!(result.outcome.completed, 1);
        assert_eq!(result.outcome.stop_reason, "drained (signal)");
        assert_eq!(host.source().reports.len(), 1);
        assert_eq!(host.source().reports[0].0, "job-1");
        assert!(poller
            .log()
            .iter()
            .any(|entry| entry.decision == "drain" && entry.detail.contains("deploy")));
        let _ = std::fs::remove_dir_all(journal.parent().unwrap());
    }

    #[test]
    fn no_signal_run_respects_cumulative_limits() {
        let journal = temp_journal("limits");
        let now = Rc::new(Cell::new(1_000u64));
        let source = LocalQueueSource::new([job("job-1"), job("job-2"), job("job-3")]);
        let executor = |_claimed: &ClaimedJob, _progress: &mut dyn FnMut(u16)| {
            Ok::<Vec<u8>, String>(b"done".to_vec())
        };
        let mut host = WorkerHost::new(
            "w1",
            1,
            60_000,
            source,
            executor,
            FakeClock { now: now.clone() },
            FakeSleeper { now: now.clone() },
        )
        .unwrap();
        let mut poller = DrainPoller::start(&journal, "w1", 0).unwrap();
        let clock = {
            let now = now.clone();
            move || now.get()
        };
        // max_completed is cumulative across slices:
        // exactly 2 jobs run however small the slices are.
        let result = run_with_drain_poll(
            &mut host,
            &mut poller,
            RunLimits {
                max_iterations: 10_000,
                max_completed: 2,
                idle_claim_limit: 0,
            },
            DrainPollConfig {
                slice_iterations: 1,
            },
            &clock,
        )
        .unwrap();
        assert!(!result.drain_requested);
        assert_eq!(result.outcome.completed, 2);
        assert_eq!(host.source().reports.len(), 2);
        let _ = std::fs::remove_dir_all(journal.parent().unwrap());
    }

    #[test]
    fn poller_throttles_and_logs_stale_and_corrupt() {
        let journal = temp_journal("poller");
        let signal_path = drain_signal_path(&journal);
        // Pre-existing signal is stale for this run.
        write_drain_signal(&signal_path, &DrainSignal::new("w1", "old", 500).unwrap()).unwrap();
        let mut poller = DrainPoller::start(&journal, "w1", 1_000).unwrap();
        assert!(!poller.poll(1_000));
        assert!(poller.log().iter().any(|entry| entry.decision == "stale"));
        // Throttled: a fresh signal inside the interval
        // is not read until the interval elapses.
        write_drain_signal(
            &signal_path,
            &DrainSignal::new("w1", "fresh", 1_100).unwrap(),
        )
        .unwrap();
        assert!(!poller.poll(1_500));
        assert!(poller.poll(2_000));
        assert!(poller.drained());
        // Latched.
        assert!(poller.poll(2_100));

        // Corrupt signal: logged, never drains.
        let journal2 = temp_journal("corrupt");
        let mut poller2 = DrainPoller::start(&journal2, "w1", 0).unwrap();
        std::fs::write(drain_signal_path(&journal2), b"{not json").unwrap();
        assert!(!poller2.poll(1_000));
        assert!(poller2.log().iter().any(|entry| entry.decision == "error"));
        let _ = std::fs::remove_dir_all(journal.parent().unwrap());
        let _ = std::fs::remove_dir_all(journal2.parent().unwrap());
    }
}
