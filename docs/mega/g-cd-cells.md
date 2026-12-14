# Phase G writer 2 — Claimed cells, domains C+D remaining (explicit)

Branch `mega/g-cd` off main `0503e37` (Phase F ledger,
2,615/10,000). Companion to `g-cd-evidence.md`.

## Claim rule

A cell is *claimed* here only as **code-exists evidence** for
integrator adjudication after wiring + green CI on the exact
commit, plus (for D12) an archived measured-sample report
judged Pass with ready provenance. **0 cells are closed by
this pack.** Modules are not wired into `lib.rs`, tests have
not run, no golden hash was recorded, no perf sample was
measured by this writer.

Prior counted, never re-claimed: Phase B rig 172 cells; Phase
E C 120 + D 34 (D01/D02/D03/D09/D10/D26); Phase F C 82 + D 36
(D11/D13/D21/D23 non-table/D25/D34/D35 subset). Phase F
counted zero for table-only D23 (8) and D12 (6); this pack
does **not** re-claim table-only D23, and claims D12 only for
the 3 cells with no prior D12 claim (C09 RM-4412, C10
RM-4462, D18 RM-5862). D14/D15/D16 measured samples
strengthen Phase B cost-model D12 cells, not new claims.
Prior-dimension overlaps inside the claimed set are excluded
in code: D01 D20 and D04/D13 D24 (Phase B).

Claimed after CI: **240 cells** = C 122 + D 118. Base per
workstream: D15 provenance record, D20 manifest schema
versioning + legacy migration, D22 produce/record/parse/judge
integration, D24 seeded property sweeps, D27 executable
tutorial, D49 manifest/report proof artifact.

Honest adjudication range: **121..=240**. The floor counts
only D12 (3, Pass-gated) + D22 (40) + D24 (38) + D49 (40).
The integrator may zero D15/D20 as pipeline-generic rather
than per-workstream proof (79 cells: D15 x40, D20 x39) and
D27 as executed-in-CI but not a new-user walkthrough (40
cells), exactly as Phase E/F zeroed described-but-unexecuted
D27. Claim validators in code enforce the totals and the
prior-overlap exclusions; they cannot enforce this judgement.

## Domain C claimed-after-CI cells (122)

| WS | Claimed cells | Count |
| --- | --- | ---: |
| C01 Scene graph | RM-4015 (D15), RM-4020 (D20), RM-4022 (D22), RM-4024 (D24), RM-4027 (D27), RM-4049 (D49) | 6 |
| C02 Transform hierarchy | RM-4065 (D15), RM-4070 (D20), RM-4072 (D22), RM-4074 (D24), RM-4077 (D27), RM-4099 (D49) | 6 |
| C03 Geometry and mesh | RM-4115 (D15), RM-4120 (D20), RM-4122 (D22), RM-4124 (D24), RM-4127 (D27), RM-4149 (D49) | 6 |
| C04 Materials and PBR | RM-4165 (D15), RM-4170 (D20), RM-4172 (D22), RM-4174 (D24), RM-4177 (D27), RM-4199 (D49) | 6 |
| C05 Textures and samplers | RM-4215 (D15), RM-4220 (D20), RM-4222 (D22), RM-4224 (D24), RM-4227 (D27), RM-4249 (D49) | 6 |
| C06 Lighting | RM-4265 (D15), RM-4270 (D20), RM-4272 (D22), RM-4274 (D24), RM-4277 (D27), RM-4299 (D49) | 6 |
| C07 Shadows | RM-4315 (D15), RM-4320 (D20), RM-4322 (D22), RM-4324 (D24), RM-4327 (D27), RM-4349 (D49) | 6 |
| C08 Cameras | RM-4365 (D15), RM-4370 (D20), RM-4372 (D22), RM-4374 (D24), RM-4377 (D27), RM-4399 (D49) | 6 |
| C09 Culling and LOD | RM-4412 (D12), RM-4415 (D15), RM-4420 (D20), RM-4422 (D22), RM-4424 (D24), RM-4427 (D27), RM-4449 (D49) | 7 |
| C10 Instancing and batching | RM-4462 (D12), RM-4465 (D15), RM-4470 (D20), RM-4472 (D22), RM-4474 (D24), RM-4477 (D27), RM-4499 (D49) | 7 |
| C11 Render graph | RM-4515 (D15), RM-4520 (D20), RM-4522 (D22), RM-4524 (D24), RM-4527 (D27), RM-4549 (D49) | 6 |
| C12 WebGPU backend | RM-4565 (D15), RM-4570 (D20), RM-4572 (D22), RM-4574 (D24), RM-4577 (D27), RM-4599 (D49) | 6 |
| C13 WebGL2 fallback | RM-4615 (D15), RM-4620 (D20), RM-4622 (D22), RM-4624 (D24), RM-4627 (D27), RM-4649 (D49) | 6 |
| C14 Post-processing | RM-4665 (D15), RM-4670 (D20), RM-4672 (D22), RM-4674 (D24), RM-4677 (D27), RM-4699 (D49) | 6 |
| C15 Color management | RM-4715 (D15), RM-4720 (D20), RM-4722 (D22), RM-4724 (D24), RM-4727 (D27), RM-4749 (D49) | 6 |
| C16 Particles and effects | RM-4765 (D15), RM-4770 (D20), RM-4772 (D22), RM-4774 (D24), RM-4777 (D27), RM-4799 (D49) | 6 |
| C17 Terrain and environment | RM-4815 (D15), RM-4820 (D20), RM-4822 (D22), RM-4824 (D24), RM-4827 (D27), RM-4849 (D49) | 6 |
| C18 Text and 2D overlays | RM-4865 (D15), RM-4870 (D20), RM-4872 (D22), RM-4874 (D24), RM-4877 (D27), RM-4899 (D49) | 6 |
| C19 Performance and GPU memory | RM-4915 (D15), RM-4920 (D20), RM-4922 (D22), RM-4924 (D24), RM-4927 (D27), RM-4949 (D49) | 6 |
| C20 Renderer verification | RM-4965 (D15), RM-4970 (D20), RM-4972 (D22), RM-4974 (D24), RM-4977 (D27), RM-4999 (D49) | 6 |

## Domain D claimed-after-CI cells (118)

| WS | Claimed cells | Count |
| --- | --- | ---: |
| D01 Skeleton model | RM-5015 (D15), RM-5022 (D22), RM-5024 (D24), RM-5027 (D27), RM-5049 (D49) | 5 |
| D02 Skinning | RM-5065 (D15), RM-5070 (D20), RM-5072 (D22), RM-5074 (D24), RM-5077 (D27), RM-5099 (D49) | 6 |
| D03 Rig builder and control rigs | RM-5115 (D15), RM-5120 (D20), RM-5122 (D22), RM-5124 (D24), RM-5127 (D27), RM-5149 (D49) | 6 |
| D04 Auto-rigging | RM-5165 (D15), RM-5170 (D20), RM-5172 (D22), RM-5177 (D27), RM-5199 (D49) | 5 |
| D05 IK and constraints | RM-5215 (D15), RM-5220 (D20), RM-5222 (D22), RM-5224 (D24), RM-5227 (D27), RM-5249 (D49) | 6 |
| D06 Retargeting | RM-5265 (D15), RM-5270 (D20), RM-5272 (D22), RM-5274 (D24), RM-5277 (D27), RM-5299 (D49) | 6 |
| D07 Facial rig | RM-5315 (D15), RM-5320 (D20), RM-5322 (D22), RM-5324 (D24), RM-5327 (D27), RM-5349 (D49) | 6 |
| D08 Lip-sync and visemes | RM-5365 (D15), RM-5370 (D20), RM-5372 (D22), RM-5374 (D24), RM-5377 (D27), RM-5399 (D49) | 6 |
| D09 Locomotion | RM-5415 (D15), RM-5420 (D20), RM-5422 (D22), RM-5424 (D24), RM-5427 (D27), RM-5449 (D49) | 6 |
| D10 State machines | RM-5465 (D15), RM-5470 (D20), RM-5472 (D22), RM-5474 (D24), RM-5477 (D27), RM-5499 (D49) | 6 |
| D11 Timeline and clips | RM-5515 (D15), RM-5520 (D20), RM-5522 (D22), RM-5524 (D24), RM-5527 (D27), RM-5549 (D49) | 6 |
| D12 Curve editor | RM-5565 (D15), RM-5570 (D20), RM-5572 (D22), RM-5574 (D24), RM-5577 (D27), RM-5599 (D49) | 6 |
| D13 Procedural animation | RM-5615 (D15), RM-5620 (D20), RM-5622 (D22), RM-5627 (D27), RM-5649 (D49) | 5 |
| D14 Crowds | RM-5665 (D15), RM-5670 (D20), RM-5672 (D22), RM-5674 (D24), RM-5677 (D27), RM-5699 (D49) | 6 |
| D15 Physics rigid bodies | RM-5715 (D15), RM-5720 (D20), RM-5722 (D22), RM-5724 (D24), RM-5727 (D27), RM-5749 (D49) | 6 |
| D16 Cloth and hair | RM-5765 (D15), RM-5770 (D20), RM-5772 (D22), RM-5774 (D24), RM-5777 (D27), RM-5799 (D49) | 6 |
| D17 Particles and destruction | RM-5815 (D15), RM-5820 (D20), RM-5822 (D22), RM-5824 (D24), RM-5827 (D27), RM-5849 (D49) | 6 |
| D18 Simulation caching | RM-5862 (D12), RM-5865 (D15), RM-5870 (D20), RM-5872 (D22), RM-5874 (D24), RM-5877 (D27), RM-5899 (D49) | 7 |
| D19 Animation compression and export | RM-5915 (D15), RM-5920 (D20), RM-5922 (D22), RM-5924 (D24), RM-5927 (D27), RM-5949 (D49) | 6 |
| D20 Character validation | RM-5965 (D15), RM-5970 (D20), RM-5972 (D22), RM-5974 (D24), RM-5977 (D27), RM-5999 (D49) | 6 |

## Not claimed (partial / blocked, honest)

- **Table-only D23 (8)**: C07 RM-4323, C12 RM-4573, C13
  RM-4623, C14 RM-4673, C17 RM-4823, C18 RM-4873, C19
  RM-4923, C20 RM-4973. Their table hashes now record and
  judge, but the image/frame golden still awaits
  human/hardware verdict. Not claimed.
- **D12 hardware leg**: C19 RM-4912, C20 RM-4962 blocked-human
  (Vega 7 PC / real browsers). Software samples are rejected
  for these cases in code. All other workstreams have no
  perf-loop case and claim no D12.
- **D50 ownership**: blocked-human x40 (named person +
  drilled runbook). Unchanged.
- **Surfaces D04-D08/D29/D30, D14 security, D16
  observability, D17 a11y/localization, D18 undo, D19
  collaboration, D28 templates, D31-D48 governance/platform
  dims** (except where Phase B already counted them for
  domain D): real machinery exists at platform level or in
  other packs, but this pack adds no per-workstream proof for
  them and claims none. The manifest's hash-only storage is
  D44-adjacent privacy minimization, explicitly not claimed
  as D44.
- **D48 acceptance demo**: tutorials/integration reports are
  not acceptance demos. Not claimed.

## Remaining to close any claimed cell

1. Integrator declares `evidence3_cd_golden` +
   `evidence3_cd_bench` in rm-render `lib.rs` and
   `evidence3_cd_rig` in rm-animation `lib.rs`; CI
   fmt/clippy/test green on the exact commit. Existing core
   job executes producers, manifest judging, property sweeps,
   tutorials and bench generation.
2. Recording leg: archive integration reports + manifest text
   (commit = `GITHUB_SHA`) as CI artifacts; record the 40
   producer hashes in the Phase G ledger. Later Drift blocks
   unless the update gate passes in the same commit.
3. Counting leg for D12: CI generates warmup=5/measured=60
   samples per case with real identity (`RM_BENCH_CPU`,
   `GITHUB_SHA`, measured RSS), judges, archives report lines.
   D12 counts only on provenance_ready + Pass; Fail counts
   zero and is reported, never retuned away.
4. Adjudicate the 121..=240 range conservatively.
