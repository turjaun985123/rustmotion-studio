# Character Animation, Facial & Crowd (Wave 14)

The acting layer (`acting` in the project RON, schema v1) sits
on top of the Wave 12 animation system and the Wave 13 rig
engine. It is additive: projects without `acting` serialize
and render exactly as before (golden gate). Evaluation is a
pure function of project + frame — no wall clock; blink,
saccades, micro-expressions, and crowd variation are seeded.

## Model

`CharacterActingSystem`: `profiles`, `crowd_groups`,
`clip_library`, `retarget_profiles`, `acting_beats`, `notes`.
Multi-scene projects carry it per scene; single-scene at top
level. Downgrade to format v3 refuses acting projects rather
than dropping data.

A `CharacterProfile` binds one character (and optionally one
rig) to:

- **Locomotion** (`locomotion`): idle/walk/run/turn/stop
  clips; speed/direction/emotion/intensity scalar keys (or
  Wave 12 animation parameters of the same names); root-motion
  mode `InPlace | WorldMotion | Extracted`; stride scale;
  walk/run speed thresholds; turn threshold; slope adaptation
  with foot-plant chain ids and ground-height keys.
- **Blend space** (`blend_space`): 1D/2D samples (clip at
  x = speed, y = direction/90 + emotion). Weights are
  inverse-distance, normalized. When authored, blend-space
  clips are authoritative in the pose plan.
- **Character state machine** (`state_machine`): movement /
  gesture / dialogue / interaction state vocabularies.
  Evaluation reports the live state in each dimension
  (idle/walk/run/turn/stop; gesture kind or none;
  silent/speaking; free/near_anchor/holding).
- **Gestures**: point/explain/wave/think/pickup/custom with
  optional clip, envelope, weight, and additive bones.
  Dialogue auto-gestures (`dialogue.auto_gestures`) fire for
  the character's lines; localized variants can override the
  gesture kind per language.
- **Interaction anchors**: handshake/pickup/door/target with
  position, optional target entity, radius.
- **Props**: object + rig socket + grip pose + attach/detach
  frames + grip offset/rotation + parent-switch blend frames.
  Outside the window the prop is authored/free; inside, the
  socket drives it (blend weight reported per frame, attach/
  detach events emitted at exact frames).
- **Facial** (`facial`): channels with validated ranges,
  morph-target and/or bone driving (bone = fallback when no
  morph exists), expression presets, viseme set, lip-sync
  config, jaw/head/eye bones, and procedural face-object
  bindings (scene objects driven by a channel — how a
  morph-less asset still shows mouth/eye motion).
- **Eyes** (`eye`): look target entity or camera, head/eye
  weights, blink interval/duration, seeded saccades.
  Evaluation reports gaze yaw/pitch, head euler, blink, and
  eye-contact (within 18°/14°).
- **Emotion layers**: timed channel blends + seeded
  micro-expression intensity. Dialogue `emotion` selects an
  expression preset; localized variants override per language.
- **Dialogue config**: auto visemes/gestures, gesture kinds,
  emphasis frames. A dialogue cue becomes viseme + expression
  + gesture tracks automatically and stays editable (explicit
  viseme keys / authored gestures override).
- **LOD**: level, max bones, facial on/off, crowd flag,
  distance thresholds (full/medium/low/culled by camera
  distance).
- **Variant**: material tint + proportion scale + accessory
  objects, sharing rig/clips. **Secondary motion** hooks
  (hair/accessory/cloth/tail) with stiffness/damping/amplitude.
  **Contact shadow**: radius/opacity/ground height, rendered
  as a flattened transparent disc following the root.
  **Localized variants** and **notes** (agent-readable intent).

## Lip-sync

Sources: `text` (dialogue text + word timings when authored),
`subtitle` (same timing path), `explicit` (authored viseme
keys), `audio_energy` (authored energy keys × confidence —
core never decodes audio; energy extraction is an authoring
step). Text segmentation keeps Bangla conjuncts together
(virama joins, vowel signs attach). Viseme set:
`rest aa ee oo mbp fv s kg ch td l r w`, mapped
deterministically for Bangla and English; jaw openness derives
from viseme weights × `jaw_scale`; smoothing blends into the
next unit. `character lipsync` reports the viseme sequence,
jaw max, and eye-contact frames — the jaw/eye diagnostics.

## Crowd, compression, library, interchange

- **Crowd groups**: count/spacing/origin/clip/phase step/
  speed+color variation/LOD/seed/columns. Instances render
  phase-shifted (own pose evaluation), tinted, heading-jittered,
  without rig/facial at crowd LOD. Deterministic; cap 4096.
- **Compression**: `character compress` — key reduction
  (Ramer–Douglas–Peucker) + value quantization with measured
  max error and byte counts. Lossy settings are reported,
  never hidden.
- **Clip library**: tags/category/duration/source/license/
  preview frame/rig profile; search by query/tag.
- **Retarget profiles**: locomotion/upper-body/gesture/facial
  categories with role weights, proportion scaling, root-motion
  and in-place flags (clip transfer itself is Wave 13
  `rig retarget`).
- **Export/import**: `rustmotion-acting` JSON. Performance-
  capture import cleanup (outlier clamp + smoothing) is a data
  path in `rm_core::acting::cleanup_performance_capture`, not
  mocap hardware integration.
- **Presets/templates**: social-media explainer profile
  (eye-to-lens, auto gesture/viseme, contact shadow) and a
  two-character dialogue template (mutual look-at, alternating
  beats).

## Evaluation order (render)

1. Acting evaluation (state, clips, additive joints, facial,
   gaze, props, root offset) — pure in frame.
2. Pose plan: acting clips authoritative when authored;
   acting additive joints (gesture/head/jaw/eyes) merge with
   Wave 12 additive layers.
3. Rig evaluation with acting facial values injected as
   channel keys, slope-adapted foot-IK ground heights, and
   prop sockets claimed while attached.
4. Placement: authored + animation transform + acting root
   offset/heading + variant proportion; variant tint on
   materials; face-object/secondary-object transforms; prop
   blend to socket + grip offset/rotation; crowd instances;
   contact shadow.

Root offset integrates speed along heading from frame 0
(O(frame), like state-machine simulation; deterministic).

## Surfaces

- Session/MCP: `character_state|inspect|validate|evaluate|
  set|profile_set|profile_delete|gesture_set|dialogue_block|
  lipsync|crowd_set|clip_library|compress|export|import|
  health|template` (mutations are typed bridge edits:
  undo/redo, validation-before-commit, audit, journal).
- CLI: `rustmotion character inspect|validate|evaluate|
  lipsync|health|compress|export|import|preset|template|
  visemes`.
- RMScript: `character_state/inspect/health/lipsync` queries,
  `viseme_for(text)`, `blink_at(frame)`, `set_acting`,
  `add_character_profile`, `delete_character_profile`,
  `set_crowd`, `add_acting_beat` edits.
- Editor: Character tab — profile picker, locomotion readout,
  blend-space SVG with live weights, facial sliders (preview
  only, labelled), lip-sync preview, eye/blink readout,
  gestures/props/anchors/emotions/crowd/library/beats/notes,
  EN/বাংলা.
- Collab diff: profiles diff as `character_profile` entities.

## Tutorial: speaking explainer character

1. Add a character + rig (`rig template` or authored).
2. `character_profile_set {character, preset: "social"}` —
   eye-to-lens, auto visemes/gestures, contact shadow.
3. Author dialogue lines with `character`, `language: "bn"`,
   `emotion`, and word timings.
4. Add locomotion clips + speed keys if it should walk;
   gestures for emphasis; a prop + socket for pickup beats.
5. Check `character health` (viseme coverage, eye-contact
   ratio, jaw max) and `character lipsync`; preview stills at
   speaking frames; export.

`projects/examples/character-showcase` is the worked example:
walk in → Bangla dialogue with lip-sync/gesture/eye-contact →
point → lantern pickup → wave → walk out, crowd behind.

## Honest limits

- The fox asset has **no morph targets**: showcase mouth/eye
  motion is bone jaw/head + procedural face-overlay objects.
  Morph driving is implemented and unit-tested, not
  showcase-proven on this asset.
- Face-overlay objects follow the root offset, not head-bone
  bobbing; placement is authored per character.
- Gesture additive rotations are procedural approximations,
  not captured acting; clip gestures blend at fixed weight.
- Audio-energy lip-sync consumes authored energy keys; no
  phoneme recognition from audio.
- Crowd instances share the hero asset/materials; no
  per-instance mesh variation beyond tint/scale/phase/LOD.
- Root-offset integration and health scans are O(frame).
- Editor facial sliders are local preview, not saved edits.
