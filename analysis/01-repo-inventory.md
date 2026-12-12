# Repository Inventory

## Snapshot

- Repository: `rustmotion-studio`
- Version: `0.1.0`
- Project format: v1, v2, v3 (v3 current)
- Language: Rust 2021 edition, plus TypeScript/React for the editor
- Workspace: 10 Rust crates plus a separate Tauri shell workspace
- License: MIT
- Rust toolchain file: 1.87 minimum; CI pins 1.100.1
- Renderer: `wgpu 30.0.2`
- Audio: Symphonia
- Text shaping: cosmic-text/harfrust + swash
- Encoding: FFmpeg subprocess + ffprobe validation
- Frontend: React 19, Vite 8, TypeScript 7, Tauri 2

## Workspace crates

| Crate | Responsibility | Notable dependencies |
| --- | --- | --- |
| `rm-core` | Project schema, validation, camera evaluation, governance | `rm-animation`, `ron`, `serde` |
| `rm-animation` | Deterministic keyframes, easing, loop modes | `serde` |
| `rm-character` | glTF/GLB import, skeleton, clips, CPU skinning | `rm-core`, `rm-animation`, `image` |
| `rm-render` | Headless wgpu offscreen renderer | `wgpu`, `pollster`, `image` |
| `rm-audio` | Decode, trim, gain, fade, loop, mix, WAV | `symphonia` |
| `rm-compositor` | 2D layers, text shaping, subtitles, transitions | `cosmic-text`, `swash` |
| `rm-encoding` | FFmpeg MP4 encode and ffprobe validation | external FFmpeg |
| `rm-cli` | `rustmotion` binary and orchestration | all core crates |
| `rm-editor-bridge` | Editor session, edits, undo/redo, preview, export | all core crates |
| `rm-distributed` | Render plans, chunks, manifests, assembly verification | `sha2`, `image` |
| `editor/src-tauri` | Thin Tauri command wrapper | Tauri 2 |

## Examples

- `projects/examples/spinning-cube` — primitive 3D scene, keyframes, render proof.
- `projects/examples/character-walk` — Fox.glb, skeletal animation, camera.
- `projects/examples/fox-dialogue` — audio, Bangla dialogue, subtitles, layers, transitions, MP4.

Bundled assets include Noto Sans and Noto Sans Bengali fonts, two Fox.glb copies, a PNG badge, five WAV files, and license notes.

## CLI commands observed

- `new`
- `validate`
- `render`
- `preview`
- `inspect`
- `export`
- `subtitles`
- `mix`
- `plan`
- `render-chunk`
- `assemble`
- `frame-stats`
- `verify-frames`

All status output is designed as one JSON object per line. Exit codes: 0 success, 2 validation/usage, 3 render/GPU, 4 I/O, 5 verification, 6 encode.

## CI and release surface

- `ci.yml`: fmt, clippy with warnings denied, unit tests, release CLI build, headless renders, frame verification, audio/subtitle export, MP4 probe, editor frontend typecheck/tests/build, Tauri shell build, screenshot artifact, bench, audit, golden-image check.
- `render-video.yml`: manual distributed render with plan job, chunk matrix, assemble job.
- `release.yml`: CLI tarball and editor `.deb`, SHA256SUMS.
- `dependabot.yml`: Cargo, Tauri Cargo, npm, GitHub Actions.

## Rough code shape

- About 12k lines of Rust, about 2.6k lines of TypeScript/TSX, and about 200 lines of CSS.
- `rm-core` is the largest source file at 2,205 lines.
- `rm-cli` is 1,676 lines.
- `rm-editor-bridge` is 1,476 lines.
- `editor/src/App.tsx` is 1,416 lines and is the largest UI file.
- Tests are mostly inline `#[cfg(test)]` modules; there is no broad integration-test suite.

## What is notably absent

- No MCP crate, MCP server, HTTP API, WebSocket API, job queue, or live session protocol.
- No multi-scene container or sequence model.
- No asset database or content-addressed project cache.
- No plugin SDK or scripting language.
- No collaboration, comments, review, or version-control UI.
- No real-time embedded 3D viewport.
- No frame-parallel renderer.
- No GPU benchmark matrix or hardware compatibility dashboard.
- No crash reporting or telemetry pipeline.
