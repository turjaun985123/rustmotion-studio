//! Finishing/delivery scheduling, cost, and review models
//! supporting Plan 3 G15/G17 (and the finishing slice of the
//! render-farm / budget / approval behaviour the task names).
//!
//! The generic queue/lease/worker state machines live in the
//! pipeline slice (`rm-distributed`); this module is the
//! finishing-specific layer on top: encode chunk plans, worker
//! capability matching for encode jobs, per-delivery cost/budget
//! accounting, retry policy, and the review/approval workflow a
//! finished cut goes through. Pure logic, injected time, no I/O.
//! Not wired into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- chunks

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodeChunk {
    pub index: u32,
    pub start_frame: u64,
    pub frame_count: u64,
}

/// Split `total_frames` into chunks of at most `chunk_frames`.
/// The last chunk takes the remainder; empty input, empty plan.
pub fn chunk_plan(total_frames: u64, chunk_frames: u64) -> Vec<EncodeChunk> {
    if total_frames == 0 || chunk_frames == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0u64;
    let mut index = 0u32;
    while start < total_frames {
        let count = chunk_frames.min(total_frames - start);
        out.push(EncodeChunk {
            index,
            start_frame: start,
            frame_count: count,
        });
        start += count;
        index += 1;
    }
    out
}

/// Chunk size balancing parallelism against per-chunk overhead:
/// aim for ~2 chunks per worker, clamped to [30, 900] frames.
pub fn suggested_chunk_frames(total_frames: u64, workers: u32) -> u64 {
    if total_frames == 0 || workers == 0 {
        return 0;
    }
    let target_chunks = (workers as u64).saturating_mul(2).max(1);
    let raw = total_frames.div_ceil(target_chunks);
    raw.clamp(30, 900).min(total_frames.max(1))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkState {
    Pending,
    Running,
    Verified,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChunkProgress {
    pub states: Vec<ChunkState>,
}

impl ChunkProgress {
    pub fn new(chunks: usize) -> ChunkProgress {
        ChunkProgress {
            states: vec![ChunkState::Pending; chunks],
        }
    }
    pub fn verified_fraction(&self) -> f64 {
        if self.states.is_empty() {
            return 1.0;
        }
        let done = self
            .states
            .iter()
            .filter(|s| **s == ChunkState::Verified)
            .count();
        done as f64 / self.states.len() as f64
    }
    pub fn is_complete(&self) -> bool {
        self.states.iter().all(|s| *s == ChunkState::Verified)
    }
    /// Chunks to (re)run on resume: everything not verified.
    /// Verified chunks are never re-encoded (checkpoint resume).
    pub fn resume_indices(&self) -> Vec<u32> {
        self.states
            .iter()
            .enumerate()
            .filter(|(_, s)| **s != ChunkState::Verified)
            .map(|(i, _)| i as u32)
            .collect()
    }
}

// ---------------------------------------------------------------- workers

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncodeWorker {
    pub id: String,
    pub codecs: Vec<String>,
    pub gpu: bool,
    pub max_width: u32,
    pub max_height: u32,
    /// Relative speed, 1.0 = reference CPU worker.
    pub speed: f64,
    pub busy: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncodeJob {
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub frames: u64,
    pub requires_gpu: bool,
}

/// Why a worker cannot take a job; empty means it can.
pub fn mismatch_reasons(worker: &EncodeWorker, job: &EncodeJob) -> Vec<String> {
    let mut reasons = Vec::new();
    if worker.busy {
        reasons.push("worker busy".to_string());
    }
    if !worker.codecs.iter().any(|c| c == &job.codec) {
        reasons.push(format!("codec {} unsupported", job.codec));
    }
    if job.width > worker.max_width || job.height > worker.max_height {
        reasons.push("frame size exceeds worker limit".to_string());
    }
    if job.requires_gpu && !worker.gpu {
        reasons.push("job requires GPU".to_string());
    }
    reasons
}

/// Fastest eligible worker; ties break by id (deterministic, D11).
/// A CPU worker is an explicit fallback, never a silent downgrade:
/// callers see `gpu: false` in the chosen worker.
pub fn pick_worker<'a>(workers: &'a [EncodeWorker], job: &EncodeJob) -> Option<&'a EncodeWorker> {
    let mut best: Option<&EncodeWorker> = None;
    for w in workers {
        if !mismatch_reasons(w, job).is_empty() {
            continue;
        }
        let better = match best {
            None => true,
            Some(b) => w.speed > b.speed || (w.speed == b.speed && w.id < b.id),
        };
        if better {
            best = Some(w);
        }
    }
    best
}

/// Estimated wall-clock seconds for a job on a worker, from a
/// caller-measured reference rate (frames/sec at speed 1.0).
pub fn estimated_seconds(job: &EncodeJob, worker: &EncodeWorker, ref_fps: f64) -> f64 {
    if ref_fps <= 0.0 || worker.speed <= 0.0 {
        return f64::INFINITY;
    }
    job.frames as f64 / (ref_fps * worker.speed)
}

// ---------------------------------------------------------------- cost

/// Money in minor units (cents) to keep arithmetic exact.
pub type MinorUnits = i64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateCard {
    /// Minor units per worker-hour, by worker class label.
    pub per_worker_hour: BTreeMap<String, MinorUnits>,
    pub per_gb_stored_month: MinorUnits,
    pub per_gb_egress: MinorUnits,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CostEstimate {
    pub compute: MinorUnits,
    pub storage: MinorUnits,
    pub egress: MinorUnits,
}

impl CostEstimate {
    pub fn total(&self) -> MinorUnits {
        self.compute + self.storage + self.egress
    }
}

pub fn estimate_cost(
    rates: &RateCard,
    worker_class: &str,
    worker_hours: f64,
    stored_gb_months: f64,
    egress_gb: f64,
) -> CostEstimate {
    let hour_rate = rates
        .per_worker_hour
        .get(worker_class)
        .copied()
        .unwrap_or(0);
    CostEstimate {
        compute: (hour_rate as f64 * worker_hours.max(0.0)).round() as MinorUnits,
        storage: (rates.per_gb_stored_month as f64 * stored_gb_months.max(0.0)).round()
            as MinorUnits,
        egress: (rates.per_gb_egress as f64 * egress_gb.max(0.0)).round() as MinorUnits,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetVerdict {
    WithinBudget,
    /// Past the warn threshold; approval recommended.
    Warn,
    /// Past the hard cap; must not start without an override.
    HardStop,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub cap: MinorUnits,
    /// Fraction of cap that triggers Warn, e.g. 0.8.
    pub warn_fraction: f64,
    pub spent: MinorUnits,
    pub reserved: MinorUnits,
}

impl Budget {
    pub fn remaining(&self) -> MinorUnits {
        self.cap - self.spent - self.reserved
    }
    pub fn verdict_for(&self, additional: MinorUnits) -> BudgetVerdict {
        let projected = self.spent + self.reserved + additional;
        if projected > self.cap {
            BudgetVerdict::HardStop
        } else if self.cap > 0 && projected as f64 >= self.cap as f64 * self.warn_fraction {
            BudgetVerdict::Warn
        } else {
            BudgetVerdict::WithinBudget
        }
    }
    /// Reserve budget for a job; hard-stop reservations are refused.
    pub fn reserve(&mut self, amount: MinorUnits) -> Result<BudgetVerdict, String> {
        if amount < 0 {
            return Err("negative reservation".to_string());
        }
        let verdict = self.verdict_for(amount);
        if verdict == BudgetVerdict::HardStop {
            return Err(format!(
                "reservation {amount} exceeds remaining budget {}",
                self.remaining()
            ));
        }
        self.reserved += amount;
        Ok(verdict)
    }
    /// Settle a reservation with the actual spend (may differ).
    pub fn settle(&mut self, reserved: MinorUnits, actual: MinorUnits) {
        self.reserved = (self.reserved - reserved).max(0);
        self.spent += actual.max(0);
    }
    pub fn release(&mut self, reserved: MinorUnits) {
        self.reserved = (self.reserved - reserved).max(0);
    }
}

// ---------------------------------------------------------------- retries

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl RetryPolicy {
    /// Exponential backoff with a cap; attempt is 1-based.
    pub fn delay_ms(&self, attempt: u32) -> u64 {
        if attempt == 0 {
            return 0;
        }
        let shift = (attempt - 1).min(20);
        self.base_delay_ms
            .saturating_mul(1u64 << shift)
            .min(self.max_delay_ms)
    }
    pub fn should_retry(&self, attempt: u32, error_retryable: bool) -> bool {
        error_retryable && attempt < self.max_attempts
    }
}

/// Failure classification for finishing jobs (D10): only transient
/// classes are retryable; validation failures never are.
pub fn failure_retryable(code: &str) -> bool {
    matches!(
        code,
        "worker.lost" | "network.timeout" | "storage.throttled" | "encoder.crashed"
    )
}

// ---------------------------------------------------------------- review

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewState {
    Draft,
    InReview,
    ChangesRequested,
    Approved,
    Published,
    Withdrawn,
}

impl ReviewState {
    pub fn name(&self) -> &'static str {
        match self {
            ReviewState::Draft => "draft",
            ReviewState::InReview => "in_review",
            ReviewState::ChangesRequested => "changes_requested",
            ReviewState::Approved => "approved",
            ReviewState::Published => "published",
            ReviewState::Withdrawn => "withdrawn",
        }
    }
    pub fn can_transition_to(&self, to: ReviewState) -> bool {
        use ReviewState::*;
        matches!(
            (self, to),
            (Draft, InReview)
                | (Draft, Withdrawn)
                | (InReview, ChangesRequested)
                | (InReview, Approved)
                | (InReview, Withdrawn)
                | (ChangesRequested, InReview)
                | (ChangesRequested, Withdrawn)
                | (Approved, Published)
                | (Approved, InReview)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Approval {
    pub reviewer: String,
    pub revision: u32,
    pub tick: u64,
}

/// Review workflow for one finished cut (G05 finishing slice /
/// G17 publish input). Approvals are revision-bound: a new
/// revision invalidates earlier approvals instead of carrying them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewWorkflow {
    pub state: ReviewState,
    pub revision: u32,
    pub approvals_required: u32,
    pub approvals: Vec<Approval>,
    pub open_blockers: u32,
}

impl ReviewWorkflow {
    pub fn new(approvals_required: u32) -> ReviewWorkflow {
        ReviewWorkflow {
            state: ReviewState::Draft,
            revision: 1,
            approvals_required: approvals_required.max(1),
            approvals: Vec::new(),
            open_blockers: 0,
        }
    }
    pub fn transition(&mut self, to: ReviewState) -> Result<(), String> {
        if to == ReviewState::Approved && !self.quorum_met() {
            return Err(format!(
                "approval quorum not met: {}/{}",
                self.current_approvals(),
                self.approvals_required
            ));
        }
        if to == ReviewState::Approved && self.open_blockers > 0 {
            return Err(format!("{} open blocker(s)", self.open_blockers));
        }
        if !self.state.can_transition_to(to) {
            return Err(format!(
                "illegal review transition {} -> {}",
                self.state.name(),
                to.name()
            ));
        }
        self.state = to;
        Ok(())
    }
    /// Record an approval; duplicate approvals from one reviewer on
    /// the same revision count once.
    pub fn approve(&mut self, reviewer: &str, tick: u64) {
        if self
            .approvals
            .iter()
            .any(|a| a.reviewer == reviewer && a.revision == self.revision)
        {
            return;
        }
        self.approvals.push(Approval {
            reviewer: reviewer.to_string(),
            revision: self.revision,
            tick,
        });
    }
    pub fn current_approvals(&self) -> u32 {
        self.approvals
            .iter()
            .filter(|a| a.revision == self.revision)
            .count() as u32
    }
    pub fn quorum_met(&self) -> bool {
        self.current_approvals() >= self.approvals_required
    }
    /// A new cut: revision bumps, approvals go stale, review restarts.
    pub fn new_revision(&mut self) {
        self.revision += 1;
        if self.state == ReviewState::Approved || self.state == ReviewState::ChangesRequested {
            self.state = ReviewState::InReview;
        }
    }
    pub fn stale_approvals(&self) -> u32 {
        self.approvals
            .iter()
            .filter(|a| a.revision != self.revision)
            .count() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_plans_cover_exactly() {
        let chunks = chunk_plan(1000, 300);
        assert_eq!(chunks.len(), 4);
        assert_eq!(chunks[3].start_frame, 900);
        assert_eq!(chunks[3].frame_count, 100);
        assert_eq!(chunks.iter().map(|c| c.frame_count).sum::<u64>(), 1000);
        assert!(chunk_plan(0, 300).is_empty());
        assert!(chunk_plan(100, 0).is_empty());
        assert_eq!(suggested_chunk_frames(5400, 4), 675);
        assert_eq!(suggested_chunk_frames(100, 100), 30);
        assert_eq!(suggested_chunk_frames(20, 4), 20);
    }

    #[test]
    fn chunk_progress_resume_skips_verified() {
        let mut p = ChunkProgress::new(4);
        p.states[0] = ChunkState::Verified;
        p.states[1] = ChunkState::Verified;
        p.states[2] = ChunkState::Failed;
        assert_eq!(p.verified_fraction(), 0.5);
        assert!(!p.is_complete());
        assert_eq!(p.resume_indices(), vec![2, 3]);
        assert!(ChunkProgress::new(0).is_complete());
    }

    fn worker(id: &str, gpu: bool, speed: f64, busy: bool) -> EncodeWorker {
        EncodeWorker {
            id: id.into(),
            codecs: vec!["h264".into(), "hevc".into()],
            gpu,
            max_width: 3840,
            max_height: 2160,
            speed,
            busy,
        }
    }

    #[test]
    fn worker_matching_and_pick() {
        let job = EncodeJob {
            codec: "hevc".into(),
            width: 1920,
            height: 1080,
            frames: 1800,
            requires_gpu: false,
        };
        let workers = vec![
            worker("cpu-1", false, 1.0, false),
            worker("gpu-1", true, 4.0, true),
            worker("gpu-2", true, 3.0, false),
        ];
        assert_eq!(pick_worker(&workers, &job).unwrap().id, "gpu-2");
        let gpu_job = EncodeJob {
            requires_gpu: true,
            ..job.clone()
        };
        assert!(!mismatch_reasons(&workers[0], &gpu_job).is_empty());
        let av1_job = EncodeJob {
            codec: "av1".into(),
            ..job.clone()
        };
        assert!(pick_worker(&workers, &av1_job).is_none());
        assert_eq!(estimated_seconds(&job, &workers[2], 30.0), 20.0);
        assert!(estimated_seconds(&job, &workers[2], 0.0).is_infinite());
    }

    #[test]
    fn cost_estimate_and_budget() {
        let rates = RateCard {
            per_worker_hour: [("gpu".to_string(), 200)].into_iter().collect(),
            per_gb_stored_month: 2,
            per_gb_egress: 9,
        };
        let est = estimate_cost(&rates, "gpu", 1.5, 100.0, 10.0);
        assert_eq!(est.compute, 300);
        assert_eq!(est.storage, 200);
        assert_eq!(est.egress, 90);
        assert_eq!(est.total(), 590);
        assert_eq!(estimate_cost(&rates, "unknown", 1.0, 0.0, 0.0).compute, 0);

        let mut budget = Budget {
            cap: 1000,
            warn_fraction: 0.8,
            spent: 0,
            reserved: 0,
        };
        assert_eq!(budget.reserve(500).unwrap(), BudgetVerdict::WithinBudget);
        assert_eq!(budget.reserve(300).unwrap(), BudgetVerdict::Warn);
        assert!(budget.reserve(300).is_err());
        budget.settle(500, 450);
        assert_eq!(budget.spent, 450);
        assert_eq!(budget.reserved, 300);
        budget.release(300);
        assert_eq!(budget.remaining(), 550);
        assert!(budget.reserve(-1).is_err());
    }

    #[test]
    fn retry_policy_backoff_and_classification() {
        let policy = RetryPolicy {
            max_attempts: 4,
            base_delay_ms: 1000,
            max_delay_ms: 5000,
        };
        assert_eq!(policy.delay_ms(1), 1000);
        assert_eq!(policy.delay_ms(2), 2000);
        assert_eq!(policy.delay_ms(3), 4000);
        assert_eq!(policy.delay_ms(9), 5000);
        assert!(policy.should_retry(1, true));
        assert!(!policy.should_retry(4, true));
        assert!(!policy.should_retry(1, false));
        assert!(failure_retryable("worker.lost"));
        assert!(!failure_retryable("delivery.invalid_dimensions"));
    }

    #[test]
    fn review_workflow_quorum_and_stale_approvals() {
        let mut wf = ReviewWorkflow::new(2);
        assert!(wf.transition(ReviewState::Approved).is_err());
        wf.transition(ReviewState::InReview).unwrap();
        wf.approve("alice", 1);
        wf.approve("alice", 2); // duplicate counts once
        assert_eq!(wf.current_approvals(), 1);
        assert!(wf.transition(ReviewState::Approved).is_err());
        wf.approve("bob", 3);
        wf.open_blockers = 1;
        assert!(wf.transition(ReviewState::Approved).is_err());
        wf.open_blockers = 0;
        wf.transition(ReviewState::Approved).unwrap();
        wf.new_revision();
        assert_eq!(wf.state, ReviewState::InReview);
        assert_eq!(wf.current_approvals(), 0);
        assert_eq!(wf.stale_approvals(), 2);
        assert!(!wf.quorum_met());
    }
}
