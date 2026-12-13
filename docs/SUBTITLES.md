# Subtitles

Subtitles come from dialogue lines (see [AUDIO.md](AUDIO.md)) plus
explicit cues, and are burned into frames by the compositor
(`rm-compositor`) — the same code path for `preview`, `render`,
and `export`, so preview pixels are final pixels. Export also
embeds a soft `mov_text` track unless `--no-soft-subtitles`.

## Explicit cues

```ron
subtitle_cues: [
    (start_frame: 120, end_frame: 180, text: "Hello", language: "en"),
],
```

Word timings (`words: [(text, start_frame, end_frame), ...]`,
absolute frames) drive karaoke highlighting: the spoken word is
drawn in `highlight_color`.

## Style

```ron
subtitle_style: Some((
    font_size_px: 27.0,          // px at authored resolution
    color: (r: 255, g: 255, b: 255),
    bold: true,
    outline_color: (r: 0, g: 0, b: 0),
    outline_width_px: 2.0,
    shadow_color: (r: 0, g: 0, b: 0, a: 160),
    shadow_offset_px: (x: 2.0, y: 2.0),
    background: (r: 0, g: 0, b: 0, a: 140),  // alpha 0 disables
    padding_px: 10.0,
    position: Bottom,            // or Top
    margin_px: 22.0,
    align: Center,               // Left / Center / Right
    max_width_fraction: 0.92,    // line wrapping width
    highlight_color: (r: 255, g: 210, b: 64),
    font_file: None,             // optional custom font, project-relative
)),
```

## Bangla shaping (the critical part)

Bangla is a complex script: conjuncts like স্ক (স + ্ + ক),
ক্ষ, বিশ্বাস, বন্ধু must be shaped by OpenType GSUB/GPOS, not
drawn codepoint-by-codepoint. RustMotion uses real shaping
(harfrust via cosmic-text, swash rasterization) with **bundled
OFL fonts** — Noto Sans and Noto Sans Bengali (Regular + Bold)
embedded in `crates/rm-compositor/assets/fonts/` with their
license (`LICENSE-noto.txt`, SIL OFL 1.1). Font fallback is
restricted to the bundled faces, so shaping is identical in
GitHub CI and on the production PC, with no system-font
dependence. Bangla text automatically selects the Bengali face;
Latin text selects Noto Sans; mixed lines fall back per script.

A unit test proves the shaping is real: for স্কুল the shaped
glyph count is smaller than the codepoint count, no glyph is
`.notdef` (tofu), and shaped glyph ids differ from the naive
1:1 cmap mapping. ক্ষমা / বিশ্বাস / বন্ধু / শিয়ালের গল্প are
checked for tofu as well.

## Interchange

```sh
rustmotion subtitles projects/examples/fox-dialogue --format srt --output subs.srt
rustmotion subtitles projects/examples/fox-dialogue --format vtt --output subs.vtt
rustmotion subtitles projects/examples/fox-dialogue --format json --output subs.json
```

SRT/VTT carry cue text and timestamps (millisecond rounding).
JSON additionally preserves language and word timings, which
SRT/VTT cannot represent.

Wave 20: ASS export with karaoke `\k` word timing, per-language
track files, soft-track language/default/forced metadata in
finished exports, and caption QA (reading speed, overlap, line
length, safe area, missing glyphs) via
`rustmotion finish subtitles|caption-qa`. See
[FINISHING.md](FINISHING.md).
