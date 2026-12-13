//! Bounded multithreading plans, deterministic parallel
//! partitioning, deferred initialization, async readback queueing,
//! allocation tracking / leak detection, asset-I/O chunking, and
//! cleanup verification
//! (Plan 2 WS17: RM-1811, RM-1812, RM-1813, RM-1821, RM-1829,
//! RM-1837, RM-1849; Plan 3 cells C19/F09 x D11/D13/D40).
//!
//! Plans and accounting only: no threads are spawned here. The
//! executor (Phase B) consumes these plans, which is what makes
//! the parallelism *bounded* and *deterministic* by construction.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// RM-1812: bounded worker-pool sizing. Never exceeds hardware,
/// never starves the main/render thread, caps queue depth so a
/// producer flood becomes backpressure, not memory growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPoolPlan {
    pub workers: usize,
    pub queue_capacity: usize,
    /// Reserve cores for main + render threads.
    pub reserved_cores: usize,
}

impl WorkerPoolPlan {
    pub fn for_hardware(available_parallelism: usize) -> Self {
        let cores = available_parallelism.max(1);
        let reserved = if cores >= 4 { 2 } else { 1 };
        let workers = cores.saturating_sub(reserved).max(1);
        WorkerPoolPlan {
            workers,
            queue_capacity: workers * 64,
            reserved_cores: reserved,
        }
    }
    /// Memory-capped variant: each worker holds a scratch arena.
    pub fn cap_by_memory(&self, scratch_per_worker: u64, budget_bytes: u64) -> WorkerPoolPlan {
        if scratch_per_worker == 0 {
            return *self;
        }
        let affordable = (budget_bytes / scratch_per_worker).max(1) as usize;
        WorkerPoolPlan {
            workers: self.workers.min(affordable),
            queue_capacity: self.queue_capacity.min(affordable * 64),
            reserved_cores: self.reserved_cores,
        }
    }
}

/// RM-1813: deterministic partitioning of `items` into `workers`
/// contiguous ranges. Same inputs -> same ranges on any machine,
/// so parallel animation/physics/render-prep results merge in a
/// fixed order and stay bit-identical to the serial run (D11).
pub fn partition_ranges(items: usize, workers: usize) -> Vec<(usize, usize)> {
    if items == 0 {
        return Vec::new();
    }
    let workers = workers.max(1).min(items);
    let base = items / workers;
    let extra = items % workers;
    let mut ranges = Vec::with_capacity(workers);
    let mut start = 0usize;
    for w in 0..workers {
        let len = base + if w < extra { 1 } else { 0 };
        ranges.push((start, start + len));
        start += len;
    }
    ranges
}

/// Cost-weighted partitioning: split so each worker's summed cost
/// is as equal as contiguous ranges allow (greedy, deterministic).
pub fn partition_weighted(costs: &[u64], workers: usize) -> Vec<(usize, usize)> {
    if costs.is_empty() {
        return Vec::new();
    }
    let workers = workers.max(1).min(costs.len());
    let total: u64 = costs.iter().sum();
    let target = total.div_ceil(workers as u64).max(1);
    let mut ranges = Vec::new();
    let mut start = 0usize;
    let mut acc = 0u64;
    for (i, &c) in costs.iter().enumerate() {
        // Close the range when adding this item would overshoot the
        // target and we still owe ranges to later workers.
        if acc > 0 && acc + c > target && ranges.len() + 1 < workers {
            ranges.push((start, i));
            start = i;
            acc = 0;
        }
        acc += c;
    }
    ranges.push((start, costs.len()));
    ranges
}

/// Dependency-aware task plan: tasks grouped into waves where every
/// task's dependencies sit in earlier waves. Cycles are reported,
/// never silently dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskNode {
    pub id: String,
    pub depends_on: Vec<String>,
}

pub fn plan_waves(tasks: &[TaskNode]) -> Result<Vec<Vec<String>>, String> {
    let mut done: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut remaining: Vec<&TaskNode> = tasks.iter().collect();
    let mut waves = Vec::new();
    while !remaining.is_empty() {
        let (ready, blocked): (Vec<&TaskNode>, Vec<&TaskNode>) = remaining
            .into_iter()
            .partition(|t| t.depends_on.iter().all(|d| done.contains(d.as_str())));
        if ready.is_empty() {
            let names: Vec<&str> = blocked.iter().map(|t| t.id.as_str()).collect();
            return Err(format!(
                "dependency cycle or missing dependency among: {}",
                names.join(", ")
            ));
        }
        let mut wave: Vec<String> = ready.iter().map(|t| t.id.clone()).collect();
        wave.sort();
        for t in &ready {
            done.insert(t.id.as_str());
        }
        waves.push(wave);
        remaining = blocked;
    }
    Ok(waves)
}

/// RM-1821: deferred initialization — classify startup work so only
/// the essential path blocks first frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InitPhase {
    /// Blocks first frame (window, device, core scene).
    Essential,
    /// After first frame, before first interaction.
    Deferred,
    /// On first use (importers, exporters, plugin scan).
    Lazy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InitTask {
    pub name: String,
    pub phase: InitPhase,
    pub estimated_ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartupPlan {
    pub essential_ms: f64,
    pub deferred_ms: f64,
    pub lazy_ms: f64,
    pub essential_tasks: Vec<String>,
}

pub fn plan_startup(tasks: &[InitTask]) -> StartupPlan {
    let mut plan = StartupPlan {
        essential_ms: 0.0,
        deferred_ms: 0.0,
        lazy_ms: 0.0,
        essential_tasks: Vec::new(),
    };
    for t in tasks {
        match t.phase {
            InitPhase::Essential => {
                plan.essential_ms += t.estimated_ms;
                plan.essential_tasks.push(t.name.clone());
            }
            InitPhase::Deferred => plan.deferred_ms += t.estimated_ms,
            InitPhase::Lazy => plan.lazy_ms += t.estimated_ms,
        }
    }
    plan
}

/// RM-1829: asynchronous readback queue (previews, thumbnails,
/// verification). Bounded in-flight count; requests carry a frame
/// stamp so stale results are dropped, not displayed.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadbackQueue {
    pub max_in_flight: usize,
    pending: Vec<ReadbackRequest>,
    next_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadbackRequest {
    pub id: u64,
    pub purpose: String,
    pub frame: u64,
    pub width: u32,
    pub height: u32,
}

impl ReadbackQueue {
    pub fn new(max_in_flight: usize) -> Self {
        ReadbackQueue {
            max_in_flight: max_in_flight.max(1),
            pending: Vec::new(),
            next_id: 1,
        }
    }
    /// Enqueue; `None` when full (caller retries next frame —
    /// backpressure instead of unbounded GPU->CPU copies).
    pub fn enqueue(
        &mut self,
        purpose: &str,
        frame: u64,
        width: u32,
        height: u32,
    ) -> Option<ReadbackRequest> {
        if self.pending.len() >= self.max_in_flight {
            return None;
        }
        let req = ReadbackRequest {
            id: self.next_id,
            purpose: purpose.to_string(),
            frame,
            width,
            height,
        };
        self.next_id += 1;
        self.pending.push(req.clone());
        Some(req)
    }
    pub fn complete(&mut self, id: u64) -> Option<ReadbackRequest> {
        let pos = self.pending.iter().position(|r| r.id == id)?;
        Some(self.pending.remove(pos))
    }
    /// Drop requests older than `current_frame - max_age`.
    pub fn expire_stale(&mut self, current_frame: u64, max_age: u64) -> usize {
        let before = self.pending.len();
        self.pending
            .retain(|r| current_frame.saturating_sub(r.frame) <= max_age);
        before - self.pending.len()
    }
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
    /// Bytes the pending readbacks will move (RGBA8).
    pub fn pending_bytes(&self) -> u64 {
        self.pending
            .iter()
            .map(|r| r.width as u64 * r.height as u64 * 4)
            .sum()
    }
}

/// RM-1811: allocation tracking + leak detection for long sessions.
/// Sites record alloc/free; a leak suspect is a site whose live
/// bytes keep growing across checkpoints.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AllocTracker {
    sites: BTreeMap<String, SiteStats>,
    checkpoints: Vec<BTreeMap<String, u64>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SiteStats {
    pub live_bytes: u64,
    pub live_count: u64,
    pub total_alloc_bytes: u64,
    pub peak_live_bytes: u64,
}

impl AllocTracker {
    pub fn new() -> Self {
        AllocTracker::default()
    }
    pub fn alloc(&mut self, site: &str, bytes: u64) {
        let s = self.sites.entry(site.to_string()).or_default();
        s.live_bytes += bytes;
        s.live_count += 1;
        s.total_alloc_bytes += bytes;
        s.peak_live_bytes = s.peak_live_bytes.max(s.live_bytes);
    }
    pub fn free(&mut self, site: &str, bytes: u64) {
        if let Some(s) = self.sites.get_mut(site) {
            s.live_bytes = s.live_bytes.saturating_sub(bytes);
            s.live_count = s.live_count.saturating_sub(1);
        }
    }
    pub fn total_live_bytes(&self) -> u64 {
        self.sites.values().map(|s| s.live_bytes).sum()
    }
    pub fn checkpoint(&mut self) {
        self.checkpoints.push(
            self.sites
                .iter()
                .map(|(k, s)| (k.clone(), s.live_bytes))
                .collect(),
        );
    }
    /// Sites whose live bytes grew at *every* checkpoint since the
    /// first (monotonic growth = leak suspect, not cache warm-up).
    pub fn leak_suspects(&self) -> Vec<String> {
        if self.checkpoints.len() < 3 {
            return Vec::new();
        }
        let mut suspects = Vec::new();
        for site in self.sites.keys() {
            let series: Vec<u64> = self
                .checkpoints
                .iter()
                .map(|c| c.get(site).copied().unwrap_or(0))
                .collect();
            let monotonic = series.windows(2).all(|w| w[1] > w[0]);
            if monotonic && *series.last().unwrap() > 0 {
                suspects.push(site.clone());
            }
        }
        suspects
    }
}

/// RM-1837: asset-I/O chunk plan — split a file into parallel read
/// chunks aligned to a block size, with a throughput estimate that
/// is explicitly an estimate (inputs are caller-measured rates).
#[derive(Debug, Clone, PartialEq)]
pub struct IoChunkPlan {
    pub chunks: Vec<(u64, u64)>, // (offset, len)
    pub estimated_ms: f64,
}

pub fn plan_io_chunks(
    file_bytes: u64,
    workers: usize,
    block_bytes: u64,
    per_worker_mib_per_s: f64,
) -> IoChunkPlan {
    if file_bytes == 0 {
        return IoChunkPlan {
            chunks: Vec::new(),
            estimated_ms: 0.0,
        };
    }
    let workers = workers.max(1);
    let block = block_bytes.max(1);
    let raw_chunk = file_bytes.div_ceil(workers as u64);
    let chunk = raw_chunk.div_ceil(block) * block;
    let mut chunks = Vec::new();
    let mut offset = 0u64;
    while offset < file_bytes {
        let len = chunk.min(file_bytes - offset);
        chunks.push((offset, len));
        offset += len;
    }
    let mib = file_bytes as f64 / (1024.0 * 1024.0);
    let rate = per_worker_mib_per_s.max(1.0) * chunks.len() as f64;
    IoChunkPlan {
        chunks,
        estimated_ms: mib / rate * 1000.0,
    }
}

/// RM-1849: resource-cleanup verification after scene/job
/// completion — compare a before/after ledger; anything left over
/// is named, not hand-waved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResourceLedger {
    pub counts: BTreeMap<String, i64>,
}

impl ResourceLedger {
    pub fn new() -> Self {
        ResourceLedger::default()
    }
    pub fn acquire(&mut self, kind: &str, n: i64) {
        *self.counts.entry(kind.to_string()).or_insert(0) += n;
    }
    pub fn release(&mut self, kind: &str, n: i64) {
        *self.counts.entry(kind.to_string()).or_insert(0) -= n;
    }
    /// Non-zero balances: positive = leaked, negative = double-free.
    pub fn verify_clean(&self) -> Vec<String> {
        self.counts
            .iter()
            .filter(|(_, &n)| n != 0)
            .map(|(kind, n)| {
                if *n > 0 {
                    format!("{}: {} leaked", kind, n)
                } else {
                    format!("{}: {} over-released (double free?)", kind, -n)
                }
            })
            .collect()
    }
    pub fn is_clean(&self) -> bool {
        self.counts.values().all(|&n| n == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_pool_is_bounded() {
        assert_eq!(WorkerPoolPlan::for_hardware(8).workers, 6);
        assert_eq!(WorkerPoolPlan::for_hardware(2).workers, 1);
        assert_eq!(WorkerPoolPlan::for_hardware(0).workers, 1);
        let capped = WorkerPoolPlan::for_hardware(16).cap_by_memory(100, 250);
        assert_eq!(capped.workers, 2);
    }

    #[test]
    fn partitioning_is_deterministic_and_complete() {
        assert_eq!(partition_ranges(10, 3), vec![(0, 4), (4, 7), (7, 10)]);
        assert_eq!(partition_ranges(0, 4), Vec::new());
        assert_eq!(partition_ranges(2, 8), vec![(0, 1), (1, 2)]);
        let ranges = partition_weighted(&[10, 1, 1, 1, 10], 2);
        assert_eq!(ranges.first().unwrap().0, 0);
        assert_eq!(ranges.last().unwrap().1, 5);
        for w in ranges.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
    }

    #[test]
    fn waves_respect_dependencies_and_detect_cycles() {
        let tasks = vec![
            TaskNode {
                id: "render".into(),
                depends_on: vec!["anim".into(), "physics".into()],
            },
            TaskNode {
                id: "anim".into(),
                depends_on: vec![],
            },
            TaskNode {
                id: "physics".into(),
                depends_on: vec![],
            },
        ];
        let waves = plan_waves(&tasks).unwrap();
        assert_eq!(waves.len(), 2);
        assert_eq!(waves[1], vec!["render".to_string()]);
        let cyclic = vec![
            TaskNode {
                id: "a".into(),
                depends_on: vec!["b".into()],
            },
            TaskNode {
                id: "b".into(),
                depends_on: vec!["a".into()],
            },
        ];
        assert!(plan_waves(&cyclic).is_err());
    }

    #[test]
    fn startup_plan_separates_essential() {
        let plan = plan_startup(&[
            InitTask {
                name: "device".into(),
                phase: InitPhase::Essential,
                estimated_ms: 300.0,
            },
            InitTask {
                name: "plugin-scan".into(),
                phase: InitPhase::Lazy,
                estimated_ms: 900.0,
            },
            InitTask {
                name: "thumbnails".into(),
                phase: InitPhase::Deferred,
                estimated_ms: 200.0,
            },
        ]);
        assert_eq!(plan.essential_ms, 300.0);
        assert_eq!(plan.essential_tasks, vec!["device".to_string()]);
    }

    #[test]
    fn readback_queue_backpressure_and_expiry() {
        let mut q = ReadbackQueue::new(2);
        let a = q.enqueue("preview", 10, 64, 64).unwrap();
        q.enqueue("thumb", 11, 32, 32).unwrap();
        assert!(q.enqueue("verify", 12, 8, 8).is_none());
        assert_eq!(q.pending_bytes(), 64 * 64 * 4 + 32 * 32 * 4);
        assert_eq!(q.complete(a.id).unwrap().purpose, "preview");
        assert_eq!(q.expire_stale(100, 10), 1);
        assert_eq!(q.pending_count(), 0);
    }

    #[test]
    fn alloc_tracker_finds_monotonic_leaks() {
        let mut t = AllocTracker::new();
        for i in 1..=4 {
            t.alloc("leaky", 100);
            t.alloc("cache", 50 * i);
            t.free("cache", 50 * i);
            t.checkpoint();
        }
        assert_eq!(t.leak_suspects(), vec!["leaky".to_string()]);
        assert_eq!(t.total_live_bytes(), 400);
    }

    #[test]
    fn io_chunks_cover_file() {
        let plan = plan_io_chunks(10_000, 4, 1024, 100.0);
        let covered: u64 = plan.chunks.iter().map(|(_, l)| *l).sum();
        assert_eq!(covered, 10_000);
        assert!(plan.estimated_ms > 0.0);
        assert!(plan_io_chunks(0, 4, 1024, 100.0).chunks.is_empty());
    }

    #[test]
    fn cleanup_verification_names_leaks() {
        let mut l = ResourceLedger::new();
        l.acquire("buffers", 3);
        l.release("buffers", 3);
        l.acquire("textures", 1);
        l.release("pipelines", 1);
        assert!(!l.is_clean());
        let problems = l.verify_clean();
        assert_eq!(problems.len(), 2);
        assert!(problems.iter().any(|p| p.contains("leaked")));
        assert!(problems.iter().any(|p| p.contains("double free")));
    }
}
