# Domain F fix-phase audit — Web/XR RM-7001..8000

Branch `fix/domain-f` (from `origin/main` 769872b, counted
3,654/10,000), merging `origin/mega/w-f` (9b39dd3, 760
written cells). The F slice of h-cdef SurfaceGate
(`editor/src/proofCdefEnforce.ts`, Rust mirror
`crates/rm-web/src/proof_cdef_enforce.rs`) was mounted live
on the real surface in Domain E: `EfSurfacePanel` (App Packs
tab) routes all 40 E+F resolved plans through the gate, so
the F rows are already enforced there; this audit
adjudicates them for F. `PROGRAM_STATUS.md` is NOT edited
here; the coordinator promotes after CI green.

Wiring: `crates/rm-web/src/lib.rs` declares the six
`write_f_*` modules plus `domain_f_registry` (partition
enforced in CI). Web TS: CI's web-wasm job runs an explicit
`node --test` file list (no glob discovery), so
`web/test/write-f.test.mjs` was added to that list; it
imports the six `write-f-*.ts` mirrors via Node
type-stripping and executes catalog + pure-logic checks.
The mirrors are deliberately NOT added to
`web/package.json` exports — like `pack-*.ts`, they are
unmounted logic, not shipped package API, and exporting
them would invent a surface. No panel, command, script,
MCP or CLI surface was invented for w-f.

## Partition / overlaps resolved

- Prior counted in full for F before the fix phase, per the
  PROGRAM_STATUS Phase E/F/G tables: D01/D26 (Phase E),
  D03/D09/D10/D11/D21 (Phase F), D06/D17/D30/D24/D34
  (Phase G) = 12 dims x20 = 240. D30 and D34 are therefore
  prior-counted and never recounted here.
- w-f wrote the other 38 dims x20 = 760 cells. Unlike
  Domain E (where h-cdef was disjoint from w-e), the
  h-cdef F claim D13/D15/D20/D36/D44 x20 = 100 and D16 x20
  sit **inside** the w-f 760 — a subset to adjudicate, not
  an addition. Exact partition: prior-full 240 + w-f
  written 760 = 1,000 distinct cells, asserted by
  `domain_f_registry::audit_domain_f_partition`.
- D02: Phase E counted 28/40 across E+F, excluding 12
  catalog-only schema names. Domain E reconstructed the E
  share as 14; the F catalog-only six, verified as schema
  names with no real code symbol outside the evidence
  catalogs, are F03 FallbackReport, F04 ApiInventory, F06
  WebEditorSession, F15 InteractionEvent, F16
  XrSessionDecision, F20 DeploymentManifest. So 14
  prior-counted D02 cells sit inside the w-f 760 and are
  never recounted. Candidate pool = 760 cells, of which 14
  already counted; newly countable is judged on the other
  746.

## Counting rule (Phase G / Domain A-E precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. External dimensions
count zero unless the real surface executes: no worker
dispatch (D32), no telemetry transport/consent (D36), no
DCC exchange (D42), no release pipeline (D47), no named
owner (D50). D27 zero without a user-runnable tutorial;
D12 only with measured, provenance-labelled samples (real
browser/XR/device legs are the user's); D23 image verdicts
are human; D34 is prior-counted; D35 counts only with
distinct authored per-workstream plans.

Decisive audit findings, verified against the code: w-f's
five logic modules are pure injected-input judges/plans.
They touch real types only at the edges (`fixture_hash`,
`BackendTier`, `QualityTier`, `Vec3`) and import no live
runtime, player, session or DOM surface. The 20 D04 command
names (`web_abi_batch`, `web_gpu_limits`, …,
`web_deploy_check`) occur nowhere outside `write_f_*` /
`write-f-*` — none is in rm-session's registry; the D05
bindings (`web.memory_budget()`, `player.playlist.next()`,
…) are not shipped RMScript builtins (F14/F19/F20 are
honestly "none"); the D07 agent tools and D29 CLI shapes
(`rustmotion web check --json`, …) are derived name strings
registered nowhere — the shipped CLI has `export-web` and
`web`, not these verbs. This is the w-b/w-c/w-d/w-e shape
that counted zero. D35 has no per-workstream tier plan at
all: only scattered tier mentions (device-class start plan,
thermal cap, ABR ladder, codec order) and its own host
proof demands judged tier pixels — not distinct authored
plans, zero. D02's typed structs do not make the six
catalog-only schema names shipped schema types.

What counts is the h-cdef F slice under the live mount,
answering the exact Phase G objection ("not enforced or
executed on the real surface") and h-cdef's own claim rule
(count 0 if never mounted): the mounted Packs panel
enforces all 20 F plans through `SurfaceGate` — D13 admits
the measured canonical bytes of each F workstream's actual
resolved plan against its authored budget and bounds them
in cache (over-budget denied with no side effect); D15
chains provenance over each actual plan hash + catalog
refs, tamper/reorder detected; D44 exports only
allowlisted keys with identity fields overwritten by real
plan values, scene text/paths stripped. All executed in
the mounted panel (`SurfaceGate enforced 40/40 plans`,
SSR-tested) and in CI tests. D20 counts zero: the migrated
v2 evidence record is constructed inside the gate from
catalog cell math — no real shipped format or archived
artifact is migrated (Domain E precedent). D36 counts
zero: queue + local sink interface, no transport, no
consent UI, and the mount deliberately keeps opt-in off.

## Per-dimension audited table

Candidates = w-f written 760 (including the h-cdef F 100
and 14 prior-counted D02 cells).

| Dimension | Source | Candidates | Newly countable | Reason where downgraded |
| --- | --- | ---: | ---: | --- |
| D02 Schema | w-f | 20 | 0 | 14 prior-counted (Phase E); 6 catalog-only names still not shipped schema types — zero. |
| D04 Command/session | w-f | 20 | 0 | Invented `web_*` names, none in session registry — invented-surface, zero. |
| D05 RMScript | w-f | 20 | 0 | Binding strings, no shipped builtin executes (3 honestly none) — zero. |
| D07 Agent/MCP | w-f | 20 | 0 | Derived tool-name strings, nothing registered/dispatched — zero. |
| D08 Import/export | w-f | 20 | 0 | Manifest/loss models; no file round-trip executed — zero. |
| D12 Performance | w-f | 20 | 0 | Budget/judge models, no measured provenance-labelled samples fed; real-browser/XR/device legs are the user's — zero. |
| D13 Memory budget | h-cdef in w-f | 20 | 20 | Mounted gate admits measured actual-plan bytes vs authored per-WS budget, bounded cache, denial side-effect-free; counted. |
| D14 Security/capability | w-f | 20 | 0 | Origin/CSP/grant models not enforced in served pages — zero. |
| D15 Audit/provenance | h-cdef in w-f | 20 | 20 | Mounted gate chains provenance over each actual plan hash + refs; tamper/reorder detected in CI; counted. |
| D16 Observability | w-f | 20 | 0 | Catalog status counts + Phase G snapshot already zeroed as generic; no new live evidence — zero. |
| D18 Undo/recovery | w-f | 20 | 0 | Journal/transaction models, not the real edit journal — zero. |
| D19 Collaboration/diff | w-f | 20 | 0 | Diff/conflict models; no transport — zero. |
| D20 Versioning/migration | h-cdef in w-f | 20 | 0 | v2 record constructed in-gate from cell math; no shipped/archived format migrated — zero (E precedent). |
| D22 Integration tests | w-f | 20 | 0 | Scenario/matrix models; no real browser/session path executed per WS — zero. |
| D23 Golden fixtures | w-f | 20 | 0 | Visual-diff/flake models; no produced goldens, image verdict human — zero. |
| D25 CI gate | w-f | 20 | 0 | Generic gate model; the shared web-wasm CI job is already the D21 evidence, no per-WS gate — partial, zero. |
| D27 Tutorial | w-f | 20 | 0 | Step strings; no user-runnable/click-tested artifact — zero. |
| D28 Template/preset | w-f | 20 | 0 | Preset name strings, none shipped/mounted — zero. |
| D29 CLI | w-f | 20 | 0 | Invented `rustmotion web <verb>` shapes; shipped CLI never executes them — zero. |
| D31 Native runtime | w-f | 20 | 0 | Parity/host notes; real-display/browser verdict is the user's — zero. |
| D32 Distributed worker | w-f | 20 | 0 | Pool/lease models in-process; no dispatch — blocked-external, zero. |
| D33 Cache/streaming | w-f | 20 | 0 | Eviction/delivery models; no real cache/CDN behaviour observed — zero. |
| D35 Quality tiers | w-f | 20 | 0 | No distinct authored per-WS tier plans (scattered tier mentions only); tier pixels unjudged — zero. |
| D36 Telemetry | h-cdef in w-f | 20 | 0 | Opt-in queue + local sink only; no transport/consent; mount keeps opt-in off — blocked-external, zero. |
| D37 Cost controls | w-f | 20 | 0 | Estimate/cap models; no real spend enforced — zero. |
| D38 Approval gates | w-f | 20 | 0 | Gate models never consulted in a real command path — zero. |
| D39 Backup/recovery | w-f | 20 | 0 | Backup manifest models; no restore drill on real storage — zero. |
| D40 Concurrency | w-f | 20 | 0 | Conflict/version models; no concurrent execution — zero. |
| D41 Plugin boundary | w-f | 20 | 0 | Boundary notes/validation strings; no plugin hosted — zero. |
| D42 Interop/DCC | w-f | 20 | 0 | Three.js mapping/loss models; no converter fixture + judged comparison render — blocked-external, zero. |
| D43 Asset pipeline | w-f | 20 | 0 | Identity/relink models; no pipeline executed — zero. |
| D44 Data privacy | h-cdef in w-f | 20 | 20 | Mounted gate allowlist-redacts exports, identity overwritten with real plan values, content/paths stripped; counted. |
| D45 API compatibility | w-f | 20 | 0 | Semver/compat classification over unshipped API surface — zero. |
| D46 Deprecation | w-f | 20 | 0 | Policy models; no real deprecated surface — zero. |
| D47 Release gate | w-f | 20 | 0 | Rollout/deployment models; no release cut — blocked-external, zero. |
| D48 Acceptance demo | w-f | 20 | 0 | Demo/host-proof strings; no executed demo — zero. |
| D49 Proof artifact | w-f | 20 | 0 | Deployment-proof model; no signed/archived bundle from a green run — zero. |
| D50 Ownership/runbook | w-f | 20 | 0 | Owner role + runbook text only; named person is a human decision — blocked-human, zero. |
| **Total** |  | **760** | **60** | 14 prior-counted + 686 zeroed + 60 counted = 760 |

## Newly countable: 60 cells

h-cdef F slice counted 60 of 100 claimed (D13/D15/D44
x20; D20/D36 zero), deduplicated against w-f (the claim is
a subset of the written set, counted once) and prior
counted. w-f logic outside the h-cdef slice counted 0.
Exact counted RM cells:

- D13: RM-7013, RM-7063, RM-7113, RM-7163, RM-7213,
  RM-7263, RM-7313, RM-7363, RM-7413, RM-7463, RM-7513,
  RM-7563, RM-7613, RM-7663, RM-7713, RM-7763, RM-7813,
  RM-7863, RM-7913, RM-7963 (20)
- D15: RM-7015, RM-7065, RM-7115, RM-7165, RM-7215,
  RM-7265, RM-7315, RM-7365, RM-7415, RM-7465, RM-7515,
  RM-7565, RM-7615, RM-7665, RM-7715, RM-7765, RM-7815,
  RM-7865, RM-7915, RM-7965 (20)
- D44: RM-7044, RM-7094, RM-7144, RM-7194, RM-7244,
  RM-7294, RM-7344, RM-7394, RM-7444, RM-7494, RM-7544,
  RM-7594, RM-7644, RM-7694, RM-7744, RM-7794, RM-7844,
  RM-7894, RM-7944, RM-7994 (20)

If promoted: 3,654 + 60 = 3,714/10,000. Domain F then
stands at 240 + 14 + 60 = 314/1,000 counted.

## Counted zero: 686 cells

External D32/D36/D42/D47/D50 x20 each (100);
invented-surface D04/D05/D07/D29 x20 each (80) plus
D28/D41/D45/D46 x20 each (80); template-fed generic
models D08/D14/D18/D19/D22/D23/D25/D31/D33/D35/D37/
D38/D39/D40/D43/D48/D49 x20 each (340) plus D02
catalog-only x6 and D20 x20 and D16 x20 (66); D12 x20
(no measured samples); D27 x20 (no user-runnable
artifact). 100 + 80 + 80 + 340 + 66 + 20 + 20 = 686, and
686 + 60 counted + 14 prior-counted = 760 candidates.
Exact zeroed RM ids are the candidate set above minus the
60 counted and the 14 prior-counted D02 cells (RM-7002,
RM-7052, RM-7202, RM-7302, RM-7352, RM-7402, RM-7452,
RM-7502, RM-7552, RM-7602, RM-7652, RM-7802, RM-7852,
RM-7902).

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 x20 named owners + drilled runbooks;
  D12 real-browser/WebGPU/XR/mobile/thermal measurements
  (user hardware); D23 image goldens; D31 real-display /
  screen-reader verdicts; F16 WebXR on a real device.
- Blocked-external: D36 x20 telemetry transport + consent
  UI (gate queue is ready, opt-in off in the mount);
  D32 x20 worker dispatch; D42 x20 converter fixtures +
  judged comparison renders; D47 x20 signing/tagged
  release; CDN/service-worker/OPFS behaviour in real
  browsers (F07/F08/F20).
- Partial, adopt-then-recount: w-f surfaces mapped to the
  real session registry / RMScript builtins / registered
  MCP tools / shipped CLI verbs / mounted player surfaces
  (D04/D05/D07/D29); engines fed real runtime/player types
  and enforced in the served page (D08/D14/D18/D19/D33/
  D37-D40/D43); D02 six catalog-only schemas as shipped
  types; D16 snapshot fed live runtime metrics beyond plan
  counts; D20 migration of a real shipped evidence/project
  format with an archived old fixture; D25 per-workstream
  CI gate; D27 user-runnable tutorial; D28 shipped
  presets; D35 distinct authored per-workstream tier plans
  with judged tier pixels, mounted beside prior-counted
  D34; D49 signed/archived proof bundle.
- Limits on counted cells, stated plainly: D13 budgets
  bound surface-plan state bytes, not wasm/GPU memory;
  D15 provenance is an in-panel hash chain over plan
  hashes, not archived/signed audit storage; D44 redaction
  governs the gate's export record, not every web data
  path. No counted cell claims WebGPU pixels, XR device
  proof, live host enforcement beyond the Packs panel
  mount, or visual quality; real-browser/device verdicts
  remain the user's.
