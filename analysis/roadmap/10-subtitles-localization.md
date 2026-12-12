# 10 — Subtitles & Localization

Scope: make subtitle and caption production reliable for complex scripts, multiple languages, social formats, and automated agent workflows.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0451** P0/H — Define a versioned subtitle model with cues, styles, speakers, languages, and render metadata.
- [ ] **RM-0452** P0/H — Import and export SRT, WebVTT, and ASS with explicit handling of unsupported features.
- [ ] **RM-0453** P1/M — Add cue-level timing precision independent of video frame rounding.
- [ ] **RM-0454** P1/M — Add cue splitting, merging, shifting, scaling, and snapping operations with undoable commands.
- [ ] **RM-0455** P1/M — Add overlap detection and a resolution workflow that never silently drops text.
- [ ] **RM-0456** P0/H — Validate Bangla shaping, conjuncts, matras, and punctuation with deterministic HarfBuzz-based layout.
- [ ] **RM-0457** P1/H — Add complex-script shaping reports that expose missing glyphs and fallback fonts.
- [ ] **RM-0458** P1/H — Add RTL and bidirectional text layout for Arabic, Hebrew, Urdu, and mixed-direction captions.
- [ ] **RM-0459** P1/M — Add Unicode normalization and confusable-character checks for identity and branding text.
- [ ] **RM-0460** P1/M — Add font fallback chains with per-language overrides and deterministic selection.
- [ ] **RM-0461** P1/M — Add font embedding and subsetting metadata for portable subtitle rendering.
- [ ] **RM-0462** P1/M — Add line breaking for CJK, Thai, and Indic scripts using locale-aware rules.
- [ ] **RM-0463** P1/M — Add line balancing and maximum-line-width constraints with hyphenation controls.
- [ ] **RM-0464** P1/M — Add reading-speed calculations and configurable characters-per-second limits.
- [ ] **RM-0465** P1/M — Add minimum and maximum cue duration policies with warnings rather than forced edits.
- [ ] **RM-0466** P1/H — Add safe-area and title-safe validation for vertical, square, and broadcast outputs.
- [ ] **RM-0467** P1/H — Add collision avoidance against faces, lower-thirds, UI, and other on-screen elements.
- [ ] **RM-0468** P2/M — Add cue positioning modes including bottom, top, center, speaker-anchored, and custom regions.
- [ ] **RM-0469** P2/M — Add rich styling for bold, italic, underline, color, outline, shadow, and background boxes.
- [ ] **RM-0470** P2/M — Add karaoke and word-level highlight timing with deterministic animation.
- [ ] **RM-0471** P2/M — Add speaker labels and automatic color assignment with accessible contrast.
- [ ] **RM-0472** P2/M — Add SDH support for sound effects, music cues, and non-speech information.
- [ ] **RM-0473** P2/M — Add forced-narrative tracks for translating on-screen foreign-language dialogue.
- [ ] **RM-0474** P2/M — Add caption-preset templates for social, documentary, interview, and educational styles.
- [ ] **RM-0475** P1/M — Add a locale-aware translation workflow with source/target pairs and review states.
- [ ] **RM-0476** P2/M — Add glossary and term-base support for names, brands, and technical vocabulary.
- [ ] **RM-0477** P2/M — Add translation memory import/export with exact and fuzzy match metadata.
- [ ] **RM-0478** P2/M — Add placeholders and variable interpolation for product names, numbers, and dates.
- [ ] **RM-0479** P2/M — Add locale-specific number, date, currency, and measurement formatting.
- [ ] **RM-0480** P2/M — Add pluralization and gender-aware translation hooks without embedding language logic in renderer code.
- [ ] **RM-0481** P1/M — Add subtitle preview frames generated with the exact renderer and font stack used for final output.
- [ ] **RM-0482** P1/M — Add burn-in rendering as a compositor overlay with frame-accurate timing.
- [ ] **RM-0483** P1/M — Add soft-subtitle muxing with language tags, default flags, and forced-track metadata.
- [ ] **RM-0484** P2/M — Add multiple concurrent subtitle tracks with explicit render visibility rules.
- [ ] **RM-0485** P2/M — Add subtitle QA reports covering overlaps, CPS, reading time, missing glyphs, and safe-area violations.
- [ ] **RM-0486** P2/M — Add automatic cue segmentation suggestions based on pauses and sentence boundaries.
- [ ] **RM-0487** P2/H — Add optional speech-to-text integration through a pluggable provider with confidence and provenance.
- [ ] **RM-0488** P2/M — Add audio-to-subtitle alignment for correcting imported timing against a known transcript.
- [ ] **RM-0489** P1/M — Add agent-facing commands to list cues, adjust timing, set translations, and run QA.
- [ ] **RM-0490** P2/M — Add subtitle diffing that compares text, timing, style, and language metadata.
- [ ] **RM-0491** P2/M — Add round-trip tests across SRT, VTT, and ASS without silently losing style metadata.
- [ ] **RM-0492** P1/M — Add shaping regression tests with representative Bangla conjuncts, Arabic joins, and mixed-direction lines.
- [ ] **RM-0493** P2/M — Add emoji and pictograph fallback handling with clear unsupported-glyph reporting.
- [ ] **RM-0494** P2/L — Add accessibility presets for high contrast, large text, and reduced transparency.
- [ ] **RM-0495** P2/L — Add automatic caption translation as an explicitly optional external service integration.
- [ ] **RM-0496** P2/M — Add localization package export containing subtitles, fonts, metadata, and review manifests.
- [ ] **RM-0497** P2/M — Add per-language render manifests so localized variants remain reproducible.
- [ ] **RM-0498** P1/M — Add timing and layout validation to the render preflight report.
- [ ] **RM-0499** P2/M — Add a reusable lower-third plus subtitle template for interviews and explainers.
- [ ] **RM-0500** P0/M — Document subtitle layout, shaping, fallback, and export rules with concrete examples.
