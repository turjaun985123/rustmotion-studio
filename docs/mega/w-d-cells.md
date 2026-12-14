# Domain D write pack — remaining cells (RM-5001..RM-6000)

Branch `mega/w-d` off `origin/main` (ledger 2,917/10,000).
Status: **code-exists, unverified** — write-only per user order
2026-12-14 ("No ci untill write 10000 major"); no local
build/test, no CI, push carries `[skip ci]`. Nothing here
counts as closed and the ledger does not move until the
integrator wires the modules, CI is green on the merged
commit, and each cell is adjudicated against
`analysis/plan-3/00-dimensions.md`.

## Remaining-cell derivation (audited, not re-claimed)

Domain D = 20 workstreams x 50 dimensions = 1,000 cells.
Counted before this pack (union, from `docs/mega/rig-cells.md`
+ `e-cd-cells.md` + `f-cd-cells.md` + `g-cd-cells.md` and the
Phase B/E/F/G counting tables in `PROGRAM_STATUS.md`):

- Phase B rig pack: 172 cells.
- Phase E C+D evidence: +34 new D cells (D01/D02/D03/D09/D10/D26).
- Phase F C+D evidence: D23 for the 16 workstreams Phase B had
  not claimed, D25 x20, D12 measured leg (D18 new; D14/D15/D16
  overlap Phase B cost models).
- Phase G C+D evidence counted: D22 x20, D24 x18 (D04/D13 were
  Phase B), D49 x20, D12 D18. D15/D20/D27 were zeroed as
  manifest-generic / not a new-user walkthrough.

Union counted: **301 / 1,000**. Remaining: **699 cells**.
This pack writes code for every remaining cell. Claimed as
code-exists evidence: **679** (all remaining except D50 x20).
D50 runbook code is written but **not claimed**: owner person
is `None` in every module — naming owners is a human decision.

## Files (new only, disjoint)

| File | WS | Lines | Domain surface |
| --- | --- | ---: | --- |
| `crates/rm-character/src/write_d_d01_skeleton.rs` | D01 Skeleton model | 1372 | rename_bone … inspect_skeleton |
| `crates/rm-character/src/write_d_d02_skinning.rs` | D02 Skinning | 1374 | paint_weights … inspect_weights |
| `crates/rm-character/src/write_d_d03_control_rig.rs` | D03 Rig builder and control rigs | 1371 | add_control … inspect_rig |
| `crates/rm-character/src/write_d_d04_autorig.rs` | D04 Auto-rigging | 1370 | fit_humanoid … inspect_fit |
| `crates/rm-animation/src/write_d_d05_ik.rs` | D05 IK and constraints | 1371 | solve_chain … inspect_chain |
| `crates/rm-character/src/write_d_d06_retarget.rs` | D06 Retargeting | 1372 | map_roles … drift_report |
| `crates/rm-character/src/write_d_d07_facial.rs` | D07 Facial rig | 1370 | set_channel … inspect_face |
| `crates/rm-animation/src/write_d_d08_viseme.rs` | D08 Lip-sync and visemes | 1369 | build_viseme_track … inspect_cues |
| `crates/rm-animation/src/write_d_d09_locomotion.rs` | D09 Locomotion | 1369 | set_speed … inspect_gait |
| `crates/rm-animation/src/write_d_d10_state.rs` | D10 State machines | 1381 | add_state … trace_machine |
| `crates/rm-animation/src/write_d_d11_timeline.rs` | D11 Timeline and clips | 1371 | add_strip … inspect_timeline |
| `crates/rm-animation/src/write_d_d12_curves.rs` | D12 Curve editor | 1371 | set_key … sample_curve |
| `crates/rm-animation/src/write_d_d13_procedural.rs` | D13 Procedural animation | 1370 | add_driver … inspect_drivers |
| `crates/rm-animation/src/write_d_d14_crowd.rs` | D14 Crowds | 1371 | generate_crowd … crowd_budget |
| `crates/rm-core/src/write_d_d15_rigid.rs` | D15 Physics rigid bodies | 1372 | add_body … inspect_world |
| `crates/rm-core/src/write_d_d16_cloth.rs` | D16 Cloth and hair | 1370 | pin_particles … inspect_cloth |
| `crates/rm-core/src/write_d_d17_particles.rs` | D17 Particles and destruction | 1369 | set_emitter_rate … inspect_emitter |
| `crates/rm-core/src/write_d_d18_sim_cache.rs` | D18 Simulation caching | 1369 | bake_cache … inspect_cache |
| `crates/rm-animation/src/write_d_d19_compression.rs` | D19 Animation compression and export | 1370 | reduce_keys … fidelity_report |
| `crates/rm-core/src/write_d_d20_validation.rs` | D20 Character validation | 1368 | run_preflight … preflight_report |

Each module is self-contained (std + serde only, no `crate::`
references, no I/O, no wall clock) with unit tests in-file
(13 per module, 260 total, written not run). Per-workstream
specifics are real domain data, not a seeded envelope:
command/script/editor/MCP/CLI names and args, import/export
formats with named lossy features, perf/memory budgets in the
workstream's unit, EN/BN panel labels, a v1->v2 field
migration naming the actual renamed field, tutorial steps
validated against the command table, a template record with
production values, fallback losses, quality-tier parameters,
telemetry allowlist, cost coefficients, approval thresholds,
plugin hook, DCC interop mappings, sensitive fields,
deprecations, and an acceptance probe computing a real
domain quantity (FK reach, skin blend, IK residual, gait
speed, cloth stretch, cache hit ratio, quantization error,
preflight severity, …).

## Dimension coverage per module

D04 command dispatch (arg validation, destructive confirm,
undo token), D05 script fns + capability check, D06 editor
panel/control contract, D07 MCP tool derivation with approval
flags, D08 formats + loss report, D12 budget + measured-sample
p95 judge (no samples = no pass), D13 memory estimate/cap,
D14 capability gate, D15 hash-chained provenance with tamper
detection, D16 metric snapshot, D17 EN/BN labels + RTL + focus
order, D18 edit inverse/apply, D19 diff + three-way merge with
conflict refusal, D20 migration with future-version refusal,
D27 tutorial validated against commands, D28 template record,
D29 CLI parse into the same dispatch, D30 web tier + named
fallback, D31 native assumptions/tier, D32 chunk plan + lease
decision, D33 bounded LRU cache with prefix invalidation,
D34 low-resource plan with explicit losses, D35 quality tiers,
D36 telemetry allowlist + sensitive-field sanitization (no
transport), D37 cost estimate/cap, D38 approval threshold,
D39 checksummed snapshot/restore, D40 stale-revision refusal,
D41 plugin capability subset, D42 interop mappings with lossy
flags, D43 asset identity + relink score, D44 redaction +
retention, D45 API compat, D46 deprecation hints, D47 release
gate evidence list, D48 acceptance steps + probe, D50 runbook
(blocked-human). Dimensions already counted for a workstream
are strengthened by the same code but never re-claimed below.

## Remaining cells written (699; 679 claimed code-exists)

| WS | Remaining dimensions | Cells | Count |
| --- | --- | --- | ---: |
| D01 Skeleton model | D04 D05 D06 D07 D12 D14 D15 D16 D17 D18 D19 D27 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5004, RM-5005, RM-5006, RM-5007, RM-5012, RM-5014, RM-5015, RM-5016, RM-5017, RM-5018, RM-5019, RM-5027, RM-5029, RM-5030, RM-5031, RM-5032, RM-5033, RM-5034, RM-5035, RM-5036, RM-5037, RM-5038, RM-5039, RM-5040, RM-5041, RM-5042, RM-5043, RM-5044, RM-5045, RM-5046, RM-5047, RM-5048, RM-5050 | 33 |
| D02 Skinning | D04 D05 D06 D07 D08 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5054, RM-5055, RM-5056, RM-5057, RM-5058, RM-5064, RM-5065, RM-5066, RM-5067, RM-5068, RM-5069, RM-5070, RM-5077, RM-5078, RM-5079, RM-5080, RM-5081, RM-5082, RM-5083, RM-5084, RM-5085, RM-5086, RM-5087, RM-5088, RM-5089, RM-5090, RM-5091, RM-5092, RM-5093, RM-5094, RM-5095, RM-5096, RM-5097, RM-5098, RM-5100 | 35 |
| D03 Rig builder and control rigs | D04 D05 D07 D08 D12 D13 D14 D15 D16 D17 D18 D19 D20 D27 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5104, RM-5105, RM-5107, RM-5108, RM-5112, RM-5113, RM-5114, RM-5115, RM-5116, RM-5117, RM-5118, RM-5119, RM-5120, RM-5127, RM-5129, RM-5130, RM-5131, RM-5132, RM-5133, RM-5134, RM-5135, RM-5136, RM-5137, RM-5138, RM-5139, RM-5140, RM-5141, RM-5142, RM-5143, RM-5144, RM-5145, RM-5146, RM-5147, RM-5148, RM-5150 | 35 |
| D04 Auto-rigging | D04 D05 D06 D07 D08 D12 D13 D14 D15 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5154, RM-5155, RM-5156, RM-5157, RM-5158, RM-5162, RM-5163, RM-5164, RM-5165, RM-5167, RM-5168, RM-5169, RM-5170, RM-5177, RM-5178, RM-5179, RM-5180, RM-5181, RM-5182, RM-5183, RM-5184, RM-5185, RM-5186, RM-5187, RM-5188, RM-5189, RM-5190, RM-5191, RM-5192, RM-5193, RM-5194, RM-5195, RM-5196, RM-5197, RM-5198, RM-5200 | 36 |
| D05 IK and constraints | D04 D05 D06 D07 D08 D13 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5204, RM-5205, RM-5206, RM-5207, RM-5208, RM-5213, RM-5214, RM-5215, RM-5216, RM-5217, RM-5218, RM-5219, RM-5220, RM-5227, RM-5228, RM-5229, RM-5230, RM-5231, RM-5232, RM-5233, RM-5234, RM-5235, RM-5236, RM-5237, RM-5238, RM-5239, RM-5240, RM-5241, RM-5242, RM-5243, RM-5244, RM-5245, RM-5246, RM-5247, RM-5248, RM-5250 | 36 |
| D06 Retargeting | D04 D05 D06 D07 D12 D13 D14 D15 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D43 D44 D45 D46 D47 D48 D50 | RM-5254, RM-5255, RM-5256, RM-5257, RM-5262, RM-5263, RM-5264, RM-5265, RM-5267, RM-5268, RM-5269, RM-5270, RM-5277, RM-5278, RM-5279, RM-5280, RM-5281, RM-5282, RM-5283, RM-5284, RM-5285, RM-5286, RM-5287, RM-5288, RM-5289, RM-5290, RM-5291, RM-5293, RM-5294, RM-5295, RM-5296, RM-5297, RM-5298, RM-5300 | 34 |
| D07 Facial rig | D04 D05 D06 D07 D08 D12 D13 D14 D15 D16 D17 D18 D19 D20 D27 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5304, RM-5305, RM-5306, RM-5307, RM-5308, RM-5312, RM-5313, RM-5314, RM-5315, RM-5316, RM-5317, RM-5318, RM-5319, RM-5320, RM-5327, RM-5329, RM-5330, RM-5331, RM-5332, RM-5333, RM-5334, RM-5335, RM-5336, RM-5337, RM-5338, RM-5339, RM-5340, RM-5341, RM-5342, RM-5343, RM-5344, RM-5345, RM-5346, RM-5347, RM-5348, RM-5350 | 36 |
| D08 Lip-sync and visemes | D04 D05 D06 D07 D08 D12 D13 D14 D15 D16 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5354, RM-5355, RM-5356, RM-5357, RM-5358, RM-5362, RM-5363, RM-5364, RM-5365, RM-5366, RM-5368, RM-5369, RM-5370, RM-5377, RM-5378, RM-5379, RM-5380, RM-5381, RM-5382, RM-5383, RM-5384, RM-5385, RM-5386, RM-5387, RM-5388, RM-5389, RM-5390, RM-5391, RM-5392, RM-5393, RM-5394, RM-5395, RM-5396, RM-5397, RM-5398, RM-5400 | 36 |
| D09 Locomotion | D04 D05 D06 D07 D08 D12 D13 D14 D15 D17 D18 D19 D20 D27 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5404, RM-5405, RM-5406, RM-5407, RM-5408, RM-5412, RM-5413, RM-5414, RM-5415, RM-5417, RM-5418, RM-5419, RM-5420, RM-5427, RM-5429, RM-5430, RM-5431, RM-5432, RM-5433, RM-5434, RM-5435, RM-5436, RM-5437, RM-5438, RM-5439, RM-5440, RM-5441, RM-5442, RM-5443, RM-5444, RM-5445, RM-5446, RM-5447, RM-5448, RM-5450 | 35 |
| D10 State machines | D04 D05 D06 D07 D08 D12 D13 D14 D15 D17 D18 D19 D20 D27 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5454, RM-5455, RM-5456, RM-5457, RM-5458, RM-5462, RM-5463, RM-5464, RM-5465, RM-5467, RM-5468, RM-5469, RM-5470, RM-5477, RM-5479, RM-5480, RM-5481, RM-5482, RM-5483, RM-5484, RM-5485, RM-5486, RM-5487, RM-5488, RM-5489, RM-5490, RM-5491, RM-5492, RM-5493, RM-5494, RM-5495, RM-5496, RM-5497, RM-5498, RM-5500 | 35 |
| D11 Timeline and clips | D04 D05 D06 D07 D08 D12 D13 D14 D15 D16 D17 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5504, RM-5505, RM-5506, RM-5507, RM-5508, RM-5512, RM-5513, RM-5514, RM-5515, RM-5516, RM-5517, RM-5519, RM-5520, RM-5527, RM-5528, RM-5529, RM-5530, RM-5531, RM-5532, RM-5533, RM-5534, RM-5535, RM-5536, RM-5537, RM-5538, RM-5539, RM-5540, RM-5541, RM-5542, RM-5543, RM-5544, RM-5545, RM-5546, RM-5547, RM-5548, RM-5550 | 36 |
| D12 Curve editor | D04 D06 D07 D08 D12 D13 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5554, RM-5556, RM-5557, RM-5558, RM-5562, RM-5563, RM-5564, RM-5565, RM-5566, RM-5567, RM-5568, RM-5569, RM-5570, RM-5577, RM-5578, RM-5579, RM-5580, RM-5581, RM-5582, RM-5583, RM-5584, RM-5585, RM-5586, RM-5587, RM-5588, RM-5589, RM-5590, RM-5591, RM-5592, RM-5593, RM-5594, RM-5595, RM-5596, RM-5597, RM-5598, RM-5600 | 36 |
| D13 Procedural animation | D04 D05 D06 D07 D08 D12 D13 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5604, RM-5605, RM-5606, RM-5607, RM-5608, RM-5612, RM-5613, RM-5615, RM-5616, RM-5617, RM-5618, RM-5619, RM-5620, RM-5627, RM-5628, RM-5629, RM-5630, RM-5631, RM-5632, RM-5633, RM-5634, RM-5635, RM-5636, RM-5637, RM-5638, RM-5639, RM-5640, RM-5641, RM-5642, RM-5643, RM-5644, RM-5645, RM-5646, RM-5647, RM-5648, RM-5650 | 36 |
| D14 Crowds | D04 D05 D06 D07 D08 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5654, RM-5655, RM-5656, RM-5657, RM-5658, RM-5664, RM-5665, RM-5666, RM-5667, RM-5668, RM-5669, RM-5670, RM-5677, RM-5678, RM-5679, RM-5680, RM-5681, RM-5682, RM-5683, RM-5686, RM-5687, RM-5688, RM-5689, RM-5690, RM-5691, RM-5692, RM-5693, RM-5694, RM-5695, RM-5696, RM-5697, RM-5698, RM-5700 | 33 |
| D15 Physics rigid bodies | D04 D05 D06 D07 D08 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5704, RM-5705, RM-5706, RM-5707, RM-5708, RM-5714, RM-5715, RM-5716, RM-5717, RM-5718, RM-5719, RM-5720, RM-5727, RM-5728, RM-5729, RM-5730, RM-5731, RM-5732, RM-5733, RM-5734, RM-5735, RM-5736, RM-5737, RM-5738, RM-5739, RM-5740, RM-5741, RM-5742, RM-5743, RM-5744, RM-5745, RM-5746, RM-5747, RM-5748, RM-5750 | 35 |
| D16 Cloth and hair | D04 D05 D06 D07 D08 D13 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5754, RM-5755, RM-5756, RM-5757, RM-5758, RM-5763, RM-5764, RM-5765, RM-5766, RM-5767, RM-5768, RM-5769, RM-5770, RM-5777, RM-5778, RM-5779, RM-5780, RM-5781, RM-5782, RM-5783, RM-5784, RM-5786, RM-5787, RM-5788, RM-5789, RM-5790, RM-5791, RM-5792, RM-5793, RM-5794, RM-5795, RM-5796, RM-5797, RM-5798, RM-5800 | 35 |
| D17 Particles and destruction | D04 D05 D06 D07 D08 D14 D15 D16 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5804, RM-5805, RM-5806, RM-5807, RM-5808, RM-5814, RM-5815, RM-5816, RM-5817, RM-5818, RM-5819, RM-5820, RM-5827, RM-5828, RM-5829, RM-5830, RM-5831, RM-5832, RM-5833, RM-5834, RM-5835, RM-5836, RM-5837, RM-5838, RM-5839, RM-5840, RM-5841, RM-5842, RM-5843, RM-5844, RM-5845, RM-5846, RM-5847, RM-5848, RM-5850 | 35 |
| D18 Simulation caching | D04 D05 D06 D07 D08 D14 D15 D16 D17 D19 D20 D27 D28 D29 D30 D31 D32 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5854, RM-5855, RM-5856, RM-5857, RM-5858, RM-5864, RM-5865, RM-5866, RM-5867, RM-5869, RM-5870, RM-5877, RM-5878, RM-5879, RM-5880, RM-5881, RM-5882, RM-5884, RM-5885, RM-5886, RM-5887, RM-5888, RM-5889, RM-5890, RM-5891, RM-5892, RM-5893, RM-5894, RM-5895, RM-5896, RM-5897, RM-5898, RM-5900 | 33 |
| D19 Animation compression and export | D04 D05 D06 D07 D13 D14 D15 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D47 D48 D50 | RM-5904, RM-5905, RM-5906, RM-5907, RM-5913, RM-5914, RM-5915, RM-5917, RM-5918, RM-5919, RM-5920, RM-5927, RM-5928, RM-5929, RM-5930, RM-5931, RM-5932, RM-5933, RM-5934, RM-5935, RM-5936, RM-5937, RM-5938, RM-5939, RM-5940, RM-5941, RM-5942, RM-5943, RM-5944, RM-5945, RM-5946, RM-5947, RM-5948, RM-5950 | 34 |
| D20 Character validation | D04 D05 D06 D07 D08 D12 D13 D14 D15 D17 D18 D19 D20 D27 D28 D29 D30 D31 D32 D33 D34 D35 D36 D37 D38 D39 D40 D41 D42 D43 D44 D45 D46 D48 D50 | RM-5954, RM-5955, RM-5956, RM-5957, RM-5958, RM-5962, RM-5963, RM-5964, RM-5965, RM-5967, RM-5968, RM-5969, RM-5970, RM-5977, RM-5978, RM-5979, RM-5980, RM-5981, RM-5982, RM-5983, RM-5984, RM-5985, RM-5986, RM-5987, RM-5988, RM-5989, RM-5990, RM-5991, RM-5992, RM-5993, RM-5994, RM-5995, RM-5996, RM-5998, RM-6000 | 35 |

D50 cells (RM-5050, RM-5100, …, RM-6000) are in the lists
above as written-but-not-claimed; subtract 20 for the claim.

## Integrator wiring (remaining, not this pack)

1. Declare the 20 modules in their crate `lib.rs` files
   (rm-character: d01/d02/d03/d04/d06/d07; rm-animation:
   d05/d08/d09/d10/d11/d12/d13/d14/d19; rm-core:
   d15/d16/d17/d18/d20), run CI (fmt/clippy/test), fix fallout.
2. Bind surface contracts into real hosts before D04-D07/D29/D30
   can count: session command registry + dispatch, RMScript
   builtins, editor panels, MCP tools, CLI subcommands, web
   runtime commands. Descriptors alone are not surfaces
   (Phase C precedent).
3. D12: feed measured per-frame samples to `judge_perf` in CI;
   hardware legs (real GPU/display) remain the user's verdict.
4. D27: execute tutorials as a new user/agent; D48: run the
   acceptance scenarios as rendered demos with human verdict.
5. D32/D36: bind chunk/lease decisions to the worker host and
   telemetry sanitization to an opt-in transport (none exists).
6. D50: human names an owner person per workstream; drill runbooks.
7. Adjudicate per cell against prior counted union (301) — no
   double count, generic-evidence audit as in Phases D/G.

## Honest limits

- No module is wired, compiled, or CI-verified yet.
- Surface/host dimensions are contracts + pure decision logic
  in the domain crates (the only files this pack may write);
  they do not dispatch in the shipped app until bound.
- Perf budgets are targets with a judge, not measurements;
  no performance number is claimed.
- Acceptance probes compute domain quantities from fixtures;
  they are not rendered acceptance demos.
- D50 blocked-human x20; real-device/GPU/display verdicts
  remain the user's.
