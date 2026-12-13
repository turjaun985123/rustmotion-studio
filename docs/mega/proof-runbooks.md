# Ownership and runbooks (D50, all domains)

Registry/completeness judge:
`crates/rm-core/src/proof_runbook.rs`. Complement:
`trust_support` (severity/SLA/incident lifecycle, H10),
product support-runbook doc (prose). **No owner is named
by this pack** — naming owners is a maintainer decision;
the judge reports unnamed workstreams as gaps.

## Ownership registry (to fill)

One `Ownership` record per workstream A01–H20
(`all_workstream_ids()` generates the expected set):
owner, backup owner, support path (issue label / doc /
channel), escalation. `judge_ownership` fails on missing
records, unnamed owners, missing support/escalation, and
missing backups (single point of failure). Until filled,
D50 is ModelOnly for every workstream — honestly.

## Runbook template (required sections)

`judge_runbook` requires all seven sections plus a drill
within the age bound (default proposal: 90 days):

1. **Purpose** — what this workstream does, what breaks
   when it breaks.
2. **SignalsAndDashboards** — CI jobs, artifacts, logs,
   metrics an operator checks first.
3. **FirstChecks** — five-minute triage, in order.
4. **CommonFailures** — known failure shapes with fixes
   (e.g. golden drift vs fixture defect, flaky vs
   broken, llvmpipe vs real-GPU confusion).
5. **Rollback** — previous version, steps, data
   boundary (see `proof-acceptance-release.md`).
6. **Escalation** — owner, backup, when to stop and ask
   the maintainer (irreversible actions always ask).
7. **VerificationAfterFix** — the exact CI run / proof
   manifest that proves the fix; "looks fixed" is not
   verification.

## Per-domain runbook seeds (first checks)

| Domain | First checks when it breaks |
| --- | --- |
| A Agent | MCP smoke step output; tool schema version; audit log; approval-gate denials |
| B Script | `script check/lint` diagnostics; VM-vs-interpreter differential; capability grants |
| C Render | Golden stats verdict (Fail vs Invalid); adapter selection; llvmpipe vs Vega 7 scope |
| D Rig/anim/sim | Pose/replay hash drift; bake cache staleness; constraint solver limits |
| E Editor | Vitest failures; screenshot artifact; autosave/recovery state; BN/RTL layout |
| F Web | Browser proof tier actually reported; bundle size; asset hash/cache invalidation |
| G Pipeline | Chunk manifests; assembly refusal reason; ffprobe streams; loudness readback |
| H Trust | SBOM/checksum completeness; waiver expiries; quarantine expiries; secret scan |

## Drill cadence

- Rollback drill per release (H03).
- Runbook review drill quarterly per domain, or after
  any incident that used the runbook (postmortem updates
  CommonFailures).
- Ownership registry re-judged whenever a workstream
  changes hands; stale owner = gap, reported.

## Remaining

Owners unnamed, runbooks seeded not written per
workstream, no drills performed under this pack. The
machinery makes those gaps enumerable
(`coverage_summary`: D50 counts by state) instead of
letting "someone probably owns it" stand as proof.
