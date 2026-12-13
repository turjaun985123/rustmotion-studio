# Support, incident & governance model (H08/H09/H10/H15/H18/H20)

Code: `trust_support.rs`, `trust_governance.rs`,
`trust_metrics.rs`. Complements the product support
runbook and community-governance docs.

## Support & incidents (H10/H18)
- Severity from observable signals: data loss or security
  exposure = Critical; crash without workaround = Major.
- SLA numbers are **internal targets as data**; the project
  promises no SLA today and encoding targets creates none.
  Breaches are named per ticket; Critical escalates straight
  to an incident commander.
- Support bundles must contain version/os/adapter/exit
  codes/redacted log tail/error codes, and must never
  contain scene content, project files, secrets, env vars or
  home listings.
- Incident lifecycle Detected -> Triaged -> Mitigating ->
  Resolved -> Postmortem -> Closed (regression reopens to
  Mitigating). Comms cadence by severity (Critical: 2h).
  Postmortems need root cause, ordered timeline and owned,
  dated action items. Drills remain human work.

## Governance, partners, training, research (H08/H09/H15/H20)
- Proposals: Draft -> InReview -> Accepted/Rejected/
  Withdrawn -> Implemented. Voting: quorum of non-recused
  votes, conflicted voters recorded but excluded, duplicate
  votes are errors. Code-owner approvals exclude the author.
- Partner certification: required capabilities
  (versioned contract, error taxonomy, capability scoping,
  conformance tests) plus conformance pass rate — 100%
  Certified, >=80% Provisional, else NotCertified. Contract
  compatibility: same major, or one behind with a migration
  plan. No partner exists yet; this is the bar, not a claim.
- Training grades are local rubric results (>=70% and
  >=half on every required item), not a certification
  authority.
- Research experiments must state hypothesis, metric,
  budget and exit criteria; target met = Ship, budget spent
  without target = Kill. Unbounded research is invalid.

## Metrics honesty (H12/H19)
Task-success metrics need denominators; vanity metrics are
never dashboard headlines; rates under 30 attempts are
"insufficient data". Benchmark claims need >=3 runs,
distinct seeds, one environment, low variance — otherwise
Unverified, never charitably Verified. Superlatives need
evidence references. Aggregate rollups suppress buckets
below k. Migration reports must name their losses.
