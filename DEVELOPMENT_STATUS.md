# Development Status

Last updated: 2026-12-12 (Phase 4 CI gate green).

## Completed

- Phase 1 foundation, CI gate GREEN 2026-12-12 (run 48954024313):
  wgpu-first headless renderer, RON project format v1,
  deterministic keyframes, CLI, spinning-cube example rendered to
  a verified 60-frame PNG sequence on llvmpipe.
- Phase 2 decision recorded: owned glTF import + deterministic
  CPU skinning (new crate rm-character), not a Bevy adapter —
  reasons in docs/ARCHITECTURE.md.
- rm-character: GLB/glTF parser (hierarchy, meshes, materials,
  base-color textures, skins, clips with linear/step/cubic-spline
  interpolation), typed Unsupported errors, pose evaluation with
  crossfade blending / speed / loop modes / root-motion toggle,
  CPU linear-blend skinning, inspect manifest.
- rm-core format v2: characters, action timeline with overlap
  validation, camera track (keyframed/orbit/dolly/follow/
  tracking + seeded shake). Format v1 projects load unchanged.
- rm-render: textured/vertex-colored/double-sided/alpha-mask
  drawing through the same pipeline as primitives; evaluated
  camera per frame; character assets loaded once per job.
- rm-cli: `inspect` command; `validate` opens GLB assets and
  checks named clips; render/preview load character assets.
- Example projects/examples/character-walk: Khronos Fox (CC0
  model, CC BY 4.0 rig/animation, attribution in
  assets/LICENSE.md), Survey -> Walk crossfade, orbit push-in
  camera, 640x360, 30fps, 90 frames.
- CI renders and verifies both examples and uploads both frame
  artifacts.

## Current

- **Phase 4 CI gate: GREEN.** Run 48965131909 on commit fb78a6d
  (2026-12-12), both jobs: core (fmt, clippy -D warnings, 73 Rust
  tests, Phase 1/2 renders + Phase 3 MP4 export unchanged) and
  editor (npm ci, typecheck, 17 vitest tests, frontend build,
  bridge tests incl. real preview render on lavapipe — 11 tests,
  Tauri shell clippy + binary build, headless-Chrome screenshot
  artifact). Screenshot visually inspected: hierarchy, viewport
  with Bangla title/subtitle (karaoke highlight), dialogue
  inspector, timeline tracks (actions/camera/audio/dialogue/
  layers/transitions) with playhead at frame 50, export bar,
  DEMO MODE label. Three fix rounds preceded green (bridge
  lifetime, InspectReport import path x2) plus one layout polish
  from inspecting the first screenshot. No local build/test was
  run (only cargo fmt/generate-lockfile + npm lockfile).
  Real-display Tauri interaction and preview latency remain the
  user's verdict on their PC; packaging (.deb/AppImage) is
  configured but not built in CI.

- **Phase 3 CI gate: GREEN.** Run 48961029935 on commit ece122a
  (2026-12-12): fmt, clippy -D warnings, 63 unit tests, release
  build, Phase 1 cube + Phase 2 character renders unchanged,
  dialogue validate, SRT/VTT/mix export, MP4 export, ffprobe
  assertions, subtitle still extraction + verification, artifact
  upload — all passed on llvmpipe (Mesa 25.2.8, Vulkan Cpu).
  - MP4: 12.000s, 640x360, 30fps, 360 frames, h264 + AAC 48kHz
    stereo + mov_text soft subtitles, 1,410,140 bytes.
  - Audio mix: 5 clips, peak 0.325 (no limiting), RMS 0.080.
  - Stills at 1.5/5/8/10.5s visually inspected: Bangla subtitles
    correctly shaped with conjuncts (স্কুলে karaoke-highlighted,
    ক্ষমা, বন্ধু), no tofu, title শিয়ালের গল্প and lower-third
    present, English line clean, badge image layer visible.
  - Five fix rounds preceded green (2 clippy, 1 test assertion,
    1 RON Option, 1 real bug: centered text clipped in sprites,
    caught by inspecting artifact stills, regression test added).
    No local build/test was run.
- rm-audio (Symphonia
  decode, deterministic 48 kHz mixing, soft limiter), rm-compositor
  (overlay layers, subtitle burn-in with bundled OFL Noto fonts and
  real Bangla conjunct shaping, karaoke, transitions, SRT/VTT/JSON),
  rm-encoding (FFmpeg MP4 + ffprobe validation), format v3
  (audio/dialogue/subtitles/layers/transitions; v1/v2 unchanged),
  CLI export/subtitles/mix, fox-dialogue 12s example with
  procedurally generated placeholder audio. CI exports the MP4,
  asserts h264+aac+mov_text/duration/resolution, extracts
  subtitle-timestamp stills, and uploads them as artifacts.
- **Phase 2 CI gate: GREEN.** Run 48958474498 on commit 5911152
  (2026-12-12): fmt, clippy -D warnings, 40 unit tests, release
  build, cube validate/render/verify, Fox inspect, character
  validate/render/verify, and both artifact uploads all passed.
  - Adapter: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan, Cpu
    device, Mesa 25.2.8 — software rendering, no physical GPU.
  - Character frames: 90 PNGs at 640x360; verify-frames reported
    min luminance stddev 19.77 (non-blank) and first/mid mean
    abs diff 2.08 (motion present), zero failures. Cube example
    unchanged: 60 frames, stddev 31.07, diff 1.78.
  - Inspect proof: 24 joints, clips Survey 3.417s / Walk 0.708s /
    Run 1.158s, 1728 vertices, 576 triangles, 1024x1024 texture.
  - Downloaded frames visually inspected: frame 5 Survey pose,
    frame 50 mid-walk stride, textured fox correctly framed by
    the orbiting push-in camera. Not a T-pose, not mangled.
  - Three CI fix rounds preceded the green run (Vec3 Add/Sub
    trait impls, elided lifetimes, dead Mesh byte helpers), each
    diagnosed from the failing log. No local build/test was run.
- Phase 3 was launched by the user 2026-12-12 15:43 +06.

## Outstanding

- Phase 5 (cloud/distributed rendering) — not started; needs its
  own launch order after the Phase 4 gate.
- Morph targets, animation state machines, physics/particles,
  live embedded viewport, multi-scene — later phases.

## Known limits (honest)

- Diffuse-only shading: no PBR, shadows, transparency (alpha
  blend is a typed load error), or post-processing yet.
- CPU skinning, up to 4 joints per vertex; normals under
  non-uniform scale are approximate (no normal matrix).
- Camera follow targets track placement, not root motion.
- Per-frame GPU buffer creation; texture upload is cached.
- Linux rendering is Vulkan-only by design (RADV/lavapipe).
- Colors are linear in project/assets; no tone mapping yet.
- Real-GPU rendering on the user's Vega 7 PC is unverified;
  CI proof is llvmpipe software rendering.
- Audio resampling is linear interpolation; >2-channel sources
  use the first two channels. Multi-scene projects deferred;
  transitions operate at one scene's boundaries.

## Next exact tasks

1. Phase 5 planning (cloud/distributed rendering) — on user
   order only.
2. Keep CI green on every push; report every verdict.
