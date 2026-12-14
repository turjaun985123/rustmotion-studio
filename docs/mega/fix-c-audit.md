# Domain C fix-phase audit — 3D/Render RM-4001..5000

Branch `fix/domain-c` (from `origin/main` 9ac015a, counted
3,461/10,000), merging `origin/mega/w-c` (467e1de, 676
written cells) and the whole of `origin/mega/h-cdef`
(7806bcf, 292 claimed cells across C+D+E+F). Only the
Domain C slice is audited/counted here: w-c 676 + h-cdef
C slice 60 (D15/D20/D27 ×20) = 736 candidates.

**D/E/F slices of h-cdef land wired but UNCOUNTED** pending
their own domain audits: the D slice of
`crates/rm-render/src/proof_cdef_cd.rs` (D15/D20/D27 for
11 render-side D workstreams, 32 cells) and the E+F slice
(`crates/rm-web/src/proof_cdef_enforce.rs`,
`editor/src/proofCdefEnforce.ts` + test, D13/D15/D20/D36/
D44 ×40 = 200 cells) are declared in `lib.rs` / discovered
by vitest and CI-tested as infrastructure. No D/E/F cell
is counted, retired or prejudged by this audit; in
particular the E+F `SurfaceGate` is not yet mounted in the
live panel/host surface path, which is exactly the Phase G
objection their audit must adjudicate.

Wiring: `write_c_catalog`, `write_c_surfaces`,
`write_c_govern` in `crates/rm-core/src/lib.rs`;
`write_c_runtime`, `write_c_domain`, `proof_cdef_cd` and
`domain_c_registry` (reachable partition / fallback /
quality / provenance / tutorial surface; no invented CLI,
session, MCP, web, distributed, telemetry, DCC or release
surface) in `crates/rm-render/src/lib.rs`;
`proof_cdef_enforce` in `crates/rm-web/src/lib.rs`;
`editor/src/proofCdefEnforce.test.ts` is auto-discovered
by vitest's default `src/*.test.ts` glob (no config
change needed). `PROGRAM_STATUS.md` ledger total is NOT
edited here; the coordinator promotes cells from this
audit after CI green.

## Partition / overlaps resolved

- Prior-counted 264 (Phases E/F/G, per
  `docs/mega/w-c-cells.md`: E D01/D02/D03/D09/D10/D26 ×20
  = 120; F D11/D21/D25 ×20 + D23 non-table ×12 + D13 ×5 +
  D34 ×3 + D35 ×2 = 82; G D22/D24/D49 ×20 + D12 C09/C10
  = 62) + Phase H claimed 60 (D15/D20/D27 ×20) + w-c
  written 676 = 1,000 exactly. `write_c_catalog`'s
  accounting validator and `domain_c_registry` enforce
  this partition in CI. (The w-c cells doc's "29×20 + 96"
  sub-arithmetic is mislabelled — it is 30 universal
  dimensions ×20 = 600 plus partials D12×18 + D13×15 +
  D23×8 + D34×17 + D35×18 = 76 — but its per-workstream
  tables and the 676 total are exact, verified
  mechanically against the catalog logic.)
- w-c written and h-cdef C claimed RM sets are disjoint
  by construction (w-c excludes D15/D20/D27; the catalog
  validator asserts remaining ∩ counted = ∅ and
  remaining ∩ H = ∅ per workstream), and neither
  re-claims the 264 prior-counted cells.
- Blocked-human inside the 676: 30 = D50 ×20 (named
  owner), D12 C19/C20 (Vega 7 / real browsers), D23
  table-only ×8 (C07/C12/C13/C14/C17/C18/C19/C20 image
  verdict). Machinery is written and CI-tested; those
  cells cannot close on code + CI.
- Candidate pool for newly-countable C cells: 736.

## Counting rule (Phase G / Domain A / Domain B precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. A cell counts only
where a real per-workstream type, producer, plan or
dimension-true artifact is executed by a CI test.
External-surface dimensions count zero unless the real
surface executes: no browser (D30), no worker dispatch
(D32), no telemetry transport (D36), no DCC exchange
(D42), no release pipeline (D47), no named owner (D50).
Downgraded cells are partial/written, not deleted: the
code stays wired and CI-tested as infrastructure and can
be re-audited when the real surface adopts it.

Decisive audit finding, verified against the code: w-c's
"real session-state commands" are not the real session.
`write_c_apply` executes 60 catalog-invented command names
(`set_cascades`, `set_trs`, …; only C01's three names
coincide with real RMScript builtins, and even there the
syntax and state differ) over a generic
`amounts: BTreeMap<String, f64>` with identical
`id`/`amount`/`enabled` args for every workstream. No
command is in `rm-session`'s `COMMAND_REGISTRY` (the real
render pack is `render_pack_color/camera/shadow_inspect`
+ `render_pack_settings_apply`), the RMScript form
`render.c07.set_cascades(id=…, amount=…)` is not shipped
RMScript, the MCP tools `render_cXX_*` are unregistered
schema strings, the CLI verb `render c07 …` is not a
shipped `rm-cli` command, and the editor panels are
unmounted with identical inspector fields. The governance
engines (journal, merge3, leases, approval quorum,
snapshot, cache, memory tracker, asset/privacy models)
are real implementations but are fed template state —
catalog strings and invented amount-map entries, mostly
exercised on one generic example rather than per-workstream
subjects derived from real render types (the Domain A
w-a engines counted precisely because their subjects came
from real `agent_*` types; Domain B zeroed the same engine
shapes fed `bXX` template strings). They count zero here,
like w-b. `write_c_domain`'s per-workstream algorithms
(normal matrix, SH irradiance, Hi-Z, Bangla clusters, …)
are substantive reference math, but they are not adopted
into the renderer runtime, so they do not close D31/D48
by relabelling.

What does count from w-c is the two dimension-true plan
artifacts, following the Phase G E+F D34 and Domain A
w-a D34/D35 precedents: D34 per-workstream named-loss
low-resource fallback plans (distinct tier/losses/scale
authored per workstream, executed for all 20 in CI,
extending Phase F's C12/C13/C19 the same way) and D35
preview/review/final/archival quality-tier settings with
monotonicity and per-workstream tier budgets (extending
Phase F's C14/C19).

From h-cdef, D15 and D20 answer the Phase G
"manifest-generic" objection on the real producer rows:
D15 chains provenance per producer record binding that
workstream's actual golden hash, canonical length, id
and table-only flag (substitution/tamper/reorder
detected, hashes distinct per workstream); D20 migrates
each record of the real, shipped golden-manifest format
(schema 0 → 1) only when its stated hash equals the
produced row's hash, recovering canonical length from
the row and rejecting future schemas. D27 does not
count: `run_cd_tutorial` executes in tests and through
the registry, but no user-runnable tutorial artifact
exists — Domain A h-a D27 and Domain B w-b D27 precedent,
zero.

## Per-dimension audited table

| Dimension | h-cdef claimed | h counted | w-c written | w counted | Newly countable | Reason where downgraded |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| D04 Command/session API | 0 | 0 | 20 | 0 | 0 | Invented command names over a generic amount map; none in the session registry — invented-surface, zero (Domain B D04 precedent). |
| D05 RMScript API | 0 | 0 | 20 | 0 | 0 | `render.cXX.*(id=, amount=)` is not shipped RMScript; real builtins never execute — zero. |
| D06 Editor surface | 0 | 0 | 20 | 0 | 0 | Unmounted invented panels, identical `id/amount/enabled` inspector fields, invented shortcuts — zero. |
| D07 Agent/MCP tool | 0 | 0 | 20 | 0 | 0 | `render_cXX_*` schema strings, no tool registered or dispatched — zero. |
| D08 Import/export | 0 | 0 | 20 | 0 | 0 | Manifest round-trip of the amount map; format names are catalog strings, no real glTF/RON/KTX2 parsing — generic envelope, zero. |
| D12 Performance budget | 0 | 0 | 18 | 0 | 0 | Judge only; test samples are fabricated constants, no measured sample fed. C19/C20 blocked-human (Vega 7 / real browsers, software rejected in code); other 16 partial until measured software-labelled samples with provenance are fed (Phase G D12 shape). No software number is claimed here. |
| D13 Memory budget | 0 | 0 | 15 | 0 | 0 | LRU tracker over invented allocations against invented catalog budgets, exercised on one workstream; renderer never allocates through it — template-fed engine, zero. |
| D14 Security/capability | 0 | 0 | 20 | 0 | 0 | Invented `render:*` capability strings gating invented commands; no real capability type executes — zero. |
| D15 Audit/provenance | 20 | 20 | 0 | 0 | 20 | Per-producer provenance chain over each workstream's real golden row (hash/length/id/table flag), tamper/substitution/reorder detected in CI; counted. |
| D16 Observability | 0 | 0 | 20 | 0 | 0 | Metric names derived from slug + generic counters; nothing emits or is scraped — profile-pin, zero. |
| D17 Accessibility/localization | 0 | 0 | 20 | 0 | 0 | EN/BN labels + invented ARIA roles unmounted; contrast function never applied to real panel colours — Phase F/Domain A D17 precedent, zero. (C18 Bangla cluster segmentation is real math but not a mounted a11y surface.) |
| D18 Undo/recovery | 0 | 0 | 20 | 0 | 0 | Checksummed journal over invented event strings / amount-map undo — generic envelope, zero (Domain B D18 w-b precedent). |
| D19 Collaboration/diff | 0 | 0 | 20 | 0 | 0 | Diff/merge3 over generic `a/b` amount maps, not real scene state — zero. |
| D20 Versioning/migration | 20 | 20 | 0 | 0 | 20 | Per-record schema 0→1 migration of the real golden-manifest format, hash-bound to each produced row, future schemas rejected; counted. |
| D23 Golden fixtures | 0 | 0 | 8 | 0 | 0 | Table-only ×8 blocked-human: judge stays Pending without named reviewer + distinct image hash + `hardware:` environment + approval bound to table hash. No such verdict exists. |
| D27 Tutorial/example | 20 | 0 | 0 | 0 | 0 | Executed in tests/registry over the real producer, but no user-runnable tutorial artifact — Domain A/B D27 precedent, zero. |
| D28 Template/preset | 0 | 0 | 20 | 0 | 0 | Preset name + `amount = budget_ms` params are invented profile values with no reusable content — Domain A D28 precedent, zero. |
| D29 CLI surface | 0 | 0 | 20 | 0 | 0 | Local parser over invented `render cXX …` verb; shipped CLI never executes — zero. |
| D30 Web runtime | 0 | 0 | 20 | 0 | 0 | No browser/web surface executed; tier plan is a local model — blocked-external, zero. |
| D31 Native runtime | 0 | 0 | 20 | 0 | 0 | Tier label only; `write_c_domain` reference math is not adopted into the renderer runtime — zero. |
| D32 Distributed worker | 0 | 0 | 20 | 0 | 0 | Chunk/retry/artifact-hash in-process model; no worker dispatch/transport — blocked-external, zero. |
| D33 Cache/streaming | 0 | 0 | 20 | 0 | 0 | Generic versioned cache + window arithmetic over invented keys — Domain B D33 w-b precedent, zero. |
| D34 Low-resource fallback | 0 | 0 | 17 | 17 | 17 | Per-workstream authored tier + named losses + scale, executed for all 20 in CI; counted (Phase G E+F D34 / Domain A D34 precedent; not yet enforced in backend selection). |
| D35 Quality tiers | 0 | 0 | 18 | 18 | 18 | Preview/review/final/archival settings, monotonicity checked, per-workstream tier budgets; counted (Domain A D35 precedent; not yet wired into render settings). |
| D36 Opt-in telemetry | 0 | 0 | 20 | 0 | 0 | Opt-in allowlist queue model; no transport or consent surface — blocked-external, zero. |
| D37 Cost controls | 0 | 0 | 20 | 0 | 0 | Arbitrary `units/1000 × budget_ms` formula, no real run measured — profile-pin, zero. |
| D38 Approval gates | 0 | 0 | 20 | 0 | 0 | Quorum engine never consulted in any command path; generic example only — zero. |
| D39 Backup/recovery | 0 | 0 | 20 | 0 | 0 | Snapshot/restore of the invented amount map — generic envelope, zero. |
| D40 Concurrency | 0 | 0 | 20 | 0 | 0 | Lease/CAS model over invented keys/holders — Domain B D40 w-b precedent, zero. |
| D41 Plugin boundary | 0 | 0 | 20 | 0 | 0 | Hook registry only; invented hook, no plugin executes — zero. |
| D42 Interop/DCC | 0 | 0 | 20 | 0 | 0 | DCC node-name strings + named losses; no glTF/USD/Blender exchange executed — blocked-external, zero. |
| D43 Asset pipeline | 0 | 0 | 20 | 0 | 0 | License/hash/relink over one invented asset record — generic envelope, zero. |
| D44 Data privacy | 0 | 0 | 20 | 0 | 0 | Generic redact/minimize/retention over invented lines — zero. |
| D45 API compatibility | 0 | 0 | 20 | 0 | 0 | Breaking-change detector over the invented command specs and an invented 1.0.0 version — zero. |
| D46 Deprecation | 0 | 0 | 20 | 0 | 0 | Generic deprecation state machine; no real deprecated API or shipped warning — zero. |
| D47 Release gate | 0 | 0 | 20 | 0 | 0 | Evidence-checklist model; no release pipeline executed — blocked-external, zero. |
| D48 Acceptance demo | 0 | 0 | 20 | 0 | 0 | Demo applies preset/tune/undo on the amount map, not on real render state — zero. |
| D50 Ownership/runbook | 0 | 0 | 20 | 0 | 0 | `owner_person: None` for every workstream by design — blocked-human, zero. |
| **Total** | **60** | **40** | **676** | **35** | **75** | 661 candidates count zero (below) |

## Newly countable: 75 cells

Phase H C slice counted 40 of 60 (D15 ×20, D20 ×20;
D27 ×20 zero). w-c counted 35 of 676 (D34 ×17, D35 ×18).
Exact counted RM cells:

- D15 (h-cdef): RM-4015, RM-4065, RM-4115, RM-4165,
  RM-4215, RM-4265, RM-4315, RM-4365, RM-4415, RM-4465,
  RM-4515, RM-4565, RM-4615, RM-4665, RM-4715, RM-4765,
  RM-4815, RM-4865, RM-4915, RM-4965 (20)
- D20 (h-cdef): RM-4020, RM-4070, RM-4120, RM-4170,
  RM-4220, RM-4270, RM-4320, RM-4370, RM-4420, RM-4470,
  RM-4520, RM-4570, RM-4620, RM-4670, RM-4720, RM-4770,
  RM-4820, RM-4870, RM-4920, RM-4970 (20)
- D34 (w-c, all except prior-counted C12/C13/C19):
  RM-4034, RM-4084, RM-4134, RM-4184, RM-4234, RM-4284,
  RM-4334, RM-4384, RM-4434, RM-4484, RM-4534, RM-4684,
  RM-4734, RM-4784, RM-4834, RM-4884, RM-4984 (17)
- D35 (w-c, all except prior-counted C14/C19): RM-4035,
  RM-4085, RM-4135, RM-4185, RM-4235, RM-4285, RM-4335,
  RM-4385, RM-4435, RM-4485, RM-4535, RM-4585, RM-4635,
  RM-4735, RM-4785, RM-4835, RM-4885, RM-4985 (18)

If promoted: 3,461 + 75 = 3,536/10,000. Domain C then
stands at 264 + 75 = 339/1,000 counted.

## Counted zero: 661 cells

h-cdef C slice zeroed 20: D27 ×20 (RM-4027, RM-4077, …,
RM-4977 — every workstream's D27 cell).

w-c zeroed 641: external-surface D30/D32/D36/D42/D47/D50
×20 each (120); invented-surface D04/D05/D06/D07/D29 ×20
each (100) plus D45/D46/D41/D28 ×20 each (80);
template-fed generic engines D08/D13(×15)/D14/D16/D17/
D18/D19/D31/D33/D37/D38/D39/D40/D43/D44/D48 ×20 each
except D13 (315); D12 ×18 (no measured samples; C19/C20
blocked-human); D23 table-only ×8 (blocked-human).
120 + 180 + 315 + 18 + 8 = 641. Exact zeroed RM ids are
the w-c per-workstream tables in `docs/mega/w-c-cells.md`
minus the 35 counted above; the catalog validator keeps
the sets disjoint and complete.

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 ×20 — named owner, support path and
  escalation per workstream plus a drilled runbook
  (`owner_person` is `None`; role strings do not count);
  D12 C19/C20 — measured samples on the user's Vega 7 /
  real browsers (software samples are rejected in code);
  D23 table-only ×8 (C07/C12/C13/C14/C17/C18/C19/C20) —
  human image verdict on hardware, approval bound to the
  judged table hash.
- Blocked-external: D30 ×20 real browser/web host
  adoption; D32 ×20 real distributed worker
  dispatch/transport; D36 ×20 telemetry sender + consent
  wiring; D42 ×20 real DCC exchange (glTF/USD/Blender;
  Blender absent on CI runner); D47 ×20 signing keys /
  tagged-release gate proof.
- Partial, adopt-then-recount: w-c surfaces mapped to the
  real session registry / RMScript builtins / registered
  MCP tools / shipped CLI verbs / mounted editor panels
  (D04–D08/D29); governance engines fed real render state
  (scene graph, materials, passes) instead of the amount
  map and enforced in the command path (D13/D14/D16–D19/
  D33/D37–D40/D43/D44/D48); `write_c_domain` algorithms
  adopted into the renderer (D31/D48); D12 ×16 fed
  measured, provenance-labelled software samples in CI
  (Phase G bench shape); D17 label packs mounted +
  screen-reader verdict; D27 user-runnable tutorial
  artifact; D28 real preset content; D41 hooks executed
  through the plugin runtime; D45 pinning the real
  registry surface; D46 deprecating a real API with
  shipped warnings.
- Limits on counted cells, stated plainly: D15/D20 run
  over the golden-producer rows in CI (hashes generated
  in-test at the CI commit, not archived/signed proof);
  D20's legacy schema-0 records are constructed from the
  current rows in-test — the format and hash-binding are
  real, but no archived schema-0 artifact from a past
  release is migrated. D34/D35 are authored plans/settings
  executed and checked in CI, not yet enforced in backend
  selection or render settings; no counted cell claims
  live host enforcement, GPU performance, or visual
  quality. Software-labelled numbers only; C19/C20
  hardware proof remains the user's Vega 7 / browsers.
