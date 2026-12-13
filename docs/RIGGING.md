# Rigging Engine & Skinning (Wave 13)

RustMotion's rigging layer sits on top of the Wave 12 animation
system: clips, layers and state machines produce a base pose,
then the rig evaluates pose-library blends, facial channels, IK
chains, constraints, joint limits and spring bones — frame-exact
and deterministic (same frame in, same pose out; parallel and
sequential evaluation agree). The model lives in `rm-core::rig`
(schema version 1), evaluation against a loaded glTF character
in `rm-character::rigging`, and rendering integration in
`rm-render`. Projects carry rigs additively: `rigs: [...]` at
project level (single-scene form) or per scene (multi-scene
form). Older projects without rigs serialize and render
unchanged.

Worked example: `projects/examples/rig-showcase` — fox
quadruped rig, hind-foot planting on uneven rocks, paw-target
reach to an orb, FABRIK tail, pose blend, lantern socket,
dual-quaternion skinning, Bangla dialogue.

## Conventions

- **Units are model space.** IK targets, ground heights, socket
  offsets and pose translations are in the character model's
  own units (the fox asset is centimeter-scale; its placement
  scale is 0.01). Nothing in a rig is world space.
- Quaternions are `[x, y, z, w]`. Euler angles are degrees in
  the bone's authored rotation order (`Xyz` default; all six
  orders supported).
- Skin weights are per-vertex influence lists `(joint, weight)`;
  evaluation normalizes them, so authored weights need not sum
  to exactly 1 — but validation reports when they don't.
- Authored rigs may omit rest transforms; evaluation then
  falls back to the bound asset's own rest TRS, so pose blends
  and joint limits are relative to the real skeleton.
- Bone IDs are stable strings. For glTF-derived rigs the ID is
  the joint node name, which is how the renderer binds rig
  bones to model joints. Renaming a bone ID breaks that binding;
  rename the display `name` instead.

## Rig model

A `Rig` has: `schema_version`, `id`, `name`, optional
`character` binding, `profile` (`humanoid`, `quadruped`,
`generic`, …), `bones`, `skins`, `skinning_mode`
(`LinearBlend` | `DualQuaternion`), optional `weight_view_bone`,
`sockets`, `constraints`, `ik_chains`, `poses`, `pose_blends`,
`facial_channels`, `correctives`, `spring_bones`, `lods`.

Each `Bone` carries rest transform (local), bind transform
(model space at bind), optional inverse-bind matrix, length,
semantic `role`, optional joint `limits`, rotation order and
tags. Hierarchy validation rejects duplicate IDs/names, orphan
parents, cycles, missing roots, non-finite transforms, zero
scale, singular inverse binds and inverted limits; untrusted
rigs are bounded (4,096 bones max) before any allocation-heavy
work. `Rig::normalize` fills empty IDs, lengths and bind data
from the hierarchy.

Transform spaces: `bone_transform_in_space` reports a bone's
transform in Local (relative to parent), Parent (the parent
frame the local transform is expressed in), World (model space
under the current pose) and Bind (model space at bind) spaces.
Bind-pose tools: capture the current pose as bind, reset to
bind, and report per-bone bind delta.

### Naming, roles, profiles

`detect_role(name)` maps common conventions to semantic roles
with a confidence score: Mixamo (`mixamorig:LeftForeArm`),
Blender (`.L`/`.R` suffixes), Maya/Unreal-ish names, and the
fox asset's `b_LeftLeg01_015` style. Only one trailing numeric
suffix is stripped, so `leg01`/`spine02`/`foot01` keep their
meaning. `profile_report` checks a rig against the humanoid or
quadruped required-role set (plus optional finger/toe/tail/
wing/hair/accessory roles) and scores coverage weighted by
detection confidence. `apply_detected_roles` writes detected
roles onto bones that lack one.

### Joint limits

Per-axis min/max degrees plus stiffness (0..1). Limits apply
after IK and constraints during evaluation: rotations are
clamped in euler space (bone's rotation order); stiffness
softens the clamp (a stiff joint stops at the limit, a soft
joint may exceed it proportionally to `(1 - stiffness)` of the
overshoot). Hinge helper builds single-axis limits.

### Sockets

Attachment points on bones (`translation`, euler rotation,
scale, `kind`, optional scene-object `target`). During render,
a targeted socket drives the named scene object's **position**
each frame. Honest limit: socket rotation/scale do not yet
drive the attached object's rotation/scale — authored object
rotation/scale remain.

## Skinning

- **Linear-blend (LBS)** — the original deterministic CPU
  skinning, unchanged for rig-less projects (golden statistics
  guard this).
- **Dual-quaternion (DQ)** — rigid-transform blending with
  antipodality flipping against the strongest influence; avoids
  the candy-wrapper collapse of LBS at twisted joints. Honest
  approximation: DQ drops per-joint scale (rigid transforms
  only). `rustmotion rig compare-skin <model.glb>` reports
  LBS-vs-DQ vertex deltas for a clip frame.
- **Weight tools** — `validate_weights` (sum, max influences,
  zero-weight vertices, negative/zero influences),
  `prune_weights` (top-N + epsilon, renormalized),
  `normalize_weights`, and a `WeightSet` export/import exchange
  format for moving one bone's weights between tools.
- **Weight visualization** — set `weight_view_bone` on the rig
  and the renderer heat-colors vertices by that bone's
  normalized weight (blue → cyan → green → yellow → red),
  overriding material/texture so the ramp reads directly. The
  editor Rig panel shows the same ramp.
- **Corrective blend shapes** — pose-driven morphs: a bone's
  angle about an axis maps through an authored range to a morph
  weight (at the lower angle weight is 0, at the upper angle
  max weight). Morph targets are addressed by name (glTF
  `extras.targetNames`).
- **Facial channels** — named animatable tracks (`jaw_open`,
  visemes, expressions…) with frame keys, min/max clamping,
  optional morph-target driving and/or bone driving (axis +
  degree range). `viseme_weights` maps phoneme labels to
  channel weights for lip-sync authoring.

## IK and constraints

Pure position-space solvers in `rm-core::rig`, converted to
bone rotations root-to-tip by shortest-arc segment aiming:

- **Two-bone IK** — analytic, with pole vector and stretch
  limit (chain may stretch up to the authored factor).
- **FABRIK / CCD** — multi-joint chains, authored iteration
  count, deterministic.
- **Foot planting** — target Y clamped to
  `ground_height + foot_offset`; end bone aligned toward the
  ground normal. Uneven ground = different heights/normals per
  foot (see the showcase rocks).
- **Hand targets** — two-bone/FABRIK reach plus an optional
  grip pose applied after solving.
- **Pole vectors** orient the bend plane for two-bone chains.
- **IK/FK blending** — per-chain `weight` with frame keys;
  chain rotations slerp between the FK pose and the solved
  pose, so a paw can blend into a reach and back.
- **Full-body** — honest approximation: all chains solved
  together (FABRIK) with a weighted root shift toward the
  targets. It is not a global optimizer.
- **Constraints** — `Parent`, `Point`, `Orient`, `Aim`,
  `Scale`, applied in explicit `order` after IK; constraint
  cycles and order collisions are validation errors, and
  `rig_debug_overlay` reports the evaluation order.

Evaluation order (fixed, documented in code): animated base
pose → pose-library blends → facial bone channels → IK chains
in authored order → constraints in order → joint limits →
spring bones. Corrective morphs and socket positions derive
from the final pose.

### Spring bones (secondary motion)

Deterministic hooks for hair/tail/accessory sway: stiffness,
damping, gravity. Evaluation re-simulates from frame 0 at fixed
`dt = 1/fps` (capped at 3,600 steps), so scrubbing to any frame
gives the same result as playing through. Honest limit: history
uses the base pose, not full rig evaluation at historical
frames; there is no cloth simulation (spring bones only).

## Retargeting, builder, auto-rig

- **Retargeting** maps bones by semantic role between rigs,
  transfers rotation deltas relative to rest, scales root
  translation by bind-height ratio, and handles root motion
  (keep, or in-place). `retarget_clip` transfers a whole clip;
  the report lists mapped/unmapped roles and the height ratio.
- **Rig-builder graph** — procedural construction from nodes:
  biped/humanoid, quadruped and chain templates plus bone,
  socket, IK and spring nodes; graph cycles are rejected.
  Templates ship with limits, IK chains, sockets, facial
  channels and starter poses.
- **Auto-rigging** — honest heuristic: bounds plus optional
  landmarks produce a humanoid rig with a confidence report.
  It is not mesh-analysis auto-rigging; treat the output as a
  starting point to refine.
- **Health report** — validation diagnostics, profile score,
  weight report, counts and an overall score/healthy flag;
  this is the preflight check (`rig validate`).
- **Pose library** — save/apply/blend poses (bone euler deltas
  relative to rest + facial values), timed pose blends with
  smoothstep envelopes (`Replace`/`Add`), deterministic SVG
  thumbnails.
- **Rig LODs** — `simplify_rig` keeps a bone subset with
  nearest-kept-ancestor reparenting and joint remapping;
  `remap_weights` follows.
- **Ragdoll** — honest partial: capsule body generation from
  bones plus a recovery-weight envelope. No physics simulation
  (that is the physics workstream).
- **Diff/export** — semantic `rig_diff`, normalized JSON
  export/import with format tag, schema migration, and
  export verification (round-trip check). Project-level collab
  diff reports rigs as their own entity kind.

## Surfaces

- **CLI**: `rustmotion rig inspect|validate|evaluate|pose|
  retarget|template|build|export|import|weights|compare-skin`.
  JSON per line; validation failures exit 2, I/O failures 4.
  `rig import` rewrites single-scene projects; multi-scene
  import goes through the session command with a scene index.
- **Session/MCP**: `rig_state`, `rig_inspect`, `rig_validate`,
  `rig_set`, `rig_delete`, `rig_template`, `rig_pose_set`,
  `rig_ik_set`, `rig_evaluate`, `rig_retarget`, `rig_build`,
  `rig_auto`, `rig_export`, `rig_import`, `rig_diff`,
  `rig_weights`. Mutations are typed bridge edits
  (`setRigs`/`upsertRig`/`deleteRig`), journaled and undoable.
- **RMScript**: `rig_state()`, `rig_health()`,
  `rig_template(name[, size])`, `detect_role(name)`,
  `weight_color(w)`, `set_rig({rig})`,
  `add_rig_template({template, size, id, character})`,
  `delete_rig({id})`. See `examples/scripts/rig-fox.rms`.
- **Editor**: Rig bottom tab — bone tree with search, roles and
  limits, IK chains with live target/weight at the playhead,
  pose library, sockets, facial channels, skinning mode and
  weight-view toggle/ramp. The panel is an inspector; authored
  `weight_view_bone` drives renders.

## Tutorial: rig a character in five minutes

1. Inspect the asset's skeleton:
   `rustmotion rig inspect <project> --from-asset --character fox`
   — roles are detected with confidence; check
   `profile.missing_required`.
2. Or start from a template in RMScript:
   `add_rig_template({template: "quadruped", size: 1.2, id: "fox-rig", character: "fox"})`
   then rename bone IDs to the model's joint names so the
   renderer binds them.
3. Validate: `rustmotion rig validate <project>` — health
   report includes skin-weight validation from the bound asset.
4. Add IK: author an `ik_chains` entry (model-space target,
   pole, weight keys for IK/FK blending) or use session
   `rig_ik_set`. Plant feet with `kind: FootPlant` and per-foot
   `ground_height`.
5. Evaluate before rendering:
   `rustmotion rig evaluate <project> --frame 150` — bone
   positions, per-chain IK error, facial values, sockets and a
   pose hash (repeat runs must match exactly).

## Invariants and limits

- Frame-exact determinism: evaluation is a pure function of
  (project, frame); spring bones re-simulate from frame 0.
- Rig-less projects render exactly as before (golden gate).
- DQ skinning drops joint scale; full-body IK is a multi-chain
  approximation; auto-rig is bounds/landmark heuristic; ragdoll
  is generation-only; sockets drive position only; spring
  history uses the base pose. Each is labeled where it lives.
- CI renders use llvmpipe (software rendering); numbers from CI
  are software-render numbers. Real-GPU (Vega 7) and
  real-display editor verdicts remain the user's.
