# Rigging/Animation/Simulation pack — Plan 3 domain D cell map (Phase A write-all)

Range RM-5001..RM-6000: 20 workstreams (D01–D20 in
`analysis/plan-3/04-rig-animation-sim.md`) × 50 dimensions
(D01–D50, `analysis/plan-3/00-dimensions.md`). Cell number for
workstream `Dn` (base `5001 + (n-1)*50`) and dimension `Dxx` is
`base + xx - 1`. Example: workstream D08 × dimension D17 =
RM-5351 + 16 = RM-5367.

Status honesty: **code-exists ≠ closed.** Phase A wrote pure-logic
modules that are not yet wired into any `lib.rs`, so nothing here
is compiled or CI-verified yet. A cell is listed as *claimed* only
when this pack contains real code, a model, validation, or tests
evidencing that dimension for that workstream. Phase B wires the
modules, runs CI, fixes fallout, and only then may ledger items
close. Existing Wave 13/15 systems (`rm-core/src/rig.rs`,
`rm-core/src/sim.rs`, `rm-animation/src/unified.rs`,
`rm-character/src/rigging.rs`) already cover much of this domain in
production form; this pack is the Plan 3 dimension-pack layer on
top, not a replacement.

## Files

| File | Workstreams | Contents |
| --- | --- | --- |
| `crates/rm-character/src/pack_skeleton.rs` | D01 | Stable-ID skeleton, validation, bind-pose FK, mirror pairs, ID remap/migration, content hash, humanoid template |
| `crates/rm-character/src/pack_skinning.rs` | D02 | Influences normalize/prune/paint, LBS + dual-quaternion skinning, candy-wrapper metric, weight smooth/mirror, influence stats |
| `crates/rm-character/src/pack_control_rig.rs` | D03 | Controls/picker shapes, IK chain bindings, FK/IK blend + snap, space switching, biped/quadruped/chain templates, composition |
| `crates/rm-character/src/pack_autorig.rs` | D04 | Bounds/landmark humanoid fit, per-joint confidence, symmetry error, repair guidance, distance-falloff weight seeding |
| `crates/rm-animation/src/pack_ik.rs` | D05 | Two-bone analytic IK + pole, FABRIK, CCD, joint limits, foot planting, pelvis drop, constraint stack with cycle detection |
| `crates/rm-character/src/pack_retarget.rs` | D06 | Role detection from bone names, role map with unmapped report, bind-relative rotation transfer, root scaling, foot-slide + drift metrics |
| `crates/rm-character/src/pack_facial.rs` | D07 | Blendshape channels, expression presets, correctives, gaze/lid-follow, seeded blink/saccade, symmetry |
| `crates/rm-animation/src/pack_viseme.rs` | D08 | EN + Bangla phoneme/letter/matra → viseme, Bangla conjunct segmentation, cue → viseme track, coarticulation sampling |
| `crates/rm-animation/src/pack_locomotion.rs` | D09 | Gait clips, speed/stride matching, idle/walk/run blend, distance-driven phase + footsteps, turn-in-place, root motion, slope adjust |
| `crates/rm-animation/src/pack_state.rs` | D10 | State machine (params/triggers/exit-time/priority), crossfade weights, 1D/2D blend trees, validation, trace, locomotion preset |
| `crates/rm-animation/src/pack_timeline.rs` | D11 | Strips/shots/events, blend envelopes, overlap rules, nested flatten, time remap, ripple edit |
| `crates/rm-animation/src/pack_curves.rs` | D12 | Hermite curves, tangent modes, offset/scale/reverse/bake/simplify, override/additive layers, easing library |
| `crates/rm-animation/src/pack_procedural.rs` | D13 | Seeded noise/fBm, analytic + damped springs, secondary-motion chains, idle/breathing, sandboxed driver expressions |
| `crates/rm-animation/src/pack_crowd.rs` | D14 | Seeded crowd generation, phase/variant variation, anim LOD + hysteresis, budget accounting, staggered updates, separation |
| `crates/rm-core/src/sim_pack_rigid.rs` | D15 | Bodies/colliders, broad+narrowphase subset, impulse+friction, sleeping, distance joints, sphere CCD TOI, islands |
| `crates/rm-core/src/sim_pack_ragdoll.rs` | D15/D16 bridge | Ragdoll build (mass/limits), cone/hinge clamps, activation/settle/recovery blend, get-up choice |
| `crates/rm-core/src/sim_pack_cloth.rs` | D16 | Verlet cloth grid (structural/shear/bend), pinning, wind, sphere collision, hair strands, quality tiers + budget |
| `crates/rm-core/src/sim_pack_particles.rs` | D17 | Seeded emitter, forces/turbulence, ground bounce, life envelope, replay hash, fracture chunks under budget |
| `crates/rm-core/src/sim_pack_cache.rs` | D18 | Hash-chained baked frames, invalidation keys, resume, interpolation, LRU byte-budget store, stale rejection |
| `crates/rm-animation/src/pack_compression.rs` | D19 | Key reduction with error bound, u16 quantization, bake, quat reduction, fidelity report |
| `crates/rm-core/src/sim_pack_validate.rs` | D20 | Character preflight aggregate: roles/weights/facial/clips/retarget/sim budgets/scale, severities, fix hints, batch gate |

All modules: self-contained (std + serde / serde_json only, already
dependencies of their crates), no I/O, no wall clock, no
`crate::` references, `#[cfg(test)]` tests inside each file
(105 tests total). Deterministic ordering and seeded randomness
everywhere (dimension D11). Bounded iterations in every solver.

## Claimed cells (code exists, pending Phase B CI)

172 of 1000 cells claimed. Per workstream, dimension IDs claimed:

| WS | Range | Claimed dimensions | Count | Evidence (primary) |
| --- | --- | --- | ---: | --- |
| D01 skeleton | RM-5001–5050 | D01 D02 D03 D08 D09 D10 D11 D13 D20 D21 D26 D28 | 12 | `PackSkeleton::validate/content_hash/remap_ids`, serde round-trip, `humanoid_template` |
| D02 skinning | RM-5051–5100 | D01 D02 D09 D10 D11 D12 D13 D21 D23 D26 | 10 | `skin_point_lbs/dqs`, `VertexWeights::normalize`, `influence_stats` |
| D03 control rigs | RM-5101–5150 | D01 D02 D03 D06 D09 D10 D11 D21 D26 D28 | 10 | `PackControlRig::validate/compose`, picker shapes, biped/quadruped templates |
| D04 auto-rigging | RM-5151–5200 | D01 D02 D09 D11 D16 D21 D24 D26 | 8 | `fit_humanoid` confidence + guidance, invalid-bounds rejection, `seed_weights` |
| D05 IK/constraints | RM-5201–5250 | D01 D02 D09 D11 D12 D21 D23 D26 | 8 | `solve_two_bone/fabrik/ccd` residuals, `constraint_order` cycle report |
| D06 retargeting | RM-5251–5300 | D01 D02 D03 D08 D09 D11 D16 D21 D26 D42 | 10 | `detect_role`, `transfer_rotation`, `drift_report`, `foot_slide` |
| D07 facial | RM-5301–5350 | D01 D02 D09 D10 D11 D21 D26 D28 | 8 | `standard_channels`, presets, correctives, seeded blink/saccade |
| D08 lip-sync/visemes | RM-5351–5400 | D01 D02 D11 D17 D21 D26 | 6 | Bangla conjunct segmentation + matra visemes, `cue_to_viseme_track`, `sample_mouth` |
| D09 locomotion | RM-5401–5450 | D01 D02 D11 D16 D21 D26 D28 | 7 | `blend_weights`, `advance_phase` footsteps, `turn_in_place`, root-motion ops |
| D10 state machines | RM-5451–5500 | D01 D02 D03 D09 D10 D11 D16 D21 D26 D28 | 10 | `step_machine` + trace, blend trees, `validate_machine`, preset |
| D11 timeline/clips | RM-5501–5550 | D01 D02 D09 D10 D11 D18 D21 D26 | 8 | `PackTimeline::validate/active_at`, `flatten_nested`, `TimeRemap`, `ripple` |
| D12 curve editor | RM-5551–5600 | D01 D02 D05 D09 D10 D11 D21 D26 | 8 | `PackCurve::sample/simplify/bake`, layers, easing library |
| D13 procedural | RM-5601–5650 | D01 D02 D11 D14 D21 D24 D26 | 7 | seeded noise, springs, `eval_driver` whitelist parser |
| D14 crowds | RM-5651–5700 | D01 D02 D11 D12 D13 D21 D26 D34 D35 | 9 | `generate_crowd`, anim LOD + hysteresis, `crowd_budget` |
| D15 rigid bodies | RM-5701–5750 | D01 D02 D11 D12 D13 D21 D23 D26 | 8 | `step_bodies`, sleeping/islands/CCD, ragdoll blend cycle |
| D16 cloth/hair | RM-5751–5800 | D01 D02 D11 D12 D21 D26 D35 | 7 | `PackCloth::step/max_stretch`, `HairStrand`, tier budgets |
| D17 particles/destruction | RM-5801–5850 | D01 D02 D11 D12 D13 D21 D23 D26 | 8 | seeded emitter + replay hash, `fracture_box` budget |
| D18 sim caching | RM-5851–5900 | D01 D02 D03 D09 D10 D11 D13 D18 D21 D26 D33 | 11 | hash chain verify, `resume_point`, LRU store, stale invalidation |
| D19 compression/export | RM-5901–5950 | D01 D02 D08 D11 D12 D16 D21 D26 | 8 | `reduce_keys`, quantization round-trip, `fidelity` report |
| D20 character validation | RM-5951–6000 | D01 D02 D09 D10 D11 D16 D21 D26 D47 | 9 | `preflight_character/batch`, severities + fix hints, gate |

Dimension key (claimed ones): D01 outcome/scope, D02 model/schema,
D03 identity/references, D05 RMScript/scriptable surface (curve ops
only), D06 editor surface contract (picker data only), D08
import/export, D09 validation/preflight, D10 error taxonomy, D11
determinism, D12 performance budget (cost models, not measured
numbers), D13 memory budget, D14 security/capability (driver
sandbox), D16 observability, D17 localization (Bangla visemes),
D18 undo/recovery (ripple/resume), D20 versioning/migration
(ID remap), D21 unit tests, D23 golden fixtures (hash/metric
fixtures in tests), D24 fuzz/property-style malformed input,
D26 documentation, D28 template/preset, D33 cache/streaming,
D34 low-resource fallback (anim LOD), D35 quality tiers,
D42 interoperability (bone-name conventions), D47 release gate
(preflight pass/fail).

## Not claimed / blocked (honest list)

Everything not listed above — 828 cells — is **not** claimed.
Recurring blockers, by dimension:

- **D04 session API, D05 RMScript API (except D12 curve ops),
  D06 editor surface (except D03 picker data), D07 agent/MCP tool,
  D29 CLI, D30 web runtime**: no wiring in this pack by design
  (disjoint-files rule: new `pack_*`/`sim_pack_*` files + this doc
  only; no `lib.rs`, registry, MCP, CLI, or editor edits). Phase B
  integration owns these.
- **D15 audit/provenance, D19 collaboration/diff, D36 telemetry,
  D37 cost controls, D38 approval gates, D39 backup, D40
  concurrency, D41 plugin boundary, D43 asset pipeline, D44 data
  privacy, D45 API compatibility, D46 deprecation, D50 ownership/
  runbook**: not evidenced by pure-logic modules; need product/
  platform work.
- **D22 integration tests, D25 CI gate, D27 tutorial, D31 native
  runtime, D32 distributed workers, D48 acceptance demo, D49 proof
  artifact**: require Phase B wiring + CI + rendered proof
  (skeleton round-trip fixtures, skin golden poses, lip-sync
  golden clips, locomotion acceptance scene, cloth/hair scenes,
  crowd benchmark — the proof artifacts named in
  `04-rig-animation-sim.md` are **not** produced by this pack).
- **Measured performance**: D12 claims are cost models and bounded
  iteration counts only. No frame-time or GPU number is claimed;
  real-GPU figures belong to the user's Vega 7 PC, CI llvmpipe is
  correctness proof only.
- **Known model limits** (documented in code): skeleton FK ignores
  descendant scale beyond unit bone scale; DQS is rigid-only;
  narrowphase covers sphere/sphere, sphere/plane, sphere/AABB
  (capsule/AABB-AABB pairs are broadphase-only here — full solver
  is `rm-core/src/sim.rs`); crowd separation is an O(n²) reference;
  English visemes from graphemes are approximate (phoneme track
  preferred); auto-rig assumes Y-up humanoid bounds.

## Phase B integration checklist

1. Add `pub mod pack_*;` / `pub mod sim_pack_*;` to the three
   `lib.rs` files; resolve any name collisions with existing
   `rig.rs`/`sim.rs`/`unified.rs` items (pack types are prefixed
   `Pack*` where collision was likely).
2. Run CI; fix fallout in one consolidated round; report verdict.
3. Wire session/MCP/RMScript/CLI/editor surfaces per workstream
   (dimensions D04–D07, D29) and produce the named proof artifacts
   before claiming D22/D25/D48/D49.
4. Reconcile overlap with Wave 13/15 production systems: adopt,
   adapt, or delete pack duplicates — do not ship two solvers.
