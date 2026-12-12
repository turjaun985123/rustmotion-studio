# Development Status

Last updated: 2026-12-12 (Phase 1 launch).

## Completed

- Architecture ruling recorded: wgpu-first, Bevy deferred to Phase 2
  as the character/glTF adapter (see docs/ARCHITECTURE.md).
- Cargo workspace with 4 crates (rm-core, rm-animation, rm-render,
  rm-cli), pinned toolchain (Rust 1.100.1) and dependencies
  (wgpu 30.0.2 — the version already proven headless on lavapipe in
  CI by TaleRender).
- rm-core: versioned RON project model + validation + evaluated
  transforms, with unit tests.
- rm-animation: deterministic keyframe tracks, 5 easings, 3 loop
  modes, frame-exact sampling, with unit tests.
- rm-render: headless wgpu offscreen renderer — perspective camera,
  depth buffer, directional + ambient WGSL shading,
  cube/plane/sphere, padded-row readback, PNG output, adapter
  reporting, loud failure with no adapter.
- rm-cli: `new`, `validate`, `render` (+ render-manifest.json with
  project SHA-256 and adapter identity), `preview`, `verify-frames`.
- Example project: projects/examples/spinning-cube (640x360, 30fps,
  60 frames, keyframed cube rotation over a ground plane).
- CI workflow: fmt, clippy -D warnings, unit tests, release build,
  headless render with forced software adapter, frame verification,
  artifact upload. (New repository — no prior workflows existed.)

## Current

- **Phase 1 CI gate: GREEN.** Run 48953714303 on commit daa85a7
  (2026-12-12): fmt, clippy -D warnings, 24 unit tests, release
  build, example validation, headless render of frames 0-59 with
  the software adapter forced, frame verification, and artifact
  upload all passed.
  - Adapter: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan, Cpu device,
    Mesa 25.2.8 — software rendering, no physical GPU involved.
  - Frames: 60 PNGs at 640x360; verify-frames reported
    min luminance stddev 31.07 (non-blank) and first/mid mean abs
    diff 1.78 (motion present), zero failures.
  - A downloaded frame was visually inspected: shaded orange cube
    (three distinctly lit faces) over a ground plane.
  - Four CI fix rounds preceded the green run (boxed RON error for
    clippy result_large_err, Mat4 Mul impl, test-only
    transform_point, CliError Debug, useless-vec in a test).
- Phase 2 is now unblocked by the gate, but not started; it needs
  its own launch order.

## Outstanding

- Phase 2 (characters/GLB/timeline/physics) — gated on Phase 1 green.
- Everything in ROADMAP.md Phases 3–6.

## Known limits (honest)

- Primitives only; no imported models, textures, shadows, PBR,
  transparency, or post-processing yet.
- Normals under non-uniform scale are approximate (no normal matrix).
- Per-frame GPU buffer creation; no pooling or caching yet.
- Linux rendering is Vulkan-only by design (RADV/lavapipe).
- Colors are linear in the project file; no tone mapping yet.
- No MP4/audio/subtitles/editor — later phases, not hidden stubs.

## Next exact tasks

1. Phase 2 planning (Bevy/glTF adapter spike) — on user order only.
2. Keep CI green on every push; report every verdict.
