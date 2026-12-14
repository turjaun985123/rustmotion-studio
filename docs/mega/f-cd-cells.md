# Phase F writer 2 — Claimed cells, domains C+D remaining dimensions (explicit)

Branch `mega/f-cd` off main `38dd7bb`. Companion to `f-cd-evidence.md`.

## Claim rule

A cell is *claimed* here only as **code-exists evidence** for
integrator adjudication after wiring + green CI on the exact
commit. **0 cells are closed by this pack.** Modules are not
wired into `lib.rs`, tests have not run, no perf sample was
measured, no fixture hash was recorded (hashes come from the
first green CI run; inventing them would be fabrication).

Prior counted, never re-claimed: Phase B rig pack 172 cells
(domain D, encoded per workstream as `prior_dims` in
`evidence2_cd_rig.rs`, validator-checked to total 172); Phase E
C 120 + D 34 cells in D01/D02/D03/D09/D10/D26; Phase C 265
surface instances and Phase D/E execution instances (instances,
not dimension cells). Phase E described D12/D27/D50 for C+D and
counted zero; those three dimensions are in scope here.

Claimed after CI: **132 cells** = C 92 + D 40, with two honest
adjudication ranges: 8 C D23 cells are table-only (image/frame
golden awaiting human/hardware verdict), so C may count 84;
D12 for D14/D15/D16 overlaps a Phase B cost-model claim, so D
may count 37 if the integrator rules the cell already covered
(the measured-sample leg is new either way; D18 D12 was never
claimed). Honest range: **121..=132**.

## Domain C claimed-after-CI cells (92)

Base per workstream: D11 determinism, D21 unit tests, D23 golden producer executed in CI, D25 CI gate. Extras: D13 memory (C05/C09/C10/C11/C19), D34 fallback (C12/C13/C19), D35 quality tiers (C14/C19), D12 measured perf samples (C09/C10; C19/C20 hardware-gated, blocked).

| WS | Claimed cells | Count |
| --- | --- | ---: |
| C01 Scene graph | RM-4011 (D11), RM-4021 (D21), RM-4023 (D23), RM-4025 (D25) | 4 |
| C02 Transform hierarchy | RM-4061 (D11), RM-4071 (D21), RM-4073 (D23), RM-4075 (D25) | 4 |
| C03 Geometry and mesh | RM-4111 (D11), RM-4121 (D21), RM-4123 (D23), RM-4125 (D25) | 4 |
| C04 Materials and PBR | RM-4161 (D11), RM-4171 (D21), RM-4173 (D23), RM-4175 (D25) | 4 |
| C05 Textures and samplers | RM-4211 (D11), RM-4213 (D13), RM-4221 (D21), RM-4223 (D23), RM-4225 (D25) | 5 |
| C06 Lighting | RM-4261 (D11), RM-4271 (D21), RM-4273 (D23), RM-4275 (D25) | 4 |
| C07 Shadows | RM-4311 (D11), RM-4321 (D21), RM-4323 (D23), RM-4325 (D25) | 4 |
| C08 Cameras | RM-4361 (D11), RM-4371 (D21), RM-4373 (D23), RM-4375 (D25) | 4 |
| C09 Culling and LOD | RM-4411 (D11), RM-4412 (D12), RM-4413 (D13), RM-4421 (D21), RM-4423 (D23), RM-4425 (D25) | 6 |
| C10 Instancing and batching | RM-4461 (D11), RM-4462 (D12), RM-4463 (D13), RM-4471 (D21), RM-4473 (D23), RM-4475 (D25) | 6 |
| C11 Render graph | RM-4511 (D11), RM-4513 (D13), RM-4521 (D21), RM-4523 (D23), RM-4525 (D25) | 5 |
| C12 WebGPU backend | RM-4561 (D11), RM-4571 (D21), RM-4573 (D23), RM-4575 (D25), RM-4584 (D34) | 5 |
| C13 WebGL2 fallback | RM-4611 (D11), RM-4621 (D21), RM-4623 (D23), RM-4625 (D25), RM-4634 (D34) | 5 |
| C14 Post-processing | RM-4661 (D11), RM-4671 (D21), RM-4673 (D23), RM-4675 (D25), RM-4685 (D35) | 5 |
| C15 Color management | RM-4711 (D11), RM-4721 (D21), RM-4723 (D23), RM-4725 (D25) | 4 |
| C16 Particles and effects | RM-4761 (D11), RM-4771 (D21), RM-4773 (D23), RM-4775 (D25) | 4 |
| C17 Terrain and environment | RM-4811 (D11), RM-4821 (D21), RM-4823 (D23), RM-4825 (D25) | 4 |
| C18 Text and 2D overlays | RM-4861 (D11), RM-4871 (D21), RM-4873 (D23), RM-4875 (D25) | 4 |
| C19 Performance and GPU memory | RM-4911 (D11), RM-4913 (D13), RM-4921 (D21), RM-4923 (D23), RM-4925 (D25), RM-4934 (D34), RM-4935 (D35) | 7 |
| C20 Renderer verification | RM-4961 (D11), RM-4971 (D21), RM-4973 (D23), RM-4975 (D25) | 4 |

Total C: 92. Table-only D23 (integrator may exclude): C07 RM-4323, C12 RM-4573, C13 RM-4623, C14 RM-4673, C17 RM-4823, C18 RM-4873, C19 RM-4923, C20 RM-4973.

## Domain D claimed-after-CI cells (40)

D25 CI gate for all 20; D23 golden producer for the 16 workstreams Phase B did not already claim it for (excluded: D02, D05, D15, D17); D12 measured perf samples for D14/D15/D16/D18.

| WS | Claimed cells | Count |
| --- | --- | ---: |
| D01 Skeleton model | RM-5023 (D23), RM-5025 (D25) | 2 |
| D02 Skinning | RM-5075 (D25) | 1 |
| D03 Rig builder and control rigs | RM-5123 (D23), RM-5125 (D25) | 2 |
| D04 Auto-rigging | RM-5173 (D23), RM-5175 (D25) | 2 |
| D05 IK and constraints | RM-5225 (D25) | 1 |
| D06 Retargeting | RM-5273 (D23), RM-5275 (D25) | 2 |
| D07 Facial rig | RM-5323 (D23), RM-5325 (D25) | 2 |
| D08 Lip-sync and visemes | RM-5373 (D23), RM-5375 (D25) | 2 |
| D09 Locomotion | RM-5423 (D23), RM-5425 (D25) | 2 |
| D10 State machines | RM-5473 (D23), RM-5475 (D25) | 2 |
| D11 Timeline and clips | RM-5523 (D23), RM-5525 (D25) | 2 |
| D12 Curve editor | RM-5573 (D23), RM-5575 (D25) | 2 |
| D13 Procedural animation | RM-5623 (D23), RM-5625 (D25) | 2 |
| D14 Crowds | RM-5662 (D12), RM-5673 (D23), RM-5675 (D25) | 3 |
| D15 Physics rigid bodies | RM-5712 (D12), RM-5725 (D25) | 2 |
| D16 Cloth and hair | RM-5762 (D12), RM-5773 (D23), RM-5775 (D25) | 3 |
| D17 Particles and destruction | RM-5825 (D25) | 1 |
| D18 Simulation caching | RM-5862 (D12), RM-5873 (D23), RM-5875 (D25) | 3 |
| D19 Animation compression and export | RM-5923 (D23), RM-5925 (D25) | 2 |
| D20 Character validation | RM-5973 (D23), RM-5975 (D25) | 2 |

Total D: 40. D12 overlap adjudication: D14 RM-5662, D15 RM-5712, D16 RM-5762 (Phase B cost-model D12 already counted; measured leg new). D18 RM-5862 has no prior D12 claim.

## Not claimed (partial / blocked, honest)

Every other remaining dimension for C01..C20 and D01..D20
(44 remaining dimensions per workstream in code:
`CD2_REMAINING_DIMS` / `CD2_RIG_REMAINING_DIMS`):

- **D04-D08 surfaces, D29 CLI, D30 web**: Phase C counted the
  generic pack surfaces (53 commands/tools, 69 builtins, 25 web
  commands, 12 panels) as instances; per-workstream richer
  surfaces are not evidenced here. Partial.
- **D14 security, D15 audit, D16 observability, D17 a11y/
  localization, D18 undo, D19 collaboration, D20 versioning**:
  real machinery exists elsewhere (capability gates, audit log,
  host hooks, Bangla shaping/visemes, journal undo, collab diff,
  migrations) but not as per-C/D-workstream proof. Partial,
  except where Phase B already counted them for domain D
  (encoded in `prior_dims`).
- **D22 integration, D24 fuzz/property, D28 templates, D31
  native, D32 distributed, D33 cache, D36 telemetry, D37 cost,
  D38 approvals, D39 backup, D40 concurrency, D41 plugins, D42
  interoperability, D43 asset pipeline, D44 privacy, D45 API
  compatibility, D46 deprecation, D47 release gate, D48
  acceptance demo, D49 proof artifact**: partial or owned by
  other domains/packs; this pack neither re-claims nor
  double-counts them.
- **D27 tutorials**: Phase E step data still not executed as
  walkthroughs. Partial. Producer tests are not tutorials.
- **D50 ownership**: blocked-human for all 40 workstreams
  (named person + drilled runbook required by 00-dimensions.md).
- **D12 hardware leg**: C19/C20 blocked-human (Vega 7 PC / real
  browsers); software samples can never satisfy them.

## Remaining to close any claimed cell

1. Integrator declares the three modules in `lib.rs`
   (rm-render: `evidence2_cd_render`, `evidence2_cd_sim`;
   rm-animation: `evidence2_cd_rig`), CI fmt/clippy/test green
   on the exact commit. Existing core job executes all 40
   golden producers; no workflow edit needed for that leg.
2. Record the 40 `Cd2GoldenRow` hashes from the first green run
   in the Phase F ledger entry (fixture identity; later changes
   follow proof_golden update discipline).
3. Perf leg: CI feeds measured per-frame samples into
   `Cd2BenchInput` (see f-cd-evidence.md); D12 cells count only
   for cases judged Pass/Fail on measured samples, never from
   the synthetic judge vectors.
4. Adjudicate the two ranges above (table-only D23, D12
   overlap) and count conservatively.

