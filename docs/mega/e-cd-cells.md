# Phase E writer 2 — Claimed cells, domains C+D (explicit)

Branch `mega/e-cd` off main `0487a33`. Companion to
`e-cd-evidence.md`.

## Claim rule

A cell is *claimed* here only as **code-exists evidence**:
a concrete record in `evidence_cd_render.rs` /
`evidence_cd_rig.rs` / `evidence_cd_perf_golden.rs` for that
workstream x dimension, referencing real code, with unit tests
written. **0 cells are closed by this pack.** Modules are not
wired into `lib.rs`, tests have not run, no golden fixture was
produced, no perf sample was measured, no tutorial was run.
Ledger counting belongs to the integrator after CI proof.

Claimed dimensions per workstream (9 of 50): **D01, D02, D03,
D09, D10, D12, D26, D27, D50** — with two partials stated
plainly:

- **D12 is a labelled cost model** (`ModelNotMeasured`), plus
  perf-loop judge specs for C09/C10/C19/C20/D14/D15/D16/D18.
  It is not a measured budget. Hardware numbers remain
  blocked-human (user's Vega 7 PC / real browsers).
- **D50 is role + runbook only** (`owner_person: None`).
  Named owners are a human decision; D50 cannot close until
  a person is named and the runbook is drilled.

D27 tutorials are step data against real symbols, not executed
walkthroughs. Golden producers (feeding D23 later) are specs
only — **D23 is not claimed** by this pack.

## Domain C claimed cells (180)

| WS | Claimed cells (D01 D02 D03 D09 D10 D12 D26 D27 D50) | Count |
| --- | --- | ---: |
| C01 Scene graph | RM-4001, RM-4002, RM-4003, RM-4009, RM-4010, RM-4012, RM-4026, RM-4027, RM-4050 | 9 |
| C02 Transform hierarchy | RM-4051, RM-4052, RM-4053, RM-4059, RM-4060, RM-4062, RM-4076, RM-4077, RM-4100 | 9 |
| C03 Geometry and mesh | RM-4101, RM-4102, RM-4103, RM-4109, RM-4110, RM-4112, RM-4126, RM-4127, RM-4150 | 9 |
| C04 Materials and PBR | RM-4151, RM-4152, RM-4153, RM-4159, RM-4160, RM-4162, RM-4176, RM-4177, RM-4200 | 9 |
| C05 Textures and samplers | RM-4201, RM-4202, RM-4203, RM-4209, RM-4210, RM-4212, RM-4226, RM-4227, RM-4250 | 9 |
| C06 Lighting | RM-4251, RM-4252, RM-4253, RM-4259, RM-4260, RM-4262, RM-4276, RM-4277, RM-4300 | 9 |
| C07 Shadows | RM-4301, RM-4302, RM-4303, RM-4309, RM-4310, RM-4312, RM-4326, RM-4327, RM-4350 | 9 |
| C08 Cameras | RM-4351, RM-4352, RM-4353, RM-4359, RM-4360, RM-4362, RM-4376, RM-4377, RM-4400 | 9 |
| C09 Culling and LOD | RM-4401, RM-4402, RM-4403, RM-4409, RM-4410, RM-4412, RM-4426, RM-4427, RM-4450 | 9 |
| C10 Instancing and batching | RM-4451, RM-4452, RM-4453, RM-4459, RM-4460, RM-4462, RM-4476, RM-4477, RM-4500 | 9 |
| C11 Render graph | RM-4501, RM-4502, RM-4503, RM-4509, RM-4510, RM-4512, RM-4526, RM-4527, RM-4550 | 9 |
| C12 WebGPU backend | RM-4551, RM-4552, RM-4553, RM-4559, RM-4560, RM-4562, RM-4576, RM-4577, RM-4600 | 9 |
| C13 WebGL2 fallback | RM-4601, RM-4602, RM-4603, RM-4609, RM-4610, RM-4612, RM-4626, RM-4627, RM-4650 | 9 |
| C14 Post-processing | RM-4651, RM-4652, RM-4653, RM-4659, RM-4660, RM-4662, RM-4676, RM-4677, RM-4700 | 9 |
| C15 Color management | RM-4701, RM-4702, RM-4703, RM-4709, RM-4710, RM-4712, RM-4726, RM-4727, RM-4750 | 9 |
| C16 Particles and effects | RM-4751, RM-4752, RM-4753, RM-4759, RM-4760, RM-4762, RM-4776, RM-4777, RM-4800 | 9 |
| C17 Terrain and environment | RM-4801, RM-4802, RM-4803, RM-4809, RM-4810, RM-4812, RM-4826, RM-4827, RM-4850 | 9 |
| C18 Text and 2D overlays | RM-4851, RM-4852, RM-4853, RM-4859, RM-4860, RM-4862, RM-4876, RM-4877, RM-4900 | 9 |
| C19 Performance and GPU memory | RM-4901, RM-4902, RM-4903, RM-4909, RM-4910, RM-4912, RM-4926, RM-4927, RM-4950 | 9 |
| C20 Renderer verification | RM-4951, RM-4952, RM-4953, RM-4959, RM-4960, RM-4962, RM-4976, RM-4977, RM-5000 | 9 |

## Domain D claimed cells (180)

| WS | Claimed cells (D01 D02 D03 D09 D10 D12 D26 D27 D50) | Count |
| --- | --- | ---: |
| D01 Skeleton model | RM-5001, RM-5002, RM-5003, RM-5009, RM-5010, RM-5012, RM-5026, RM-5027, RM-5050 | 9 |
| D02 Skinning | RM-5051, RM-5052, RM-5053, RM-5059, RM-5060, RM-5062, RM-5076, RM-5077, RM-5100 | 9 |
| D03 Rig builder and control rigs | RM-5101, RM-5102, RM-5103, RM-5109, RM-5110, RM-5112, RM-5126, RM-5127, RM-5150 | 9 |
| D04 Auto-rigging | RM-5151, RM-5152, RM-5153, RM-5159, RM-5160, RM-5162, RM-5176, RM-5177, RM-5200 | 9 |
| D05 IK and constraints | RM-5201, RM-5202, RM-5203, RM-5209, RM-5210, RM-5212, RM-5226, RM-5227, RM-5250 | 9 |
| D06 Retargeting | RM-5251, RM-5252, RM-5253, RM-5259, RM-5260, RM-5262, RM-5276, RM-5277, RM-5300 | 9 |
| D07 Facial rig | RM-5301, RM-5302, RM-5303, RM-5309, RM-5310, RM-5312, RM-5326, RM-5327, RM-5350 | 9 |
| D08 Lip-sync and visemes | RM-5351, RM-5352, RM-5353, RM-5359, RM-5360, RM-5362, RM-5376, RM-5377, RM-5400 | 9 |
| D09 Locomotion | RM-5401, RM-5402, RM-5403, RM-5409, RM-5410, RM-5412, RM-5426, RM-5427, RM-5450 | 9 |
| D10 State machines | RM-5451, RM-5452, RM-5453, RM-5459, RM-5460, RM-5462, RM-5476, RM-5477, RM-5500 | 9 |
| D11 Timeline and clips | RM-5501, RM-5502, RM-5503, RM-5509, RM-5510, RM-5512, RM-5526, RM-5527, RM-5550 | 9 |
| D12 Curve editor | RM-5551, RM-5552, RM-5553, RM-5559, RM-5560, RM-5562, RM-5576, RM-5577, RM-5600 | 9 |
| D13 Procedural animation | RM-5601, RM-5602, RM-5603, RM-5609, RM-5610, RM-5612, RM-5626, RM-5627, RM-5650 | 9 |
| D14 Crowds | RM-5651, RM-5652, RM-5653, RM-5659, RM-5660, RM-5662, RM-5676, RM-5677, RM-5700 | 9 |
| D15 Physics rigid bodies | RM-5701, RM-5702, RM-5703, RM-5709, RM-5710, RM-5712, RM-5726, RM-5727, RM-5750 | 9 |
| D16 Cloth and hair | RM-5751, RM-5752, RM-5753, RM-5759, RM-5760, RM-5762, RM-5776, RM-5777, RM-5800 | 9 |
| D17 Particles and destruction | RM-5801, RM-5802, RM-5803, RM-5809, RM-5810, RM-5812, RM-5826, RM-5827, RM-5850 | 9 |
| D18 Simulation caching | RM-5851, RM-5852, RM-5853, RM-5859, RM-5860, RM-5862, RM-5876, RM-5877, RM-5900 | 9 |
| D19 Animation compression and export | RM-5901, RM-5902, RM-5903, RM-5909, RM-5910, RM-5912, RM-5926, RM-5927, RM-5950 | 9 |
| D20 Character validation | RM-5951, RM-5952, RM-5953, RM-5959, RM-5960, RM-5962, RM-5976, RM-5977, RM-6000 | 9 |

**Total claimed as code-exists evidence: 360 of 2,000 cells
(40 workstreams x 9 dimensions). Closed: 0.**

## Not claimed (1,640 cells)

Every other dimension for C01..C20 and D01..D20, including
D04 session API, D05 RMScript, D06 editor, D07 MCP, D08
import/export, D11 determinism, D13 memory, D14 security,
D15 audit, D16 observability, D17 a11y/localization, D18
undo, D19 collaboration, D20 versioning, D21 unit tests
(tests here cover the evidence records, not each workstream's
own suite), D22 integration, D23 golden fixtures (specs only),
D24 fuzz, D25 CI gate, D28 templates, D29 CLI, D30 web,
D31 native, D32 distributed, D33 cache, D34 fallback, D35
quality tiers, D36 telemetry, D37 cost, D38 approvals, D39
backup, D40 concurrency, D41 plugins, D42 interoperability,
D43 asset pipeline, D44 privacy, D45 API compatibility, D46
deprecation, D47 release gate, D48 acceptance demo, D49 proof
artifact. Prior packs may evidence some of these; this pack
neither re-claims nor double-counts them.

## Remaining to close any claimed cell

1. Integrator wires the three modules; CI fmt/clippy/test green
   on the exact commit.
2. D12: perf loop fed measured samples; hardware-gated cases
   run on the user's Vega 7 PC / real browsers.
3. D23 (not claimed): golden producers run, fixtures committed
   as stats/hashes, judged in CI; look verdicts by human eyes.
4. D27: tutorials executed end to end by a new user/agent.
5. D50: owners named by the human; runbooks drilled.
