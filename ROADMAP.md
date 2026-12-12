# Roadmap

Phases from the master prompt. **Phase 2 does not start until the
Phase 1 CI gate is green** (headless cube render → PNG sequence →
verified artifact).

## Phase 1 — Foundation (current)

- Cargo workspace, 4 crates: rm-core, rm-animation, rm-render, rm-cli
- Versioned RON project model with validation
- Deterministic keyframe animation (easing, loop modes)
- Headless wgpu renderer (cube/plane/sphere, camera, lights, depth)
- CLI: new / validate / render / preview / verify-frames
- GitHub Actions CI: fmt, clippy, tests, headless render on
  lavapipe, frame verification, artifact upload
- Deliverable: spinning cube rendered to a verified PNG sequence in CI

## Phase 2 — Animation & characters (gated on Phase 1 green)

- Bevy as character/glTF adapter behind rm-render
- GLB importing, skeleton discovery, skeletal animation clips,
  blending, state machines, morph targets
- Camera animation presets (push-in, orbit, tracking, dolly zoom)
- Timeline data model (tracks/clips) in the project format
- Rapier physics (version-matched to Bevy), deterministic fixed-step
- Deliverable: short animated character scene

## Phase 3 — Video production

- Audio tracks, dialogue placement, mixing (Symphonia decode)
- Subtitles: SRT/VTT/JSON, Bangla + English, styled burn-in
- Compositing: 2D/text/image layers, transitions
- MP4 export via FFmpeg subprocess
- Deliverable: complete 10–15 second MP4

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
