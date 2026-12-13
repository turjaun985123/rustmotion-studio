# Tutorial: install to first 3D render (RM-1953)

No hidden steps. Two paths: release binary (fastest) or source.
Canonical detail: `docs/INSTALLATION.md`, `docs/GETTING_STARTED.md`.
Bangla version: `product-tutorial-first-render-bn.md`.

## 0. What you need

- Linux x86_64 (the released CLI tarball target). Other platforms:
  build from source; treat as unverified until CI covers them.
- A Vulkan driver: a real GPU driver, or Mesa lavapipe
  (`mesa-vulkan-drivers` on Debian/Ubuntu) for software rendering.
- FFmpeg + ffprobe, only for MP4 `export`/`assemble`.
- ~1 GB free disk for frames/output.

Check before you start:

```sh
ffmpeg -version   # only needed for export
vulkaninfo --summary 2>/dev/null | head -20   # optional; lavapipe is fine
```

## 1. Install

Release path: download the Linux x86_64 CLI tarball from the
releases page (linked from README), unpack, put `rustmotion` on
PATH. Editor `.deb` is a separate asset; AppImage exists only if
the CI bundle step attached one — check the release listing, do not
assume.

Source path:

```sh
git clone https://github.com/turjaun985123/rustmotion-studio
cd rustmotion-studio
cargo run --release -p rm-cli -- --help
```

Everywhere below, `rustmotion` may be replaced by
`cargo run --release -p rm-cli --`.

## 2. Validate an example (no GPU needed)

```sh
rustmotion validate projects/examples/spinning-cube
```

Expect one JSON object per line on stdout, exit code 0. Exit codes:
0 success, 2 usage/validation, 3 render/GPU, 4 I/O, 5 output
verification, 6 encode. If validation fails, the JSON names the
field — fix that, not the renderer.

## 3. Render 60 frames headlessly

```sh
rustmotion render projects/examples/spinning-cube \
  --frames 0-59 --output output/spinning-cube
```

640x360, 30 fps. Add `--force-fallback-adapter` to require the
software adapter (what CI does). The log and `render-manifest.json`
name the adapter actually used — read it; that is your proof of
where pixels came from.

## 4. Verify the sequence

```sh
rustmotion verify-frames output/spinning-cube \
  --expect-count 60 --width 640 --height 360
```

This checks count, dimensions, non-blank frames, and motion. A
green verify + manifest is the smallest proof-carrying artifact.

## 5. Make it yours from a template

```sh
rustmotion template list
rustmotion template instantiate explainer-short \
  --dest projects/my-film --var title="How Rain Works"
rustmotion validate projects/my-film
rustmotion preview projects/my-film --frame 15 --output preview.png
```

Template variables are textual RON substitutions (see
`docs/TEMPLATES.md`): avoid double quotes inside `title`.

## 6. Export MP4 (needs FFmpeg)

```sh
rustmotion export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

On a small machine (~6-8 GiB RAM) add `--profile low-resource`.
Export is ffprobe-validated; loudnorm/chapters per `docs/EXPORT.md`.

## 7. If something fails

- No Vulkan adapter → install `mesa-vulkan-drivers`, retry with
  `--force-fallback-adapter`. See `docs/TROUBLESHOOTING.md`.
- Missing FFmpeg → only export/assemble need it; render/verify do not.
- Bangla tofu (boxes) → you are not using the bundled fonts path;
  see `docs/SUBTITLES.md` shaping section.
- Budget/cap refusal → invalid resource values exit 2 by design;
  see resource governance in `docs/CLI_REFERENCE.md`.

## Done means

You have: validated project, 60 verified frames, a manifest naming
the adapter, and (optionally) an MP4. That is the whole loop every
larger workflow — RMScript, MCP, editor, distributed chunks —
builds on.
