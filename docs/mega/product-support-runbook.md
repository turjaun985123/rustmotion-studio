# Support policy, diagnostics & runbook (RM-1979..RM-1982; Plan 3 H10/D50)

## Support policy (RM-1981)
- Supported: latest stable release; previous stable for security
  fixes until the next stable ships. Beta: best-effort. Nightly:
  unsupported — reproduce on stable before filing.
- Support channel today: GitHub issues on
  `turjaun985123/rustmotion-studio`. No SLA is promised; this is
  an open-source project, and pretending otherwise would be the
  first support bug.
- A useful report contains: version + channel, OS, adapter line
  from `render-manifest.json`, exact command, JSON output, exit
  code, and a minimal project/template id that reproduces it.
  Reports without a reproduction get a request for one, kindly
  and once.

## Escalation paths
1. Usage/how-to -> docs map (`product-docs-map.md`), then issue
   with `question` label.
2. Bug with reproduction -> issue with fixture; severity by
   data-loss/corruption first, wrong pixels second, cosmetics last.
3. Security -> private disclosure path in
   `product-community-governance.md`, never a public issue.
4. Data corruption / project won't load -> attach the project
   file (or minimal reduction); loader must fail typed, never
   panic — a panic is itself the bug to file.

## Diagnostics & crash reporting (RM-1979)
- Opt-in only, explicit consent, off by default. No scene content,
  no project files, no asset names leave the machine.
- A diagnostics bundle is user-generated and user-inspected
  before sending: version, OS, adapter, exit codes, redacted log
  tail, error codes. Redaction removes home paths, tokens, and
  any string matching secret patterns; the bundle lists what was
  removed.
- Crash = typed error + JSON line wherever possible; a hard crash
  must still leave the journal/autosave recovery path intact
  (editor recovery, Wave 4/6 patterns).

## Doctor command (RM-1980) — specification
`rustmotion doctor` (not yet shipped; do not document as existing)
must check and report as JSON lines with stable codes:
GPU/Vulkan adapter (real vs lavapipe, named), FFmpeg/ffprobe
presence+version, bundled fonts + Bangla shaping smoke, template
root validity, workspace writability, resource-governance config
validity. Exit 0 = all required checks pass; each failure names
the fix (install package, flag, doc link). Doctor never modifies
anything; `--fix` is out of scope until separately designed.

Until doctor ships, the manual equivalent is tutorial steps 0-4
plus `docs/TROUBLESHOOTING.md`.

## Community channels (RM-1982)
GitHub Discussions/issues are the channel of record until a forum
exists; moderation follows the code of conduct in
`product-community-governance.md`. No Discord/Telegram support
promise is made here — if one opens, this page gains its link,
moderators, and archive policy in the same PR.

## Runbook: common incidents
| Symptom | First check | Fix path |
| --- | --- | --- |
| No Vulkan adapter (exit 3) | `vulkaninfo`, lavapipe installed? | `mesa-vulkan-drivers`, `--force-fallback-adapter` |
| Export fails (exit 6) | FFmpeg/ffprobe on PATH + version | Install FFmpeg; render/verify unaffected |
| Bangla tofu | Bundled-font path, subtitle style | `docs/SUBTITLES.md` shaping |
| Validation exit 2 after upgrade | Format version vs app version | Migration guide; compat matrix |
| Blank/identical frames | verify-frames motion check, manifest | Scene/camera inspection, preview frame |
| Editor won't open project | Journal/autosave recovery prompt | Recovery flow; file bug with project if typed error absent |
