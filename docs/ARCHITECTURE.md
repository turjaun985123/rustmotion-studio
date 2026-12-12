# Architecture

## Philosophy

Everything controllable through code, editable through visual tools
(later), and renderable automatically through CI. An AI coding agent
authors a project by writing `project.ron`; the CLI validates and
renders it; frames are verified before anything consumes them.

## Crates (twelve, no placeholders)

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
- **rm-render** — headless wgpu offscreen renderer. Two paths:
  the legacy diffuse pipeline (projects with default look —
  golden frames byte-identical) and the Wave 3 HDR pipeline
  (`advanced.rs`): PBR metallic-roughness, point/spot/hemisphere
  lights, directional shadow mapping with PCF, alpha-blend
  sorting, fog, bloom, tone mapping/grading/vignette, render
  profiles (Preview/Standard/Film). Persistent pipelines,
  cached render targets, and a buffer pool are reused across
  frames. See [RENDERING.md](RENDERING.md).
- **rm-character** (Phase 2) — glTF/GLB importing, skeleton and
  clip model, deterministic pose evaluation (clip sampling,
  crossfade blending, root-motion toggle), and CPU linear-blend
  skinning into model-space draw primitives. Unsupported glTF
  features are typed load errors, never silent wrong rendering.
- **rm-audio** (Phase 3) — Symphonia decoding (WAV/MP3/OGG/FLAC),
  deterministic 48 kHz stereo timeline mixing (trim/gain/fades/
  loop, soft-knee limiter with reported peaks), WAV export.
- **rm-compositor** (Phase 3) — 2D overlay layers (text/rect/
  image/lower-third), subtitle burn-in with karaoke highlighting,
  scene-boundary transitions (fade/dissolve/slide/wipe/zoom), and
  SRT/VTT/JSON subtitle interchange. Text shaping is harfrust via
  cosmic-text with bundled OFL Noto Sans + Noto Sans Bengali, so
  Bangla conjuncts shape identically everywhere.
- **rm-encoding** (Phase 3) — FFmpeg subprocess MP4 encode
  (libx264/AAC/mov_text) plus ffprobe validation reports.
- **rm-editor-bridge** (Phase 4) — the editor backend, independent
  of Tauri: open/edit (typed edits validated by rm-core before
  commit)/undo-redo/atomic save/preview frame/export with
  progress. The Tauri shell in `editor/` is thin command wrappers;
  the React frontend mirrors the same edit operations in browser
  demo mode.
- **rm-distributed** (Phase 5) — chunk planning, hash-sealed
  render plans, per-frame SHA-256 chunk manifests, assembly
  verification that refuses missing/duplicate/mixed chunks.
- **rm-session** (Wave 1) — the live control plane above the
  editor bridge: named sessions, typed command dispatch,
  asynchronous jobs with progress/cancellation, workspace-root
  capability scope, read/write/export scopes, audit log,
  structured errors. The MCP server and (later) the editor UI
  drive the same commands (ADR-001/002).
- **rm-mcp** (Wave 1) — MCP stdio transport: newline-delimited
  JSON-RPC 2.0, initialize/tools/resources, notifications.
  Thin wrapper over rm-session; no shell tool. See docs/MCP.md.
- **rm-cli** — the `rustmotion` binary: `new`, `validate`, `render`,
  `preview`, `verify-frames`, `inspect` (asset manifest JSON),
  `export`, `subtitles`, `mix`, `plan`, `render-chunk`,
  `assemble`, `frame-stats`, `mcp`.
  JSON log lines, meaningful exit codes, `render-manifest.json`
  with the project SHA-256, frame range, resolution, fps,
  characters, adapter identity, and frame list.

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
- The scene/project format is engine-agnostic, so nothing was
  thrown away by starting wgpu-direct.

## Phase 2 decision: own glTF pipeline, not a Bevy adapter

Phase 1 deferred the character question to Phase 2. The decision
(2026-12-12) is an owned glTF import + deterministic CPU skinning
pipeline (`rm-character`) feeding the existing wgpu renderer,
rather than embedding Bevy as the character adapter:

- **One renderer.** Primitives and characters share one pipeline,
  one color path, one adapter story. A Bevy adapter would mean a
  second renderer whose pixels must be composited or matched.
- **Frame-exact determinism.** Pose evaluation is a pure function
  of frame + fps (tested: frame 50 alone == frame 50 in a
  sequence). An ECS/app-loop engine evaluates by simulation step;
  making it frame-exact and order-independent is fighting its
  grain, and chunked CI rendering depends on it.
- **Compile weight and coupling.** Bevy is a large dependency tree
  with version-coupled wgpu and a shifting headless API; the
  target machine has ~6.7 GB RAM and CI time is not free. The
  `gltf` crate was also evaluated; the owned parser keeps error
  behavior (typed Unsupported, never silent) and the supported
  subset explicit, at the cost of maintaining ~700 lines of
  well-specified parsing.
- **CPU skinning is enough for now.** Characters here are
  thousands of vertices, not millions; per-frame CPU skinning is
  simple, deterministic, and identical on lavapipe and real GPUs.
  GPU skinning can replace it later behind the same
  `Model::skin(pose)` interface if profiling demands it.

Physics (Rapier) is not part of Phase 2; when it arrives it will
be evaluated on the same terms — deterministic fixed-step first.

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

## Phase 3 decisions

- **FFmpeg over GStreamer.** The prompt suggested GStreamer with an
  FFmpeg option. The ruling is FFmpeg (subprocess) first: one
  well-understood binary for H.264/MP4 assembly and audio muxing,
  instead of linking a large plugin ecosystem into every build.
  Subtitle burn-in is ours (compositor), not FFmpeg's, so preview
  and final frames match exactly. Revisit only if a concrete need
  appears.
- **Bundled fonts, restricted fallback.** Noto Sans + Noto Sans
  Bengali (OFL) are embedded in rm-compositor and the font
  fallback list is restricted to them. CI machines have no
  reliable system fonts; Bangla shaping must not depend on them.
- **Single scene + overlays, not multi-scene yet.** Phase 3 keeps
  one scene per project with overlay layers and scene-boundary
  transitions (fade/dissolve/slide/wipe/zoom in/out). Multi-scene
  sequencing would destabilize the format before the editor phase
  defines how scenes are authored; transitions already operate at
  scene boundaries, so the model extends naturally.
- **Audio honesty.** Linear-interpolation resampling and
  first-two-channels downmix are stated limits in docs/AUDIO.md;
  the soft limiter always reports the pre-limiter peak.

## Project format

`project.ron`: name, resolution, fps, duration_frames, background,
camera, lights, objects (id, primitive kind, transform, material
base color), and animation tracks bound to object properties.
Format version 2 (Phase 2) adds characters (relative GLB asset +
placement + root-motion toggle), the action timeline (clip,
start/duration frames, speed, blend-in, loop mode), and the camera
track (keyframed/orbit/dolly/follow/tracking + seeded shake).
Format version 3 (Phase 3) adds audio clips, dialogue lines,
subtitle cues/style, overlay layers, and transitions. Older
projects still load and render unchanged (Phase 1/2 examples are
rendered in CI on every push); newer features in an older-version
file are rejected. Asset paths must be project-relative and
stay inside the project directory. Human-readable, diff-friendly,
agent-authorable. Breaking changes bump `format_version`; loaders
reject versions they do not understand rather than guessing.

## Phase 4 decisions

- **Editor bridge before editor GUI.** All editor logic lives in
  `rm-editor-bridge` (no Tauri dependency) so it is unit-tested in
  the headless core CI job, including an open -> edit -> save ->
  reopen roundtrip and a real preview render on lavapipe. The
  Tauri shell is wrappers; the frontend's demo mode mirrors the
  same edit JSON in TypeScript, vitest-tested.
- **Rendered-frame preview first.** No live wgpu viewport
  embedding this phase: the viewport shows the exact frame the
  renderer+compositor produce at the playhead, so preview pixels
  equal export pixels. A live viewport is a later optimization,
  not a correctness path.
- **Tauri shell is its own Cargo workspace** (`editor/src-tauri`,
  excluded from the root workspace) because it needs WebKitGTK
  system libraries; the headless core build/test/render job must
  never depend on a GUI stack. CI builds the shell in a separate
  editor job and screenshots the demo-mode UI with headless
  Chrome.
- **No decorative controls.** Every visible control performs a
  real action through the bridge (or the demo mirror) or is
  labeled planned in the UI.

## Phase 5 decisions

- **Manifests are the contract, hashes are the proof.** A render
  plan seals the project file's SHA-256, frame range, resolution,
  and chunk tiling under a `plan_hash`; each chunk manifest pins
  the plan hash, project hash, rendering adapter, and every
  frame's size + SHA-256. Assembly (`rm-distributed::verify_chunks`)
  refuses missing/duplicate chunks, tiling gaps or overlaps,
  mixed-version frames, and corrupt or wrong-sized frame files —
  naming the exact chunk/frame at fault — before any encoding.
- **The pipeline is CLI-first, workflow-second.** `plan`,
  `render-chunk`, and `assemble` are plain CLI commands; the
  GitHub Actions workflow is a thin matrix around them. The same
  commands run locally, on self-hosted runners, or in any CI.
  CI also simulates the whole pipeline in one job, including
  proving assembly refuses a missing chunk.
- **64-chunk cap as an acceptable-use guardrail.** Hosted CI
  renders are proof/preview of this project's own examples;
  production rendering belongs on the user's GPU machine. The
  cap, dispatch-only trigger, read-only token, and no-secrets
  rule are stated in the workflow and docs/GITHUB_ACTIONS.md.
- **Software rendering is labeled, never disguised.** Chunk jobs
  force the lavapipe fallback adapter and record it in the chunk
  manifest; assembly logs every chunk's adapter.
