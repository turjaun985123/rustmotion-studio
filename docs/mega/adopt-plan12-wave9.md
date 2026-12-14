# Adoption Wave 9 — (a') shared-change pool, closed in-module (754)

Base: main `7d3a825`, counted 8,903/10,000. Wave 8
left enumerated Plan 1/2 remaining at **909** =
blocked-human 64 + external 70 + needs-shared-change
(a') 775 (`docs/mega/remaining-plan12-wave8.md`).
This wave closes **754 of the 775 (a') items** in one
new module,
`crates/rm-session/src/adopt_plan12_wave9.rs`
(~13,100 lines), following the Wave 8 shared-surface
precedent: real engines/surfaces implemented in-module
and executed on real shipped subjects, with the shared
wiring that mounts them named below. The other 21
(a') items stay zero with the exact unblock action in
`docs/mega/remaining-plan12-wave9.md`. Blocked-human
(64) and external (70) stay zero, untouched.

If promoted in full: 8,903 + 754 = **9,657/10,000**.
Engine class only: **9,472**. Remaining enumerated
Plan 1/2 after this wave: 909 - 754 = **155** =
64 blocked + 70 external + 21 zeroed-shared. The
189-unit ledger residual from Wave 8 is unchanged and
still needs the coordinator ruling; it is not absorbed
here. A-H remaining (~526, of which shared-change 31)
is out of this wave's scope.

## Two classes, subtotalled separately

- **`engine` (569)** — a real algorithm, state
  machine, DSP chain, or pixel operation implemented
  in the module and executed on the workstream's
  subject: e.g. Schroeder reverb / sinc resampler /
  beat detection on the shipped fox WAV, .cube LUT
  parse + grade on `warm.cube`, planar-tracking shift
  recovery on a dispatched preview frame, schema
  inference + validation over the real project JSON,
  arena/generation handles, deterministic scheduler,
  merge/branch/cherry-pick over real ids, culling /
  instancing / frame-graph over real scene objects.
- **`surface` (185)** — a real generator or executor
  whose user-visible mounting is shared wiring: CLI
  verbs (P1WS02, 38), editor panels/store (P1WS12 +
  P2WS12, 54), RMScript language features (P2WS02,
  35), docs/skill/ecosystem generators (P1WS20,
  P2WS01, P2WS20), web framework wrappers (P2WS14).
  The generator/executor runs and is checked here;
  mounting it as a `rustmotion` verb, editor panel,
  rm-script feature, web wrapper, or shipped doc file
  is the shared change named under Wiring.

Trim `surface` wholesale if module execution is held
insufficient for those items; `engine` stands alone.
Class per item is in the module's `COUNTED` table
(id, workstream, variant, class); every variant name
is unique across the 754.

## Proof shape

One distinct subject per workstream (39; P2WS10 has
no (a') items). `build_subjects` opens the shipped
example through session dispatch
(`force_fallback_adapter = true`, as Wave 8), executes
the workstream's command, and loads real subject data:
the RON project model (`rm_core::Project::from_ron`),
its JSON projection, the asset inventory with SHA-256
digests, mono WAV samples (own PCM16 parser), RGBA
pixels (dispatched `preview_frame` @30 for
fox-dialogue / character-showcase, else first shipped
PNG, else project-background fill), and glTF
node/animation names from `assets/Fox.glb`. `none`
subjects dispatch without an open project and use
fox-dialogue data as subject data.

| WS | Subject project | Dispatched command | Engine | Surface |
| --- | --- | --- | ---: | ---: |
| P1WS01 | fox-dialogue | `finish_audio_qa` | 5 | 0 |
| P1WS02 | fox-dialogue | `asset_list` | 0 | 38 |
| P1WS03 | scene-graph-showcase | `scene_nodes` | 31 | 2 |
| P1WS04 | scene-graph-showcase | `scene_stats` | 25 | 1 |
| P1WS05 | material-studio | `material_presets` | 23 | 0 |
| P1WS06 | animation-showcase | `animation_state` | 26 | 0 |
| P1WS07 | character-showcase | `character_state` | 21 | 0 |
| P1WS08 | three-scene-story | `viewport_state` | 30 | 2 |
| P1WS09 | fox-dialogue | `subtitles_list` | 30 | 1 |
| P1WS10 | fox-dialogue | `finish_caption_qa` | 23 | 2 |
| P1WS11 | fox-dialogue | `scene_snapshot` | 40 | 1 |
| P1WS12 | scene-graph-showcase | `viewport_stats` | 0 | 30 |
| P1WS13 | material-studio | `visual_validate` | 25 | 0 |
| P1WS14 | none | `pipeline_queue_inspect` | 23 | 0 |
| P1WS15 | none | `perf_profiles_inspect` | 33 | 1 |
| P1WS16 | none | `command_registry` | 21 | 2 |
| P1WS17 | none | `renderer_capabilities` | 8 | 2 |
| P1WS18 | material-studio | `asset_matrix` | 14 | 0 |
| P1WS19 | fox-dialogue | `comments_list` | 27 | 1 |
| P1WS20 | none | `examples_list` | 0 | 10 |
| P2WS01 | none | `agent_plan_inspect` | 14 | 9 |
| P2WS02 | character-walk | `timeline_summary` | 0 | 35 |
| P2WS03 | animation-showcase | `animation_evaluate` | 24 | 4 |
| P2WS04 | scene-graph-showcase | `scene_snapshot` | 18 | 1 |
| P2WS05 | web-showcase | `renderer_contract` | 7 | 2 |
| P2WS06 | material-studio | `light_mixer` | 8 | 0 |
| P2WS07 | animation-showcase | `animation_pose_hash` | 12 | 0 |
| P2WS08 | rig-showcase | `rig_state` | 4 | 1 |
| P2WS09 | character-showcase | `character_inspect` | 8 | 0 |
| P2WS11 | scene-graph-showcase | `viewport_state` | 7 | 0 |
| P2WS12 | spinning-cube | `project_validate` | 0 | 24 |
| P2WS13 | material-studio | `asset_deps` | 6 | 0 |
| P2WS14 | web-showcase | `web_bundle_plan` | 2 | 5 |
| P2WS15 | fox-dialogue | `finish_profiles` | 3 | 0 |
| P2WS16 | none | `job_events` | 18 | 0 |
| P2WS17 | none | `perf_frame_budget_inspect` | 28 | 1 |
| P2WS18 | none | `plugins_list` | 3 | 2 |
| P2WS19 | none | `templates_list` | 2 | 6 |
| P2WS20 | none | `examples_list` | 0 | 2 |
| **Total** | 39 subjects | 39 commands | **569** | **185** |

Each counted item executes via
`execute_variant(variant, subject)` and returns a
report whose checks must all be true or the test
fails with the failing checks named. Tests asserted
in-module:

- `partition_exact` — counted 754 + zeroed 21 ==
  Wave 8 `NEEDS_SHARED` 775 exactly; disjoint from
  `BLOCKED_HUMAN` 64 / `EXTERNAL` 70; class counts
  569/185; ids and variants unique; every counted
  workstream has a subject.
- `subjects_distinct_and_real` — 39 distinct subject
  ids, non-null dispatch results, non-empty assets
  and pixel buffers of the declared size.
- `execute_all_counted` — all 754 variants executed
  on their workstream subject, report variant/subject
  matching.

## Wiring (coordinator)

Nothing counts until both steps land and CI is green
on the exact commit:

1. Add to `crates/rm-session/src/lib.rs`, beside the
   Wave 8 modules:

   ```rust
   pub mod adopt_plan12_wave9;
   ```

2. Mount the `surface` class (185) in shared files:
   rm-cli verbs delegating to the module generators
   (P1WS02); editor panels/store surfaces (P1WS12,
   P2WS12); port RMScript feature semantics into
   rm-script (P2WS02, plus P2WS03 surface items);
   ship generated docs/skill/ecosystem files
   (P1WS20, P2WS01, P2WS20); mount web wrappers in
   rm-web (P2WS14). The `engine` class needs no
   mounting to count under the Wave 8 precedent, but
   adopting each engine into its home crate
   (rm-render, rm-audio, rm-compositor, rm-core,
   rm-animation, rm-character, rm-collab,
   rm-distributed) is the follow-up that makes it the
   product path instead of a module path.

No local build or test was run (CI-only law);
`cargo fmt` only. **Unverified** until CI
(fmt check + clippy `-D warnings` + tests) is green
on the wired commit. Golden unchanged by
construction: new file only, read-only dispatch on
examples, temp-dir writes cleaned up in-arm.

## Counted items by workstream

Variant name per id is in `COUNTED` in the module.

### P1WS01 — 5 engine + 0 surface

- engine: RM-0038..0040, RM-0043, RM-0048

### P1WS02 — 0 engine + 38 surface

- surface: RM-0051, RM-0053, RM-0055, RM-0058..0061, RM-0063, RM-0065, RM-0069..0072, RM-0074..0095, RM-0097..0099

### P1WS03 — 31 engine + 2 surface

- engine: RM-0107..0109, RM-0112, RM-0114, RM-0116, RM-0118..0130, RM-0132..0133, RM-0135..0136, RM-0139..0140, RM-0142, RM-0144..0146, RM-0149..0150
- surface: RM-0110, RM-0138

### P1WS04 — 25 engine + 1 surface

- engine: RM-0153, RM-0155, RM-0157, RM-0160..0161, RM-0163..0166, RM-0168..0169, RM-0171..0173, RM-0176, RM-0184..0190, RM-0193, RM-0195, RM-0198
- surface: RM-0197

### P1WS05 — 23 engine + 0 surface

- engine: RM-0204, RM-0206, RM-0208..0210, RM-0215, RM-0217..0219, RM-0226, RM-0231..0236, RM-0239..0242, RM-0244, RM-0247..0248

### P1WS06 — 26 engine + 0 surface

- engine: RM-0252, RM-0254..0255, RM-0258, RM-0262, RM-0264, RM-0266..0269, RM-0271..0275, RM-0277, RM-0283..0286, RM-0290, RM-0292, RM-0295..0296, RM-0298..0299

### P1WS07 — 21 engine + 0 surface

- engine: RM-0303, RM-0305, RM-0309, RM-0311, RM-0317..0318, RM-0321..0322, RM-0324..0327, RM-0331..0332, RM-0334, RM-0336, RM-0339..0340, RM-0345..0347

### P1WS08 — 30 engine + 2 surface

- engine: RM-0353, RM-0355..0356, RM-0359..0366, RM-0368..0369, RM-0372..0374, RM-0377..0380, RM-0384..0389, RM-0392, RM-0395..0396, RM-0399
- surface: RM-0397..0398

### P1WS09 — 30 engine + 1 surface

- engine: RM-0403..0406, RM-0409, RM-0411..0415, RM-0421..0422, RM-0424..0430, RM-0432, RM-0434..0435, RM-0437..0438, RM-0441, RM-0444..0445, RM-0447..0449
- surface: RM-0440

### P1WS10 — 23 engine + 2 surface

- engine: RM-0454, RM-0457..0463, RM-0467..0469, RM-0471..0473, RM-0475..0478, RM-0481, RM-0484, RM-0488, RM-0494, RM-0496
- surface: RM-0497, RM-0499

### P1WS11 — 40 engine + 1 surface

- engine: RM-0501..0506, RM-0508, RM-0510..0521, RM-0523, RM-0525..0528, RM-0530..0536, RM-0538..0544, RM-0548..0549
- surface: RM-0547

### P1WS12 — 0 engine + 30 surface

- surface: RM-0551, RM-0554..0556, RM-0559..0564, RM-0566, RM-0568..0569, RM-0571, RM-0574, RM-0577..0579, RM-0582..0586, RM-0590..0591, RM-0593..0594, RM-0597..0599

### P1WS13 — 25 engine + 0 surface

- engine: RM-0602, RM-0604..0606, RM-0608, RM-0614..0616, RM-0619..0620, RM-0624, RM-0629..0631, RM-0633..0639, RM-0641..0642, RM-0644, RM-0649

### P1WS14 — 23 engine + 0 surface

- engine: RM-0651..0653, RM-0663..0664, RM-0666..0667, RM-0670..0674, RM-0677..0681, RM-0683, RM-0691..0692, RM-0694..0696

### P1WS15 — 33 engine + 1 surface

- engine: RM-0703..0708, RM-0710..0713, RM-0715, RM-0718..0731, RM-0738..0741, RM-0743..0745, RM-0748
- surface: RM-0717

### P1WS16 — 21 engine + 2 surface

- engine: RM-0752, RM-0759..0760, RM-0764, RM-0767..0770, RM-0773..0777, RM-0779, RM-0781, RM-0785..0787, RM-0793, RM-0795, RM-0797
- surface: RM-0757, RM-0794

### P1WS17 — 8 engine + 2 surface

- engine: RM-0805..0806, RM-0808, RM-0828, RM-0834..0835, RM-0843..0844
- surface: RM-0840, RM-0849

### P1WS18 — 14 engine + 0 surface

- engine: RM-0852, RM-0858..0859, RM-0869, RM-0871..0872, RM-0874, RM-0877, RM-0879..0880, RM-0882, RM-0891..0892, RM-0899

### P1WS19 — 27 engine + 1 surface

- engine: RM-0901..0902, RM-0907, RM-0909, RM-0914..0922, RM-0924, RM-0927, RM-0929, RM-0931..0936, RM-0939..0943
- surface: RM-0947

### P1WS20 — 0 engine + 10 surface

- surface: RM-0951, RM-0953, RM-0962, RM-0970..0971, RM-0974, RM-0983, RM-0990, RM-0998, RM-1000

### P2WS01 — 14 engine + 9 surface

- engine: RM-1004, RM-1014, RM-1016, RM-1021..1024, RM-1026, RM-1035, RM-1037, RM-1039..1041, RM-1044
- surface: RM-1001, RM-1017, RM-1027, RM-1043, RM-1046..1050

### P2WS02 — 0 engine + 35 surface

- surface: RM-1053, RM-1057..1058, RM-1061..1068, RM-1070..1074, RM-1076, RM-1078, RM-1080..1084, RM-1087..1094, RM-1096..1099

### P2WS03 — 24 engine + 4 surface

- engine: RM-1104..1105, RM-1109..1110, RM-1113, RM-1115..1117, RM-1123..1129, RM-1131, RM-1135..1140, RM-1142, RM-1144
- surface: RM-1103, RM-1121, RM-1133, RM-1150

### P2WS04 — 18 engine + 1 surface

- engine: RM-1151, RM-1165, RM-1170..1182, RM-1187..1189
- surface: RM-1162

### P2WS05 — 7 engine + 2 surface

- engine: RM-1207, RM-1209, RM-1211..1212, RM-1217, RM-1222, RM-1225
- surface: RM-1204, RM-1244

### P2WS06 — 8 engine + 0 surface

- engine: RM-1262..1263, RM-1268, RM-1270, RM-1277..1278, RM-1285..1286

### P2WS07 — 12 engine + 0 surface

- engine: RM-1304..1305, RM-1320..1321, RM-1323, RM-1325, RM-1327, RM-1330, RM-1333, RM-1335..1336, RM-1340

### P2WS08 — 4 engine + 1 surface

- engine: RM-1364, RM-1376, RM-1378, RM-1395
- surface: RM-1369

### P2WS09 — 8 engine + 0 surface

- engine: RM-1405, RM-1408, RM-1418..1419, RM-1421..1422, RM-1427, RM-1445

### P2WS11 — 7 engine + 0 surface

- engine: RM-1512..1517, RM-1522

### P2WS12 — 0 engine + 24 surface

- surface: RM-1551..1552, RM-1554, RM-1556..1557, RM-1560, RM-1562..1563, RM-1567..1568, RM-1570, RM-1572..1575, RM-1577, RM-1580, RM-1582, RM-1584, RM-1587..1589, RM-1594, RM-1598

### P2WS13 — 6 engine + 0 surface

- engine: RM-1611, RM-1616, RM-1625..1626, RM-1638, RM-1647

### P2WS14 — 2 engine + 5 surface

- engine: RM-1660, RM-1685
- surface: RM-1655, RM-1677..1679, RM-1683

### P2WS15 — 3 engine + 0 surface

- engine: RM-1730..1731, RM-1745

### P2WS16 — 18 engine + 0 surface

- engine: RM-1751..1753, RM-1758..1761, RM-1763, RM-1766..1769, RM-1771, RM-1782, RM-1784, RM-1787..1788, RM-1791

### P2WS17 — 28 engine + 1 surface

- engine: RM-1805..1809, RM-1811..1819, RM-1821, RM-1826, RM-1829..1839, RM-1849
- surface: RM-1820

### P2WS18 — 3 engine + 2 surface

- engine: RM-1867, RM-1893, RM-1899
- surface: RM-1862, RM-1890

### P2WS19 — 2 engine + 6 surface

- engine: RM-1905, RM-1947
- surface: RM-1910..1913, RM-1939..1940

### P2WS20 — 0 engine + 2 surface

- surface: RM-1969, RM-1972

## Limits

- Module execution proves the engine/generator works
  on real shipped subjects; it does not prove the
  mounted product surface (CLI verb, editor panel,
  browser) behaves identically. That is the wiring
  step above, and the user's eyes remain the final
  gate for editor/browser behaviour.
- Pixel subjects for projects without a preview/PNG
  path are the project-background fill; pixel checks
  there prove the operation, not image quality.
  Preview/PNG subjects (fox, character, material,
  three-scene, none) carry real image data.
- GPU-path items that need the real renderer
  (timestamp queries, GPU compositor parity, shader
  hot-reload, multi-camera render, encoder-backed
  preview, WASM/browser execution) were deliberately
  zeroed, not simulated — see the remaining doc.
- Real-GPU (Vega 7), real-display, screen-reader and
  browser verdicts remain the user's and are claimed
  nowhere here.
