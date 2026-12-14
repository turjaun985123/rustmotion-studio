# Domain G fix-phase audit — Production/Cloud RM-8001..9000

Branch `fix/domain-g` (from `origin/main` 437cdc3, counted
3,714/10,000), merging `origin/mega/w-g` (db0de2e, 807
written cells + Plan 2 WS16 remaining 46 + WS17 all 50)
and `origin/mega/h-gh` (33fba44, bind4 live adoption for
G+H). The H slice (`bind4_*` cells RM-9014/9021/9264/9271)
is wired but **uncounted** here, left for Domain H; it is
separable by cell id. `PROGRAM_STATUS.md` is NOT edited
here; the coordinator promotes after CI green.

Wiring: `write_g_*` declared in rm-distributed (catalog/
harden/proof/surfaces/ws16/ws17) and rm-encoding (catalog/
finish/harden/proof/surfaces); `bind4_*` declared in
rm-distributed (coordinator storage, drain poll, render
chunk handler) and rm-session (live pack state, WS16-20
partials). `crates/rm-cli/src/domain_g_registry.rs`
enforces the partition and executes the counted artifacts
in CI.

Genuine host adoption (not models): `host worker run`
now drives `run_with_drain_poll` (signal file beside the
journal, polled between slices) and accepts `--executor
<kinds>` — selection is validated by `ExecutorSelection`
+ `build_registry` (advertised kinds = executable kinds,
both mismatch directions refused at startup);
`render_chunk` executes the shipped render path
(`RealChunkRenderer` over `render_global_frame`, software
adapter), `encode_chunk` the real FFmpeg finishing
encoder with operator-named frame/output dirs. Omitting
`--executor` keeps the echo executor and claims no
render. `host worker drain --worker-id <id>` writes the
live drain signal in addition to journaling; `host worker
status` counts come from `LiveCoordinator` restored over
the journal. The live `Session` derives
`AdoptedPackState` on every pack commit and publishes it
beside `pack_state` in state JSON (the legacy field stays
the actuator mutator target — full field swap not claimed).
`host check` gained a bind4 exercise: adopted state from
real `PackState`+`LeaseBook` (leased row finished,
completed re-enqueue refused, v1 JSON migrated),
`LiveCoordinator` restored from a real journal as the
only storage dispatching a `render_chunk` job over a real
loopback connection to a `WorkerHost` executing the real
renderer (320x180 preview, software adapter) and
reporting the manifest, and drain poll draining a running
worker mid-run (first job finishes, rest never claimed).

## Partition / overlaps resolved

- Prior counted for G before the fix phase: 193 cells
  (Phase B: pipeline 119 + production 74), exactly the
  `claimed` dims in the two write_g catalogs. D02/D21 are
  claimed for all 20 workstreams and never recounted.
- w-g wrote the other 807 cells (rm-distributed 531 +
  rm-encoding 276). Exact partition: 193 + 807 = 1,000
  distinct cells, asserted by
  `domain_g_registry::audit_domain_g_partition`.
- The h-gh bind4 G slice (22 cells: G06 D10/D16/D18/D20/
  D21/D39, G07 D10/D14/D16/D21/D29, G08 D18/D21/D39, G14
  D18/D21/D39, G15 D21, G19 D10/D16/D21/D29) sits inside
  prior-claimed or w-g-written cells — a subset, not an
  addition. Per Phase F/G precedent ("G+H cell evidences
  as dimension cells: zero; execution instances counted
  instead"), bind4 counts as 4 execution instances below,
  not dimension cells, and the 4 Phase G adoption
  instances are not recounted.
- Plan 2 WS16/WS17 whole items are separate from the
  1,000 (Phase G counted 17 WS16-20 items toward the
  total likewise; RM-1754/1764/1792/1795 WS16 items are
  prior-counted and never recounted).

## Counting rule (Phase G / Domain A-F precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. External dimensions
count zero unless the real surface executes: D30 web
proof, D36 telemetry transport/consent, D42 DCC
execution, D47 release pipeline, D50 named owner. D27
zero without a user-runnable tutorial; D12 only with
measured, provenance-labelled samples; D23 image
verdicts are human; D35 counts only with distinct
authored per-workstream plans.

Decisive audit findings, verified against the code: the
three dimension engines (`write_g_surfaces/proof/harden`)
are byte-identical files in rm-distributed and
rm-encoding, fed only by profile constants — the w-b/w-c/
w-d/w-e/w-f template shape. The 20 command names
(`revision_merge`, `job_submit`, `worker_register`, …)
occur nowhere outside `write_g_*` (except
`artifact_commit` as a pipeline vocabulary string); none
is in rm-session's registry, no RMScript builtin, MCP
tool, editor panel or CLI verb executes them (the shipped
worker CLI is `host worker run|status|drain`, not
`rustmotion job submit` etc.). `write_g_finish` and the
WS16/WS17 state machines are domain-specific logic over
caller-supplied facts, but nothing renders, encodes,
uploads, publishes or talks to a network/object store/
vault/DCC/telemetry service in them; their own gaps name
the missing host. D35 tiers are arithmetic over one
`budget_ms` constant (preview/review/final/archival at
fixed scales, budgets duplicated across workstreams) —
not distinct authored plans, zero (Domain F precedent).
D24 sweeps mutate an invented id scheme, not a real
subject — zero. D26 `doc` fields point at anchors in
`w-g-cells.md`, not per-workstream reference/task guides
— zero.

What counts from w-g is the two dimension-true authored
artifacts, executed for all 20 workstreams in CI through
the registry: D01 outcome/non-goal/target-user, distinct
per workstream and exactly the dimension's proof text
(Phase E counted D01 x40 for E+F and x19 for A+B on the
same basis), and D34 low-resource plans with a distinct
authored named loss per workstream (20/20 distinct, e.g.
G08 "missing chunks refuse assembly", G18 "unknown
licenses block distribution") plus scale/budget/memory
plan (Domain C/D D34 precedent; not yet enforced in
runtime selection). G07 D34 was prior-counted.

What counts from bind4 is the live adoption itself, as
4 execution instances (Phase G method, new instances
only): (1) adopted status-2 pack state finishing a leased
row + completed re-enqueue refusal + v1 migration, also
derived/published in live `Session` state; (2)
`LiveCoordinator` restore-as-storage over a real journal
with frame claim/report; (3) real `render_chunk` dispatch
over loopback with the shipped renderer and deterministic
manifest, selectable via `--executor` in the live worker
CLI; (4) drain signal draining a running worker through
the poll in the loop, writable via `host worker drain
--worker-id`. Distributed dispatch here is same-host
loopback with a real executor — it earns the instance,
not D32 dimension cells for 16 workstreams: no remote
transport, TLS/auth, or per-workstream chunking proof
exists, so D32 stays zero.

## Per-dimension audited table

Candidates = w-g written 807 (bind4 G 22 inside them or
prior-claimed; instances counted separately).

| Dimension | Candidates | Newly countable | Reason where downgraded |
| --- | ---: | ---: | --- |
| D01 Outcome/scope | 20 | 20 | Distinct authored outcome/non-goal/user x20, executed in registry; counted (Phase E precedent). |
| D03 Identity | 10 | 0 | Invented id scheme + checksum; no host adopts the ids — zero. |
| D04 Command/session | 19 | 0 | Invented command names, none in session registry — zero. |
| D05 RMScript | 20 | 0 | Binding strings, no shipped builtin executes — zero. |
| D06 Editor surface | 20 | 0 | Panel contract strings; nothing mounted — zero. |
| D07 Agent/MCP | 19 | 0 | Derived tool-name strings, nothing registered — zero. |
| D08 Import/export | 17 | 0 | Format/loss models; no file round-trip executed — zero. |
| D09 Validation | 1 | 0 | Preflight over caller facts — zero. |
| D10 Errors | 4 | 0 | Taxonomy table over invented surface (bind4 stable codes earn instances, not cells) — zero. |
| D11 Determinism | 11 | 0 | Canonical hash of profile constants — zero. |
| D12 Performance | 18 | 0 | Budget/percentile judge, no measured samples; hardware legs are the user's — zero. |
| D13 Memory budget | 17 | 0 | Bounded-cache model not enforced in a live path — zero. |
| D14 Security | 16 | 0 | Capability/sandbox-path models not enforced — zero. |
| D15 Provenance | 2 | 0 | Hash-chain model over caller facts — zero. |
| D16 Observability | 14 | 0 | Snapshot/count models; live counts earn instances, not per-WS cells — zero. |
| D17 A11y/i18n | 18 | 0 | EN/BN label + contrast model; no mounted surface/screen-reader verdict — zero. |
| D18 Undo/recovery | 14 | 0 | Journal/undo models (bind4 undo vocabulary earns instance) — zero. |
| D19 Collaboration | 18 | 0 | Diff/merge3 models; no transport — zero. |
| D20 Migration | 17 | 0 | Migration-name model; bind4 v1→v2 state migration earns instance, not per-WS cells — zero. |
| D22 Integration tests | 20 | 0 | Produce/serialize/judge over profile rows, no real path per WS — zero. |
| D23 Golden fixtures | 20 | 0 | Manifest model; no produced goldens, image verdict human — zero. |
| D24 Fuzz/property | 20 | 0 | Sweep over invented id scheme — zero. |
| D25 CI gate | 20 | 0 | Generic gate model; shared CI already counted elsewhere — zero. |
| D26 Documentation | 19 | 0 | Anchors into w-g-cells.md, not per-WS guides — zero. |
| D27 Tutorial | 20 | 0 | Step strings; no user-runnable artifact — zero. |
| D28 Template/preset | 19 | 0 | Preset name strings, none shipped — zero. |
| D29 CLI | 19 | 0 | Invented `rustmotion <noun> <verb>` shapes; shipped CLI never executes them — zero. |
| D30 Web surface | 20 | 0 | Blocked-external: no browser proof — zero. |
| D31 Native runtime | 20 | 0 | Host notes; real-display verdict is the user's — zero. |
| D32 Distributed worker | 16 | 0 | Chunk-plan models; loopback dispatch earns instance, no remote/per-WS proof — zero. |
| D33 Cache/streaming | 18 | 0 | LRU model; no real cache behaviour observed — zero. |
| D34 Low-resource | 19 | 19 | Distinct authored named loss x20 + scale plan executed in registry; counted (C/D precedent; G07 prior). |
| D35 Quality tiers | 19 | 0 | Arithmetic tiers over duplicated budget constant, no distinct authored plans — zero (F precedent). |
| D36 Telemetry | 20 | 0 | Consent model, transport blocked-external — zero. |
| D37 Cost controls | 17 | 0 | Estimate/cap models; no real spend enforced — zero. |
| D38 Approval gates | 14 | 0 | Quorum model never consulted in a real path — zero. |
| D39 Backup/recovery | 15 | 0 | Snapshot model (bind4 snapshot honesty earns instance) — zero. |
| D40 Concurrency | 17 | 0 | CAS model; no concurrent execution per WS — zero. |
| D41 Plugin boundary | 20 | 0 | Hook strings; no plugin hosted — zero. |
| D42 Interop/DCC | 19 | 0 | Blocked-external: no DCC execution (typed-unsupported honesty noted) — zero. |
| D43 Asset pipeline | 18 | 0 | Relink model; no pipeline executed — zero. |
| D44 Data privacy | 15 | 0 | Redaction model not enforced in a live export path — zero. |
| D45 API compatibility | 18 | 0 | Compat classification over unshipped API — zero. |
| D46 Deprecation | 20 | 0 | Policy model; no real deprecated surface — zero. |
| D47 Release gate | 16 | 0 | Blocked-external: no release cut — zero. |
| D48 Acceptance demo | 19 | 0 | Blocked: scenario strings, no executed demo per WS — zero. |
| D49 Proof artifact | 17 | 0 | Bundle model; no signed/archived bundle from a green run — zero. |
| D50 Ownership/runbook | 18 | 0 | Blocked-human: owner role + runbook text, no named person — zero. |
| **Total** | **807** | **39** | 39 counted + 768 zeroed = 807 |

## Newly countable: 39 G cells + 4 WS16 items + 4 instances

G cells (39): D01 RM-8001, RM-8051, RM-8101, RM-8151,
RM-8201, RM-8251, RM-8301, RM-8351, RM-8401, RM-8451,
RM-8501, RM-8551, RM-8601, RM-8651, RM-8701, RM-8751,
RM-8801, RM-8851, RM-8901, RM-8951 (20); D34 RM-8034,
RM-8084, RM-8134, RM-8184, RM-8234, RM-8284, RM-8384,
RM-8434, RM-8484, RM-8534, RM-8584, RM-8634, RM-8684,
RM-8734, RM-8784, RM-8834, RM-8884, RM-8934, RM-8984
(19; RM-8334 G07 prior-counted).

WS16 whole items (4 of 46 written; separate from the
1,000), row-by-row against wired CI-tested code:

- RM-1751 durable production job model — counted:
  status-2 job rows in adopted pack state (versioned
  JSON, v1 migration), coordinator journal + restore-as-
  storage + snapshot, kind-generic jobs dispatched and
  reported over loopback in host check. Limit: session
  field swap not done (derived/published mirror); kinds
  are operator strings, not per-kind schemas.
- RM-1756 idempotent chunk/artifact commits — counted:
  duplicate submit idempotent, duplicate report with
  same outcome idempotent across restart, conflicting
  outcome refused, completed re-enqueue refused,
  deterministic per-frame SHA-256 render manifest so a
  re-run commits identical bytes. Limit: artifact byte
  storage itself is not a hosted backend.
- RM-1774 resume from verified checkpoint — counted:
  journal replay → `LiveCoordinator::restore` as live
  storage, pre-restart lease honoured, blocked payloads
  visible not claimable, generation floors kept;
  exercised in host check. Limit: payload bytes must be
  resolved by the submitter (never journaled).
- RM-1800 delivery semantics documented — counted:
  exactly-once/at-least-once/best-effort statement in
  `docs/mega/h-gh-evidence.md` matching the wired code
  and exercised paths. Limit: page lives in docs/mega,
  not the operator docs tree.
- RM-1753 worker registry — NOT counted: selection +
  advertised kinds are live, but versions/health/capacity
  registry facts are still model-only.
- RM-1765 progress events — NOT counted: monotonic
  permille + counts/drain log exist, but no streaming
  progress-event transport for queued/running/failed/
  remaining units.
- Remaining 40 WS16 items: partial/model per
  `write_g_ws16` gaps (persistent queue transport, retry
  loop wiring, artifact backends, hosted tenancy/quota/
  budget, vault, OS sandbox, HTTP server/sender, MCP
  registration, realtime transport, snapshot writer,
  dashboard UI, chaos against real processes, …) — zero.
- WS17 all 50 items: zero. Budgets/judges/models over
  caller samples; no measured performance claimed
  (RM-1850 law enforced in code), instrumentation/
  renderer/editor/web adoption and hardware items
  (RM-1824/1844/1846/1850 blocked) remain.

Execution instances (4, separate from cells/items,
Phase G method): adopted-state finish, restored-
coordinator frame claim/report, real render_chunk
loopback dispatch, signal drain of a running worker —
all in `host check` bind4 + live worker CLI paths above.
The 4 Phase G instances are not recounted.

If promoted: 3,714 + 39 + 4 + 4 = 3,761/10,000.
Domain G then stands at 193 + 39 = 232/1,000 cells.

## Counted zero: 768 G cells

External/blocked D30/D36/D42/D47/D48/D50 (20+20+19+16+
19+18 = 112); invented-surface D04/D05/D06/D07/D28/D29/
D41 (19+20+20+19+19+19+20 = 136); template-fed generic
models D03/D08/D09/D10/D11/D13/D14/D15/D16/D17/D18/D19/
D20/D22/D23/D24/D25/D26/D31/D32/D33/D35/D37/D38/D39/D40/
D43/D44/D45/D46/D49 (10+17+1+4+11+17+16+2+14+18+14+18+
17+20+20+20+20+19+20+16+18+19+17+14+15+17+18+15+18+20+
17 = 482); D12 x18 (no measured samples); D27 x20 (no
user-runnable artifact). 112 + 136 + 482 + 18 + 20 = 768,
and 768 + 39 = 807 candidates. Exact zeroed RM ids are
the candidate set (807, enumerated in `w-g-cells.md`)
minus the 39 counted above.

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 x18 named owners + drilled
  runbooks; D12 measured samples (Vega 7 PC); D23 image
  goldens; D31 real-display verdicts; WS17 RM-1824/
  1844/1846/1850 hardware/baselines.
- Blocked-external: D30 x20 browser proof; D36 x20
  telemetry transport + consent UI; D42 x19 DCC
  execution; D47 x16 signing/tagged release; D48 x19
  executed acceptance demos; remote (non-loopback)
  transport with TLS/auth; object-storage/network
  artifact backends; vault/secret resolver; hosted
  multi-tenant service; platform publishing.
- Partial, adopt-then-recount: w-g surfaces mapped to
  the real session registry / RMScript builtins /
  registered MCP tools / editor panels / shipped CLI
  verbs (D04-D07/D29); engines fed real types and
  enforced in live paths (D08/D13-D20/D33/D37-D40/D43/
  D44); D35 distinct authored per-workstream tier plans
  with judged tier pixels; D26 per-workstream guides;
  D27 user-runnable tutorials; D49 signed/archived proof
  bundle; Session::pack_state full field swap to
  `AdoptedPackState` with actuator/panel mutators;
  legacy `Coordinator` deletion (seed path) now that
  status/host-check use `LiveCoordinator`; WS16
  RM-1753 registry versions/health/capacity and RM-1765
  progress-event transport; WS17 judges fed by real
  frame-loop/bench samples.
- H slice wired-uncounted: bind4 cells RM-9014/9021/
  9264/9271 and WS18-20 partial routing left for
  Domain H adjudication.
- Limits on counted cells, stated plainly: D01 is
  authored scope prose validated in code, not product
  sign-off; D34 plans are not enforced in runtime
  selection and name losses, not measured low-resource
  behaviour. No counted cell claims remote distribution,
  GPU performance, hosted service, or visual quality;
  real-device verdicts remain the user's.
