# Domain E fix-phase audit — Editor/HCI RM-6001..7000

Branch `fix/domain-e` (from `origin/main` a34d6cf, counted
3,594/10,000), merging `origin/mega/w-e` (7d324d7, 640
written cells). The E slice of h-cdef SurfaceGate
(`editor/src/proofCdefEnforce.ts`, Rust mirror
`crates/rm-web/src/proof_cdef_enforce.rs`, merged and
declared in Domain C, left uncounted there) is audited
here: D13/D15/D20/D36/D44 x20 = 100 claimed cells.

Wiring: vitest's default glob auto-discovers
`editor/src/writeE*.test.ts` (no config change; `tsc
--noEmit` covers `src`). The one genuine adoption made
here is mounting `SurfaceGate` in the live `EfSurfacePanel`
(App Packs tab): every rendered E+F plan now passes through
the gate — D13 measured plan bytes admitted against the
per-workstream budget and stored in the bounded cache, D15
provenance chained over the actual plan, D20 evidence
migration executed, D44 allowlist export produced — with
enforced rows rendered per workstream and SSR-tested.
Telemetry opt-in stays off (no consent surface), so no D36
event exists. `editor/src/domainERegistry.ts` enforces the
partition below in CI. No panel, command, script, MCP or
CLI surface was invented for w-e; its modules stay
unmounted logic/infrastructure. `PROGRAM_STATUS.md` is NOT
edited here; the coordinator promotes after CI green.

## Partition / overlaps resolved

- w-e's "18 prior-counted dims" is mislabelled. Per the
  PROGRAM_STATUS Phase E/F/G tables, counted in full for E
  before the fix phase: D01/D26 (Phase E), D03/D09/D10/
  D11/D21 (Phase F), D06/D17/D30/D24/D34 (Phase G) = 12
  dims x20 = 240. D13/D15/D16/D20/D36/D44 were claimed in
  Phase G and counted **zero** there (generic models, not
  enforced on the real surface); h-cdef re-claimed five of
  them (not D16) as enforcement.
- Exact partition: prior-full 240 + h-cdef E 100 + D16
  x20 (claimed by neither slice; Phase G status snapshot
  mounted but zeroed, no new evidence here) + w-e written
  640 = 1,000 distinct cells. `domainERegistry` asserts
  this and that w-e's 18 = 12 prior-full + 5 h-cdef + D16.
- D02: Phase E counted 28/40 across E+F, excluding 12
  catalog-only schema names; the split was not recorded.
  Reconstructed from schema names that are real code
  symbols outside the evidence catalogs: E catalog-only =
  E04 TimelineView, E05 CurveChannel, E07 RigModel, E11
  CommandRegistry, E14 DockTree, E15 A11yAudit (6), F
  likewise 6, totalling the recorded 12. So 14 prior-
  counted D02 cells sit inside the w-e 640 and are never
  recounted. Candidate pool = 760 cells, of which 14
  already counted; newly countable is judged on the other
  746.

## Counting rule (Phase G / Domain A-D precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. External dimensions
count zero unless the real surface executes: no telemetry
transport/consent (D36), no worker dispatch (D32), no DCC
exchange (D42), no release pipeline (D47), no named owner
(D50). D27 zero without a user-runnable tutorial; D12 only
with measured, provenance-labelled samples; D34/D35 plans
count only if distinct and authored per workstream.

Decisive audit finding, verified against the code: w-e's
six modules are pure judges/plans fed one profile catalog
(`EDITOR_PROFILES`); no module imports any real editor
type (`pack*`, session state, `resolveSurface`). The
command names (`viewport_apply`, `timeline_apply`, …)
occur nowhere outside `writeE*` — none is in rm-session's
registry; the RMScript bindings (`editor.viewport`, …) are
not shipped builtins; MCP tools and the CLI verb are
derived name strings registered nowhere. This is the
w-b/w-c/w-d shape that counted zero. Even D35, countable
in Domains A/C/D, is here one template: identical scales
(0.5/0.75/1/1) for all 20 and a preview loss that merely
interpolates the workstream title — pinned by
`tierTemplateShapes() == 1` in CI. D02's descriptor/
validator over catalog field names does not make the six
catalog-only schema names real types.

What counts is the h-cdef slice after mounting, answering
the exact Phase G objection ("not enforced or executed on
the real surface") and h-cdef's own claim rule (count 0 if
never mounted): D13 admits the measured canonical bytes of
each workstream's actual resolved plan against its authored
budget and bounds them in cache (over-budget denied with no
side effect); D15 chains provenance over each actual plan
hash + catalog refs, tamper/reorder detected; D44 exports
only allowlisted keys with identity fields overwritten by
real plan values, scene text/paths stripped. All executed
in the mounted Packs panel and in CI tests for all 20 E
workstreams (F rows are enforced by the same mount but are
Domain F's to audit). D20 counts zero: the migrated v2
evidence record is constructed inside the gate from catalog
cell math — unlike Domains C/D, no real shipped format or
archived artifact is migrated. D36 counts zero: queue +
local sink interface, no transport, no consent UI, and the
mount deliberately keeps opt-in off.

## Per-dimension audited table

Candidates = w-e written (640) + h-cdef claimed (100) +
D16 (20) = 760, including 14 prior-counted D02 cells.

| Dimension | Source | Candidates | Newly countable | Reason where downgraded |
| --- | --- | ---: | ---: | --- |
| D02 Schema | w-e | 20 | 0 | 14 prior-counted (Phase E); 6 catalog-only names still not real types — descriptor over catalog fields, zero. |
| D04 Command/session | w-e | 20 | 0 | Invented `*_apply`/`*_inspect` names, none in session registry — invented-surface, zero. |
| D05 RMScript | w-e | 20 | 0 | `editor.*` binding strings, no shipped builtin executes — zero. |
| D07 Agent/MCP | w-e | 20 | 0 | Derived tool-schema strings, nothing registered/dispatched — zero. |
| D08 Import/export | w-e | 20 | 0 | Format names + loss report over catalog fields; no file round-trip — zero. |
| D12 Performance | w-e | 20 | 0 | Budget constants + judge; no measured samples fed (unmeasured = undecidable by its own design). Hardware legs are the user's. |
| D13 Memory budget | h-cdef | 20 | 20 | Mounted gate admits measured actual-plan bytes vs authored per-WS budget, bounded cache, denial side-effect-free; counted. |
| D14 Security/capability | w-e | 20 | 0 | Capability strings gating invented commands; not enforced in served surface — zero. |
| D15 Audit/provenance | h-cdef | 20 | 20 | Mounted gate chains provenance over each actual plan hash + refs; tamper/reorder detected in CI; counted. |
| D16 Observability | neither | 20 | 0 | Phase G snapshot mounted but zeroed as generic; no new evidence — zero. |
| D18 Undo/recovery | w-e | 20 | 0 | Journal replay over catalog records, not real edit journal — zero. |
| D19 Collaboration/diff | w-e | 20 | 0 | Diff/merge3 over catalog records; no transport — zero. |
| D20 Versioning/migration | h-cdef | 20 | 0 | v2 record constructed in-gate from cell math; no shipped/archived format migrated — zero (contrast C/D). |
| D22 Integration tests | w-e | 20 | 0 | Scenario spec over invented commands; no real session path executed — zero. |
| D23 Golden fixtures | w-e | 20 | 0 | Hash manifest over caller state; no produced goldens, image verdict human — zero. |
| D25 CI gate | w-e | 20 | 0 | Generic gate spec; the shared editor CI job is already the D21 evidence, no per-WS gate — partial, zero. |
| D27 Tutorial | w-e | 20 | 0 | Step runner over catalog steps; no user-runnable/click-tested artifact — zero. |
| D28 Template/preset | w-e | 20 | 0 | Preset name strings, none shipped/mounted — zero. |
| D29 CLI | w-e | 20 | 0 | Local argv parser over invented verb; shipped CLI never executes — zero. |
| D31 Native runtime | w-e | 20 | 0 | Host decision labels; real-display Tauri verdict is the user's — zero. |
| D32 Distributed worker | w-e | 20 | 0 | Chunk/lease plan in-process; no dispatch — blocked-external, zero. |
| D33 Cache/streaming | w-e | 20 | 0 | Generic cache plan over catalog keys; real cache is D13's gate, not this — zero. |
| D35 Quality tiers | w-e | 20 | 0 | One template (identical scales, title-interpolated loss), not distinct authored plans — zero, unlike A/C/D. |
| D36 Telemetry | h-cdef | 20 | 0 | Opt-in queue + local sink only; no transport/consent; mount keeps opt-in off — blocked-external, zero. |
| D37 Cost controls | w-e | 20 | 0 | Estimate vs authored cap; no real spend enforced — zero. |
| D38 Approval gates | w-e | 20 | 0 | Gate evaluation never consulted in a real command path — zero. |
| D39 Backup/recovery | w-e | 20 | 0 | Snapshot manifest over catalog records; no restore drill on real files — zero. |
| D40 Concurrency | w-e | 20 | 0 | Version vectors over catalog records; no concurrent execution — zero. |
| D41 Plugin boundary | w-e | 20 | 0 | Hook validation strings; no plugin hosted — zero. |
| D42 Interop/DCC | w-e | 20 | 0 | Mapping/loss strings; no DCC exchange executed — blocked-external, zero. |
| D43 Asset pipeline | w-e | 20 | 0 | Identity/relink plan over catalog records — zero. |
| D44 Data privacy | h-cdef | 20 | 20 | Mounted gate allowlist-redacts exports, identity overwritten with real plan values, content/paths stripped; counted. |
| D45 API compatibility | w-e | 20 | 0 | Compat classification over invented command specs — zero. |
| D46 Deprecation | w-e | 20 | 0 | Policy evaluation; no real deprecated surface — zero. |
| D47 Release gate | w-e | 20 | 0 | Checklist model; no release cut — blocked-external, zero. |
| D48 Acceptance demo | w-e | 20 | 0 | Scenario evaluation over catalog steps; no executed demo — zero. |
| D49 Proof artifact | w-e | 20 | 0 | Unsigned hash chain over caller entries; no signed/archived bundle — zero. |
| D50 Ownership/runbook | w-e | 20 | 0 | Owner role + runbook path only; named person is a human decision — blocked-human, zero. |
| **Total** |  | **760** | **60** | 14 prior-counted + 686 zeroed + 60 counted = 760 |

## Newly countable: 60 cells

h-cdef E slice counted 60 of 100 claimed (D13/D15/D44
x20; D20/D36 zero), deduplicated against w-e (disjoint
dimensions) and prior counted. w-e counted 0 of 640
written (14 of which were already counted D02 cells).
Exact counted RM cells:

- D13: RM-6013, RM-6063, RM-6113, RM-6163, RM-6213,
  RM-6263, RM-6313, RM-6363, RM-6413, RM-6463, RM-6513,
  RM-6563, RM-6613, RM-6663, RM-6713, RM-6763, RM-6813,
  RM-6863, RM-6913, RM-6963 (20)
- D15: RM-6015, RM-6065, RM-6115, RM-6165, RM-6215,
  RM-6265, RM-6315, RM-6365, RM-6415, RM-6465, RM-6515,
  RM-6565, RM-6615, RM-6665, RM-6715, RM-6765, RM-6815,
  RM-6865, RM-6915, RM-6965 (20)
- D44: RM-6044, RM-6094, RM-6144, RM-6194, RM-6244,
  RM-6294, RM-6344, RM-6394, RM-6444, RM-6494, RM-6544,
  RM-6594, RM-6644, RM-6694, RM-6744, RM-6794, RM-6844,
  RM-6894, RM-6944, RM-6994 (20)

If promoted: 3,594 + 60 = 3,654/10,000. Domain E then
stands at 240 + 14 + 60 = 314/1,000 counted.

## Counted zero: 686 cells

External D32/D36/D42/D47/D50 x20 each (100);
invented-surface D04/D05/D07/D29 x20 each (80) plus
D28/D41/D45/D46 x20 each (80); template-fed generic
engines D08/D14/D18/D19/D22/D23/D25/D31/D33/D35/D37/
D38/D39/D40/D43/D48/D49 x20 each (340) plus D02
catalog-only x6 and D20 x20 and D16 x20 (66); D12 x20
(no measured samples); D27 x20 (no user-runnable
artifact). 100 + 80 + 80 + 340 + 66 + 20 + 20 = 686, and
686 + 60 counted + 14 prior-counted = 760 candidates.
Exact zeroed RM ids are the candidate set above minus the
60 counted and the 14 prior-counted D02 cells (RM-6002,
RM-6052, RM-6102, RM-6252, RM-6352, RM-6402, RM-6452,
RM-6552, RM-6602, RM-6752, RM-6802, RM-6852, RM-6902,
RM-6952).

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 x20 named owners + drilled runbooks;
  D12 hardware legs (user's Vega 7 / real display /
  browsers); D23 image goldens; D31 real-display verdict.
- Blocked-external: D36 x20 telemetry transport + consent
  UI (gate queue is ready, opt-in off in the mount);
  D32 x20 worker dispatch; D42 x20 DCC exchange; D47 x20
  signing/tagged release.
- Partial, adopt-then-recount: w-e surfaces mapped to the
  real session registry / RMScript builtins / registered
  MCP tools / shipped CLI verbs / mounted panels
  (D04/D05/D07/D29); engines fed real editor types
  (`pack*` models, session state) and enforced in the
  command path (D08/D14/D18/D19/D33/D37-D40/D43); D02 six
  catalog-only schemas as real types; D16 snapshot fed
  live session/host metrics beyond plan counts; D20
  migration of a real shipped evidence/project format with
  an archived old fixture; D25 per-workstream CI gate;
  D27 user-runnable tutorial; D28 shipped presets; D35
  distinct authored per-workstream tier plans mounted
  beside D34; D49 signed/archived proof bundle.
- Limits on counted cells, stated plainly: D13 budgets
  bound surface-plan state bytes, not scene/GPU memory;
  D15 provenance is an in-panel hash chain over plan
  hashes, not archived/signed audit storage; D44 redaction
  governs the gate's export record, not every editor data
  path. No counted cell claims live host enforcement
  beyond the Packs panel mount, GPU performance, or visual
  quality; real-display/screen-reader verdicts remain the
  user's.
