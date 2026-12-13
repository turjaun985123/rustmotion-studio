# Adoption metrics & privacy boundary (RM-1996; Plan 3 H19/D36/D44)

Measure task success, not vanity. Every metric below has a
definition, a source that respects privacy, and a decision it
informs. No metric justifies collecting scene/user content.

## Privacy boundary first
- Telemetry, if ever added, is opt-in, explicit, off by default
  (`product-support-runbook.md` diagnostics rules apply).
- Never collected: project files, scene content, asset names,
  subtitle text, file paths, prompts. Events are counts and
  durations with version/OS/adapter class only.
- Local-first: metrics derivable from public artifacts (releases,
  CI, issues) are preferred over instrumenting users.

## Metric definitions
| Metric | Definition | Source | Decision it informs |
| --- | --- | --- | --- |
| Time-to-first-render | Clone/install -> first verified frame sequence, tutorial steps 1-4 | Timed tutorial runs in CI + volunteer reports | Tutorial/install friction fixes |
| Template success rate | Instantiations that validate / attempts, per template id | CI validation of all templates; issue reports | Template quality, manifest minimums |
| Agent success | Skill eval scenarios passed / run, with evidence | `product-skill-evals.md` recorded runs | Skill/MCP surface fixes |
| Crash-free sessions | Sessions ending without panic / total, editor+CLI | Opt-in diagnostics only; until then: panic bug reports | Stability priorities |
| Export success | Exports ffprobe-validated / attempted | CI export proofs; opt-in counts | Codec/FFmpeg guidance |
| Docs task success | Tutorial completion without issue filed (proxy) | Issue tags referencing tutorial step | Docs rewrites |
| Release uptake | Downloads per stable release (aggregate) | GitHub release stats | Support window length |
| Support load | Issues by category/severity, time-to-first-response | GitHub issues | Runbook/docs gaps |

## Anti-metrics (do not optimize)
- Raw download counts as "users"; stars as quality; lines of code
  or items-closed as user value (the 10,000-item ledger measures
  program scope, and partials are not counted there either).
- Any metric requiring surveillance of creative work.

## Reporting
Per release: publish the table with sources and gaps ("crash-free:
no opt-in data yet") in the release notes or ledger. A metric
without a source is labelled unmeasured. Dashboard, if built,
shows definitions next to numbers — a chart without its
definition is a rumor with axes.
