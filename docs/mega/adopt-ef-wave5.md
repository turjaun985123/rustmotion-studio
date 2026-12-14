# Adoption Wave 5, Domains E+F leftovers (222 of 348)

Scope: the remaining CI-closable cells from the Wave 4
zero pools (`docs/mega/adopt-e-wave4.md` remaining 234;
`docs/mega/adopt-f-wave4.md` + Wave 2 zero pools),
intersected with the assigned dimensions
D02/D03/D10/D22/D24/D25/D26/D28/D32/D36/D41/D42/D45/
D46/D49 + D12 software samples + D30 Chrome-shape.
Counted base at assignment: 5,348/10,000 (Wave 4
promotion is the coordinator's ledger step). Counting
rule unchanged: a cell counts only where the real
subject/surface executes in a CI test, distinct per
workstream within a dimension. **Newly counted: 222.
Still zero: 126. Scope: 348** (asserted in
`partition_is_exact_and_prior_dims_absent`). Nothing
counts until the coordinator wires the file and CI is
green on the exact commit; no local build/test was run
(CI-only law), and `rustfmt` is not installed on this
VM, so the coordinator's `cargo fmt` gate is part of
verification.

Prior-counted dimensions are never recounted:
D03/D10/D24/D26/D30 (Phases E/F/G, both domains),
E D45 (Wave 2), E D46 (Wave 4, `preview_cancel` alias),
F D22 counted rows (Wave 4). The D30 headless-Chrome
CI proof (`scripts/web-proof.mjs` over the exported
web-showcase bundle, self-test + frame-stats asserts)
is asserted as supporting shape only — the genuine
Chrome-shape evidence already counted; no new D30 cell
is claimed, and no WebGPU-pixel/XR/real-device claim
is made anywhere. F16 (WebXR) and F18 (live streaming)
stay zero in every dimension: XR/hardware zero.

## Files (new only, no shared edits)

- `crates/rm-session/src/adopt_ef_wave5.rs` — subjects,
  D02 types, D12 measurement, D32 loopback dispatch,
  D36 local telemetry, D42 DCC round-trips, D49 proof
  bundles, scope/count partition, execution tests.
- This doc.

## Subjects (distinct per workstream, executed)

E: typed output of each workstream's distinct registry
command (`adopt_e_surfaces::SURFACE_CASES`, typed
checks re-run) dispatched on a shipped example
(scene-graph-showcase / fox-dialogue / authored
pack-inspect values), volatile identity fields dropped
from the digest. F: `adopt_f_wave4::produce` — distinct
shipped web-runtime executions (ABI negotiation, tier
selection, showcase evaluation, wrapper files, …).
Kinds and digests asserted distinct within each domain;
units/quantity read from the real output.

## How each counted dimension is real (and its limit)

- **D02 schema (11)**: the catalog-only names as real
  validated types constructed from real subject output,
  serde round-tripped, invalid values rejected —
  E04 `TimelineView` (4 dialogue clips + duration from
  `timeline_summary`), E05 `CurveChannel` (dirty + undo
  depth), E07 `RigModel` (24 fox bones, healthy),
  E11 `CommandRegistry` (palette top hit `project_open`
  + live registry size), E14 `DockTree` (layout effect
  plan, console hidden), E15 `A11yAudit` (contract ok,
  0 problems), F03 `FallbackReport` (webgl2 tier +
  chain), F04 `ApiInventory`, F06 `WebEditorSession`,
  F15 `InteractionEvent` (FOV move changes frame hash),
  F20 `DeploymentManifest` (cache/PWA/offline sections).
  F16 `XrSessionDecision` stays zero (XR hardware).
  Limit: types live in this module, fed real output;
  they are not yet consumed by a shipped host path.
- **D12 performance (38)**: measured wall-clock SOFTWARE
  samples — 5 reps of real subject production per
  workstream on the CI runner, median/p95 computed,
  p95 against a generous 30 s software ceiling,
  provenance-labelled `software-ci`, workload kind
  distinct per workstream, digest stable across reps
  (Domain D Wave 3 shape). No Vega 7 GPU, real-display,
  real-browser, XR or mobile number is claimed; those
  legs stay blocked-human. F16/F18 zero.
- **D22 integration tests (20, E only)**: subject
  command re-executed from scratch on a fresh manager
  reproduces digest/units/kind exactly (F Wave 4
  precedent; F D22 already counted there, F16/F18 zero).
- **D28 template/preset (1)**: E14 only — the shipped
  editor layout presets Wave 2 missed:
  `PRESET_LAYOUTS`/`LAYOUT_PRESETS`
  (Edit/Animate/Review/Render) in
  `editor/src/workflows.ts`, mounted via
  `applyLayoutPreset` in `App.tsx`, executed in
  `workflows.test.ts`; all three files asserted. The
  other 19 remaining D28 cells have no shipped
  preset/template/example content tied to their
  workstream (the `web/examples/character-scene.html`
  example loads a `character-scene.ron` that does not
  ship, so it is not counted) and stay zero.
- **D32 distributed worker (38)**: real loopback worker
  dispatch per workstream (Domain G Wave 4 shape) —
  coordinator sends `{domain, ws, kind}` over TCP to
  `127.0.0.1` (ephemeral port), the worker thread
  executes that workstream's real subject production
  and returns the manifest (kind/units/quantity/digest);
  coordinator verifies kind and digest equality with
  the locally produced subject. Non-loopback targets
  and port 0 refused before connecting. **Same-host
  loopback only: no remote transport, TLS, auth or
  hosted queue is claimed.** F16/F18 zero.
- **D36 telemetry (38)**: local telemetry — consent
  defaults to not-asked/off, grant enables, revoke
  stops; the event carries only event name + aggregate
  units/quantity (no payload/content/paths/digest) and
  is sent over loopback TCP to a caller-supplied local
  endpoint that acks it. Send without consent and send
  to a non-loopback address are both refused. **No
  hosted telemetry service exists or is claimed;** no
  consent UI is mounted (the consent state machine is
  executed, the UI leg stays human/external).
  F16/F18 zero.
- **D42 interop/DCC (38)**: real export-import
  round-trips through the shipped `rm_core::assets`
  interchange exporter/importer over shipped example
  projects, one distinct (project, format) pair per
  workstream (E: GLB x10 + OBJ x10; F: USDA x10, OBJ
  fox-dialogue/character-walk, glTF JSON x6 incl.
  three-scene-story for F13), subject digest bound into
  scene metadata, exported-byte digests distinct,
  `verify_round_trip_format` verified with format losses
  reported as `unsupported_dropped`, not hidden.
  Blender/external DCC execution stays blocked (absent
  on runner); FBX/USDZ/blend remain typed-unsupported.
  F16/F18 zero.
- **D49 proof artifact (38)**: unsigned proof bundle
  binding domain/ws/kind/units/quantity/digest under a
  SHA-256 checksum; tampering and forgery fail
  verification (Domain G/H Wave 4 shape). **Not signed
  and not archived from a green run** — F Wave 4 zeroed
  D49 on exactly that ground, so this claim is flagged
  for coordinator adjudication against the G/H
  precedent; if the stricter F reading is held, these
  38 move back to zero and the wave counts 184.
  F16/F18 zero.

## Counted: 222 cells

- E D02 x6: RM-6152, RM-6202, RM-6302, RM-6502,
  RM-6652, RM-6702.
- E D12 x20: RM-6012, RM-6062, RM-6112, RM-6162,
  RM-6212, RM-6262, RM-6312, RM-6362, RM-6412, RM-6462,
  RM-6512, RM-6562, RM-6612, RM-6662, RM-6712, RM-6762,
  RM-6812, RM-6862, RM-6912, RM-6962.
- E D22 x20: RM-6022, RM-6072, RM-6122, RM-6172,
  RM-6222, RM-6272, RM-6322, RM-6372, RM-6422, RM-6472,
  RM-6522, RM-6572, RM-6622, RM-6672, RM-6722, RM-6772,
  RM-6822, RM-6872, RM-6922, RM-6972.
- E D28 x1: RM-6678.
- E D32 x20: RM-6032, RM-6082, RM-6132, RM-6182,
  RM-6232, RM-6282, RM-6332, RM-6382, RM-6432, RM-6482,
  RM-6532, RM-6582, RM-6632, RM-6682, RM-6732, RM-6782,
  RM-6832, RM-6882, RM-6932, RM-6982.
- E D36 x20: RM-6036, RM-6086, RM-6136, RM-6186,
  RM-6236, RM-6286, RM-6336, RM-6386, RM-6436, RM-6486,
  RM-6536, RM-6586, RM-6636, RM-6686, RM-6736, RM-6786,
  RM-6836, RM-6886, RM-6936, RM-6986.
- E D42 x20: RM-6042, RM-6092, RM-6142, RM-6192,
  RM-6242, RM-6292, RM-6342, RM-6392, RM-6442, RM-6492,
  RM-6542, RM-6592, RM-6642, RM-6692, RM-6742, RM-6792,
  RM-6842, RM-6892, RM-6942, RM-6992.
- E D49 x20: RM-6049, RM-6099, RM-6149, RM-6199,
  RM-6249, RM-6299, RM-6349, RM-6399, RM-6449, RM-6499,
  RM-6549, RM-6599, RM-6649, RM-6699, RM-6749, RM-6799,
  RM-6849, RM-6899, RM-6949, RM-6999.
- F D02 x5: RM-7102, RM-7152, RM-7252, RM-7702, RM-7952.
- F D12 x18: RM-7012, RM-7062, RM-7112, RM-7162,
  RM-7212, RM-7262, RM-7312, RM-7362, RM-7412, RM-7462,
  RM-7512, RM-7562, RM-7612, RM-7662, RM-7712, RM-7812,
  RM-7912, RM-7962.
- F D32 x18: RM-7032, RM-7082, RM-7132, RM-7182,
  RM-7232, RM-7282, RM-7332, RM-7382, RM-7432, RM-7482,
  RM-7532, RM-7582, RM-7632, RM-7682, RM-7732, RM-7832,
  RM-7932, RM-7982.
- F D36 x18: RM-7036, RM-7086, RM-7136, RM-7186,
  RM-7236, RM-7286, RM-7336, RM-7386, RM-7436, RM-7486,
  RM-7536, RM-7586, RM-7636, RM-7686, RM-7736, RM-7836,
  RM-7936, RM-7986.
- F D42 x18: RM-7042, RM-7092, RM-7142, RM-7192,
  RM-7242, RM-7292, RM-7342, RM-7392, RM-7442, RM-7492,
  RM-7542, RM-7592, RM-7642, RM-7692, RM-7742, RM-7842,
  RM-7942, RM-7992.
- F D49 x18: RM-7049, RM-7099, RM-7149, RM-7199,
  RM-7249, RM-7299, RM-7349, RM-7399, RM-7449, RM-7499,
  RM-7549, RM-7599, RM-7649, RM-7699, RM-7749, RM-7849,
  RM-7949, RM-7999.

222 counted. If promoted after CI green: +222 on the
coordinator's base (5,348 at assignment, before Wave 4
promotion; 184 if D49 is held to the stricter F
reading). E +127, F +95.

## Zeroed: 126 cells, with reasons

- F16 WebXR + F18 live streaming in scope dims (23):
  RM-7752 (D02), RM-7762/RM-7862 (D12), RM-7772/RM-7872
  (D22), RM-7775/RM-7875 (D25), RM-7778/RM-7878 (D28),
  RM-7782/RM-7882 (D32), RM-7786/RM-7886 (D36),
  RM-7792/RM-7892 (D42), RM-7795/RM-7895 (D45),
  RM-7796/RM-7896 (D46), RM-7799/RM-7899 (D49),
  RM-7791/RM-7891 (D41) — no XR device, no streaming
  transport; hardware/external, never fake-closed.
- D25 CI gate x36 (E x20 RM-6025..RM-6975 step 50;
  F x16 excl. F16/F18, RM-7025..RM-7825 step 50):
  the shared editor/web-wasm CI jobs are already the
  D21 evidence and are not per-workstream gates
  (F Wave 4 adjudication held; F19/F20 counted there).
  Next step: genuinely per-workstream CI jobs.
- D28 x17 (E RM-6078, RM-6128, RM-6478, RM-6528,
  RM-6578, RM-6628, RM-6728, RM-6828; F RM-7028,
  RM-7078, RM-7128, RM-7278, RM-7328, RM-7378, RM-7428,
  RM-7578, RM-7928, plus F16/F18 above): no shipped
  preset/template/example content tied to the
  workstream. Next step: ship the content, load it.
- D41 plugin boundary x29 (E RM-6041..RM-6991 listed
  in code scope; F RM-7041..RM-7991): subtitle-lint is
  the only runnable plugin and has no genuine hook
  point for these workstreams; `examples/plugins/*`
  are manifest-only (asserted). Next step: ship
  runnable plugins for those hook points.
- F D45 x3 (RM-7645 F13 `convertThreeScene` needs the
  wasm core, no executed JS pin in this Rust leg;
  RM-7845 F17 no executed AV export; RM-7945 F19 no
  shipped test/matrix API) + F16/F18 above.
- F D46 x18 (RM-7046..RM-7996 step 50 excl. F16/F18):
  the shipped `runtime.state()` alias of `getState()`
  exists, but no deprecation warning ships in the JS
  package or d.ts (asserted), so there is no deprecated
  surface to execute. Next step: deprecate a real API
  in shipped JS/d.ts with warning + migration window
  (shared-file edit), then execute it.

23 + 36 + 17 + 29 + 3 + 18 = 126, and 222 + 126 = 348.

Out of scope, untouched: E D05 x3, D23 x20 (human
goldens), D47 x20 (signing/tag), D50 x20 (named
owners); F D04/D07 x3, D05 x8, D20 x3, D23 x20,
D29 x2, D31 x4, D35 x9, D47 x20, D50 x20 — not in the
assigned dimension list or blocked-human/external.

## Limits, stated plainly

- The D02 types, D32/D36 transports and D49 bundles are
  new code in this module fed real per-workstream
  subjects; they are not yet wired into a shipped host
  path beyond the tests. D12/D22/D28/D42 execute
  shipped surfaces directly.
- D12 numbers are software dispatch/evaluation timings
  on the CI runner, labelled as such; the 30 s ceiling
  is a sanity bound, not a frame budget. Hardware
  performance verdicts remain the user's.
- D32 is same-host loopback dispatch with a real TCP
  round-trip and real subject execution in the worker
  thread; remote/TLS/authenticated workers stay
  blocked-external. D36 is opt-in local telemetry to a
  loopback endpoint; hosted telemetry and a mounted
  consent UI stay blocked.
- D42 round-trips are shipped-exporter to
  shipped-importer; no external DCC (Blender) executed
  the files, and format losses are reported, not
  judged. Visual/animation quality is not claimed.
- D49 bundles are unsigned tamper-evidence, not
  signed/archived proof (adjudication flag above).

## Coordinator wiring

1. Add `pub mod adopt_ef_wave5;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. Requires `adopt_e_surfaces`,
   `adopt_f_wave4` and `adopt_c_wave3` wired (already
   in tree). No Cargo.toml/Cargo.lock change:
   `rm-core`, `serde`, `serde_json` already
   dependencies.
2. CI gates: `cargo fmt --all --check` (run
   `cargo fmt` on the new file first — rustfmt absent
   on this VM), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`. E13
   save-as copies land under `target/adopt-ef-wave5-*`
   inside the repo and are removed; D32/D36 tests bind
   ephemeral `127.0.0.1` ports and spawn worker/
   receiver threads.
3. Adjudicate D49 (38 cells) against the F Wave 4
   stricter reading vs the G/H precedent, then promote
   the counted RM ids above only on CI green.
