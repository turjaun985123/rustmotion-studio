# RustMotion Studio

A Rust-powered, code-first animation and video production platform:
describe a scene in a declarative project file, animate it with
deterministic keyframes, and render exact frames headlessly — on a
local machine or in GitHub Actions CI.

**Status: Phase 1 (foundation).** What works today, proven in CI:

- A versioned RON project format (`project.ron`) an AI coding agent
  can author directly.
- Primitive 3D scene: cube, plane, sphere; perspective camera;
  directional + ambient lighting; depth-buffered WGSL shading.
- Deterministic keyframe animation (linear/step/smoothstep/cubic/
  Bezier easing, once/loop/ping-pong) sampled by exact frame number —
  no wall clock anywhere in evaluation.
- Headless wgpu offscreen rendering to a PNG sequence, with the
  adapter used (real GPU or Mesa lavapipe software Vulkan) reported
  in the log and in `render-manifest.json`.
- Frame-sequence verification (count, dimensions, non-blank content,
  motion between frames) — the seed of distributed-render checks.

Not yet (see [ROADMAP.md](ROADMAP.md)): GLB characters, timeline
editor, audio/dialogue, subtitles, MP4 export, Tauri desktop editor.
Phase 2 is gated on Phase 1 being green in CI.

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
```

A Vulkan driver is required: a real GPU driver, or Mesa lavapipe
(`mesa-vulkan-drivers` on Debian/Ubuntu) for software rendering.
Pass `--force-fallback-adapter` to require the software adapter —
that is what CI does, so the proof never depends on a physical GPU.

All CLI status output is one JSON object per line. Exit codes:
0 success, 2 usage/validation, 3 render/GPU failure, 4 I/O failure,
5 frame verification failure.

## Layout

| Crate | Responsibility |
| --- | --- |
| `crates/rm-core` | Versioned project/scene model, RON loading, validation |
| `crates/rm-animation` | Deterministic keyframe evaluation and easing |
| `crates/rm-render` | Headless wgpu offscreen renderer, PNG output |
| `crates/rm-cli` | The `rustmotion` binary |

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for design
decisions, [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) for exact
current state, and [ROADMAP.md](ROADMAP.md) for the phase plan.

## License

MIT — see [LICENSE](LICENSE).
