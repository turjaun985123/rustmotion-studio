# Phase G writer 2 — Evidence, domains C+D remaining + measured bench/golden judging

Branch `mega/g-cd` off main `0503e37` (Phase F ledger,
2,615/10,000). Companion to `g-cd-cells.md` (explicit claimed
cells, honest range 121..=240). Read first:
`analysis/plan-3/00-dimensions.md`, `PROGRAM_STATUS.md` Phase
B–F counting, `docs/mega/f-cd-*.md`, `e-cd-*.md`,
`render-cells.md`, `rig-cells.md`.

## What this pack adds

Phase F executed all 40 golden producers and defined the
bench judge input, but recorded no hash and fed the judge no
measured sample — so table-only D23 (8) and D12 (6) counted
zero, and D15/D20/D22/D24/D27/D49 remained partial for every
C/D workstream. This pack adds the missing machinery, new
files only:

| File | Contents |
| --- | --- |
| `crates/rm-render/src/evidence3_cd_golden.rs` | Golden hash recording model over the 31 render-side producer rows (20 C + 11 D sim): versioned manifest, serialize/parse with integrity hash, judge (Match/Drift/Invalid), update gate, legacy schema-0 migration, seeded property sweeps, executable tutorials, integration report, claim accounting (187) |
| `crates/rm-render/src/evidence3_cd_bench.rs` | Measured bench sample generation from 5 deterministic workloads (C09 culling, C10 instancing, D15 physics, D16 cloth, D18 cache replay), software label enforced, identity/provenance validation, judge + report lines, property sweep, CI design |
| `crates/rm-animation/src/evidence3_cd_rig.rs` | Mirror for the 9 rm-animation producers (D05, D08–D14, D19): same manifest format/model, property sweeps, tutorials, integration report, D14 crowd measured bench generation + judge, claim accounting (53) |

Claimed after CI: **240 cells** (C 122 + D 118), honest range
121..=240 after the D15/D20/D27 adjudications in
`g-cd-cells.md`. **Closed by this pack: 0.** Nothing wired,
nothing compiled or tested locally (workspace law), no hash
recorded, no perf number stated.

## Golden hash recording model

`record_cd3_manifest(rows, commit, environment)` turns
producer rows into records of `ws id hash canonical_len
table_only` — canonical strings are never stored (hash +
length only), PNGs never enter. The text form is a header
(`schema=1 producer=2 commit=… env=…`), one record per line
sorted by producer id, and a trailing `# manifest-hash` FNV
over all preceding bytes, so truncation and hand-edits fail
at parse time. `judge_cd3_manifest` is order-insensitive and
names changed/missing/extra producer ids on Drift.
`validate_cd3_golden_update` encodes the proof_golden
discipline as code: reason (≥10 chars) + reviewer always,
second distinct reviewer when >25% of records change — the
initial 40-record recording is therefore a large jump needing
two reviewers, stated in the integration report rather than
hidden. Legacy schema-0 lines (`ws id hash`) parse and
migrate (producer=1, length unknown, judged on hashes), which
is the D20 migration fixture; schema >1 is rejected.
Counting provenance requires a hex-SHA commit, so placeholder
commits in unit tests can never be counted as recorded proof.

Table-only records (C07/C12/C13/C14/C17/C18/C19/C20) carry
`table_only=1`; judging them proves the table hash only.
Their D23 image/frame cells stay uncounted until
human/hardware verdicts — recording does not launder them.

Property sweeps (D24, seeded LCG, bounded): round-trip
Match, shuffled-record Match, every single-hash flip Drifts
naming exactly that producer, truncation/hand-edit never
parse, duplicates Invalid, legacy migration Match. Tutorials
(D27) execute produce→record→serialize→parse→judge per
workstream in CI; they are not new-user walkthroughs and the
cells doc prices that in. Integration reports (D22/D49) are
the agent-readable artifact text the integrator archives.

## Measured bench sample generation (labelled software)

Each workload is a fixed seeded computation over a real
symbol, timed iteration by iteration with `Instant`; warmup
samples head the vector and are discarded by the judge;
output hash is recorded per sample so hash stability gates on
real output. Aggregates are impossible by construction
(`sample_kind="per-frame"`, one sample per iteration).

| Case | WS | Workload (deterministic) | D12 |
| --- | --- | --- | --- |
| `c09-culling-large-scene` | C09 | `cull_items`, 2048 seeded AABBs | new claim |
| `c10-instancing-draws` | C10 | `plan_instancing`+`draw_call_savings`, 2048 seeded draws | new claim |
| `d15-physics-step` | D15 | `step_bodies` ×30, 24 spheres + plane, fresh state/sample | strengthening |
| `d16-cloth-tier` | D16 | `PackCloth` 10×10, step ×8 Review, fresh cloth/sample | strengthening |
| `d18-cache-replay` | D18 | cache build 90×32 + verify + resume + sample | new claim |
| `d14-crowd-agents` | D14 | `generate_crowd` 1024 + `crowd_budget` (rm-animation) | strengthening |

Budgets are Phase E `CD_PERF_CASES` (p95/RSS/hash gates);
this pack invents none. Identity is caller/CI supplied:
`cd3_identity_from_env` reads commit from `GITHUB_SHA` /
`RM_GIT_COMMIT`, CPU from `RM_BENCH_CPU`, peak RSS from
`/proc/self/status` VmHWM; missing values stay visibly
unknown. `provenance_ready` requires hex commit, named CPU,
measured RSS > 0, software label, ≥30 measured samples and a
stable output hash; `d12_countable` additionally requires a
Pass verdict on a new-claim case. A hardware adapter name is
rejected at generation — CPU workloads must be labelled
software, and C19/C20 have no workload here at all
(hardware-gated, blocked on the user's Vega 7 PC / real
browsers). Tests assert shape/label/hash stability, never
Pass, so runner load cannot flake the gate; counting reads
the archived CI report.

## CI design (integrator executes; no workflow edit here)

Golden: declare the three modules; existing
`cargo test --workspace --locked` runs producers, manifest
judging, sweeps, tutorials and bench generation. Recording
leg archives integration reports + manifest text (commit =
`GITHUB_SHA`) as CI artifacts and records the 40 hashes in
the Phase G ledger; later Drift blocks unless the update
gate passes in the same commit.

Bench counting leg (exact env contract in
`CD3_CI_BENCH_STEPS`): set `RM_BENCH_CPU` from
`/proc/cpuinfo`, generate warmup=5/measured=60 per case,
judge, archive `report_lines`. D12 counts only on
provenance_ready + Pass; Fail counts zero and is reported —
workload size/seed are fixture identity, changing them is a
golden-style update, not a silent retune. Every report line
carries the software label ("not GPU performance").

## Integrator checklist

1. Declare `evidence3_cd_golden` + `evidence3_cd_bench` in
   rm-render `lib.rs`, `evidence3_cd_rig` in rm-animation
   `lib.rs`. No cross-crate dependency added.
2. CI fmt/clippy/test; fix fallout in one round; report
   verdict. Watch: `Box<dyn FnMut>` workload closures,
   `std::hint::black_box`, `/proc` RSS read (Linux CI; `None`
   elsewhere by design), bench generation time in debug tests
   (5 cases + D14, 32 iterations each, bounded).
3. Archive recording + bench reports; record 40 hashes;
   adjudicate 121..=240 conservatively; count D12 only on
   archived Pass with ready provenance.
4. Blocked-human unchanged: table-only D23 look verdicts
   (8), C19/C20 hardware D12, named D50 owners ×40.
