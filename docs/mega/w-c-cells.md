# Write-only writer domain C — remaining cells (RM-4001..5000)

Branch `mega/w-c` off `origin/main` (`84f89c2`, Phase G ledger
2,917/10,000). **Write-only: no CI run, no local build, modules
not wired into `lib.rs`. 0 cells closed by this branch.**
Counting belongs to the integrator after wiring + green CI on
the exact commit, and only for cells actually executed through
live hosts (Phase G generic-envelope precedent).

## Accounting (exact partition of 1,000)

| Slice | Cells | Basis |
| --- | ---: | --- |
| Counted Phases E/F/G | 264 | E: D01/D02/D03/D09/D10/D26 x20=120. F: D11/D21/D25 x20 + D23 non-table x12 + D13 x5 (C05/C09/C10/C11/C19) + D34 x3 (C12/C13/C19) + D35 x2 (C14/C19) = 82. G: D22/D24/D49 x20 + D12 C09/C10 = 62 |
| Phase H pending (`mega/h-cdef`) | 60 | D15/D20/D27 x20, claimed there, not re-claimed here |
| **Remaining, written here** | **676** | table below; validator in `write_c_catalog` proves the partition |
| of which blocked-human | 30 | D50 x20 (named owner), D12 C19/C20 (Vega 7 / real browsers), D23 table-only x8 (C07/C12/C13/C14/C17/C18/C19/C20 image verdict). Machinery written; cells cannot close on code+CI |

## Files (new only, 2,989 lines, 39 unit tests written, unrun)

| File | Dimensions | Contents |
| --- | --- | --- |
| `crates/rm-core/src/write_c_catalog.rs` | accounting | Per-WS facts (entity/unit/panel/formats/commands/preset/Bangla label/budgets), counted/H/remaining partition validator |
| `crates/rm-core/src/write_c_surfaces.rs` | D04 D05 D06 D07 D08 D29 D30 D31 D42 D45 | Typed commands executed on real session state with capability+range checks and exact undo; RMScript render/parse, editor panels+shortcuts, MCP tool schemas with approval flags, import/export manifest round-trip with named losses, CLI parse + machine-readable output, web/native tier plans with named web losses, DCC node mapping, breaking-change + semver gate |
| `crates/rm-core/src/write_c_govern.rs` | D14 D16 D17 D18 D19 D28 D36 D37 D38 D39 D40 D41 D43 D44 D46 D47 D48 D50 | Role capabilities, content-free metrics/status, EN/BN labels + WCAG contrast + text direction, checksummed undo journal with torn-write detection, diff + 3-way merge conflicts, presets applied through the command path, opt-in telemetry allowlist, cost estimate, approval quorum (no self-approve), snapshot backup/restore, leases with stale-version rejection, capability-scoped plugin hooks, asset license/hash/relink, privacy minimization/redaction/retention, deprecation warnings, release gate, executable acceptance demo per WS, D50 runbook with `owner_person: None` |
| `crates/rm-render/src/write_c_runtime.rs` | D12 D13 D23 D32 D33 D34 D35 | Measured-sample perf judge (p95, >=30 samples, provenance, software rejected for C19/C20), bounded memory tracker with LRU eviction, table-golden judge (Pending until named reviewer + distinct image hash + `hardware:` env + approval bound to table hash), distributed chunk/retry/artifact-hash, versioned cache + bounded streaming window, named-loss fallback for all 20 WS, monotonic quality tiers |
| `crates/rm-render/src/write_c_domain.rs` | depth for C01..C20 | Prefab variants, normal matrix, morph/skinned bounds, material-graph compile, BC7/ETC2/ASTC sizing, SH irradiance, contact shadows, anamorphic/tilt-shift, Hi-Z test, indirect-draw compaction, pass fusion, WebGPU negotiation, WebGL2 downgrade, SSAO kernel/SSR steps, calibration + delta-E, particle depth sort, splat/LOD morph, Bangla cluster segmentation (virama conjuncts), timestamp plan, backend frame diff (mean/max/PSNR) |

## Remaining cells written (676)

| WS | Dimensions | Cells | Count |
| --- | --- | --- | ---: |
| C01 Scene graph | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4004, RM-4005, RM-4006, RM-4007, RM-4008, RM-4012, RM-4013, RM-4014, RM-4016, RM-4017, RM-4018, RM-4019, RM-4028, RM-4029, RM-4030, RM-4031, RM-4032, RM-4033, RM-4034, RM-4035, RM-4036, RM-4037, RM-4038, RM-4039, RM-4040, RM-4041, RM-4042, RM-4043, RM-4044, RM-4045, RM-4046, RM-4047, RM-4048, RM-4050 | 34 |
| C02 Transform hierarchy | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4054, RM-4055, RM-4056, RM-4057, RM-4058, RM-4062, RM-4063, RM-4064, RM-4066, RM-4067, RM-4068, RM-4069, RM-4078, RM-4079, RM-4080, RM-4081, RM-4082, RM-4083, RM-4084, RM-4085, RM-4086, RM-4087, RM-4088, RM-4089, RM-4090, RM-4091, RM-4092, RM-4093, RM-4094, RM-4095, RM-4096, RM-4097, RM-4098, RM-4100 | 34 |
| C03 Geometry and mesh | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4104, RM-4105, RM-4106, RM-4107, RM-4108, RM-4112, RM-4113, RM-4114, RM-4116, RM-4117, RM-4118, RM-4119, RM-4128, RM-4129, RM-4130, RM-4131, RM-4132, RM-4133, RM-4134, RM-4135, RM-4136, RM-4137, RM-4138, RM-4139, RM-4140, RM-4141, RM-4142, RM-4143, RM-4144, RM-4145, RM-4146, RM-4147, RM-4148, RM-4150 | 34 |
| C04 Materials and PBR | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4154, RM-4155, RM-4156, RM-4157, RM-4158, RM-4162, RM-4163, RM-4164, RM-4166, RM-4167, RM-4168, RM-4169, RM-4178, RM-4179, RM-4180, RM-4181, RM-4182, RM-4183, RM-4184, RM-4185, RM-4186, RM-4187, RM-4188, RM-4189, RM-4190, RM-4191, RM-4192, RM-4193, RM-4194, RM-4195, RM-4196, RM-4197, RM-4198, RM-4200 | 34 |
| C05 Textures and samplers | D04 D05 D06 D07 D08 D12 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4204, RM-4205, RM-4206, RM-4207, RM-4208, RM-4212, RM-4214, RM-4216, RM-4217, RM-4218, RM-4219, RM-4228, RM-4229, RM-4230, RM-4231, RM-4232, RM-4233, RM-4234, RM-4235, RM-4236, RM-4237, RM-4238, RM-4239, RM-4240, RM-4241, RM-4242, RM-4243, RM-4244, RM-4245, RM-4246, RM-4247, RM-4248, RM-4250 | 33 |
| C06 Lighting | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4254, RM-4255, RM-4256, RM-4257, RM-4258, RM-4262, RM-4263, RM-4264, RM-4266, RM-4267, RM-4268, RM-4269, RM-4278, RM-4279, RM-4280, RM-4281, RM-4282, RM-4283, RM-4284, RM-4285, RM-4286, RM-4287, RM-4288, RM-4289, RM-4290, RM-4291, RM-4292, RM-4293, RM-4294, RM-4295, RM-4296, RM-4297, RM-4298, RM-4300 | 34 |
| C07 Shadows | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4304, RM-4305, RM-4306, RM-4307, RM-4308, RM-4312, RM-4313, RM-4314, RM-4316, RM-4317, RM-4318, RM-4319, RM-4323, RM-4328, RM-4329, RM-4330, RM-4331, RM-4332, RM-4333, RM-4334, RM-4335, RM-4336, RM-4337, RM-4338, RM-4339, RM-4340, RM-4341, RM-4342, RM-4343, RM-4344, RM-4345, RM-4346, RM-4347, RM-4348, RM-4350 | 35 |
| C08 Cameras | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4354, RM-4355, RM-4356, RM-4357, RM-4358, RM-4362, RM-4363, RM-4364, RM-4366, RM-4367, RM-4368, RM-4369, RM-4378, RM-4379, RM-4380, RM-4381, RM-4382, RM-4383, RM-4384, RM-4385, RM-4386, RM-4387, RM-4388, RM-4389, RM-4390, RM-4391, RM-4392, RM-4393, RM-4394, RM-4395, RM-4396, RM-4397, RM-4398, RM-4400 | 34 |
| C09 Culling and LOD | D04 D05 D06 D07 D08 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4404, RM-4405, RM-4406, RM-4407, RM-4408, RM-4414, RM-4416, RM-4417, RM-4418, RM-4419, RM-4428, RM-4429, RM-4430, RM-4431, RM-4432, RM-4433, RM-4434, RM-4435, RM-4436, RM-4437, RM-4438, RM-4439, RM-4440, RM-4441, RM-4442, RM-4443, RM-4444, RM-4445, RM-4446, RM-4447, RM-4448, RM-4450 | 32 |
| C10 Instancing and batching | D04 D05 D06 D07 D08 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4454, RM-4455, RM-4456, RM-4457, RM-4458, RM-4464, RM-4466, RM-4467, RM-4468, RM-4469, RM-4478, RM-4479, RM-4480, RM-4481, RM-4482, RM-4483, RM-4484, RM-4485, RM-4486, RM-4487, RM-4488, RM-4489, RM-4490, RM-4491, RM-4492, RM-4493, RM-4494, RM-4495, RM-4496, RM-4497, RM-4498, RM-4500 | 32 |
| C11 Render graph | D04 D05 D06 D07 D08 D12 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4504, RM-4505, RM-4506, RM-4507, RM-4508, RM-4512, RM-4514, RM-4516, RM-4517, RM-4518, RM-4519, RM-4528, RM-4529, RM-4530, RM-4531, RM-4532, RM-4533, RM-4534, RM-4535, RM-4536, RM-4537, RM-4538, RM-4539, RM-4540, RM-4541, RM-4542, RM-4543, RM-4544, RM-4545, RM-4546, RM-4547, RM-4548, RM-4550 | 33 |
| C12 WebGPU backend | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4554, RM-4555, RM-4556, RM-4557, RM-4558, RM-4562, RM-4563, RM-4564, RM-4566, RM-4567, RM-4568, RM-4569, RM-4573, RM-4578, RM-4579, RM-4580, RM-4581, RM-4582, RM-4583, RM-4585, RM-4586, RM-4587, RM-4588, RM-4589, RM-4590, RM-4591, RM-4592, RM-4593, RM-4594, RM-4595, RM-4596, RM-4597, RM-4598, RM-4600 | 34 |
| C13 WebGL2 fallback | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4604, RM-4605, RM-4606, RM-4607, RM-4608, RM-4612, RM-4613, RM-4614, RM-4616, RM-4617, RM-4618, RM-4619, RM-4623, RM-4628, RM-4629, RM-4630, RM-4631, RM-4632, RM-4633, RM-4635, RM-4636, RM-4637, RM-4638, RM-4639, RM-4640, RM-4641, RM-4642, RM-4643, RM-4644, RM-4645, RM-4646, RM-4647, RM-4648, RM-4650 | 34 |
| C14 Post-processing | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D34 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4654, RM-4655, RM-4656, RM-4657, RM-4658, RM-4662, RM-4663, RM-4664, RM-4666, RM-4667, RM-4668, RM-4669, RM-4673, RM-4678, RM-4679, RM-4680, RM-4681, RM-4682, RM-4683, RM-4684, RM-4686, RM-4687, RM-4688, RM-4689, RM-4690, RM-4691, RM-4692, RM-4693, RM-4694, RM-4695, RM-4696, RM-4697, RM-4698, RM-4700 | 34 |
| C15 Color management | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4704, RM-4705, RM-4706, RM-4707, RM-4708, RM-4712, RM-4713, RM-4714, RM-4716, RM-4717, RM-4718, RM-4719, RM-4728, RM-4729, RM-4730, RM-4731, RM-4732, RM-4733, RM-4734, RM-4735, RM-4736, RM-4737, RM-4738, RM-4739, RM-4740, RM-4741, RM-4742, RM-4743, RM-4744, RM-4745, RM-4746, RM-4747, RM-4748, RM-4750 | 34 |
| C16 Particles and effects | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4754, RM-4755, RM-4756, RM-4757, RM-4758, RM-4762, RM-4763, RM-4764, RM-4766, RM-4767, RM-4768, RM-4769, RM-4778, RM-4779, RM-4780, RM-4781, RM-4782, RM-4783, RM-4784, RM-4785, RM-4786, RM-4787, RM-4788, RM-4789, RM-4790, RM-4791, RM-4792, RM-4793, RM-4794, RM-4795, RM-4796, RM-4797, RM-4798, RM-4800 | 34 |
| C17 Terrain and environment | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4804, RM-4805, RM-4806, RM-4807, RM-4808, RM-4812, RM-4813, RM-4814, RM-4816, RM-4817, RM-4818, RM-4819, RM-4823, RM-4828, RM-4829, RM-4830, RM-4831, RM-4832, RM-4833, RM-4834, RM-4835, RM-4836, RM-4837, RM-4838, RM-4839, RM-4840, RM-4841, RM-4842, RM-4843, RM-4844, RM-4845, RM-4846, RM-4847, RM-4848, RM-4850 | 35 |
| C18 Text and 2D overlays | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4854, RM-4855, RM-4856, RM-4857, RM-4858, RM-4862, RM-4863, RM-4864, RM-4866, RM-4867, RM-4868, RM-4869, RM-4873, RM-4878, RM-4879, RM-4880, RM-4881, RM-4882, RM-4883, RM-4884, RM-4885, RM-4886, RM-4887, RM-4888, RM-4889, RM-4890, RM-4891, RM-4892, RM-4893, RM-4894, RM-4895, RM-4896, RM-4897, RM-4898, RM-4900 | 35 |
| C19 Performance and GPU memory | D04 D05 D06 D07 D08 D12 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4904, RM-4905, RM-4906, RM-4907, RM-4908, RM-4912, RM-4914, RM-4916, RM-4917, RM-4918, RM-4919, RM-4923, RM-4928, RM-4929, RM-4930, RM-4931, RM-4932, RM-4933, RM-4936, RM-4937, RM-4938, RM-4939, RM-4940, RM-4941, RM-4942, RM-4943, RM-4944, RM-4945, RM-4946, RM-4947, RM-4948, RM-4950 | 32 |
| C20 Renderer verification | D04 D05 D06 D07 D08 D12 D13 D14 D16 D17 D18 D19 D23 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-4954, RM-4955, RM-4956, RM-4957, RM-4958, RM-4962, RM-4963, RM-4964, RM-4966, RM-4967, RM-4968, RM-4969, RM-4973, RM-4978, RM-4979, RM-4980, RM-4981, RM-4982, RM-4983, RM-4984, RM-4985, RM-4986, RM-4987, RM-4988, RM-4989, RM-4990, RM-4991, RM-4992, RM-4993, RM-4994, RM-4995, RM-4996, RM-4997, RM-4998, RM-5000 | 35 |

Total: 676. Universal remaining dimensions (all 20 WS):
D04 D05 D06 D07 D08 D14 D16 D17 D18 D19 D28 D29 D30 D31 D32
D33 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50
(29 x20 = 580). Partials: D12 x18, D13 x15, D23 x8, D34 x17,
D35 x18 (=96). 580+96=676.

## Honest limits / adjudication notes

- **Not counted here, integrator decides:** surfaces/governance
  logic is real and tested in-module, but D04-D08/D29/D30 cells
  should count only once session/script/editor/MCP/CLI/web
  hosts actually route through `write_c_apply` et al.; D36 has
  no transport/consent UI; D32 has no live worker dispatch;
  D41 hooks are registry-level until a plugin host loads them.
  A conservative integrator may zero any dimension not mounted
  in its live path (Phase G/H precedent).
- **Blocked-human (30):** D50 needs named owners + drilled
  runbooks; C19/C20 D12 needs measured hardware samples;
  table D23 x8 needs human image verdicts on hardware. The
  judges in code return NotCountable/Pending until then.
- **No perf/visual claim:** budgets are targets from the
  catalog; no sample was measured by this writer, no frame was
  rendered, Bangla labels/clusters are code-level only (no
  shaping/render proof), contrast is computed not eyeballed.
- D12 for the 16 non-hardware WS counts only on measured
  samples judged Pass with provenance, fed by CI/host runs.

## Integrator wiring

1. `crates/rm-core/src/lib.rs`: `pub mod write_c_catalog;`
   `pub mod write_c_surfaces;` `pub mod write_c_govern;`
   `crates/rm-render/src/lib.rs`: `pub mod write_c_runtime;`
   `pub mod write_c_domain;`
2. Route live hosts: session/RMScript/CLI/MCP/editor through
   `write_c_apply`/`write_c_parse_cli`/`write_c_mcp_tool`/
   `write_c_panels`; telemetry/cost/approval/lease gates in
   the command path; perf judge fed measured samples; fallback
   + quality tiers in backend selection.
3. CI fmt/clippy/test green on the exact commit (fix rounds
   from CI logs), then adjudicate conservatively per dimension
   actually mounted; record D12/D23/D50 as blocked until their
   human/hardware evidence exists.
