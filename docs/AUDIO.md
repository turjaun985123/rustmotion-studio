# Audio & Dialogue

Phase 3 adds an audio timeline to the project format (v3) and a
deterministic mixer (`rm-audio`). Decoding is Symphonia (pure
Rust): **WAV, MP3, OGG/Vorbis, FLAC**. Anything else is a typed
error at validation time, never silent.

## Audio clips

```ron
audio_clips: [
    (
        id: "music",
        file: "audio/music.wav",     // project-relative
        start_frame: 0,
        trim_start_seconds: 0.0,     // skip into the source
        duration_frames: Some(360),  // None = rest of source
        gain_db: -20.0,              // decibels, 0 = unity
        fade_in_frames: 30,
        fade_out_frames: 45,
        loop: false,                 // loop trimmed source to fill
    ),
],
```

## Dialogue

Each line carries character, text, optional voice audio, timing,
language, emotion, and optional word timings (karaoke):

```ron
dialogue: [
    (
        character: Some("fox"),
        text: "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!",
        subtitle_text: None,          // defaults to text
        audio: Some("audio/line1.wav"),
        gain_db: -8.0,
        start_frame: 24,
        duration_frames: 78,
        language: "bn",
        emotion: Some("excited"),
        words: [
            (text: "আমি", start_frame: 24, end_frame: 40),
            (text: "স্কুলে", start_frame: 40, end_frame: 56),
            // ...
        ],
    ),
],
```

Dialogue audio is mixed at the line's start frame for the line's
duration. Imported TTS audio (e.g. Kokoro WAVs) works the same
way — the engine never synthesizes or fakes voice. The example
project's dialogue audio is procedurally generated placeholder
tones, labeled as such in `scripts/generate_example_audio.py`.

## Mixing

- Output is always **48 kHz stereo f32**, exactly
  `round(duration_frames / fps * 48000)` sample frames, so audio
  and video durations agree to the sample.
- Mono sources duplicate to both channels; sources with more
  than 2 channels use the first two (surround downmix is future
  work).
- Resampling is **linear interpolation**: deterministic and
  adequate for dialogue/music beds, with aliasing on large rate
  ratios. A windowed-sinc resampler is future work — the limit is
  stated here rather than hidden.
- Clipping protection is a **soft-knee limiter** above
  |x| = 0.9 (asymptote 1.0). The pre-limiter peak, RMS, and
  limited-sample count are always reported (`mix.stats` in CLI
  JSON) so gain staging can be fixed instead of relying on it.

## CLI

```sh
rustmotion mix projects/examples/fox-dialogue --output mix.wav
rustmotion validate projects/examples/fox-dialogue   # decodes all audio
```

`export` mixes automatically and muxes the result as AAC.

Wave 20 finishing: dialogue/music/effects buses (`role` on
audio clips, inferred from id otherwise), sidechain ducking,
EQ/compressor/true-peak-ceiling chain, BS.1770-style gated
loudness + audio QA (clipping/silence/DC), stems, and
16/24-bit / float WAV at 44.1/48/96 kHz mono/stereo via
`rustmotion finish audio`. See [FINISHING.md](FINISHING.md).
