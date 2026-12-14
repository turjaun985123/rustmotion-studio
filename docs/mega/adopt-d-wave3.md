# Adoption Wave 3, Domain D — template-fed engines adopted (367 of 425)

Scope: the 425 cells assigned to this wave from the
zeroed pool in `docs/mega/fix-d-audit.md` — template-fed
engines D08/D13/D14/D16/D17/D18/D19/D31/D33/D37/D38/D39/
D40/D43/D44/D48 (300), D15/D20 rig-side x9 each, D27
tutorial x20, D28 presets x15, D41/D45/D46 x20 each, D12
measured software samples x12. Counted 4,123/10,000 at
wave start. Nothing here counts until the coordinator
wires the file and CI is green on the merged commit; this
doc is the exact claim to promote then. Partition is
asserted in code (`partition_is_exact_and_surfaces_
distinct`): 367 counted + 58 zeroed = 425, disjoint and
exhaustive against the wave scope derived from the
write_d modules' `REMAINING_DIMENSIONS` (D15/D20
restricted to the 9 rig-side workstreams WS5/8/9/10/11/
12/13/14/19, whose render-side siblings counted in the
fix phase). No cell counted in the fix phase or Wave 1
is recounted; the w-d template code is not the evidence.

## Files

- `crates/rm-session/src/adopt_d_wave3.rs` — subject
  specs (`SPECS`), scope/count partition (`SCOPE`,
  `COUNTED_RM_IDS`, `ZEROED`), the dimension engines over
  real artifacts, D45 pins (`D45_PINS_D`), and execution
  tests. Placement: `rm-session` reaches the session
  registry/dispatch, capability gate and plugin runtime,
  and through rm-core/rm-animation/rm-character every
  rig/anim/sim producer; `rm-character` reaches none of
  the session surfaces. No other file was edited.
- This doc (including the D27 tutorial below).

## Subject and execution shape

Real subject: shipped example `projects/examples/
fox-dialogue`, seeded through real session dispatch
(quadruped template rig bound to the fox, IK chain over
verified template leg bones, locomotion/facial acting
profile, unified animation system, simulation system,
crowd group — the Wave 1 subject). Each workstream's
artifact is the typed output of its own distinct real
command on that subject, with a domain unit count and
quantity read from typed fields of the result: bones
(WS1), skin vertices (WS2), controls (WS3), auto-rig
joint mappings + confidence (WS4), IK bone positions
(WS5), retarget mapped bones (WS6), facial channels +
happy-preset smile (WS7), speaking frames (WS8), gait
clips (WS9), state machines (WS10), timeline clips/
strips (WS11), baked curve keys (WS12), procedural
motions + spring value (WS13), crowd instances (WS14),
rigid bodies (WS15), cloths (WS16), estimated particles
(WS17), baked sim frames (WS18), compressed keys (WS19),
validated profiles (WS20). Subject kinds and read/write
commands are distinct per workstream (asserted; every
command checked against `COMMAND_REGISTRY`).

Engines operate on those artifacts, never an invented
field map:

- D08: export into the workstream's named interchange
  envelope with its named loss, import back digest-equal;
  foreign format refused.
- D13: measured canonical payload bytes + units x native
  per-unit bytes, cap enforced (over-cap refused).
- D14: live capability gate — a read-only host refuses
  each workstream's distinct write command (valid args,
  so the refusal is the gate) with `capability_denied`;
  the read pair executes on the seeded subject.
- D16: per-kind metric snapshot (units/quantity/bytes)
  emitted from the real execution; names distinct.
- D18: payload edit + inverse restores digest-equal
  state. D19: field diff + three-way merge over real
  payloads, conflicting edits refused.
- D31: native subject path re-executed on a freshly
  seeded manager, digest-equal (deterministic native
  runtime).
- D33: bounded content-addressed artifact cache; hit
  serves the real artifact, per-kind prefix invalidation.
- D37: cost = measured units x per-unit coefficient,
  cap enforced. D38: approval gate scaled by the
  subject's real unit count; destructive always gated.
- D39: checksummed snapshot/restore, corruption refused.
  D40: revision-checked store, stale writer refused.
- D43: asset relink scoring by content digest + name
  (exact digest relinks, name-only impostor scores 0.5).
  D44: sensitive-key redaction + retention expiry.
- D48: acceptance over real state — units present,
  finite quantity, export/import round-trip digest-equal.
- D15 rig-side: provenance hash chain bound to the
  artifact digest; reorder/tamper detected. D20
  rig-side: schema-0 record (old field names) migrated
  only when digest-bound to the produced artifact;
  future schemas and substitution refused.
- D12: measured wall-clock samples (5 per workstream)
  of the real subject command dispatch on the CI runner,
  p95 against a generous software ceiling — labelled
  SOFTWARE; no Vega 7 / real-display number is claimed.
- D27: the tutorial below, executed step by step in CI.
- D28: shipped preset/template content loaded and
  applied per workstream (below).
- D41: WS8 only — shipped subtitle-lint plugin executed
  through the real plugin runtime over the dialogue cues
  feeding the viseme track; gate flips verdict, read-only
  host refuses `plugin_run`.
- D45: two real registry commands pinned per workstream
  (read/write pair; pack arg schemas pinned for the
  rig-pack commands), checked by
  `adopt_a_surfaces::registry_compat_problems` with a
  drifted-pin negative control, served live by
  `command_registry` dispatch.

## D27 tutorial (user-runnable, executed in CI)

Open `projects/examples/fox-dialogue`, seed the rig/
acting/animation/simulation/crowd state as in the test
fixture, then run each step and check the typed result:

1. WS1 `rig_inspect` — inspect the fox skeleton bones.
2. WS2 `rig_weights` — check fox skin weights.
3. WS3 `rig_pack_control_inspect` — biped control rig.
4. WS4 `rig_auto` — auto-fit a rig from mesh bounds.
5. WS5 `rig_evaluate` — evaluate the IK chain pose.
6. WS6 `rig_retarget` — retarget Walk onto the quadruped.
7. WS7 `rig_pack_facial_inspect` — channels + happy preset.
8. WS8 `character_lipsync` — viseme track from dialogue.
9. WS9 `character_inspect` — locomotion state at speed.
10. WS10 `animation_state` — list state machines.
11. WS11 `animation_export` — export the timeline.
12. WS12 `animation_bake` — bake the camera FOV curve.
13. WS13 `animation_evaluate` — procedural spring motion.
14. WS14 `character_state` — crowd instance count.
15. WS15 `sim_evaluate` — rigid body simulation.
16. WS16 `sim_state` — cloth simulation state.
17. WS17 `sim_metrics` — particle budget metrics.
18. WS18 `sim_bake` — bake the simulation cache.
19. WS19 `character_compress` — compress a sine key track.
20. WS20 `character_validate` — validate the character.

## D28 presets executed

WS2 max-influences-2 skinning, WS4 humanoid rig
template, WS5 foot-plant IK chain, WS6 quadruped
retarget target, WS8 auto-viseme dialogue profile, WS11
walk strip, WS12 ease-in-out easing preset, WS13
spring-bob procedural, WS14 herd-12 crowd, WS15 crate
rigid body, WS16 pinned-cape cloth, WS17 sparks emitter,
WS18 bake-30 cache, WS19 tolerance-0.02 compression,
WS20 validation preflight.

## Counted: 367 cells

- D08 import/export x17: RM-5058, RM-5108, RM-5158,
  RM-5208, RM-5308, RM-5358, RM-5408, RM-5458, RM-5508,
  RM-5558, RM-5608, RM-5658, RM-5708, RM-5758, RM-5808,
  RM-5858, RM-5958.
- D12 measured software samples x12: RM-5012, RM-5112,
  RM-5162, RM-5262, RM-5312, RM-5362, RM-5412, RM-5462,
  RM-5512, RM-5562, RM-5612, RM-5962.
- D13 memory budget x14: RM-5113, RM-5163, RM-5213,
  RM-5263, RM-5313, RM-5363, RM-5413, RM-5463, RM-5513,
  RM-5563, RM-5613, RM-5763, RM-5913, RM-5963.
- D14 security/capability x19: RM-5014, RM-5064, RM-5114,
  RM-5164, RM-5214, RM-5264, RM-5314, RM-5364, RM-5414,
  RM-5464, RM-5514, RM-5564, RM-5664, RM-5714, RM-5764,
  RM-5814, RM-5864, RM-5914, RM-5964.
- D15 audit/provenance rig-side x9: RM-5215, RM-5365,
  RM-5415, RM-5465, RM-5515, RM-5565, RM-5615, RM-5665,
  RM-5915.
- D16 observability x14: RM-5016, RM-5066, RM-5116,
  RM-5216, RM-5316, RM-5366, RM-5516, RM-5566, RM-5616,
  RM-5666, RM-5716, RM-5766, RM-5816, RM-5866.
- D18 undo/recovery x18: RM-5018, RM-5068, RM-5118,
  RM-5168, RM-5218, RM-5268, RM-5318, RM-5368, RM-5418,
  RM-5468, RM-5568, RM-5618, RM-5668, RM-5718, RM-5768,
  RM-5818, RM-5918, RM-5968.
- D19 collaboration/diff x20: RM-5019, RM-5069, RM-5119,
  RM-5169, RM-5219, RM-5269, RM-5319, RM-5369, RM-5419,
  RM-5469, RM-5519, RM-5569, RM-5619, RM-5669, RM-5719,
  RM-5769, RM-5819, RM-5869, RM-5919, RM-5969.
- D20 versioning/migration rig-side x9: RM-5220, RM-5370,
  RM-5420, RM-5470, RM-5520, RM-5570, RM-5620, RM-5670,
  RM-5920.
- D27 tutorial x20: RM-5027, RM-5077, RM-5127, RM-5177,
  RM-5227, RM-5277, RM-5327, RM-5377, RM-5427, RM-5477,
  RM-5527, RM-5577, RM-5627, RM-5677, RM-5727, RM-5777,
  RM-5827, RM-5877, RM-5927, RM-5977.
- D28 template/preset x15: RM-5078, RM-5178, RM-5228,
  RM-5278, RM-5378, RM-5528, RM-5578, RM-5628, RM-5678,
  RM-5728, RM-5778, RM-5828, RM-5878, RM-5928, RM-5978.
- D31 native runtime x20: RM-5031, RM-5081, RM-5131,
  RM-5181, RM-5231, RM-5281, RM-5331, RM-5381, RM-5431,
  RM-5481, RM-5531, RM-5581, RM-5631, RM-5681, RM-5731,
  RM-5781, RM-5831, RM-5881, RM-5931, RM-5981.
- D33 cache/streaming x19: RM-5033, RM-5083, RM-5133,
  RM-5183, RM-5233, RM-5283, RM-5333, RM-5383, RM-5433,
  RM-5483, RM-5533, RM-5583, RM-5633, RM-5683, RM-5733,
  RM-5783, RM-5833, RM-5933, RM-5983.
- D37 cost controls x20: RM-5037, RM-5087, RM-5137,
  RM-5187, RM-5237, RM-5287, RM-5337, RM-5387, RM-5437,
  RM-5487, RM-5537, RM-5587, RM-5637, RM-5687, RM-5737,
  RM-5787, RM-5837, RM-5887, RM-5937, RM-5987.
- D38 approval gates x20: RM-5038, RM-5088, RM-5138,
  RM-5188, RM-5238, RM-5288, RM-5338, RM-5388, RM-5438,
  RM-5488, RM-5538, RM-5588, RM-5638, RM-5688, RM-5738,
  RM-5788, RM-5838, RM-5888, RM-5938, RM-5988.
- D39 backup/recovery x20: RM-5039, RM-5089, RM-5139,
  RM-5189, RM-5239, RM-5289, RM-5339, RM-5389, RM-5439,
  RM-5489, RM-5539, RM-5589, RM-5639, RM-5689, RM-5739,
  RM-5789, RM-5839, RM-5889, RM-5939, RM-5989.
- D40 concurrency x20: RM-5040, RM-5090, RM-5140, RM-5190,
  RM-5240, RM-5290, RM-5340, RM-5390, RM-5440, RM-5490,
  RM-5540, RM-5590, RM-5640, RM-5690, RM-5740, RM-5790,
  RM-5840, RM-5890, RM-5940, RM-5990.
- D41 plugin boundary x1: RM-5391 (WS8 visemes).
- D43 asset pipeline x20: RM-5043, RM-5093, RM-5143,
  RM-5193, RM-5243, RM-5293, RM-5343, RM-5393, RM-5443,
  RM-5493, RM-5543, RM-5593, RM-5643, RM-5693, RM-5743,
  RM-5793, RM-5843, RM-5893, RM-5943, RM-5993.
- D44 data privacy x20: RM-5044, RM-5094, RM-5144,
  RM-5194, RM-5244, RM-5294, RM-5344, RM-5394, RM-5444,
  RM-5494, RM-5544, RM-5594, RM-5644, RM-5694, RM-5744,
  RM-5794, RM-5844, RM-5894, RM-5944, RM-5994.
- D45 API compatibility x20: RM-5045, RM-5095, RM-5145,
  RM-5195, RM-5245, RM-5295, RM-5345, RM-5395, RM-5445,
  RM-5495, RM-5545, RM-5595, RM-5645, RM-5695, RM-5745,
  RM-5795, RM-5845, RM-5895, RM-5945, RM-5995.
- D48 acceptance x20: RM-5048, RM-5098, RM-5148, RM-5198,
  RM-5248, RM-5298, RM-5348, RM-5398, RM-5448, RM-5498,
  RM-5548, RM-5598, RM-5648, RM-5698, RM-5748, RM-5798,
  RM-5848, RM-5898, RM-5948, RM-5998.

367 counted. If promoted after CI green: 4,123 + 367 =
4,490/10,000.

## Zeroed: 58 cells, with reasons

- D17 accessibility/localization x19 (RM-5017, RM-5067,
  RM-5117, RM-5167, RM-5217, RM-5267, RM-5317, RM-5417,
  RM-5467, RM-5517, RM-5567, RM-5617, RM-5667, RM-5717,
  RM-5767, RM-5817, RM-5867, RM-5917, RM-5967): EN/BN
  labels are unmounted in any editor surface this wave
  may write, and the screen-reader/RTL verdict is the
  user's — fix-d precedent, zero. Next step: mounted
  editor label packs + user verdict.
- D41 plugin boundary x19 (all except RM-5391): the only
  shipped runnable plugin (subtitle-lint) has no genuine
  hook point for these workstreams. Next step: ship
  runnable plugins for those hook points.
- D46 deprecation x20 (RM-5046, RM-5096, RM-5146, RM-5196,
  RM-5246, RM-5296, RM-5346, RM-5396, RM-5446, RM-5496,
  RM-5546, RM-5596, RM-5646, RM-5696, RM-5746, RM-5796,
  RM-5846, RM-5896, RM-5946, RM-5996): no shipped API is
  deprecated and no shipped deprecation warning exists
  to execute; manufacturing one would be invented
  surface. Next step: deprecate a real API in shipped
  code with a warning, then execute it per workstream.

## Limits, stated plainly

- The dimension engines (D08/D13/D16/D18/D19/D33/D37/
  D38/D39/D40/D43/D44) are new code in this file fed
  real per-workstream artifacts; they are not yet wired
  into a shipped host path beyond the tests. D14/D27/
  D28/D41/D45/D12/D31/D48 execute shipped surfaces.
- D08 interchange envelopes are the session JSON formats
  with named losses, not glTF/FBX/USD file round-trips
  (D42 territory, blocked-external).
- D12 numbers are software dispatch timings on the CI
  runner, labelled software; hardware legs (Vega 7,
  real display) remain the user's verdict.
- D20 schema-0 records are constructed from the produced
  artifact in-test (old field names, digest-bound); no
  archived schema-0 artifact from a past release exists.
- D48 acceptance is executed end-to-end on real state in
  CI, not a rendered demo; the user-visible demo verdict
  stays human. No visual/animation-quality or GPU claim.

## Coordinator wiring

1. Add `pub mod adopt_d_wave3;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. No Cargo.toml/Cargo.lock change:
   all dependencies already exist (rm-session depends on
   rm-core/rm-animation/rm-character; `adopt_a_surfaces`
   pins are reused for D45).
2. CI gates: `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo test --workspace`. The D41 test
   spawns `python3` for the subtitle-lint plugin (same
   as the existing adopt_a plugin test) and uses a temp
   workspace under the OS temp dir, removed after.
3. Promote the 367 RM ids above only on CI green; the
   58 zeroed ids stay zero with the reasons given.
