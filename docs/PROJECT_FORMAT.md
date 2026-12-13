# Project format (`project.ron`)

A project is a directory containing `project.ron` and the assets
it references. Commands accept either the project directory or the
`.ron` file itself. The format is RON (Rusty Object Notation):
comments with `//`, named fields, `Some(…)` / `None` for options,
bare enum variants (`Cube`, `Loop`, `Bottom`).

The format is versioned. This build reads versions **1–4**
(`MIN_FORMAT_VERSION = 1`, `CURRENT_FORMAT_VERSION = 4`) and
rejects anything outside that range rather than guessing.

## Version contents

### v1 — foundation

| Field | Meaning |
| --- | --- |
| `format_version` | `1` |
| `name` | Non-empty project name |
| `width`, `height` | Resolution; width 16..=7680, height 16..=4320 |
| `fps` | 1..=240 |
| `duration_frames` | ≥ 1; project length is `duration_frames / fps` seconds |
| `background` | Linear-space RGBA color, components in `[0, 1]` |
| `camera` | `position`, `look_at` (must differ), `fov_degrees` (1..179), `near`, `far` (`0 < near < far`) |
| `lights` | `directional: Some((direction, color, intensity))` or `None`, plus `ambient: (color, intensity)` |
| `objects` | Primitives: `id`, `kind` (`Cube`/`Plane`/`Sphere`), `transform`, `material.base_color` |
| `tracks` | Keyframe tracks: `target` object id, `property` (`Position`/`RotationEulerDeg`/`Scale`), `loop_mode`, `keys` (time in seconds, Vec3 value, easing) |

Example: `projects/examples/spinning-cube/project.ron`.

### v2 — characters and camera (adds)

| Field | Meaning |
| --- | --- |
| `characters` | `id`, project-relative `asset` (GLB/glTF), `transform`, `root_motion` (default `false`) |
| `actions` | Clip timeline: `character`, `clip`, `start_frame`, `duration_frames`, `speed` (default 1.0), `blend_in_frames` (default 0), `loop_mode` (default `Loop`) |
| `camera_track` | `Some((start_frame, duration_frames, motion, shake))`; motions `Keyframed`/`Orbit`/`Dolly`/`Follow`/`Tracking` |

Example: `projects/examples/character-walk/project.ron`.
Details: [CHARACTER_ANIMATION.md](CHARACTER_ANIMATION.md),
[RIGGING.md](RIGGING.md) (Wave 13 `rigs` field, additive),
[CAMERA_SYSTEM.md](CAMERA_SYSTEM.md).

### v3 — audio, subtitles, compositing (adds)

| Field | Meaning |
| --- | --- |
| `audio_clips` | `id`, `file`, `start_frame`, `trim_start_seconds`, `duration_frames`, `gain_db`, `fade_in_frames`, `fade_out_frames`, `loop` |
| `dialogue` | `character`, `text`, `subtitle_text`, `audio`, `gain_db`, `start_frame`, `duration_frames`, `language`, `emotion`, `words` (karaoke timings, absolute frames) |
| `subtitle_cues` | Explicit cues: `start_frame`, `end_frame`, `text`, `language`, `words` |
| `subtitle_style` | `Some((font_size_px, color, bold, outline…, background, position, align, highlight_color, font_file, …))` — sRGB byte colors |
| `layers` | Overlay layers: `id`, timing, normalized `position`/`size`, `opacity`, fades, `offset_keys`, `scale_keys`, `kind` (`Text`/`Rect`/`Image`/`LowerThird`) |
| `transitions` | `kind` (`FadeIn/Out`, `DissolveIn/Out`, `SlideIn/Out`, `WipeIn/Out`, `ZoomIn/Out`), `start_frame`, `duration_frames`, `color`, `direction` |

Example: `projects/examples/fox-dialogue/project.ron`.
Details: [AUDIO.md](AUDIO.md), [SUBTITLES.md](SUBTITLES.md).


### v4 — multi-scene sequences, stable IDs, hashed assets (adds)

A v4 project is either single-scene (same fields as v3, plus the
v4 fields below) or **multi-scene**: content moves into `scenes`
and the top-level per-scene fields must be empty.

| Field | Meaning |
| --- | --- |
| `scenes` | Ordered scenes; each has `uid`, `id`, `name`, `duration_frames`, and its own `background`, `camera`, `lights`, `objects`, `tracks`, `characters`, `actions`, `camera_track`, `audio_clips`, `dialogue`, `subtitle_cues`, `layers`, `transitions`, `groups`. All frame numbers inside a scene are scene-local. |
| `sequence_transitions` | Cross-scene transitions: `after_scene` (index of the outgoing scene), `kind` (`Fade`/`Dissolve`/`Slide`/`Wipe`/`Zoom`), `duration_frames`, `direction`. A transition **overlaps** the end of the outgoing scene with the start of the incoming scene. |
| `assets` | Asset inventory: `uid`, `id`, canonical `path`, `kind`, optional `sha256` content hash, verified on validate/load. |
| `uid` | Stable entity ID on scenes, objects, tracks, characters, actions, audio clips, dialogue, cues, layers, transitions, groups, assets. Deterministically generated when missing, preserved on save; edits can address entities by uid. |
| `groups` | Scene-graph groups: `id`, optional `parent` group, `transform`, `visible`, `locked`. Objects/characters gain `parent`, `visible`, `locked`; group transforms compose into children, invisibility inherits. |
| `subtitle_style` | Stays project-level, shared by all scenes. |

Timeline math: scene starts are overlap-aware —
`start[i+1] = start[i] + duration[i] − transition_after(i)` — and
`duration_frames` must equal the computed total
`Σ scene durations − Σ transition durations`. During an overlap
both scenes evaluate (outgoing at its local frame, incoming at
its local frame) and the compositor blends frame-exactly. Audio,
dialogue and subtitles are offset by scene start on the global
timeline. A transition must be shorter than both neighbouring
scenes; at most one transition per boundary.

Example: `projects/examples/three-scene-story/project.ron`
(3 scenes, fade + dissolve, 330 frames).

Nested sequences (a sequence inside a scene) are not part of v4;
the container is one level deep.

### Wave 3 additive fields (still format v4)

All optional with legacy defaults — a project without them
renders exactly as before (see [RENDERING.md](RENDERING.md)).

| Field | Meaning |
| --- | --- |
| `look` | Per project/scene: `pbr_enabled`, `tone_mapping` (`None`/`Aces`/`Reinhard`), `exposure`, `saturation`, `contrast`, `lift`/`gamma`/`gain`, `bloom`, `vignette`, `fog`, `render_profile` (`Preview`/`Standard`/`Film`) |
| `material.metallic` / `roughness` | PBR factors in `[0, 1]` |
| `material.emissive` | Linear RGB, may exceed 1 for bloom |
| `material.alpha_mode` | `Opaque` / `Mask` / `Blend` (+ `alpha_cutoff`) |
| `material.double_sided` / `cast_shadow` / `receive_shadow` | Render state flags |
| `lights.point` / `lights.spot` | Point/spot light lists (max 8 shaded each) |
| `lights.hemisphere` | Sky/ground ambient |
| `lights.directional.cast_shadow` | Shadow mapping (+ `shadow_bias`, `shadow_extent`) |

Example: `projects/examples/render-quality-showcase/project.ron`.

### Wave 9 additive fields (still format v4)

The scene graph is additive within v4. A project without these
fields serializes and renders exactly as before; empty world
fields are omitted on save. Full semantics, coordinate
conventions, invariants, and limits are in
[WORLD_MODEL.md](WORLD_MODEL.md).

| Field | Meaning |
| --- | --- |
| `scenes[].nodes` | Authored scene-graph nodes for one scene. Single-scene v4 uses top-level `nodes`; multi-scene top-level `nodes` must be empty. |
| `scenes[].active_layers` | Render-layer filter for the scene. Single-scene v4 uses top-level `active_layers`; empty means all layers render. |
| `prefabs` | Project-global prefab definitions: `uid`, `id`, `name`, template `nodes`, `dependencies`, `description`. |
| node `uid` / `name` / `parent` / `order` | Stable UID, scene-unique name, parent UID (unique name accepted on load, normalized to UID on save), sibling order key. Siblings sort by `(order, name, uid)`. |
| node `kind` | `Group`, `Mesh`, `Camera`, `Light`, `Rig`, `Character`, `Particle`, `Audio`, `Overlay`, `Text`, `Sprite`, `Curve`, `Environment`, `Terrain`, `Physics`, `SceneRef`, or `PrefabInstance`, each with typed payload fields and serde defaults. |
| node `transform` / `pivot` | Local position/Euler-degrees/scale plus pivot. Local matrix is `T * Rz * Ry * Rx * S * T(-pivot)`. |
| node flags | Independent `visible`, `selectable`, `locked`, `render_enabled`; effective state inherits through ancestors during evaluation. |
| node `layers` / `tags` / `metadata` | Scene-layer strings, queryable tags, and string metadata. |
| node `components` | Typed `Renderable`, `Animatable`, `Physics`, `Audio`, or `Script` components; at most one per kind. |
| node `local_bounds` | Optional authored AABB; computed from kind when absent. World bounds are recomputed every evaluation. |

Example: `projects/examples/scene-graph-showcase/project.ron`
(two scenes, nested groups, prefab instances with overrides,
camera/light/mesh/character/terrain nodes, scene reference).

Fields with defaults may be omitted; RON deserialization fills
them in. Unknown fields are not silently meaningful — if you typo
a field name, expect a parse or validation error, not a guess.

## Backward compatibility and migration

- **Older projects load unchanged.** v1 and v2 examples render in
  CI on every push, byte-for-byte the same authoring surface.
  There is no migration step and no auto-rewrite of your file.
- **Newer features in an older-version file are rejected.** A v1
  file containing `characters`, `actions`, or `camera_track`
  fails validation with "… require format_version 2". A v1/v2
  file containing `audio_clips`, `dialogue`, `subtitle_cues`,
  `subtitle_style`, `layers`, or `transitions` fails with
  "… require format_version 3". To use newer features, bump
  `format_version` — that is the whole migration.
- **Future versions are rejected.** `format_version: 99` fails
  with an upgrade-RustMotion error naming the supported range.
  Breaking format changes bump the version; loaders never guess.
- **Migration to v4 is explicit.** `rustmotion migrate <project>`
  performs the stepwise v1→v2→v3→v4 migration: the single scene
  is wrapped as `scene-1`, stable uids are assigned
  deterministically, and the asset inventory is built with
  SHA-256 hashes from disk. The write is atomic (temp + rename)
  with read-back verification; `--dry-run` reports without
  writing, `--output` writes elsewhere. Migrated projects render
  identically — CI proves this by comparing the migrated
  fox-dialogue frame 150 against the pre-migration golden
  statistics. Downgrading is supported only for one-scene v4
  projects (library `downgrade_to_v3`); multi-scene projects
  refuse with a named error rather than dropping scenes.
- **Asset hashes are verified.** When `assets` records a
  `sha256`, `validate` (and editor/session validation) recomputes
  it; a mismatch or missing file is a named error, never a
  silent substitution. Asset paths are canonicalized
  (`assets//./Fox.glb` → `assets/Fox.glb`) and traversal is
  rejected as before.
- The editor saves projects back to RON through the same model;
  save is atomic (temp file + rename). Note save-as does not copy
  asset files to the new directory yet — validation flags the
  missing assets there.

## Asset paths

Every asset reference — character `asset`, audio `file`, dialogue
`audio`, image layer `asset`, subtitle `font_file` — must be:

- **relative** to the project directory (absolute paths rejected),
- **inside** the project directory (`..` components rejected, so
  `../secret.glb` and `assets/../../x` both fail),
- non-empty.

This keeps projects portable and safe to render in CI: a project
cannot reach outside its own folder. External buffers/images of a
`.gltf` file likewise resolve relative to the model file and may
not escape its folder.

## Validation

`rustmotion validate <project>` runs the full check and exits 2
with a named error on the first problem. It goes beyond parsing:

- ranges: resolution, fps, fov, near/far, color components,
  non-zero scale components, finite transforms;
- identity: non-empty, unique ids across objects **and**
  characters (one namespace, so camera targets are unambiguous);
- tracks target existing objects or authored node names; key
  values finite; easing parameters valid (Bezier x in `[0, 1]`);
- world model: node names unique per scene/template, UIDs
  unique project-wide, parents resolve without cycles, prefab
  and scene references resolve, kind/component payload ranges
  valid, stable `world_*` error codes (see
  [WORLD_MODEL.md](WORLD_MODEL.md) and
  [ERROR_CODES.md](ERROR_CODES.md));
- actions target existing characters, clip names non-empty,
  `speed > 0`, `blend_in_frames ≤ duration_frames`, start inside
  the project, and overlaps covered by the crossfade rule;
- camera track targets exist; orbit radius positive; shake and
  follow-smoothing values in range;
- v3 fields: word timings ordered and inside their line/cue,
  layer kinds that need a `size` have one (`Rect`, `Image`,
  `LowerThird`), asset paths legal;
- **assets actually opened**: GLB files are loaded and every
  named clip is checked against the model; overlay images and
  custom fonts are opened; every referenced audio file is
  decoded. A typo'd clip name or missing WAV fails validation,
  not a render.

Unsupported glTF features (morph targets, Draco/meshopt, sparse
accessors, alpha-blend materials, non-base-color textures,
non-triangle primitives, animation weight channels, unknown
required extensions) are typed load errors at this stage — never
silent wrong rendering.

## Determinism

Evaluation is a pure function of frame number and fps: keyframe
sampling, character poses (including crossfades), camera motion
(including follow smoothing, integrated from frame 0), seeded
shake, layer offsets, transitions, subtitle cues, and the audio
mix. The same project file renders the same frames in any order,
on lavapipe or a real GPU (adapter identity is recorded in logs
and manifests; pixel-identical output across different GPU
drivers is not promised — see the golden-image tolerances in
[CONTRIBUTING.md](CONTRIBUTING.md)).
