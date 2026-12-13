# Export (MP4)

`rustmotion export` renders every frame (3D + compositing +
subtitle burn-in), mixes the audio timeline to WAV, and encodes
with an **FFmpeg subprocess** (`rm-encoding`): H.264 video by
default (libx264, yuv420p, faststart; `--codec hevc|av1` when
ffmpeg provides the encoder, typed error otherwise), AAC audio
at 48 kHz stereo, optional `--loudnorm` two-pass loudness
normalization to −14 LUFS (measured values reported), chapter
metadata from scene boundaries, and an
optional `mov_text` soft subtitle track. The result is probed
with ffprobe and validated (codec, resolution, fps, duration,
audio presence) before success is reported.

```sh
rustmotion export projects/examples/fox-dialogue \
  --output output/fox-dialogue.mp4 --quality standard
```

Options:

- `--quality draft|standard|high` — CRF 28/20/16, x264 preset
  veryfast/medium/slow, AAC 96k/160k/256k.
- `--frames-dir DIR` — keep frames/mix/subtitles in DIR
  (default: a temp directory removed after encoding).
- `--keep-frames` — keep the temp frame directory.
- `--no-soft-subtitles` — skip the mov_text track (burn-in
  subtitles are unaffected).
- `--force-fallback-adapter` — require software rendering (CI).

Requirements: `ffmpeg` and `ffprobe` on PATH. If they are
missing, export fails with a plain error (exit code 6) — frame
sequence and WAV export keep working without FFmpeg. Frames stay
on disk as PNG files throughout; the whole video is never loaded
into RAM.

The export JSON log includes the adapter used, audio mix
statistics (peak before/after limiter, RMS), subtitle cue count,
and the full ffprobe report. Exit codes: 0 success, 2
usage/validation, 3 render/GPU, 4 I/O, 5 output verification,
6 encode (FFmpeg).

Wave 20 adds `rustmotion finish export` — delivery presets,
ranges, alpha/HDR, finished audio, soft subtitle tracks,
verification and proof manifests. See
[FINISHING.md](FINISHING.md). The legacy `export` path above is
unchanged (H.264 command byte-identical).
