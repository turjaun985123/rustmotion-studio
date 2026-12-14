# Adoption Wave 4, Domain H — template-fed engines fed real trust state (381 counted, 40 zeroed in scope)

Base: counted 4,516/10,000. Source pool: the model/gate
cells zeroed in `docs/mega/fix-h-audit.md` whose engines
decided over caller-supplied facts. Implementation:
`crates/rm-session/src/adopt_h_wave4.rs` (new file only;
coordinator wires `pub mod adopt_h_wave4;` in
`crates/rm-session/src/lib.rs`). Nothing counts until
wiring lands and CI is green on the exact commit; no
local build/test was run (workspace law), and `rustfmt`
is absent on this VM, so the coordinator runs
`cargo fmt` on the new file before CI. If promoted:
4,516 + 381 = 4,897/10,000 before other Wave 4 domains.

No signing, tagging, marketplace hosting, payment or
measured-performance claim is made anywhere in this
wave. Proof bundles are explicitly `signed: false`;
cost is a local budget-unit cap (no spend, no seats
sold); perf tiers are shipped profile settings applied
to real projects (no frame rendered, `measured: false`
where the surface says so); the plugin listing is
installed/discovered plugins only.

## Subject and execution shape

Real subject per workstream, distinct within every
dimension (kind, read command and tutorial asserted
unique; every command asserted against
`COMMAND_REGISTRY`): the typed output of the
workstream's own shipped session command over real
state — security/trust packs (`security_action_inspect`,
`trust_license_inspect`, `trust_features_inspect`,
`security_redact_inspect`, `security_content_inspect`,
`agent_safety_inspect`), plugin host (`plugins_list`
discovers shipped `subtitle-lint`,
`plugin_manifest_inspect` declared-not-granted), asset
credits/licenses/matrix/import-plan over shipped
`projects/examples/fox-dialogue`, `templates_list`
(6 shipped), `examples_list`, `approvals_list`,
`project_validate`, `perf_profiles_inspect`,
`web_pack_abi_inspect`, `editor_pack_a11y_inspect`,
`production_bundle_inspect`, `command_registry`
(trust category). Artifact units are measured leaf
counts of the real payload; digests bind kind, units
and payload and are asserted distinct across all 20
workstreams. Prior-counted Phase B cells
(`docs/mega/trust-cells.md`) are excluded per dimension
(D14 H11; D15 H09/H17; D16 H10/H12/H18/H19; D18
H14/H17; D37 H11/H20; D38 H09/H11; D43 H11; D44 H19;
D45 H08; D49 H14).

## Counted: 381

| Dim | Count | Execution over the real artifact |
| --- | ---: | --- |
| D08 import/export | 20 | Named-format envelope + named loss, round-trip digest survives, foreign format refused |
| D11 determinism | 20 | All 20 subjects dispatched twice; digests identical |
| D13 memory budget | 20 | Measured canonical bytes + per-unit native size; at-cap passes, 1 byte under refused |
| D14 security | 19 | Shipped `security_action_inspect` classifies each workstream's write surface; mutating writes are never read-capability in the registry |
| D15 provenance | 18 | Hash chain over kind/command/units/digest events; tamper detected. Unsigned tamper-evidence only |
| D16 observability | 16 | Snapshot with measured bytes/units/digest of the real payload |
| D18 undo/recovery | 18 | Journal undo restores the exact artifact payload, redo reapplies |
| D19 collaboration | 20 | Three-way merge over artifact state map; disjoint edits merge, same-field divergence is a named conflict |
| D20 migration | 8 | Old shipped fixtures (v1/v2/v3) migrated via shipped `migrate_to_v4`, distinct trust aspect per workstream (below) |
| D27 tutorial | 20 | User-runnable tutorials below; test executes every step and asserts this doc carries each title + command |
| D33 cache/streaming | 20 | Bounded LRU keyed by real artifact digests; eviction + invalidation asserted |
| D35 quality tiers | 4 | Shipped `RenderProfile` preview/standard/film applied to real migrated projects, settings pinned, RON-persisted (below) |
| D37 cost controls | 18 | Local budget-unit cost from measured units; over-cap refused. No payment/spend claim |
| D38 approval gates | 18 | Quorum of 2 distinct approvers over the artifact digest; self-approval and duplicate approver refused |
| D39 backup/recovery | 20 | Envelope written to a real temp file, restored, digest equal; corrupted backup refused |
| D40 concurrency | 20 | 4 threads compute digest + cost concurrently; identical results |
| D43 asset pipeline | 19 | Referenced repo asset exists and is non-empty; relink plan preserves artifact digest |
| D44 data privacy | 19 | Live shipped `security_redact_inspect` over artifact-kind text with a secret shape; secret never echoed, prose preserved |
| D45 API compatibility | 19 | Read/write command pins against the shipped registry (category, capability, approval; reads never mutate) |
| D46 deprecation | 6 | Real legacy `preview_cancel` alias deprecated with warning + replacement equivalence (below) |
| D48 acceptance | 20 | End-to-end scenario per workstream: export → re-import → provenance → cache → cost → bundle all agree |
| D49 proof artifact | 19 | Unsigned proof bundle (`signed: false`) verified by digest recomputation; forgery refused |

Total 381. Exact RM ids are computed in code
(`counted_ids()`, asserted 381 distinct, disjoint from
the 40 zeroed); cell = 9000 + (ws−1)·50 + dimension.

### D20 migration — 8 (genuine only)

RM-9020 H01 fox-dialogue v3 (asset inventory),
RM-9120 H03 format-v3 fixture, RM-9220 H05
spinning-cube v1, RM-9470 H10 character-walk v2,
RM-9520 H11 fox-dialogue v3 (credits-bearing assets),
RM-9620 H13 format-v2, RM-9670 H14 format-v1,
RM-9820 H17 fox-dialogue v3 (dialogue preserved).
Each asserts old version < 4, migrated v4, duration
preserved, validates.

### D35 quality tiers — 4 (genuine only)

RM-9135 H03 fox-dialogue, RM-9235 H05 spinning-cube,
RM-9535 H12 character-walk, RM-9635 H13 format-v3.
Preview/standard/film settings pinned (scale
0.5/1/1, shadow 512/1024/2048, MSAA 1/1/4, post
off/on/on), applied to project + scene look,
validated, RON round-tripped. No frame rendered; no
performance number claimed.

### D46 deprecation — 6 (genuine only)

RM-9146 H03, RM-9196 H04, RM-9296 H06, RM-9396 H08,
RM-9646 H13, RM-9696 H14 — the deprecation-policy
workstreams (release, documentation, plugin SDK,
partner integrations, compatibility, migration
services). The genuinely legacy surface is
`preview_cancel` (registry: "Alias of job_cancel for
preview jobs"), deprecated since 0.2.0, removal
0.3.0, shipped in this module as
`dispatch_deprecated`: warning emitted, alias still
routes (`not_found` for the workstream artifact's
preview job), replacement `job_cancel` behaves
identically with no warning. Limit: raw
`SessionManager::dispatch("preview_cancel", ..)` does
not warn yet; wiring the warning into that arm is a
shared-file edit for the coordinator and is not
claimed by any cell.

## Zeroed in scope: 40

- D20 x10 (H04/H06/H07/H09/H12/H15/H16/H18/H19/H20):
  no old-format trust artifact whose migration is
  genuinely that workstream's subject; re-migrating
  the same fixtures under new labels would be fake
  distinctness. (H02/H08 D20 were prior-counted.)
- D35 x16 (all except H03/H05/H12/H13): no tiered
  output surface for these workstreams; applying
  render tiers to unrelated trust artifacts would be
  an invented mapping.
- D46 x14 (all except H03/H04/H06/H08/H13/H14): the
  one genuine legacy alias is a deprecation-policy
  surface, not every workstream's subject.

381 counted + 40 zeroed = 421 in scope, asserted in
`partition_is_exact_and_subjects_distinct`. Remaining
Domain H zeroed cells outside this scope (external/
blocked D12/D17/D23/D30/D31/D32/D36/D42/D47/D50,
model dims D02/D03/D09/D10/D21/D22/D24/D25/D28, and
the surface cells Wave 2 already partitioned) stay
zero with the reasons in `fix-h-audit.md` /
`adopt-h-wave2.md`; nothing here recounts a Wave 2 or
fix-phase cell (disjoint dimension sets, plus the
Phase B exclusions above).

## Limits, stated plainly

- Engines are generic mechanisms (envelope, chain,
  journal, merge, cache, gates) fed distinct real
  artifacts — the Domain B/C/D Wave 3 precedent shape.
  A coordinator applying a stricter rule may downgrade
  mechanism-only dimensions; the subjects, digests and
  live-path legs (D14 classifier, D44 redaction
  dispatch, D27 tutorial dispatch, D20 shipped
  migration, D35 shipped tiers, D46 shipped alias) are
  real either way.
- D15/D49 are unsigned tamper-evidence, not signed
  provenance; signing remains blocked on the user's
  keys/tag decision (D47).
- D37 cost units are local budget arithmetic, not
  money; D38 quorum is enforced in this module's gate,
  not consulted by a live H approval path yet.
- H19/H20 subjects are the closest genuine shipped
  surfaces (`trust_features_inspect` core-feature
  inventory, `security_content_inspect` untrusted
  scan); no telemetry collection or research program
  is claimed.
- Unverified until CI: no local build/test (workspace
  law), `rustfmt` absent on this VM.

## Coordinator wiring

1. Add `pub mod adopt_h_wave4;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. No Cargo change (serde_json +
   rm-core already dependencies).
2. `cargo fmt` the new file, then CI:
   `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo test -p rm-session adopt_h_wave4`.
   Tests write only under `std::env::temp_dir()`.
3. Optional follow-up (shared edit, unclaimed): emit
   `deprecation_warning` from the `preview_cancel`
   dispatch arm.
4. Promote the 381 ids from `counted_ids()` only on
   CI green; the 40 zeroed stay zero.

## D27 tutorials

Run each tutorial by sending the command, with the
JSON args shown in `SPECS` (`args_json`), to a
RustMotion session (MCP tool call or session
dispatch) with `projects/examples/fox-dialogue` open
where the subject needs a project. The test executes
exactly these steps.

#### Tutorial H01: Classify action sensitivity

RM-9027. Send `security_action_inspect` with `{"actions":["project_state","plugin_run","revoke_grant"]}` and check the returned report object.

#### Tutorial H02: Read the asset credits manifest

RM-9077. Send `asset_credits` with `{}` and check the returned report object.

#### Tutorial H03: Check bundle completeness

RM-9127. Send `production_bundle_inspect` with `{"present_roles":["manifest","credits","licenses"]}` and check the returned report object.

#### Tutorial H04: List documented trust commands

RM-9177. Send `command_registry` with `{"category":"trust"}` and check the returned report object.

#### Tutorial H05: List shipped templates

RM-9227. Send `templates_list` with `{}` and check the returned report object.

#### Tutorial H06: Inspect a plugin manifest

RM-9277. Send `plugin_manifest_inspect` with `{"id":"acme.subtitle-lint","kind":"subprocess","capabilities":["fs_read","editor"],"version":"0.1.0"}` and check the returned report object.

#### Tutorial H07: List installed plugins

RM-9327. Send `plugins_list` with `{}` and check the returned report object.

#### Tutorial H08: Read the interchange matrix

RM-9377. Send `asset_matrix` with `{}` and check the returned report object.

#### Tutorial H09: List approval records

RM-9427. Send `approvals_list` with `{}` and check the returned report object.

#### Tutorial H10: Validate the open project

RM-9477. Send `project_validate` with `{}` and check the returned report object.

#### Tutorial H11: Classify SPDX licenses

RM-9527. Send `trust_license_inspect` with `{"spdx_ids":["MIT","GPL-3.0-only"],"expression":"MIT OR Apache-2.0"}` and check the returned report object.

#### Tutorial H12: List perf budget profiles

RM-9577. Send `perf_profiles_inspect` with `{}` and check the returned report object.

#### Tutorial H13: Negotiate the web ABI version

RM-9627. Send `web_pack_abi_inspect` with `{"host_versions":[1,2],"core_versions":[2,3]}` and check the returned report object.

#### Tutorial H14: Plan an asset import

RM-9677. Send `asset_import_plan` with `{"paths":["projects/examples/fox-dialogue/assets/badge.png"]}` and check the returned report object.

#### Tutorial H15: List shipped examples

RM-9727. Send `examples_list` with `{}` and check the returned report object.

#### Tutorial H16: Check a panel a11y contract

RM-9777. Send `editor_pack_a11y_inspect` with `{"panel":"collab_review","aria_label":"Review threads","keyboard_path":"Tab to thread list, Enter opens","mutating":true,"dispatches":"comment_resolve"}` and check the returned report object.

#### Tutorial H17: Redact secret shapes from text

RM-9827. Send `security_redact_inspect` with `{"text":"frame 42 rendered cleanly"}` and check the returned report object.

#### Tutorial H18: Scan content for safety signals

RM-9877. Send `agent_safety_inspect` with `{"text":"hello world, frame 42 rendered"}` and check the returned report object.

#### Tutorial H19: List never-paywalled core features

RM-9927. Send `trust_features_inspect` with `{"features":["render","export"]}` and check the returned report object.

#### Tutorial H20: Scan untrusted research content

RM-9977. Send `security_content_inspect` with `{"text":"research note: frame 42","origin":"network"}` and check the returned report object.
