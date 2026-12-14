# Adoption Wave 7 — final sweep (212 counted of 738 A-H remaining)

Base: counted 7,548/10,000 + Wave 6 pending 493 =
8,041. Remaining program cells 1,959, of which 738
are in domains A-H (full enumeration, derivation and
blocker classes: `docs/mega/remaining-pool-wave7.md`).
This wave implements every A-H cell still closable in
CI from a new module, and says plainly which legs ride
on an adjudication. Nothing counts until the
coordinator wires the module and CI is green on the
exact commit; no local build/test was run (CI-only
law), `cargo fmt` the new file before push (rustfmt
absent on the writer VM). If promoted in full:
8,041 + 212 = **8,253/10,000**, A-H remaining 526.
Firm leg alone: 8,133, A-H remaining 646.

## Files (new only)

- `crates/rm-session/src/adopt_final_wave7.rs` —
  scope tables, D37-D40 engines, tests. Subjects are
  the Wave 6 producers (`adopt_surfaces_wave6::
  subject` for C/G/H, Wave 5 G/H collectors, and the
  Wave 3/5 seeded D fixture mirrored in-file).
- `docs/mega/remaining-pool-wave7.md` — the pool.
- This doc.

## Firm: 92 counted

- **C D37 cost / D38 approval / D39 backup / D40
  concurrency x80** (RM-4037..4987, RM-4038..4988,
  RM-4039..4989, RM-4040..4990, all step 50): each
  engine over the workstream's distinct real subject
  (Wave 1 surface command dispatched on a shipped
  example, typed check re-run, digests asserted
  distinct). D37 measured cost (canonical bytes +
  units) with cap enforced both ways; D38 gate scaled
  by measured units, destructive always gated, quorum
  of two distinct non-self approvers; D39 checksummed
  snapshot written to a real file under
  `target/adopt-final-wave7-backup`, restored
  digest-equal, corruption refused; D40 four threads
  race a revision-checked store, exactly one wins.
  Precedent: D counted these four engines x20 in
  Wave 3, E/G/H x20 in Wave 4, F x18 in Wave 4. C was
  left zero in Wave 3 because the quorum/cost/backup/
  lease engines are not consulted in a live command
  path — true, and equally true of the counted
  sibling engines; the limit is stated in code, not
  hidden. No spend/payment claim (D37), no live-path
  enforcement claim (D38).
- **G D11 determinism x11** (RM-8111, 8211, 8311,
  8461, 8511, 8561, 8611, 8661, 8861, 8911, 8961 —
  the exact set `fix-g-audit.md` left zero): G
  production subjects collected fresh twice (same
  scratch path, volatile fields stripped by the
  producer), digests equal and distinct. H counted
  the identical D11 shape x20 in Wave 4.
- **G D09 validation x1** (RM-8609, the only G D09
  cell the fix audit left zero): G13 subject payload
  validates against its measured schema; tampered
  payload refused.

## Conditional: 120 counted, flagged

- **D30 web x80** (C RM-4030..4980, D RM-5030..5980,
  G RM-8030..8980, H RM-9030..9980, step 50): the
  Wave 6 A/B headless-Chrome shape extended to the
  domains Wave 6 left untouched as out of scope —
  CI `web-wasm` job and `scripts/web-proof.mjs`
  asserted verbatim, bound per workstream to its
  distinct subject digest (D subjects from the seeded
  fox-dialogue fixture). Limit, same as Wave 6:
  Chrome executes the web-showcase player, not each
  surface in a browser; no WebGPU-pixel/real-device
  claim. **If the coordinator holds the stricter
  reading against Wave 6 A/B D30, these 80 fall with
  those 40.**
- **D31 native runtime x40** (C RM-4031..4981,
  H RM-9031..9981, step 50): native subject path
  re-executed fresh, digest-equal — C via fresh
  manager dispatch per workstream, H via fresh
  subject collection. Precedent: D x20 Wave 3,
  E/G x20 Wave 4, identical shape. C/H were zeroed
  under a stricter reading (renderer adoption /
  real-display verdict); the display verdict stays
  the user's and is claimed nowhere. **Trim these 40
  if that reading is held.** F D31 x4 (WebGPU/
  framework/XR/streaming) stays zero either way.

## Zeroed / not claimed (526 after this wave)

Per the pool doc: (b) blocked-human 304 — D47
signing/tag 152, D23 image verdicts 88, D12 hardware
4, D17 3, F16/F18 XR/streaming and F D31 display
cells; (c) external 42 — D42 DCC/Blender 38,
streaming transport/hosted telemetry 4; (a')
shipped-surface-first 180 — D05/D06/D28/D46/D20/D35
and kin, each needing a shared-file product change
(builtin, verb, panel, preset content, deprecation
warning, old fixture) before any recount. H D09 x6 /
D21 x6 are in (a') only because the wave docs never
name their workstreams; catalog adjudication could
move them to firm in a follow-up. D50's 155 stand or
fall with the Wave 6 role-owner ruling, untouched
here.

## Wiring (coordinator)

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_final_wave7;` with the other `adopt_*`
   modules. No Cargo change (serde_json, rm-core and
   sibling adopt modules only; Wave 5/6 producers
   must be wired, they are in tree).
2. CI: `cargo fmt --all --check`, `cargo clippy
   --workspace --all-targets --locked -- -D
   warnings`, `cargo test --workspace --locked`.
   New tests: `partition_exact_and_no_recount`,
   `c_d37_d38_d39_d40_on_real_subjects`,
   `d30_headless_chrome_shape_cdgh`,
   `d31_native_reexecution_ch`,
   `g_d11_determinism_and_d09_validation`. Scratch
   under `target/adopt-final-wave7-*`, removed after.
   G subjects are collected twice and C subjects
   dispatched ~80 times across the tests; expect
   this module to cost roughly a Wave 6 subject sweep.
3. Adjudicate the two conditional legs (D30 shape,
   D31 re-execution) and promote firm/conditional
   subtotals separately as ruled.

## Honest limits

- D37-D40/D38 engines are subject-state engines
  executed in CI, not live-path enforcement — the
  same limit the counted D/E/F/G/H cells carry.
- D30 binds subject digests to a Chrome proof of the
  showcase player; it does not execute C/D/G/H
  surfaces in a browser.
- D31 proves deterministic native re-execution, not
  real-display behaviour.
- Unverified until CI green on the wired commit; no
  local build/test was run.
