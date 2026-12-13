# Phase D Writer 3 — Perf instrumentation + GPU plan consumer + render-pack adoption

Branch `mega/d-perf` off main `8cdb630` (ledger 1559/10000).
Scope from `PROGRAM_STATUS.md` Phase C Remaining/blocked:
"perf hooks in eval/render loops + wgpu timestamp queries,
GPU renderer consuming `exec_gpu_plan`", plus the perf/proof/
render cell maps' named remainders (bench runner execution +
CI step, golden fixture instantiation per domain).

**Law of this slice:** new files only
(`crates/rm-core/src/host_*.rs`,
`crates/rm-render/src/host_*.rs`, this doc), nothing wired
into any `lib.rs`, no existing file edited, no local
builds/tests. Every module is an adapter/judge over
caller-injected measurements and the already-wired Phase
A/B/C models (`exec_perf`, `perf_stats`, `proof_golden`,
`perf_bench`, `exec_gpu_plan`, `pack_instancing`,
`render_graph`). **No performance number is claimed and no
Vega 7 figure is stated anywhere:** llvmpipe/lavapipe/
SwiftShader/CPU-adapter evidence is labelled
"llvmpipe/software Vulkan — not GPU performance" in every
report line, gates correctness/RSS/hash stability only,
and hardware acceptance stays `AwaitingHardware` /
`Undecidable` until a run on the user's PC supplies
samples. These are **code-exists evidence, 0 cells closed**
until the integrator wires them and CI proves them.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-core/src/host_perf_hooks.rs` | 438 | 8 | Eval/render loop instrumentation adapter over `exec_perf`: canonical `LoopPhase` span names with total mapping to `perf_stats::ProfilePhase` (Readback→Other, never hidden), `FrameHooks` begin/phase/end over injected clock, deterministic sampling + overhead guard, sanitized labels, leaked-span surfacing, `FrameReport` with self-time `PhaseBreakdown` + counters; sampled-out frames report `instrumented=false` with empty breakdown, never zero-filled timings |
| `crates/rm-core/src/host_bench.rs` | 508 | 8 | Measured CI bench harness model: environment classification from adapter identity (software markers win, empty name = Unknown/unclaimable), CI bench cases as data (fox-dialogue llvmpipe 120f RSS 2048 MiB, renderer-bench instanced-2000, accept-3d-production hardware-gated, accept-web-playback), `judge_bench_run` (warmup discard, ≥30 samples, percentiles, RSS + hash-stability gates on every class, p95 budget gated only on claimable classes), regression judging with cross-class Incomparable, baseline admission refusing non-hardware evidence |
| `crates/rm-core/src/host_golden.rs` | 455 | 6 | Golden/proof instantiation per domain A–H as data: the 3 live committed frame goldens exactly as `tests/golden/stats.json` (spinning-cube/character-walk/fox-dialogue, llvmpipe-measured) with `validate_golden_set` + by-id judging, 17 fixture specs (producer + tolerance note + Live/SpecOnly/AwaitingVerdict state), spec validation (unique ids, all domains covered, PNG never a fixture, Live only where a committed golden exists), coverage accounting that never folds SpecOnly into Live, loudness golden (-14 LUFS) + text zero-drift dispatch |
| `crates/rm-render/src/host_gpu_consumer.rs` | 451 | 7 | GPU-plan consumer + render-pack adoption: live `RenderGraph` → `exec_gpu_plan` declarations (format byte arithmetic, unknown format refused, imported = non-transient, draw calls from diagnostics or 0, never invented), `SubmissionPlan` (ordered passes, barriers-before, transient slots + aliasing saving, timestamp slots or honest None, budget violations, typed `DowngradeAction` decoding, RM-1206 draw-bound violations), `caps_for_adapter` (software adapters never claim timestamp support) |
| `crates/rm-render/src/host_timestamp.rs` | 292 | 5 | wgpu timestamp-plan consumer as data: `QuerySetSpec` (count, resolve bytes = count×8), per-pass `timestamp_writes` indices, tick decode with `Queue::get_timestamp_period` semantics into `PassTimingRecord`s (unsupported/over-cap → `gpu_ms: None`, zero period / short resolve buffer / end-before-begin → Invalid), measured-only GPU frame total with unmeasured count, mandatory environment label in report lines |
| `crates/rm-render/src/host_render_hooks.rs` | 494 | 7 | Render-loop instrumentation adapter: `RenderPhase` spans (prepare/encode-*/submit/readback) over injected clock + overhead guard, `GraphDiagnostics` folding (draws/instances/culled/triangles/overdraw-estimate), render-pack adoption via `pack_instancing::FrameCostPlan::budget_violations`, encode-time records with GPU honestly absent, `judge_bench_samples` over `perf_bench::standard_suite` (warmup discard, percentiles, acceptance verdict; hardware criteria Undecidable on software) |

Total: 6 files, 2,638 lines, 41 unit tests (written, not run).

## Cell / item mapping (code-exists only)

| Area | Items touched | Evidence | Still missing for closure |
| --- | --- | --- | --- |
| Perf instrumentation hooks | RM-1803, RM-1811, RM-1828; C19 x D12/D16 | `host_perf_hooks` + `host_render_hooks` adapters over `exec_perf` | Integrator wiring: lib.rs declarations + call sites in eval/render loops with a real clock source; CI proof |
| wgpu timestamp queries | RM-1804; C19/C20 x D16 | `host_timestamp` query-set/writes/decode decisions | Renderer creating the actual `wgpu::QuerySet`, resolve + `map_async` readback, `timestamp_writes` in pass descriptors; real-adapter proof |
| GPU plan consumption | RM-1807, RM-1829, RM-1830; C10/C11/C14 | `host_gpu_consumer::consume_graph` → `SubmissionPlan` | wgpu submission consuming slots/barriers/downgrades, staging-ring readback wiring, golden images from the consumed path |
| Measured CI bench harness | RM-1802, RM-1827, RM-1832; C19/F19 x D12/D25/D49 | `host_bench` cases/judging + `judge_bench_samples` | CI step feeding measured samples (fox-dialogue + renderer bench JSON) into the judge; stored software-class regression baseline |
| Hardware acceptance / baselines | RM-1846, RM-1850 | `AwaitingHardware` verdict + baseline admission gate | **Blocked-human: run on user's Vega 7 PC**; no number claimed here |
| Web playback acceptance | RM-1847; F10/F19 | accept-web-playback case + criteria judging | Browser run + evidence record |
| Golden instantiation | D23 across A–H; C04/C07, D02, E05, F02/F03, G15 rows | `host_golden` live goldens + 17 domain specs + coverage | Per-workstream producers run + fixtures committed (material matrix, shadow scenes, pose hashes, editor/web frames, finishing outputs); CI golden step switched from inline Python to `judge_live_frame` |
| Proof/acceptance accounting | D47–D49 | Evidence states + coverage that cannot inflate | Manifests produced per wave at named commits; acceptance demos run with human/hardware verdicts |
| Render-pack adoption | C09/C10/C19 budgets | `FrameCostPlan` violations in render report; graph→plan conversion | Culling/instancing planners fed from world evaluation; GPU instance-buffer submission |

## Remaining / blocked (honest)

- **Integrator wiring:** declare the 6 modules
  (rm-core: `host_perf_hooks`, `host_bench`, `host_golden`;
  rm-render: `host_gpu_consumer`, `host_timestamp`,
  `host_render_hooks`), run CI (fmt/clippy/test), fix
  fallout. Modules depend only on already-wired Phase
  A/B/C modules + std/serde-free plain data, so that step
  is mechanical. Loop call sites, wgpu object creation and
  the CI bench/golden steps are the integrator's edits to
  existing files, outside this slice's new-files-only law.
- **No execution host yet:** no clock source is read, no
  wgpu query set is created, no bench is run by this slice
  — only the adapters/judges those hosts call.
- **Blocked-human/external:** Vega 7 measured baselines
  and real-GPU pass timings (RM-1846/RM-1850), real-display
  editor screenshot verdict, WebGPU pixels, shadow-look
  verdict. Software-rendering evidence is undecidable for
  all of them by construction in the judges above.
