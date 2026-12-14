# Domain D fix-phase audit — Rig/Anim/Sim RM-5001..6000

Branch `fix/domain-d` (from `origin/main` 785f29d, counted
3,536/10,000), merging `origin/mega/w-d` (69928ae, 699
written cells, 679 claimed code-exists + D50 x20 unclaimed).
The Phase H D slice of `proof_cdef_cd` (merged and wired in
Domain C, left uncounted there) is audited here: D15/D20/D27
for the 11 render-side D workstreams (D01, D02, D03, D04,
D06, D07, D15, D16, D17, D18, D20 — the character/sim
producers in `evidence2_cd_sim`; the 9 rm-animation rig
workstreams D05, D08–D14, D19 are outside that module),
32 claimed cells.

Wiring: the 20 `write_d_*` modules are declared in
`crates/rm-character/src/lib.rs` (d01/d02/d03/d04/d06/d07),
`crates/rm-animation/src/lib.rs`
(d05/d08/d09/d10/d11/d12/d13/d14/d19) and
`crates/rm-core/src/lib.rs` (d15/d16/d17/d18/d20), plus
`domain_d_registry` in rm-character (the one crate already
depending on both rm-core and rm-animation) exposing the
executed partition and every workstream's D34 fallback plan
and D35 quality tiers, with distinctness/monotonicity
validation in CI. It invents no CLI, session, MCP, web,
distributed, telemetry, DCC or release surface.
`PROGRAM_STATUS.md` ledger total is NOT edited here; the
coordinator promotes cells from this audit after CI green.

## Partition / overlaps resolved

- Prior-counted 301 (Phases B/E/F/G union per
  `docs/mega/w-d-cells.md`) + w-d written 699 = 1,000
  exactly. The per-workstream dimension lists in
  `w-d-cells.md` were verified mechanically (dimension
  count = RM-id count = stated count per workstream, 699
  total), and `domain_d_registry` enforces the same
  partition from the modules' `REMAINING_DIMENSIONS` in CI.
- h-cdef D slice overlap: all 32 claimed RM ids are inside
  the 699 w-d written cells. w-d rewrote D15 and D27 for
  all 20 workstreams and D20 for 19 (all but D01, whose
  D20 cell was prior-counted in Phase B — exactly the cell
  `proof_cdef_cd` also excludes). The h slice therefore
  adds no new cell to the partition; it is stronger
  evidence for 32 already-written cells, deduplicated, no
  double count. Candidate pool for newly-countable D cells
  is the 699 written cells, not 699 + 32.
- Blocked-human inside the 699: D50 x20 (`owner_person:
  None` in every module by design). No D23 cell is in the
  699 (golden fixtures were prior-counted or, for the 8
  table-only C workstreams, are not Domain D cells); the
  table-only judging model in `proof_cdef_cd` claims no D
  cell. D12 hardware legs remain the user's verdict (see
  below).
- Claimed vs written: w-d claimed 679 code-exists; this
  audit counts 58 of the 699 written cells (below).

## Counting rule (Phase G / Domain A / B / C precedent)

Generic envelope / profile-pin / invented-surface /
external-model evidence counts zero. A cell counts only
where a real per-workstream type, producer, plan or
dimension-true artifact is executed by a CI test.
External-surface dimensions count zero unless the real
surface executes: no browser (D30), no worker dispatch
(D32), no telemetry transport (D36), no DCC exchange
(D42), no release pipeline (D47), no named owner (D50).
D27 counts zero without a user-runnable tutorial artifact;
D17 zero unmounted; D12 only with measured,
provenance-labelled software numbers (hardware legs
blocked on the user's machine); D23 table-only blocked
without a human/hardware image verdict. Downgraded cells
are partial/written, not deleted: the code stays wired and
CI-tested as infrastructure and can be re-audited when the
real surface adopts it.

Decisive audit finding, verified against the code: the 20
w-d files (~1,370 lines each) are one template. After
normalising string and numeric literals, ~787 of ~840
distinct lines are shared with the first file in every
other file. Each module is self-contained (`std` + serde,
no `crate::` references — the only `crate::` occurrences
are in doc comments), and its subject is an invented
record type (`SkeletonRecord`, `SkinningRecord`, …) whose
state is `fields: BTreeMap<String, String>` with authored
required-field names. No real rig/anim/sim type
(`pack_skeleton`, `pack_skinning`, the rm-animation
`unified` types, `sim_pack_*`, …) is executed anywhere in
the pack. The command names (`rename_bone`,
`inspect_skeleton`, …) occur nowhere outside `write_d_*`:
none is in rm-session's `COMMAND_REGISTRY`, the RMScript
examples (`skeleton_rename(hero, …)`) are not shipped
builtins, the MCP tools (`d01_rename_bone`, …) are derived
name strings registered nowhere, the CLI verb
(`rustmotion d02 <command>`) is not a shipped `rm-cli`
command, and the editor panels are unmounted descriptors.
The governance engines (provenance chain, journal/undo,
diff/merge3, bounded cache, snapshot, capability gate,
approval threshold, asset identity, redaction, compat /
deprecation models) are real implementations fed template
state — the invented field map — exactly the w-b/w-c shape
that counted zero. The acceptance probe computes a domain
quantity from fixture constants (segment lengths and
angles in-code), not from real rig state, so D48 does not
count by relabelling either.

What does count from w-d is the two dimension-true plan
artifacts, following the Domain C w-c D34/D35 precedent:
D34 per-workstream authored named losses (all 20 loss sets
distinct, e.g. D02 "LBS instead of dual-quaternion,
influences capped at 2", D16 "bend constraints dropped,
hair strands halved") with a scale plan executed for all
20 in CI through `domain_d_registry`, and D35
preview/review/final/archival quality tiers with a
per-workstream tier parameter (all 20 distinct:
`fk_rate_hz`, `influences`, `solver_iterations`,
`particle_cap`, …), authored values and
non-decreasing budget multipliers (archival above preview
in every workstream; 9 workstreams plateau at one step,
e.g. D03 final/archival both x4), likewise executed and
validated for all 20 in CI. D14's D34 cell and D14/D16's
D35 cells were prior-counted and are not rewritten or
recounted; the registry still executes those plans as
strengthening evidence.

From h-cdef, D15 and D20 answer the Phase G
"manifest-generic" objection on the real producer rows,
exactly as counted for Domain C: D15 chains provenance per
producer record binding that workstream's actual golden
hash, canonical length, id and table-only flag
(substitution/tamper/reorder detected, hashes distinct per
workstream); D20 migrates each record of the real, shipped
golden-manifest format (schema 0 → 1) only when its stated
hash equals the produced row's hash, recovering canonical
length from the row and rejecting future schemas. That
counts D15 x11 and D20 x10. The w-d D15/D20 code for the
same cells (hash chain / field rename over the invented
field map) would count zero on its own; the cells count
once, on the h-cdef evidence. For the 9 rig workstreams
with no h-cdef producer slice, w-d's template-fed D15/D20
counts zero. D27 counts zero for all 20: `run_cd_tutorial`
executes in tests over the real producer and w-d validates
tutorial steps against its invented command table, but no
user-runnable tutorial artifact exists — Domain A/B/C D27
precedent.

## Per-dimension audited table

Written = w-d written cells for the dimension (the 699).
h claimed is the h-cdef D slice, all inside Written.

| Dimension | h claimed | Written | Newly countable | Reason where downgraded |
| --- | ---: | ---: | ---: | --- |
| D04 Command/session API | 0 | 20 | 0 | Invented command names validated against an invented field map; none in the session registry — invented-surface, zero (Domain B/C D04 precedent). |
| D05 RMScript API | 0 | 19 | 0 | Script-fn name/capability/example strings; no shipped builtin executes — zero. |
| D06 Editor surface | 0 | 19 | 0 | Unmounted panel descriptors with authored controls/shortcuts — zero. |
| D07 Agent/MCP tool | 0 | 20 | 0 | `dXX_<command>` name strings derived from the invented command table; no tool registered or dispatched — zero. |
| D08 Import/export | 0 | 17 | 0 | Format names + lossy-feature strings with a loss report over caller-supplied feature names; no glTF/FBX/USD parsing or round-trip of a real type — generic envelope, zero. |
| D12 Performance budget | 0 | 12 | 0 | Budget constants + p95 judge only; test samples are fabricated (`[1, 2, 3]`), no measured sample fed. Partial until measured, provenance-labelled software samples are fed in CI (Phase G bench shape); hardware legs blocked on the user's Vega 7 / real display. No software number is claimed here. |
| D13 Memory budget | 0 | 14 | 0 | Per-unit byte constants against a caller cap; no real allocation measured, rig/anim/sim code never allocates through it — profile-pin, zero. |
| D14 Security/capability | 0 | 19 | 0 | Generic `admin/export/read/write` capability strings gating invented commands; no real capability type executes — zero. |
| D15 Audit/provenance | 11 | 20 | 11 | h-cdef per-producer provenance chain over each render-side workstream's real golden row (hash/length/id/table flag), tamper/substitution/reorder detected in CI; counted x11. The 9 rig workstreams have only w-d's hash chain over the invented field map — generic envelope, zero. |
| D16 Observability | 0 | 14 | 0 | Metric names/counters derived from the template; nothing emits or is scraped — profile-pin, zero. |
| D17 Accessibility/localization | 0 | 19 | 0 | EN/BN panel labels + focus/RTL descriptors unmounted in any editor surface — Phase F/Domain A/C D17 precedent, zero. |
| D18 Undo/recovery | 0 | 18 | 0 | Edit inverse/apply over the invented field map — generic envelope, zero. |
| D19 Collaboration/diff | 0 | 20 | 0 | Diff/merge3 over invented field maps, not real scene/rig state — zero. |
| D20 Versioning/migration | 10 | 19 | 10 | h-cdef per-record schema 0→1 migration of the real golden-manifest format, hash-bound to each produced row, future schemas rejected; counted x10 (D01 prior-counted). The 9 rig workstreams have only w-d's invented field-rename migration with no old fixture — Domain A/B D20 precedent, zero. |
| D27 Tutorial/example | 11 | 20 | 0 | h-cdef tutorial executes in tests over the real producer; w-d validates steps against the invented command table. No user-runnable tutorial artifact — Domain A/B/C D27 precedent, zero. |
| D28 Template/preset | 0 | 15 | 0 | Template record of invented field values (`hero_mesh`, `w-v2`, …) with no reusable content adopted anywhere — Domain A/C D28 precedent, zero. |
| D29 CLI surface | 0 | 20 | 0 | Local `key=value` parser over the invented `rustmotion dXX …` verb; shipped CLI never executes — zero. |
| D30 Web runtime | 0 | 20 | 0 | Web tier label + named fallback string; no browser/web surface executed — blocked-external, zero. |
| D31 Native runtime | 0 | 20 | 0 | Native tier/assumption labels only; no rig/anim/sim runtime path adopts the pack — zero. |
| D32 Distributed worker | 0 | 20 | 0 | Chunk plan + lease decision model in-process; no worker dispatch/transport — blocked-external, zero. |
| D33 Cache/streaming | 0 | 19 | 0 | Generic bounded cache + prefix invalidation over invented keys — Domain B/C D33 precedent, zero. |
| D34 Low-resource fallback | 0 | 19 | 19 | Per-workstream authored named losses (20/20 distinct) + scale plan, executed and validated for all 20 in CI via `domain_d_registry`; counted (Domain C D34 precedent; D14 prior-counted; not yet enforced in any runtime). |
| D35 Quality tiers | 0 | 18 | 18 | Preview/review/final/archival settings, per-workstream tier parameter (20/20 distinct), non-decreasing budget multipliers with archival above preview, executed and validated for all 20 in CI; counted (Domain A/C D35 precedent; D14/D16 prior-counted; not yet wired into runtime settings). |
| D36 Opt-in telemetry | 0 | 20 | 0 | Allowlist + sanitization model; no transport or consent surface — blocked-external, zero. |
| D37 Cost controls | 0 | 20 | 0 | Authored credits-per-1000-units constant × tier multiplier; no real run measured — profile-pin, zero. |
| D38 Approval gates | 0 | 20 | 0 | Magnitude threshold + destructive-confirm flag never consulted in any real command path — zero. |
| D39 Backup/recovery | 0 | 20 | 0 | Checksummed snapshot/restore of the invented field map — generic envelope, zero. |
| D40 Concurrency | 0 | 20 | 0 | Stale-revision refusal over the invented record revision — generic, zero. |
| D41 Plugin boundary | 0 | 20 | 0 | Hook name string (`skeleton.on_bone_renamed`, …) + capability subset; no plugin executes — zero. |
| D42 Interop/DCC | 0 | 19 | 0 | DCC mapping/lossy-flag strings; no glTF/USD/Blender exchange executed — blocked-external, zero. |
| D43 Asset pipeline | 0 | 20 | 0 | Asset identity/hash/relink score over invented records — generic envelope, zero. |
| D44 Data privacy | 0 | 20 | 0 | Generic redaction/retention over authored sensitive-field names — zero. |
| D45 API compatibility | 0 | 20 | 0 | Compat check over the invented command specs and an invented API version — zero. |
| D46 Deprecation | 0 | 20 | 0 | Deprecation hint strings; no real deprecated API or shipped warning — zero. |
| D47 Release gate | 0 | 19 | 0 | Evidence-checklist model; no release pipeline executed — blocked-external, zero. |
| D48 Acceptance demo | 0 | 20 | 0 | Probe computes a quantity from fixture constants in-code, not from real rig/anim/sim state; steps are strings, no rendered demo — zero. |
| D50 Ownership/runbook | 0 | 20 | 0 | `owner_person: None` for every workstream by design — blocked-human, zero. |
| **Total** | **32** | **699** | **58** | 641 written cells count zero (below) |

## Newly countable: 58 cells

h-cdef D slice counted 21 of 32 claimed (D15 x11, D20
x10; D27 x11 zero), all deduplicated inside the w-d
written cells. w-d counted 37 of 699 written (D34 x19,
D35 x18). Exact counted RM cells:

- D15 (h-cdef, 11 render-side workstreams): RM-5015,
  RM-5065, RM-5115, RM-5165, RM-5265, RM-5315, RM-5715,
  RM-5765, RM-5815, RM-5865, RM-5965 (11)
- D20 (h-cdef, same minus prior-counted D01): RM-5070,
  RM-5120, RM-5170, RM-5270, RM-5320, RM-5720, RM-5770,
  RM-5820, RM-5870, RM-5970 (10)
- D34 (w-d, all except prior-counted D14): RM-5034,
  RM-5084, RM-5134, RM-5184, RM-5234, RM-5284, RM-5334,
  RM-5384, RM-5434, RM-5484, RM-5534, RM-5584, RM-5634,
  RM-5734, RM-5784, RM-5834, RM-5884, RM-5934, RM-5984 (19)
- D35 (w-d, all except prior-counted D14/D16): RM-5035,
  RM-5085, RM-5135, RM-5185, RM-5235, RM-5285, RM-5335,
  RM-5385, RM-5435, RM-5485, RM-5535, RM-5585, RM-5635,
  RM-5735, RM-5835, RM-5885, RM-5935, RM-5985 (18)

If promoted: 3,536 + 58 = 3,594/10,000. Domain D then
stands at 301 + 58 = 359/1,000 counted.

## Counted zero: 641 cells

Of the 699 written cells, 641 count zero: external-surface
D30/D32/D36/D50 x20 each + D42 x19 + D47 x19 (118);
invented-surface D04/D07/D29 x20 each + D05/D06 x19 each
(98) plus D28 x15 + D41/D45/D46 x20 each (75);
template-fed generic engines D08 x17, D13 x14, D14 x19,
D16 x14, D17 x19, D18 x18, D19 x20, D31 x20, D33 x19,
D37/D38/D39/D40/D43/D44/D48 x20 each (300); D12 x12 (no
measured samples); D15/D20 rig-side remainder x9 each
(18, w-d template evidence only); D27 x20 (no
user-runnable artifact, including the 11 h-cdef-claimed
cells RM-5027, RM-5077, RM-5127, RM-5177, RM-5277,
RM-5327, RM-5727, RM-5777, RM-5827, RM-5877, RM-5977).
118 + 98 + 75 + 300 + 12 + 18 + 20 = 641, and
641 + 58 counted = 699 written. Exact
zeroed RM ids are the w-d per-workstream tables in
`docs/mega/w-d-cells.md` minus the 58 counted above; the
registry validator keeps the written set complete and the
partition exact.

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 x20 — named owner, support path and
  escalation per workstream plus a drilled runbook
  (`owner_person` is `None`; role strings do not count);
  D12 hardware legs — measured samples on the user's
  Vega 7 / real display for any cell whose budget is a
  hardware claim; D23 table-only image verdicts are
  Domain C cells, not D, and stay blocked there.
- Blocked-external: D30 x20 real browser/web host
  adoption; D32 x20 real distributed worker
  dispatch/transport; D36 x20 telemetry sender + consent
  wiring; D42 x19 real DCC exchange (glTF/USD/Blender;
  Blender absent on CI runner); D47 x19 signing keys /
  tagged-release gate proof.
- Partial, adopt-then-recount: w-d surfaces mapped to the
  real session registry / RMScript builtins / registered
  MCP tools / shipped CLI verbs / mounted editor panels
  (D04–D08/D29); governance engines fed real rig/anim/sim
  types (`pack_*`, `unified`, `sim_pack_*`) instead of the
  invented field map and enforced in the command path
  (D13/D14/D16–D19/D33/D37–D40/D43/D44); D15/D20 for the 9
  rig workstreams via an h-cdef-style provenance/migration
  slice over the rm-animation producer rows
  (`evidence3_cd_rig`); D12 x12 fed measured,
  provenance-labelled software samples in CI (Phase G
  bench shape, software numbers labelled as software);
  D17 label packs mounted + screen-reader verdict; D27
  user-runnable tutorial artifact; D28 real preset
  content; D31/D48 pack algorithms adopted into the
  runtime / acceptance run on real state with a rendered
  demo; D41 hooks executed through the plugin runtime;
  D45 pinning the real registry surface; D46 deprecating a
  real API with shipped warnings.
- Limits on counted cells, stated plainly: D15/D20 run
  over the golden-producer rows in CI (hashes generated
  in-test at the CI commit, not archived/signed proof);
  D20's legacy schema-0 records are constructed from the
  current rows in-test — the format and hash-binding are
  real, but no archived schema-0 artifact from a past
  release is migrated. D34/D35 are authored plans/settings
  executed and validated in CI, not yet enforced in any
  runtime, backend selection or quality setting; no
  counted cell claims live host enforcement, GPU
  performance, or visual/animation quality. Software
  numbers only where labelled; hardware proof remains the
  user's Vega 7 / real display.
