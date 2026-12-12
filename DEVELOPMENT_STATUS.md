# Development Status

Last updated: 2026-12-13 (10,000-item program Wave 2: format v4 + multi-scene). Program ledger: PROGRAM_STATUS.md.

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

- **10,000-item program Wave 4 (editor): CI gate GREEN.** Run
  49014067167 on 7613975, both jobs: 135 Rust tests + 80 vitest.
  Typed command/event store, command palette, frame-cache
  viewport (profile/safe guides/zoom-pan/fps/stale badge), asset
  browser (import/relink/drag-to-timeline, hashes/status),
  keyframe curve editor, markers/regions (markers become export
  chapters), lights/fog/post inspector, autosave + crash
  recovery + recent projects, save-as copies assets, EN/BN UI.
  Editor screenshot artifact visually inspected. 67 program
  items claimed in PROGRAM_STATUS.md. Real-display verdict owed
  by the user.
- **10,000-item program Wave 3 (render quality): CI gate
  GREEN.** Run 49012081113; PBR/shadows/transparency/post/
  profiles/parallel render/codecs/loudnorm/chapters; 54 items.
- **10,000-item program Wave 2 (format v4 + multi-scene): CI
  gate GREEN.** Run 49007101654 on 88116d3, both jobs: 107 Rust
  tests + 38 vitest. Scenes/sequences with overlap transitions
  (fade/dissolve/slide/wipe/zoom), stable UIDs, groups/
  parenting/visibility/locks, hashed asset inventory,
  `rustmotion migrate`, editor scene switcher + timeline bands,
  session/MCP scene summaries + inScene/byUid edits.
  three-scene-story exports an 11.00s MP4 in CI (stills
  visually inspected: Bangla title/subtitles, transition blend,
  forest lower-third, sunset), distributed multi-scene assemble
  11.00s, fox-dialogue v3→v4 migration frame matches golden
  with hamming 0. 50 program items claimed in PROGRAM_STATUS.md.
- **10,000-item program Wave 1 (live MCP control): CI gate
  GREEN.** Run 49003924426 on c4479e0, both jobs: 98 core Rust
  tests (6 new rm-session, 3 rm-mcp, 1 MCP conformance driving
  all three examples incl. MP4 export job) + 17 vitest, MCP
  release-binary smoke pass, Phase 1-6 renders/export/editor/
  distributed unchanged. Two fix rounds preceded it. New crates rm-session (named sessions,
  typed command dispatch, async jobs with progress/cancellation,
  workspace-root scope, read/write/export capabilities, audit
  log, structured errors) and rm-mcp (stdio JSON-RPC MCP server,
  29 tools, resources, notifications; `rustmotion-mcp` binary +
  `rustmotion mcp`). rm-editor-bridge gained atomic apply_batch
  + history-depth accessors; editor behavior unchanged.
  Conformance test spawns the real server in CI and drives
  fox-dialogue open/edit/preview/undo/save/export plus negative
  paths. 41 program items claimed in PROGRAM_STATUS.md.

- **Phase 6 CI gate: GREEN.** Run 48998816196 on commit ecb32d4
  (2026-12-12), both jobs: 88 core Rust tests (7 new: 6 governance
  + frame-stats), 17 vitest, Phase 1-5 renders/export/editor/
  distributed simulation unchanged, golden-image check pass
  (block-hash hamming 0 on cube/character/subtitle frames),
  resource-governance smoke pass (limits printed, --workers 0 and
  low-resource 1920x1080 rejected), cargo audit clean on both
  lockfiles. Bench (llvmpipe software Vulkan, NOT GPU
  performance): fox-dialogue 120 frames 640x360 low-resource in
  0.37s = 324 fps, peak RSS 127 MiB (budget 2048 MiB).
  - Resource governance (rm-core::governance): profiles
    standard/low-resource (2 workers, 1536 MiB budget, 1280x720
    cap for ~6-8 GiB RAM machines), workers bound FFmpeg encoder
    threads + recommended chunk concurrency, memory budget checked
    against estimated frame working set before rendering.
    Precedence flags > RUSTMOTION_* env > rustmotion.toml >
    defaults; invalid values rejected exit 2, never clamped.
    Effective limits printed in render/export/chunk logs and in
    render-manifest.json. Frame rendering remains sequential:
    one frame in flight, streamed to disk as PNG.
  - CI bench: fox-dialogue 120 frames at 640x360 under
    /usr/bin/time -v on llvmpipe (software Vulkan — not GPU
    performance), wall time / fps / peak RSS in the job summary,
    peak RSS asserted under a 2048 MiB budget.
  - Golden-image regression: `rustmotion frame-stats` statistics
    (per-channel mean/stddev + 8x8 block hash) for cube frame 15,
    character frame 50, subtitle frame 150 compared in CI against
    tests/golden/stats.json with tolerances. No golden PNGs
    committed. Update only after visual inspection (see
    docs/CONTRIBUTING.md).
  - Error-handling audit: non-test unwrap/expect/panic/todo/
    unimplemented/unreachable eliminated across crates (manifest
    serialization, pixel-buffer size, text-engine init, editor
    renderer/assets, glTF byte decoding now return typed errors).
    Sole remaining expect: Tauri shell top-level run() in
    editor/src-tauri — process entry, justified. All other
    occurrences are inside #[cfg(test)] modules. CLI exit codes
    0/2/3/4/5/6 documented in docs/CLI_REFERENCE.md; missing
    ffmpeg/asset/font/adapter errors name the missing thing and
    the fix.
  - cargo audit in CI (workspace + editor lockfiles); Dependabot
    for cargo (both workspaces), npm, and GitHub Actions.
  - Release workflow on v* tags: CLI linux-x86_64 tarball
    (binary + README/LICENSE/CHANGELOG/examples/docs), editor
    .deb (AppImage attempted non-blocking, never promised),
    SHA256SUMS, GitHub release published by the workflow.
  - **v0.1.0 RELEASED 2026-12-12** (tag v0.1.0 at 6e10de6,
    release workflow run 48999404668 green, confirmatory CI
    48999137968 green): assets read back from the release page —
    CLI tarball 7,247,051 B, editor .deb 9,626,992 B, editor
    AppImage 87,538,168 B (bundle succeeded), SHA256SUMS.
    Downloaded CLI tarball checksum verified, binary prints
    `rustmotion 0.1.0` and validates fox-dialogue. Two stray
    linuxdeploy tool AppImages were initially collected as
    assets; removed from the release, notes/checksums corrected,
    workflow glob fixed for future releases.
  - Docs completed: INSTALLATION, GETTING_STARTED,
    SCENE_AUTHORING, PROJECT_FORMAT, CLI_REFERENCE,
    HEADLESS_RENDERING, TROUBLESHOOTING, CONTRIBUTING, CHANGELOG.

- **Phase 5 dispatch gate: GREEN.** CI run 48967704938 on commit
  17f3c5a (both jobs; 81 core Rust tests incl. 8 new
  rm-distributed tests, distributed simulation in the core job:
  plan fox-dialogue at chunk size 120, assembly refused with
  chunk 2 missing, then assembled a verified 12s MP4). Then the
  real gate: render-video.yml dispatched (run 48967940501,
  fox-dialogue, chunk_size 60) — plan job, all 6 chunk jobs
  (0-59 ... 300-359, parallel, ~2.5 min each on llvmpipe), and
  the assemble job all succeeded. Downloaded final MP4 probed
  first-hand: 12.000s, 640x360@30, 360 frames, h264 + AAC 48kHz
  stereo + mov_text, 1,410,071 bytes; still at 5s visually
  inspected (Bangla ক্ষমা conjunct correctly shaped, fox
  mid-walk, lower-third present). One clippy fix round preceded
  green; no local build/test was run (only cargo fmt +
  generate-lockfile). Acceptable-use limit stands: CI proof/
  preview only, production rendering on the user's Vega 7 PC.
- rm-distributed (chunk planning with 64-chunk cap, sealed
  plans, chunk manifests with per-frame hashes + adapter,
  assembly verification), CLI plan/render-chunk/assemble,
  render-video.yml (dispatch-only, read-only token, no secrets,
  fail-fast off for retry-failed-jobs), docs/GITHUB_ACTIONS.md.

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

- Post-0.1.0 candidates: multi-scene sequencing, PBR/shadows/
  transparency, physics/particles, live embedded viewport,
  GPU skinning, windowed-sinc resampling.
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

1. User verdicts: real-GPU render + real-display editor on the
   Vega 7 PC; preview latency during play.
2. Keep CI green on every push; report every verdict.
3. Next feature phase only on user order.
