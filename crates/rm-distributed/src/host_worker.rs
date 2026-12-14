//! Worker process loop host (Phase D; RM-1753/RM-1754/
//! RM-1764/RM-1775 execution leg, Plan 3 G07/G08 x D32).
//!
//! The runnable loop over the pure `exec_worker` state
//! machine: register, claim, execute through an injected
//! executor, report, heartbeat leases, back off on empty
//! claims, drain gracefully. Everything effectful is
//! injected — the coordinator binding ([`JobSource`], which a
//! real deployment implements over `host_transport` frames
//! plus `host_journal` records), the executor ([`JobExecutor`],
//! the renderer), the clock and the sleeper — so the loop
//! itself is deterministic and testable without sockets,
//! threads or real time. [`SystemClock`]/[`ThreadSleeper`]
//! are the production bindings.
//!
//! Honesty boundaries: execution is synchronous in this
//! host — `slots > 1` bounds how many leases the state
//! machine will hold, but jobs run one at a time here;
//! parallel execution needs a thread pool host above this
//! loop and is not claimed. A panicking executor is caught
//! and reported as a job failure, never allowed to kill the
//! worker loop or strand a lease unreported. Lease expiry is
//! checked before execution starts; a job whose lease is
//! already gone is abandoned locally and never reported as
//! owned (exactly-once commit stays the journal's rule).

use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use crate::exec_worker::{WorkerAction, WorkerError, WorkerLoop, WorkerState};

/// A claimed job as handed over by the coordinator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedJob {
    pub job_id: String,
    pub lease_expires_ms: u64,
    /// Opaque work payload (plan hash, frame range, …): the
    /// executor interprets it, the loop never does.
    pub payload: Vec<u8>,
}

/// Coordinator binding. A production implementation speaks
/// `host_transport` frames (ClaimRequest/ClaimGrant/
/// Heartbeat/ResultReport) and journals each transition via
/// `host_journal`; tests inject an in-memory queue.
/// Heartbeat outcome: (renewed lease expiries, lost job ids).
pub type HeartbeatOutcome = (Vec<(String, u64)>, Vec<String>);

pub trait JobSource {
    fn register(&mut self, worker_id: &str) -> Result<(), String>;
    /// `Ok(None)` = no work available right now (backoff).
    fn claim(&mut self, worker_id: &str) -> Result<Option<ClaimedJob>, String>;
    /// Renew leases; returns (renewed expiries, lost job ids).
    fn heartbeat(
        &mut self,
        worker_id: &str,
        job_ids: &[String],
    ) -> Result<HeartbeatOutcome, String>;
    fn report(
        &mut self,
        worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
    ) -> Result<(), String>;
    /// Release leases without a result (fault/drain path).
    fn release(&mut self, worker_id: &str, job_ids: &[String]) -> Result<(), String>;
}

/// The work itself. `progress` reports permille 0..=1000;
/// the state machine clamps it monotonic.
pub trait JobExecutor {
    fn execute(
        &mut self,
        job: &ClaimedJob,
        progress: &mut dyn FnMut(u16),
    ) -> Result<Vec<u8>, String>;
}

impl<F> JobExecutor for F
where
    F: FnMut(&ClaimedJob, &mut dyn FnMut(u16)) -> Result<Vec<u8>, String>,
{
    fn execute(
        &mut self,
        job: &ClaimedJob,
        progress: &mut dyn FnMut(u16),
    ) -> Result<Vec<u8>, String> {
        self(job, progress)
    }
}

/// Injected monotonic clock (milliseconds, arbitrary epoch).
pub trait Clock {
    fn now_ms(&self) -> u64;
}

/// Injected sleeper; tests advance a fake clock instead of
/// really sleeping.
pub trait Sleeper {
    fn sleep_ms(&mut self, ms: u64);
}

/// Production clock: monotonic since construction.
#[derive(Debug)]
pub struct SystemClock {
    start: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}

/// Production sleeper: real thread sleep.
#[derive(Debug, Default)]
pub struct ThreadSleeper;

impl Sleeper for ThreadSleeper {
    fn sleep_ms(&mut self, ms: u64) {
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }
}

/// Bounds that make [`WorkerHost::run`] terminate. A daemon
/// sets generous values and stops via drain; tests set tight
/// ones. Zero means "no bound" for `max_completed` and
/// `idle_claim_limit`; `max_iterations` is always honoured
/// (0 = run no iterations) so the loop can never spin
/// forever on a misbehaving source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    pub max_iterations: u64,
    pub max_completed: u64,
    pub idle_claim_limit: u64,
}

impl Default for RunLimits {
    fn default() -> Self {
        Self {
            max_iterations: 1_000_000,
            max_completed: 0,
            idle_claim_limit: 0,
        }
    }
}

/// What one `run` did, for logs and the ledger.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunOutcome {
    pub iterations: u64,
    pub claimed: u64,
    pub completed: u64,
    pub failed: u64,
    pub leases_lost: u64,
    pub expired_at_grant: u64,
    pub empty_claims: u64,
    pub heartbeats: u64,
    pub executor_panics: u64,
    pub report_failures: u64,
    pub final_state: Option<WorkerState>,
    /// Why the loop stopped: drained, limits, fault, …
    pub stop_reason: String,
}

#[derive(Debug)]
pub enum HostWorkerError {
    Worker(WorkerError),
    Source(String),
}

impl std::fmt::Display for HostWorkerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Worker(e) => write!(f, "worker loop: {e}"),
            Self::Source(m) => write!(f, "job source: {m}"),
        }
    }
}
impl std::error::Error for HostWorkerError {}
impl From<WorkerError> for HostWorkerError {
    fn from(e: WorkerError) -> Self {
        Self::Worker(e)
    }
}
pub type HResult<T> = Result<T, HostWorkerError>;

/// The runnable worker host. Owns the state machine plus the
/// injected source/executor/clock/sleeper.
pub struct WorkerHost<S, E, C, Z>
where
    S: JobSource,
    E: JobExecutor,
    C: Clock,
    Z: Sleeper,
{
    inner: WorkerLoop,
    source: S,
    executor: E,
    clock: C,
    sleeper: Z,
    registered: bool,
}

impl<S, E, C, Z> WorkerHost<S, E, C, Z>
where
    S: JobSource,
    E: JobExecutor,
    C: Clock,
    Z: Sleeper,
{
    pub fn new(
        worker_id: &str,
        slots: usize,
        heartbeat_interval_ms: u64,
        source: S,
        executor: E,
        clock: C,
        sleeper: Z,
    ) -> HResult<Self> {
        Ok(Self {
            inner: WorkerLoop::new(worker_id, slots, heartbeat_interval_ms)?,
            source,
            executor,
            clock,
            sleeper,
            registered: false,
        })
    }

    pub fn state(&self) -> WorkerState {
        self.inner.state()
    }

    pub fn worker_id(&self) -> &str {
        self.inner.worker_id()
    }

    /// Graceful drain: finish current work, claim nothing
    /// new. With synchronous execution this takes effect at
    /// the next loop decision.
    pub fn request_drain(&mut self) {
        self.inner.request_drain();
    }

    pub fn source(&self) -> &S {
        &self.source
    }

    pub fn into_source(self) -> S {
        self.source
    }

    /// Run until drained/stopped, a limit hits, or the state
    /// machine faults. Source errors during register/claim
    /// are returned (the caller decides restart policy);
    /// report failures are counted and the job is still
    /// settled locally — the coordinator's lease expiry is
    /// the backstop, and the journal holds the truth.
    pub fn run(&mut self, limits: RunLimits) -> HResult<RunOutcome> {
        // Per-run outcome: inner stats are cumulative over
        // the host's life, so slice callers (drain poll)
        // must see only this run's delta.
        let (completed_before, failed_before, leases_lost_before) = self.inner.stats();
        let mut outcome = RunOutcome::default();
        loop {
            if outcome.iterations >= limits.max_iterations {
                outcome.stop_reason = "max_iterations".to_string();
                break;
            }
            if limits.max_completed > 0
                && outcome.completed + outcome.failed >= limits.max_completed
            {
                self.inner.request_drain();
            }
            if limits.idle_claim_limit > 0 && outcome.empty_claims >= limits.idle_claim_limit {
                self.inner.request_drain();
            }
            outcome.iterations += 1;
            let now = self.clock.now_ms();
            match self.inner.next_action(now) {
                WorkerAction::Register => {
                    if !self.registered {
                        self.source
                            .register(self.inner.worker_id())
                            .map_err(HostWorkerError::Source)?;
                        self.registered = true;
                    }
                    self.inner.on_registered(now)?;
                }
                WorkerAction::ClaimWork => {
                    let claimed = self
                        .source
                        .claim(self.inner.worker_id())
                        .map_err(HostWorkerError::Source)?;
                    match claimed {
                        None => {
                            outcome.empty_claims += 1;
                            self.inner.on_claim_empty(now);
                        }
                        Some(job) => {
                            outcome.claimed += 1;
                            self.execute_claimed(job, now, &mut outcome)?;
                        }
                    }
                }
                WorkerAction::Wait { until_ms } => {
                    let wait = until_ms.saturating_sub(now);
                    if wait > 0 {
                        self.sleeper.sleep_ms(wait);
                    }
                }
                WorkerAction::HeartbeatLease => {
                    self.heartbeat(now, &mut outcome)?;
                }
                WorkerAction::ReportResult => {
                    // Synchronous host reports inside
                    // execute_claimed; a bare ReportResult
                    // decision means nothing is outstanding.
                    self.inner.request_drain();
                }
                WorkerAction::ReleaseLease => {
                    let ids: Vec<String> = self
                        .inner
                        .current_jobs()
                        .iter()
                        .map(|j| j.job_id.clone())
                        .collect();
                    if !ids.is_empty() {
                        let _ = self.source.release(self.inner.worker_id(), &ids);
                    }
                    outcome.stop_reason = "faulted: leases released".to_string();
                    break;
                }
                WorkerAction::Shutdown => {
                    outcome.stop_reason = "drained".to_string();
                    break;
                }
                WorkerAction::None => {
                    if self.inner.state() == WorkerState::Draining
                        && self.inner.current_jobs().is_empty()
                    {
                        self.inner.request_drain();
                    } else if limits.idle_claim_limit > 0 || limits.max_completed > 0 {
                        // Nothing decidable and a bound will end
                        // us: advance via the sleeper rather
                        // than busy-spin.
                        self.sleeper.sleep_ms(1);
                    } else {
                        outcome.stop_reason = "idle: no action".to_string();
                        break;
                    }
                }
            }
            if self.inner.state() == WorkerState::Stopped {
                outcome.stop_reason = "drained".to_string();
                break;
            }
        }
        let (completed, failed, leases_lost) = self.inner.stats();
        outcome.completed = completed - completed_before;
        outcome.failed = failed - failed_before;
        outcome.leases_lost = leases_lost - leases_lost_before;
        outcome.final_state = Some(self.inner.state());
        if outcome.stop_reason.is_empty() {
            outcome.stop_reason = "stopped".to_string();
        }
        Ok(outcome)
    }

    fn heartbeat(&mut self, now: u64, outcome: &mut RunOutcome) -> HResult<()> {
        let ids: Vec<String> = self
            .inner
            .current_jobs()
            .iter()
            .map(|j| j.job_id.clone())
            .collect();
        let (renewed, lost) = self
            .source
            .heartbeat(self.inner.worker_id(), &ids)
            .map_err(HostWorkerError::Source)?;
        for (job_id, expiry) in renewed {
            let _ = self.inner.on_lease_renewed(&job_id, expiry);
        }
        for job_id in lost {
            self.inner.on_lease_lost(&job_id);
        }
        self.inner.note_heartbeat_sent(now);
        outcome.heartbeats += 1;
        Ok(())
    }

    fn execute_claimed(
        &mut self,
        job: ClaimedJob,
        now: u64,
        outcome: &mut RunOutcome,
    ) -> HResult<()> {
        if job.lease_expires_ms <= now {
            // Already fenced at grant: never execute, never
            // report as owned.
            outcome.expired_at_grant += 1;
            return Ok(());
        }
        self.inner
            .on_claim_granted(&job.job_id, job.lease_expires_ms, now)?;
        let job_id = job.job_id.clone();
        let result = {
            let inner = &mut self.inner;
            let executor = &mut self.executor;
            let progress_id = job_id.clone();
            let mut progress = |permille: u16| {
                let _ = inner.on_progress(&progress_id, permille);
            };
            catch_unwind(AssertUnwindSafe(|| executor.execute(&job, &mut progress)))
        };
        let (success, output) = match result {
            Ok(Ok(bytes)) => (true, bytes),
            Ok(Err(message)) => (false, message.into_bytes()),
            Err(_) => {
                outcome.executor_panics += 1;
                (false, b"executor panicked".to_vec())
            }
        };
        self.inner.on_job_finished(&job_id, success)?;
        if success {
            outcome.completed += 1;
        } else {
            outcome.failed += 1;
        }
        if let Err(_e) = self
            .source
            .report(self.inner.worker_id(), &job_id, success, &output)
        {
            outcome.report_failures += 1;
        }
        Ok(())
    }
}

/// In-memory coordinator for tests, demos and single-process
/// local rendering: a FIFO queue with fixed lease duration.
/// Not a network coordinator — it exists so the loop has an
/// honest local binding, and it records every report.
#[derive(Debug, Default)]
pub struct LocalQueueSource {
    pub queue: VecDeque<ClaimedJob>,
    pub reports: Vec<(String, bool, Vec<u8>)>,
    pub released: Vec<String>,
    pub registered_workers: Vec<String>,
    /// Job ids the next heartbeat declares lost.
    pub lose_on_heartbeat: Vec<String>,
}

impl LocalQueueSource {
    pub fn new(jobs: impl IntoIterator<Item = ClaimedJob>) -> Self {
        Self {
            queue: jobs.into_iter().collect(),
            ..Self::default()
        }
    }
}

impl JobSource for LocalQueueSource {
    fn register(&mut self, worker_id: &str) -> Result<(), String> {
        self.registered_workers.push(worker_id.to_string());
        Ok(())
    }

    fn claim(&mut self, _worker_id: &str) -> Result<Option<ClaimedJob>, String> {
        Ok(self.queue.pop_front())
    }

    fn heartbeat(
        &mut self,
        _worker_id: &str,
        job_ids: &[String],
    ) -> Result<HeartbeatOutcome, String> {
        let lost: Vec<String> = job_ids
            .iter()
            .filter(|id| self.lose_on_heartbeat.contains(id))
            .cloned()
            .collect();
        Ok((Vec::new(), lost))
    }

    fn report(
        &mut self,
        _worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
    ) -> Result<(), String> {
        self.reports
            .push((job_id.to_string(), success, output.to_vec()));
        Ok(())
    }

    fn release(&mut self, _worker_id: &str, job_ids: &[String]) -> Result<(), String> {
        self.released.extend(job_ids.iter().cloned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct FakeClock(Rc<Cell<u64>>);
    impl Clock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.0.get()
        }
    }
    struct FakeSleeper(Rc<Cell<u64>>);
    impl Sleeper for FakeSleeper {
        fn sleep_ms(&mut self, ms: u64) {
            self.0.set(self.0.get() + ms);
        }
    }

    fn job(id: &str, lease_expires_ms: u64) -> ClaimedJob {
        ClaimedJob {
            job_id: id.to_string(),
            lease_expires_ms,
            payload: b"frames 0-59".to_vec(),
        }
    }

    fn host<E: JobExecutor>(
        source: LocalQueueSource,
        executor: E,
        clock: Rc<Cell<u64>>,
    ) -> WorkerHost<LocalQueueSource, E, FakeClock, FakeSleeper> {
        WorkerHost::new(
            "worker-1",
            2,
            1_000,
            source,
            executor,
            FakeClock(clock.clone()),
            FakeSleeper(clock),
        )
        .unwrap()
    }

    #[test]
    fn claim_execute_report_cycle_drains_when_idle() {
        let clock = Rc::new(Cell::new(0));
        let source = LocalQueueSource::new([job("job-1", 60_000), job("job-2", 60_000)]);
        let mut h = host(
            source,
            |job: &ClaimedJob, progress: &mut dyn FnMut(u16)| {
                progress(500);
                progress(250); // rewound: clamped monotonic by core
                progress(1000);
                Ok(format!("rendered {}", job.job_id).into_bytes())
            },
            clock,
        );
        let outcome = h
            .run(RunLimits {
                max_iterations: 100,
                max_completed: 0,
                idle_claim_limit: 1,
            })
            .unwrap();
        assert_eq!(outcome.claimed, 2);
        assert_eq!(outcome.completed, 2);
        assert_eq!(outcome.failed, 0);
        assert_eq!(outcome.empty_claims, 1);
        assert_eq!(outcome.final_state, Some(WorkerState::Stopped));
        let source = h.into_source();
        assert_eq!(source.registered_workers, vec!["worker-1".to_string()]);
        assert_eq!(source.reports.len(), 2);
        assert!(source.reports.iter().all(|(_, ok, _)| *ok));
        assert_eq!(source.reports[0].2, b"rendered job-1");
    }

    #[test]
    fn executor_failure_and_panic_are_reported_not_fatal() {
        let clock = Rc::new(Cell::new(0));
        let source = LocalQueueSource::new([
            job("job-fail", 60_000),
            job("job-panic", 60_000),
            job("job-ok", 60_000),
        ]);
        let mut h = host(
            source,
            |job: &ClaimedJob, _progress: &mut dyn FnMut(u16)| match job.job_id.as_str() {
                "job-fail" => Err("render exploded".to_string()),
                "job-panic" => panic!("executor bug"),
                _ => Ok(b"fine".to_vec()),
            },
            clock,
        );
        let outcome = h
            .run(RunLimits {
                max_iterations: 100,
                max_completed: 3,
                idle_claim_limit: 0,
            })
            .unwrap();
        assert_eq!(outcome.completed, 1);
        assert_eq!(outcome.failed, 2);
        assert_eq!(outcome.executor_panics, 1);
        let source = h.into_source();
        assert_eq!(source.reports.len(), 3, "every lease settled");
        assert!(!source.reports[1].1);
        assert_eq!(source.reports[1].2, b"executor panicked");
    }

    #[test]
    fn empty_claims_back_off_via_sleeper_not_busy_spin() {
        let clock = Rc::new(Cell::new(0));
        let source = LocalQueueSource::new([]);
        let mut h = host(
            source,
            |_job: &ClaimedJob, _p: &mut dyn FnMut(u16)| Ok(Vec::new()),
            clock.clone(),
        );
        let outcome = h
            .run(RunLimits {
                max_iterations: 50,
                max_completed: 0,
                idle_claim_limit: 3,
            })
            .unwrap();
        assert_eq!(outcome.empty_claims, 3);
        assert!(
            clock.get() > 0,
            "backoff advanced the fake clock through the sleeper"
        );
        assert_eq!(outcome.final_state, Some(WorkerState::Stopped));
    }

    #[test]
    fn expired_lease_at_grant_is_never_executed_or_reported() {
        let clock = Rc::new(Cell::new(10_000));
        let source = LocalQueueSource::new([job("job-stale", 5_000), job("job-fresh", 60_000)]);
        let mut h = host(
            source,
            |job: &ClaimedJob, _p: &mut dyn FnMut(u16)| Ok(job.job_id.clone().into_bytes()),
            clock,
        );
        let outcome = h
            .run(RunLimits {
                max_iterations: 100,
                max_completed: 1,
                idle_claim_limit: 0,
            })
            .unwrap();
        assert_eq!(outcome.completed, 1);
        assert_eq!(outcome.expired_at_grant, 1);
        let source = h.into_source();
        assert_eq!(source.reports.len(), 1);
        assert_eq!(source.reports[0].0, "job-fresh");
    }

    #[test]
    fn max_iterations_bounds_a_never_idle_source() {
        let clock = Rc::new(Cell::new(0));
        let jobs: Vec<ClaimedJob> = (0..1000)
            .map(|i| job(&format!("job-{i}"), 60_000))
            .collect();
        let source = LocalQueueSource::new(jobs);
        let mut h = host(
            source,
            |_job: &ClaimedJob, _p: &mut dyn FnMut(u16)| Ok(Vec::new()),
            clock,
        );
        let outcome = h
            .run(RunLimits {
                max_iterations: 10,
                max_completed: 0,
                idle_claim_limit: 0,
            })
            .unwrap();
        assert_eq!(outcome.iterations, 10);
        assert_eq!(outcome.stop_reason, "max_iterations");
    }
}
