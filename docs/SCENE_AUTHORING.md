# Scene authoring

A RustMotion project is a directory with one `project.ron` file
plus the assets it references (GLB models, audio, images, an
optional custom font). The format is RON — human-readable,
diff-friendly, and designed so an AI coding agent can author it
directly. Everything is evaluated by exact frame number: rendering
frame 50 alone gives the identical result to frame 50 inside a
sequence. There is no wall clock anywhere in evaluation, which is
what makes chunked and CI rendering safe.

This guide is the practical tour. The field-by-field reference is
[PROJECT_FORMAT.md](PROJECT_FORMAT.md); the worked examples are
`projects/examples/spinning-cube` (v1), `character-walk` (v2), and
`fox-dialogue` (v3). Start from `rustmotion new my-film` and edit.

## The shape of a project

```ron
(
    format_version: 3,
    name: "my-film",
    width: 640,
    height: 360,
    fps: 30,
    duration_frames: 360,          // 12 seconds at 30 fps
    background: (r: 0.03, g: 0.05, b: 0.09, a: 1.0),
    camera: (
        position: (x: 0.0, y: 1.35, z: 3.4),
        look_at: (x: 0.0, y: 0.35, z: 0.0),
        fov_degrees: 45.0,
        near: 0.1,
        far: 100.0,
    ),
    lights: (
        directional: Some((
            direction: (x: -0.5, y: 1.0, z: 0.45),
            color: (r: 1.0, g: 0.95, b: 0.88, a: 1.0),
            intensity: 1.15,
        )),
        ambient: (color: (r: 0.7, g: 0.8, b: 1.0, a: 1.0), intensity: 0.32),
    ),
    objects: [ /* primitives */ ],
    tracks: [ /* keyframe animation */ ],
    characters: [ /* GLB characters (v2+) */ ],
    actions: [ /* character clip timeline (v2+) */ ],
    camera_track: Some(( /* camera motion (v2+) */ )),
    audio_clips: [ /* v3+ */ ],
    dialogue: [ /* v3+ */ ],
    layers: [ /* overlay layers (v3+) */ ],
    transitions: [ /* v3+ */ ],
)
```

Colors in the 3D scene (`background`, light colors,
`material.base_color`) are **linear-space** floats in `[0, 1]`;
the renderer outputs sRGB PNGs. Overlay colors (subtitles, layers,
transitions) are sRGB bytes `0..=255`, because overlays are drawn
on the final sRGB frame. Mixing these up is the most common
authoring surprise: a linear `0.5` is much brighter than sRGB 128.

## Primitives and keyframe tracks

Objects are `Cube`, `Plane`, or `Sphere` with a transform
(position, Euler rotation in degrees applied X then Y then Z,
scale) and a diffuse base color. Shading is diffuse-only:
directional + ambient, depth-buffered, no PBR, shadows, or
transparency (see Limitations in the README).

```ron
objects: [
    (
        id: "cube",
        kind: Cube,
        transform: (
            position: (x: 0.0, y: 0.0, z: 0.0),
            rotation_euler_deg: (x: 18.0, y: 0.0, z: 0.0),
            scale: (x: 1.25, y: 1.25, z: 1.25),
        ),
        material: (base_color: (r: 0.85, g: 0.30, b: 0.05, a: 1.0)),
    ),
],
tracks: [
    (
        target: "cube",
        property: RotationEulerDeg,   // or Position / Scale
        loop_mode: Once,             // Once / Loop / PingPong
        keys: [
            (time: 0.0, value: (x: 18.0, y: 0.0, z: 0.0), easing: Linear),
            (time: 2.0, value: (x: 18.0, y: 360.0, z: 0.0), easing: Linear),
        ],
    ),
],
```

Key times are in seconds. Easings: `Linear`, `Step` (hold),
`Smoothstep`, `Cubic` (ease-in-out), and
`Bezier(x1: …, y1: …, x2: …, y2: …)` with x components in
`[0, 1]`. Object and character ids share one namespace, so camera
targets are unambiguous; duplicate ids are rejected.

## Characters (format v2+)

Inspect the asset before authoring — never guess clip names:

```sh
rustmotion inspect assets/Fox.glb
```

That prints joints, clip names with durations, mesh/material/
texture counts, and rest-pose bounds as JSON. Then:

```ron
characters: [
    (
        id: "fox",
        asset: "assets/Fox.glb",   // project-relative, no ".."
        transform: (
            position: (x: 0.0, y: 0.0, z: 0.0),
            rotation_euler_deg: (x: 0.0, y: 90.0, z: 0.0),
            scale: (x: 0.01, y: 0.01, z: 0.01),
        ),
        root_motion: false,
    ),
],
actions: [
    (character: "fox", clip: "Survey", start_frame: 0,
     duration_frames: 30, loop_mode: Once),
    (character: "fox", clip: "Walk", start_frame: 20,
     duration_frames: 70, blend_in_frames: 10, loop_mode: Loop),
],
```

Overlapping actions for one character are allowed only when the
later action's `blend_in_frames` covers the overlap — that overlap
is the crossfade. `rustmotion validate` opens the GLB and checks
every named clip exists. Supported glTF subset, typed errors for
morph targets / Draco / alpha-blend materials and friends, and
the root-motion rule are documented in
[CHARACTER_ANIMATION.md](CHARACTER_ANIMATION.md).

## Camera track (format v2+)

One motion over a frame range, plus optional deterministic seeded
shake. Motions: `Keyframed` (position/look-at/fov key tracks),
`Orbit` (with push-in/pull-back via radius and height), `Dolly`,
`Follow` (frame-exact smoothing), and `Tracking`. Progress clamps
outside the track range, so framing holds before and after.

```ron
camera_track: Some((
    start_frame: 0,
    duration_frames: Some(90),
    motion: Orbit(
        center: (x: 0.0, y: 0.35, z: 0.0),
        radius_start: 3.4,
        radius_end: Some(2.6),
        height_start: 1.0,
        height_end: Some(0.7),
        angle_start_deg: -40.0,
        angle_end_deg: 40.0,
    ),
    shake: Some((amplitude: 0.02, frequency_hz: 8.0, seed: 42)),
)),
```

Full reference: [CAMERA_SYSTEM.md](CAMERA_SYSTEM.md). Note that
follow/orbit targets track object positions and character
*placement* — character root motion is not included.

## Audio and dialogue (format v3+)

Audio clips (WAV/MP3/OGG/FLAC, decoded with Symphonia) and
dialogue lines are mixed deterministically to 48 kHz stereo:
trim, gain in dB, fades, looping, and a soft-knee limiter whose
pre-limiter peak is always reported. Dialogue lines carry text,
optional voice audio, language, emotion, and optional word
timings for karaoke subtitle highlighting. The engine never
synthesizes voice — bring your own recordings or TTS WAVs.

See [AUDIO.md](AUDIO.md) for the clip/dialogue fields and mixing
limits (linear-interpolation resampling; >2-channel sources use
the first two channels).

## Subtitles (format v3+)

Subtitles come from dialogue lines plus explicit `subtitle_cues`,
are burned into frames by the compositor (preview pixels are
final pixels), and are also embedded as a soft `mov_text` track
on export unless `--no-soft-subtitles`. Bangla conjuncts are
shaped with real OpenType shaping (harfrust via cosmic-text) and
bundled OFL Noto Sans + Noto Sans Bengali fonts, so স্কুলে /
বিশ্বাস / ক্ষমা / বন্ধু render correctly with no system-font
dependence. A custom font can be set per project
(`subtitle_style.font_file`, project-relative).

Style fields and SRT/VTT/JSON interchange:
[SUBTITLES.md](SUBTITLES.md).

## Overlay layers and transitions (format v3+)

Layers draw over the rendered 3D frame in normalized frame
coordinates: `Text`, `Rect`, `Image` (PNG/JPEG asset), and
`LowerThird`. Each has a start frame, duration, position,
optional size, opacity, fades, and keyframed offset/scale.
Transitions (`FadeIn/Out`, `DissolveIn/Out`, `SlideIn/Out`,
`WipeIn/Out`, `ZoomIn/Out`) operate at the single scene's
boundaries — multi-scene projects do not exist yet; a project is
one scene plus overlays.

The fox-dialogue example exercises all of these: title text
layer, lower-third, badge image, dissolve-in, fade-out.

## Authoring loop

```sh
rustmotion validate my-film                      # fast, catches typos/assets
rustmotion preview my-film --frame 150 --output preview.png
rustmotion render my-film --frames 0-359 --output output/my-film
rustmotion verify-frames output/my-film --expect-count 360 --width 640 --height 360
rustmotion export my-film --output output/my-film.mp4 --quality standard
```

Or open the project in the visual editor and edit the timeline
there — it writes the same `project.ron` ([EDITOR.md](EDITOR.md)).
Validation rules and version gating are in
[PROJECT_FORMAT.md](PROJECT_FORMAT.md).
