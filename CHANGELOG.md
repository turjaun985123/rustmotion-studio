# Changelog

All notable changes to RustMotion Studio are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-12

First public release: Phases 1–6 of the roadmap. Everything below
is proven in GitHub Actions CI on Mesa llvmpipe (software Vulkan)
unless stated otherwise — that proves pipeline correctness, not
GPU performance. Real-GPU rendering and real-display editor
interaction are unverified in this release (see Known limits).

### Added

- **Phase 1 — Foundation.** Cargo workspace; versioned RON
  project format v1 with typed validation; deterministic keyframe
  animation (linear/step/smoothstep/cubic/Bezier easing,
  once/loop/ping-pong) sampled by exact frame number; headless
  wgpu offscreen renderer (cube/plane/sphere, perspective camera,
  directional + ambient lighting, depth buffer, WGSL shading) to
  PNG sequences with the adapter reported in logs and
  `render-manifest.json`; CLI `new` / `validate` / `render` /
  `preview` / `verify-frames` with JSON-lines output and
  meaningful exit codes; spinning-cube example rendered and
  verified in CI.
- **Phase 2 — Animation & characters.** Owned glTF/GLB import
  (`rm-character`) with deterministic CPU linear-blend skinning —
  chosen over a Bevy adapter for one renderer and frame-exact
  poses; skeletal clips on an action timeline with crossfade
  blending, speed, loop modes, root-motion toggle; base-color
  textures, vertex colors, double-sided and alpha-mask
  materials; camera track (keyframed/orbit/dolly/follow/tracking
  + deterministic seeded shake); format v2 (v1 projects load
  unchanged); `rustmotion inspect` asset manifest JSON;
  character-walk example (Khronos Fox, CC0 model / CC BY 4.0
  rig and animation, attribution in the example) rendered in CI.
- **Phase 3 — Video production.** Audio timeline (WAV/MP3/OGG/
  FLAC via Symphonia) and dialogue mixed deterministically to
  48 kHz stereo with trim/gain/fades/loop and a soft-knee limiter
  with reported peaks; Bangla + English subtitle burn-in with
  real complex-text shaping (bundled OFL Noto Sans + Noto Sans
  Bengali, conjuncts proven by test), karaoke word highlighting,
  SRT/VTT/JSON export, soft `mov_text` track; compositing layers
  (text/rect/image/lower-third) and fade/dissolve/slide/wipe/
  zoom transitions; MP4 export via FFmpeg subprocess
  (H.264/AAC), ffprobe-validated; format v3; CLI `export` /
  `subtitles` / `mix`; 12-second fox-dialogue example exported
  end to end in CI.
- **Phase 4 — Visual editor.** Tauri 2 + React desktop editor
  over the Tauri-independent `rm-editor-bridge` backend
  (open/edit with undo-redo/atomic save/preview/export, edits
  validated by the core model before commit); scene hierarchy,
  rendered-frame preview at the playhead, inspector, multi-track
  timeline (drag/trim/split/duplicate/delete, snapping, zoom,
  lock/hide); browser demo mode with bundled example data,
  screenshotted in CI on every push.
- **Phase 5 — Distributed rendering.** `rm-distributed` chunk
  planning (64-chunk cap), hash-sealed render plans, chunk
  manifests with per-frame SHA-256 and adapter identity, and
  assembly verification that refuses missing/duplicate/mixed/
  corrupt chunks before encoding; CLI `plan` / `render-chunk` /
  `assemble`; dispatch-only `render-video.yml` workflow (plan →
  chunk matrix → assemble, read-only token, no secrets),
  dispatch-proven with the fox-dialogue example. CI rendering is
  proof/preview only, not a production render farm.
- **Phase 6 — Production readiness.** Resource governance on
  `render` / `preview` / `export` / `render-chunk` / `assemble`:
  `--profile standard|low-resource` (low-resource targets
  ~6–8 GiB RAM machines: 2 workers, 1536 MiB budget, 1280×720
  cap), `--workers`, `--memory-budget-mb`, `--config`, with
  precedence flags > `RUSTMOTION_PROFILE` / `RUSTMOTION_WORKERS`
  / `RUSTMOTION_MEMORY_BUDGET_MB` env > `rustmotion.toml` >
  defaults; invalid values rejected with exit 2, never clamped;
  effective limits printed in every log and manifest. Frame
  rendering stays sequential, one frame in flight streamed to
  disk; workers bound FFmpeg encoder threads and recommended
  chunk concurrency. `rustmotion frame-stats <png>` golden-image
  statistics (dimensions, per-channel mean/stddev, 8×8 block
  hash) compared in CI against `tests/golden/stats.json` with
  tolerances — no golden PNGs committed. Release packaging:
  Linux x86_64 CLI tarball and editor `.deb` (AppImage bundle
  target configured; see the release page for attached assets).
  Documentation set: installation, getting started, scene
  authoring, project format, CLI reference, headless rendering,
  troubleshooting, contributing.

### Known limits

- Diffuse-only shading: no PBR, shadows, transparency, or
  post-processing. Alpha-blend materials, morph targets, and
  Draco/meshopt compression are typed load errors, never silent
  wrong rendering.
- Single scene plus overlay layers; no multi-scene projects.
  Transitions operate at one scene's boundaries.
- No physics, particles, animation state machines, or live
  embedded 3D viewport (editor preview is rendered frames, by
  design — preview pixels equal export pixels).
- CI proof is Mesa llvmpipe software Vulkan. Real-GPU rendering
  (maintainer's Vega 7) and real-display editor interaction are
  unverified; no GPU performance claims are made.
- CPU skinning, up to 4 joints per vertex; normals under
  non-uniform scale are approximate; camera follow targets track
  placement, not root motion; linear colors with no tone mapping.
- Audio resampling is linear interpolation; sources with more
  than 2 channels use the first two. MP3/OGG/FLAC decode paths
  exist via Symphonia; the CI-proven example audio is WAV.
- FFmpeg + ffprobe are required for MP4 export/assembly.
- GitHub Actions is proof/preview only — production rendering
  belongs on your own GPU machine.

[Unreleased]: https://github.com/turjaun985123/rustmotion-studio/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/turjaun985123/rustmotion-studio/releases/tag/v0.1.0
