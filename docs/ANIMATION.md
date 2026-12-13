# Animation, Curves, Timeline & State Machines (Wave 12)

RustMotion's unified animation system (RM-1301..1350) lives in
`rm-animation` (`src/unified.rs`, pure evaluation) with project
integration in `rm-core` (`src/animation.rs`). It animates
scenes, nodes, objects, characters, materials, lights, camera,
look, background, and effects through one deterministic model:
the same frame always evaluates to the same values and pose —
in the editor, native render, parallel rendering, and
distributed chunks. No wall clock is ever read during
evaluation; state machines simulate frame-by-frame from
frame 0, so evaluation is order-independent.

The showcase is `projects/examples/animation-showcase`
(Survey → Walk → Run → Walk → Survey state-machine fox,
additive head-look, camera/material/light tracks, NLA strips,
Bangla dialogue).

## Model

`AnimationSystem` is an additive field on `Project` and on each
`Scene` (empty systems are skipped in serialization, so older
projects round-trip unchanged). It contains:

- **Layers** (`AnimLayer`): `Replace`, `Add`, `Multiply`,
  `Mask` modes, weight, mute, solo, mask target prefixes, and
  tracks. Solo suppresses non-solo layers.
- **Tracks** (`AnimTrack`): a property-path `target`, typed
  keys, pre/post infinity, mute.
- **Keys** (`AnimKey`): stable `id`, `time` in seconds, typed
  `value`, interpolation, tangent mode, in/out handle value
  offsets `[f32; 4]`, in/out handle times in seconds.
- **Clips** (`AnimClip`): named reusable track sets with
  owner, frame range, loop mode, and events.
- **Strips** (`ClipStrip`): NLA placement of a clip with
  start/duration, offset, speed, reverse, blend in/out
  envelope (smoothstep), layer mode, weight, mute, and
  time-remap keys.
- **State machines** (`StateMachine`): entry state, states
  (clip or 1D blend tree, speed, loop mode, nominal duration,
  editor graph x/y), transitions.
- **Parameters** (`AnimParameter`): float/bool/trigger with
  default, frame keys (float keys interpolate linearly, bool
  keys step), trigger frames (fire only on listed frames).
- **Events** (`AnimEvent`): frame, name, payload cues.
- **Constraints** (`AnimConstraint`): parent, position,
  rotation, scale, aim, look-at.
- **Drivers** (`AnimDriver`): speed, distance, audio level,
  parameter, script value → target with scale/offset/clamp.
- **Procedural motion** (`ProceduralMotion`): seeded noise,
  wiggle, spring, damped secondary motion.
- **Nested sequences** (`NestedSequence`): start/duration,
  optional scene, offset, speed, reverse, local-frame mapping.
- **Shots** (`Shot`): frame range, camera assignment,
  transition kind (cut/dissolve/fade/wipe/match-cut) and
  duration.
- **Curve assets** (`CurveAsset`) and easing presets, and
  **root-motion settings** (extract, apply XZ/Y/rotation).

## Values, interpolation, tangents, infinity

Track value types: `Scalar(f32)`, `Vec3([f32; 3])`,
`Quat([f32; 4])`, `Color([f32; 4])`, `Bool(bool)`,
`Discrete(String)`. Bool/discrete always step. Quaternions
use shortest-arc slerp. Euler-degree ↔ quaternion helpers use
X then Y then Z order.

Interpolation per key: `Stepped`, `Linear`, `Cubic` (Hermite),
`Bezier` (control points from key value ± handle offsets and
key time ± handle times; x(u) solved by bisection).

Tangent modes: `Auto` (Catmull-Rom-style neighbor slope),
`Aligned` (average of in/out broken slopes, auto fallback),
`Broken` (handle offset / handle time), `Flat` (slope 0).

Pre/post infinity, independently: `Constant`, `Linear`,
`Cycle`, `CycleOffset` (accumulates the loop delta),
`Oscillate` (ping-pong).

## Property paths

- `<entity>.position`, `.rotation_euler_deg`,
  `.rotation_quat`, `.scale`, `.visible`
- `<entity>.material.<property>` — base color, emissive,
  metallic, roughness, emissive intensity, clearcoat, sheen,
  transmission, alpha cutoff
- `<character>.joint:<joint>.rotation_euler_deg` — additive
  joint overlay (exact joint name, else first case-insensitive
  name containing the requested joint)
- `camera.position`, `camera.look_at`, `camera.fov_degrees`
- `look.exposure|saturation|contrast|vignette|depth_of_field|motion_blur`
- `background.color`
- `<light>.intensity|color|position|direction|range`, plus
  `directional.*` / `ambient.*` for legacy lights without IDs

## Evaluation order

1. Legacy object/camera/action tracks (unchanged behavior;
   golden statistics are preserved when no unified animation
   targets an entity).
2. Unified layers (solo/mask/add/multiply composition).
3. NLA strips (envelope-weighted).
4. Drivers.
5. Procedural offsets (scalar direct; vec3 on Y).
6. Constraints, in authored order.
7. State machines drive character clips through a pose plan
   (weighted clips + additive joints). When no state machine
   targets a character, authored actions convert to weighted
   clips with legacy behavior; `actions_to_state_machine`
   migrates an action timeline to a machine without behavior
   change (tested).

Shot camera assignment overrides the camera when the shot
names a camera node. Audio ducking
(`Project::ducking_gain`) lowers music under dialogue with
attack/release ramps; dialogue/subtitle timing is unchanged.

## State machines

Transitions carry bool/float/trigger conditions
(`Greater`, `Less`, `Equal`, `NotEqual`, `True`, `False`,
`Triggered`), blend (crossfade) duration, optional normalized
exit time, and an interruptible flag. `from: None` is an
any-state transition. Authored transitions from the current
state are checked before any-state transitions, each in
authored order; non-interruptible transitions are skipped
while blending. Simulation emits state segments and
`state_change` events. Blend trees are 1D threshold blends
whose weights sum to 1.

## Tooling surfaces

- **Session/MCP**: `animation_state`, `animation_set`,
  `animation_evaluate`, `animation_track_set`,
  `animation_clip_set`, `animation_state_machine_set`,
  `animation_parameter_set`, `animation_event_add`,
  `animation_timeline_op`, `animation_bake`,
  `animation_export`, `animation_import`, `animation_diff`,
  `animation_pose_hash`. Mutations go through typed bridge
  edits (undo/redo, validation-before-commit, audit, journal).
- **RMScript**: `anim_track`, `anim_clip`, `anim_strip`,
  `state_machine`, `set_anim_parameter`, `anim_event`,
  `set_animation`, `timeline_op` (write capability; collected
  typed edits applied atomically), `animation_state`,
  `animation_evaluate` (query), `easing_presets` (pure).
- **CLI**: `rustmotion anim inspect|evaluate|events|validate|
  pose-hash|export|import|bake|import-gltf|presets`.
- **Editor**: Animation tab (layers/tracks, normalized
  multi-track curve view with tangent handles, state-machine
  graph, parameters at playhead, shots, clips, events, curve
  assets), timeline zoom/fit/playhead-follow, EN/Bangla.
  The curve-editor model (multi-track selection, normalization,
  zoom-independent transforms, tangent drag math, batch key
  edits, snapping to frames/markers/clip edges/audio cues) is
  implemented and unit-tested in `editor/src/animation.ts`;
  panel key/tangent dragging is not yet wired to edits.

## Sampling, baking, retiming, loops, interchange

- `sample_track(track, fps, tolerance)` bakes to dense keys
  with tolerance-based reduction.
- Track retiming scales key and handle times proportionally.
- `loop_report` checks value, velocity, and quaternion-angle
  continuity across the loop point.
- glTF clips import to unified tracks
  (`Model::clip_to_anim_clip`, targets
  `<owner>.joint:<node>.translation|rotation_quat|scale`;
  step/linear/cubic-spline map to stepped/linear/cubic).
- Animation export/import is portable JSON
  (`rustmotion-animation` format) with semantic diff.

## Invariants (RM-1350)

`ANIMATION_INVARIANTS` in `rm-animation` is the contract every
timeline mutation must preserve; structural validation returns
stable diagnostic codes (duplicate IDs, empty targets,
non-increasing key times, kind mismatches, unknown clip/state/
entity references, non-finite weights/values, invalid ranges).
Highlights: evaluation is a pure function of project + frame;
key times strictly increase within a track; blend weights sum
to 1; state-machine simulation is frame-exact and
order-independent; legacy projects without unified animation
evaluate bit-identically to before.

## Honest limits

- Nested sequences are modeled with local-frame mapping but
  are not yet wired into rendering/compositing.
- Shot transitions (dissolve/fade/wipe/match-cut) are modeled
  and reported; transition rendering in the compositor is not
  yet implemented (camera assignment is).
- Timeline `slip` moves the action start and compensates
  duration (end fixed); authored GLB actions have no source
  offset field, so true source-window slip is not yet possible.
- Editor animation panel is read-mostly: visibility toggles
  work; key/tangent dragging and batch edits exist as tested
  pure functions but are not wired to edits yet.
- The showcase is 12 seconds; the 30-second acceptance scene
  (RM-1349) is not claimed.
- Web playback is compile-proven only (wasm32); browser
  runtime determinism is not claimed.
