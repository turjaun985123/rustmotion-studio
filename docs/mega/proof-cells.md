# Mega write-all — Verification/proof pack (batch 3)

Phase A (write-all first, fix later). Branch `mega/proof`
off `mega-write-all` (1b4d318). Scope: Plan 3 dimensions
**D21–D25** (unit / integration / golden / fuzz-property /
CI gate) and **D47–D50** (release gate / acceptance demo /
proof artifact / ownership-runbook) across all domains
A–H (160 workstreams, 1,440 cells).

**Status: new self-contained modules with `#[cfg(test)]`
tests plus spec/runbook docs; nothing is wired into
`lib.rs`, the session, CLI, editor or CI yet, no test has
run, and no cell is claimed closed.** Integration, CI
proof and ledger counting belong to the fix phase.
Dependencies: existing `serde` + std only. No local builds
per workspace law; GitHub Actions is the only judge.

## Complement rule (no double-claiming)

Batch 1/2 slices already claimed slices of these
dimensions inside their domains (examples: agent D21/D24
in A04/A05/A13 with D22/D23/D25/D47–D50 explicitly not
attempted; editor D22–D25 pending merge; perf C19/F19
D21/D25/D49, F20 D49; pipeline G13 D50, G20 D47–D50;
plugin H06/H07 D23/D24/D47/D49/D50 partial; product H03
D47/D50 docs; security H01/H02 D24/D47/D49; trust H02/H03/
H08/H17/H18/H20 D21/D47/D50 models). `verify_fuzz` owns
seeded corpus generation/mutation; `trust_release` owns
semver/channel/checklist; `trust_audit` owns attestation/
custody; `trust_support` owns severity/SLA/incident.

This pack claims only the **cross-domain judging
machinery and specs** those slices said were missing:
one golden judge, one corpus-governance/promotion rule,
one CI-gate rule set, one claim-evidence manifest, one
acceptance/release aggregator, one ownership/coverage
accounting — reusable by every workstream instead of
re-derived 160 times.

## Files

| File | Contents |
| --- | --- |
| `crates/rm-core/src/proof_golden.rs` | Frame-stats golden judge (mirrors live `tests/golden/stats.json` + CI Python rule), audio/text goldens, golden-set validation, update discipline (inspection + reason + same commit + second reviewer on large jumps) |
| `crates/rm-core/src/proof_fuzz.rs` | Corpus admission (dedup/novelty/caps), crash triage, ddmin minimization schedule, regression promotion rule, property-invariant registration, shrink candidates, declared-shape resource caps |
| `crates/rm-core/src/proof_ci.rs` | Merge-gate evaluation (skipped/missing required step blocks, flaky named), path→required-suites table, suite coverage, retry policy, quarantine expiry, deterministic sharding, time budget, artifact discipline |
| `crates/rm-core/src/proof_manifest.rs` | Claim kinds + required evidence, manifest judging (freshness vs claimed commit, sha256 shape, location hygiene), canonical form + fingerprint, quantitative-claim guard |
| `crates/rm-core/src/proof_acceptance.rs` | Acceptance criteria/results judging (evidence-required pass, AwaitingVerdict middle state), environment honesty (hardware criteria undecidable on llvmpipe/headless), cross-domain release gate with non-waivable CI/golden, rollback readiness |
| `crates/rm-core/src/proof_runbook.rs` | Nine-dimension evidence states (Missing/ModelOnly/WiredUnverified/Proven), per-workstream remaining, coverage summary, ownership registry judging, runbook completeness + drill freshness, test inventory, A01–H20 id generation |
| `crates/rm-core/src/proof_tests.rs` | Test-spec design rules (intent, determinism, real-path integration), workstream pyramid judging, flakiness classification (flaky vs broken), error-code test coverage, determinism judging, negative-coverage rule |
| `docs/mega/proof-golden-fixtures.md` | Golden fixture specs per domain, tolerances, update procedure |
| `docs/mega/proof-fuzz-property.md` | Fuzz targets, corpus layout, property invariants per domain, promotion flow |
| `docs/mega/proof-ci-gates.md` | CI gate design against live `ci.yml`, Phase B wiring steps |
| `docs/mega/proof-acceptance-release.md` | Acceptance scripts per domain A–H, release-gate and rollback procedure |
| `docs/mega/proof-runbooks.md` | Ownership/runbook template, per-domain runbook seeds, drill cadence |

## Cells addressed (honest)

Legend: **P** = partial: cross-domain model + tests +
spec in this pack; per-workstream fixture/scenario/
producer instantiation and CI proof remain. **No cell is
M or closed**: a generic judge is not a workstream's
golden fixture, acceptance demo, or named owner.

| Dimension | Domains | State | Evidence in this pack | Remaining per workstream |
| --- | --- | --- | --- | --- |
| D21 unit tests | A–H | P | `proof_tests` spec/pyramid rules; every proof module carries its own unit tests | Register each workstream's tests; run in CI after wiring |
| D22 integration tests | A–H | P | `proof_tests` real-path rule, `proof_ci` suite kinds/path table | Real session/renderer/editor/runtime test per workstream |
| D23 golden fixtures | A–H | P | `proof_golden` judges + `proof-golden-fixtures.md` specs | Committed golden stats/hashes per workstream; producer wiring |
| D24 fuzz/property | A–H | P | `proof_fuzz` governance + `proof-fuzz-property.md` targets/invariants | Runner execution (cargo-fuzz/property harness) in CI; corpus on disk |
| D25 CI gate | A–H | P | `proof_ci` gate rules + `proof-ci-gates.md` design vs live workflow | Workflow wiring in Phase B; gate must block a real regression |
| D47 release gate | A–H | P | `proof_acceptance::judge_release_gate` + release procedure doc | Per-release domain inputs from real CI/acceptance state |
| D48 acceptance demo | A–H | P | `proof_acceptance` judging + per-domain acceptance scripts | Run each scenario; human-eyeball + real-hardware verdicts |
| D49 proof artifact | A–H | P | `proof_manifest` claim-evidence model | Manifests produced per wave/release at named commits, artifacts uploaded |
| D50 ownership/runbook | A–H | P | `proof_runbook` registry/completeness + runbook seeds | Named owners (human decision), drilled runbooks |

That is 72 domain×dimension rows at P. The 1,440
individual workstream cells stay with their domain
slices; this pack gives them the shared machinery and
the accounting (`proof_runbook::coverage_summary`) to
report ModelOnly vs Proven without inflation.

## Honest blocked / not-done list

1. **No wiring**: modules are not declared in `lib.rs`
   (disjoint-files rule); tests have not run anywhere.
   First Phase B step is declaring the seven modules and
   fixing whatever CI reports.
2. **No new fixtures, corpora, or scenarios executed**:
   golden specs, fuzz targets and acceptance scripts are
   written, not run. Existing live proof (golden stats
   check, MCP conformance, wave artifacts) is unchanged.
3. **No owners named**: D50 registry judging reports
   unnamed owners as gaps; naming them is a maintainer
   decision this pack does not invent.
4. **No hardware verdicts**: acceptance criteria needing
   the user's Vega 7 PC / real display / real device are
   `UndecidableHere` from CI by construction.
5. **Digest checks are shape-only** in `proof_manifest`;
   fingerprints are FNV identity for reports, not
   signatures. Real hashing/signing is producer/CI work.
6. **CI workflow untouched**: `proof-ci-gates.md` is the
   design; editing `.github/workflows/ci.yml` is Phase B
   (and re-proves the whole gate per `proof_ci` path
   rules).
