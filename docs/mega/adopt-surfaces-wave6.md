# Adoption Wave 6 — remaining surfaces A–H (338 counted, 109 zero of 447)

Base: counted 6,725/10,000 (+823 Wave 5 pending). Scope:
remaining zero pool after Waves 1–5 for D17/D28/D41/D25/
D30 (A/B as assigned)/D05/D29/D46, from the wave3/4/5
docs. Implementation (new files only):
`crates/rm-session/src/adopt_surfaces_wave6.rs`,
`editor/src/adoptWave6.test.tsx`,
`plugins/subject-inspector/{plugin.json,subject_inspector.py}`,
this doc. No shared file edited, no commit, no local
build/test (CI-only law) — unverified until CI green on
the wired commit. If promoted in full: 6,725 + 823 +
338 = 7886/10,000. Conditional legs are flagged
per dimension below; the firmest leg is D41.

## Counted by dimension

- **D17 mounted EN/BN labels — 102** (editor SSR;
  mounting only, screen-reader verdict stays the user's
  and is claimed nowhere): each workstream bound to one
  distinct mounted label — a pack-panel dictionary label
  (12 panels mounted in `App.tsx`, SSR-rendered EN+BN
  with `lang`/`aria-labelledby` asserted, rich+empty
  props so conditional labels render) or an i18n
  `STRINGS` key asserted used via `t(..)` in shipped
  App/panel source with EN≠BN and Bangla script in BN.
  Labels distinct per workstream within a domain.
  Adjudication flag: the label is the mounted surface;
  no per-workstream panel exists for most rows, so a
  stricter one-panel-per-cell reading trims this leg.
  B20/C15/H20 stay zero (no tied mounted label).
- **D28 shipped presets/templates — 31**: shipped
  preset/template/profile content tied to the
  workstream, tie stated per row in `D28_ROWS`;
  delivery/render/governance/perf profiles and the CSP
  baseline load through shipped code, templates parse
  from shipped manifests and list via dispatch,
  examples/plugin-examples parse from shipped files,
  editor presets assert in the mounting editor source.
  Preset names distinct within a domain. The other
  30 D28 cells have no shipped content tied to
  them and stay zero.
- **D41 plugin hooks — 71**: subject-inspector now
  ships as repo plugin `plugins/subject-inspector/`
  (adopt_cd_wave5 pattern, in-module caveat removed),
  executed through real `plugin_run` per workstream on
  its distinct real subject (Wave 5 producers): hash
  verified in-plugin, `scene_summary` callback through
  the capability gate, `comment_add` denied
  `capability_denied`. F16/F18 zero (XR/streaming).
- **D25 distinct named CI steps — 60, conditional
  on coordinator adding the steps below**: one distinct
  named step per workstream, asserted verbatim in
  `ci.yml` with its per-workstream test filter; each
  step executes that workstream's real subject. Until
  the steps land, the D25 tests fail by design and no
  D25 cell counts. F16/F18 zero.
- **D30 headless-Chrome shape A/B — 40, flagged**:
  CI `web-wasm` job shape asserted (wasm build,
  export-web bundle, `scripts/web-proof.mjs` headless
  Chrome self-test + frame-stats), bound per workstream
  to its distinct subject digest. Chrome executes the
  web-showcase player, not each A/B surface in a
  browser; no WebGPU-pixel/real-device claim. C/D/G/H
  D30 was not in the assigned scope and is untouched.
- **D46 remaining genuine — 34 (G20+H14), flagged**:
  genuinely legacy `preview_cancel` alias executed per
  workstream on its distinct subject job, warning names
  replacement + 0.3.0 window, replacement identical
  unwarned (adopt_cd_wave5 C/D shape). This reverses
  the Wave 4/5 G/H adjudication against re-claiming the
  alias per production/trust workstream; if held, these
  34 return to zero. B16 (no deprecated RMScript
  API; lint map ships empty, asserted) and F18 (JS
  `state()` alias, no shipped warning, asserted) zero.
- **D05/D29 leftovers — 0**: no shipped builtin/verb
  addresses them (asserted against
  `rm_script::all_builtin_names` keyword absence and
  CLI source); generic surfaces are not relabelled.
  Next step: ship the builtins/verbs in rm-script/
  rm-cli (shared files), then recount. B15/B17 D05 and
  B16 D29 remain coordinator-trimmed, not re-claimed.

## Counted RM ids

### D17 (102)
A: RM-2117, RM-2267, RM-2317, RM-2367, RM-2467, RM-2517, RM-2567, RM-2767, RM-2817, RM-2867, RM-2917
B: RM-3067, RM-3167, RM-3217, RM-3267, RM-3317, RM-3367, RM-3417, RM-3467, RM-3517, RM-3567, RM-3617, RM-3667, RM-3717, RM-3767, RM-3817, RM-3917
C: RM-4017, RM-4067, RM-4117, RM-4167, RM-4217, RM-4267, RM-4317, RM-4367, RM-4417, RM-4467, RM-4517, RM-4567, RM-4617, RM-4667, RM-4767, RM-4817, RM-4867, RM-4917, RM-4967
D: RM-5017, RM-5067, RM-5117, RM-5167, RM-5217, RM-5267, RM-5317, RM-5417, RM-5467, RM-5517, RM-5567, RM-5617, RM-5667, RM-5717, RM-5767, RM-5817, RM-5867, RM-5917, RM-5967
G: RM-8017, RM-8067, RM-8117, RM-8167, RM-8217, RM-8267, RM-8317, RM-8367, RM-8417, RM-8467, RM-8517, RM-8567, RM-8617, RM-8667, RM-8717, RM-8867, RM-8917, RM-8967
H: RM-9017, RM-9067, RM-9117, RM-9167, RM-9217, RM-9267, RM-9317, RM-9367, RM-9417, RM-9467, RM-9517, RM-9567, RM-9617, RM-9667, RM-9717, RM-9767, RM-9817, RM-9867, RM-9917

### D28 (31)
A: RM-2478, RM-2528, RM-2578
B: RM-3028
C: RM-4078, RM-4328, RM-4428, RM-4578, RM-4628, RM-4728
E: RM-6128, RM-6728, RM-6828
F: RM-7028, RM-7078, RM-7128, RM-7278, RM-7328, RM-7428, RM-7578, RM-7928
G: RM-8078, RM-8578
H: RM-9028, RM-9128, RM-9328, RM-9378, RM-9528, RM-9628, RM-9778, RM-9928

### D41 (71)
A: RM-2091, RM-2291, RM-2341, RM-2391, RM-2491, RM-2541, RM-2691, RM-2741, RM-2841, RM-2891, RM-2941
E: RM-6041, RM-6091, RM-6141, RM-6191, RM-6241, RM-6291, RM-6341, RM-6391, RM-6441, RM-6491, RM-6541, RM-6591, RM-6641, RM-6691, RM-6891, RM-6991
F: RM-7041, RM-7091, RM-7141, RM-7191, RM-7291, RM-7341, RM-7391, RM-7441, RM-7491, RM-7641, RM-7741, RM-7941, RM-7991
G: RM-8041, RM-8091, RM-8141, RM-8191, RM-8291, RM-8341, RM-8391, RM-8441, RM-8491, RM-8541, RM-8641, RM-8691, RM-8741, RM-8841, RM-8891, RM-8941
H: RM-9091, RM-9141, RM-9191, RM-9241, RM-9441, RM-9491, RM-9541, RM-9591, RM-9641, RM-9691, RM-9741, RM-9841, RM-9891, RM-9941, RM-9991

### D25 (60, conditional on CI steps)
E: RM-6025, RM-6075, RM-6125, RM-6175, RM-6225, RM-6275, RM-6325, RM-6375, RM-6425, RM-6475, RM-6525, RM-6575, RM-6625, RM-6675, RM-6725, RM-6775, RM-6825, RM-6875, RM-6925, RM-6975
F: RM-7025, RM-7075, RM-7125, RM-7175, RM-7225, RM-7275, RM-7325, RM-7375, RM-7425, RM-7475, RM-7525, RM-7575, RM-7625, RM-7675, RM-7725, RM-7825
G: RM-8025, RM-8325, RM-8425, RM-8475, RM-8525, RM-8575, RM-8625, RM-8675, RM-8875, RM-8925
H: RM-9025, RM-9175, RM-9325, RM-9375, RM-9425, RM-9475, RM-9525, RM-9625, RM-9725, RM-9775, RM-9825, RM-9875, RM-9925, RM-9975

### D30 (40)
A: RM-2030, RM-2080, RM-2130, RM-2180, RM-2230, RM-2280, RM-2330, RM-2380, RM-2430, RM-2480, RM-2530, RM-2580, RM-2630, RM-2680, RM-2730, RM-2780, RM-2830, RM-2880, RM-2930, RM-2980
B: RM-3030, RM-3080, RM-3130, RM-3180, RM-3230, RM-3280, RM-3330, RM-3380, RM-3430, RM-3480, RM-3530, RM-3580, RM-3630, RM-3680, RM-3730, RM-3780, RM-3830, RM-3880, RM-3930, RM-3980

### D46 (34)
G: RM-8046, RM-8096, RM-8146, RM-8196, RM-8246, RM-8296, RM-8346, RM-8396, RM-8446, RM-8496, RM-8546, RM-8596, RM-8646, RM-8696, RM-8746, RM-8796, RM-8846, RM-8896, RM-8946, RM-8996
H: RM-9046, RM-9096, RM-9246, RM-9346, RM-9446, RM-9496, RM-9546, RM-9596, RM-9746, RM-9796, RM-9846, RM-9896, RM-9946, RM-9996

## Zero RM ids (109), with reasons above

### D17
B: RM-3967
C: RM-4717
H: RM-9967

### D28
A: RM-2728
B: RM-3428, RM-3478, RM-3528, RM-3828
C: RM-4128, RM-4228, RM-4478, RM-4778
E: RM-6078, RM-6478, RM-6528, RM-6578, RM-6628
F: RM-7378, RM-7778, RM-7878
G: RM-8178, RM-8278, RM-8528, RM-8628, RM-8678
H: RM-9078, RM-9178, RM-9428, RM-9478, RM-9678, RM-9828, RM-9878, RM-9978

### D41 (F16/F18 XR/streaming)
F: RM-7791, RM-7891

### D25 (F16/F18)
F: RM-7775, RM-7875

### D05 (no shipped builtin)
B: RM-3705, RM-3805
C: RM-4505, RM-4555, RM-4605
D: RM-5905
E: RM-6505, RM-6555, RM-6605
F: RM-7055, RM-7105, RM-7405, RM-7455, RM-7605, RM-7655, RM-7755, RM-7855
G: RM-8205, RM-8255, RM-8305, RM-8355, RM-8455, RM-8505, RM-8655
H: RM-9305, RM-9405, RM-9805, RM-9855, RM-9955

### D29 (no shipped verb)
A: RM-2329
B: RM-3779
D: RM-5179
F: RM-7779, RM-7879
H: RM-9929, RM-9979

### D46 (B/F no deprecated surface)
B: RM-3046, RM-3096, RM-3146, RM-3196, RM-3246, RM-3296, RM-3346, RM-3396, RM-3446, RM-3496, RM-3546, RM-3596, RM-3646, RM-3696, RM-3746, RM-3846
F: RM-7046, RM-7096, RM-7146, RM-7196, RM-7246, RM-7296, RM-7346, RM-7396, RM-7446, RM-7496, RM-7546, RM-7596, RM-7646, RM-7696, RM-7746, RM-7796, RM-7846, RM-7896, RM-7946, RM-7996

Partition: 338 counted + 109 zero = 447 scoped,
disjoint and exhaustive, asserted in
`partition_exact_and_no_recount`.

## Coordinator wiring

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_surfaces_wave6;` with the other `adopt_*`
   modules. No Cargo change (rm-core, rm-encoding,
   rm-script, rm-web, serde_json already dependencies;
   Wave 5 producer modules must be wired, they are in
   tree). `cargo fmt` the new Rust file (rustfmt absent
   on the writer VM).
2. Editor test is auto-discovered by vitest; it reads
   App/panel sources via `import.meta.url`.
3. Add the D25 steps to `.github/workflows/ci.yml`
   (build-test-render job, after Unit tests; each step
   is a real per-workstream gate, subject execution
   included — expect added CI minutes):

```yaml
      - name: Adoption Wave 6 D25 gate E01
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e01 -- --exact
      - name: Adoption Wave 6 D25 gate E02
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e02 -- --exact
      - name: Adoption Wave 6 D25 gate E03
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e03 -- --exact
      - name: Adoption Wave 6 D25 gate E04
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e04 -- --exact
      - name: Adoption Wave 6 D25 gate E05
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e05 -- --exact
      - name: Adoption Wave 6 D25 gate E06
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e06 -- --exact
      - name: Adoption Wave 6 D25 gate E07
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e07 -- --exact
      - name: Adoption Wave 6 D25 gate E08
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e08 -- --exact
      - name: Adoption Wave 6 D25 gate E09
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e09 -- --exact
      - name: Adoption Wave 6 D25 gate E10
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e10 -- --exact
      - name: Adoption Wave 6 D25 gate E11
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e11 -- --exact
      - name: Adoption Wave 6 D25 gate E12
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e12 -- --exact
      - name: Adoption Wave 6 D25 gate E13
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e13 -- --exact
      - name: Adoption Wave 6 D25 gate E14
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e14 -- --exact
      - name: Adoption Wave 6 D25 gate E15
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e15 -- --exact
      - name: Adoption Wave 6 D25 gate E16
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e16 -- --exact
      - name: Adoption Wave 6 D25 gate E17
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e17 -- --exact
      - name: Adoption Wave 6 D25 gate E18
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e18 -- --exact
      - name: Adoption Wave 6 D25 gate E19
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e19 -- --exact
      - name: Adoption Wave 6 D25 gate E20
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_e20 -- --exact
      - name: Adoption Wave 6 D25 gate F01
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f01 -- --exact
      - name: Adoption Wave 6 D25 gate F02
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f02 -- --exact
      - name: Adoption Wave 6 D25 gate F03
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f03 -- --exact
      - name: Adoption Wave 6 D25 gate F04
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f04 -- --exact
      - name: Adoption Wave 6 D25 gate F05
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f05 -- --exact
      - name: Adoption Wave 6 D25 gate F06
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f06 -- --exact
      - name: Adoption Wave 6 D25 gate F07
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f07 -- --exact
      - name: Adoption Wave 6 D25 gate F08
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f08 -- --exact
      - name: Adoption Wave 6 D25 gate F09
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f09 -- --exact
      - name: Adoption Wave 6 D25 gate F10
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f10 -- --exact
      - name: Adoption Wave 6 D25 gate F11
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f11 -- --exact
      - name: Adoption Wave 6 D25 gate F12
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f12 -- --exact
      - name: Adoption Wave 6 D25 gate F13
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f13 -- --exact
      - name: Adoption Wave 6 D25 gate F14
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f14 -- --exact
      - name: Adoption Wave 6 D25 gate F15
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f15 -- --exact
      - name: Adoption Wave 6 D25 gate F17
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_f17 -- --exact
      - name: Adoption Wave 6 D25 gate G01
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g01 -- --exact
      - name: Adoption Wave 6 D25 gate G07
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g07 -- --exact
      - name: Adoption Wave 6 D25 gate G09
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g09 -- --exact
      - name: Adoption Wave 6 D25 gate G10
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g10 -- --exact
      - name: Adoption Wave 6 D25 gate G11
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g11 -- --exact
      - name: Adoption Wave 6 D25 gate G12
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g12 -- --exact
      - name: Adoption Wave 6 D25 gate G13
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g13 -- --exact
      - name: Adoption Wave 6 D25 gate G14
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g14 -- --exact
      - name: Adoption Wave 6 D25 gate G18
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g18 -- --exact
      - name: Adoption Wave 6 D25 gate G19
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_g19 -- --exact
      - name: Adoption Wave 6 D25 gate H01
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h01 -- --exact
      - name: Adoption Wave 6 D25 gate H04
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h04 -- --exact
      - name: Adoption Wave 6 D25 gate H07
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h07 -- --exact
      - name: Adoption Wave 6 D25 gate H08
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h08 -- --exact
      - name: Adoption Wave 6 D25 gate H09
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h09 -- --exact
      - name: Adoption Wave 6 D25 gate H10
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h10 -- --exact
      - name: Adoption Wave 6 D25 gate H11
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h11 -- --exact
      - name: Adoption Wave 6 D25 gate H13
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h13 -- --exact
      - name: Adoption Wave 6 D25 gate H15
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h15 -- --exact
      - name: Adoption Wave 6 D25 gate H16
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h16 -- --exact
      - name: Adoption Wave 6 D25 gate H17
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h17 -- --exact
      - name: Adoption Wave 6 D25 gate H18
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h18 -- --exact
      - name: Adoption Wave 6 D25 gate H19
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h19 -- --exact
      - name: Adoption Wave 6 D25 gate H20
        run: cargo test --locked -p rm-session --lib adopt_surfaces_wave6::tests::d25_h20 -- --exact
```

4. CI gates: `cargo fmt --all --check`, clippy
   `-D warnings`, `cargo test --workspace --locked`,
   editor vitest + typecheck. D41 spawns `python3` per
   workstream (71 runs, same as existing plugin
   tests); G subject scratch under
   `target/adopt-surfaces-wave6-g`, removed after.
5. Adjudicate the flagged legs (D17 label-as-surface,
   D28 weak ties, D30 shape-vs-browser, D46 G/H
   reversal) and promote only on CI green.
