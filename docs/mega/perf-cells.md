# Mega write-all — Performance/Scalability slice (Phase A)

Branch `mega/perf` off `mega-write-all` (4fb8d17). Scope: Plan 2
WS17 RM-1801..1850 + mapped Plan 3 C/F performance cells.

**Phase A law:** code exists, nothing is wired into `lib.rs` yet,
nothing is compiled or tested until Phase B integration + CI.
"Code-exists" below means the pure logic + unit tests are written;
it does **not** mean the item is closed in the ledger.

**RM-1850 law:** no performance number is claimed anywhere in this
slice. Real-GPU figures belong to the user's Vega 7 PC; CI llvmpipe
numbers are correctness proof only. `BaselineRecord::validate`
(rm-core `perf_stats`) rejects software-renderer baselines and
baselines without reproduction steps, by construction.

## Files

| File | Contents |
| --- | --- |
| `crates/rm-core/src/perf_budgets.rs` | Budgets, memory budgets, quality tiers/scaler, frame pacer, device profiles, WASM budget, capability matrix |
| `crates/rm-core/src/perf_stats.rs` | Percentiles/histogram, phase breakdown, pass-timing records, bench results, regression gate, baselines, build/size records, backlog |
| `crates/rm-core/src/perf_cache.rs` | LRU+TTL cache, buffer/staging pools, texture-memory math, shader-variant budget, pipeline-cache key, warming plan |
| `crates/rm-core/src/perf_schedule.rs` | Worker-pool plan, deterministic partitioning, task waves, deferred init, readback queue, alloc/leak tracking, I/O chunks, cleanup ledger |
| `crates/rm-core/src/perf_kernels.rs` | Keyframe index, VM budget/dispatch accounting, skinning/morph cost, influence pruning, bone palette, spatial-hash broadphase, sim cost model |
| `crates/rm-render/src/perf_culling.rs` | Frustum extraction/classify, culling pass, spatial grid, BVH ray query, LOD + animation LOD, streaming ranges/plans |
| `crates/rm-render/src/perf_batching.rs` | Instancing/batching planner, draw sort, state-change counting, draw-call report, UI batching, effect tiers, cloth/hair fallback ladder |
| `crates/rm-render/src/perf_bench.rs` | Bench suite specs, seeded stress-fixture generation, stress specs, acceptance criteria/judging |

## Plan 2 WS17 mapping (RM-1801..1850)

| Item | Code-exists evidence | Remaining / blocked |
| --- | --- | --- |
| RM-1801 budgets | `perf_budgets::PerformanceBudgets` (7 lines) | Wire into session/CLI reporting |
| RM-1802 bench suite | `perf_bench::standard_suite` (6 domains) | Runner execution + CI step |
| RM-1803 CPU/GPU profiling | `perf_stats::PhaseBreakdown` | Instrumentation hooks in eval/render |
| RM-1804 timestamp queries | `perf_stats::PassTimingRecord` (+honest unsupported flag) | wgpu query-set wiring in rm-render |
| RM-1805 resource reuse | `perf_cache::BufferPoolPlan` | Apply to wgpu buffer/texture/pipeline pools |
| RM-1806 culling/spatial index | `perf_culling::{Frustum,cull_items,SpatialGrid}` | Feed from world evaluation |
| RM-1807 instancing/batching | `perf_batching::plan_batches` | GPU instance-buffer submission |
| RM-1808 LOD + animation LOD | `perf_culling::{LodChain,AnimLod}` | Mesh LOD assets + evaluator hook |
| RM-1809 streaming ranges | `perf_culling::{StreamingRange,plan_stream_loads}` | Async asset loader integration |
| RM-1810 memory budgets | `perf_budgets::MemoryBudgets` | Live usage accounting feed |
| RM-1811 alloc/leak tracking | `perf_schedule::AllocTracker` | Allocator/site instrumentation |
| RM-1812 bounded multithreading | `perf_schedule::WorkerPoolPlan` | Executor (rayon/std threads) wiring |
| RM-1813 deterministic parallelism | `perf_schedule::{partition_ranges,partition_weighted,plan_waves}` | Apply to anim/physics/render-prep |
| RM-1814 VM optimization | `perf_kernels::VmBudget` (budget + hot opcodes) | Hook into rm-script VM dispatch |
| RM-1815 animation/keyframe lookup | `perf_kernels::KeyframeIndex` (hint+binary search) | Adopt in rm-animation sampling |
| RM-1816 skinning/morph | `perf_kernels::{SkinningCost,prune_influences,pack_bone_palette}` | GPU skinning path selection wiring |
| RM-1817 physics optimization | `perf_kernels::{broadphase_pairs,SimCostModel}` | Adopt in rm-core sim solver |
| RM-1818 texture memory | `perf_cache::{TextureFormatClass,fit_texture_budget}` | Compression/streaming pipeline wiring |
| RM-1819 shader variants | `perf_cache::ShaderVariantBudget` | Audit real variant axes vs budget |
| RM-1820 pipeline caches | `perf_cache::PipelineCacheKey` | Platform cache serialize/restore |
| RM-1821 deferred init | `perf_schedule::{InitPhase,plan_startup}` | Classify real startup tasks |
| RM-1822 editor frame budgets | `perf_budgets::editor_frame_budget_ms` | Editor HUD/gate wiring |
| RM-1823 web pacing/memory | `perf_budgets::FramePacer` + web profile | rm-web player wiring |
| RM-1824 mobile tiers | `perf_budgets::{DeviceClass,device_profile}` | Real-device matrix (user hardware) |
| RM-1825 large-scene stress | `perf_bench::LargeSceneSpec::generate` (seeded) | Materialize fixture + run |
| RM-1826 rig/particle/cloth/timeline stress | `perf_bench::StressSpec::standard_set` | Materialize + run |
| RM-1827 regression gates | `perf_stats::{RegressionGate,check_regression,MachineMetadata}` | CI gate step + stored baselines |
| RM-1828 percentiles | `perf_stats::{FrameTimeStats,PercentileSummary,FrameHistogram}` | Feed from frame loop |
| RM-1829 async readback | `perf_schedule::ReadbackQueue` | wgpu map_async wiring |
| RM-1830 staging pool/async upload | `perf_cache::StagingRing` | wgpu upload path wiring |
| RM-1831 draw sorting | `perf_batching::{sort_batches,count_state_changes}` | Apply in render submission |
| RM-1832 draw-call tracking | `perf_batching::DrawCallReport` | Report in bench/showcase output |
| RM-1833 text/UI batching | `perf_batching::plan_ui_batches` | Overlay renderer wiring |
| RM-1834 particle tiers | `perf_batching::EffectTier` | Emitter wiring |
| RM-1835 cloth/hair budgets | `perf_batching::ClothHairBudget` fallback ladder | Solver wiring |
| RM-1836 scene queries/selection | `perf_culling::{Bvh,SpatialGrid}` | Editor picking wiring |
| RM-1837 asset I/O throughput | `perf_schedule::plan_io_chunks` | Parallel importer wiring |
| RM-1838 cache warming | `perf_cache::warming_plan` | Preview/render warm-up hook |
| RM-1839 build-time tracking | `perf_stats::BuildTimeRecord` | CI recording step |
| RM-1840 binary sizes | `perf_stats::{BinarySizeRecord,size_delta}` | CI recording step |
| RM-1841 WASM limits/startup | `perf_budgets::WasmBudget` | export-web check wiring |
| RM-1842 thermal/power docs | `DeviceProfile::thermal_note` per class | Expand into docs page with measured data (user devices) |
| RM-1843 quality tiers | `perf_budgets::{QualityTier,QualitySettings,QualityScaler}` | Renderer settings application |
| RM-1844 capability matrix | `perf_budgets::CapabilityEntry` | Populate from real devices/browsers |
| RM-1845 performance profiles | `perf_budgets::named_profiles` | Docs page + measured validation |
| RM-1846 3D acceptance bench | `perf_bench::acceptance_criteria` (hardware-gated) | **Blocked: run on user's Vega 7** |
| RM-1847 web playback acceptance | `perf_bench::acceptance_criteria` (web) | Browser run + evidence record |
| RM-1848 optimization backlog | `perf_stats::optimization_backlog`, `VmBudget::hot_opcodes` | Feed from real profiles |
| RM-1849 cleanup verification | `perf_schedule::ResourceLedger`, `LruCache::clear_unpinned` | Scene/job teardown hooks |
| RM-1850 measured baselines only | `perf_stats::BaselineRecord` validation + citation | **Blocked: baselines need user-PC runs** |

All 50 items have code-exists evidence; none is claimed closed.

## Plan 3 mapped cells (C/F performance)

Dimension key: D12 performance budget, D13 memory budget,
D16 observability, D21 unit tests, D23 golden fixtures,
D25 CI gate, D33 cache/streaming, D34 low-resource fallback,
D35 quality tiers, D48 acceptance demo, D49 proof artifact.

| Workstream | Cells addressed (code-exists) | Evidence |
| --- | --- | --- |
| C05 Textures/samplers (RM-4201..4250) | D12, D13, D21 | `perf_cache` texture math + budget fit |
| C09 Culling and LOD (RM-4401..4450) | D12, D13, D21, D33 | `perf_culling` frustum/grid/BVH/LOD/streaming |
| C10 Instancing/batching (RM-4451..4500) | D12, D21 | `perf_batching` planner + draw-call report |
| C16 Particles/effects (RM-4751..4800) | D12, D34, D35 | `EffectTier`, `SimCostModel::fit_particles` |
| C18 Text/2D overlays (RM-4851..4900) | D12, D21 | `plan_ui_batches` |
| C19 Performance/GPU memory (RM-4901..4950) | D12, D13, D16, D21, D25, D33, D34, D35, D49 | budgets/stats/cache/schedule + regression gate + baseline records |
| F01 WASM core (RM-7001..7050) | D12, D13 | `WasmBudget`, web device profile |
| F08 Storage/caching (RM-7351..7400) | D13, D33 | `LruCache`, `TtlPolicy`, warming plan |
| F09 Web workers (RM-7401..7450) | D12, D21 | worker-pool + deterministic partitioning plans |
| F10 Mobile performance (RM-7451..7500) | D12, D13, D34, D35 | mobile device profiles + thermal notes |
| F19 Web testing/matrix (RM-7901..7950) | D21, D25 | capability matrix + acceptance judging |
| F20 Deployment/observability (RM-7951..8000) | D16, D49 | bench results, machine metadata, citations |
| B15 VM performance (RM-3701..3750, adjacent) | D12, D21 | `VmBudget` dispatch accounting |
| D14 Crowds (RM-5651..5700, adjacent) | D12, D21 | `AnimLod`, crowd stress spec, instancing planner |

Cells not addressed here (editor/agent/script surfaces D04–D10,
security D14, collaboration D19, plugin D41, etc.) belong to their
own slices; this slice claims only the performance dimensions.

## Honest remaining / blocked

1. **Phase B integration:** declare modules in `lib.rs`
   (rm-core: perf_budgets/perf_stats/perf_cache/perf_schedule/
   perf_kernels; rm-render: perf_culling/perf_batching/perf_bench),
   fix compile/clippy fallout in CI, wire call sites listed above.
2. **Real-GPU numbers:** RM-1846, RM-1850 baselines, RM-1824/1844
   device matrix — user's Vega 7 PC / real devices only. Software
   rendering evidence is explicitly undecidable for hardware
   criteria (`judge_acceptance`).
3. **Executor wiring:** thread pool, wgpu timestamp queries,
   staging uploads, async readback, pipeline-cache persistence —
   plans exist, platform calls do not yet.
4. Tests are written (`#[cfg(test)]` in every module) but **not
   run** — no local builds per workspace law; CI is the judge
   after Phase B wiring.
