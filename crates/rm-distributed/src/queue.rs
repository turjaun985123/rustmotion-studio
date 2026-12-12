//! File-based worker queue over render-plan chunks (Wave 5).
//!
//! Layout under the queue directory:
//!
//! ```text
//! queue/
//!   plans/<plan_hash>.json     sealed render plans (copied on submit)
//!   jobs/<job_id>.json         one job per plan chunk
//!   workers/<worker_id>.json   worker registrations + heartbeats
//!   locks/<job_id>.lock/       claim mutex (atomic mkdir)
//! ```
//!
//! Semantics, stated honestly:
//!
//! - **At-least-once execution.** A worker claims a chunk under
//!   a lease; if it dies or runs past the lease, another worker
//!   reclaims and re-renders the chunk. Rendering is
//!   deterministic per frame, so a duplicate render is wasted
//!   work, not corruption.
//! - **Exactly-once commit.** Completing a job records the
//!   chunk manifest's SHA-256. Re-completing with the same
//!   digest is an idempotent no-op; a different digest is a
//!   conflict error and never overwrites the first commit.
//!   Assembly still verifies every frame hash against the plan,
//!   so a lying digest cannot smuggle frames in.
//! - **Claim atomicity** comes from `mkdir` on a per-job lock
//!   directory (atomic on POSIX and on shared filesystems that
//!   honour it). Inside the lock the job file is re-read and
//!   rewritten atomically (temp + rename). A lock older than
//!   [`STALE_LOCK_SECONDS`] is broken, on the assumption its
//!   holder died mid-claim; claim critical sections are
//!   milliseconds long.
//! - This is a directory, not a service: no authentication, no
//!   cross-machine clock agreement (lease expiry compares the
//!   caller's clock), and throughput is bounded by the
//!   filesystem. It fits a small trusted render pool sharing a
//!   directory, which is the stated scope.
//!
//! All timestamps are unix seconds injected by the caller so
//! tests (and lease-expiry proofs) are deterministic.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{sha256_hex, RenderPlan};

pub const QUEUE_FORMAT_VERSION: u32 = 1;
/// A claim lock older than this is assumed abandoned.
pub const STALE_LOCK_SECONDS: u64 = 30;
/// Default retry ceiling when a plan is submitted.
pub const DEFAULT_MAX_ATTEMPTS: u32 = 3;

#[derive(Debug, thiserror::Error)]
pub enum QueueError {
    #[error("invalid queue operation: {0}")]
    Invalid(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("cannot read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {detail}")]
    Parse { path: String, detail: String },
}

pub type QueueResult<T> = Result<T, QueueError>;

fn io(path: &Path, source: std::io::Error) -> QueueError {
    QueueError::Io {
        path: path.display().to_string(),
        source,
    }
}

fn invalid(message: impl Into<String>) -> QueueError {
    QueueError::Invalid(message.into())
}

fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> QueueResult<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    }
    let mut text = serde_json::to_string_pretty(value).map_err(|e| QueueError::Parse {
        path: path.display().to_string(),
        detail: e.to_string(),
    })?;
    text.push('\n');
    // Unique temp name per writer so concurrent heartbeats on
    // the same record cannot tear each other's temp file.
    let tmp = path.with_extension(format!(
        "json.tmp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&tmp, &text).map_err(|e| io(&tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        io(path, e)
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> QueueResult<T> {
    let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
    serde_json::from_str(&text).map_err(|e| QueueError::Parse {
        path: path.display().to_string(),
        detail: e.to_string(),
    })
}

/// Ids become file names; keep them to a safe alphabet.
fn check_id(kind: &str, id: &str) -> QueueResult<()> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        || id.contains("..")
    {
        return Err(invalid(format!(
            "invalid {kind} id '{id}' (letters, digits, '-', '_', '.' only)"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerRecord {
    pub id: String,
    /// Free-form capability tags, e.g. `["render", "gpu"]`.
    /// Recorded for scheduling decisions by operators; the
    /// queue itself does not route on them yet.
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Adapter description the worker renders with (honesty:
    /// a software adapter must say so).
    #[serde(default)]
    pub adapter: String,
    pub registered_at: u64,
    pub last_seen: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Leased,
    Completed,
    /// Retry ceiling reached; terminal until resubmitted under
    /// a new plan.
    Failed,
}

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Leased => "leased",
            JobStatus::Completed => "completed",
            JobStatus::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub worker_id: String,
    pub claimed_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobResult {
    /// Directory holding the chunk frames + manifest, as the
    /// completing worker spelled it.
    pub chunk_dir: String,
    /// SHA-256 of the chunk-manifest.json bytes.
    pub manifest_sha256: String,
    pub completed_by: String,
    pub completed_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub plan_hash: String,
    /// Project path as submitted (workers resolve it relative
    /// to their own checkout/cwd).
    pub project_path: String,
    pub chunk_index: usize,
    pub frame_start: u64,
    pub frame_end: u64,
    pub status: JobStatus,
    /// Number of claims so far (each claim is one attempt).
    pub attempts: u32,
    pub max_attempts: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease: Option<Lease>,
    /// Earliest time a pending job may be claimed (backoff).
    #[serde(default)]
    pub next_attempt_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<JobResult>,
    pub created_at: u64,
    pub updated_at: u64,
}

impl JobRecord {
    fn claimable(&self, now: u64) -> bool {
        match self.status {
            JobStatus::Pending => self.next_attempt_at <= now && self.attempts < self.max_attempts,
            JobStatus::Leased => {
                self.lease
                    .as_ref()
                    .is_some_and(|lease| lease.expires_at <= now)
                    && self.attempts < self.max_attempts
            }
            JobStatus::Completed | JobStatus::Failed => false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueSummary {
    pub pending: usize,
    pub leased: usize,
    pub completed: usize,
    pub failed: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueStatus {
    pub queue_dir: String,
    pub summary: QueueSummary,
    pub workers: Vec<WorkerRecord>,
    pub jobs: Vec<JobRecord>,
}

/// A file-based queue rooted at one directory.
#[derive(Debug, Clone)]
pub struct Queue {
    root: PathBuf,
}

impl Queue {
    /// Open (creating if needed) a queue directory.
    pub fn open(root: impl Into<PathBuf>) -> QueueResult<Queue> {
        let root = root.into();
        for sub in ["plans", "jobs", "workers", "locks"] {
            let dir = root.join(sub);
            std::fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        }
        Ok(Queue { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn worker_path(&self, id: &str) -> PathBuf {
        self.root.join("workers").join(format!("{id}.json"))
    }

    fn job_path(&self, id: &str) -> PathBuf {
        self.root.join("jobs").join(format!("{id}.json"))
    }

    pub fn plan_path(&self, plan_hash: &str) -> PathBuf {
        self.root.join("plans").join(format!("{plan_hash}.json"))
    }

    /// Register (or re-register) a worker. Re-registering keeps
    /// the original `registered_at` and refreshes capabilities,
    /// adapter, and `last_seen`.
    pub fn register_worker(
        &self,
        id: &str,
        capabilities: Vec<String>,
        adapter: &str,
        now: u64,
    ) -> QueueResult<WorkerRecord> {
        check_id("worker", id)?;
        let path = self.worker_path(id);
        let registered_at = if path.is_file() {
            read_json::<WorkerRecord>(&path)
                .map(|w| w.registered_at)
                .unwrap_or(now)
        } else {
            now
        };
        let worker = WorkerRecord {
            id: id.to_string(),
            capabilities,
            adapter: adapter.to_string(),
            registered_at,
            last_seen: now,
        };
        atomic_write_json(&path, &worker)?;
        Ok(worker)
    }

    /// Refresh a worker's `last_seen`. Unregistered workers are
    /// an error, not silently created, so typos surface.
    pub fn heartbeat_worker(&self, id: &str, now: u64) -> QueueResult<WorkerRecord> {
        check_id("worker", id)?;
        let path = self.worker_path(id);
        if !path.is_file() {
            return Err(QueueError::NotFound(format!(
                "worker '{id}' is not registered in {}",
                self.root.display()
            )));
        }
        let mut worker: WorkerRecord = read_json(&path)?;
        worker.last_seen = now;
        atomic_write_json(&path, &worker)?;
        Ok(worker)
    }

    pub fn workers(&self) -> QueueResult<Vec<WorkerRecord>> {
        let dir = self.root.join("workers");
        let mut workers = Vec::new();
        for path in json_files(&dir)? {
            workers.push(read_json::<WorkerRecord>(&path)?);
        }
        workers.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(workers)
    }

    /// Submit every chunk of a sealed render plan as a job.
    /// Idempotent for the same plan: existing jobs (including
    /// completed ones) are returned unchanged, so resubmitting
    /// after a crash never resets progress. The plan itself is
    /// copied into the queue so workers need only the queue dir
    /// plus the project.
    pub fn submit_plan(
        &self,
        plan: &RenderPlan,
        project_path: &str,
        max_attempts: u32,
        now: u64,
    ) -> QueueResult<Vec<JobRecord>> {
        plan.validate()
            .map_err(|e| invalid(format!("cannot submit an invalid plan: {e}")))?;
        if max_attempts == 0 {
            return Err(invalid("max_attempts must be at least 1"));
        }
        atomic_write_json(&self.plan_path(&plan.plan_hash), plan)?;
        let mut jobs = Vec::new();
        for chunk in &plan.chunks {
            let id = job_id(&plan.plan_hash, chunk.index);
            let path = self.job_path(&id);
            if path.is_file() {
                jobs.push(read_json::<JobRecord>(&path)?);
                continue;
            }
            let job = JobRecord {
                id,
                plan_hash: plan.plan_hash.clone(),
                project_path: project_path.to_string(),
                chunk_index: chunk.index,
                frame_start: chunk.frame_start,
                frame_end: chunk.frame_end,
                status: JobStatus::Pending,
                attempts: 0,
                max_attempts,
                lease: None,
                next_attempt_at: 0,
                last_error: None,
                result: None,
                created_at: now,
                updated_at: now,
            };
            atomic_write_json(&path, &job)?;
            jobs.push(job);
        }
        Ok(jobs)
    }

    pub fn jobs(&self) -> QueueResult<Vec<JobRecord>> {
        let dir = self.root.join("jobs");
        let mut jobs = Vec::new();
        for path in json_files(&dir)? {
            jobs.push(read_json::<JobRecord>(&path)?);
        }
        jobs.sort_by(|a, b| {
            a.plan_hash
                .cmp(&b.plan_hash)
                .then(a.chunk_index.cmp(&b.chunk_index))
        });
        Ok(jobs)
    }

    pub fn job(&self, id: &str) -> QueueResult<JobRecord> {
        check_id("job", id)?;
        let path = self.job_path(id);
        if !path.is_file() {
            return Err(QueueError::NotFound(format!("no job '{id}' in the queue")));
        }
        read_json(&path)
    }

    /// Acquire the per-job claim lock; returns the lock dir to
    /// remove when done. Stale locks are broken once.
    fn lock_job(&self, job_id: &str, now: u64) -> QueueResult<PathBuf> {
        let lock = self.root.join("locks").join(format!("{job_id}.lock"));
        match std::fs::create_dir(&lock) {
            Ok(()) => Ok(lock),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let stale = std::fs::metadata(&lock)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|modified| {
                        modified
                            .duration_since(std::time::UNIX_EPOCH)
                            .ok()
                            .map(|d| now.saturating_sub(d.as_secs()) > STALE_LOCK_SECONDS)
                    })
                    .unwrap_or(false);
                if stale {
                    let _ = std::fs::remove_dir_all(&lock);
                    std::fs::create_dir(&lock).map_err(|e| io(&lock, e))?;
                    Ok(lock)
                } else {
                    Err(QueueError::Conflict(format!(
                        "job '{job_id}' is being claimed by another worker"
                    )))
                }
            }
            Err(e) => Err(io(&lock, e)),
        }
    }

    fn with_job_lock<T>(
        &self,
        job_id: &str,
        now: u64,
        f: impl FnOnce(&mut JobRecord) -> QueueResult<T>,
    ) -> QueueResult<T> {
        let lock = self.lock_job(job_id, now)?;
        let result = (|| {
            let mut job = self.job(job_id)?;
            let value = f(&mut job)?;
            job.updated_at = now;
            atomic_write_json(&self.job_path(job_id), &job)?;
            Ok(value)
        })();
        let _ = std::fs::remove_dir_all(&lock);
        result
    }

    /// Claim the next claimable job (lowest chunk first) for a
    /// registered worker under a lease of `lease_seconds`.
    /// Expired leases are reclaimable here directly. Returns
    /// `None` when nothing is claimable right now.
    pub fn claim(
        &self,
        worker_id: &str,
        lease_seconds: u64,
        now: u64,
    ) -> QueueResult<Option<JobRecord>> {
        if lease_seconds == 0 {
            return Err(invalid("lease_seconds must be at least 1"));
        }
        // The worker must exist; heartbeat as a side effect.
        self.heartbeat_worker(worker_id, now)?;
        for candidate in self.jobs()? {
            if !candidate.claimable(now) {
                continue;
            }
            // Re-check under the lock: another worker may have
            // claimed it between listing and locking.
            let claimed = self.with_job_lock(&candidate.id, now, |job| {
                if !job.claimable(now) {
                    return Ok(None);
                }
                job.attempts += 1;
                job.status = JobStatus::Leased;
                job.lease = Some(Lease {
                    worker_id: worker_id.to_string(),
                    claimed_at: now,
                    expires_at: now + lease_seconds,
                });
                Ok(Some(job.clone()))
            });
            match claimed {
                Ok(Some(job)) => return Ok(Some(job)),
                Ok(None) => continue,
                // Lost the lock race: try the next job rather
                // than failing the worker.
                Err(QueueError::Conflict(_)) => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }

    /// Extend the caller's lease on a job it holds.
    pub fn renew_lease(
        &self,
        job_id: &str,
        worker_id: &str,
        lease_seconds: u64,
        now: u64,
    ) -> QueueResult<JobRecord> {
        if lease_seconds == 0 {
            return Err(invalid("lease_seconds must be at least 1"));
        }
        self.with_job_lock(job_id, now, |job| match &mut job.lease {
            Some(lease) if job.status == JobStatus::Leased && lease.worker_id == worker_id => {
                lease.expires_at = now + lease_seconds;
                Ok(job.clone())
            }
            _ => Err(QueueError::Conflict(format!(
                "worker '{worker_id}' does not hold the lease on job '{job_id}'"
            ))),
        })
    }

    /// Force a job's lease to expire (operator/testing tool:
    /// simulate a dead worker without waiting). The job becomes
    /// reclaimable on the next claim; attempts are untouched.
    pub fn expire_lease(&self, job_id: &str, now: u64) -> QueueResult<JobRecord> {
        self.with_job_lock(job_id, now, |job| {
            if job.status != JobStatus::Leased {
                return Err(invalid(format!(
                    "job '{job_id}' is {}, not leased; nothing to expire",
                    job.status.as_str()
                )));
            }
            if let Some(lease) = &mut job.lease {
                lease.expires_at = 0;
            }
            Ok(job.clone())
        })
    }

    /// Complete a job with its chunk manifest digest.
    /// Exactly-once commit: same digest again = idempotent
    /// success; different digest = conflict, first commit wins.
    /// A late completion from a worker whose lease expired (but
    /// whose chunk was not yet recommitted) is accepted —
    /// first commit wins is the rule, leases only bound
    /// duplicate work.
    pub fn complete(
        &self,
        job_id: &str,
        worker_id: &str,
        chunk_dir: &str,
        manifest_sha256: &str,
        now: u64,
    ) -> QueueResult<JobRecord> {
        if manifest_sha256.len() != 64 || !manifest_sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(invalid(format!(
                "manifest_sha256 '{manifest_sha256}' is not a SHA-256 hex digest"
            )));
        }
        self.with_job_lock(job_id, now, |job| {
            if let Some(result) = &job.result {
                if result.manifest_sha256 == manifest_sha256 {
                    return Ok(job.clone());
                }
                return Err(QueueError::Conflict(format!(
                    "job '{job_id}' already completed by {} with manifest digest {}; \
                     refusing a different digest {}",
                    result.completed_by, result.manifest_sha256, manifest_sha256
                )));
            }
            if job.status == JobStatus::Failed {
                return Err(QueueError::Conflict(format!(
                    "job '{job_id}' is failed ({} attempts); resubmit under a new plan to retry",
                    job.attempts
                )));
            }
            if job.status == JobStatus::Pending && job.attempts == 0 {
                return Err(invalid(format!(
                    "job '{job_id}' was never claimed; claim it before completing"
                )));
            }
            job.status = JobStatus::Completed;
            job.lease = None;
            job.last_error = None;
            job.result = Some(JobResult {
                chunk_dir: chunk_dir.to_string(),
                manifest_sha256: manifest_sha256.to_string(),
                completed_by: worker_id.to_string(),
                completed_at: now,
            });
            Ok(job.clone())
        })
    }

    /// Record a failed attempt: back to pending with exponential
    /// backoff (`backoff_seconds` overrides the computed value),
    /// or terminally failed when the attempt ceiling is hit.
    pub fn fail(
        &self,
        job_id: &str,
        worker_id: &str,
        error: &str,
        backoff_seconds: Option<u64>,
        now: u64,
    ) -> QueueResult<JobRecord> {
        self.with_job_lock(job_id, now, |job| {
            if job.status == JobStatus::Completed {
                return Err(QueueError::Conflict(format!(
                    "job '{job_id}' is already completed; it cannot fail now"
                )));
            }
            job.last_error = Some(format!("{worker_id}: {error}"));
            job.lease = None;
            if job.attempts >= job.max_attempts {
                job.status = JobStatus::Failed;
            } else {
                job.status = JobStatus::Pending;
                let backoff = backoff_seconds.unwrap_or_else(|| {
                    // 5s, 10s, 20s, … capped at 300s.
                    (5u64 << job.attempts.min(6)).min(300)
                });
                job.next_attempt_at = now + backoff;
            }
            Ok(job.clone())
        })
    }

    /// Reclaim every expired lease back to pending (or failed
    /// when the attempt ceiling is hit). `claim` also reclaims
    /// lazily; this is the operator sweep. Returns the count.
    pub fn reclaim_expired(&self, now: u64) -> QueueResult<usize> {
        let mut reclaimed = 0;
        for candidate in self.jobs()? {
            let expired = candidate.status == JobStatus::Leased
                && candidate
                    .lease
                    .as_ref()
                    .is_some_and(|lease| lease.expires_at <= now);
            if !expired {
                continue;
            }
            let done = self.with_job_lock(&candidate.id, now, |job| {
                if job.status == JobStatus::Leased
                    && job
                        .lease
                        .as_ref()
                        .is_some_and(|lease| lease.expires_at <= now)
                {
                    job.lease = None;
                    job.status = if job.attempts >= job.max_attempts {
                        JobStatus::Failed
                    } else {
                        JobStatus::Pending
                    };
                    job.next_attempt_at = now;
                    Ok(true)
                } else {
                    Ok(false)
                }
            });
            match done {
                Ok(true) => reclaimed += 1,
                Ok(false) => {}
                Err(QueueError::Conflict(_)) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(reclaimed)
    }

    pub fn status(&self) -> QueueResult<QueueStatus> {
        let jobs = self.jobs()?;
        let mut summary = QueueSummary {
            pending: 0,
            leased: 0,
            completed: 0,
            failed: 0,
            total: jobs.len(),
        };
        for job in &jobs {
            match job.status {
                JobStatus::Pending => summary.pending += 1,
                JobStatus::Leased => summary.leased += 1,
                JobStatus::Completed => summary.completed += 1,
                JobStatus::Failed => summary.failed += 1,
            }
        }
        Ok(QueueStatus {
            queue_dir: self.root.display().to_string(),
            summary,
            workers: self.workers()?,
            jobs,
        })
    }
}

/// Deterministic job id for a plan chunk.
pub fn job_id(plan_hash: &str, chunk_index: usize) -> String {
    let prefix: String = plan_hash.chars().take(12).collect();
    format!("job-{prefix}-chunk-{chunk_index}")
}

/// SHA-256 of a chunk manifest file's bytes — the digest
/// `complete` commits.
pub fn manifest_digest(manifest_path: &Path) -> QueueResult<String> {
    let bytes = std::fs::read(manifest_path).map_err(|e| io(manifest_path, e))?;
    Ok(sha256_hex(&bytes))
}

fn json_files(dir: &Path) -> QueueResult<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(dir).map_err(|e| io(dir, e))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && !path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().contains(".tmp-"))
        })
        .collect();
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{plan_chunks, DISTRIBUTED_FORMAT_VERSION};

    fn temp_queue(tag: &str) -> (Queue, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "rm-distributed-queue-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&root);
        (Queue::open(&root).expect("queue"), root)
    }

    fn plan() -> RenderPlan {
        let mut plan = RenderPlan {
            format_version: DISTRIBUTED_FORMAT_VERSION,
            project_path: "projects/examples/three-scene-story".into(),
            project_name: "three-scene-story".into(),
            project_sha256: "a".repeat(64),
            frame_start: 0,
            frame_end: 59,
            total_frames: 60,
            fps: 30,
            width: 640,
            height: 360,
            quality: "draft".into(),
            chunks: plan_chunks(0, 60, 20).expect("chunks"),
            git_sha: None,
            plan_hash: String::new(),
        };
        plan.seal();
        plan
    }

    #[test]
    fn lease_expiry_retry_and_idempotent_commit() {
        let (queue, root) = temp_queue("lifecycle");
        queue
            .register_worker("worker-a", vec!["render".into()], "llvmpipe", 100)
            .expect("register a");
        queue
            .register_worker("worker-b", vec!["render".into()], "llvmpipe", 100)
            .expect("register b");
        assert!(queue.heartbeat_worker("ghost", 100).is_err());

        let jobs = queue
            .submit_plan(&plan(), "projects/examples/three-scene-story", 3, 100)
            .expect("submit");
        assert_eq!(jobs.len(), 3);
        // Resubmit is idempotent.
        let again = queue
            .submit_plan(&plan(), "projects/examples/three-scene-story", 3, 101)
            .expect("resubmit");
        assert_eq!(again.len(), 3);
        assert!(again.iter().all(|j| j.attempts == 0));

        // Two workers claim different chunks.
        let first = queue
            .claim("worker-a", 60, 110)
            .expect("claim")
            .expect("job");
        assert_eq!(first.chunk_index, 0);
        assert_eq!(first.attempts, 1);
        let second = queue
            .claim("worker-b", 60, 110)
            .expect("claim")
            .expect("job");
        assert_eq!(second.chunk_index, 1);

        // Worker-a dies: force its lease to expire, worker-b
        // reclaims chunk 0 after finishing chunk 1... but chunk
        // 2 is claimable first by order? No: chunk 0 sorts first.
        queue.expire_lease(&first.id, 120).expect("expire");
        let digest1 = "b".repeat(64);
        queue
            .complete(&second.id, "worker-b", "chunks/chunk-1", &digest1, 121)
            .expect("complete chunk 1");
        let reclaimed = queue
            .claim("worker-b", 60, 122)
            .expect("claim")
            .expect("job");
        assert_eq!(reclaimed.chunk_index, 0);
        assert_eq!(reclaimed.attempts, 2);
        let digest0 = "c".repeat(64);
        let done = queue
            .complete(&reclaimed.id, "worker-b", "chunks/chunk-0", &digest0, 130)
            .expect("complete chunk 0");
        assert_eq!(done.status, JobStatus::Completed);
        // Idempotent recommit with the same digest, even from
        // the worker that originally held the lease.
        let again = queue
            .complete(&reclaimed.id, "worker-a", "chunks/chunk-0", &digest0, 131)
            .expect("idempotent recommit");
        assert_eq!(again.result.expect("result").completed_by, "worker-b");
        // A different digest conflicts and never overwrites.
        let err = queue
            .complete(
                &reclaimed.id,
                "worker-a",
                "chunks/chunk-0",
                &"d".repeat(64),
                132,
            )
            .expect_err("digest conflict");
        assert!(matches!(err, QueueError::Conflict(_)), "{err}");

        // Failure path: backoff, then terminal after max attempts.
        let third = queue
            .claim("worker-a", 60, 140)
            .expect("claim")
            .expect("job");
        assert_eq!(third.chunk_index, 2);
        let failed = queue
            .fail(&third.id, "worker-a", "renderer crashed", Some(10), 141)
            .expect("fail");
        assert_eq!(failed.status, JobStatus::Pending);
        assert_eq!(failed.next_attempt_at, 151);
        assert!(queue.claim("worker-a", 60, 145).expect("claim").is_none());
        let retry = queue
            .claim("worker-a", 60, 151)
            .expect("claim")
            .expect("job");
        assert_eq!(retry.attempts, 2);
        queue
            .fail(&retry.id, "worker-a", "again", Some(0), 152)
            .expect("fail 2");
        let last = queue
            .claim("worker-a", 60, 152)
            .expect("claim")
            .expect("job");
        assert_eq!(last.attempts, 3);
        let terminal = queue
            .fail(&last.id, "worker-a", "third strike", None, 153)
            .expect("fail 3");
        assert_eq!(terminal.status, JobStatus::Failed);

        let status = queue.status().expect("status");
        assert_eq!(status.summary.completed, 2);
        assert_eq!(status.summary.failed, 1);
        assert_eq!(status.workers.len(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn renew_and_reclaim_expired() {
        let (queue, root) = temp_queue("renew");
        queue
            .register_worker("w", vec![], "llvmpipe", 0)
            .expect("register");
        queue.submit_plan(&plan(), "p", 3, 0).expect("submit");
        let job = queue.claim("w", 10, 100).expect("claim").expect("job");
        let renewed = queue.renew_lease(&job.id, "w", 10, 105).expect("renew");
        assert_eq!(renewed.lease.expect("lease").expires_at, 115);
        assert!(queue.renew_lease(&job.id, "other", 10, 105).is_err());
        assert_eq!(queue.reclaim_expired(114).expect("reclaim"), 0);
        assert_eq!(queue.reclaim_expired(115).expect("reclaim"), 1);
        let back = queue.job(&job.id).expect("job");
        assert_eq!(back.status, JobStatus::Pending);
        let _ = std::fs::remove_dir_all(&root);
    }
}
