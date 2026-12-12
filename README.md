# RustMotion Studio

A Rust-powered, code-first animation and video production platform:
describe a scene in a declarative project file, animate it with
deterministic keyframes, and render exact frames headlessly — on a
local machine or in GitHub Actions CI.

**Status: Phase 5 (distributed rendering).** What works today,
proven in CI:

- A versioned RON project format (`project.ron`) an AI coding agent
  can author directly.
- Primitive 3D scene: cube, plane, sphere; perspective camera;
  directional + ambient lighting; depth-buffered WGSL shading.
- Deterministic keyframe animation (linear/step/smoothstep/cubic/
  Bezier easing, once/loop/ping-pong) sampled by exact frame number —
  no wall clock anywhere in evaluation.
- Headless wgpu offscreen rendering to a PNG sequence, with the
  adapter used (real GPU or Mesa lavapipe software Vulkan) reported
  in the log and in `render-manifest.json`.
- Frame-sequence verification (count, dimensions, non-blank content,
  motion between frames) — the seed of distributed-render checks.
- GLB/glTF characters: skeletal animation clips on an action
  timeline with crossfade blending, speed, loop modes, and a
  root-motion toggle; deterministic CPU skinning; base-color
  textures, vertex colors, double-sided and alpha-mask materials.
- Camera track: keyframed position/look-at/fov, orbit, dolly
  (push-in/pull-back), follow with frame-exact smoothing, tracking
  shots, and deterministic seeded shake.
- `rustmotion inspect model.glb` — joints, clips, meshes as JSON,
  the asset manifest for AI-agent authoring.
- Audio timeline: WAV/MP3/OGG/FLAC clips + dialogue lines mixed
  deterministically to 48 kHz stereo (trim, gain dB, fades, loop,
  soft-knee limiter with reported peaks).
- Subtitles: Bangla + English burn-in with real complex-text
  shaping (bundled OFL Noto fonts, conjuncts proven by test),
  karaoke word highlighting, SRT/VTT/JSON export, soft mov_text
  track in MP4.
- Compositing: text/rect/image/lower-third overlay layers with
  keyframed offset/scale and fades; fade/dissolve/slide/wipe/zoom
  transitions.
- MP4 export via FFmpeg subprocess (H.264/AAC), ffprobe-validated
  before success is reported. The 12-second `fox-dialogue`
  example exports end to end in CI.
- Visual editor: Tauri 2 + React desktop app over the
  `rm-editor-bridge` backend — scene hierarchy, rendered-frame
  preview at the playhead, inspector, and a multi-track timeline
  (drag/trim/split/duplicate/delete, snapping, zoom, lock/hide).
  The same UI runs in browser demo mode with bundled example
  data; CI screenshots it on every push. See
  [docs/EDITOR.md](docs/EDITOR.md).

- Distributed rendering: `plan` splits a frame range into
  chunks, parallel jobs render slices, `assemble` verifies every
  chunk/frame by hash before encoding the MP4. The
  `render-video.yml` workflow dispatches it as a chunk matrix.
  CI renders are proof/preview; production rendering belongs on
  your own GPU machine — see
  [docs/GITHUB_ACTIONS.md](docs/GITHUB_ACTIONS.md).

Not yet (see [ROADMAP.md](ROADMAP.md)): live embedded 3D
viewport (rendered-frame preview first, by design),
physics/particles, multi-scene projects.

## Quick start

```sh
# Validate the example project
cargo run --release -p rm-cli -- validate projects/examples/spinning-cube

# Render 60 frames (640x360, 30fps) headlessly
cargo run --release -p rm-cli -- render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube

# Verify the sequence
cargo run --release -p rm-cli -- verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360

# Scaffold your own project
cargo run --release -p rm-cli -- new my-film
cargo run --release -p rm-cli -- preview my-film --frame 15 --output preview.png

# Character example: inspect the asset, validate, render 90 frames
cargo run --release -p rm-cli -- inspect projects/examples/character-walk/assets/Fox.glb
cargo run --release -p rm-cli -- validate projects/examples/character-walk
cargo run --release -p rm-cli -- render projects/examples/character-walk \
  --frames 0-89 --output output/character-walk

# Phase 3: export the 12s dialogue scene to MP4 (needs ffmpeg)
cargo run --release -p rm-cli -- export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
cargo run --release -p rm-cli -- subtitles projects/examples/fox-dialogue \
  --format srt --output output/subtitles.srt
cargo run --release -p rm-cli -- mix projects/examples/fox-dialogue \
  --output output/mix.wav

# Phase 5: distributed render — plan, render chunks, assemble
cargo run --release -p rm-cli -- plan projects/examples/fox-dialogue \
  --chunk-size 60 --output plan.json
cargo run --release -p rm-cli -- render-chunk projects/examples/fox-dialogue \
  --plan plan.json --chunk 0 --output chunks/chunk-0
# ... render chunks 1-5 the same way (or dispatch render-video.yml) ...
cargo run --release -p rm-cli -- assemble projects/examples/fox-dialogue \
  --plan plan.json --chunks chunks --output final.mp4
```

A Vulkan driver is required: a real GPU driver, or Mesa lavapipe
(`mesa-vulkan-drivers` on Debian/Ubuntu) for software rendering.
Pass `--force-fallback-adapter` to require the software adapter —
that is what CI does, so the proof never depends on a physical GPU.

All CLI status output is one JSON object per line. Exit codes:
0 success, 2 usage/validation, 3 render/GPU failure, 4 I/O failure,
5 output verification failure, 6 encode (FFmpeg) failure.

## Layout

| Crate | Responsibility |
| --- | --- |
| `crates/rm-core` | Versioned project/scene model, RON loading, validation |
| `crates/rm-animation` | Deterministic keyframe evaluation and easing |
| `crates/rm-character` | glTF/GLB import, skeletal animation, CPU skinning |
| `crates/rm-render` | Headless wgpu offscreen renderer, PNG output |
| `crates/rm-audio` | Audio decode, deterministic mixing, WAV export |
| `crates/rm-compositor` | Overlay layers, subtitles, transitions, text shaping |
| `crates/rm-encoding` | FFmpeg MP4 encode + ffprobe validation |
| `crates/rm-cli` | The `rustmotion` binary |
| `crates/rm-editor-bridge` | Editor backend: open/edit/save/preview/export |
| `crates/rm-distributed` | Render plans, chunk manifests, assembly verification |
| `editor/` | Tauri 2 + React visual editor (own Cargo workspace for the shell) |

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for design
decisions, [docs/CHARACTER_ANIMATION.md](docs/CHARACTER_ANIMATION.md)
and [docs/CAMERA_SYSTEM.md](docs/CAMERA_SYSTEM.md) for the Phase 2
authoring guides, [docs/AUDIO.md](docs/AUDIO.md),
[docs/SUBTITLES.md](docs/SUBTITLES.md), and
[docs/EXPORT.md](docs/EXPORT.md) for Phase 3,
[docs/EDITOR.md](docs/EDITOR.md) for Phase 4,
[docs/GITHUB_ACTIONS.md](docs/GITHUB_ACTIONS.md) for Phase 5, [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) for exact
current state, and [ROADMAP.md](ROADMAP.md) for the phase plan.

## License

MIT — see [LICENSE](LICENSE).
