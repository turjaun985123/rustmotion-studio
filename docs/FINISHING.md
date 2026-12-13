# Production finishing (Wave 20)

Delivery-grade output: render profiles and social presets,
frame/shot/scene ranges, image sequences, codec/bitrate/
pixel-format/color/HDR/alpha controls, audio finishing with
stems, subtitle burn-in + soft tracks with caption QA, proof
manifests, contact sheets, review packages, batch queues with
resume, and output verification. CLI: `rustmotion finish ...`;
session/MCP: `finish_*` tools (registry 197 → 204); editor:
Finishing tab; RMScript: `delivery_presets()`,
`loudness_targets()`, `caption_cps(text, seconds)`.

## Delivery profiles

`rustmotion finish profiles` lists every preset with measurable
settings. Kinds: preview (640x360), draft (960x540), review
(1280x720), final (project size, two-pass, -14 LUFS), archival
(ProRes MOV), alpha-overlay (ProRes 4444 + alpha), alpha-webm
(VP9 + alpha), youtube-1080p, youtube-4k (HEVC), reels-9x16 /
tiktok-9x16 / shorts-9x16 (1080x1920), square-1x1 (1080x1080),
horizontal-16x9, podcast-video (-16 LUFS), broadcast (HEVC,
EBU R128 -23 LUFS), web (VP9/WebM), mobile (720p),
low-resource (640x360 draft for software rendering).

Production templates (`finish templates`): product-demo,
character-dialogue, social-explainer — preset sets, loudness
and subtitle policy, and a delivery checklist each.

## Ranges and cameras

`--range all | 0-89 | scene:1 | scene:<id> | shot:<id>` (shots
are scenes in this model). Ranges are validated against the
project duration; audio and soft subtitles are trimmed/shifted
to the range, chapters inside the range are re-based.
`--camera <name>` selects a camera node for this output
(validated against the project's cameras; `main` is default).

## Encoding

Codecs: H.264, HEVC, AV1, VP9, ProRes (4444 profile for alpha,
422 HQ otherwise). Containers: MP4/MOV/WebM/MKV as the codec
allows. Controls: `--crf`, `--bitrate-kbps`, `--keyframe-interval`,
pixel format derived from color spec + alpha, `--two-pass` (H.264/VP9, bitrate-based), `--color bt709|srgb|hdr10|hlg`.

Unsupported combinations fail with a plain-language reason
(`finish explain --codec h264 --alpha`): H.264/HEVC/AV1 have no
alpha here (use ProRes 4444 MOV or VP9 WebM); HDR PQ/HLG needs
HEVC or AV1 at 10-bit with BT.2020 primaries. HDR here is
BT.2020 + PQ/HLG metadata, 10-bit encoding and (for libx265)
HDR10 mastering-display/max-CLL params over the SDR-rendered
frames — the renderer does not yet produce HDR scene luminance,
and no claim otherwise is made.

Encodes are atomic: FFmpeg writes a temp sibling, the result is
probed, then renamed over the destination. An encoder crash or
interrupted write never leaves a truncated destination file.

## Audio finishing

Buses: dialogue (dialogue lines + clips with `role: "dialogue"`
or voice-like ids), music (`role: "music"` / music-like ids),
effects (everything else). Music/effects duck under dialogue
(sidechain RMS envelope, default -8 dB), then EQ (low shelf /
presence / high shelf), compressor (threshold/ratio/attack/
release/makeup), and a true-peak ceiling limiter (4x
oversampling estimate). `finish audio` writes the finished mix
plus dialogue/music/effects stems (post-ducking, pre-master, so
they sum to the pre-master mix) at 16/24-bit PCM or 32-bit
float, 44.1/48/96 kHz, mono/stereo, with an `audio-qa.json`:
BS.1770-style gated integrated loudness + LRA, true peak,
clipping count, DC offset, silence spans, channel layout and
sample-rate checks. Loudness targets: youtube -14 LUFS/-1.5
dBTP, podcast -16/-1, broadcast-ebu -23/-1, broadcast-atsc
-24/-2; encode-time normalization is FFmpeg two-pass loudnorm
to the chosen target, and verification reads loudness back from
the finished file.

Honest limits: resampling is linear interpolation; true peak
is an oversampling estimate, not a certified meter; the
built-in loudness meter uses standard 48 kHz K-weighting with
absolute+relative gating and is cross-checked against FFmpeg
loudnorm in CI.

## Subtitles

Burn-in uses the exact bundled font stack (Noto Sans + Noto
Sans Bengali, harfrust shaping); Bangla conjuncts স্কুলে /
বিশ্বাস / ক্ষমা are a hard gate in tests and CI. Soft tracks are
muxed per language with `language`/`title` metadata and
default/forced dispositions (mov_text in MP4/MOV, WebVTT in
WebM, SRT in MKV). Export formats: SRT, VTT, ASS (karaoke `\k`
word timing, styled), JSON; `--per-language` writes one file
per language. Caption QA (`finish caption-qa`): reading speed
(CPS, visible-cluster counting so conjuncts count once),
overlaps, line length/count, duration bounds, safe-area width
estimate, word-timing bounds, and missing-glyph checks against
the bundled fonts.

## Proof, packages, batch, resume

Every `finish export` writes `<output>.manifest.json`: project
hash, scenes, asset hashes, per-frame hashes, output hash,
settings, tool versions, verification summary. `finish package`
builds a deterministic ustar review package (video, captions
srt/vtt/ass, credits from asset license metadata, notes,
report, manifest, contact sheet when present) with optional
delivery-approval metadata. `finish batch` exports presets x
languages through a queue JSON; re-running skips jobs whose
output hash still verifies, marks failures `partial`, preserves
completed artifacts, and continues. `--frames-dir --resume`
reuses rendered frames whose recorded hashes still verify.
Distributed chunk renders feed `finish encode` directly
(frame sequence + audio + subtitles in, verified output out),
composing with the existing plan/queue/assemble worker flow.

`finish contact-sheet` samples a frame directory into a labeled
grid; thumbnails/proxies are the review/mobile presets or
`finish encode` with a smaller frame sequence.

## Verification and invariants

`finish verify` (and every export) checks probe expectations
(codec, size, fps, duration, audio, subtitle tracks, chapters,
alpha pixel format), fully decodes the file, and reads loudness
back. An output is complete only when verification passes.

Production-output invariants: verification before completion;
duration/frame count match the range; audio rate/layout/
loudness measured, never assumed; subtitle language/default/
forced explicit; unsupported combos fail plainly; manifests
hash everything with SHA-256; partial jobs marked partial;
resume reuses only hash-verified frames; deterministic frames
for identical project+settings (encoder bits may vary by FFmpeg
build); no format claim beyond what ffprobe read back.

## Preflight

`finish preflight --preset <name>` checks camera presence,
font/glyph coverage, audio assets + QA, caption QA, and output
combination/FFmpeg availability before a long render.

Known differences: EXR sequences are an uncompressed scanline
half-float RGBA subset (no tiles/deep/compression); alpha
content depends on transparent background/overlays (the channel
is always written and probe-verified); two-pass is H.264/VP9 only; surround layouts are mono/stereo only.
