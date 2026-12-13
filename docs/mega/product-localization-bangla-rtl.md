# Localization guidance: Bangla, RTL, complex scripts (RM-1995; Plan 3 H16/D17)

## What exists (grounded)
- Editor UI: EN/BN (Wave 4), Bangla strings screenshot-checked.
- Subtitles: Bangla + English burn-in with real conjunct shaping
  via bundled OFL Noto fonts, karaoke, SRT/VTT/JSON interchange,
  soft `mov_text` (README, `docs/SUBTITLES.md`).
- Dialogue template is Bangla-ready; tutorial exists in Bangla
  (`product-tutorial-first-render-bn.md`); new `bangla-lesson`
  template pending CI.
- Language tags: subtitle language uses ISO codes (`ben`/`bn`
  handling recorded in Wave 20 fix rounds) — check
  `docs/SUBTITLES.md` for the exact accepted set before authoring.

## Bangla authoring rules
- Write Bangla in Unicode, never legacy ANSI/Bijoy encoding;
  conjuncts (যুক্তাক্ষর) must shape — if you see broken clusters
  or tofu, that is a bug to report with the exact string, not a
  font-size problem.
- Keep subtitle lines short enough for the frame; test at final
  resolution, stills inspected by a Bangla reader.
- Numbers/dates: decide per project (Bengali digits vs Latin) and
  be consistent; templates default to Latin digits in RON values
  because they are machine values, display text is author's choice.
- Mixed EN/BN lines: check bidirectional ordering in preview
  frames, especially punctuation and numbers at line ends.

## RTL guidance (Arabic, Hebrew, Urdu — criteria, not claims)
RTL editor layout and subtitle shaping beyond Bangla are **not
claimed as proven**. Requirements before claiming support:
1. Text shaping + bidi algorithm verified with real strings in
   burn-in and editor, stills human-inspected.
2. Editor layout mirroring: panels, timeline direction, and
   keyboard navigation tested; timeline time direction is a
   product decision to record, not an accident of CSS.
3. Subtitle interchange (SRT/VTT) round-trips RTL text without
   reordering corruption; `mov_text` language tags correct.
4. A template/example in an RTL language, CI-validated.
Until then, docs must say "RTL: not yet verified" wherever
localization is summarized.

## Adding a language
1. Editor strings: complete key set, no fallback-to-English
   silently in shipped UI; missing keys fail a CI check (to wire).
2. Fonts: OFL/compatible license, bundled locally, no CDN.
3. Subtitle shaping proof still + interchange round-trip.
4. Tutorial or at least getting-started translation reviewed by a
   native reader.
5. Ledger entry recording what was actually verified.

## Localization QA checklist
- [ ] No tofu/broken conjuncts in subtitle stills at final size
- [ ] EN/BN editor screenshots: no overflow, labels complete
- [ ] SRT/VTT export re-imports identical text + timings
- [ ] Language tags correct in MP4 `mov_text`
- [ ] Template defaults render in the target language
