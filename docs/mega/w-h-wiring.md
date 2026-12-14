# Domain H write-all — integrator wiring + blocked list

Branch `mega/w-h`. Write-only slice: new files only, no
`lib.rs` edits, no CI, no local builds, zero counted.

## Wiring (fix phase, after all 10,000 are written)

1. `crates/rm-core/src/lib.rs`: add
   `pub mod write_h_access; pub mod write_h_business;
   pub mod write_h_catalog; pub mod write_h_docs;
   pub mod write_h_ecosystem; pub mod write_h_release;
   pub mod write_h_security; pub mod write_h_support;`
   No new dependencies (serde already in crate).
2. `crates/rm-plugin/src/lib.rs`: add
   `pub mod write_h_marketplace; pub mod write_h_sdk;`
   No new dependencies, no crate-internal imports.
3. Run fmt/clippy/compile/tests in CI; fix rounds there.
   Hand-kept formatting here is unverified.
4. Adjudicate overlap against security/plugin/product/
   trust/g-gh claims row by row before counting any cell
   or WS item; catalog tallies move with reclassification.
5. Promote docs: threat model and disclosure policy into
   root `SECURITY.md` / security guide; runbook into the
   support docs. Existing-file edits, integrator-owned.
6. Wire gates to real producers: SBOM from `Cargo.lock`,
   release evidence from CI, docs inventory from the tree,
   doctor checks from host probes, conformance results
   from the plugin host, telemetry from opt-in events.

## Blocked / external (honest)

- Signing keys + crypto verification, TLS termination,
  update hosting, marketplace hosting/payments, forum or
  support staffing: maintainer decisions + spending.
- WASM/native plugin runtime and OS confinement; editor,
  CLI, web, native and distributed surface wiring for
  D06/D29/D30/D31/D32/D42 cells.
- Measured evidence: benchmarks, determinism/golden
  fixtures, fuzz runs, acceptance demos, drills, real
  hardware (Vega 7) and real-display/a11y/RTL verdicts.
- Partner certification, migration pilots, training
  delivery and research execution are human programs;
  this slice writes their gates and registers only.
