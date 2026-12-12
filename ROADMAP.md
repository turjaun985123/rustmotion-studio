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

## Phase 4 — Visual editor

- Tauri + React desktop editor: viewport (rendered-frame preview
  first), scene hierarchy, inspector, timeline editor
- Deliverable: create and edit a project visually

## Phase 5 — Cloud rendering

- workflow_dispatch render workflow with frame-chunk matrix,
  manifest-verified assembly, MP4 artifact
- Honest limits: GitHub Actions acceptable use — proof/preview
  renders in CI, production rendering on the user's GPU PC
- Deliverable: complete project rendered from a public repository

## Phase 6 — Production readiness

- Memory/performance profiling, low-resource profile (6–8 GB RAM)
- Golden-image tests, cross-platform checks, release packaging
- Deliverable: stable open-source software
