# Mega write-all — Trust / Ecosystem / Business slice (batch 2)

Phase A (write-all first, fix later). Branch `mega/trust` off
`mega-write-all`. **Status: new self-contained modules with
`#[cfg(test)]` tests; nothing is wired into `lib.rs`, the
session, CLI, editor or CI yet, and no item is claimed
closed.** Integration, CI proof and ledger counting belong
to the fix phase. Dependencies: existing `serde` + std only.

Complement rule: batch 1 already claimed — security slice:
H01, H02×D15/D24/D47/D49, H03×D20/D47/D49, H06×D14/D41,
H10×D37/D44, H12×D11/D23, H13×D20/D45, H17×D14/D44,
H18×D15; plugin slice: all of H06 + H07; product slice:
docs cells in H03/H04/H05/H09/H10/H11/H12/H13/H14/H15/H16/
H17/H19. This slice claims only the code-model cells
below, none of which duplicate those claims. H01, H04,
H05, H06, H07, H16 are **not claimed here**.

Files:

- `crates/rm-core/src/trust_license.rs` — SPDX-expression
  parsing/classification/obligations, redistribution
  blockers, local-first entitlement (MIT core never gated)
- `crates/rm-core/src/trust_privacy.rs` — consent by
  purpose, retention/disposition, minimization, subject
  export/delete planning, privacy-impact scoring
- `crates/rm-core/src/trust_audit.rs` — build attestation,
  chain-of-custody, decision records (ADR), evidence
  bundle completeness with non-waivable items
- `crates/rm-core/src/trust_release.rs` — semver, channel
  support windows, deprecation policy, compat matrix
  generation, release checklist, rollback-plan validation
- `crates/rm-core/src/trust_support.rs` — severity
  classification, SLA-target evaluation, escalation,
  support-bundle manifest, incident lifecycle, postmortem
- `crates/rm-core/src/trust_governance.rs` — proposal
  lifecycle, quorum voting + recusal, code-owner approvals,
  partner certification, training rubric, research
  kill/continue/ship decisions
- `crates/rm-core/src/trust_metrics.rs` — metric-definition
  rules, task-success rates, benchmark statistics + claim
  verification, showcase honesty, k-anonymous rollups,
  migration fidelity reports
- `docs/mega/trust-{licensing-entitlement,privacy-retention,
  release-compatibility,support-incident-governance}.md`

Legend: **M** = model + tests in this slice; **P** =
partial (model only, producer/enforcement elsewhere).
Cell = workstream base + dimension − 1
(`analysis/plan-3/00-dimensions.md`).

## Cells claimed

| Workstream | Cells | Evidence |
| --- | --- | --- |
| H02 Supply chain (9051) | D02=RM-9052 M, D09=RM-9059 M, D20=RM-9070 P, D21=RM-9071 M | `trust_audit` attestation/custody/evidence schemas + validation; D20 = ADR supersession/versioned evidence kinds, migration of old bundles is fix-phase |
| H03 Release eng. (9101) | D02=RM-9102 M, D09=RM-9109 M, D10=RM-9110 P, D21=RM-9121 M | `trust_release` semver/channel/checklist/rollback; D10 = named blocker strings, stable codes are fix-phase taxonomy work |
| H08 Partner integrations (9351) | D01=RM-9351 M, D02=RM-9352 M, D09=RM-9359 M, D10=RM-9360 P, D20=RM-9370 M, D21=RM-9371 M, D41=RM-9391 M, D45=RM-9395 M, D47=RM-9397 P, D50=RM-9400 P | `trust_governance::PartnerContract` required capabilities + certification thresholds + contract-major compatibility; no partner exists yet, so D47/D50 are model-only |
| H09 Community/gov. (9401) | D02=RM-9402 M, D04=RM-9404 P, D09=RM-9409 M, D10=RM-9410 P, D15=RM-9415 M, D21=RM-9421 M, D38=RM-9438 M | proposal state machine, quorum/recusal tally, code-owner approval check (author cannot self-approve); D04 = typed model, session/MCP wiring fix-phase |
| H10 Support/ops (9451) | D02=RM-9452 M, D09=RM-9459 M, D10=RM-9460 P, D16=RM-9466 P, D21=RM-9471 M | `trust_support` severity/SLA-target/escalation/bundle manifest; D16 = named breach strings, emission fix-phase. SLA values are internal targets, **not a promise** |
| H11 Licensing/business (9501) | D01=RM-9501 M, D02=RM-9502 M, D09=RM-9509 M, D10=RM-9510 P, D14=RM-9514 M, D21=RM-9521 M, D37=RM-9537 P, D38=RM-9538 M, D43=RM-9543 M | `trust_license`: core-never-gated invariant, offline entitlement + grace, seats; D37 = seat/tier model only, **no payment/hosting exists or is claimed** |
| H12 Benchmark/showcase (9551) | D02=RM-9552 M, D09=RM-9559 M, D10=RM-9560 P, D16=RM-9566 M, D21=RM-9571 M | `trust_metrics` stats + claim verification (mixed env / few runs / noisy ⇒ Unverified) + superlative-evidence check; no new benchmark numbers |
| H13 Compatibility (9601) | D02=RM-9602 M, D09=RM-9609 M, D21=RM-9621 M | generated matrix defaults `Unknown`, breaking-surface extraction; populated per-release data is fix-phase |
| H14 Migration (9651) | D02=RM-9652 M, D09=RM-9659 M, D18=RM-9668 P, D21=RM-9671 M, D49=RM-9699 P | `MigrationReport`: unnamed losses and irreversibility are problems; actual Three.js migration tooling is other slices |
| H15 Training/cert. (9701) | D02=RM-9702 M, D09=RM-9709 M, D21=RM-9721 M | rubric grading: ≥70% and ≥half on every required item; local rubric result, **no certification authority claimed** |
| H17 Data privacy (9801) | D01=RM-9801 M, D02=RM-9802 M, D09=RM-9809 M, D10=RM-9810 P, D15=RM-9815 P, D18=RM-9818 P, D21=RM-9821 M, D47=RM-9847 P | `trust_privacy` consent/retention/disposition/minimization/PIA; D15/D18 = export/delete *planning*, execution wiring fix-phase; content categories never leave device regardless of consent |
| H18 Incident response (9851) | D02=RM-9852 M, D04=RM-9854 P, D09=RM-9859 M, D10=RM-9860 P, D16=RM-9866 P, D21=RM-9871 M, D50=RM-9900 P | incident state machine, comms cadence, postmortem completeness (root cause + ordered timeline + owned actions); drills are human/process work, blocked here |
| H19 Adoption metrics (9901) | D01=RM-9901 M, D02=RM-9902 M, D09=RM-9909 M, D16=RM-9916 P, D21=RM-9921 M, D36=RM-9936 M, D44=RM-9944 M | task-success-not-vanity metric rules, sample-adequacy, k-anonymous rollup suppression |
| H20 Long-horizon research (9951) | D01=RM-9951 M, D02=RM-9952 M, D09=RM-9959 M, D21=RM-9971 M, D37=RM-9987 M, D47=RM-9997 M, D50=RM-10000 P | bounded experiments: hypothesis + metric + budget + exit criteria required; target ⇒ Ship, budget spent ⇒ Kill |

Total claimed here: 84 cells (M/P model evidence only,
zero closed). Remaining domain-H cells stay with their
batch-1 owners or are unclaimed (docs/templates/training
content, marketplace operations, real partner/community/
support operations, measured benchmarks, incident drills).

## Honest blocked / not-done list

1. **No wiring**: modules are not declared in `lib.rs`
   (disjoint-files rule); nothing enforces these policies
   at runtime and tests have not run in CI.
2. **No payment, hosting or activation**: entitlement is
   offline plain data; any commercial offering needs a
   maintainer business decision first (product-licensing
   boundary). Nothing here spends money or phones home.
3. **No legal clearance**: license classification is a
   conservative engineering aid; unknown/proprietary block
   by design. SPDX `WITH` exceptions are rejected, not
   parsed.
4. **No measured evidence**: benchmark/adoption/migration
   models consume supplied numbers; producing trustworthy
   numbers is CI/hardware/human work.
5. **No operations**: support SLA targets, incident
   cadence and governance quorum are models; staffing,
   drills, moderation and partner relationships are human
   work outside this slice.
6. **Digest checks are shape-only**: attestation/evidence
   validation checks sha256-hex form and completeness, not
   bytes on disk; real verification is fix-phase/CI.
