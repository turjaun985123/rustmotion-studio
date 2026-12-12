# Roadmap

Phases from the master prompt. **Phase 2 does not start until the
Phase 1 CI gate is green** (headless cube render → PNG sequence →
verified artifact).

## Phase 1 — Foundation (complete, CI gate green 2026-12-12)

- Cargo workspace, 4 crates: rm-core, rm-animation, rm-render, rm-cli
- Versioned RON project model with validation
- Deterministic keyframe animation (easing, loop modes)
- Headless wgpu renderer (cube/plane/sphere, camera, lights, depth)
- CLI: new / validate / render / preview / verify-frames
- GitHub Actions CI: fmt, clippy, tests, headless render on
  lavapipe, frame verification, artifact upload
- Deliverable: spinning cube rendered to a verified PNG sequence in CI

## Phase 2 — Animation & characters (complete, CI gate green 2026-12-12)

- Decision: owned glTF import + deterministic CPU skinning
  (rm-character), not a Bevy adapter — see docs/ARCHITECTURE.md
- GLB/glTF importing, skeleton discovery, skeletal animation
  clips, crossfade blending, root-motion toggle
- Camera system: keyframed tracks, orbit/dolly/follow/tracking
  presets, seeded shake
- Timeline data model (character actions + camera track) in
  project format v2, v1 projects still load
- Deliverable: animated character scene rendered in CI
  (projects/examples/character-walk)
- Deferred: morph targets, animation state machines, Rapier
  physics (deterministic fixed-step) — later phases

## Phase 3 — Video production (complete, CI gate green 2026-12-12)

- Audio tracks, dialogue placement, deterministic mixing
  (Symphonia decode: WAV/MP3/OGG/FLAC; rm-audio)
- Subtitles: SRT/VTT/JSON, Bangla + English with real conjunct
  shaping (bundled OFL Noto fonts), styled burn-in, karaoke
- Compositing: text/rect/image/lower-third layers,
  fade/dissolve/slide/wipe/zoom transitions (single scene;
  multi-scene sequencing deferred to the editor phase)
- MP4 export via FFmpeg subprocess, ffprobe-validated
- Deliverable: complete 12 second MP4 (projects/examples/fox-dialogue)
- Deferred: windowed-sinc resampling, surround downmix,
  multi-scene projects

## Phase 4 — Visual editor (complete, CI gate green 2026-12-12)

- rm-editor-bridge: pure-Rust editor backend (open/edit with
  undo/redo/save atomically/preview/export), Tauri-independent
  and unit-tested, including a real preview render in CI
- Tauri 2 + React editor: hierarchy, rendered-frame viewport,
  inspector, multi-track timeline (drag/trim/split/duplicate/
  delete, snapping, zoom, lock/hide), Bangla UI text via bundled
  Noto Sans Bengali webfont, browser demo mode with bundled data
- CI editor job: frontend typecheck + vitest + build, Tauri shell
  clippy + build, headless-Chrome screenshot artifact
- Deliverable: create and edit a project visually
- Deferred: live embedded wgpu viewport, camera preset drag,
  dialogue split, multi-scene sequencing

## Phase 5 — Cloud rendering (complete, dispatch gate green 2026-12-12)

- rm-distributed: chunk planning (64-chunk cap), sealed render
  plans, chunk manifests with per-frame hashes, assembly
  verification that refuses missing/duplicate/mixed chunks
- CLI: plan / render-chunk / assemble; render-video.yml
  workflow_dispatch with plan -> chunk matrix -> assemble jobs
- CI simulates the pipeline in one job, including proving
  assembly refuses a missing chunk
- Honest limits: GitHub Actions acceptable use — proof/preview
  renders in CI, production rendering on the user's GPU PC
- Deliverable: complete project rendered from a public repository
  (run 48967940501: plan + 6 parallel chunk jobs + verified
  assembly, 12s MP4 artifact probed and still inspected)

## Phase 6 — Production readiness (complete, v0.1.0 released)

- Resource governance: standard/low-resource profiles, worker and
  memory budgets, flags > env > config > defaults, invalid values
  rejected, effective limits in every render/export log
- CI bench with /usr/bin/time -v (llvmpipe numbers, labeled as
  software rendering), peak-RSS budget assertion
- Golden-image statistics regression (no golden PNGs committed)
- Error-handling audit: non-test panic paths eliminated or
  justified; cargo audit + Dependabot in CI
- Release workflow: CLI tarball + editor .deb + SHA256SUMS on
  v* tags; documentation set completed
- Deliverable: v0.1.0 GitHub release with read-back verified
  assets; downloaded CLI binary verified working

## 10,000-item program (in progress)

The master prompt's six phases are complete. The follow-on
program (`analysis/`, RM-0001..10000) is tracked in
[PROGRAM_STATUS.md](PROGRAM_STATUS.md) with an honest item
ledger. Wave 1 (live MCP control plane) and Wave 2 (project
format v4 + multi-scene) are complete; Wave 3 is production
render quality (PBR/shadows/transparency/tone mapping/post).
