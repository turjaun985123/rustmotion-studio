# Phase F writer 2 — Evidence, domains C+D remaining dimensions

Branch `mega/f-cd` off main `38dd7bb` (Phase E ledger,
1,975/10,000). Companion to `f-cd-cells.md` (explicit claimed
cells). Read first: `analysis/plan-3/00-dimensions.md`,
`PROGRAM_STATUS.md` Phase B–E counting, `docs/mega/e-cd-*.md`,
`render-cells.md`, `rig-cells.md`, `perf-cells.md`,
`proof-cells.md`.

## What this pack adds

Phase E evidenced C+D × D01/D02/D03/D09/D10/D26 (counted
154), described D12/D27/D50 (counted 0), and left golden
producers as specs and the perf judge with no measured
samples. This pack covers the **44 remaining dimensions** per
workstream (41 never described + D12/D27/D50) with:

| File | Contents |
| --- | --- |
| `crates/rm-render/src/evidence2_cd_render.rs` | C01–C20 remaining-dimension table + claim rule; 20 executable C golden producers; bench-sample judge inputs (validation, environment classification, judging, synthetic verdict vectors); CI design constants |
| `crates/rm-render/src/evidence2_cd_sim.rs` | 11 executable D golden producers whose symbols live in rm-character/rm-core (D01–D04, D06, D07, D15–D18, D20) |
| `crates/rm-animation/src/evidence2_cd_rig.rs` | D01–D20 remaining-dimension table with Phase B prior dims encoded (total 172, validator-checked); 9 executable D golden producers (D05, D08–D14, D19) |

Claimed after CI: **132 cells** (C 92 + D 40), honest range
121..=132 after the two adjudications in `f-cd-cells.md`.
**Closed by this pack: 0.** New files only; nothing wired,
nothing compiled or tested locally (workspace law), no perf
number stated, no fixture hash invented.

## Golden producers executed in CI (design)

All 40 Phase E producer specs are now executable functions
calling the real symbols on fixed seeded inputs, returning a
canonical string at fixed precision plus its FNV hash
(`Cd2GoldenRow`). Spot values asserted in tests are analytic,
derived independently of any run: mip chain 256x128 → 9
levels, instancing 8→3 draw calls, projection m5=1.732 at
60° FOV, cull visible=[1] across frustum/layer/distance
rejections, LBS blend [1.500,1.000,0.000], fracture 2x2x2=8
chunks, cache resume frame 2, IK residual 0.000, locomotion
phase 0.400, nested strip child-a@30+15, crowd agents=32.
Determinism tests run every producer twice and require
byte-identical rows (D11); the unit tests are D21; the
canonical rows are the D23 fixture data; the existing CI core
job (`cargo test --workspace --locked`, ci.yml line 47) is
the D25 gate — **no workflow edit is needed** for this leg,
only three `pub mod` declarations by the integrator.

Producer map (id → real symbol called):

- C01 `c01-scene-conformance` → `render_pack_scene::diff_hierarchies` + `Hierarchy::content_hash`
- C02 `c02-transform-math` → `Hierarchy::world_matrices`
- C03 `c03-mesh-golden` → `pack_geometry::unit_cube` bounds/area/validate
- C04 `c04-material-matrix` → `render_pack_material::eval_brdf` dielectric vs metal
- C05 `c05-texture-fixtures` → `render_pack_material::mip_chain` (exact byte/pixel table; also D13)
- C06 `c06-lighting-scenes` → `render_pack_lighting::distance_attenuation` samples
- C07 `c07-shadow-golden` → `cascade_splits` table (image golden awaiting verdict)
- C08 `c08-camera-conformance` → `ProjectionPlan::matrix`
- C09 `c09-culling-bench` → `perf_culling::cull_items` (also D13/D12 case)
- C10 `c10-instancing-bench` → `pack_instancing::plan_instancing` + `draw_call_savings` (also D13/D12)
- C11 `c11-graph-snapshots` → `RenderGraphPlan::compile` + `transient_bytes_unaliased` (also D13)
- C12 `c12-webgpu-matrix` → `CapabilityPlan::tier/downgrades` full set (also D34; browser frames awaiting)
- C13 `c13-fallback-comparison` → `CapabilityPlan::default` tier/downgrades/clamp (also D34; frames awaiting)
- C14 `c14-post-golden` → `pack_post::bloom_chain` + `gaussian_kernel` sum (also D35; scene awaiting)
- C15 `c15-color-roundtrip` → `rgb_srgb_to_linear`/`rgb_linear_to_srgb`
- C16 `c16-effect-scenes` → `spawn_cone` (seed 42) + `step_particles` ×10
- C17 `c17-environment-scene` → `height_fog_factor` + `sky_gradient` (scene awaiting)
- C18 `c18-text-golden` → `pack_glyph_atlas` placements (Bangla frame awaiting shaping proof)
- C19 `c19-perf-dashboard` → `perf_bench::standard_suite` ids + `FrameCostPlan::budget_violations` (also D13/D34/D35; measured numbers awaiting hardware)
- C20 `c20-compat-matrix` → `DebugViewPlan::all` + `host_timestamp::timing_report_lines` labelled software (matrix cells awaiting real runs)
- D01 `d01-skeleton-roundtrip` → `pack_skeleton::humanoid_template` validate/height/hash
- D02 `d02-skin-poses` → `skin_point_lbs` vs `skin_point_dqs` (D23 already counted Phase B; producer still executes)
- D03 `d03-rig-builder` → `biped_control_rig` + `compose(quadruped_control_rig)`
- D04 `d04-autorig-acceptance` → `fit_humanoid` fixed bounds, no landmarks
- D05 `d05-ik-regression` → `solve_two_bone` + `solve_fabrik` (D23 already counted Phase B)
- D06 `d06-retarget-poses` → `detect_role("LeftArm")` + `transfer_rotation` identity
- D07 `d07-facial-fixture` → `standard_channels` + `expression_preset("happy")` vector
- D08 `d08-lipsync-clips` → `visemes_for_bangla` + `segment_bangla` + `visemes_for_english`
- D09 `d09-locomotion-scene` → `blend_weights` + `advance_phase` footsteps
- D10 `d10-state-traces` → `blend_1d` weights + `validate_machine(locomotion_machine())`
- D11 `d11-timeline-tests` → `flatten_nested` exact frames
- D12 `d12-curve-states` → `PackCurve::sample` table + validate
- D13 `d13-procedural-fixtures` → `noise1`/`fbm1` seed 42 samples
- D14 `d14-crowd-bench` → `generate_crowd` seed 42 + `crowd_budget` (also D12 case)
- D15 `d15-physics-determinism` → `step_bodies` ×30 state (D23 already counted Phase B; also D12 case)
- D16 `d16-cloth-scenes` → `PackCloth::grid` + `step` ×10 per tier (also D12 case)
- D17 `d17-effect-replay` → `fracture_box` seeded chunks (D23 already counted Phase B)
- D18 `d18-cache-replay` → `PackSimCache` hash chain verify + `resume_point` (also D12 case)
- D19 `d19-export-comparison` → `reduce_keys` + `fidelity` report
- D20 `d20-preflight-report` → `preflight_character` exact finding codes

Fixture discipline: canonical strings/hashes only, never
committed PNGs (same law as `tests/golden/stats.json`). The
integrator records the 40 hashes from the first green CI run;
a later change must pass the spot/determinism tests or follow
the `proof_golden` update rule (inspection + reason + same
commit, second reviewer on large jumps).

## Perf samples (bench judge inputs)

`Cd2BenchInput` mirrors the JSON `rustmotion host bench-judge`
already consumes (`case_id`, `adapter`, `device_type`, `os`,
`cpu`, `driver`, `git_commit`, `frame_ms`, `frame_hashes`)
plus `warmup`, `peak_rss_mib`, `sample_kind`.
`validate_cd2_bench_input` rejects aggregates
(`sample_kind != "per-frame"`), unknown cases, empty
adapter/commit/machine fields, non-finite times, warmup
consuming all samples, and hash/frame count mismatch — an
aggregate wall-time can never pass by accident.
`judge_cd2_bench_input` classifies the environment from the
adapter identity (llvmpipe/lavapipe/SwiftShader/CPU →
Software, empty → Unknown, else Hardware) and delegates to
Phase E `judge_cd_perf` over the eight cases
(C09/C10/C19/C20/D14/D15/D16/D18): ≥30 post-warmup samples,
p50/p95, RSS cap and hash stability gated on every
environment, hardware cases `UndecidableSoftware` /
`AwaitingHardware` on software evidence.

Synthetic judge vectors (`cd2_synthetic_judge_vectors`) prove
all five verdict paths in CI — Pass, Fail,
UndecidableSoftware, AwaitingHardware, InsufficientSamples —
and are labelled synthetic in every field; they are **not
measurements** and must never be reported as numbers.

CI design for measured samples (integrator executes; this
writer edits no workflow): feed per-frame times from
`host_perf_hooks::FrameHooks` / `host_render_hooks` phases
around the existing renderer bench (`parity::run_bench`,
instanced-2000) and fox-dialogue render into `Cd2BenchInput`
for C09/C10, and step timings for D14/D15/D16/D18 from the
producer workloads; label llvmpipe runs "not GPU
performance"; C19/C20 stay awaiting until the same input
shape is run on the user's Vega 7 PC. D12 cells count only
where a measured input was actually judged.

## Remaining-dimension classification (why the rest is partial)

Per-dimension state is computed in code
(`cd2_render_dim_state`, `cd2_rig_dim_state`) over all 44
remaining dimensions; claimed dims are listed in
`f-cd-cells.md`. Everything else is Partial except D50
(BlockedHuman, all 40) and C19/C20 D12 (BlockedHuman).
Surfaces D04–D08/D29/D30 were counted by Phase C as generic
instances, not per-workstream cells; security/audit/
observability/a11y/undo/collaboration/versioning machinery
exists at platform level, not as C/D per-workstream proof;
D22/D24/D28/D31–D33/D36–D49 belong to other packs/domains or
need hosts, corpora, templates, releases and acceptance runs
this pack does not fake. D27 tutorials remain unexecuted
step data. Domain D dimensions already counted in Phase B
report `AlreadyCountedPrior` from the encoded `prior_dims`.

## Integrator checklist

1. Declare `evidence2_cd_render` + `evidence2_cd_sim` in
   rm-render `lib.rs`, `evidence2_cd_rig` in rm-animation
   `lib.rs`. Note `evidence2_cd_sim` uses
   `crate::evidence2_cd_render::{cd2_fnv, Cd2GoldenRow}`.
2. CI fmt/clippy/test; fix fallout in one round; report
   verdict. Watch: `timing_report_lines(&[], true)` type
   inference, Bangla string literals in viseme producer,
   float spot values (analytic, tolerance-free at 3 decimals).
3. Record 40 golden hashes + adjudicate claim range
   121..=132 conservatively in the Phase F ledger.
4. Wire measured per-frame perf inputs in CI (design above);
   count D12 only on judged measured samples.
5. Blocked-human unchanged: Vega 7 baselines (C19/C20),
   browser frames (C12/C13), look verdicts
   (C07/C14/C17/C18), named D50 owners ×40.
