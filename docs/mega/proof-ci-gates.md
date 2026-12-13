# CI gate design (D25, all domains)

Judge: `crates/rm-core/src/proof_ci.rs`. This doc designs
Phase B wiring against the live workflow; it does not
change `.github/workflows/ci.yml` (new-files rule, and a
workflow change re-proves the whole gate).

## Live gate today (ground truth)

`ci.yml`: `build-test-render` (ubuntu-24.04, 45 min:
lavapipe install, pinned Rust 1.100.1, fmt check, clippy
`-D warnings`, `cargo test --workspace --locked`, release
CLI, MCP smoke, headless renders, golden statistics,
per-wave proof steps, artifacts at 14-day retention with
`if-no-files-found: error`), an editor job (vitest +
screenshot), and a wasm job. Workspace law: no local
builds/tests; CI is the only judge; report every verdict.

## Gate rules (`judge_gate`, `judge_suite_coverage`)

1. Required step failed / skipped / missing ⇒ merge
   blocked. Skipped-required is how gates rot.
2. Flaky-passed required steps pass but are **named** in
   the report; assertion failures are never retried into
   green (`may_retry`: infrastructure/timeout only,
   bounded attempts).
3. Changed paths determine required suites
   (`required_suites_for_paths`): render/example paths ⇒
   Golden + RenderProof; script paths ⇒ Integration +
   Fuzz; editor ⇒ Editor; rm-web ⇒ Wasm + Integration;
   workflow paths ⇒ everything incl. SecurityScan;
   unknown paths still get Format + Lint + Unit.
4. Quarantined tests keep running advisory, with owner
   and expiry; expired quarantine re-blocks
   (`judge_quarantines`).
5. Job steps stay under 80% of the timeout
   (`judge_time_budget`); split the job instead of
   raising the timeout silently.
6. Proof artifacts: unique names, 1–90 day retention,
   error-if-missing (`judge_artifacts`).
7. Deterministic sharding (`shard_tests`) when the unit
   suite outgrows one job; shard membership must not
   depend on discovery order.

## Phase B wiring steps (in order)

1. Declare the seven `proof_*` modules in
   `crates/rm-core/src/lib.rs`; fix CI-reported
   compile/clippy/fmt fallout in one consolidated round.
2. Replace the inline golden Python with a `judge_frame`
   call (CLI subcommand or test) reading
   `tests/golden/stats.json`; keep tolerances identical.
3. Add a gate-summary step: collect step outcomes, run
   `judge_gate` + `judge_suite_coverage` for the changed
   paths, upload the summary as a proof artifact
   (D49 manifest entry, kind `CiRun`).
4. Add regression-corpus fuzz step (fast, every PR) and
   scheduled mutation fuzz (nightly, time-boxed);
   crashes follow `proof-fuzz-property.md`.
5. Secret scan on every push (existing law: verify
   `turjaun985123` account, scan before push).
6. Only then update `PROGRAM_STATUS.md` counts, from
   green runs at named commits.

## Remaining

Everything above is design + model. The gate proves
itself when it blocks a real regression and the block is
reported; until wiring lands, D25 stays ModelOnly for
the new machinery (the existing workflow gate itself is
live and proven by wave history).
