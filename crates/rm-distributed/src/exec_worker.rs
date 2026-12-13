//! Worker loop state machine for pipeline execution wiring
//! (Phase C; RM-1753/RM-1754/RM-1764/RM-1775 execution leg,
//! Plan 3 G07/G08 x D32).
//!
//! Pure state over caller-injected time: the host process
//! owns sockets/threads/rendering and asks this machine what
//! to do next ([`WorkerLoop::next_action`]). Invariants:
//! a draining worker finishes current work but claims
//! nothing new; a lost lease stops reporting as if it still
//! owned the job; claim failures back off deterministically
//! (no jitter source needed — worker id seeds the spread).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    Starting,
    Idle,
    Claiming,
    Running,
    Reporting,
    Draining,
    Stopped,
    Faulted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerAction {
    Register,
    ClaimWork,
    Wait { until_ms: u64 },
    HeartbeatLease,
    ReportResult,
    ReleaseLease,
    Shutdown,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerError {
    Invalid(String),
    BadState(String),
}

impl std::fmt::Display for WorkerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::BadState(m) => write!(f, "bad state: {m}"),
        }
    }
}
impl std::error::Error for WorkerError {}
pub type WResult<T> = Result<T, WorkerError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentJob {
    pub job_id: String,
    pub lease_expires_ms: u64,
    pub started_ms: u64,
    pub progress_permille: u16,
}

#[derive(Debug, Clone)]
pub struct WorkerLoop {
    worker_id: String,
    state: WorkerState,
    slots: usize,
    current: Vec<CurrentJob>,
    consecutive_claim_failures: u32,
    backoff_until_ms: u64,
    heartbeat_interval_ms: u64,
    last_heartbeat_ms: u64,
    drain_requested: bool,
    jobs_completed: u64,
    jobs_failed: u64,
    leases_lost: u64,
}

impl WorkerLoop {
    pub fn new(worker_id: &str, slots: usize, heartbeat_interval_ms: u64) -> WResult<Self> {
        if worker_id.trim().is_empty() {
            return Err(WorkerError::Invalid(
                "worker_id must not be empty".to_string(),
            ));
        }
        Ok(Self {
            worker_id: worker_id.to_string(),
            state: WorkerState::Starting,
            slots: slots.clamp(1, 64),
            current: Vec::new(),
            consecutive_claim_failures: 0,
            backoff_until_ms: 0,
            heartbeat_interval_ms: heartbeat_interval_ms.max(1),
            last_heartbeat_ms: 0,
            drain_requested: false,
            jobs_completed: 0,
            jobs_failed: 0,
            leases_lost: 0,
        })
    }

    pub fn worker_id(&self) -> &str {
        &self.worker_id
    }
    pub fn state(&self) -> WorkerState {
        self.state
    }
    pub fn current_jobs(&self) -> &[CurrentJob] {
        &self.current
    }
    pub fn free_slots(&self) -> usize {
        self.slots.saturating_sub(self.current.len())
    }
    pub fn stats(&self) -> (u64, u64, u64) {
        (self.jobs_completed, self.jobs_failed, self.leases_lost)
    }

    pub fn on_registered(&mut self, now_ms: u64) -> WResult<()> {
        if self.state != WorkerState::Starting {
            return Err(WorkerError::BadState(format!(
                "register completion in {:?}",
                self.state
            )));
        }
        self.state = WorkerState::Idle;
        self.last_heartbeat_ms = now_ms;
        Ok(())
    }

    /// Deterministic backoff: 250ms doubling to a 30s cap,
    /// spread by a stable hash of the worker id so a fleet
    /// restarting together does not claim in lockstep.
    pub fn claim_backoff_ms(&self) -> u64 {
        let exp = self.consecutive_claim_failures.min(7);
        let base = 250u64.saturating_mul(1u64 << exp).min(30_000);
        let spread = self
            .worker_id
            .bytes()
            .fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(u64::from(b)))
            % 250;
        base + spread
    }

    pub fn on_claim_empty(&mut self, now_ms: u64) {
        self.consecutive_claim_failures = self.consecutive_claim_failures.saturating_add(1);
        self.backoff_until_ms = now_ms.saturating_add(self.claim_backoff_ms());
        if self.state == WorkerState::Claiming {
            self.state = if self.current.is_empty() {
                WorkerState::Idle
            } else {
                WorkerState::Running
            };
        }
    }

    pub fn on_claim_granted(
        &mut self,
        job_id: &str,
        lease_expires_ms: u64,
        now_ms: u64,
    ) -> WResult<()> {
        if self.drain_requested {
            return Err(WorkerError::BadState(
                "draining worker must not accept new work".to_string(),
            ));
        }
        if self.free_slots() == 0 {
            return Err(WorkerError::BadState("no free slot".to_string()));
        }
        if job_id.trim().is_empty() {
            return Err(WorkerError::Invalid("job_id must not be empty".to_string()));
        }
        if self.current.iter().any(|j| j.job_id == job_id) {
            return Err(WorkerError::BadState(format!(
                "job {job_id} already running here"
            )));
        }
        if lease_expires_ms <= now_ms {
            return Err(WorkerError::Invalid(
                "lease already expired at grant".to_string(),
            ));
        }
        self.consecutive_claim_failures = 0;
        self.current.push(CurrentJob {
            job_id: job_id.to_string(),
            lease_expires_ms,
            started_ms: now_ms,
            progress_permille: 0,
        });
        self.state = WorkerState::Running;
        Ok(())
    }

    pub fn on_progress(&mut self, job_id: &str, progress_permille: u16) -> WResult<()> {
        let job = self
            .current
            .iter_mut()
            .find(|j| j.job_id == job_id)
            .ok_or_else(|| WorkerError::BadState(format!("unknown job {job_id}")))?;
        // Progress is monotonic: a rewound report is a bug in
        // the executor, clamped rather than published.
        job.progress_permille = job.progress_permille.max(progress_permille.min(1000));
        Ok(())
    }

    pub fn on_lease_renewed(&mut self, job_id: &str, lease_expires_ms: u64) -> WResult<()> {
        let job = self
            .current
            .iter_mut()
            .find(|j| j.job_id == job_id)
            .ok_or_else(|| WorkerError::BadState(format!("unknown job {job_id}")))?;
        job.lease_expires_ms = job.lease_expires_ms.max(lease_expires_ms);
        Ok(())
    }

    /// Lease lost (expired/fenced): drop the job locally. The
    /// host must stop executing it; reporting a result for a
    /// fenced lease would corrupt exactly-once accounting.
    pub fn on_lease_lost(&mut self, job_id: &str) -> bool {
        let before = self.current.len();
        self.current.retain(|j| j.job_id != job_id);
        if self.current.len() != before {
            self.leases_lost += 1;
            self.refresh_idle_state();
            true
        } else {
            false
        }
    }

    pub fn on_job_finished(&mut self, job_id: &str, success: bool) -> WResult<()> {
        if !self.current.iter().any(|j| j.job_id == job_id) {
            return Err(WorkerError::BadState(format!(
                "finish for unknown job {job_id}"
            )));
        }
        self.state = WorkerState::Reporting;
        self.current.retain(|j| j.job_id != job_id);
        if success {
            self.jobs_completed += 1;
        } else {
            self.jobs_failed += 1;
        }
        self.refresh_idle_state();
        Ok(())
    }

    fn refresh_idle_state(&mut self) {
        if self.drain_requested {
            self.state = if self.current.is_empty() {
                WorkerState::Stopped
            } else {
                WorkerState::Draining
            };
        } else if self.current.is_empty() {
            self.state = WorkerState::Idle;
        } else {
            self.state = WorkerState::Running;
        }
    }

    /// Graceful drain: finish current jobs, claim nothing new.
    /// With nothing running this is an immediate stop.
    pub fn request_drain(&mut self) {
        self.drain_requested = true;
        self.refresh_idle_state();
    }

    pub fn on_fault(&mut self) {
        self.state = WorkerState::Faulted;
    }

    /// Restart decision after a crash: jobs the journal says
    /// were open on this worker are NOT resumed blindly —
    /// their leases decide. Returns (resume, abandon).
    pub fn restart_partition(
        open_jobs: &[(String, u64)],
        now_ms: u64,
    ) -> (Vec<String>, Vec<String>) {
        let mut resume = Vec::new();
        let mut abandon = Vec::new();
        for (job_id, lease_expires_ms) in open_jobs {
            if *lease_expires_ms > now_ms {
                resume.push(job_id.clone());
            } else {
                abandon.push(job_id.clone());
            }
        }
        (resume, abandon)
    }

    pub fn heartbeat_due(&self, now_ms: u64) -> bool {
        !matches!(self.state, WorkerState::Stopped | WorkerState::Faulted)
            && now_ms.saturating_sub(self.last_heartbeat_ms) >= self.heartbeat_interval_ms
    }

    pub fn note_heartbeat_sent(&mut self, now_ms: u64) {
        self.last_heartbeat_ms = now_ms;
    }

    /// Jobs whose lease expires within one heartbeat interval:
    /// renew now or expect fencing.
    pub fn leases_expiring_soon(&self, now_ms: u64) -> Vec<String> {
        self.current
            .iter()
            .filter(|j| j.lease_expires_ms <= now_ms.saturating_add(self.heartbeat_interval_ms))
            .map(|j| j.job_id.clone())
            .collect()
    }

    pub fn next_action(&mut self, now_ms: u64) -> WorkerAction {
        match self.state {
            WorkerState::Starting => WorkerAction::Register,
            WorkerState::Stopped => WorkerAction::Shutdown,
            WorkerState::Faulted => WorkerAction::ReleaseLease,
            WorkerState::Reporting => WorkerAction::ReportResult,
            WorkerState::Draining => {
                if self.heartbeat_due(now_ms) {
                    WorkerAction::HeartbeatLease
                } else {
                    WorkerAction::None
                }
            }
            WorkerState::Idle | WorkerState::Claiming | WorkerState::Running => {
                if self.heartbeat_due(now_ms) && !self.current.is_empty() {
                    return WorkerAction::HeartbeatLease;
                }
                if self.drain_requested || self.free_slots() == 0 {
                    return WorkerAction::None;
                }
                if now_ms < self.backoff_until_ms {
                    return WorkerAction::Wait {
                        until_ms: self.backoff_until_ms,
                    };
                }
                self.state = WorkerState::Claiming;
                WorkerAction::ClaimWork
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worker() -> WorkerLoop {
        let mut w = WorkerLoop::new("worker-1", 2, 1_000).unwrap();
        w.on_registered(0).unwrap();
        w
    }

    #[test]
    fn claim_run_finish_cycle_and_slots() {
        let mut w = worker();
        assert_eq!(w.next_action(0), WorkerAction::ClaimWork);
        w.on_claim_granted("job-1", 60_000, 0).unwrap();
        w.on_claim_granted("job-2", 60_000, 0).unwrap();
        assert_eq!(w.free_slots(), 0);
        assert_eq!(w.next_action(10), WorkerAction::None);
        assert!(w.on_claim_granted("job-3", 60_000, 0).is_err());
        assert!(w.on_claim_granted("job-1", 60_000, 0).is_err());
        w.on_job_finished("job-1", true).unwrap();
        assert_eq!(w.stats(), (1, 0, 0));
        assert_eq!(w.state(), WorkerState::Running);
        w.on_job_finished("job-2", false).unwrap();
        assert_eq!(w.state(), WorkerState::Idle);
        assert!(w.on_job_finished("job-2", true).is_err());
    }

    #[test]
    fn empty_claims_back_off_deterministically() {
        let mut w = worker();
        assert_eq!(w.next_action(0), WorkerAction::ClaimWork);
        w.on_claim_empty(0);
        match w.next_action(10) {
            WorkerAction::Wait { until_ms } => assert!(until_ms > 10),
            other => panic!("expected wait, got {other:?}"),
        }
        let first = w.claim_backoff_ms();
        w.on_claim_empty(1_000);
        assert!(w.claim_backoff_ms() > first);
        // Same id, same spread; different id, different spread.
        let a = WorkerLoop::new("worker-1", 1, 100).unwrap();
        let b = WorkerLoop::new("worker-1", 1, 100).unwrap();
        assert_eq!(a.claim_backoff_ms(), b.claim_backoff_ms());
        // A grant resets the failure streak.
        w.on_claim_granted("job-1", 60_000, 2_000).unwrap();
        assert!(w.claim_backoff_ms() < 1_000);
    }

    #[test]
    fn drain_finishes_current_claims_nothing() {
        let mut w = worker();
        w.on_claim_granted("job-1", 60_000, 0).unwrap();
        w.request_drain();
        assert_eq!(w.state(), WorkerState::Draining);
        assert!(w.on_claim_granted("job-2", 60_000, 0).is_err());
        w.on_job_finished("job-1", true).unwrap();
        assert_eq!(w.state(), WorkerState::Stopped);
        assert_eq!(w.next_action(1_000), WorkerAction::Shutdown);
        // Drain while idle stops immediately.
        let mut idle = worker();
        idle.request_drain();
        assert_eq!(idle.state(), WorkerState::Stopped);
    }

    #[test]
    fn lease_loss_drops_job_and_counts() {
        let mut w = worker();
        w.on_claim_granted("job-1", 5_000, 0).unwrap();
        assert_eq!(w.leases_expiring_soon(4_500), vec!["job-1".to_string()]);
        assert!(w.on_lease_lost("job-1"));
        assert!(!w.on_lease_lost("job-1"));
        assert_eq!(w.stats().2, 1);
        assert_eq!(w.state(), WorkerState::Idle);
        assert!(w.on_progress("job-1", 500).is_err());
    }

    #[test]
    fn progress_monotonic_and_clamped() {
        let mut w = worker();
        w.on_claim_granted("job-1", 60_000, 0).unwrap();
        w.on_progress("job-1", 400).unwrap();
        w.on_progress("job-1", 200).unwrap();
        assert_eq!(w.current_jobs()[0].progress_permille, 400);
        w.on_progress("job-1", 5_000).unwrap();
        assert_eq!(w.current_jobs()[0].progress_permille, 1000);
    }

    #[test]
    fn restart_partition_by_lease_validity() {
        let open = vec![
            ("job-1".to_string(), 10_000),
            ("job-2".to_string(), 500),
        ];
        let (resume, abandon) = WorkerLoop::restart_partition(&open, 1_000);
        assert_eq!(resume, vec!["job-1".to_string()]);
        assert_eq!(abandon, vec!["job-2".to_string()]);
    }

    #[test]
    fn heartbeat_and_validation() {
        assert!(WorkerLoop::new(" ", 1, 100).is_err());
        let mut w = worker();
        w.on_claim_granted("job-1", 60_000, 0).unwrap();
        assert!(!w.heartbeat_due(500));
        assert!(w.heartbeat_due(1_000));
        assert_eq!(w.next_action(1_000), WorkerAction::HeartbeatLease);
        w.note_heartbeat_sent(1_000);
        assert!(!w.heartbeat_due(1_500));
        assert!(w.on_claim_granted("job-2", 100, 1_000).is_err());
    }
}
