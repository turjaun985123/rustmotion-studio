//! Plan 2 WS17 (RM-1801..1850): performance, GPU, memory
//! and scale.
//!
//! No WS17 item was counted through Phase G: 46 partial /
//! model and 4 blocked (RM-1824 mobile tiers, RM-1844
//! device matrix, RM-1846 production acceptance benchmark,
//! RM-1850 measured baselines — all need real hardware).
//! This module writes the concrete logic for all 50:
//! budgets, benchmark suite + repeatability judge, phase
//! breakdowns, pass timing, resource reuse pools, culling
//! index, instancing/batching, LOD, streaming ranges,
//! memory accounting, allocation tracking, bounded
//! threading partitions, deterministic parallel waves,
//! VM/animation/skinning/physics cost kernels, texture /
//! shader / pipeline-cache budgets, startup deferral,
//! editor/web/mobile tiers, stress fixtures, regression
//! gates, percentiles, async readback, staging ring, draw
//! sorting, UI batching, effect/cloth tiers, scene query
//! index, IO chunking, cache warming, build/binary size
//! tracking, WASM limits, thermal notes, quality tiers,
//! capability matrix, named profiles, acceptance criteria,
//! optimization backlog, cleanup verification and baseline
//! records.
//!
//! Honesty law (RM-1850): every number here is a budget, a
//! model or a judge over caller-supplied samples. Nothing
//! is a measured performance claim; measured baselines
//! require the user's Vega 7 PC / real devices and stay
//! Blocked. Pure logic, no clocks, no GPU. Not wired into
//! `lib.rs` yet.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ws17Error {
    Invalid(String),
    BlockedHardware(String),
}

impl Ws17Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "ws17.invalid",
            Self::BlockedHardware(_) => "ws17.blocked_hardware",
        }
    }
}

pub type Ws17Result<T> = Result<T, Ws17Error>;

fn invalid(message: impl Into<String>) -> Ws17Error {
    Ws17Error::Invalid(message.into())
}

// ------------------------------------------------------------ catalog

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Partial,
    Model,
    Blocked,
}

impl ItemStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Partial => "partial",
            Self::Model => "model",
            Self::Blocked => "blocked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ws17Item {
    pub id: u32,
    pub status: ItemStatus,
    pub evidence: &'static str,
    pub gap: &'static str,
}

/// All 50 WS17 items; none counted through Phase G.
pub const WS17_ITEMS: &[Ws17Item] = &[
    Ws17Item {
        id: 1801,
        status: ItemStatus::Partial,
        evidence: "performance_budgets",
        gap: "wire into session/CLI reporting",
    },
    Ws17Item {
        id: 1802,
        status: ItemStatus::Partial,
        evidence: "benchmark_suite + repeatability_judge",
        gap: "runner on real hardware",
    },
    Ws17Item {
        id: 1803,
        status: ItemStatus::Model,
        evidence: "PhaseBreakdown",
        gap: "instrumentation hooks in eval/render",
    },
    Ws17Item {
        id: 1804,
        status: ItemStatus::Model,
        evidence: "PassTimingRecord",
        gap: "wgpu timestamp query wiring",
    },
    Ws17Item {
        id: 1805,
        status: ItemStatus::Partial,
        evidence: "ReusePool",
        gap: "apply to wgpu buffer/texture/pipeline pools",
    },
    Ws17Item {
        id: 1806,
        status: ItemStatus::Partial,
        evidence: "SpatialGrid::query_aabb",
        gap: "renderer culling adoption",
    },
    Ws17Item {
        id: 1807,
        status: ItemStatus::Partial,
        evidence: "plan_batches",
        gap: "GPU instance-buffer submission",
    },
    Ws17Item {
        id: 1808,
        status: ItemStatus::Partial,
        evidence: "select_lod + anim_lod_stride",
        gap: "mesh LOD assets + evaluator hook",
    },
    Ws17Item {
        id: 1809,
        status: ItemStatus::Model,
        evidence: "plan_stream_loads",
        gap: "async asset loader integration",
    },
    Ws17Item {
        id: 1810,
        status: ItemStatus::Model,
        evidence: "MemoryBudgets::check",
        gap: "live usage accounting feed",
    },
    Ws17Item {
        id: 1811,
        status: ItemStatus::Model,
        evidence: "AllocTracker::leaks",
        gap: "allocator/site instrumentation",
    },
    Ws17Item {
        id: 1812,
        status: ItemStatus::Partial,
        evidence: "worker_pool_plan",
        gap: "executor thread wiring",
    },
    Ws17Item {
        id: 1813,
        status: ItemStatus::Partial,
        evidence: "partition_weighted + plan_waves",
        gap: "apply to anim/physics/render-prep",
    },
    Ws17Item {
        id: 1814,
        status: ItemStatus::Model,
        evidence: "VmBudget::hot_opcodes",
        gap: "hook into rm-script VM dispatch",
    },
    Ws17Item {
        id: 1815,
        status: ItemStatus::Model,
        evidence: "KeyframeIndex::lookup",
        gap: "adopt in rm-animation sampling",
    },
    Ws17Item {
        id: 1816,
        status: ItemStatus::Partial,
        evidence: "skinning_cost + prune_influences + pack_bone_palette",
        gap: "GPU skinning path selection",
    },
    Ws17Item {
        id: 1817,
        status: ItemStatus::Model,
        evidence: "broadphase_pairs + sim_cost",
        gap: "adopt in sim solver",
    },
    Ws17Item {
        id: 1818,
        status: ItemStatus::Partial,
        evidence: "fit_texture_budget",
        gap: "compression/streaming pipeline",
    },
    Ws17Item {
        id: 1819,
        status: ItemStatus::Model,
        evidence: "ShaderVariantBudget::check",
        gap: "audit real variant axes",
    },
    Ws17Item {
        id: 1820,
        status: ItemStatus::Model,
        evidence: "pipeline_cache_key",
        gap: "platform cache serialize/restore",
    },
    Ws17Item {
        id: 1821,
        status: ItemStatus::Model,
        evidence: "plan_startup",
        gap: "classify real startup tasks",
    },
    Ws17Item {
        id: 1822,
        status: ItemStatus::Model,
        evidence: "editor_frame_budget_ms",
        gap: "editor HUD/gate wiring",
    },
    Ws17Item {
        id: 1823,
        status: ItemStatus::Model,
        evidence: "FramePacer",
        gap: "rm-web player wiring",
    },
    Ws17Item {
        id: 1824,
        status: ItemStatus::Blocked,
        evidence: "device_profile(Mobile)",
        gap: "real-device matrix (user hardware)",
    },
    Ws17Item {
        id: 1825,
        status: ItemStatus::Model,
        evidence: "LargeSceneSpec::generate",
        gap: "materialize fixture + run",
    },
    Ws17Item {
        id: 1826,
        status: ItemStatus::Model,
        evidence: "stress_spec_set",
        gap: "materialize + run",
    },
    Ws17Item {
        id: 1827,
        status: ItemStatus::Partial,
        evidence: "regression_gate",
        gap: "measured samples with machine metadata",
    },
    Ws17Item {
        id: 1828,
        status: ItemStatus::Partial,
        evidence: "FrameTimeStats",
        gap: "feed from frame loop",
    },
    Ws17Item {
        id: 1829,
        status: ItemStatus::Model,
        evidence: "ReadbackQueue",
        gap: "wgpu map_async wiring",
    },
    Ws17Item {
        id: 1830,
        status: ItemStatus::Model,
        evidence: "StagingRing",
        gap: "wgpu upload path wiring",
    },
    Ws17Item {
        id: 1831,
        status: ItemStatus::Model,
        evidence: "sort_batches + count_state_changes",
        gap: "apply in render submission",
    },
    Ws17Item {
        id: 1832,
        status: ItemStatus::Partial,
        evidence: "DrawCallReport",
        gap: "report in bench/showcase output",
    },
    Ws17Item {
        id: 1833,
        status: ItemStatus::Model,
        evidence: "plan_ui_batches",
        gap: "overlay renderer wiring",
    },
    Ws17Item {
        id: 1834,
        status: ItemStatus::Model,
        evidence: "effect_tier",
        gap: "emitter wiring",
    },
    Ws17Item {
        id: 1835,
        status: ItemStatus::Model,
        evidence: "cloth_hair_fallback",
        gap: "solver wiring",
    },
    Ws17Item {
        id: 1836,
        status: ItemStatus::Partial,
        evidence: "SpatialGrid::query_radius",
        gap: "editor picking wiring",
    },
    Ws17Item {
        id: 1837,
        status: ItemStatus::Model,
        evidence: "plan_io_chunks",
        gap: "parallel importer wiring",
    },
    Ws17Item {
        id: 1838,
        status: ItemStatus::Model,
        evidence: "warming_plan",
        gap: "preview/render warm-up hook",
    },
    Ws17Item {
        id: 1839,
        status: ItemStatus::Model,
        evidence: "BuildTimeRecord",
        gap: "CI recording step",
    },
    Ws17Item {
        id: 1840,
        status: ItemStatus::Model,
        evidence: "binary_size_delta",
        gap: "CI recording step",
    },
    Ws17Item {
        id: 1841,
        status: ItemStatus::Partial,
        evidence: "wasm_budget_judge",
        gap: "measured startup on real browsers",
    },
    Ws17Item {
        id: 1842,
        status: ItemStatus::Model,
        evidence: "thermal_note",
        gap: "docs page with measured data (user devices)",
    },
    Ws17Item {
        id: 1843,
        status: ItemStatus::Partial,
        evidence: "quality_settings",
        gap: "renderer settings application",
    },
    Ws17Item {
        id: 1844,
        status: ItemStatus::Blocked,
        evidence: "CapabilityEntry::validate",
        gap: "populate from real devices/browsers",
    },
    Ws17Item {
        id: 1845,
        status: ItemStatus::Model,
        evidence: "named_profiles",
        gap: "docs page + measured validation",
    },
    Ws17Item {
        id: 1846,
        status: ItemStatus::Blocked,
        evidence: "production_acceptance_criteria",
        gap: "run on user Vega 7 PC",
    },
    Ws17Item {
        id: 1847,
        status: ItemStatus::Partial,
        evidence: "web_acceptance_criteria",
        gap: "formalize browser acceptance bench",
    },
    Ws17Item {
        id: 1848,
        status: ItemStatus::Model,
        evidence: "optimization_backlog",
        gap: "feed from real profiles",
    },
    Ws17Item {
        id: 1849,
        status: ItemStatus::Model,
        evidence: "ResourceLedger::verify_cleanup",
        gap: "scene/job teardown hooks",
    },
    Ws17Item {
        id: 1850,
        status: ItemStatus::Blocked,
        evidence: "BaselineRecord::validate",
        gap: "baselines need user-PC measured runs",
    },
];

// ------------------------------------------- RM-1801 budgets

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformanceBudgets {
    pub startup_ms: u64,
    pub scene_load_ms: u64,
    pub viewport_frame_ms: u64,
    pub script_ms: u64,
    pub animation_ms: u64,
    pub render_frame_ms: u64,
    pub web_frame_ms: u64,
}

/// Budgets are targets to judge measurements against,
/// never measurements themselves.
pub fn performance_budgets() -> PerformanceBudgets {
    PerformanceBudgets {
        startup_ms: 2000,
        scene_load_ms: 1000,
        viewport_frame_ms: 16,
        script_ms: 8,
        animation_ms: 4,
        render_frame_ms: 33,
        web_frame_ms: 16,
    }
}

impl PerformanceBudgets {
    pub fn lines(&self) -> Vec<(&'static str, u64)> {
        vec![
            ("startup", self.startup_ms),
            ("scene_load", self.scene_load_ms),
            ("viewport", self.viewport_frame_ms),
            ("script", self.script_ms),
            ("animation", self.animation_ms),
            ("render", self.render_frame_ms),
            ("web", self.web_frame_ms),
        ]
    }

    pub fn check(&self, line: &str, measured_ms: u64) -> Ws17Result<bool> {
        self.lines()
            .iter()
            .find(|(name, _)| *name == line)
            .map(|(_, budget)| measured_ms <= *budget)
            .ok_or_else(|| invalid(format!("unknown budget line {line}")))
    }
}

// ------------------------------------------- RM-1802 benchmark suite

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchCase {
    pub name: &'static str,
    pub area: &'static str,
    pub warmup_runs: u32,
    pub measured_runs: u32,
}

pub fn benchmark_suite() -> Vec<BenchCase> {
    [
        ("scene-load", "scene"),
        ("rig-eval", "rig"),
        ("animation-sample", "animation"),
        ("physics-step", "physics"),
        ("renderer-frame", "renderer"),
        ("web-playback", "web"),
    ]
    .iter()
    .map(|(name, area)| BenchCase {
        name,
        area,
        warmup_runs: 5,
        measured_runs: 60,
    })
    .collect()
}

/// Repeatability judge: coefficient of variation of the
/// samples must stay under 10% for a bench to be trusted.
pub fn repeatability_judge(samples_ms: &[u64]) -> Ws17Result<bool> {
    if samples_ms.len() < 5 {
        return Err(invalid("repeatability needs at least 5 samples"));
    }
    let mean = samples_ms.iter().sum::<u64>() / samples_ms.len() as u64;
    if mean == 0 {
        return Err(invalid("samples must be positive"));
    }
    let variance = samples_ms
        .iter()
        .map(|s| {
            let diff = i128::from(*s) - i128::from(mean);
            (diff * diff) as u128
        })
        .sum::<u128>()
        / samples_ms.len() as u128;
    // stddev <= mean/10  <=>  variance <= (mean/10)^2
    let limit = u128::from(mean / 10).pow(2).max(1);
    Ok(variance <= limit)
}

// --------------------------------- RM-1803 profiling / RM-1804 passes

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhaseBreakdown {
    pub phases_ms: BTreeMap<String, u64>,
}

impl PhaseBreakdown {
    pub fn record(&mut self, phase: &str, ms: u64) {
        *self.phases_ms.entry(phase.to_string()).or_insert(0) += ms;
    }

    pub fn total_ms(&self) -> u64 {
        self.phases_ms.values().sum()
    }

    /// Hottest phase first, ties by name: the optimization
    /// backlog order.
    pub fn hottest(&self) -> Vec<(String, u64)> {
        let mut phases: Vec<(String, u64)> = self
            .phases_ms
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        phases.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        phases
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassTimingRecord {
    pub pass: String,
    pub gpu_ms: Option<u64>,
    /// False when timestamp queries are unavailable; the
    /// record says so instead of inventing a number.
    pub timestamps_supported: bool,
}

impl PassTimingRecord {
    pub fn validate(&self) -> Ws17Result<()> {
        if self.timestamps_supported && self.gpu_ms.is_none() {
            return Err(invalid("supported timestamps must carry a value"));
        }
        if !self.timestamps_supported && self.gpu_ms.is_some() {
            return Err(invalid(
                "unsupported timestamps must not carry a GPU number",
            ));
        }
        Ok(())
    }
}

// ------------------------------------------- RM-1805 resource reuse

/// Bounded reuse pool plan for GPU buffers/textures/
/// pipelines/bind groups across frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReusePool {
    pub kind: &'static str,
    pub capacity: usize,
    idle: Vec<u64>, // sizes, most recent last
}

impl ReusePool {
    pub fn new(kind: &'static str, capacity: usize) -> Self {
        Self {
            kind,
            capacity: capacity.max(1),
            idle: Vec::new(),
        }
    }

    /// Acquire a pooled resource of at least `size`, or
    /// None when the caller must allocate.
    pub fn acquire(&mut self, size: u64) -> Option<u64> {
        let pos = self
            .idle
            .iter()
            .enumerate()
            .filter(|(_, s)| **s >= size)
            .min_by_key(|(_, s)| **s)
            .map(|(i, _)| i)?;
        Some(self.idle.remove(pos))
    }

    /// Release back to the pool; returns true when pooled,
    /// false when the pool is full and it must be freed.
    pub fn release(&mut self, size: u64) -> bool {
        if self.idle.len() >= self.capacity {
            return false;
        }
        self.idle.push(size);
        true
    }

    pub fn idle_count(&self) -> usize {
        self.idle.len()
    }
}

// ------------------------------ RM-1806 culling / RM-1836 scene query

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aabb {
    pub min: (i64, i64, i64),
    pub max: (i64, i64, i64),
}

impl Aabb {
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.0 <= other.max.0
            && other.min.0 <= self.max.0
            && self.min.1 <= other.max.1
            && other.min.1 <= self.max.1
            && self.min.2 <= other.max.2
            && other.min.2 <= self.max.2
    }
}

/// Uniform spatial grid over entity AABBs for culling and
/// selection queries in large scenes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpatialGrid {
    pub cell_size: i64,
    entities: Vec<(String, Aabb)>,
}

impl SpatialGrid {
    pub fn new(cell_size: i64) -> Self {
        Self {
            cell_size: cell_size.max(1),
            entities: Vec::new(),
        }
    }

    pub fn insert(&mut self, entity: &str, bounds: Aabb) {
        self.entities.push((entity.to_string(), bounds));
    }

    /// Entities whose bounds intersect the query box
    /// (frustum culling / marquee selection), sorted.
    pub fn query_aabb(&self, query: &Aabb) -> Vec<String> {
        let mut hits: Vec<String> = self
            .entities
            .iter()
            .filter(|(_, bounds)| bounds.intersects(query))
            .map(|(entity, _)| entity.clone())
            .collect();
        hits.sort();
        hits
    }

    /// Entities whose center is within `radius` of `center`
    /// (squared-distance, integer math).
    pub fn query_radius(&self, center: (i64, i64, i64), radius: i64) -> Vec<String> {
        let limit = radius.saturating_mul(radius);
        let mut hits: Vec<String> = self
            .entities
            .iter()
            .filter(|(_, bounds)| {
                let c = (
                    (bounds.min.0 + bounds.max.0) / 2,
                    (bounds.min.1 + bounds.max.1) / 2,
                    (bounds.min.2 + bounds.max.2) / 2,
                );
                let d = (c.0 - center.0).pow(2) + (c.1 - center.1).pow(2) + (c.2 - center.2).pow(2);
                d <= limit
            })
            .map(|(entity, _)| entity.clone())
            .collect();
        hits.sort();
        hits
    }
}

// --------------------------- RM-1807 instancing / RM-1831/1832 draws

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawItem {
    pub mesh: String,
    pub material: String,
    pub instances: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub mesh: String,
    pub material: String,
    pub instances: u32,
    pub draws: u32,
}

/// Group repeated mesh+material into instanced batches.
pub fn plan_batches(items: &[DrawItem]) -> Vec<Batch> {
    let mut grouped: BTreeMap<(String, String), u32> = BTreeMap::new();
    for item in items {
        *grouped
            .entry((item.mesh.clone(), item.material.clone()))
            .or_insert(0) += item.instances;
    }
    grouped
        .into_iter()
        .map(|((mesh, material), instances)| Batch {
            mesh,
            material,
            instances,
            draws: 1,
        })
        .collect()
}

/// Sort draws to minimize state changes: material first,
/// then mesh.
pub fn sort_batches(batches: &mut [Batch]) {
    batches.sort_by(|a, b| {
        a.material
            .cmp(&b.material)
            .then_with(|| a.mesh.cmp(&b.mesh))
    });
}

pub fn count_state_changes(batches: &[Batch]) -> u32 {
    batches
        .windows(2)
        .filter(|w| w[0].material != w[1].material || w[0].mesh != w[1].mesh)
        .count() as u32
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawCallReport {
    pub draws_before: u32,
    pub draws_after: u32,
    pub instances: u32,
    pub state_changes: u32,
}

pub fn draw_call_report(items: &[DrawItem]) -> DrawCallReport {
    let mut batches = plan_batches(items);
    sort_batches(&mut batches);
    DrawCallReport {
        draws_before: items.iter().map(|i| i.instances).sum(),
        draws_after: batches.iter().map(|b| b.draws).sum(),
        instances: batches.iter().map(|b| b.instances).sum(),
        state_changes: count_state_changes(&batches),
    }
}

// ------------------------------------------- RM-1808 LOD selection

/// LOD level from distance thresholds (ascending);
/// beyond the last threshold the coarsest level wins.
pub fn select_lod(distance_m: u64, thresholds_m: &[u64]) -> usize {
    thresholds_m
        .iter()
        .position(|threshold| distance_m < *threshold)
        .unwrap_or(thresholds_m.len())
}

/// Animation LOD: sample stride grows with distance.
pub fn anim_lod_stride(distance_m: u64) -> u32 {
    match distance_m {
        0..=10 => 1,
        11..=30 => 2,
        31..=80 => 4,
        _ => 8,
    }
}

// ------------------------------------------- RM-1809 streaming

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingRange {
    pub asset: String,
    pub center_m: u64,
    pub radius_m: u64,
    pub bytes: u64,
}

/// Assets to load for a camera position, nearest first,
/// within a byte budget; the rest stay unloaded.
pub fn plan_stream_loads(
    ranges: &[StreamingRange],
    camera_m: u64,
    byte_budget: u64,
) -> Vec<String> {
    let mut candidates: Vec<&StreamingRange> = ranges
        .iter()
        .filter(|r| camera_m.abs_diff(r.center_m) <= r.radius_m)
        .collect();
    candidates.sort_by_key(|r| camera_m.abs_diff(r.center_m));
    let mut loads = Vec::new();
    let mut spent = 0u64;
    for range in candidates {
        if spent.saturating_add(range.bytes) <= byte_budget {
            spent += range.bytes;
            loads.push(range.asset.clone());
        }
    }
    loads
}

// --------------------------------- RM-1810 memory / RM-1811 allocs

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudgets {
    pub meshes_mb: u64,
    pub textures_mb: u64,
    pub animation_mb: u64,
    pub physics_mb: u64,
    pub caches_mb: u64,
}

impl MemoryBudgets {
    pub fn total_mb(&self) -> u64 {
        self.meshes_mb + self.textures_mb + self.animation_mb + self.physics_mb + self.caches_mb
    }

    /// Over-budget categories, named.
    pub fn check(&self, usage: &MemoryBudgets) -> Vec<&'static str> {
        let mut over = Vec::new();
        for (name, used, budget) in [
            ("meshes", usage.meshes_mb, self.meshes_mb),
            ("textures", usage.textures_mb, self.textures_mb),
            ("animation", usage.animation_mb, self.animation_mb),
            ("physics", usage.physics_mb, self.physics_mb),
            ("caches", usage.caches_mb, self.caches_mb),
        ] {
            if used > budget {
                over.push(name);
            }
        }
        over
    }
}

/// Allocation tracker: live allocations by site; sites
/// still live at session end are leak suspects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllocTracker {
    live: BTreeMap<String, (u64, u64)>, // site -> (count, bytes)
}

impl AllocTracker {
    pub fn alloc(&mut self, site: &str, bytes: u64) {
        let entry = self.live.entry(site.to_string()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += bytes;
    }

    pub fn free(&mut self, site: &str, bytes: u64) {
        if let Some(entry) = self.live.get_mut(site) {
            entry.0 = entry.0.saturating_sub(1);
            entry.1 = entry.1.saturating_sub(bytes);
        }
    }

    pub fn leaks(&self) -> Vec<(String, u64, u64)> {
        self.live
            .iter()
            .filter(|(_, (count, _))| *count > 0)
            .map(|(site, (count, bytes))| (site.clone(), *count, *bytes))
            .collect()
    }
}

// --------------------------- RM-1812 threading / RM-1813 parallel

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerPoolPlan {
    pub workers: u32,
    pub queue_capacity: u32,
}

/// Bounded pool: workers clamped to cores, queue bounded
/// so producers get backpressure instead of unbounded RAM.
pub fn worker_pool_plan(cores: u32, requested_workers: u32) -> WorkerPoolPlan {
    let workers = requested_workers.max(1).min(cores.max(1));
    WorkerPoolPlan {
        workers,
        queue_capacity: workers * 64,
    }
}

/// Deterministic contiguous partition of `items` into
/// `parts` ranges; same input, same ranges, every run.
pub fn partition_ranges(items: u64, parts: u32) -> Vec<(u64, u64)> {
    if parts == 0 || items == 0 {
        return Vec::new();
    }
    let parts = u64::from(parts).min(items);
    let base = items / parts;
    let extra = items % parts;
    let mut ranges = Vec::new();
    let mut start = 0u64;
    for i in 0..parts {
        let len = base + if i < extra { 1 } else { 0 };
        ranges.push((start, start + len));
        start += len;
    }
    ranges
}

/// Weighted partition: greedy longest-processing-time
/// assignment, deterministic tie-breaking by index.
pub fn partition_weighted(weights: &[u64], parts: u32) -> Vec<Vec<usize>> {
    if parts == 0 {
        return Vec::new();
    }
    let mut buckets: Vec<(u64, Vec<usize>)> = (0..parts).map(|_| (0, Vec::new())).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|a, b| weights[*b].cmp(&weights[*a]).then_with(|| a.cmp(b)));
    for index in order {
        let bucket = buckets
            .iter_mut()
            .min_by(|a, b| a.0.cmp(&b.0))
            .expect("parts > 0");
        bucket.0 += weights[index];
        bucket.1.push(index);
    }
    buckets.into_iter().map(|(_, items)| items).collect()
}

/// Parallel waves over independent tasks (anim/physics/
/// render-prep): tasks in a wave have no interdependency.
pub fn plan_waves(deps: &BTreeMap<String, Vec<String>>) -> Ws17Result<Vec<Vec<String>>> {
    let mut done: Vec<String> = Vec::new();
    let mut waves = Vec::new();
    while done.len() < deps.len() {
        let mut wave: Vec<String> = deps
            .keys()
            .filter(|task| !done.contains(task))
            .filter(|task| {
                deps[*task]
                    .iter()
                    .all(|need| done.contains(need) || !deps.contains_key(need))
            })
            .cloned()
            .collect();
        if wave.is_empty() {
            return Err(invalid("dependency cycle in parallel plan"));
        }
        wave.sort();
        done.extend(wave.iter().cloned());
        waves.push(wave);
    }
    Ok(waves)
}

// ------------------------------------------- RM-1814 VM budget

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmBudget {
    pub max_instructions_per_frame: u64,
    pub opcode_counts: BTreeMap<String, u64>,
}

impl VmBudget {
    pub fn new(max_instructions_per_frame: u64) -> Self {
        Self {
            max_instructions_per_frame,
            opcode_counts: BTreeMap::new(),
        }
    }

    pub fn record(&mut self, opcode: &str, count: u64) {
        *self.opcode_counts.entry(opcode.to_string()).or_insert(0) += count;
    }

    pub fn total(&self) -> u64 {
        self.opcode_counts.values().sum()
    }

    pub fn within_budget(&self) -> bool {
        self.total() <= self.max_instructions_per_frame
    }

    pub fn hot_opcodes(&self, top: usize) -> Vec<(String, u64)> {
        let mut opcodes: Vec<(String, u64)> = self
            .opcode_counts
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        opcodes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        opcodes.truncate(top);
        opcodes
    }
}

// ------------------------------------------- RM-1815 keyframe index

/// Sorted keyframe times with hint + binary-search lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyframeIndex {
    pub times_ms: Vec<u64>,
}

impl KeyframeIndex {
    pub fn new(mut times_ms: Vec<u64>) -> Ws17Result<Self> {
        times_ms.sort_unstable();
        times_ms.dedup();
        if times_ms.is_empty() {
            return Err(invalid("keyframe index needs at least one key"));
        }
        Ok(Self { times_ms })
    }

    /// Index of the key at or before `time_ms` (clamped).
    pub fn lookup(&self, time_ms: u64) -> usize {
        match self.times_ms.binary_search(&time_ms) {
            Ok(index) => index,
            Err(0) => 0,
            Err(index) => index - 1,
        }
    }

    /// Interpolation span (from, to, fraction milli).
    pub fn span(&self, time_ms: u64) -> (usize, usize, u64) {
        let from = self.lookup(time_ms);
        let to = (from + 1).min(self.times_ms.len() - 1);
        if from == to {
            return (from, to, 0);
        }
        let span = self.times_ms[to] - self.times_ms[from];
        let fraction = if span == 0 {
            0
        } else {
            (time_ms.saturating_sub(self.times_ms[from])) * 1000 / span
        };
        (from, to, fraction.min(1000))
    }
}

// ------------------------------------------- RM-1816 skinning

/// Skinning cost model: vertices x influences.
pub fn skinning_cost(vertices: u64, influences: u32) -> u64 {
    vertices.saturating_mul(u64::from(influences))
}

/// Prune influences below a weight threshold (milli),
/// keeping at least the strongest one.
pub fn prune_influences(weights_milli: &[u32], threshold_milli: u32) -> Vec<usize> {
    let mut kept: Vec<usize> = weights_milli
        .iter()
        .enumerate()
        .filter(|(_, w)| **w >= threshold_milli)
        .map(|(i, _)| i)
        .collect();
    if kept.is_empty() {
        if let Some((strongest, _)) = weights_milli.iter().enumerate().max_by_key(|(_, w)| **w) {
            kept.push(strongest);
        }
    }
    kept
}

/// Bone palette packing: bones actually referenced,
/// remapped to a compact palette.
pub fn pack_bone_palette(referenced_bones: &[u32]) -> BTreeMap<u32, u32> {
    let mut bones = referenced_bones.to_vec();
    bones.sort_unstable();
    bones.dedup();
    bones
        .into_iter()
        .enumerate()
        .map(|(slot, bone)| (bone, slot as u32))
        .collect()
}

// ------------------------------------------- RM-1817 physics cost

/// Broadphase candidate pairs from AABB overlap.
pub fn broadphase_pairs(boxes: &[Aabb]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            if a.intersects(b) {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

/// Simulation cost model across solver/cloth/particles.
pub fn sim_cost(bodies: u64, contacts: u64, cloth_vertices: u64, particles: u64) -> u64 {
    bodies * 10 + contacts * 5 + cloth_vertices * 2 + particles
}

// --------------------------- RM-1818 textures / RM-1819 shaders

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormatClass {
    Rgba8,
    Bc7,
    Etc2,
    Astc,
}

impl TextureFormatClass {
    /// Bytes per pixel x100 (compressed formats < 100).
    pub fn bytes_per_pixel_x100(self) -> u64 {
        match self {
            Self::Rgba8 => 400,
            Self::Bc7 | Self::Etc2 | Self::Astc => 100,
        }
    }
}

pub fn texture_bytes(width: u32, height: u32, format: TextureFormatClass, mips: bool) -> u64 {
    let base = u64::from(width) * u64::from(height) * format.bytes_per_pixel_x100() / 100;
    if mips {
        base + base / 3
    } else {
        base
    }
}

/// Choose the largest mip level that fits the byte budget
/// (level 0 = full size; higher = smaller).
pub fn fit_texture_budget(
    width: u32,
    height: u32,
    format: TextureFormatClass,
    budget_bytes: u64,
) -> u32 {
    let mut level = 0u32;
    loop {
        let w = (width >> level).max(1);
        let h = (height >> level).max(1);
        if texture_bytes(w, h, format, true) <= budget_bytes || (w == 1 && h == 1) {
            return level;
        }
        level += 1;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderVariantBudget {
    pub max_variants: u32,
}

impl ShaderVariantBudget {
    /// Variant count is the product of axis sizes; axes
    /// must be pruned when the product exceeds budget.
    pub fn variant_count(&self, axis_sizes: &[u32]) -> u64 {
        axis_sizes.iter().map(|s| u64::from(*s)).product()
    }

    pub fn check(&self, axis_sizes: &[u32]) -> bool {
        self.variant_count(axis_sizes) <= u64::from(self.max_variants)
    }
}

// ------------------------------------------- RM-1820 pipeline cache

/// Deterministic pipeline-cache key from shader source
/// hash + target + driver class. Persistence itself is
/// platform work.
pub fn pipeline_cache_key(shader_hash: &str, target: &str, driver: &str) -> String {
    format!("pipeline-cache/{target}/{driver}/{shader_hash}")
}

// ------------------------------------------- RM-1821 startup

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitPhase {
    Essential,
    Deferred,
    Lazy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupTask {
    pub name: &'static str,
    pub phase: InitPhase,
    pub cost_ms: u64,
}

/// Startup plan: essential cost is what the user waits
/// for; deferred/lazy work is named, not hidden.
pub fn plan_startup(tasks: &[StartupTask]) -> (u64, Vec<&'static str>) {
    let essential: u64 = tasks
        .iter()
        .filter(|t| t.phase == InitPhase::Essential)
        .map(|t| t.cost_ms)
        .sum();
    let deferred = tasks
        .iter()
        .filter(|t| t.phase != InitPhase::Essential)
        .map(|t| t.name)
        .collect();
    (essential, deferred)
}

// --------------------------- RM-1822 editor / RM-1823 web pacing

pub fn editor_frame_budget_ms(refresh_hz: u32) -> u64 {
    if refresh_hz == 0 {
        return 16;
    }
    (1000 / u64::from(refresh_hz)).max(1)
}

/// Web frame pacer: next frame deadline from the last
/// presented frame, dropping missed beats instead of
/// spiralling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramePacer {
    pub frame_ms: u64,
    pub last_presented_ms: u64,
}

impl FramePacer {
    pub fn new(fps: u32) -> Self {
        Self {
            frame_ms: editor_frame_budget_ms(fps),
            last_presented_ms: 0,
        }
    }

    pub fn next_deadline(&self, now_ms: u64) -> u64 {
        let mut deadline = self.last_presented_ms + self.frame_ms;
        while deadline <= now_ms {
            deadline += self.frame_ms;
        }
        deadline
    }
}

// ------------------------------------------- RM-1824/1845 profiles

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceClass {
    Laptop,
    Workstation,
    Ci,
    Mobile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceProfile {
    pub class: DeviceClass,
    pub memory_mb: u64,
    pub quality: &'static str,
    pub thermal_note: &'static str,
}

pub fn device_profile(class: DeviceClass) -> DeviceProfile {
    match class {
        DeviceClass::Laptop => DeviceProfile {
            class,
            memory_mb: 4096,
            quality: "review",
            thermal_note: "sustained renders throttle on thin laptops; cap workers",
        },
        DeviceClass::Workstation => DeviceProfile {
            class,
            memory_mb: 16384,
            quality: "final",
            thermal_note: "sustained final renders need airflow; monitor GPU temp",
        },
        DeviceClass::Ci => DeviceProfile {
            class,
            memory_mb: 8192,
            quality: "preview",
            thermal_note: "CI is proof/preview only, software rendering labelled",
        },
        DeviceClass::Mobile => DeviceProfile {
            class,
            memory_mb: 1024,
            quality: "preview",
            thermal_note: "mobile thermals cap sustained playback; tier down early",
        },
    }
}

pub fn named_profiles() -> Vec<DeviceProfile> {
    [
        DeviceClass::Laptop,
        DeviceClass::Workstation,
        DeviceClass::Ci,
        DeviceClass::Mobile,
    ]
    .iter()
    .map(|class| device_profile(*class))
    .collect()
}

/// RM-1842 thermal/power note for sustained workloads.
pub fn thermal_note(class: DeviceClass) -> &'static str {
    device_profile(class).thermal_note
}

// ------------------------------------------- RM-1825/1826 stress

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LargeSceneSpec {
    pub nodes: u64,
    pub assets: u64,
    pub seed: u64,
}

impl LargeSceneSpec {
    /// Seeded fixture spec: thousands of nodes/assets,
    /// deterministic from the seed. Materializing and
    /// running it is integrator work.
    pub fn generate(seed: u64) -> Self {
        let mut state = seed ^ 0x9e3779b97f4a7c15;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state >> 33
        };
        Self {
            nodes: 2000 + next() % 8000,
            assets: 500 + next() % 2000,
            seed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StressSpec {
    pub name: &'static str,
    pub scale: u64,
}

pub fn stress_spec_set() -> Vec<StressSpec> {
    vec![
        StressSpec {
            name: "rigs-100",
            scale: 100,
        },
        StressSpec {
            name: "particles-1m",
            scale: 1_000_000,
        },
        StressSpec {
            name: "timeline-10k-keys",
            scale: 10_000,
        },
        StressSpec {
            name: "nodes-10k",
            scale: 10_000,
        },
    ]
}

// --------------------------- RM-1827 regression / RM-1828 stats

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineMetadata {
    pub machine: String,
    pub gpu: String,
    pub driver: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegressionVerdict {
    pub pass: bool,
    pub regression_milli: i64,
    pub reason: String,
}

/// Regression gate: current p95 may exceed baseline p95
/// by at most the threshold; machine metadata is required
/// so numbers are never compared across unknown hardware.
pub fn regression_gate(
    baseline_p95_ms: u64,
    current_p95_ms: u64,
    threshold_milli: u64,
    machine: Option<&MachineMetadata>,
) -> RegressionVerdict {
    let Some(machine) = machine.filter(|m| !m.machine.trim().is_empty()) else {
        return RegressionVerdict {
            pass: false,
            regression_milli: 0,
            reason: "machine metadata required".to_string(),
        };
    };
    if baseline_p95_ms == 0 {
        return RegressionVerdict {
            pass: false,
            regression_milli: 0,
            reason: "baseline must be positive".to_string(),
        };
    }
    let regression_milli =
        ((current_p95_ms as i64 - baseline_p95_ms as i64) * 1000) / baseline_p95_ms as i64;
    let pass = regression_milli <= threshold_milli as i64;
    RegressionVerdict {
        pass,
        regression_milli,
        reason: format!(
            "{} on {}",
            if pass { "within" } else { "over" },
            machine.machine
        ),
    }
}

/// Frame-time percentiles and histogram, never just the
/// average.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameTimeStats {
    pub samples_ms: Vec<u64>,
}

impl FrameTimeStats {
    pub fn percentile(&self, pct: u32) -> Ws17Result<u64> {
        if self.samples_ms.is_empty() || pct > 100 {
            return Err(invalid("percentile needs samples and pct <= 100"));
        }
        let mut sorted = self.samples_ms.clone();
        sorted.sort_unstable();
        let rank = (u64::from(pct) * (sorted.len() as u64 - 1)) / 100;
        Ok(sorted[rank as usize])
    }

    pub fn mean_ms(&self) -> u64 {
        if self.samples_ms.is_empty() {
            return 0;
        }
        self.samples_ms.iter().sum::<u64>() / self.samples_ms.len() as u64
    }

    /// Histogram buckets: <=8, <=16, <=33, <=66, >66 ms.
    pub fn histogram(&self) -> [u64; 5] {
        let mut buckets = [0u64; 5];
        for sample in &self.samples_ms {
            let bucket = match *sample {
                0..=8 => 0,
                9..=16 => 1,
                17..=33 => 2,
                34..=66 => 3,
                _ => 4,
            };
            buckets[bucket] += 1;
        }
        buckets
    }
}

// --------------------------- RM-1829 readback / RM-1830 staging

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadbackRequest {
    pub id: u64,
    pub purpose: &'static str, // preview | thumbnail | verification
    pub bytes: u64,
}

/// Bounded async readback queue: producers get refusal,
/// not unbounded staging memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadbackQueue {
    pub capacity: usize,
    pending: Vec<ReadbackRequest>,
    next_id: u64,
}

impl ReadbackQueue {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            pending: Vec::new(),
            next_id: 1,
        }
    }

    pub fn submit(&mut self, purpose: &'static str, bytes: u64) -> Ws17Result<u64> {
        if self.pending.len() >= self.capacity {
            return Err(invalid("readback queue full"));
        }
        let id = self.next_id;
        self.next_id += 1;
        self.pending.push(ReadbackRequest { id, purpose, bytes });
        Ok(id)
    }

    pub fn complete(&mut self, id: u64) -> Option<ReadbackRequest> {
        let pos = self.pending.iter().position(|r| r.id == id)?;
        Some(self.pending.remove(pos))
    }
}

/// Staging-buffer ring for async uploads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagingRing {
    pub slot_bytes: u64,
    pub slots: usize,
    in_use: Vec<bool>,
    cursor: usize,
}

impl StagingRing {
    pub fn new(slot_bytes: u64, slots: usize) -> Self {
        Self {
            slot_bytes,
            slots: slots.max(1),
            in_use: vec![false; slots.max(1)],
            cursor: 0,
        }
    }

    /// Next free slot, or None when every slot is in flight.
    pub fn acquire(&mut self) -> Option<usize> {
        for offset in 0..self.slots {
            let slot = (self.cursor + offset) % self.slots;
            if !self.in_use[slot] {
                self.in_use[slot] = true;
                self.cursor = (slot + 1) % self.slots;
                return Some(slot);
            }
        }
        None
    }

    pub fn release(&mut self, slot: usize) {
        if slot < self.slots {
            self.in_use[slot] = false;
        }
    }
}

// --------------------------- RM-1833 UI / RM-1834/1835 effect tiers

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiElement {
    pub kind: &'static str, // text | overlay | panel
    pub atlas: String,
}

/// Batch text/overlay/UI by kind + atlas.
pub fn plan_ui_batches(elements: &[UiElement]) -> Vec<(String, u32)> {
    let mut grouped: BTreeMap<String, u32> = BTreeMap::new();
    for element in elements {
        *grouped
            .entry(format!("{}:{}", element.kind, element.atlas))
            .or_insert(0) += 1;
    }
    grouped.into_iter().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTier {
    Full,
    Reduced,
    Minimal,
    Off,
}

/// Particle/effect tier from frame budget headroom.
pub fn effect_tier(frame_ms: u64, budget_ms: u64) -> EffectTier {
    if budget_ms == 0 {
        return EffectTier::Off;
    }
    match frame_ms * 100 / budget_ms {
        0..=50 => EffectTier::Full,
        51..=80 => EffectTier::Reduced,
        81..=100 => EffectTier::Minimal,
        _ => EffectTier::Off,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothHairBudget {
    pub cloth_vertices: u64,
    pub hair_strands: u64,
    pub fallback: &'static str,
}

/// Graceful fallback ladder: full sim -> reduced ->
/// baked/keyframed, named at each step.
pub fn cloth_hair_fallback(frame_ms: u64, budget_ms: u64) -> ClothHairBudget {
    match effect_tier(frame_ms, budget_ms) {
        EffectTier::Full => ClothHairBudget {
            cloth_vertices: 10_000,
            hair_strands: 5_000,
            fallback: "full simulation",
        },
        EffectTier::Reduced => ClothHairBudget {
            cloth_vertices: 4_000,
            hair_strands: 2_000,
            fallback: "reduced simulation",
        },
        EffectTier::Minimal => ClothHairBudget {
            cloth_vertices: 1_000,
            hair_strands: 500,
            fallback: "guide hairs only",
        },
        EffectTier::Off => ClothHairBudget {
            cloth_vertices: 0,
            hair_strands: 0,
            fallback: "baked/keyframed, no live sim",
        },
    }
}

// --------------------------- RM-1837 IO / RM-1838 cache warming

/// Parallel asset IO chunks covering `total_bytes`.
pub fn plan_io_chunks(total_bytes: u64, chunk_bytes: u64) -> Ws17Result<Vec<(u64, u64)>> {
    if chunk_bytes == 0 {
        return Err(invalid("chunk_bytes must be positive"));
    }
    let mut chunks = Vec::new();
    let mut start = 0u64;
    while start < total_bytes {
        let end = start.saturating_add(chunk_bytes).min(total_bytes);
        chunks.push((start, end));
        start = end;
    }
    Ok(chunks)
}

/// Cache-warming plan: most-recently-used keys first,
/// within a byte budget.
pub fn warming_plan(recent: &[(String, u64)], byte_budget: u64) -> Vec<String> {
    let mut plan = Vec::new();
    let mut spent = 0u64;
    for (key, bytes) in recent {
        if spent.saturating_add(*bytes) <= byte_budget {
            spent += bytes;
            plan.push(key.clone());
        }
    }
    plan
}

// --------------------------- RM-1839/1840 build + binary tracking

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildTimeRecord {
    pub target: String,
    pub seconds: u64,
    pub commit: String,
}

impl BuildTimeRecord {
    pub fn validate(&self) -> Ws17Result<()> {
        if self.target.trim().is_empty() || self.commit.trim().is_empty() {
            return Err(invalid("build record needs target and commit"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinarySizeRecord {
    pub artifact: String,
    pub bytes: u64,
    pub commit: String,
}

/// Signed size delta in milli-percent; growth beyond the
/// threshold is a review gate, not a silent surprise.
pub fn binary_size_delta(before_bytes: u64, after_bytes: u64) -> i64 {
    if before_bytes == 0 {
        return 0;
    }
    ((after_bytes as i64 - before_bytes as i64) * 100_000) / before_bytes as i64
}

// ------------------------------------------- RM-1841 WASM limits

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasmBudget {
    pub max_bundle_bytes: u64,
    pub max_memory_mb: u64,
    pub max_startup_ms: u64,
}

pub fn wasm_budget() -> WasmBudget {
    WasmBudget {
        max_bundle_bytes: 8 * 1024 * 1024,
        max_memory_mb: 256,
        max_startup_ms: 3000,
    }
}

pub fn wasm_budget_judge(
    budget: &WasmBudget,
    bundle_bytes: u64,
    memory_mb: u64,
    startup_ms: u64,
) -> Vec<&'static str> {
    let mut over = Vec::new();
    if bundle_bytes > budget.max_bundle_bytes {
        over.push("bundle");
    }
    if memory_mb > budget.max_memory_mb {
        over.push("memory");
    }
    if startup_ms > budget.max_startup_ms {
        over.push("startup");
    }
    over
}

// ------------------------------------------- RM-1843 quality tiers

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityTier {
    Preview,
    Review,
    Final,
    Archival,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualitySettings {
    pub tier: QualityTier,
    pub scale_percent: u32,
    pub samples: u32,
    pub shadow_map_px: u32,
}

/// Quality tiers mapped to measurable settings.
pub fn quality_settings(tier: QualityTier) -> QualitySettings {
    match tier {
        QualityTier::Preview => QualitySettings {
            tier,
            scale_percent: 25,
            samples: 1,
            shadow_map_px: 512,
        },
        QualityTier::Review => QualitySettings {
            tier,
            scale_percent: 50,
            samples: 4,
            shadow_map_px: 1024,
        },
        QualityTier::Final => QualitySettings {
            tier,
            scale_percent: 100,
            samples: 16,
            shadow_map_px: 2048,
        },
        QualityTier::Archival => QualitySettings {
            tier,
            scale_percent: 100,
            samples: 64,
            shadow_map_px: 4096,
        },
    }
}

/// Scale quality down when frame time exceeds budget;
/// never silently below Preview.
pub fn quality_scaler(current: QualityTier, frame_ms: u64, budget_ms: u64) -> QualityTier {
    if frame_ms <= budget_ms {
        return current;
    }
    match current {
        QualityTier::Archival => QualityTier::Final,
        QualityTier::Final => QualityTier::Review,
        QualityTier::Review | QualityTier::Preview => QualityTier::Preview,
    }
}

// ------------------------------------------- RM-1844 capability matrix

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityEntry {
    pub device: String,
    pub browser: Option<String>,
    pub webgpu: bool,
    pub webgl2: bool,
    pub measured: bool,
}

impl CapabilityEntry {
    /// Entries must come from real devices/browsers; an
    /// unmeasured entry is a placeholder, labelled as such.
    pub fn validate(&self) -> Ws17Result<()> {
        if self.device.trim().is_empty() {
            return Err(invalid("capability entry needs a device"));
        }
        if !self.measured {
            return Err(Ws17Error::BlockedHardware(format!(
                "{} capability not measured on a real device",
                self.device
            )));
        }
        Ok(())
    }
}

// ------------------------------------------- RM-1846/1847 acceptance

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptanceCriteria {
    pub name: &'static str,
    pub checks: Vec<&'static str>,
    pub blocked_reason: Option<&'static str>,
}

pub fn production_acceptance_criteria() -> AcceptanceCriteria {
    AcceptanceCriteria {
        name: "3d-production-acceptance-benchmark",
        checks: vec![
            "scene load within budget",
            "viewport p95 within budget",
            "render frame p95 within budget",
            "memory within profile budget",
            "golden frame statistics unchanged",
        ],
        blocked_reason: Some("run on user Vega 7 PC; CI software numbers do not count"),
    }
}

pub fn web_acceptance_criteria() -> AcceptanceCriteria {
    AcceptanceCriteria {
        name: "web-playback-acceptance-benchmark",
        checks: vec![
            "wasm bundle within budget",
            "first frame within startup budget",
            "playback p95 within web frame budget",
            "Bangla captions shaped correctly",
            "fallback tier labelled honestly",
        ],
        blocked_reason: None,
    }
}

// ------------------------------------------- RM-1848 backlog

/// Optimization backlog derived from a phase profile:
/// hottest phases first, each with its share in milli.
pub fn optimization_backlog(breakdown: &PhaseBreakdown) -> Vec<(String, u64)> {
    let total = breakdown.total_ms().max(1);
    breakdown
        .hottest()
        .into_iter()
        .map(|(phase, ms)| (phase, ms * 1000 / total))
        .collect()
}

// ------------------------------------------- RM-1849 cleanup

/// Resource ledger: everything acquired must be released
/// by scene/job completion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourceLedger {
    live: BTreeMap<String, u64>,
}

impl ResourceLedger {
    pub fn acquire(&mut self, resource: &str) {
        *self.live.entry(resource.to_string()).or_insert(0) += 1;
    }

    pub fn release(&mut self, resource: &str) {
        if let Some(count) = self.live.get_mut(resource) {
            *count = count.saturating_sub(1);
        }
    }

    /// Leaked resources after teardown, named.
    pub fn verify_cleanup(&self) -> Vec<String> {
        self.live
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(resource, count)| format!("{resource} x{count}"))
            .collect()
    }
}

// ------------------------------------------- RM-1850 baselines

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineRecord {
    pub case: String,
    pub p95_ms: u64,
    pub machine: String,
    pub commit: String,
    pub measured: bool,
}

impl BaselineRecord {
    /// Never claim performance without evidence: a baseline
    /// without a named machine, commit and measured flag
    /// is refused.
    pub fn validate(&self) -> Ws17Result<String> {
        if !self.measured || self.machine.trim().is_empty() || self.commit.trim().is_empty() {
            return Err(Ws17Error::BlockedHardware(format!(
                "baseline {} lacks measured evidence",
                self.case
            )));
        }
        Ok(format!(
            "{} p95 {}ms on {} at {}",
            self.case, self.p95_ms, self.machine, self.commit
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_all_ws17_items() {
        assert_eq!(WS17_ITEMS.len(), 50);
        let mut ids: Vec<u32> = WS17_ITEMS.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, (1801..=1850).collect::<Vec<_>>());
        let blocked: Vec<u32> = WS17_ITEMS
            .iter()
            .filter(|i| i.status == ItemStatus::Blocked)
            .map(|i| i.id)
            .collect();
        assert_eq!(blocked, vec![1824, 1844, 1846, 1850]);
        assert!(WS17_ITEMS
            .iter()
            .all(|i| !i.evidence.is_empty() && !i.gap.is_empty()));
    }

    #[test]
    fn budgets_bench_profiling_pass_timing() {
        let budgets = performance_budgets();
        assert_eq!(budgets.lines().len(), 7);
        assert!(budgets.check("viewport", 16).unwrap());
        assert!(!budgets.check("viewport", 17).unwrap());
        assert!(budgets.check("nope", 1).is_err());

        assert_eq!(benchmark_suite().len(), 6);
        assert!(repeatability_judge(&[100, 101, 99, 100, 102]).unwrap());
        assert!(!repeatability_judge(&[100, 200, 50, 300, 10]).unwrap());
        assert!(repeatability_judge(&[100]).is_err());

        let mut breakdown = PhaseBreakdown::default();
        breakdown.record("render", 30);
        breakdown.record("anim", 10);
        breakdown.record("render", 10);
        assert_eq!(breakdown.total_ms(), 50);
        assert_eq!(breakdown.hottest()[0], ("render".to_string(), 40));
        assert_eq!(optimization_backlog(&breakdown)[0].1, 800);

        PassTimingRecord {
            pass: "shadow".into(),
            gpu_ms: Some(3),
            timestamps_supported: true,
        }
        .validate()
        .unwrap();
        assert!(PassTimingRecord {
            pass: "shadow".into(),
            gpu_ms: Some(3),
            timestamps_supported: false,
        }
        .validate()
        .is_err());
    }

    #[test]
    fn reuse_culling_instancing_lod_streaming() {
        let mut pool = ReusePool::new("buffer", 2);
        assert_eq!(pool.acquire(100), None);
        assert!(pool.release(128));
        assert!(pool.release(256));
        assert!(!pool.release(512));
        assert_eq!(pool.acquire(100), Some(128));
        assert_eq!(pool.idle_count(), 1);

        let mut grid = SpatialGrid::new(10);
        grid.insert(
            "fox",
            Aabb {
                min: (0, 0, 0),
                max: (2, 2, 2),
            },
        );
        grid.insert(
            "tree",
            Aabb {
                min: (50, 0, 50),
                max: (52, 5, 52),
            },
        );
        let view = Aabb {
            min: (-5, -5, -5),
            max: (10, 10, 10),
        };
        assert_eq!(grid.query_aabb(&view), vec!["fox".to_string()]);
        assert_eq!(grid.query_radius((1, 1, 1), 5), vec!["fox".to_string()]);

        let items = vec![
            DrawItem {
                mesh: "bulb".into(),
                material: "leaf".into(),
                instances: 500,
            },
            DrawItem {
                mesh: "bulb".into(),
                material: "leaf".into(),
                instances: 300,
            },
            DrawItem {
                mesh: "rock".into(),
                material: "stone".into(),
                instances: 10,
            },
        ];
        let report = draw_call_report(&items);
        assert_eq!(report.draws_before, 810);
        assert_eq!(report.draws_after, 2);
        assert_eq!(report.instances, 810);

        assert_eq!(select_lod(5, &[10, 30, 80]), 0);
        assert_eq!(select_lod(50, &[10, 30, 80]), 2);
        assert_eq!(select_lod(500, &[10, 30, 80]), 3);
        assert_eq!(anim_lod_stride(5), 1);
        assert_eq!(anim_lod_stride(100), 8);

        let ranges = vec![
            StreamingRange {
                asset: "near".into(),
                center_m: 10,
                radius_m: 20,
                bytes: 100,
            },
            StreamingRange {
                asset: "far".into(),
                center_m: 500,
                radius_m: 20,
                bytes: 100,
            },
            StreamingRange {
                asset: "mid".into(),
                center_m: 25,
                radius_m: 20,
                bytes: 100,
            },
        ];
        assert_eq!(
            plan_stream_loads(&ranges, 12, 150),
            vec!["near".to_string()]
        );
    }

    #[test]
    fn memory_alloc_threading_parallel() {
        let budgets = MemoryBudgets {
            meshes_mb: 512,
            textures_mb: 1024,
            animation_mb: 128,
            physics_mb: 128,
            caches_mb: 256,
        };
        assert_eq!(budgets.total_mb(), 2048);
        let usage = MemoryBudgets {
            textures_mb: 2048,
            ..budgets
        };
        assert_eq!(budgets.check(&usage), vec!["textures"]);

        let mut tracker = AllocTracker::default();
        tracker.alloc("scene", 100);
        tracker.alloc("cache", 50);
        tracker.free("scene", 100);
        assert_eq!(tracker.leaks(), vec![("cache".to_string(), 1, 50)]);

        assert_eq!(worker_pool_plan(6, 32).workers, 6);
        assert_eq!(worker_pool_plan(6, 0).workers, 1);
        assert_eq!(partition_ranges(10, 3), vec![(0, 4), (4, 7), (7, 10)]);
        let buckets = partition_weighted(&[10, 1, 1, 1], 2);
        assert_eq!(buckets.len(), 2);
        assert!(buckets.iter().any(|b| b.contains(&0)));

        let mut deps = BTreeMap::new();
        deps.insert("anim".to_string(), Vec::new());
        deps.insert("physics".to_string(), Vec::new());
        deps.insert(
            "render-prep".to_string(),
            vec!["anim".to_string(), "physics".to_string()],
        );
        let waves = plan_waves(&deps).unwrap();
        assert_eq!(waves.len(), 2);
        assert_eq!(waves[0].len(), 2);
    }

    #[test]
    fn kernels_vm_keyframes_skinning_physics() {
        let mut vm = VmBudget::new(1000);
        vm.record("call", 600);
        vm.record("load", 300);
        assert!(vm.within_budget());
        assert_eq!(vm.hot_opcodes(1)[0].0, "call");
        vm.record("call", 200);
        assert!(!vm.within_budget());

        let index = KeyframeIndex::new(vec![0, 100, 300, 600]).unwrap();
        assert_eq!(index.lookup(250), 1);
        assert_eq!(index.lookup(0), 0);
        assert_eq!(index.span(200), (1, 2, 500));

        assert_eq!(skinning_cost(1000, 4), 4000);
        assert_eq!(prune_influences(&[700, 200, 50, 50], 100), vec![0, 1]);
        assert_eq!(prune_influences(&[10, 20], 100), vec![1]);
        let palette = pack_bone_palette(&[7, 3, 7, 9]);
        assert_eq!(palette.len(), 3);
        assert_eq!(palette.get(&3), Some(&0));

        let boxes = vec![
            Aabb {
                min: (0, 0, 0),
                max: (2, 2, 2),
            },
            Aabb {
                min: (1, 1, 1),
                max: (3, 3, 3),
            },
            Aabb {
                min: (10, 10, 10),
                max: (12, 12, 12),
            },
        ];
        assert_eq!(broadphase_pairs(&boxes), vec![(0, 1)]);
        assert!(sim_cost(10, 5, 100, 1000) > 0);
    }

    #[test]
    fn texture_shader_cache_startup_pacing_profiles() {
        assert_eq!(
            texture_bytes(1024, 1024, TextureFormatClass::Rgba8, false),
            4_194_304
        );
        assert!(
            texture_bytes(1024, 1024, TextureFormatClass::Bc7, false)
                < texture_bytes(1024, 1024, TextureFormatClass::Rgba8, false)
        );
        assert_eq!(
            fit_texture_budget(1024, 1024, TextureFormatClass::Rgba8, 10_000_000),
            0
        );
        assert!(fit_texture_budget(1024, 1024, TextureFormatClass::Rgba8, 100_000) >= 2);

        let variants = ShaderVariantBudget { max_variants: 64 };
        assert_eq!(variants.variant_count(&[2, 4, 8]), 64);
        assert!(variants.check(&[2, 4, 8]));
        assert!(!variants.check(&[2, 4, 16]));

        assert!(pipeline_cache_key("abc", "vulkan", "radv").contains("abc"));

        let tasks = vec![
            StartupTask {
                name: "window",
                phase: InitPhase::Essential,
                cost_ms: 100,
            },
            StartupTask {
                name: "thumbnails",
                phase: InitPhase::Deferred,
                cost_ms: 500,
            },
            StartupTask {
                name: "plugins",
                phase: InitPhase::Lazy,
                cost_ms: 300,
            },
        ];
        let (essential, deferred) = plan_startup(&tasks);
        assert_eq!(essential, 100);
        assert_eq!(deferred.len(), 2);

        assert_eq!(editor_frame_budget_ms(60), 16);
        let pacer = FramePacer::new(60);
        assert_eq!(pacer.next_deadline(0), 16);
        assert_eq!(pacer.next_deadline(100), 112);

        assert_eq!(named_profiles().len(), 4);
        assert!(thermal_note(DeviceClass::Mobile).contains("thermal"));
        assert_eq!(device_profile(DeviceClass::Ci).quality, "preview");
    }

    #[test]
    fn stress_regression_stats_readback_staging() {
        let spec = LargeSceneSpec::generate(42);
        assert_eq!(spec, LargeSceneSpec::generate(42));
        assert!(spec.nodes >= 2000 && spec.assets >= 500);
        assert_eq!(stress_spec_set().len(), 4);

        let machine = MachineMetadata {
            machine: "ryzen-5650g".into(),
            gpu: "vega7".into(),
            driver: "radv".into(),
        };
        assert!(regression_gate(100, 105, 100, Some(&machine)).pass);
        assert!(!regression_gate(100, 120, 100, Some(&machine)).pass);
        assert!(!regression_gate(100, 100, 100, None).pass);

        let stats = FrameTimeStats {
            samples_ms: vec![8, 12, 16, 20, 40, 80],
        };
        assert_eq!(stats.percentile(50).unwrap(), 16);
        assert_eq!(stats.histogram().iter().sum::<u64>(), 6);
        assert!(stats.mean_ms() > stats.percentile(50).unwrap());

        let mut queue = ReadbackQueue::new(1);
        let id = queue.submit("preview", 1024).unwrap();
        assert!(queue.submit("thumbnail", 512).is_err());
        assert_eq!(queue.complete(id).unwrap().purpose, "preview");

        let mut ring = StagingRing::new(4096, 2);
        let first = ring.acquire().unwrap();
        let second = ring.acquire().unwrap();
        assert_ne!(first, second);
        assert_eq!(ring.acquire(), None);
        ring.release(first);
        assert!(ring.acquire().is_some());
    }

    #[test]
    fn ui_effects_io_warming_sizes_wasm_quality() {
        let elements = vec![
            UiElement {
                kind: "text",
                atlas: "bn".into(),
            },
            UiElement {
                kind: "text",
                atlas: "bn".into(),
            },
            UiElement {
                kind: "overlay",
                atlas: "icons".into(),
            },
        ];
        assert_eq!(plan_ui_batches(&elements).len(), 2);
        assert_eq!(effect_tier(8, 16), EffectTier::Full);
        assert_eq!(effect_tier(20, 16), EffectTier::Off);
        assert_eq!(cloth_hair_fallback(20, 16).cloth_vertices, 0);
        assert!(cloth_hair_fallback(20, 16).fallback.contains("baked"));

        assert_eq!(plan_io_chunks(250, 100).unwrap().len(), 3);
        assert!(plan_io_chunks(250, 0).is_err());
        let recent = vec![
            ("a".to_string(), 100u64),
            ("b".to_string(), 100),
            ("c".to_string(), 100),
        ];
        assert_eq!(warming_plan(&recent, 150), vec!["a".to_string()]);

        BuildTimeRecord {
            target: "rm-cli".into(),
            seconds: 120,
            commit: "abc".into(),
        }
        .validate()
        .unwrap();
        assert_eq!(binary_size_delta(1000, 1100), 10_000);
        assert!(binary_size_delta(1000, 900) < 0);

        let budget = wasm_budget();
        assert!(wasm_budget_judge(&budget, 4_960_832, 128, 1000).is_empty());
        assert_eq!(
            wasm_budget_judge(&budget, 99_000_000, 128, 1000),
            vec!["bundle"]
        );

        assert_eq!(quality_settings(QualityTier::Final).scale_percent, 100);
        assert_eq!(
            quality_scaler(QualityTier::Final, 40, 16),
            QualityTier::Review
        );
        assert_eq!(
            quality_scaler(QualityTier::Preview, 40, 16),
            QualityTier::Preview
        );
    }

    #[test]
    fn capability_acceptance_cleanup_baseline_honesty() {
        let unmeasured = CapabilityEntry {
            device: "phone".into(),
            browser: Some("chrome".into()),
            webgpu: false,
            webgl2: true,
            measured: false,
        };
        assert_eq!(
            unmeasured.validate().unwrap_err().code(),
            "ws17.blocked_hardware"
        );
        let measured = CapabilityEntry {
            measured: true,
            ..unmeasured.clone()
        };
        measured.validate().unwrap();

        assert!(production_acceptance_criteria().blocked_reason.is_some());
        assert!(web_acceptance_criteria().blocked_reason.is_none());

        let mut ledger = ResourceLedger::default();
        ledger.acquire("gpu-buffer");
        ledger.acquire("gpu-buffer");
        ledger.release("gpu-buffer");
        assert_eq!(ledger.verify_cleanup(), vec!["gpu-buffer x1".to_string()]);
        ledger.release("gpu-buffer");
        assert!(ledger.verify_cleanup().is_empty());

        let synthetic = BaselineRecord {
            case: "renderer-frame".into(),
            p95_ms: 16,
            machine: String::new(),
            commit: "abc".into(),
            measured: false,
        };
        assert!(synthetic.validate().is_err());
        let measured = BaselineRecord {
            machine: "ryzen-5650g/vega7".into(),
            measured: true,
            ..synthetic
        };
        assert!(measured.validate().unwrap().contains("vega7"));
    }
}
