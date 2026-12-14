# Changelog

All notable changes to RustMotion Studio are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

The 10,000-item program (`PROGRAM_STATUS.md`): waves on top of
0.1.0, each closed only on a green GitHub Actions run with the
counts recorded in `PROGRAM_STATUS.md` and
`docs/dashboard/trend.json`. CI proof is
Mesa llvmpipe software Vulkan unless stated otherwise;
real-GPU rendering and real-display editor interaction remain
verified on user hardware, not in CI.

### Added

- **Phase G adoption hosts, golden recording, cell-grade
  surfaces.** Four writer branches merged and wired
  centrally: A+B seeded-envelope models (851 claimed,
  audited to zero — generic per-workstream envelope,
  deep-pack precedent), C+D golden hash recording over
  all 40 producers (8 table-only labelled, D23 verdicts
  still human/hardware) plus measured software bench
  samples (C09/C10/D18 D12 Pass with ready provenance,
  software-labelled), E+F separated D06/D17/D30
  cell-grade records mounted in the Packs tab (net +80,
  Phase F joint instances retired) with D24/D34 counted
  and D13/D15/D16/D20/D36/D44 generic models counted
  zero, and G+H adoption exercised by `rustmotion host
  check` (adoption book, journal restore, real-FFmpeg
  encode executor, drain signal; 17 Plan 2 WS16–20
  whole items promoted after row-by-row re-check). CI
  green all three jobs (run 49199966425; 1,668 core Rust
  test results, 480 vitest, 24 node web tests). Ledger:
  2,615 -> 2,917 / 10,000 (302 newly counted; 7,083
  remain).
- **Phase F remaining-dimension evidence + real hosts.**
  Four writer branches merged and wired centrally: A+B
  remaining-dimension evidence with live-validated refs
  (D17 unmounted and D23 non-fixture claims counted
  zero), C+D golden producers executed in CI (table-only
  D23 and unmeasured D12 counted zero), E+F catalog
  identity/validation/taxonomy/determinism/tests plus
  all 40 `resolveSurface` plans mounted in the editor
  Packs tab (40 instances, not 120 cells), and real
  hosts exercised by `rustmotion host check`: FFmpeg
  finishing encoder adapter, persisted server-config
  enforcer with revocation, journal-rebuild coordinator
  seeding, pack-job status overlay, and the
  `host worker run|status|drain|help` CLI arm (loopback
  only, remote refused, echo executor). CI green all
  three jobs (run 49189065442; 1,602 core Rust test
  results, 465 vitest, 24 node web tests), confirmatory
  main run 49191798527 green. Ledger: 1,975 -> 2,615 /
  10,000 (595 cells + 45 instances newly counted; 7,385
  remain).
- **Phase E per-workstream evidence + host bindings.**
  Four writer branches merged and wired centrally: concrete
  D01/D02/D03/D09/D10/D26 evidence (plus A+B D27 tutorials
  with CI-verified runnable refs) for domains A-F, audited
  against prior counted cells (Phase B rig overlap and
  catalog-only schemas excluded; D50 role-not-person and
  D12 model-not-measured counted zero); binding consumers
  (coordinator + transport job source over real loopback
  and journal files, session lease book, delivery encoder
  plan execution, grant enforcement) exercised by
  `rustmotion host check` with recording injected
  encoder/enforcer (no codec or server-config claim);
  editor panel dispatch fed real pipeline/plugin context
  from cached `pack_state`. CI green all three jobs (run
  49179755710; 1,552 core Rust test results, 450 vitest,
  24 node web tests). Ledger: 1,581 -> 1,975 / 10,000
  (387 cells + 7 instances newly counted; 8,025 remain).
- **Phase D execution hosts + actuators.** Four writer
  branches merged and wired centrally: loopback transport,
  journal file and worker-loop hosts (rm-distributed);
  declarative and subprocess plugin hosts (rm-plugin;
  subprocess is an API gate, not an OS sandbox, no WASM
  runtime claimed); effect-plan actuators for all 16
  mutating pack commands executing against typed session
  `pack_state` with two-phase commit, blocked-actuation
  errors and duplicate-replay no-ops; editor panel dispatch
  through the `panelDispatch` translation table (production
  delivery via real confirmation; retry/plugin actions
  block honestly without context sources); perf/golden
  judges and GPU-plan/timestamp adapters (no loop call
  sites or wgpu objects yet, no performance number
  claimed); deep dimension engines for D01-D03/D09-D20/
  D31-D46. New `rustmotion host` CLI
  (check/journal-check/golden-judge/bench-judge) with a CI
  step exercising the hosts and judges (golden values
  unchanged; hardware bench case on llvmpipe evidence =
  awaiting_hardware). CI green all three jobs (run
  49172360704; 1,485 core Rust test results, 435 vitest, 24
  node web tests). Ledger: 1,559 -> 1,581 / 10,000 by the
  execution-instance method in `PROGRAM_STATUS.md` (22
  counted; the deep pack's 4,085 model-claimed cells
  audited to zero — generic canonical conformance is not
  per-workstream dimension proof). No release tagged.

- **Phase C surface + execution wiring.** Four writer
  branches merged and wired centrally: 53 pack commands as
  session commands (registry 204 -> 257, journaled 82 ->
  95), MCP tools and a `rustmotion pack` CLI runner
  generated from the same specs, with capability/confirm
  gates and applied effect plans recorded in session state;
  69 RMScript pack builtins callable from scripts; 25 web
  pack commands dispatched through the runtime bridge with
  TypeScript mirror exports and node tests (KNOWN_COMMANDS
  reconciled to the live bridge surface); 12 editor pack
  panels mounted in a Packs tab (Tauri dispatch via a new
  `pack_command` into rm-session, demo stays read-only);
  eight exec decision cores (transport/journal/worker,
  plugin host/sandbox, perf hooks, GPU plan, product gate)
  wired into their crates; root `SECURITY.md`,
  `CODE_OF_CONDUCT.md` and issue/PR templates promoted and
  gate-tested. CI green all three jobs (run 49163068914;
  1,374 core Rust test results, 425 vitest, 24 node web
  tests). Ledger: 1,294 -> 1,559 / 10,000 by the surface-
  instance method in `PROGRAM_STATUS.md` (265 counted;
  exec hosts and product remainder counted zero). No
  release tagged.

- **Mega write-all + Phase B integration.** All remaining
  program code written first (202 files), then wired domain by
  domain: 122 new Rust modules across every crate plus the new
  `rm-plugin` workspace crate (manifest v2, capabilities,
  registry, lifecycle, trust, sandbox policy, conformance),
  editor pack/partial TypeScript modules, web pack modules,
  three new templates (bangla-lesson, product-scene,
  social-clip), plugin examples, and `docs/mega/*` cell maps.
  CI green all three jobs (run 49153876407; 1,272 Rust test
  results, 410 vitest, 20 node web tests), merged to main.
  Ledger: 570 -> 1,294 / 10,000 by the conservative method in
  `PROGRAM_STATUS.md` (724 claimed Plan 3 model/test-dimension
  cells; Plan 2 WS16-20 and surface/descriptor packs counted
  zero pending wiring). No release tagged.

- **Wave 1 — Agent-controlled studio.** `rm-session` control
  plane (named sessions, typed commands, async jobs with
  progress/cancellation, workspace-root + read/write/export
  capability scopes, append-only audit log, structured errors)
  and `rm-mcp`, a real Model Context Protocol server over stdio
  (protocol revisions 2025-06-18 / 2025-03-26 / 2024-11-05
  negotiated honestly) with a conformance test. An MCP-capable
  agent can open a project, apply typed edits, preview exact
  frames, and export — with proof-carrying results, not shell
  scraping.
- **Wave 2 — Project format v4 + multi-scene.** Scene/sequence
  container with overlap-aware cross-scene transitions, stable
  entity uids, scene-graph groups, hashed asset inventory, and
  explicit `rustmotion migrate` (v1→v4, atomic, read-back
  verified; migrated fox-dialogue proven frame-identical to
  the pre-migration golden). Editor scene UI; three-scene-story
  example. Formats v1–v3 load and render unchanged.
- **Wave 3 — Production render quality.** PBR materials,
  shadow mapping, point/spot/hemisphere lights, fog, tone
  mapping, bloom/vignette post, render profiles
  (Preview/Standard/Film), parallel rendering proven
  frame-identical to sequential, and export codecs/loudnorm/
  chapters (HEVC proven; loudnorm measured to target). All
  additive v4 fields: projects without them render exactly as
  before (golden hamming distance 0).
- **Wave 4 — Editor.** Typed store, command palette,
  frame-cache viewport, asset browser, keyframe curve editor,
  timeline markers/regions (exported as MP4 chapters),
  autosave/recovery/recent projects, English/Bangla UI.
- **Wave 5 — Collaboration & ecosystem.** Comments, review
  and approvals; entity- and frame-level diff; project
  templates; capability-scoped plugins (`api_version = 1`,
  exact-match negotiation, per-callback capability gate,
  audit-logged); worker queue with leases and lease-retry
  assembly.
- **Wave 6 — Scale and trust.** HTTP MCP transport alongside
  stdio; session journal with crash recovery; a stable error
  registry for machine-readable error codes; release supply
  chain — CycloneDX 1.5 SBOM (`scripts/sbom.py`), keyless
  Sigstore build-provenance attestations, deterministic CLI
  tarball packaging (`SOURCE_DATE_EPOCH`, path remapping), and
  least-privilege release-workflow permissions (write tokens
  only on the publishing job); format compatibility fixtures
  for v1–v4 with load/validate/migrate/round-trip tests and a
  documented compatibility policy (`docs/COMPATIBILITY.md`);
  regression dashboard (`scripts/dashboard.py`,
  `docs/dashboard/`) tracking test counts and items closed per
  wave.

- **Wave 9 — 3D scene graph & world model.** Additive v4 node
  graph with explicit kinds, stable UIDs, deterministic sibling
  order/evaluation, pivots, independent flags, layers/tags/
  metadata, typed components, prefabs with overrides and
  dependency diagnostics, scene-reference nodes, bounds/spatial
  queries/picking, camera/light/mesh/character/terrain node
  rendering, typed editor/session/MCP/RMScript mutations and
  queries, editor hierarchy/inspector, semantic node/prefab
  diffs, `rustmotion world`, and the scene-graph-showcase
  example. Legacy projects without node fields keep their
  existing serialization/render path. See `docs/WORLD_MODEL.md`
  for the honest partials (scene references not rendered, area
  lights approximated as point, several kinds data/query-only,
  bounds picking rather than triangle picking).

- **Wave 18 — Assets & DCC interchange.** Content-addressed
  asset metadata (license/attribution/provenance/revisions/
  variants), staged import with dedupe/conflict/quarantine,
  relink/replace, deps/preflight/usage/credits reports,
  deterministic project packing with traversal/bomb
  protection, glTF export + animated morph weights in the
  renderer, OBJ/USDA/STL/PLY/SVG/Lottie subsets,
  FBX/Alembic/USDZ typed-unsupported with converter guidance,
  texture/audio/font/video pipelines, `asset` CLI,
  session/MCP/RMScript surfaces, editor import wizard.
  See `docs/ASSETS.md`.
- **Wave 19 — Web runtime, WASM & embedding.** Deterministic
  Rust evaluation core compiled to WASM (ABI v2 JSON bridge),
  dependency-free JS host presenting flat-shaded draw lists
  via WebGPU/WebGL2/Canvas2D tiers, typed JS/TS API, player
  component, iframe postMessage + React/Vue/Svelte wrappers,
  asset fetch/cache/hash verification, `export-web` static
  bundle with hash manifest, Three.js subset converter,
  editor Web panel, headless-Chrome browser proof in CI.
  Character meshes are placement proxies in the web tier.
  See `docs/WEB.md`.
- **Wave 20 — Production rendering, audio, subtitles &
  finishing.** Delivery profiles/social presets (9:16, 1:1,
  16:9, 4K), frame/shot/scene ranges with per-output camera,
  PNG/EXR image sequences, H.264/HEVC/AV1/VP9/ProRes with
  CRF/bitrate/keyframe/pixel-format/color/HDR-metadata/alpha
  and two-pass encoding, dialogue/music/effects buses with
  ducking + EQ/compression/ceiling, BS.1770-style loudness and
  audio QA, stems, burn-in + soft subtitle tracks with
  language/default/forced flags, ASS karaoke, caption QA,
  proof manifests, contact sheets, review packages, batch
  queue with resume, output verification (probe + decode +
  loudness readback), `finish` CLI, session/MCP `finish_*`
  tools (registry 204), RMScript finishing builtins, editor
  Finishing panel. See `docs/FINISHING.md`.

### Known limits

- CI proof is Mesa llvmpipe software Vulkan. Real-GPU
  rendering (maintainer's Vega 7) and real-display editor
  interaction are unverified in CI; no GPU performance claims
  are made. GitHub Actions is proof/preview only — production
  rendering belongs on your own GPU machine.
- CPU skinning, up to 4 joints per vertex; no physics,
  particles, animation state machines, or live embedded 3D
  viewport (editor preview is rendered frames, by design —
  preview pixels equal export pixels).
- Alpha-blend glTF materials, morph targets, and
  Draco/meshopt compression are typed load errors, never
  silent wrong rendering.
- Plugins are a subprocess plus a capability gate on the
  session API, not an OS sandbox; only run plugins you trust.
- FFmpeg + ffprobe are required for MP4 export/assembly.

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
