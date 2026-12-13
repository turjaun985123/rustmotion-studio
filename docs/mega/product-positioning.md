# Product positioning (RM-1951, RM-1952, RM-1992)

Status: Phase A write-all draft. Every capability statement below is
grounded in `README.md`, `PROGRAM_STATUS.md` (570/10,000 items closed
at commit `4fb8d17`), and the existing `docs/` set. Nothing here is a
new claim; where proof is missing, this page says so.

## One paragraph

RustMotion Studio is a deterministic, agent-directed 3D production
engine: a scene is a versioned declarative project file (RON) or an
RMScript program, animation is exact-frame keyframe evaluation with
no wall clock, rendering is headless wgpu offscreen output, and every
render/export emits machine-readable manifests so the output is
proof-carrying — frame counts, dimensions, hashes, adapter identity,
and validation results travel with the artifact instead of living in
someone's memory of a render session.

## Who it is for

- Agent-operated studios: an AI agent (or a script) builds, edits,
  previews, renders, and exports through typed session commands, an
  MCP stdio server, or RMScript — with validation after every
  mutation and an audit log.
- Solo creators who want reproducible video: same project + same
  assets + same version = same frames, on a local GPU machine or in
  CI.
- Bangla-first short-form production: Bangla subtitle shaping with
  real conjuncts (bundled OFL Noto fonts), EN/BN editor UI, and
  dialogue templates are first-class, not an afterthought.

## Who it is not for (non-goals)

- Not a general-purpose game engine; no gameplay runtime.
- Not a DCC replacement (no mesh modelling/sculpting; glTF is the
  interchange path).
- Not a cloud render farm. GitHub Actions here is proof/preview
  only; production rendering belongs on the user's own GPU machine.
- Not a real-time viewport editor: editor preview is rendered
  frames by design, so preview pixels equal export pixels.
- No physics/particles/animation-state-machine claims beyond what
  `PROGRAM_STATUS.md` records as CI-proven for a given wave.

## Honest proof boundary

- CI proof runs on Mesa llvmpipe software Vulkan. It proves
  pipeline correctness, not GPU performance.
- Real-GPU rendering on the maintainer's Vega 7 and real-display
  editor interaction are **unverified** as of this writing. No GPU
  performance numbers are claimed anywhere in this docs set.
- v0.1.0 is released; the 10,000-item program is in progress
  (570/10,000 at the ledger commit above). Feature status per wave
  lives in `PROGRAM_STATUS.md`, which wins over this page.

## Capability matrix (summary; detail in linked docs)

| Surface | State | Evidence |
| --- | --- | --- |
| Native CLI (`rustmotion`) | CI-proven | `docs/CLI_REFERENCE.md`, README quick start |
| Headless wgpu render (llvmpipe) | CI-proven | `docs/HEADLESS_RENDERING.md`, render manifests |
| Real GPU (Vega 7) render | **Unverified** | README limitations |
| Editor (Tauri+React) | Built + screenshotted in CI; real-display unverified | `docs/EDITOR.md` |
| RMScript + VM + LSP/REPL/debugger | CI-proven (Waves 7-8) | `docs/RMSCRIPT.md`, cookbook |
| MCP / agent session control | CI-proven, conformance-tested | `docs/MCP.md`, `skills/rustmotion-control/` |
| Web runtime (WASM, WebGL2 tier) | CI-proven (Wave 19) | `docs/WEB.md` |
| Rigging / character animation | CI-proven per wave ledger | `docs/RIGGING.md`, `docs/CHARACTER_ANIMATION.md` |
| Audio mix + subtitles (EN/BN) | CI-proven | `docs/AUDIO.md`, `docs/SUBTITLES.md` |
| MP4 export (H.264/HEVC/AV1, loudnorm, chapters) | CI-proven, ffprobe-validated | `docs/EXPORT.md` |
| Distributed chunk render | Dispatch-proven in CI (proof only) | `docs/WORKERS.md`, `docs/GITHUB_ACTIONS.md` |
| Templates | 3 built-ins CI-proven; 3 new in this slice pending CI | `docs/TEMPLATES.md`, `product-templates-gallery.md` |
| Plugins | Capability-scoped, per ledger | `docs/PLUGINS.md` |

Rule: a cell moves to "CI-proven" only with a green CI run recorded
in `PROGRAM_STATUS.md`. This page must be re-checked at each release
(see `product-release-policy.md`).
