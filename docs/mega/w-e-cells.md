# Write-all domain E — Editor/HCI remaining cells (RM-6001..7000)

Branch `mega/w-e` off `origin/main` (`84f89c2`, 2,917/10,000).
**Write-only slice: code-exists, unverified.** No local build,
lint or test was run (workspace law: GitHub Actions CI is the
judge, in the later fix phase). Nothing here counts, closes or
promotes any cell; ledger movement belongs to the integrator
after wiring + CI green. No `PROGRAM_STATUS.md` edit, no main
edit, no existing file edited — new files only.

## What was remaining

Read first: `docs/mega/editor-cells.md` (pack logic E01–E20),
`docs/mega/e-ef-cells.md` / `e-ef-evidence.md` (Phase E),
`f-ef-cells.md` (Phase F), `g-ef-cells.md` /
`g-ef-evidence.md` (Phase G). Counted on main for domain E
before this slice: D01/D03/D06/D09/D10/D11/D13/D15/D16/D17/
D20/D21/D24/D26/D30/D34/D36/D44 in full (18 dims), D02 partial
(catalog-only schema names excluded). Remaining: **31 dims ×
E01..E20 = 620 cells**, plus D02 for all 20 workstreams.
This slice writes logic + tests for all **32 × 20 = 640**
cells. Cell math: `6001 + (WS-1)*50 + (dim-1)`
(E01 D02 = RM-6002 … E20 D50 = RM-7000), audited in
`writeECatalog.test.ts` (640 unique, in range, disjoint from
the 18 prior-counted dims; 18 + 32 = 50).

## Files (new only)

| File | Dims | Logic |
| --- | --- | --- |
| `editor/src/writeECatalog.ts` + test | D02 | 20 concrete WS profiles (slug/entity/schema/fields/command/script binding/formats/preset/capability/budget/owner role/runbook), remaining-dim catalog with proof + still-owed per dim, cell math, FNV-1a hash, stable JSON, versioned schema descriptor + record validator, completeness audit |
| `editor/src/writeECommands.ts` + test | D04 D05 D07 D29 | Typed inspect/apply command spec, request validation (stale version, inspect-patch, unknown field) with inverse-patch plan; RMScript binding (write/read/none — E10/E13/E20 correctly none) + call/capability validation; MCP tool schema + approval evaluation; CLI argv parse + JSON/human result rendering |
| `editor/src/writeEExchange.ts` + test | D08 D32 D33 D42 D43 | Import/export round-trip plan with per-format loss report + preserved-field verification; worker chunk/lease/retry plan with fencing generations; cache key/invalidation + bounded streaming batches; DCC mapping with per-field loss class; asset identity/hash/relink/license validation + deterministic relink |
| `editor/src/writeEGovern.ts` + test | D14 D28 D37 D38 D41 D45 D46 D47 D50 | Deny-by-default capability check; preset instantiation/validation; cost estimate vs budget/cap; destructive/expensive/external approval gate; plugin hook boundary validation; API contract + breaking/additive classification; deprecation window/removal policy; release-gate checklist; owner role + runbook + escalation |
| `editor/src/writeERecovery.ts` + test | D18 D19 D27 D39 D40 D48 | Journal replay/undo/verify; semantic diff + three-way merge with conflicts; tutorial step runner (ordered, gap-blocking); snapshot manifest + restore corruption detection; version vectors (dominates/concurrent/stale-rejection/merge); acceptance scenario + evaluation |
| `editor/src/writeEProof.ts` + test | D12 D22 D23 D25 D31 D35 D49 | Perf budget judge (unmeasured = undecidable, never pass); integration scenario spec/evaluation; golden manifest + hash compare (image goldens flag human verdict); CI gate spec/evaluation; native/browser/headless decision; quality-tier plans with named losses; hash-chained proof manifest (unsigned, honestly) |
| `docs/mega/w-e-cells.md` | — | This map |

Every test loops all 20 workstreams, so each of the 640 cells
has an exercised code path, plus edge cases (stale writes,
ambiguous relink, merge conflicts, corrupt restore, tampered
proof chain, over-cap cost, removed deprecations).

## Per-workstream anchors

Profiles are concrete, not templated filler: e.g. E01
Viewport `viewport_apply`/`editor.viewport`, formats
json/png, budget 16 ms; E04 Timeline json/edl/otio, OTIO DCC;
E06 MaterialGraph MaterialX; E09 Script IDE read-only script
binding; E10/E13/E20 no RMScript binding by design; E16
json/po/xliff; E19 license-required asset pipeline. Full
table is `EDITOR_PROFILES` in `writeECatalog.ts`; schema
names/fields match the Phase E evidence catalog.

## Honest still-owed (per dimension, in catalog `stillOwed`)

Code here is the model/judge/plan layer. It does **not** claim:
measured D12 numbers (user hardware/browsers), produced D23
image goldens or look verdicts (human), D25 CI green, D27/D48
click-tested UI, D31 real-display Tauri verdict (user), D50
named person (human decision; role + runbook only), D49 signed
bundle, live session-registry audit (D04), RMScript/MCP/CLI
runtime wiring (D05/D07/D29), real file/host/CDN execution
(D08/D32/D33/D42/D43), or enforcement in the served surface
(D14/D37/D38/D41). Each dimension's exact remainder is in
`WRITE_E_DIMENSIONS[].stillOwed`.

## Integrator wiring (later fix phase)

1. No new dependencies; modules are pure TS, DOM-free, and
   import only `./writeECatalog`. Vitest picks up
   `writeE*.test.ts` by existing config; `tsc --noEmit`
   covers them via `src` include.
2. Optionally surface profiles/specs in the Packs tab beside
   `EfSurfacePanel`; cross-check D04 commands against the live
   session registry before claiming session coverage.
3. CI green on the merged commit, then per-dimension ledger
   promotion only for cells actually wired/proven — never
   double-count the 18 prior dims or D02 cells already counted.
