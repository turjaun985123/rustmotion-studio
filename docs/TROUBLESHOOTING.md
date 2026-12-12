# Troubleshooting

Every failure is a JSON error line on stderr with a meaningful
exit code (see [CLI_REFERENCE.md](CLI_REFERENCE.md)). Start from
the code and message; the common cases are below.

## No Vulkan adapter (exit 3)

Symptom: `render` / `preview` / `export` / `render-chunk` fails
with a render/GPU error about no adapter, or the log shows an
adapter you did not expect.

- The renderer needs a Vulkan driver. On Linux it is Vulkan-only
  by design — there is no OpenGL fallback path.
- No GPU (or headless server/CI): install Mesa lavapipe,
  `sudo apt install mesa-vulkan-drivers libvulkan1`, and render
  on the software adapter. Add `--force-fallback-adapter` to
  require it explicitly (CI proof mode).
- GPU present but not picked: check your Vulkan driver is
  installed and visible to the user running the command
  (`vulkaninfo` from `vulkan-tools` lists devices). The
  `render.start` log line and `render-manifest.json` always name
  the adapter actually used — llvmpipe / Cpu means software
  rendering: correct frames, slower.
- Note the honest limit: CI proof is llvmpipe software rendering.
  Real-GPU behavior/performance is unverified at v0.1.0; if a
  real GPU driver misbehaves, `--force-fallback-adapter` is the
  known-good path while you report it.

## FFmpeg missing (exit 6)

Symptom: `export` or `assemble` fails with "ffmpeg not found on
PATH" or "ffprobe not found on PATH".

Install FFmpeg (`sudo apt install ffmpeg`); both `ffmpeg` and
`ffprobe` must be on `PATH`. Frame-sequence rendering (`render`,
`preview`), WAV mixing (`mix`), and subtitle export (`subtitles`)
work without FFmpeg — only MP4 encode/assembly needs it.

## Bangla subtitles show tofu (□□□)

They should not: subtitle burn-in uses real complex-text shaping
(harfrust via cosmic-text) with bundled OFL Noto Sans + Noto Sans
Bengali fonts embedded in the binary, and font fallback is
restricted to those faces. Conjuncts like স্কুলে, বিশ্বাস, ক্ষমা,
বন্ধু are covered by tests and CI stills; system fonts are not
involved.

If you do see tofu or wrong shaping:

- Check whether the project sets a custom font
  (`subtitle_style.font_file`). A custom font without Bengali
  coverage — or without proper GSUB/GPOS shaping tables — will
  produce tofu. Remove `font_file` to return to the bundled
  fonts, or supply a font with real Bengali support. The custom
  font path must be project-relative; a missing file fails
  validation.
- Check the text itself is valid Unicode Bangla (not a legacy
  Bijoy-style encoding pasted as Latin codepoints). The shaper
  shapes what is actually in the string.
- In the editor's browser demo mode, Bangla UI text uses the
  bundled Noto Sans Bengali webfont; a stale cached bundle can
  look broken — hard-refresh. The Tauri app and CLI burn-in do
  not depend on browser fonts.

## Missing asset or unknown clip (exit 2)

Symptom: `validate` (or any command) fails naming a missing file
or a clip that does not exist. This is validation doing its job —
assets are opened up front so failures happen before rendering.

- Asset paths must be relative to the project directory and stay
  inside it: absolute paths and `..` are rejected. Move the asset
  into the project folder and reference it as e.g.
  `assets/Fox.glb`, `audio/line1.wav`.
- Unknown clip: run `rustmotion inspect assets/Model.glb` and use
  the exact clip names from its JSON report (case-sensitive).
- Unsupported glTF feature (morph targets, Draco/meshopt,
  alpha-blend material, normal/occlusion/emissive/
  metallic-roughness textures, non-triangle primitives, …):
  these are typed load errors, never silent wrong rendering.
  Re-export the asset without the feature; see
  [CHARACTER_ANIMATION.md](CHARACTER_ANIMATION.md) for the
  supported subset.
- Audio that fails to decode: supported formats are WAV, MP3,
  OGG/Vorbis, FLAC (Symphonia). Anything else is a typed error.
- Editor save-as does not copy assets yet: after saving to a new
  directory, copy `assets/` and `audio/` yourself; validation
  flags what is missing.

## Memory budget rejection (exit 2)

Symptom: "estimated frame working set … exceeds half the …
memory budget".

The estimated per-frame working set (24 bytes/pixel deliberate
over-estimate) may use at most half of `--memory-budget-mb`,
leaving room for models/textures/audio. Fix by lowering the
resolution (`--width`/`--height` on `render`, or the project
resolution for `export`/`preview`) or raising the budget
(`--memory-budget-mb`, `RUSTMOTION_MEMORY_BUDGET_MB`, or
`memory_budget_mb` in `rustmotion.toml`). Valid range:
128–65536 MiB. Invalid governance values are always rejected
with exit 2, never clamped — check for typos in env vars and
config keys (`profile`, `workers`, `memory_budget_mb` only).

## Low-resource resolution cap (exit 2)

Symptom: "resolution 1920x1080 exceeds the low-resource profile
cap 1280x720".

That is the profile working as designed: `--profile
low-resource` targets ~6–8 GiB RAM machines (2 workers, 1536 MiB
budget, 1280×720 cap) and refuses rather than silently
downscaling. Render at or below the cap, or use
`--profile standard` (and accept the memory use). Remember
precedence: flags > `RUSTMOTION_*` env > `rustmotion.toml` >
defaults — a forgotten env var or config file can keep you in
low-resource; the `resources` object in the log line shows the
effective limits.

## Chunk assembly refusal (exit 5, sometimes 2)

Symptom: `assemble` refuses before encoding, naming a chunk or
frame. Assembly verification is strict on purpose:

- **Missing/duplicate chunk**: every chunk in the plan must be
  present exactly once under `--chunks`, each subdirectory
  containing `chunk-manifest.json`. In GitHub Actions, re-run
  failed jobs — completed chunk artifacts persist and are not
  re-rendered.
- **Project changed after planning** (exit 2): the project
  file's SHA-256 no longer matches the plan. Re-run
  `rustmotion plan` and re-render chunks; frames from different
  project versions are never mixed.
- **Corrupt/wrong-sized frame**: frame size, SHA-256, or PNG
  dimensions differ from the chunk manifest. Re-render that
  chunk; do not hand-edit manifests or plans (the `plan_hash`
  seal detects edits).
- **Tiling gap/overlap**: chunks do not cover the planned range
  exactly — usually chunks from two different plans in one
  directory. Start from a clean chunks directory.

## Editor won't build or start (WebKitGTK)

The Tauri editor needs system libraries the CLI does not:

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
cd editor && npm ci && npm run tauri dev
```

- Missing `webkit2gtk-4.1` pkg-config errors mean the dev
  packages above are not installed (runtime libraries alone are
  not enough to build).
- Node must be 24 (CI pins 24.22.1); `npm ci` installs from the
  lockfile — do not delete `package-lock.json`.
- The editor shell is its own Cargo workspace
  (`editor/src-tauri`); building the root workspace never builds
  the editor, and vice versa.
- No display: use browser demo mode (`npm run dev`) for UI work;
  real preview rendering and MP4 export need the Tauri app, a
  Vulkan driver, and FFmpeg.
- Real-display Tauri interaction is unverified at v0.1.0 — CI
  proves the binary builds and screenshots the demo UI. Report
  desktop issues with your distro, WebKitGTK version, and the
  exact error.

## Still stuck

Re-run with the failing command and capture the JSON error line
plus exit code; include `rustmotion --version`, your OS, and the
adapter line from a render log. That is enough to reproduce most
issues without guessing.
