# Phase H writer 3 — C+D+E+F remaining enforcement evidence

Branch `mega/h-cdef` off main `84f89c2` (Phase G ledger,
2,917/10,000). New files only; no local builds/tests —
CI is the judge. Status: **code-exists, unverified**,
0 cells closed by this branch alone. Claimed pending
integrator wiring + green CI: **292 cells** (honest
range 0..=292, see `h-cdef-cells.md`).

## What Phase G zeroed, and the answer here

Phase G audit (`PROGRAM_STATUS.md`): E+F
D13/D15/D16/D20/D36/D44 x40 were "generic models with
per-workstream profile constants, not enforced or
executed on the real surface; D36 has no transport";
C+D D15/D20 were "manifest-generic, not per-workstream
proof", D27 "generic produce/record/judge steps, not
new-user walkthroughs"; table-only D23 x8 had only a
recorded table hash. This slice answers each point with
enforcement over real data, and claims nothing it does
not execute:

| Objection | Enforcement here |
| --- | --- |
| E+F models not on real surface | `SurfaceGate` wraps the real `resolve_surface` plan + catalog row; every dimension acts on that concrete plan (below) |
| D36 no transport | Bounded opt-in queue + explicit sink flush with retry/retention and drop counting. Local transport interface only — no network collector claimed |
| C+D D15/D20 manifest-generic | Provenance chained per producer row (ws/id/actual hash/length/table flag); migration per record, legacy hash must equal the produced hash |
| D27 generic steps | Tutorial executes each workstream's own producer/plan and reports measured steps naming its producer/panel; all 40 E+F + 31 C+D in tests |
| Table D23 hash only | Judging model: countable only on table match + named reviewer + distinct image hash + `hardware:` environment + approval bound to judged table hash. All real CI cases Pending, countable=false; 8 cells stay unclaimed |

## Files

| File | Covers |
| --- | --- |
| `crates/rm-web/src/proof_cdef_enforce.rs` | E+F gate (Rust): D13/D15/D20/D36/D44 over `resolve_surface`, audit, executed tutorial, claim accounting (200) |
| `editor/src/proofCdefEnforce.ts` + test | Editor mirror of the gate, audit, tutorial |
| `crates/rm-render/src/proof_cdef_cd.rs` | C+D D15 provenance, D20 migration, D27 tutorial (31 WS, 92 cells), table-D23 judging model (8, unclaimed) |
| `docs/mega/h-cdef-cells.md` | Per-workstream claimed-cell tables + wiring |
| `docs/mega/h-cdef-evidence.md` | This file |

## E+F enforcement, dimension by dimension

One call, `enforce_surface(ws, env, actor, extra_bytes,
duration, raw_record)`, in order:

1. **Real plan first.** Unknown workstream is denied
   (`EF_H_UNKNOWN_WORKSTREAM`) with zero side effects.
   Otherwise `plan_canonical` serializes the actual
   `resolve_surface` outcome (mount/code/panel/role/dir/
   motion/fallback) with the catalog row (title, subject,
   refs, editable) and environment. Two workstreams
   never share a canonical string; tests assert E01
   carries Viewport/packViewport and F20 its own title.
2. **D13 memory budget.** Payload = canonical length +
   caller state bytes, admitted against the workstream
   budget; over-budget is denied
   (`EF_H_BUDGET_EXCEEDED`), never cached, no telemetry.
   Admitted plans enter a bounded cache (40 entries /
   256 KiB per gate) keyed by ws|host|tier|lang.
3. **D20 migration before admission.** The workstream's
   D20 record migrates v2 -> v3 through catalog cell
   math and is hash-bound to the plan; future version or
   wrong cell rejects (tested directly).
4. **D15 provenance.** Admitted and denied calls append
   to a hash chain whose input hash is over the actual
   plan (denials chain a denied marker). Tamper/reorder
   detection is tested; the audit verifies an 80-record
   chain (40 WS x editor host + sessionless browser).
5. **D36 telemetry.** Event exists only under opt-in,
   carries profile event name + coarse outcome from the
   real mount + duration bucket, enters a 128-cap queue
   (oldest drop, counted), and leaves only via
   `flush_telemetry(sink)`; sink-rejected events stay
   queued (retry tested, no double delivery). Opt-out
   gate: queue provably empty after enforcement.
6. **D44 privacy.** Export is allowlist-redacted per
   privacy class, then identity fields (ws/code/cell)
   are overwritten with real plan/catalog values — a
   forged `ws`/`code`/`cell` or secret keys
   (`scriptSource`, `path`, `sceneText`) never leave
   (tested). Retention/deletion policy remains the
   Phase G profile data; this slice enforces the
   redaction leg on the surface.

Audit (`audit_cdef_enforcement`, Rust + TS): all 40
workstreams enforced in the editor host (all panel) and
a sessionless BN browser (editable surfaces degrade to
readonly/blocked through the same gate — enforcement
does not bypass surface rules), cache bounded,
provenance verifies, 80 telemetry events queued, 200
claimed cells unique.

Executed tutorial (`run_ef_tutorial`, all 40 in tests):
resolve in editor host -> D13 admit/cache -> D15 chain
verifies -> D20 migrate -> D36 flush to local sink ->
D44 redaction -> over-budget denial -> opt-out silence.
8 measured steps per workstream.

## C+D per-workstream proof (31 render-side WS)

- **D15**: `producer_provenance` chains all 31 real
  producer rows; each record binds ws, producer id,
  actual golden hash, canonical length and table-only
  flag. Verification against fresh rows catches
  substitution of any single row, tamper and reorder
  (tested). No two records share a hash.
- **D20**: `migrate_producer_record` migrates a legacy
  schema-0 record only if its stated hash equals the
  produced row's hash — migration cannot invent/repair
  data; canonical length is recovered from the row and
  flagged. Whole-manifest leg: legacy text for all 31
  migrates, upgrades to schema 1, serialize/parse/judge
  Match; a forged legacy hash fails (tested). Future
  schemas rejected. D01 D20 excluded (Phase B counted).
- **D27**: `run_cd_tutorial(ws)` executes that
  workstream's own row: produce (hash = FNV of canonical
  checked), record/serialize/parse (hash+length stored),
  judge Match, tamper -> Drift, provenance verify,
  legacy migration; table-only workstreams add the
  pending-D23 step. 31/31 in tests; rig-side D05
  correctly errors here (outside this writer's paths).
- **Table D23 model**: `judge_table_golden` +
  `judge_all_table_pending`. Approval requires named
  reviewer, 16-hex image hash distinct from the table
  hash, `hardware:` environment label (the CI software
  label is explicitly invalid, tested), and
  `judged_table_hash` equal to the recorded table hash
  (stale approvals invalid). A well-formed hardware
  approval is countable *in the model* (tested as model
  behaviour); no such verdict exists, so the 8 cells
  remain unclaimed pending the user's hardware/human
  verdict.

## Counting

- E+F: D13/D15/D20/D36/D44 x40 = **200**.
- C+D: D15 x31 + D20 x30 + D27 x31 = **92**.
- Total claimed pending wiring + CI: **292**.
  2,917 + 292 = 3,209/10,000 if fully promoted.
- Honest range **0..=292**: the gate must be mounted in
  the live surface path (panel/host check), not merely
  merged and unit-tested, or the Phase G objection
  ("not enforced on the real surface") still applies
  and the count is 0. D36's network leg, D16, rig-side
  D15/D20/D27 (9 WS), table D23 (8) and D50 remain
  unclaimed with named blockers in the cells doc.

## Integrator wiring

1. `pub mod proof_cdef_enforce;` in rm-web `lib.rs`;
   `pub mod proof_cdef_cd;` in rm-render `lib.rs`.
2. Route EfSurfacePanel/host-check surface resolution
   through `SurfaceGate` (one gate per host, opt-in from
   the real consent setting, sink = chosen local/host
   transport) and archive audit/tutorial report lines.
3. CI green (fmt/clippy/test, vitest) on the exact
   commit; adjudicate conservatively; no counted cell
   overlaps, nothing to retire.
