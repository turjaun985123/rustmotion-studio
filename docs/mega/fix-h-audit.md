# Domain H fix-phase audit — Trust/Ecosystem RM-9001..10000

Branch `fix/domain-h` (from `origin/main` ce7f0ad, counted
3,761/10,000), merging `origin/mega/w-h` (805dada, 1,000
written H cells + Plan 2 WS18/19/20 all 150 written).
Final domain. `PROGRAM_STATUS.md` is NOT edited here; the
coordinator promotes after CI green. No release is tagged:
v0.2.0 remains the user's decision.

Wiring: `write_h_*` declared in rm-core (access/business/
catalog/docs/ecosystem/release/security/support) and
rm-plugin (marketplace/sdk). `crates/rm-cli/src/
domain_h_registry.rs` enforces the partition and executes
the counted artifacts in CI; `host check` runs the same
audit against the real repo tree (partition, gated
documents, threat register/boundaries as data, SBOM
generated from the real `Cargo.lock` via
`write_h_security::generate_sbom`/`audit_sbom` — registry
crates must carry checksums, workspace crates are labelled
`workspace-path`, nothing invented). That SBOM execution
is evidence, not a counted instance or item: RM-1870 also
requires dependency *scanning* against an advisory source,
which does not exist here.

## Partition / overlaps resolved

- Prior counted for H before the fix phase: 84 cells
  (Phase B trust slice, exactly the claimed list in
  `docs/mega/trust-cells.md`; product/proof/security/
  plugin maps counted zero in Phase B). D01 was
  prior-counted for H08/H11/H17/H19/H20; no D26/D34 cell
  was prior-counted.
- w-h wrote all 1,000 cells including the prior 84.
  Candidates = 1,000 − 84 = 916. Exact partition:
  84 + 916 = 1,000 distinct cells, asserted by
  `domain_h_registry::audit_domain_h`.
- The h-gh bind4 H slice (RM-9014/9021 H01 D14/D21,
  RM-9264/9271 H06 D14/D21; capability-gated executor
  selection refusal) sits inside the candidates. Per
  Phase F/G precedent its live adoption counts as
  execution instances, already counted in Domain G —
  zero H cells, no double count.
- Plan 2 WS18/19/20 whole items are separate from the
  1,000. Phase G counted 13 (RM-1857/1858/1869/1885/
  1895 WS18, RM-1902/1903/1950 WS19, RM-1956/1975/1984/
  1985/1987 WS20); never recounted.

## Counting rule (Phase G / Domain A–G precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. External dimensions
count zero unless the real surface executes: D30 web
proof, D32 distributed transport, D36 telemetry
transport/consent, D42 DCC execution, D47 release
pipeline (signing/tag — blocked, user's decision), D50
named owner. D12 only with measured provenance-labelled
samples; D23 image verdicts are human; D27 only with a
user-runnable tutorial.

Decisive audit findings, verified against the code: the
ten `write_h_*` modules are domain-specific pure logic
(threat register, SBOM generation/audit, release gate,
docs/template checks, partner/moderation/migration
models, support/incident lifecycles, license/benchmark/
metric rules, exercise/a11y/privacy checks, SDK catalog,
marketplace listing/revocation/telemetry-allowlist) —
not byte-identical template engines. But they decide
over caller-supplied facts: nothing signs, hosts, pays,
moderates, staffs, benchmarks, drills, or talks to a
marketplace/partner/telemetry service, and their own
docs name those externals. Model correctness alone does
not close a dimension cell under fix-phase precedent
(Phase B already counted the trust model dims D02/D09/
D21 etc.; the remaining model dims are the same shape).
No invented command/panel/builtin surface is claimed by
w-h, so there is no invented-surface tranche to zero —
the zeroed cells are model/gate/contract/policy cells
whose proof needs a surface, measurement, hosting,
spending, or a named human.

What counts: D01 authored scope (distinct outcome per
workstream in `write_h_catalog`, completed with distinct
non-goal/target-user in the registry, executed in CI;
Phase E/G precedent), D34 authored low-resource plans
(distinct named loss + scale/memory plan per workstream,
authored in this fix phase and disclosed as such;
Domain C/D/G precedent; not yet enforced in runtime
selection), and D26 documentation where a real
per-workstream document exists on disk and is gated in
CI (existence, ≥20 lines, subject keyword). H02 supply
chain, H07 marketplace and H08 partner integrations
have only cell-map documents — D26 zero there.

## Per-dimension audited table

Candidates = 916 (w-h written 1,000 minus prior 84).

| Dimension | Candidates | Newly countable | Reason where downgraded |
| --- | ---: | ---: | --- |
| D01 Outcome/scope | 15 | 15 | Distinct authored outcome/non-goal/user; 5 prior-counted. Counted. |
| D02 Domain model | 6 | 0 | Remaining schemas are caller-fact models; Phase B counted the trust tranche — zero. |
| D03 Identity | 20 | 0 | Id/checksum models; no host adopts H ids — zero. |
| D04 Command/session | 18 | 0 | No H command registered in session registry — zero. |
| D05 RMScript | 20 | 0 | No shipped builtin executes H logic — zero. |
| D06 Editor surface | 20 | 0 | Contract only; nothing mounted — zero. |
| D07 Agent/MCP | 20 | 0 | No H MCP tool registered — zero. |
| D08 Import/export | 20 | 0 | Format/loss models; no file round-trip per WS — zero. |
| D09 Validation | 6 | 0 | Preflight over caller facts — zero. |
| D10 Errors | 12 | 0 | Taxonomy/blocker strings, no stable-code surface — zero. |
| D11 Determinism | 20 | 0 | Canonical-order models; no produced artifact judged — zero. |
| D12 Performance | 20 | 0 | No measured samples; hardware legs are the user's — zero. |
| D13 Memory budget | 20 | 0 | Bounded-cache models not enforced live — zero. |
| D14 Security | 19 | 0 | Capability models not enforced (bind4 refusal counted as G instances) — zero. |
| D15 Provenance | 18 | 0 | Claim-shape validation; no signed provenance produced — zero. |
| D16 Observability | 16 | 0 | Snapshot/count models; no live emission — zero. |
| D17 A11y/i18n | 20 | 0 | Audit checklists; no mounted surface/screen-reader verdict — zero. |
| D18 Undo/recovery | 18 | 0 | Lifecycle/rollback models; no executed recovery — zero. |
| D19 Collaboration | 20 | 0 | Governance/moderation models; no transport or community — zero. |
| D20 Migration | 18 | 0 | Migration-plan models; no pilot conversion executed — zero. |
| D21 Unit tests | 6 | 0 | Remaining WS test cells are module tests over models; Phase B counted 14 — zero. |
| D22 Integration tests | 20 | 0 | No real cross-surface path per WS — zero. |
| D23 Golden fixtures | 20 | 0 | No produced goldens; image verdict human — zero. |
| D24 Fuzz/property | 20 | 0 | Checklists/models; no fuzz run against real parsers — zero. |
| D25 CI gate | 20 | 0 | Generic gate models; shared CI counted elsewhere — zero. |
| D26 Documentation | 20 | 17 | Real gated docs x17; H02/H07/H08 cell-maps only — zero there. |
| D27 Tutorial | 20 | 0 | Tutorial checks/docs; no user-runnable walkthrough proof — zero. |
| D28 Template/preset | 20 | 0 | Gallery validation model; templates counted under WS20 items — zero. |
| D29 CLI | 20 | 0 | No H CLI verb executes these models — zero. |
| D30 Web surface | 20 | 0 | Blocked-external: no browser proof — zero. |
| D31 Native runtime | 20 | 0 | Host notes; real-display verdict is the user's — zero. |
| D32 Distributed worker | 20 | 0 | Boundary models; no remote transport/TLS/auth proof — zero. |
| D33 Cache/streaming | 20 | 0 | Index/cache models; no real cache behaviour observed — zero. |
| D34 Low-resource | 20 | 20 | Distinct authored named loss + scale/memory plan x20, executed in registry. Counted. |
| D35 Quality tiers | 20 | 0 | No distinct authored per-WS tier plans with judged output — zero (F/G precedent). |
| D36 Telemetry | 19 | 0 | Allowlist/consent models, transport blocked-external — zero. |
| D37 Cost controls | 18 | 0 | Seat/cap models; no real spend enforced — zero. |
| D38 Approval gates | 18 | 0 | Quorum/approval models not consulted in a real H path — zero. |
| D39 Backup/recovery | 20 | 0 | Snapshot/rollback models; no executed restore — zero. |
| D40 Concurrency | 20 | 0 | Lifecycle models; no concurrent execution per WS — zero. |
| D41 Plugin boundary | 19 | 0 | Extension catalog model; no plugin hosted by H logic — zero. |
| D42 Interop/DCC | 20 | 0 | Blocked-external: no DCC execution — zero. |
| D43 Asset pipeline | 19 | 0 | Attribution/gallery models; no pipeline executed — zero. |
| D44 Data privacy | 19 | 0 | Consent/retention models not enforced in a live export path — zero. |
| D45 API compatibility | 19 | 0 | Compat classification over unshipped H API — zero. |
| D46 Deprecation | 20 | 0 | Policy models; no real deprecated H surface — zero. |
| D47 Release gate | 17 | 0 | Blocked-external: signing/tag is the user's decision — zero. |
| D48 Acceptance demo | 20 | 0 | Checklists; no executed demo per WS — zero. |
| D49 Proof artifact | 19 | 0 | Evidence-bundle models; no signed/archived bundle — zero. |
| D50 Ownership/runbook | 17 | 0 | Blocked-human: runbooks written, no named person — zero. |
| **Total** | **916** | **52** | 52 counted + 864 zeroed = 916 |

## Newly countable: 52 H cells + 3 WS18 items

H cells (52): D01 RM-9001, RM-9051, RM-9101, RM-9151,
RM-9201, RM-9251, RM-9301, RM-9401, RM-9451, RM-9551,
RM-9601, RM-9651, RM-9701, RM-9751, RM-9851 (15); D26
RM-9026, RM-9126, RM-9176, RM-9226, RM-9276, RM-9426,
RM-9476, RM-9526, RM-9576, RM-9626, RM-9676, RM-9726,
RM-9776, RM-9826, RM-9876, RM-9926, RM-9976 (17); D34
RM-9034, RM-9084, RM-9134, RM-9184, RM-9234, RM-9284,
RM-9334, RM-9384, RM-9434, RM-9484, RM-9534, RM-9584,
RM-9634, RM-9684, RM-9734, RM-9784, RM-9834, RM-9884,
RM-9934, RM-9984 (20).

WS18 whole items (3 of 137 not prior-counted; separate
from the 1,000), each an owed document w-h delivered and
this registry gates in CI:

- RM-1873 threat model — counted: `w-h-threat-model.md`
  covers project files, scripts, assets, fonts, plugins,
  browsers, workers and MCP, backed by the validated
  threat register as data. Limit: page lives in
  docs/mega, not a published security guide.
- RM-1888 incident/advisory procedures — counted:
  `w-h-disclosure-runbook.md` states disclosure stages,
  incident lifecycle, postmortem and rollback rules.
  Limit: procedures written; no staffing, drill run, or
  advisory ever issued.
- RM-1894 security boundaries documented — counted:
  boundary table with trusted/untrusted/enforcement and
  explicit "not assumed" column, backed by validated
  boundary data. Limit: same docs/mega placement.
- RM-1870 SBOM/scanning — NOT counted: SBOM generation
  from the real lockfile executes in CI, but dependency
  scanning needs an advisory source that does not exist.
- Remaining WS18/19/20 items: partial/model/blocked per
  `g-gh-evidence.md` + w-h classification (signing
  RM-1871, TLS RM-1879, marketplace hosting RM-1907,
  DCC/Three.js/web examples RM-1914/1936/1937/1938,
  acceptance plugin RM-1946, installer/container/package
  RM-1954/1976/1977, signed updates RM-1978, forums
  RM-1982, doctor command RM-1980 not shipped, …) — zero.

If promoted: 3,761 + 52 + 3 = 3,816/10,000.
Domain H then stands at 84 + 52 = 136/1,000 cells.

## Counted zero: 864 H cells

External/blocked D30/D32/D36/D42/D47/D48/D50 (20+20+19+
20+17+20+17 = 133); surface-absent D04/D05/D06/D07/D29/
D41 (18+20+20+20+20+19 = 117); model/gate cells over
caller facts D02/D03/D08/D09/D10/D11/D13/D14/D15/D16/
D17/D18/D19/D20/D21/D22/D23/D24/D25/D28/D31/D33/D35/
D37/D38/D39/D40/D43/D44/D45/D46/D49 (6+20+20+6+12+20+
20+19+18+16+20+18+20+18+6+20+20+20+20+20+20+20+20+
18+18+20+20+19+19+19+20+19 = 571); D12 x20 (no
measured samples); D26 x3 (H02/H07/H08 no substantive
guide); D27 x20 (no user-runnable proof). Tranches are
disjoint by dimension: 133 + 117 + 571 + 20 + 3 + 20 =
864, and 864 + 52 = 916 candidates. Exact zeroed RM ids
are the candidate set minus the 52 counted above.

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 x17 named owners + drilled
  runbooks; D12 measured samples (Vega 7 PC); D23 image
  goldens; D31 real-display/a11y/RTL verdicts; partner
  certification, migration pilots, training delivery,
  moderation/support staffing, research execution.
- Blocked-external: D30 x20 browser proof; D32 x20
  remote transport with TLS/auth; D36 x19 telemetry
  transport + consent UI; D42 x20 DCC execution; D47
  x17 signing keys + tagged release (v0.2.0 is the
  user's decision, not taken here); D48 x20 executed
  acceptance demos; marketplace hosting/payments;
  update hosting; forum operations.
- Partial, adopt-then-recount: write_h gates fed by real
  producers and enforced in live paths (release gate in
  CI, docs inventory from the tree, doctor checks from
  host probes, conformance from the plugin host,
  telemetry from opt-in events, SBOM + advisory scanning
  for RM-1870); H02/H07/H08 substantive guides for D26;
  D35 distinct authored tier plans with judged output;
  D27 user-runnable tutorials; threat-model/runbook
  promotion into root SECURITY.md / support docs.
- Limits on counted cells, stated plainly: D01 is
  authored scope prose validated in code, not product
  sign-off; D34 plans are authored in this fix phase,
  not enforced in runtime selection, and name losses,
  not measured low-resource behaviour; D26 documents for
  several workstreams live in docs/mega as policy/guide
  pages, not a published versioned docs site. No counted
  cell claims signing, hosting, marketplace operation,
  measured performance, or visual quality; real-device
  verdicts remain the user's.

## Final program summary (all domains A–H audited)

Counted after Domain H promotion: 3,816/10,000.
Remaining 6,184 = zeroed candidates across domains
(template/invented/generic models needing real-subject
replacement, surface wiring to real session/RMScript/
MCP/editor/CLI/web hosts, enforcement in live paths)
plus blocked tranches no code alone closes: named D50
owners and drilled runbooks, external transports and
services (telemetry, marketplace, DCC, signing/tagged
release, hosting/payments), and real-device proof on
the user's hardware (Vega 7 GPU, real display, browser,
a11y/RTL). The written code for every cell exists and
is wired and CI-tested; promotion from here is
adoption, measurement, and human/external decisions —
not more model writing.
