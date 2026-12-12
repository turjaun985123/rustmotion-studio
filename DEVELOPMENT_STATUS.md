# Development Status

Last updated: 2026-12-12 (Phase 2 implementation; CI verdict pending).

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

- Phase 2 code complete locally (written + formatted only; no
  local build/test per workspace law). Awaiting the CI verdict on
  the Phase 2 push: fmt, clippy, unit tests, both example
  renders, frame verification, artifacts.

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

1. Phase 2 CI verdict: record run id, adapter, frame
   verification numbers, and visual frame inspection here.
2. Phase 3 planning — on user order only.
3. Keep CI green on every push; report every verdict.
