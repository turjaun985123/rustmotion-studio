# RustMotion Studio

[![CI](https://github.com/turjaun985123/rustmotion-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/turjaun985123/rustmotion-studio/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/turjaun985123/rustmotion-studio)](https://github.com/turjaun985123/rustmotion-studio/releases)

A Rust-powered, code-first animation and video production platform:
describe a scene in a declarative project file, animate it with
deterministic keyframes, and render exact frames headlessly — on a
local machine or in GitHub Actions CI.

**Status: v0.1.0 released; 10,000-item program Wave 1 (live MCP
control) CI-green — see [PROGRAM_STATUS.md](PROGRAM_STATUS.md).**
Phases 1–5 are
CI-proven on Mesa llvmpipe software Vulkan; Phase 6 adds resource
governance, golden-image tests, release packaging, and this
documentation set. CI proof means the pipeline is correct — it is
not a GPU performance claim. Real-GPU rendering and real-display
editor interaction are unverified at v0.1.0 (see
[Limitations](#limitations-honestly)).

New here? Start with [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md)
and [docs/INSTALLATION.md](docs/INSTALLATION.md). Release assets
(Linux x86_64 CLI tarball, editor `.deb`; AppImage only if the CI
bundle step attached one) are listed on the
[releases page](https://github.com/turjaun985123/rustmotion-studio/releases).

## Feature matrix

| Feature | Status |
| --- | --- |
| Versioned RON project format (v1/v2/v3, backward compatible; newer features rejected in older-version files) | ✅ CI-proven |
| Primitive 3D scene (cube/plane/sphere), perspective camera, directional + ambient lighting, depth-buffered WGSL shading | ✅ CI-proven |
| Deterministic keyframe animation (linear/step/smoothstep/cubic/Bezier, once/loop/ping-pong), exact-frame sampling, no wall clock | ✅ CI-proven |
| Headless wgpu offscreen rendering to PNG sequence, adapter reported in log + `render-manifest.json` | ✅ CI-proven (llvmpipe) |
| Frame-sequence verification (count, dimensions, non-blank, motion) | ✅ CI-proven |
| GLB/glTF characters: skeletal clips, action timeline with crossfade/speed/loop/root-motion, deterministic CPU skinning, base-color textures, vertex colors, double-sided, alpha-mask | ✅ CI-proven |
| Camera track: keyframed, orbit, dolly, follow, tracking, deterministic seeded shake | ✅ CI-proven |
| `rustmotion inspect` asset manifest (joints, clips, meshes as JSON) | ✅ CI-proven |
| Audio timeline + dialogue: WAV/MP3/OGG/FLAC decode, deterministic 48 kHz stereo mix, soft limiter with reported peaks | ✅ CI-proven (example audio is WAV; placeholder tones, not voice acting) |
| Subtitles: Bangla + English burn-in with real conjunct shaping (bundled OFL Noto fonts), karaoke, SRT/VTT/JSON, soft `mov_text` | ✅ CI-proven, stills visually inspected |
| Compositing: text/rect/image/lower-third layers, fade/dissolve/slide/wipe/zoom transitions (single scene) | ✅ CI-proven |
| MP4 export via FFmpeg (H.264/HEVC/AV1, AAC, loudnorm, chapters), ffprobe-validated | ✅ CI-proven (12 s fox-dialogue example) |
| Visual editor: Tauri 2 + React, hierarchy, rendered-frame preview, inspector, multi-track timeline; browser demo mode | ⚠️ Built + screenshotted in CI; real-display use unverified |
| Distributed rendering: `plan` / `render-chunk` / `assemble`, hash-sealed plans, verified assembly, `render-video.yml` matrix | ✅ Dispatch-proven in CI (proof/preview only) |
| Resource governance: `--profile standard\|low-resource`, `--workers`, `--memory-budget-mb`, env + `rustmotion.toml`, invalid values exit 2 | 🆕 Phase 6 |
| Golden-image tests: `frame-stats` statistics vs `tests/golden/stats.json` tolerances | 🆕 Phase 6 |
| Live MCP control: `rustmotion-mcp` stdio server, session commands, typed edits, preview image blocks, async jobs, workspace scope + audit log ([docs/MCP.md](docs/MCP.md)) | ✅ Wave 1, conformance-tested in CI (run 49003924426) |
| Real-GPU rendering performance | ❓ Unverified (CI is software Vulkan) |
| PBR metallic-roughness, directional shadows (PCF), alpha-blend, point/spot/hemisphere lights, fog, ACES/Reinhard, bloom, vignette, render profiles ([docs/RENDERING.md](docs/RENDERING.md)) | 🆕 Wave 3, showcase example in CI |
| Multi-scene projects (format v4, transitions, hashed assets) | ✅ Wave 2, CI-proven |
| RMScript: deterministic scene scripting (`rustmotion script run/check/fmt/lint`, MCP `script_run`, editor Script panel) ([docs/RMSCRIPT.md](docs/RMSCRIPT.md)) | 🆕 Wave 7, script-built example in CI |
| Physics, particles, live 3D viewport | ❌ Not yet |

## Quick start

```sh
# Validate the example project
cargo run --release -p rm-cli -- validate projects/examples/spinning-cube

# Render 60 frames (640x360, 30fps) headlessly
cargo run --release -p rm-cli -- render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube

# Verify the sequence
cargo run --release -p rm-cli -- verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360

# Scaffold your own project
cargo run --release -p rm-cli -- new my-film
cargo run --release -p rm-cli -- preview my-film --frame 15 --output preview.png

# Character example: inspect the asset, validate, render 90 frames
cargo run --release -p rm-cli -- inspect projects/examples/character-walk/assets/Fox.glb
cargo run --release -p rm-cli -- validate projects/examples/character-walk
cargo run --release -p rm-cli -- render projects/examples/character-walk \
  --frames 0-89 --output output/character-walk

# Export the 12s dialogue scene to MP4 (needs ffmpeg)
cargo run --release -p rm-cli -- export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
cargo run --release -p rm-cli -- subtitles projects/examples/fox-dialogue \
  --format srt --output output/subtitles.srt
cargo run --release -p rm-cli -- mix projects/examples/fox-dialogue \
  --output output/mix.wav

# Distributed render — plan, render chunks, assemble
cargo run --release -p rm-cli -- plan projects/examples/fox-dialogue \
  --chunk-size 60 --output plan.json
cargo run --release -p rm-cli -- render-chunk projects/examples/fox-dialogue \
  --plan plan.json --chunk 0 --output chunks/chunk-0
# ... render chunks 1-5 the same way (or dispatch render-video.yml) ...
cargo run --release -p rm-cli -- assemble projects/examples/fox-dialogue \
  --plan plan.json --chunks chunks --output final.mp4

# Small machine (~6-8 GiB RAM): low-resource profile
cargo run --release -p rm-cli -- export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --profile low-resource
```

With the release binary installed, replace
`cargo run --release -p rm-cli --` with `rustmotion`. Full
walkthrough: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).

A Vulkan driver is required: a real GPU driver, or Mesa lavapipe
(`mesa-vulkan-drivers` on Debian/Ubuntu) for software rendering.
Pass `--force-fallback-adapter` to require the software adapter —
that is what CI does, so the proof never depends on a physical GPU.
FFmpeg + ffprobe are required for `export`/`assemble` only.

All CLI status output is one JSON object per line. Exit codes:
0 success, 2 usage/validation, 3 render/GPU failure, 4 I/O failure,
5 output verification failure, 6 encode (FFmpeg) failure.
Every command and flag: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md).

## Limitations, honestly

- **Render quality limits.** PBR is direct-light only (no IBL,
  normal maps, or clearcoat/transmission); shadows are
  directional-only; transparency sorts per-object. Morph
  targets and Draco/meshopt remain typed load errors — never
  silent wrong rendering.
- **No physics, particles, animation state machines, or live
  embedded 3D viewport.** Editor preview is rendered frames by
  design (preview pixels equal export pixels).
- **CI proof is software rendering.** Phases 1–5 are proven on
  Mesa llvmpipe in GitHub Actions. Real-GPU rendering (the
  maintainer's Vega 7) and real-display editor interaction are
  unverified at v0.1.0; no GPU performance claims are made.
- **GitHub Actions is proof/preview, not a production render
  farm.** Hosted runners have no GPU and acceptable-use limits;
  production rendering belongs on your own GPU machine. See
  [docs/GITHUB_ACTIONS.md](docs/GITHUB_ACTIONS.md).
- CPU skinning (≤4 joints/vertex); normals under non-uniform
  scale are approximate; camera follow tracks placement, not root
  motion; linear colors, no tone mapping; audio resampling is
  linear interpolation and >2-channel sources use the first two
  channels. Editor save-as copies asset files (Wave 4).
- Frame rendering is sequential (one frame in flight, streamed
  to disk). `--workers` bounds FFmpeg threads and recommended
  chunk concurrency — it is not frame parallelism.

## Documentation

- [docs/INSTALLATION.md](docs/INSTALLATION.md) — release assets,
  requirements, building from source
- [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) — clone →
  render → verify → MP4 → editor → your own project
- [docs/SCENE_AUTHORING.md](docs/SCENE_AUTHORING.md) — authoring
  scenes, characters, camera, audio, subtitles, layers
- [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) — `project.ron`
  v1/v2/v3, compatibility rules, asset paths, validation
- [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) — every command,
  flag, exit code, resource governance
- [docs/HEADLESS_RENDERING.md](docs/HEADLESS_RENDERING.md) —
  adapters, local pipeline, distributed chunks, CI limits
- [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) — no Vulkan
  adapter, missing FFmpeg, tofu, budget/cap refusals, editor deps
- [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) — CI verification
  law, golden-image procedure, asset licensing
- Topic guides: [ARCHITECTURE](docs/ARCHITECTURE.md),
  [CHARACTER_ANIMATION](docs/CHARACTER_ANIMATION.md),
  [RIGGING](docs/RIGGING.md), [SIMULATION](docs/SIMULATION.md),
  [CAMERA_SYSTEM](docs/CAMERA_SYSTEM.md), [AUDIO](docs/AUDIO.md),
  [SUBTITLES](docs/SUBTITLES.md), [EXPORT](docs/EXPORT.md),
  [EDITOR](docs/EDITOR.md), [WEB](docs/WEB.md),
  [GITHUB_ACTIONS](docs/GITHUB_ACTIONS.md)
- [CHANGELOG.md](CHANGELOG.md), [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md)
  (exact current state), [ROADMAP.md](ROADMAP.md) (phase plan)

## Layout

| Crate | Responsibility |
| --- | --- |
| `crates/rm-core` | Versioned project/scene model, RON loading, validation, resource governance |
| `crates/rm-animation` | Deterministic keyframe evaluation and easing |
| `crates/rm-character` | glTF/GLB import, skeletal animation, CPU skinning |
| `crates/rm-render` | Headless wgpu offscreen renderer, PNG output |
| `crates/rm-audio` | Audio decode, deterministic mixing, WAV export |
| `crates/rm-compositor` | Overlay layers, subtitles, transitions, text shaping |
| `crates/rm-encoding` | FFmpeg MP4 encode + ffprobe validation |
| `crates/rm-cli` | The `rustmotion` binary |
| `crates/rm-editor-bridge` | Editor backend: open/edit/save/preview/export |
| `crates/rm-distributed` | Render plans, chunk manifests, assembly verification |
| `editor/` | Tauri 2 + React visual editor (own Cargo workspace for the shell) |

## License

MIT — see [LICENSE](LICENSE). Bundled fonts are OFL; example
assets carry their own attribution (see each example's
`assets/LICENSE.md`).
