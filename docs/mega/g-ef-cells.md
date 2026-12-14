# Phase G writer 3 — E+F remaining + D06/D17/D30 cell-grade

Branch `mega/g-ef` off main `0503e37` (2,615/10,000). New
files only; no local builds/tests (CI is judge). Status:
**code-exists, unverified** until integrator wiring + CI
green. **0 newly closed by this branch alone.**

## Files

| File | Covers |
| --- | --- |
| `docs/mega/g-ef-evidence.md` | Ledger math, claimed proof, 40-row per-WS table, blockers for the 1,252 still-uncounted cells |
| `editor/src/evidence3EfCells.ts` + test | D06/D17/D30 cell-grade records: 120 separated proof records, 48-env tier matrix, audit, promotion math |
| `editor/src/evidence3EfRemaining.ts` + test | Remaining tranche D13/D15/D16/D20/D24/D34/D36/D44 logic + per-WS profiles + uncounted blockers |
| `crates/rm-web/src/evidence3_ef_cells.rs` | Rust mirror (integrator adds `pub mod`); D17 BN/keyboard proof is TS-only, stated in-file |
| `crates/rm-web/src/evidence3_ef_remaining.rs` | Rust mirror of tranche logic + profiles |
| `docs/mega/g-ef-cells.md` | This map |

## Claimed honest (pending wiring + CI)

- D06/D17/D30: **120 cells claimed pending**, separated per
  dimension (Phase F counted 40 joint mounted instances).
  **Net +80 if promoted** — the 40 instances must be retired,
  never counted on top. Screen-reader/real-display/mobile/XR
  verdicts are the user's; F02 pixels, F16 device unclaimed.
- Remaining tranche: **320 cells claimed pending**
  (D13 memory budget, D15 provenance chain, D16 status
  snapshot, D20 v2->v3 migration, D24 seeded property sweep,
  D34 low-resource loss plan, D36 opt-in telemetry, D44
  privacy/redaction — x40), proof = the pure logic + tests
  in this slice, driven by per-workstream profiles.
- Still uncounted: **1,252 cells** (31 dims x40 with named
  blockers + D02's 12 catalog-only schemas). No measured
  D12, goldens D23, hardware, release/acceptance, named D50
  owners, or click-tested D27 claimed.
- No double count: dimension accounting audits to 50 unique
  (prior counted 7 + D02 partial + surface 3 + claimed G 8 +
  uncounted 31) in both TS and Rust.

## Integrator wiring

1. `crates/rm-web/src/lib.rs`: `pub mod evidence3_ef_cells;
   pub mod evidence3_ef_remaining;`
2. Optionally surface `allCellEvidence()`/`statusSnapshot()`
   in the Packs tab beside `EfSurfacePanel`.
3. CI green, then per-dimension ledger promotion only for
   wired cells; retire the 40 joint instances if the 120
   D06/D17/D30 cells are promoted (net +400 total if the
   whole slice promotes: 2,615 -> 3,015).
