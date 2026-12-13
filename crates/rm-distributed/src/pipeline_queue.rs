//! Queue, leases, retries, cancellation, dedupe (RM-1752,
//! RM-1754, RM-1755, RM-1764, RM-1773) plus the pure chaos
//! harness vocabulary for RM-1795/RM-1796.
//!
//! Pure deterministic state machine over caller-injected time.
//! Fairness = priority-class weight + aging + per-tenant
//! round-robin penalty, so no tenant or batch job starves.
//! Plan 3: G06/G08 (D02/D10/D11/D18/D21/D24/D32/D40).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const QUEUE_MODEL_VERSION: u32 = 1;
pub const DEFAULT_VISIBILITY_TIMEOUT_SECS: u64 = 300;
pub const AGING_POINTS_PER_MINUTE: i64 = 2;
pub const MAX_AGING_POINTS: i64 = 250;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QueueModelError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("unknown task: {0}")]
    Unknown(String),
    #[error("lease conflict: {0}")]
    LeaseConflict(String),
    #[error("task {0} is not in a state allowing this operation")]
    BadState(String),
}
pub type QResult<T> = Result<T, QueueModelError>;
fn invalid(m: impl Into<String>) -> QueueModelError {
    QueueModelError::Invalid(m.into())
}

/// RM-1755 failure classification drives retryability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    Transient,         // network blip, worker restart: retry
    ResourceExhausted, // OOM/disk: retry elsewhere, longer backoff
    InvalidInput,      // bad scene/params: never retry
    Integrity,         // digest mismatch: retry once on another worker
    Cancelled,         // never retry
    Unknown,
}
impl FailureClass {
    pub fn retryable(self) -> bool {
        matches!(
            self,
            Self::Transient | Self::ResourceExhausted | Self::Integrity | Self::Unknown
        )
    }
    pub fn classify(message: &str) -> Self {
        let m = message.to_ascii_lowercase();
        if m.contains("cancel") {
            Self::Cancelled
        } else if m.contains("invalid") || m.contains("parse") || m.contains("validation") {
            Self::InvalidInput
        } else if m.contains("out of memory") || m.contains("oom") || m.contains("no space") {
            Self::ResourceExhausted
        } else if m.contains("digest") || m.contains("hash mismatch") || m.contains("corrupt") {
            Self::Integrity
        } else if m.contains("timeout") || m.contains("connection") || m.contains("unavailable") {
            Self::Transient
        } else {
            Self::Unknown
        }
    }
}

/// Bounded exponential backoff with deterministic jitter
/// (seeded by task id + attempt, so tests are reproducible).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_secs: u64,
    pub max_delay_secs: u64,
    pub multiplier: u32,
}
impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay_secs: 10,
            max_delay_secs: 900,
            multiplier: 2,
        }
    }
}
impl RetryPolicy {
    pub fn validate(&self) -> QResult<()> {
        if self.max_attempts == 0 || self.max_attempts > 20 {
            return Err(invalid("max_attempts must be 1..=20"));
        }
        if self.base_delay_secs == 0 || self.max_delay_secs < self.base_delay_secs {
            return Err(invalid("require 0 < base_delay <= max_delay"));
        }
        if !(2..=10).contains(&self.multiplier) {
            return Err(invalid("multiplier must be 2..=10"));
        }
        Ok(())
    }
    /// Delay before attempt `attempt + 1`, or None when the
    /// failure class / attempt budget forbids another try.
    pub fn delay_for(&self, task_id: &str, attempt: u32, class: FailureClass) -> Option<u64> {
        if !class.retryable() || attempt >= self.max_attempts {
            return None;
        }
        if class == FailureClass::Integrity && attempt >= 2 {
            return None; // one re-render elsewhere, then dead-letter
        }
        let mut delay = self.base_delay_secs;
        for _ in 1..attempt.max(1) {
            delay = delay.saturating_mul(u64::from(self.multiplier));
        }
        if class == FailureClass::ResourceExhausted {
            delay = delay.saturating_mul(4);
        }
        delay = delay.min(self.max_delay_secs);
        // Deterministic jitter: FNV-1a(task, attempt) mod 25% of delay.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for b in task_id.bytes().chain(attempt.to_le_bytes()) {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        let jitter_span = (delay / 4).max(1);
        Some(delay + hash % jitter_span)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    #[default]
    Queued,
    Leased,
    Succeeded,
    DeadLettered,
    Cancelled,
}
impl TaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Leased => "leased",
            Self::Succeeded => "succeeded",
            Self::DeadLettered => "dead_lettered",
            Self::Cancelled => "cancelled",
        }
    }
}

/// RM-1754 lease. `generation` fences stale workers: every
/// (re)lease bumps it, commits must present the current one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lease {
    pub worker_id: String,
    pub generation: u64,
    pub leased_at: u64,
    pub expires_at: u64,
    pub heartbeat_at: u64,
}
impl Lease {
    pub fn is_expired(&self, now: u64) -> bool {
        now >= self.expires_at
    }
    pub fn is_stale(&self, now: u64, stale_after_secs: u64) -> bool {
        now.saturating_sub(self.heartbeat_at) > stale_after_secs
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueueTask {
    pub id: String,
    pub job_id: String,
    pub tenant: String,
    pub project: String,
    /// 0 interactive, 1 review, 2 batch (pipeline_jobs ranks).
    pub priority_rank: u8,
    /// Finer priority inside a class; higher runs first.
    pub priority: i32,
    pub dedupe_key: String,
    pub state: TaskState,
    pub attempt: u32,
    pub enqueued_at: u64,
    pub visible_at: u64,
    pub lease: Option<Lease>,
    pub last_failure: Option<FailureClass>,
    pub last_error: Option<String>,
    /// Digest of the verified committed artifact, once done.
    pub committed_digest: Option<String>,
    pub required_capabilities: Vec<String>,
}

impl QueueTask {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        job_id: &str,
        tenant: &str,
        project: &str,
        priority_rank: u8,
        priority: i32,
        dedupe_key: &str,
        now: u64,
    ) -> QResult<Self> {
        if id.is_empty() || job_id.is_empty() || tenant.is_empty() {
            return Err(invalid("task/job/tenant ids must be non-empty"));
        }
        if priority_rank > 2 {
            return Err(invalid("priority_rank must be 0, 1 or 2"));
        }
        Ok(Self {
            id: id.into(),
            job_id: job_id.into(),
            tenant: tenant.into(),
            project: project.into(),
            priority_rank,
            priority,
            dedupe_key: dedupe_key.into(),
            state: TaskState::Queued,
            attempt: 0,
            enqueued_at: now,
            visible_at: now,
            lease: None,
            last_failure: None,
            last_error: None,
            committed_digest: None,
            required_capabilities: Vec::new(),
        })
    }
    fn class_weight(&self) -> i64 {
        match self.priority_rank {
            0 => 300,
            1 => 200,
            _ => 100,
        }
    }
    /// Scheduling score at `now`; higher leases first.
    /// `tenant_running` is the fairness penalty input.
    pub fn score(&self, now: u64, tenant_running: u64) -> i64 {
        let waited_min = now.saturating_sub(self.enqueued_at) / 60;
        let aging = (waited_min as i64 * AGING_POINTS_PER_MINUTE).min(MAX_AGING_POINTS);
        self.class_weight() + i64::from(self.priority) + aging - (tenant_running as i64 * 15)
    }
    pub fn is_visible(&self, now: u64) -> bool {
        self.state == TaskState::Queued && now >= self.visible_at
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeadLetter {
    pub task_id: String,
    pub job_id: String,
    pub tenant: String,
    pub attempts: u32,
    pub failure: FailureClass,
    pub error: String,
    pub dead_lettered_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskQueue {
    pub version: u32,
    pub visibility_timeout_secs: u64,
    pub retry: RetryPolicy,
    pub tasks: BTreeMap<String, QueueTask>,
    pub dead_letters: Vec<DeadLetter>,
    /// dedupe_key -> task id for live/succeeded tasks (RM-1773).
    pub dedupe_index: BTreeMap<String, String>,
    pub next_generation: u64,
}
impl Default for TaskQueue {
    fn default() -> Self {
        Self {
            version: QUEUE_MODEL_VERSION,
            visibility_timeout_secs: DEFAULT_VISIBILITY_TIMEOUT_SECS,
            retry: RetryPolicy::default(),
            tasks: BTreeMap::new(),
            dead_letters: Vec::new(),
            dedupe_index: BTreeMap::new(),
            next_generation: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EnqueueOutcome {
    Enqueued(String),
    /// Identical work already queued/running/done (RM-1773).
    Deduplicated {
        existing_task: String,
    },
}

impl TaskQueue {
    pub fn new(visibility_timeout_secs: u64, retry: RetryPolicy) -> QResult<Self> {
        if visibility_timeout_secs == 0 {
            return Err(invalid("visibility timeout must be >= 1s"));
        }
        retry.validate()?;
        Ok(Self {
            visibility_timeout_secs,
            retry,
            ..Self::default()
        })
    }
    pub fn enqueue(&mut self, task: QueueTask) -> QResult<EnqueueOutcome> {
        if self.tasks.contains_key(&task.id) {
            return Err(invalid(format!("duplicate task id {}", task.id)));
        }
        if !task.dedupe_key.is_empty() {
            if let Some(existing) = self.dedupe_index.get(&task.dedupe_key) {
                if let Some(t) = self.tasks.get(existing) {
                    if matches!(
                        t.state,
                        TaskState::Queued | TaskState::Leased | TaskState::Succeeded
                    ) {
                        return Ok(EnqueueOutcome::Deduplicated {
                            existing_task: existing.clone(),
                        });
                    }
                }
            }
            self.dedupe_index
                .insert(task.dedupe_key.clone(), task.id.clone());
        }
        let id = task.id.clone();
        self.tasks.insert(id.clone(), task);
        Ok(EnqueueOutcome::Enqueued(id))
    }
    fn tenant_running(&self, tenant: &str) -> u64 {
        self.tasks
            .values()
            .filter(|t| t.tenant == tenant && t.state == TaskState::Leased)
            .count() as u64
    }
    /// Lease the best visible task whose capabilities the worker
    /// satisfies. Deterministic tie-break: score, enqueued_at, id.
    pub fn lease_next(
        &mut self,
        worker_id: &str,
        worker_capabilities: &BTreeSet<String>,
        now: u64,
    ) -> Option<QueueTask> {
        self.reclaim_expired(now);
        let mut best: Option<(i64, u64, String)> = None;
        for t in self.tasks.values() {
            if !t.is_visible(now) {
                continue;
            }
            if !t
                .required_capabilities
                .iter()
                .all(|c| worker_capabilities.contains(c))
            {
                continue;
            }
            let cand = (
                t.score(now, self.tenant_running(&t.tenant)),
                t.enqueued_at,
                t.id.clone(),
            );
            let better = match &best {
                None => true,
                Some((s, e, i)) => {
                    cand.0 > *s || (cand.0 == *s && (cand.1 < *e || (cand.1 == *e && cand.2 < *i)))
                }
            };
            if better {
                best = Some(cand);
            }
        }
        let (_, _, id) = best?;
        let generation = self.next_generation;
        self.next_generation += 1;
        let task = self.tasks.get_mut(&id)?;
        task.state = TaskState::Leased;
        task.attempt += 1;
        task.lease = Some(Lease {
            worker_id: worker_id.into(),
            generation,
            leased_at: now,
            expires_at: now + self.visibility_timeout_secs,
            heartbeat_at: now,
        });
        Some(task.clone())
    }
    /// Expired leases return to the queue (visibility timeout);
    /// returns reclaimed task ids. Attempt already counted, so
    /// a crash-looping task still exhausts its retry budget on
    /// the next failure report / reclaim check.
    pub fn reclaim_expired(&mut self, now: u64) -> Vec<String> {
        let mut reclaimed = Vec::new();
        let mut to_dead: Vec<String> = Vec::new();
        for t in self.tasks.values_mut() {
            if t.state == TaskState::Leased
                && t.lease.as_ref().map(|l| l.is_expired(now)).unwrap_or(true)
            {
                if t.attempt >= self.retry.max_attempts {
                    to_dead.push(t.id.clone());
                } else {
                    t.state = TaskState::Queued;
                    t.lease = None;
                    t.visible_at = now;
                    reclaimed.push(t.id.clone());
                }
            }
        }
        for id in to_dead {
            self.dead_letter(
                &id,
                FailureClass::Transient,
                "lease expired, attempts exhausted",
                now,
            );
            reclaimed.push(id);
        }
        reclaimed
    }
    pub fn heartbeat(
        &mut self,
        task_id: &str,
        worker_id: &str,
        generation: u64,
        now: u64,
    ) -> QResult<u64> {
        let t = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| QueueModelError::Unknown(task_id.into()))?;
        let lease = t
            .lease
            .as_mut()
            .filter(|l| l.worker_id == worker_id && l.generation == generation)
            .ok_or_else(|| QueueModelError::LeaseConflict(format!("stale lease for {task_id}")))?;
        if lease.is_expired(now) {
            return Err(QueueModelError::LeaseConflict(format!(
                "lease for {task_id} already expired"
            )));
        }
        lease.heartbeat_at = now;
        lease.expires_at = now + self.visibility_timeout_secs;
        Ok(lease.expires_at)
    }
    /// RM-1754 revocation: operator or cancellation pulls a lease.
    pub fn revoke_lease(&mut self, task_id: &str, now: u64) -> QResult<()> {
        let t = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| QueueModelError::Unknown(task_id.into()))?;
        if t.state != TaskState::Leased {
            return Err(QueueModelError::BadState(task_id.into()));
        }
        t.state = TaskState::Queued;
        t.lease = None;
        t.visible_at = now;
        Ok(())
    }
    /// Stale workers: leased tasks whose heartbeat is too old.
    pub fn stale_leases(&self, now: u64, stale_after_secs: u64) -> Vec<String> {
        self.tasks
            .values()
            .filter(|t| {
                t.state == TaskState::Leased
                    && t.lease
                        .as_ref()
                        .map(|l| l.is_stale(now, stale_after_secs))
                        .unwrap_or(false)
            })
            .map(|t| t.id.clone())
            .collect()
    }
    /// Commit under lease fencing. Same digest again = no-op
    /// (idempotent); different digest after success = conflict.
    pub fn commit(
        &mut self,
        task_id: &str,
        worker_id: &str,
        generation: u64,
        digest: &str,
        _now: u64,
    ) -> QResult<bool> {
        let t = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| QueueModelError::Unknown(task_id.into()))?;
        if t.state == TaskState::Succeeded {
            return if t.committed_digest.as_deref() == Some(digest) {
                Ok(false) // duplicate commit, no-op
            } else {
                Err(QueueModelError::LeaseConflict(format!(
                    "task {task_id} already committed with a different digest"
                )))
            };
        }
        let lease_ok = t
            .lease
            .as_ref()
            .map(|l| l.worker_id == worker_id && l.generation == generation)
            .unwrap_or(false);
        if t.state != TaskState::Leased || !lease_ok {
            return Err(QueueModelError::LeaseConflict(format!(
                "stale worker cannot commit {task_id}"
            )));
        }
        t.state = TaskState::Succeeded;
        t.committed_digest = Some(digest.into());
        t.lease = None;
        Ok(true)
    }
    pub fn fail(
        &mut self,
        task_id: &str,
        worker_id: &str,
        generation: u64,
        class: FailureClass,
        error: &str,
        now: u64,
    ) -> QResult<TaskState> {
        let (attempt, lease_ok) = {
            let t = self
                .tasks
                .get(task_id)
                .ok_or_else(|| QueueModelError::Unknown(task_id.into()))?;
            (
                t.attempt,
                t.lease
                    .as_ref()
                    .map(|l| l.worker_id == worker_id && l.generation == generation)
                    .unwrap_or(false),
            )
        };
        if !lease_ok {
            return Err(QueueModelError::LeaseConflict(format!(
                "stale worker cannot fail {task_id}"
            )));
        }
        match self.retry.delay_for(task_id, attempt, class) {
            Some(delay) => {
                let t = self.tasks.get_mut(task_id).expect("checked above");
                t.state = TaskState::Queued;
                t.lease = None;
                t.visible_at = now + delay;
                t.last_failure = Some(class);
                t.last_error = Some(error.into());
                Ok(TaskState::Queued)
            }
            None => {
                self.dead_letter(task_id, class, error, now);
                Ok(TaskState::DeadLettered)
            }
        }
    }
    fn dead_letter(&mut self, task_id: &str, class: FailureClass, error: &str, now: u64) {
        if let Some(t) = self.tasks.get_mut(task_id) {
            t.state = TaskState::DeadLettered;
            t.lease = None;
            t.last_failure = Some(class);
            t.last_error = Some(error.into());
            let dl = DeadLetter {
                task_id: t.id.clone(),
                job_id: t.job_id.clone(),
                tenant: t.tenant.clone(),
                attempts: t.attempt,
                failure: class,
                error: error.into(),
                dead_lettered_at: now,
            };
            self.dead_letters.push(dl);
        }
    }
    /// RM-1764 cancellation: revoke leases, cancel queued work,
    /// preserve verified (succeeded) artifacts untouched.
    pub fn cancel_job(&mut self, job_id: &str, _now: u64) -> CancelReport {
        let mut report = CancelReport::default();
        for t in self.tasks.values_mut().filter(|t| t.job_id == job_id) {
            match t.state {
                TaskState::Leased => {
                    t.state = TaskState::Cancelled;
                    t.lease = None;
                    report.leases_revoked += 1;
                    report.cancelled += 1;
                }
                TaskState::Queued => {
                    t.state = TaskState::Cancelled;
                    report.cancelled += 1;
                }
                TaskState::Succeeded => report.preserved_verified += 1,
                TaskState::DeadLettered | TaskState::Cancelled => {}
            }
        }
        report
    }
    pub fn depth_by_rank(&self, now: u64) -> [u64; 3] {
        let mut depth = [0u64; 3];
        for t in self.tasks.values() {
            if t.is_visible(now) {
                depth[usize::from(t.priority_rank.min(2))] += 1;
            }
        }
        depth
    }
    pub fn oldest_wait_secs(&self, now: u64) -> u64 {
        self.tasks
            .values()
            .filter(|t| t.is_visible(now))
            .map(|t| now.saturating_sub(t.enqueued_at))
            .max()
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelReport {
    pub cancelled: u64,
    pub leases_revoked: u64,
    pub preserved_verified: u64,
}

/// RM-1796 chaos scenarios as pure fault scripts: each names the
/// injected fault and the invariant that must survive it. The
/// integration harness executes them against a real queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChaosFault {
    WorkerLossMidTask,
    DuplicateCommit,
    PartialUpload,
    NetworkPartition,
    ClockSkew,
    PoisonTask,
}
impl ChaosFault {
    pub fn invariant(self) -> &'static str {
        match self {
            Self::WorkerLossMidTask => "lease expires, task re-leased, exactly one commit wins",
            Self::DuplicateCommit => {
                "same digest no-ops, different digest conflicts, never overwrites"
            }
            Self::PartialUpload => "unverified artifacts are invisible to assembly",
            Self::NetworkPartition => "stale-generation commits are fenced after healing",
            Self::ClockSkew => "expiry uses injected/monotonic time, skew cannot resurrect leases",
            Self::PoisonTask => "bounded attempts then dead-letter, queue keeps flowing",
        }
    }
    pub fn all() -> [ChaosFault; 6] {
        [
            Self::WorkerLossMidTask,
            Self::DuplicateCommit,
            Self::PartialUpload,
            Self::NetworkPartition,
            Self::ClockSkew,
            Self::PoisonTask,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn task(id: &str, tenant: &str, rank: u8, now: u64) -> QueueTask {
        QueueTask::new(
            id,
            "job-1",
            tenant,
            "proj",
            rank,
            0,
            &format!("dk-{id}"),
            now,
        )
        .unwrap()
    }
    fn caps(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn priority_and_aging_order() {
        let mut q = TaskQueue::default();
        q.enqueue(task("batch", "t", 2, 0)).unwrap();
        q.enqueue(task("live", "t", 0, 0)).unwrap();
        let first = q.lease_next("w1", &caps(&[]), 10).unwrap();
        assert_eq!(first.id, "live");
        // A batch task aged 100 minutes beats a fresh review task.
        let mut q2 = TaskQueue::default();
        q2.enqueue(task("old-batch", "t", 2, 0)).unwrap();
        q2.enqueue(task("fresh-review", "t", 1, 6000)).unwrap();
        assert_eq!(
            q2.lease_next("w1", &caps(&[]), 6000).unwrap().id,
            "old-batch"
        );
    }
    #[test]
    fn fairness_penalizes_busy_tenant() {
        let mut q = TaskQueue::default();
        for i in 0..8 {
            q.enqueue(task(&format!("a{i}"), "tenant-a", 2, 0)).unwrap();
        }
        q.enqueue(task("b0", "tenant-b", 2, 0)).unwrap();
        let mut leased = Vec::new();
        for _ in 0..4 {
            leased.push(q.lease_next("w", &caps(&[]), 10).unwrap().id);
        }
        assert!(leased.contains(&"b0".to_string()), "leased: {leased:?}");
    }
    #[test]
    fn lease_expiry_reclaim_and_fencing() {
        let mut q = TaskQueue::new(60, RetryPolicy::default()).unwrap();
        q.enqueue(task("t1", "t", 2, 0)).unwrap();
        let leased = q.lease_next("w1", &caps(&[]), 0).unwrap();
        let gen = leased.lease.unwrap().generation;
        assert!(q.lease_next("w2", &caps(&[]), 30).is_none());
        let re = q.lease_next("w2", &caps(&[]), 61).unwrap();
        assert_eq!(re.attempt, 2);
        // Stale worker fenced out; new worker commits.
        assert!(q.commit("t1", "w1", gen, "d1", 62).is_err());
        let gen2 = re.lease.unwrap().generation;
        assert!(q.commit("t1", "w2", gen2, "d1", 62).unwrap());
        // Duplicate commit same digest no-ops, different conflicts.
        assert!(!q.commit("t1", "w2", gen2, "d1", 63).unwrap());
        assert!(q.commit("t1", "w2", gen2, "d2", 63).is_err());
    }
    #[test]
    fn heartbeat_extends_and_stale_detection() {
        let mut q = TaskQueue::new(60, RetryPolicy::default()).unwrap();
        q.enqueue(task("t1", "t", 2, 0)).unwrap();
        let leased = q.lease_next("w1", &caps(&[]), 0).unwrap();
        let gen = leased.lease.unwrap().generation;
        assert_eq!(q.stale_leases(100, 30), vec!["t1".to_string()]);
        assert_eq!(q.heartbeat("t1", "w1", gen, 50).unwrap(), 110);
        assert!(q.stale_leases(70, 30).is_empty());
        assert!(q.heartbeat("t1", "w1", gen + 9, 55).is_err());
    }
    #[test]
    fn retry_backoff_bounded_and_classified() {
        let p = RetryPolicy::default();
        let d1 = p.delay_for("t", 1, FailureClass::Transient).unwrap();
        let d2 = p.delay_for("t", 2, FailureClass::Transient).unwrap();
        assert!(d2 > d1 && d1 >= 10 && d2 <= 900 + 225);
        assert_eq!(p.delay_for("t", 3, FailureClass::Transient), None);
        assert_eq!(p.delay_for("t", 1, FailureClass::InvalidInput), None);
        assert_eq!(p.delay_for("t", 2, FailureClass::Integrity), None);
        assert!(p.delay_for("t", 1, FailureClass::Integrity).is_some());
        // Deterministic jitter.
        assert_eq!(d1, p.delay_for("t", 1, FailureClass::Transient).unwrap());
        assert_eq!(
            FailureClass::classify("connection timeout"),
            FailureClass::Transient
        );
        assert_eq!(
            FailureClass::classify("digest mismatch"),
            FailureClass::Integrity
        );
        assert_eq!(
            FailureClass::classify("validation failed"),
            FailureClass::InvalidInput
        );
    }
    #[test]
    fn failure_requeues_then_dead_letters() {
        let mut q = TaskQueue::new(
            60,
            RetryPolicy {
                max_attempts: 2,
                ..Default::default()
            },
        )
        .unwrap();
        q.enqueue(task("t1", "t", 2, 0)).unwrap();
        let l = q.lease_next("w", &caps(&[]), 0).unwrap();
        let g = l.lease.unwrap().generation;
        assert_eq!(
            q.fail("t1", "w", g, FailureClass::Transient, "timeout", 10)
                .unwrap(),
            TaskState::Queued
        );
        assert!(q.lease_next("w", &caps(&[]), 11).is_none()); // visibility delay
        let l2 = q.lease_next("w", &caps(&[]), 10_000).unwrap();
        let g2 = l2.lease.unwrap().generation;
        assert_eq!(
            q.fail("t1", "w", g2, FailureClass::Transient, "timeout", 10_010)
                .unwrap(),
            TaskState::DeadLettered
        );
        assert_eq!(q.dead_letters.len(), 1);
        assert_eq!(q.dead_letters[0].attempts, 2);
    }
    #[test]
    fn dedupe_identical_work() {
        let mut q = TaskQueue::default();
        let mut a = task("a", "t", 2, 0);
        a.dedupe_key = "same".into();
        let mut b = task("b", "t", 2, 0);
        b.dedupe_key = "same".into();
        assert_eq!(q.enqueue(a).unwrap(), EnqueueOutcome::Enqueued("a".into()));
        assert_eq!(
            q.enqueue(b).unwrap(),
            EnqueueOutcome::Deduplicated {
                existing_task: "a".into()
            }
        );
    }
    #[test]
    fn cancel_revokes_leases_preserves_verified() {
        let mut q = TaskQueue::default();
        for id in ["a", "b", "c"] {
            q.enqueue(task(id, "t", 2, 0)).unwrap();
        }
        let l = q.lease_next("w", &caps(&[]), 0).unwrap();
        let g = l.lease.clone().unwrap().generation;
        q.commit(&l.id, "w", g, "digest", 1).unwrap();
        let _leased = q.lease_next("w", &caps(&[]), 2).unwrap();
        let report = q.cancel_job("job-1", 3);
        assert_eq!(report.preserved_verified, 1);
        assert_eq!(report.leases_revoked, 1);
        assert_eq!(report.cancelled, 2);
    }
    #[test]
    fn capability_routing_and_depth() {
        let mut q = TaskQueue::default();
        let mut gpu = task("gpu", "t", 0, 0);
        gpu.required_capabilities = vec!["gpu".into()];
        q.enqueue(gpu).unwrap();
        q.enqueue(task("cpu", "t", 2, 0)).unwrap();
        assert_eq!(q.depth_by_rank(0), [1, 0, 1]);
        assert_eq!(q.lease_next("w", &caps(&["cpu"]), 0).unwrap().id, "cpu");
        assert_eq!(q.lease_next("w", &caps(&["gpu"]), 0).unwrap().id, "gpu");
    }
    #[test]
    fn chaos_vocabulary_complete() {
        for fault in ChaosFault::all() {
            assert!(!fault.invariant().is_empty());
        }
        assert_eq!(ChaosFault::all().len(), 6);
    }
    #[test]
    fn poison_task_lease_expiry_dead_letters() {
        let mut q = TaskQueue::new(
            10,
            RetryPolicy {
                max_attempts: 1,
                ..Default::default()
            },
        )
        .unwrap();
        q.enqueue(task("t1", "t", 2, 0)).unwrap();
        let _ = q.lease_next("w", &caps(&[]), 0).unwrap();
        let reclaimed = q.reclaim_expired(11);
        assert_eq!(reclaimed, vec!["t1".to_string()]);
        assert_eq!(q.tasks["t1"].state, TaskState::DeadLettered);
    }
}
