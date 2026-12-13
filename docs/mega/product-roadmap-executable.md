# Executable roadmap contract (RM-2000, RM-1986; Plan 3 D50)

The roadmap is executable when every item can answer four
questions without hand-waving: who owns it, what evidence closes
it, what is its status, and where is the proof artifact.

## Item record schema
```yaml
id: RM-1953            # stable, never reused
title: Install-to-first-3D-render tutorial
owner: docs            # named person or role; "unassigned" is a status, not an owner
status: specified | in-progress | ci-proven | blocked | unverified | n/a
evidence: docs/mega/product-tutorial-first-render.md
proof: CI run id / manifest hash / inspected still / test name
limits: Vega 7 + real-display unverified
```
Rules:
- `ci-proven` requires a green CI run on the exact commit,
  recorded in `PROGRAM_STATUS.md`. Local runs do not count
  (workspace law: GitHub Actions is the judge).
- `n/a` requires a technical reason and is not completion
  (Plan 3 execution rules).
- Partials are not counted. An item with a spec but no proof is
  `specified`, however good the spec is.
- Status labels on the public roadmap use exactly this vocabulary
  so users can tell shipped from promised.

## Where records live
- Program ledger: `PROGRAM_STATUS.md` (counts, wave verdicts).
- Plan definitions: `analysis/plan-2/`, `analysis/plan-3/`
  (workstreams x 50 dimensions = cells; cell id = workstream
  base + dimension - 1).
- Slice mappings: `docs/mega/product-cells.md` for this slice;
  sibling slices keep their own mapping files. Mapping files
  claim evidence, never completion — the integrator/CI phase
  promotes status in the ledger.

## Ownership (D50) for product/docs/community
Owner role: maintainer (docs + release). Support path: GitHub
issues; security: private disclosure
(`product-community-governance.md`); escalation:
`product-support-runbook.md`. Runbooks: release
(`product-release-policy.md`), support/incident
(`product-support-runbook.md`), showcase refresh
(`product-showcases.md`).

## Review cadence
Each wave close: ledger updated, mapping files reconciled,
claims whose proof expired are downgraded in the same PR.
Each release: capability matrix + roadmap labels re-checked
against the ledger before announcement.
