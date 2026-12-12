# Getting started

This walkthrough takes you from a fresh clone to a rendered frame
sequence, an exported MP4 with Bangla subtitles, the visual editor,
and your own scaffolded project. Every command here is real and is
the same surface CI exercises.

Commands are shown in the `cargo run` form so they work from a
clone with no install step. If you installed the release binary
(see [INSTALLATION.md](INSTALLATION.md)), replace
`cargo run --release -p rm-cli --` with `rustmotion`.

## 1. Prerequisites

- Rust via [rustup](https://rustup.rs) — `rust-toolchain.toml`
  pins the exact channel (1.100.1) and rustup selects it
  automatically inside the repo.
- A Vulkan driver: your GPU's driver, or Mesa lavapipe for
  software rendering (`sudo apt install mesa-vulkan-drivers
  libvulkan1` on Debian/Ubuntu).
- FFmpeg + ffprobe on `PATH` for the MP4 export step
  (`sudo apt install ffmpeg`).
- Node 24 and the Tauri system libraries for the editor step
  (listed in [EDITOR.md](EDITOR.md)).

## 2. Clone

```sh
git clone https://github.com/turjaun985123/rustmotion-studio.git
cd rustmotion-studio
```

## 3. Validate the spinning-cube example

A project is a directory containing `project.ron` (plus any assets
it references). `validate` parses the RON, checks every field,
opens referenced GLB assets and verifies named animation clips
exist, opens overlay assets, and decodes every referenced audio
file — so typos fail here, not at frame 500 of a render.

```sh
cargo run --release -p rm-cli -- validate projects/examples/spinning-cube
```

Output is one JSON object per line, e.g. an event
`project.valid` with the project's name, format version,
resolution, fps, and object/track/character counts. Exit code 0
means valid; 2 means a usage/validation error with the reason in
the JSON error line on stderr.

## 4. Render it headlessly

```sh
cargo run --release -p rm-cli -- render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube
```

This renders 60 frames (640×360, 30 fps) to
`output/spinning-cube/frame_000000.png` …
`frame_000059.png`, plus `render-manifest.json` recording the
project SHA-256, frame range, resolution, fps, characters, the
adapter used, and the effective resource limits. The
`render.start` log line names the adapter: a real GPU, or
llvmpipe (software Vulkan) if that is what your machine has.
Either way the frames are the same scene; only speed differs.

Rendering is sequential — one frame in flight, streamed to disk
as PNG — so long projects do not accumulate in RAM. On a small
machine add `--profile low-resource` (2 workers, 1536 MiB memory
budget, 1280×720 cap; see [CLI_REFERENCE.md](CLI_REFERENCE.md)).

## 5. Verify the frame sequence

```sh
cargo run --release -p rm-cli -- verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360
```

`verify-frames` checks the frame count, every frame's dimensions,
that content is non-blank (minimum luminance standard deviation),
and that the first and middle frames actually differ (motion
present). Failures exit with code 5 and name the problem. This is
the same check CI runs on its proof renders.

## 6. Export the fox-dialogue example to MP4

`projects/examples/fox-dialogue` is a 12-second scene: an animated
GLB fox, orbiting camera, title and lower-third overlays, Bangla +
English dialogue with burned-in karaoke subtitles, background
music, and transitions. (Its audio is procedurally generated
placeholder tones, labeled as such — not voice acting.)

```sh
cargo run --release -p rm-cli -- export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

Export renders every frame, mixes the audio timeline to 48 kHz
stereo, encodes H.264/AAC with an FFmpeg subprocess, embeds a
`mov_text` soft subtitle track, and ffprobe-validates the result
(codec, resolution, fps, duration, audio) before reporting
success. The `export.complete` JSON line includes the adapter,
audio mix statistics, and the full probe report.

Related one-offs:

```sh
# Subtitle interchange
cargo run --release -p rm-cli -- subtitles projects/examples/fox-dialogue \
  --format srt --output output/subtitles.srt

# Audio mix only, as WAV
cargo run --release -p rm-cli -- mix projects/examples/fox-dialogue \
  --output output/mix.wav

# Inspect a GLB asset: joints, clips, meshes as JSON
cargo run --release -p rm-cli -- inspect \
  projects/examples/character-walk/assets/Fox.glb
```

## 7. Open the visual editor

```sh
cd editor
npm ci
npm run tauri dev
```

In the app, type the project directory path — for example
`projects/examples/fox-dialogue` (relative to where you launched
it, or an absolute path) — and press **Open**. You get the scene
hierarchy, a rendered-frame preview at the playhead (preview
pixels equal export pixels; there is no live 3D viewport yet), an
inspector, and a multi-track timeline. Edits are validated by the
same Rust model the CLI uses before they commit, and Save writes
`project.ron` atomically.

No display handy? `npm run dev` runs the same UI in a browser in
clearly-labeled demo mode with bundled example data. See
[EDITOR.md](EDITOR.md).

## 8. Scaffold your own project

```sh
cargo run --release -p rm-cli -- new my-film
cargo run --release -p rm-cli -- validate my-film
cargo run --release -p rm-cli -- preview my-film --frame 15 --output preview.png
cargo run --release -p rm-cli -- render my-film --frames 0-59 --output output/my-film
```

`new` creates a directory with a working example scene (ground
plane + keyframed spinning cube) and proves it valid before
writing it. Edit `my-film/project.ron` from there:
[SCENE_AUTHORING.md](SCENE_AUTHORING.md) is the authoring guide
and [PROJECT_FORMAT.md](PROJECT_FORMAT.md) is the format
reference. The three projects under `projects/examples/` are the
best worked examples — format v1 (spinning-cube), v2
(character-walk), and v3 (fox-dialogue).

## Where to go next

- [CLI_REFERENCE.md](CLI_REFERENCE.md) — every command, flag,
  exit code, and the resource-governance settings.
- [HEADLESS_RENDERING.md](HEADLESS_RENDERING.md) — CI rendering,
  distributed chunks, and what GitHub Actions is (and is not) for.
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md) — no Vulkan adapter,
  missing FFmpeg, tofu subtitles, and friends.
