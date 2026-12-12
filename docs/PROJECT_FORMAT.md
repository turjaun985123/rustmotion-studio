# Project format (`project.ron`)

A project is a directory containing `project.ron` and the assets
it references. Commands accept either the project directory or the
`.ron` file itself. The format is RON (Rusty Object Notation):
comments with `//`, named fields, `Some(…)` / `None` for options,
bare enum variants (`Cube`, `Loop`, `Bottom`).

The format is versioned. This build reads versions **1–3**
(`MIN_FORMAT_VERSION = 1`, `CURRENT_FORMAT_VERSION = 3`) and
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
  with "unsupported format_version 99 (this build reads versions
  1..=3)". Breaking format changes bump the version; loaders
  never guess.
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
- tracks target existing objects; key values finite; easing
  parameters valid (Bezier x in `[0, 1]`);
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
