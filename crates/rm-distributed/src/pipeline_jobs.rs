//! Durable production job model (RM-1751), priority classes
//! (RM-1762), progress events (RM-1765), attributed logs
//! (RM-1766), observability rollups (RM-1776), audit events
//! (RM-1777) and delivery-semantics vocabulary (RM-1800).
//!
//! Pure state machines: every timestamp is caller-injected unix
//! seconds, no I/O, no clocks, no randomness. Persistence,
//! transport and execution live in later integration layers;
//! this module is the versioned schema + transition law they
//! must obey. Plan 3 mapping: G06/G08/G13/G19 cells
//! (D02/D03/D10/D11/D15/D16/D21/D26/D32/D40/D45).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const JOB_MODEL_VERSION: u32 = 1;
pub const MAX_JOB_UNITS: u64 = 1_000_000;
pub const MAX_LABEL_LEN: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JobError {
    #[error("invalid job: {0}")]
    Invalid(String),
    #[error("illegal transition {from} -> {to} for job {job}")]
    Transition {
        job: String,
        from: &'static str,
        to: &'static str,
    },
    #[error("unknown job: {0}")]
    Unknown(String),
    #[error("duplicate job id: {0}")]
    Duplicate(String),
}
pub type JobResult<T> = Result<T, JobError>;
fn invalid(m: impl Into<String>) -> JobError {
    JobError::Invalid(m.into())
}

/// What a production job operates on (RM-1751).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Scene,
    Script,
    Rig,
    Render,
    Export,
    Analysis,
    Simulation,
    Encode,
    Import,
    Audio,
}
impl JobKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scene => "scene",
            Self::Script => "script",
            Self::Rig => "rig",
            Self::Render => "render",
            Self::Export => "export",
            Self::Analysis => "analysis",
            Self::Simulation => "simulation",
            Self::Encode => "encode",
            Self::Import => "import",
            Self::Audio => "audio",
        }
    }
}

/// RM-1762 priority classes. Ordering is scheduling order:
/// interactive preempts review preempts batch.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(rename_all = "snake_case")]
pub enum PriorityClass {
    Interactive,
    Review,
    #[default]
    Batch,
}
impl PriorityClass {
    pub fn rank(self) -> u8 {
        match self {
            Self::Interactive => 0,
            Self::Review => 1,
            Self::Batch => 2,
        }
    }
    /// Base scheduling weight; aging (queue module) adds to it so
    /// batch work cannot starve forever.
    pub fn base_weight(self) -> i64 {
        match self {
            Self::Interactive => 300,
            Self::Review => 200,
            Self::Batch => 100,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Interactive => "interactive",
            Self::Review => "review",
            Self::Batch => "batch",
        }
    }
}

/// RM-1800 delivery semantics, stated per stage. Exactly-once
/// applies only to *commit* (idempotent digest-keyed writes);
/// execution is at-least-once; presence/progress is best-effort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliverySemantics {
    ExactlyOnceCommit,
    AtLeastOnceExecution,
    BestEffort,
}
impl DeliverySemantics {
    pub fn guarantee(self) -> &'static str {
        match self {
            Self::ExactlyOnceCommit => {
                "a commit keyed by (job, task, digest) applies once; \
                 repeats are no-ops, a different digest conflicts"
            }
            Self::AtLeastOnceExecution => {
                "a task may run more than once after lease loss; \
                 deterministic output makes duplicates waste, not corruption"
            }
            Self::BestEffort => {
                "events may be dropped or reordered; consumers must \
                 reconcile from durable state, never from events alone"
            }
        }
    }
    pub fn for_stage(stage: &str) -> Self {
        match stage {
            "commit" | "artifact_commit" | "approval" => Self::ExactlyOnceCommit,
            "execute" | "render" | "encode" | "simulate" => Self::AtLeastOnceExecution,
            _ => Self::BestEffort,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    #[default]
    Draft,
    Queued,
    Running,
    Paused,
    Succeeded,
    Failed,
    Cancelled,
    DeadLettered,
}
impl JobState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::DeadLettered => "dead_lettered",
        }
    }
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Cancelled | Self::DeadLettered)
    }
    pub fn can_transition_to(self, to: JobState) -> bool {
        use JobState::*;
        matches!(
            (self, to),
            (Draft, Queued)
                | (Draft, Cancelled)
                | (Queued, Running)
                | (Queued, Paused)
                | (Queued, Cancelled)
                | (Running, Paused)
                | (Running, Succeeded)
                | (Running, Failed)
                | (Running, Cancelled)
                | (Running, Queued) // lease loss / requeue
                | (Paused, Queued)
                | (Paused, Cancelled)
                | (Failed, Queued) // explicit retry
                | (Failed, DeadLettered)
                | (Failed, Cancelled)
        )
    }
}

fn check_id(kind: &str, id: &str) -> JobResult<()> {
    if id.is_empty()
        || id.len() > MAX_LABEL_LEN
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        || id.contains("..")
    {
        return Err(invalid(format!("invalid {kind} id '{id}'")));
    }
    Ok(())
}
fn check_digest(d: &str) -> JobResult<()> {
    if d.len() != 64
        || !d
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(invalid(format!(
            "digest must be 64 lowercase hex chars, got '{d}'"
        )));
    }
    Ok(())
}
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One durable production job. `input_digest` pins exactly what
/// the job runs on; two jobs with equal (kind, input_digest,
/// params_digest) are deduplication candidates (RM-1773).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionJob {
    pub version: u32,
    pub id: String,
    pub tenant: String,
    pub project: String,
    pub kind: JobKind,
    pub priority: PriorityClass,
    pub state: JobState,
    /// Caller-supplied idempotency key for submission.
    pub idempotency_key: String,
    pub input_digest: String,
    pub params_digest: String,
    /// Total work units (frames, shots, files...); 0 = unknown.
    pub total_units: u64,
    pub completed_units: u64,
    pub failed_units: u64,
    pub attempt: u32,
    pub submitted_by: String,
    pub submitted_at: u64,
    pub updated_at: u64,
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
}

impl ProductionJob {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        tenant: &str,
        project: &str,
        kind: JobKind,
        priority: PriorityClass,
        idempotency_key: &str,
        input_digest: &str,
        params_digest: &str,
        total_units: u64,
        submitted_by: &str,
        now: u64,
    ) -> JobResult<Self> {
        check_id("job", id)?;
        check_id("tenant", tenant)?;
        check_id("project", project)?;
        check_id("idempotency_key", idempotency_key)?;
        check_digest(input_digest)?;
        check_digest(params_digest)?;
        if total_units > MAX_JOB_UNITS {
            return Err(invalid(format!(
                "total_units {total_units} over cap {MAX_JOB_UNITS}"
            )));
        }
        if submitted_by.is_empty() || submitted_by.len() > MAX_LABEL_LEN {
            return Err(invalid("submitted_by must be 1..=128 chars"));
        }
        Ok(Self {
            version: JOB_MODEL_VERSION,
            id: id.into(),
            tenant: tenant.into(),
            project: project.into(),
            kind,
            priority,
            state: JobState::Draft,
            idempotency_key: idempotency_key.into(),
            input_digest: input_digest.into(),
            params_digest: params_digest.into(),
            total_units,
            completed_units: 0,
            failed_units: 0,
            attempt: 0,
            submitted_by: submitted_by.into(),
            submitted_at: now,
            updated_at: now,
            labels: BTreeMap::new(),
            depends_on: Vec::new(),
        })
    }
    pub fn dedupe_key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.tenant,
            self.kind.as_str(),
            self.input_digest,
            self.params_digest
        )
    }
    pub fn remaining_units(&self) -> u64 {
        self.total_units
            .saturating_sub(self.completed_units + self.failed_units)
    }
    /// 0..=1000 permille; None when total unknown.
    pub fn progress_permille(&self) -> Option<u32> {
        if self.total_units == 0 {
            None
        } else {
            Some(((self.completed_units.min(self.total_units) * 1000) / self.total_units) as u32)
        }
    }
    pub fn transition(&mut self, to: JobState, now: u64) -> JobResult<()> {
        if !self.state.can_transition_to(to) {
            return Err(JobError::Transition {
                job: self.id.clone(),
                from: self.state.as_str(),
                to: to.as_str(),
            });
        }
        if to == JobState::Running {
            self.attempt = self.attempt.saturating_add(1);
        }
        if to == JobState::Succeeded && self.remaining_units() > 0 && self.total_units > 0 {
            return Err(invalid(format!(
                "job {} cannot succeed with {} units remaining",
                self.id,
                self.remaining_units()
            )));
        }
        self.state = to;
        self.updated_at = now.max(self.updated_at);
        Ok(())
    }
    pub fn record_units(&mut self, completed: u64, failed: u64, now: u64) -> JobResult<()> {
        if self.state != JobState::Running {
            return Err(invalid(format!(
                "units only record while running (job {} is {})",
                self.id,
                self.state.as_str()
            )));
        }
        let done = self.completed_units + self.failed_units + completed + failed;
        if self.total_units > 0 && done > self.total_units {
            return Err(invalid("recorded units exceed total_units"));
        }
        self.completed_units += completed;
        self.failed_units += failed;
        self.updated_at = now.max(self.updated_at);
        Ok(())
    }
    /// Canonical digest of the job definition (not its progress):
    /// proves two submissions describe the same work.
    pub fn definition_digest(&self) -> String {
        sha256_hex(
            format!(
                "v{}|{}|{}|{}|{}|{}|{}|{}",
                self.version,
                self.tenant,
                self.project,
                self.kind.as_str(),
                self.input_digest,
                self.params_digest,
                self.total_units,
                self.depends_on.join(",")
            )
            .as_bytes(),
        )
    }
}

/// RM-1765 progress event. Best-effort delivery; `seq` is
/// monotonic per job so consumers can drop stale events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressEvent {
    pub job_id: String,
    pub seq: u64,
    pub state: JobState,
    pub queued_units: u64,
    pub running_units: u64,
    pub completed_units: u64,
    pub failed_units: u64,
    pub remaining_units: u64,
    pub at: u64,
}
impl ProgressEvent {
    pub fn from_job(job: &ProductionJob, seq: u64, running_units: u64, at: u64) -> Self {
        Self {
            job_id: job.id.clone(),
            seq,
            state: job.state,
            queued_units: if job.state == JobState::Queued {
                job.remaining_units()
            } else {
                0
            },
            running_units,
            completed_units: job.completed_units,
            failed_units: job.failed_units,
            remaining_units: job.remaining_units(),
            at,
        }
    }
    pub fn is_newer_than(&self, other: &ProgressEvent) -> bool {
        self.job_id == other.job_id && self.seq > other.seq
    }
}

/// RM-1766 centralized log line with job/chunk attribution.
/// Secrets must never enter `message`; see pipeline_schedule
/// redaction. This type only carries attribution + level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogLine {
    pub at: u64,
    pub level: LogLevel,
    pub tenant: String,
    pub job_id: String,
    pub task_id: Option<String>,
    pub chunk_index: Option<u64>,
    pub worker_id: Option<String>,
    pub message: String,
}
impl LogLine {
    pub fn new(at: u64, level: LogLevel, job: &ProductionJob, message: &str) -> JobResult<Self> {
        if message.is_empty() || message.len() > 4096 {
            return Err(invalid("log message must be 1..=4096 chars"));
        }
        Ok(Self {
            at,
            level,
            tenant: job.tenant.clone(),
            job_id: job.id.clone(),
            task_id: None,
            chunk_index: None,
            worker_id: None,
            message: message.into(),
        })
    }
    pub fn with_chunk(mut self, task_id: &str, chunk_index: u64, worker_id: &str) -> Self {
        self.task_id = Some(task_id.into());
        self.chunk_index = Some(chunk_index);
        self.worker_id = Some(worker_id.into());
        self
    }
    /// Tenant isolation predicate (RM-1769): a log line is only
    /// visible inside its own tenant.
    pub fn visible_to(&self, tenant: &str) -> bool {
        self.tenant == tenant
    }
}

/// Bounded in-memory log ring with per-job query (the durable
/// store is an integration concern; retention law lives here).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRing {
    pub capacity: usize,
    pub lines: Vec<LogLine>,
    pub dropped: u64,
}
impl LogRing {
    pub fn new(capacity: usize) -> JobResult<Self> {
        if capacity == 0 {
            return Err(invalid("log ring capacity must be >= 1"));
        }
        Ok(Self {
            capacity,
            lines: Vec::new(),
            dropped: 0,
        })
    }
    pub fn push(&mut self, line: LogLine) {
        if self.lines.len() >= self.capacity {
            self.lines.remove(0);
            self.dropped += 1;
        }
        self.lines.push(line);
    }
    pub fn for_job<'a>(&'a self, tenant: &str, job_id: &'a str) -> Vec<&'a LogLine> {
        self.lines
            .iter()
            .filter(|l| l.visible_to(tenant) && l.job_id == job_id)
            .collect()
    }
    pub fn errors_since(&self, at: u64) -> usize {
        self.lines
            .iter()
            .filter(|l| l.level == LogLevel::Error && l.at >= at)
            .count()
    }
}

/// RM-1777 audit event kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditKind {
    Submitted,
    Approved,
    Cancelled,
    Accessed,
    Deleted,
    Retried,
    DeadLettered,
    BudgetStopped,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub seq: u64,
    pub at: u64,
    pub kind: AuditKind,
    pub tenant: String,
    pub actor: String,
    pub job_id: String,
    pub detail: String,
    /// Hash chain: digest of previous event + this event's
    /// fields. Tampering with history breaks the chain.
    pub chain_digest: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLog {
    pub events: Vec<AuditEvent>,
}
impl AuditLog {
    pub fn append(
        &mut self,
        at: u64,
        kind: AuditKind,
        tenant: &str,
        actor: &str,
        job_id: &str,
        detail: &str,
    ) -> &AuditEvent {
        let prev = self
            .events
            .last()
            .map(|e| e.chain_digest.clone())
            .unwrap_or_else(|| "0".repeat(64));
        let seq = self.events.len() as u64;
        let chain_digest = sha256_hex(
            format!("{prev}|{seq}|{at}|{kind:?}|{tenant}|{actor}|{job_id}|{detail}").as_bytes(),
        );
        self.events.push(AuditEvent {
            seq,
            at,
            kind,
            tenant: tenant.into(),
            actor: actor.into(),
            job_id: job_id.into(),
            detail: detail.into(),
            chain_digest,
        });
        self.events.last().expect("just pushed")
    }
    pub fn verify_chain(&self) -> bool {
        let mut prev = "0".repeat(64);
        for (i, e) in self.events.iter().enumerate() {
            if e.seq != i as u64 {
                return false;
            }
            let expect = sha256_hex(
                format!(
                    "{prev}|{}|{}|{:?}|{}|{}|{}|{}",
                    e.seq, e.at, e.kind, e.tenant, e.actor, e.job_id, e.detail
                )
                .as_bytes(),
            );
            if expect != e.chain_digest {
                return false;
            }
            prev = e.chain_digest.clone();
        }
        true
    }
    pub fn for_tenant<'a>(&'a self, tenant: &'a str) -> Vec<&'a AuditEvent> {
        self.events.iter().filter(|e| e.tenant == tenant).collect()
    }
}

/// RM-1776 observability rollup over a job set: latency,
/// throughput, retries, integrity counters.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PipelineMetrics {
    pub jobs_by_state: BTreeMap<String, u64>,
    pub jobs_by_kind: BTreeMap<String, u64>,
    pub total_units: u64,
    pub completed_units: u64,
    pub failed_units: u64,
    pub total_attempts: u64,
    pub retried_jobs: u64,
    /// Mean queue+run latency seconds over terminal jobs.
    pub mean_terminal_latency_secs: Option<u64>,
    pub integrity_failures: u64,
}
impl PipelineMetrics {
    pub fn from_jobs(jobs: &[ProductionJob], integrity_failures: u64) -> Self {
        let mut m = Self {
            integrity_failures,
            ..Self::default()
        };
        let (mut lat_sum, mut lat_n) = (0u64, 0u64);
        for j in jobs {
            *m.jobs_by_state.entry(j.state.as_str().into()).or_default() += 1;
            *m.jobs_by_kind.entry(j.kind.as_str().into()).or_default() += 1;
            m.total_units += j.total_units;
            m.completed_units += j.completed_units;
            m.failed_units += j.failed_units;
            m.total_attempts += u64::from(j.attempt);
            if j.attempt > 1 {
                m.retried_jobs += 1;
            }
            if j.state.is_terminal() {
                lat_sum += j.updated_at.saturating_sub(j.submitted_at);
                lat_n += 1;
            }
        }
        m.mean_terminal_latency_secs = (lat_n > 0).then(|| lat_sum / lat_n);
        m
    }
    /// Units completed per 1000 submitted units.
    pub fn completion_permille(&self) -> Option<u32> {
        (self.total_units > 0).then(|| {
            ((self.completed_units.min(self.total_units) * 1000) / self.total_units) as u32
        })
    }
    pub fn retry_rate_permille(&self, job_count: u64) -> Option<u32> {
        (job_count > 0).then(|| ((self.retried_jobs * 1000) / job_count) as u32)
    }
}

/// Registry enforcing id + idempotency-key uniqueness per tenant
/// (resubmission with the same key returns the original job).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobRegistry {
    pub jobs: BTreeMap<String, ProductionJob>,
    /// (tenant, idempotency_key) -> job id, encoded "tenant\0key".
    pub idempotency: BTreeMap<String, String>,
}
impl JobRegistry {
    pub fn submit(&mut self, mut job: ProductionJob, now: u64) -> JobResult<(String, bool)> {
        let key = format!("{}\0{}", job.tenant, job.idempotency_key);
        if let Some(existing) = self.idempotency.get(&key) {
            return Ok((existing.clone(), false));
        }
        if self.jobs.contains_key(&job.id) {
            return Err(JobError::Duplicate(job.id.clone()));
        }
        for dep in &job.depends_on {
            if !self.jobs.contains_key(dep) {
                return Err(invalid(format!("unknown dependency job {dep}")));
            }
        }
        job.transition(JobState::Queued, now)?;
        let id = job.id.clone();
        self.idempotency.insert(key, id.clone());
        self.jobs.insert(id.clone(), job);
        Ok((id, true))
    }
    pub fn get(&self, tenant: &str, id: &str) -> JobResult<&ProductionJob> {
        // Cross-tenant reads are indistinguishable from missing.
        self.jobs
            .get(id)
            .filter(|j| j.tenant == tenant)
            .ok_or_else(|| JobError::Unknown(id.into()))
    }
    pub fn dependencies_met(&self, id: &str) -> JobResult<bool> {
        let job = self
            .jobs
            .get(id)
            .ok_or_else(|| JobError::Unknown(id.into()))?;
        Ok(job.depends_on.iter().all(|d| {
            self.jobs
                .get(d)
                .map(|j| j.state == JobState::Succeeded)
                .unwrap_or(false)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digest(c: char) -> String {
        c.to_string().repeat(64)
    }
    fn job(id: &str) -> ProductionJob {
        ProductionJob::new(
            id,
            "tenant-a",
            "proj",
            JobKind::Render,
            PriorityClass::Batch,
            &format!("key-{id}"),
            &digest('a'),
            &digest('b'),
            100,
            "alice",
            1000,
        )
        .unwrap()
    }
    #[test]
    fn job_validation_rejects_bad_ids_and_digests() {
        assert!(ProductionJob::new(
            "../x",
            "t",
            "p",
            JobKind::Render,
            PriorityClass::Batch,
            "k",
            &digest('a'),
            &digest('b'),
            1,
            "a",
            0
        )
        .is_err());
        assert!(ProductionJob::new(
            "j",
            "t",
            "p",
            JobKind::Render,
            PriorityClass::Batch,
            "k",
            "XYZ",
            &digest('b'),
            1,
            "a",
            0
        )
        .is_err());
        assert!(ProductionJob::new(
            "j",
            "t",
            "p",
            JobKind::Render,
            PriorityClass::Batch,
            "k",
            &digest('A'),
            &digest('b'),
            1,
            "a",
            0
        )
        .is_err());
    }
    #[test]
    fn lifecycle_transitions_and_terminal_guard() {
        let mut j = job("j1");
        assert!(j.transition(JobState::Running, 1001).is_err());
        j.transition(JobState::Queued, 1001).unwrap();
        j.transition(JobState::Running, 1002).unwrap();
        assert_eq!(j.attempt, 1);
        assert!(j.transition(JobState::Succeeded, 1003).is_err()); // units remain
        j.record_units(100, 0, 1004).unwrap();
        j.transition(JobState::Succeeded, 1005).unwrap();
        assert!(j.state.is_terminal());
        assert!(j.transition(JobState::Queued, 1006).is_err());
    }
    #[test]
    fn progress_and_remaining_units() {
        let mut j = job("j1");
        j.transition(JobState::Queued, 1).unwrap();
        j.transition(JobState::Running, 2).unwrap();
        j.record_units(25, 5, 3).unwrap();
        assert_eq!(j.remaining_units(), 70);
        assert_eq!(j.progress_permille(), Some(250));
        assert!(j.record_units(71, 0, 4).is_err());
        let ev = ProgressEvent::from_job(&j, 7, 10, 5);
        assert_eq!(ev.remaining_units, 70);
        assert!(ev.is_newer_than(&ProgressEvent::from_job(&j, 6, 0, 4)));
    }
    #[test]
    fn priority_classes_order_and_weight() {
        assert!(PriorityClass::Interactive.rank() < PriorityClass::Review.rank());
        assert!(PriorityClass::Review.base_weight() > PriorityClass::Batch.base_weight());
    }
    #[test]
    fn registry_idempotent_submit_and_tenant_isolation() {
        let mut r = JobRegistry::default();
        let (id, created) = r.submit(job("j1"), 1001).unwrap();
        assert!(created);
        let (id2, created2) = r.submit(job("j1"), 1002).unwrap();
        assert_eq!(id, id2);
        assert!(!created2);
        assert!(r.get("tenant-b", "j1").is_err());
        assert!(r.get("tenant-a", "j1").is_ok());
        let mut j2 = job("j2");
        j2.depends_on = vec!["nope".into()];
        assert!(r.submit(j2, 1003).is_err());
    }
    #[test]
    fn audit_chain_detects_tampering() {
        let mut log = AuditLog::default();
        log.append(1, AuditKind::Submitted, "t", "alice", "j1", "render");
        log.append(2, AuditKind::Approved, "t", "bob", "j1", "ok");
        log.append(3, AuditKind::Deleted, "t", "alice", "j1", "cleanup");
        assert!(log.verify_chain());
        assert_eq!(log.for_tenant("t").len(), 3);
        log.events[1].actor = "mallory".into();
        assert!(!log.verify_chain());
    }
    #[test]
    fn log_ring_bounds_and_attribution() {
        let j = job("j1");
        let mut ring = LogRing::new(2).unwrap();
        for i in 0..3 {
            ring.push(
                LogLine::new(i, LogLevel::Error, &j, "boom")
                    .unwrap()
                    .with_chunk("task-1", i, "w1"),
            );
        }
        assert_eq!(ring.dropped, 1);
        assert_eq!(ring.for_job("tenant-a", "j1").len(), 2);
        assert_eq!(ring.for_job("tenant-b", "j1").len(), 0);
        assert_eq!(ring.errors_since(1), 2);
    }
    #[test]
    fn metrics_rollup() {
        let mut a = job("a");
        a.transition(JobState::Queued, 1010).unwrap();
        a.transition(JobState::Running, 1020).unwrap();
        a.record_units(100, 0, 1030).unwrap();
        a.transition(JobState::Succeeded, 1100).unwrap();
        let b = job("b");
        let m = PipelineMetrics::from_jobs(&[a, b], 2);
        assert_eq!(m.completed_units, 100);
        assert_eq!(m.mean_terminal_latency_secs, Some(100));
        assert_eq!(m.integrity_failures, 2);
        assert_eq!(m.completion_permille(), Some(500));
    }
    #[test]
    fn semantics_vocabulary() {
        assert_eq!(
            DeliverySemantics::for_stage("commit"),
            DeliverySemantics::ExactlyOnceCommit
        );
        assert_eq!(
            DeliverySemantics::for_stage("render"),
            DeliverySemantics::AtLeastOnceExecution
        );
        assert_eq!(
            DeliverySemantics::for_stage("presence"),
            DeliverySemantics::BestEffort
        );
        assert!(!DeliverySemantics::ExactlyOnceCommit.guarantee().is_empty());
    }
    #[test]
    fn definition_digest_stable_and_sensitive() {
        let a = job("a");
        let b = job("b");
        assert_eq!(a.definition_digest(), b.definition_digest());
        assert_eq!(a.dedupe_key(), b.dedupe_key());
        let mut c = job("c");
        c.total_units = 101;
        assert_ne!(a.definition_digest(), c.definition_digest());
    }
    #[test]
    fn serde_round_trip() {
        let j = job("j1");
        let text = serde_json::to_string(&j).unwrap();
        let back: ProductionJob = serde_json::from_str(&text).unwrap();
        assert_eq!(j, back);
    }
}
