# Adoption Wave 9 — A-H remainder (31 cells)

Base: counted 8,903/10,000 (Wave 8 ledger). This
wave implements exactly the 31 (a') cells the
Wave 8 shared-surface task left zero
(`adopt-shared-wave8.md`): D20 migration x19,
H D09 validation x6, H D21 unit tests x6.
Nothing counts until the coordinator applies the
wiring below and CI is green on the exact commit;
no local build/test was run (CI-only law),
`cargo fmt` the new Rust file before push.
If promoted in full: 8,903 + 31 = **8,934/10,000**.

No other A-H cell is CI-closable. After this wave
the A-H remainder is 346 = blocked-human 304 +
external 42 (classes (b)/(c) in
`remaining-pool-wave7.md`: D47 signing/tag, D23
image verdicts, D42 DCC/Blender, F16/F18
XR/streaming, hardware/display/a11y verdicts).
F16/F18 D20 (RM-7770, RM-7870) stay zero in that
pool; they are asserted zeroed in the module.

## H D09/D21 adjudication

The pool doc could not name the H D09 x6 / D21 x6
workstreams. They are derivable exactly:
`fix-h-audit.md` left 6 candidates in each
dimension because Phase B prior-counted 14
workstreams, and `trust-cells.md` (the Phase B
claimed list) carries D09 + D21 for exactly
H02/H03/H08/H09/H10/H11/H12/H13/H14/H15/H17/H18/
H19/H20. The complement in H01..H20 is
**H01/H04/H05/H06/H07/H16** — the workstreams
`trust-cells.md` itself lists as not claimed
there. The partition test asserts this complement
arithmetic; H02 (D09) and H03 (D21) are executed
as refused negative controls.

## Files (new only)

- `crates/rm-session/src/adopt_ah_wave9.rs` —
  scope tables, D20 migration executor, H D09
  validation, H D21 unit-test battery, tests.
  Subjects: Wave 6 `subject` producers (B/F/H)
  for D20, Wave 5 H subject collection for
  D09/D21.
- This doc, with the exact shared wiring.

## Counted: 31

- **D20 migration x19** — B RM-3070, 3320, 3470,
  3520, 3770, 3870 (B02/B07/B10/B11/B16/B18);
  F RM-7420, 7670, 7970 (F09/F14/F20);
  H RM-9170, 9270, 9320, 9420, 9570, 9720, 9770,
  9870, 9920, 9970 (H04/H06/H07/H09/H12/H15/H16/
  H18/H19/H20). Each case loads a shipped
  old-format project (spinning-cube v1,
  character-walk v2, fox-dialogue v3, or the
  format-v1/v2/v3 compatibility fixtures — all
  load-proven in earlier CI), executes the real
  `rm_core::Project::migrate_to_v4`, and proves
  name/fps/computed-duration/scene-count
  preservation, migrated validation, RON
  round-trip equality, migration idempotence and
  a workstream aspect predicate on the migrated
  project (asset-inventory hashes, characters,
  dialogue, Bangla language tag, fps/duration,
  objects, oldest-fixture recovery, …). The
  record is bound to the workstream subject
  digest. B aspect execution additionally runs
  each workstream's own RMScript subject on the
  opened v1 host with its exact expected output;
  F aspect execution loads the migrated RON into
  the shipped web runtime and evaluates a frame.
  Fixture reuse (spinning-cube x7, fox-dialogue
  x4, character-walk x3, format fixtures x5)
  follows the Wave 4 precedent: distinctness is
  carried by subject + executed aspect, asserted
  per domain. Templates are deliberately not
  used — their RON carries unsubstituted
  `{{variables}}` and is not a loadable old
  project as shipped.
- **H D09 validation x6** — RM-9009, 9159, 9209,
  9259, 9309, 9759 (H01/H04/H05/H06/H07/H16).
  The Wave 7 G13 shape: the workstream's real
  trust subject payload validates against its
  measured schema (`adopt_gh_wave5::schema_of` /
  `validate_schema`), with unit count and content
  digest recomputed; removed-field and
  type-flipped payloads are refused.
- **H D21 unit tests x6** — RM-9021, 9171, 9221,
  9271, 9321, 9771 (same six workstreams). One
  named unit test per workstream
  (`h01_d21_unit_tests`, …) executing an
  8-check battery over the subject's real
  invariants: spec-kind binding, schema
  validation, unit/digest recomputation, shipped
  asset file measured on disk, distinct
  read/write commands, named format/loss, and
  tampered-payload refusal. Any failed check
  fails the battery by name.

## Wiring (coordinator, exact)

1. **Module** — `crates/rm-session/src/lib.rs`,
   with the other `adopt_*` modules (after
   `pub mod adopt_shared_wave8;`):
   `pub mod adopt_ah_wave9;`
   No Cargo change (serde_json, rm-core, rm-web
   and sibling adopt modules only; all already
   wired). `wiring_needles()` returns exactly
   this line.
2. **CI** — `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets
   --locked -- -D warnings`,
   `cargo test --workspace --locked`. New Rust
   tests: `partition_exact_and_no_recount`,
   `d20_migration_executes_on_real_subjects`,
   `h_d09_validation_executes_on_real_subjects`,
   and the six `hXX_d21_unit_tests`. Subjects are
   cached per workstream across the module's
   tests; expect roughly a Wave 8 subject sweep
   for B/F/H plus one H collection.

## Honest limits

- D20 proves migration of shipped old-format
  projects through the real migration code with
  per-workstream aspect execution; it does not
  prove a user pilot conversion, a marketplace/
  partner migration service, or pixel-identical
  rendering of the migrated projects (the
  golden-statistics proof is separate CI).
- D09 validates subject payloads against measured
  schemas (the counted G13 shape), not an
  external trust service; D21 batteries test
  subject invariants and shipped files, not
  hosted marketplace/plugin operation.
- No signing, tagging, hosting, payment,
  screen-reader or hardware claim is made.
- Unverified until CI green on the wired commit;
  no local build/test was run.
