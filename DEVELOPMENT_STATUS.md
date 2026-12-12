# Development Status

Last updated: 2026-12-12 (Phase 2 CI gate green).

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
- Phase 3 is unblocked by the gate but not started; it needs its
  own launch order.

## Outstanding

- Phase 3 (audio/dialogue/subtitles/compositing/MP4) — not
  started; needs its own launch order.
- Morph targets, animation state machines, physics/particles,
  editor — later phases (see ROADMAP.md).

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

## Next exact tasks

1. Phase 3 planning (audio/dialogue/subtitles/MP4) — on user
   order only.
2. Keep CI green on every push; report every verdict.
