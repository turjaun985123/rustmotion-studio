# Accessibility documentation & acceptance criteria (RM-1994; Plan 3 H16/D17)

Honest baseline: editor is built + screenshotted in CI;
real-display interaction is unverified, so accessibility claims
below are criteria to meet and verify, not audited results.
No WCAG conformance is claimed until an audit exists.

## Principles
- Everything an agent can do via CLI/MCP, a human can inspect:
  JSON-lines output is screen-reader and script friendly by design.
- Video output accessibility is part of production, not polish:
  subtitles (EN/BN), chapters, loudnorm, and transcripts are
  export features (`docs/EXPORT.md`, `docs/SUBTITLES.md`).

## Editor criteria (acceptance checklist)
- [ ] Full keyboard path: hierarchy, timeline, inspector, render
      controls reachable and operable without a pointer; visible
      focus indicator in both themes.
- [ ] Labels: every control has a text label (EN and BN), no
      icon-only critical actions; status shown typographically,
      never by colour alone.
- [ ] Contrast: text meets WCAG AA ratios in light and dark
      themes; dark theme never uses black primary text.
- [ ] Motion: UI animations respect reduced-motion preference;
      preview playback can pause/step frame-exactly.
- [ ] Zoom/reflow: usable at 200% zoom without clipped panels;
      Bangla strings do not overflow (screenshot-checked in CI,
      real-display check still owed).
- [ ] Errors: typed, textual, and announced; never colour-only.

## Output criteria
- [ ] Subtitles available as burn-in and soft `mov_text`, plus
      SRT/VTT/JSON sidecars; Bangla conjunct shaping correct.
- [ ] Chapters + loudness normalization on export; dialogue
      intelligibility checked by a human listener.
- [ ] Flashing/strobe content: author guidance to avoid rapid
      luminance flashes; transitions default to gentle fades.
- [ ] Colour: meaning never carried by colour alone in templates
      (title + lower-third text present, accent is decoration).

## Documentation criteria
- Plain Markdown, heading hierarchy, alt text for any future
  images, no information locked inside screenshots.
- Bangla tutorial maintained alongside English
  (`product-tutorial-first-render-bn.md`).

## Verification
CI: editor screenshots (EN/BN), subtitle stills inspected,
contrast checks where automatable. Human: keyboard-only session
and screen-reader pass on a real display — **owed, unverified**.
Record results in the ledger; a criterion without evidence stays
unchecked.
