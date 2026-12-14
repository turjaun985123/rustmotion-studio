# Build pipeline, preview proxy, video import

Three final-wave product surfaces (RM-0054, RM-0627,
RM-1610) that share one idea: every stage produces proof —
a structured report, a probe, a hash — not just a file.

## `rustmotion build` — validate → render → mix → encode (RM-0054)

One verb for the complete pipeline, built for CI and agents:

```sh
rustmotion build projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

Stages, in order, reusing the existing command
implementations (no parallel copies):

1. **Validate** — the standalone `validate` gate: project
   structure, GLB assets and named clips, overlay assets,
   audio decode, hashed-asset verification. A typo fails
   here, not at frame 500.
2. **Render** — the full frame range to PNGs plus
   `render-manifest.json` (project SHA-256, simulation hash,
   adapter, resource limits).
3. **Mix** — the deterministic 48 kHz stereo WAV.
4. **Encode** — FFmpeg MP4 (H.264/HEVC/AV1/VP9, AAC, soft
   `mov_text` subtitles when cues exist, chapters from
   markers, optional `--loudnorm`), then ffprobe validation
   of codec/dimensions/fps/duration/audio.

The build stops at the first failing stage and emits one
structured report (`build.complete` / `build.failed` JSON
event): per-stage status (`completed` / `failed` /
`skipped`), the failing stage, the ffprobe report, and any
validation failures. An encode whose output fails ffprobe
validation fails the build at the encode stage with exit
code 5 — four green stages on a red build is not a state
this report can represent. Exit codes follow the CLI
contract (2 validation, 3 render, 4 I/O, 5 verification,
6 encode).

Frames go to `<output-stem>.frames` beside the MP4 and are
removed after a successful build; `--keep-frames` or an
explicit `--frames-dir` keeps them. On failure the frames
stay — they are the debugging evidence. Governance flags
(`--profile`, `--workers`, `--memory-budget-mb`,
`--render-profile`) work as on `render`/`export`.

`build` vs `export`: `export` is render+mix+encode with
log-event reporting; `build` adds the validate gate first
and the structured per-stage report. Prefer `build` in CI.

## Encoder-backed preview proxy (RM-0627)

Frame-exact preview re-renders on every seek. For long
timelines, `preview-proxy` renders the whole timeline once
at reduced resolution, encodes it to a draft MP4 through
the same FFmpeg path as export, and caches it under a
content key:

```sh
rustmotion preview-proxy projects/examples/fox-dialogue \
  --output output/fox-preview.mp4
# second run: cache hit, a file copy — no render
```

- **Geometry**: aspect preserved, never upscaled, even
  dimensions; defaults cap at 640×360 (`--max-width`,
  `--max-height`).
- **Frame stepping**: timelines over `--max-frames`
  (default 900 rendered frames) render every Nth frame,
  where N is the smallest divisor of the project fps that
  fits the ceiling — encode fps is `fps / N`, so duration
  and audio sync are preserved exactly, never time-stretched.
- **Cache**: key = SHA-256 over the project file hash, the
  sorted referenced-asset hashes, and the proxy parameters,
  stored as `<key>.mp4` + `<key>.json` under `--cache-dir`
  (default `.rustmotion/preview-cache`). Any content or
  parameter change changes the key: invalidation by
  construction, no mtime guessing. `--force` re-renders.
  An entry whose ffprobe validation fails is evicted, never
  cached.
- **Honesty**: a proxy is a preview, not a master — reduced
  resolution, draft quality, possibly stepped frames. The
  report and cache metadata state geometry, step, and
  encode fps explicitly. `--no-audio` skips the mix for a
  silent, faster proxy.

## Video import with proxy + frame-rate metadata (RM-1610)

`rm_core::video_import` is the decoder-backed import path
for video assets (the byte-level box probe in
`assets::probe_asset` cannot report frame rate or codec):

- `probe_video(path)` drives `ffprobe` and returns codec,
  resolution, duration, audio presence, and the frame rate
  as an exact rational (`30000/1001`, not just `29.97`) —
  frame-exact consumers never reconstruct it from a float.
  `parse_ffprobe_json` is the pure parser, tested on
  recorded ffprobe output.
- `import_video(source, dest_dir, options)` probes,
  generates a 540p-class H.264 proxy (`.proxy.mp4`, source
  frame rate preserved exactly — no fps conversion) and a
  poster frame (`.poster.png`), verifies the proxy's
  dimensions and frame rate by re-probing it, and returns
  the asset registration record: kind `video`, frame-rate
  metadata in `metadata.extra` (`video_fps_rational`,
  `video_codec`, `video_duration_seconds`, ...), the proxy
  as a `resolution` variant, provenance recorded.
- `register_in_project(project, import)` inserts or replaces
  (by asset id) the record in the project inventory, so
  re-import updates instead of duplicating.

Missing FFmpeg, undecodable files, non-video containers,
and files with no video stream are typed errors
(`VideoImportError::code()`), never fabricated metadata.
The source file is not copied or modified; where it lives
in the project is the caller's decision, recorded via
`options.asset_path`.

Limit: this is import + derivatives + inventory. It does
not add video playback to the renderer; a registered video
asset is metadata, proxy, and poster until a timeline
video-clip surface consumes it.
