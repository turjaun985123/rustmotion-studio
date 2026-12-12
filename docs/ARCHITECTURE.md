# Architecture

## Philosophy

Everything controllable through code, editable through visual tools
(later), and renderable automatically through CI. An AI coding agent
authors a project by writing `project.ron`; the CLI validates and
renders it; frames are verified before anything consumes them.

## Crates (Phase 1: four, no placeholders)

- **rm-core** — the versioned project/scene model. Serde + RON,
  typed validation errors with useful messages (bad fps/resolution/
  format version, duplicate object ids, unknown track targets are
  all rejected). No rendering or GUI dependency, so the same model
  drives the CLI today and the editor later.
- **rm-animation** — deterministic keyframe evaluation. Tracks of
  `f32`/`[f32; 3]` keys, easing (linear, step, smoothstep, cubic,
  cubic-Bezier), loop modes (once/loop/ping-pong). Sampling is a pure
  function of exact frame + fps; there is no wall clock in the
  system, which is what makes chunked/parallel rendering safe.
- **rm-render** — headless wgpu offscreen renderer. Perspective
  camera with look-at, depth buffer, WGSL directional + ambient
  shading, cube/plane/sphere geometry, correct 256-byte row-padding
  handling on readback, PNG via the `image` crate.
- **rm-cli** — the `rustmotion` binary: `new`, `validate`, `render`,
  `preview`, `verify-frames`. JSON log lines, meaningful exit codes,
  `render-manifest.json` with the project SHA-256, frame range,
  resolution, fps, adapter identity, and frame list.

New crates are created only when a phase needs them — the master
prompt's 17-crate sketch is a destination map, not a starting point.

## Why wgpu-first, Bevy deferred

The master prompt proposed Bevy from day one. The Phase 1 ruling
(2026-12-12) is wgpu-direct instead:

- The Phase 1 gate is "a cube renders to PNG in headless CI".
  Bevy's headless render-to-image path shifts between versions and
  its compile cost is heavy for a 6–8 GB RAM machine; wgpu-direct
  headless rendering on Mesa lavapipe is already proven in CI by
  the TaleRender project (wgpu 30.0.2, pinned here for the same
  reason).
- The scene/project format is engine-agnostic, so nothing is thrown
  away: **Bevy arrives in Phase 2 as the character/glTF adapter
  behind rm-render's boundary**, where its glTF loader, skeletal
  animation, and animation graph earn their weight. Rapier comes
  with it for physics, version-matched to that Bevy.

## Rendering decisions

- **Adapter honesty.** The renderer reports the adapter name,
  backend, and device type in every log and manifest. If no adapter
  exists it errors loudly; it never silently substitutes a different
  rendering path. `--force-fallback-adapter` requires the software
  adapter (CI proof mode).
- **Linux = Vulkan only.** RADV on the production PC, lavapipe in
  CI. This avoids silently landing on a GL path with different
  pixels. Other platforms use wgpu's default backend set.
- **Color.** The render target is `Rgba8UnormSrgb`; project colors
  are linear-space values and hardware performs the sRGB encode on
  store. PNG bytes are sRGB. No tone mapping or color grading yet
  (Phase 3+ compositing).
- **Normals** are transformed by the model matrix and normalized in
  the shader; under non-uniform scale this is approximate (a normal
  matrix lands with the material system in Phase 2/3).
- **Per-frame buffer creation** is deliberately simple in Phase 1
  (60-frame proof, not a render farm). Buffer pooling arrives with
  the performance pass.

## GitHub Actions: proof, not a render farm

CI renders the example project to *prove* the pipeline headlessly
and uploads frames as a short-retention artifact. Using public-repo
Actions as a general-purpose production render farm for unrelated
video work risks violating GitHub's acceptable-use terms and losing
the account. The production renderer is the user's own PC
(Ryzen 5 PRO 5650G / Vega 7, Vulkan/RADV + VAAPI); CI is for
compilation, tests, and proof/preview renders. Distributed chunk
rendering (Phase 5) is designed around the same manifest +
verify-frames machinery, with that limit stated plainly.

## Phase 3 note: FFmpeg over GStreamer

The prompt suggested GStreamer with an FFmpeg option. The ruling is
FFmpeg (subprocess) first: one well-understood binary for H.264/MP4
assembly, audio muxing, and subtitle burn-in, instead of linking a
large plugin ecosystem into every build. Revisit only if a concrete
need appears.

## Project format

`project.ron`, format version 1: name, resolution, fps,
duration_frames, background, camera, lights, objects (id, primitive
kind, transform, material base color), and animation tracks bound to
object properties. Human-readable, diff-friendly, agent-authorable.
Breaking changes bump `format_version`; loaders reject versions they
do not understand rather than guessing.
