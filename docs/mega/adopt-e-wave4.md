# Adoption Wave 4, Domain E — template-fed engines fed real editor state (340 of 340)

Scope: the 340 template-fed/engine cells assigned to this
wave from the zeroed pool in `docs/mega/fix-e-audit.md` —
D08/D14/D16/D18/D19/D31/D33/D37/D38/D39/D40/D43/D48
(260) plus D20 old-fixture migration, D27 tutorial, D35
quality tiers and D46 deprecation (80), each x20
workstreams (Editor/HCI RM-6001..7000). Counted
4,516/10,000 at wave start. D13/D15/D44 (counted in the
fix phase), D17 (Phase G) and the Wave 2 surfaces
(D04/D05/D07/D28/D29/D41/D45) are deliberately out of
scope: nothing here recounts them. Nothing counts until
the coordinator wires the files and CI is green on the
merged commit; this doc is the exact claim to promote
then. Partition is asserted in code
(`counted_ids_partition_against_fix_e_zeroed_pool`):
340 counted + 0 zeroed = 340, disjoint from every
earlier-counted dimension. The w-e template code is not
the evidence; the real subjects below are.

## Files

- `crates/rm-session/src/adopt_e_wave4.rs` — subjects,
  authored per-workstream plans (`PLANS`), D08/D35/D37/
  D38/D40 engines, D20 migration cases, counted-dimension
  partition, execution tests. Generic subject-state
  engines (journal, diff/merge3, cache, metrics) are
  reused from `adopt_c_wave3`; D46 reuses the Wave 3
  deprecation entry point in `adopt_a_wave3`.
- `editor/src/adoptEWave4.test.tsx` — D35 editor leg:
  the mounted `PerfPanel` (App.tsx) quality-tier
  suggestion rendered SSR in EN/BN (E18 RM-6885; no extra
  cell claimed from the editor file).
- This doc (including the D27 tutorial below).
- No shared-file edits: no `lib.rs`, `PROGRAM_STATUS.md`,
  Cargo or editor config changes (coordinator wiring
  below).

## Subject and execution shape

Real subject per workstream: the typed output of its
distinct Wave 2 registry command (`adopt_e_surfaces::
SURFACE_CASES`, typed checks re-run here) dispatched on
a shipped example — scene-graph-showcase (E01/E02/E03/
E18), fox-dialogue (E04/E05/E07/E08/E12/E13/E16/E17/
E19/E20), authored pack-inspect values (E06 material
graph, E09 script diagnostics, E11 palette, E14 layout,
E15 a11y). Output is flattened to sorted `path = leaf`
entries with volatile identity fields dropped (session
id, project/sidecar paths, debug id, persisted flag,
bookmarks/snapshots); command, entries and SHA-256 hash
are asserted distinct across all 20 workstreams. E13's
save-as copy goes to a unique in-workspace path and is
removed; the tutorial leg uses its printed path.

Engines operate on those artifacts, never an invented
field map:

- D08: versioned editor-state manifest export with named
  losses (selection/playhead/undo stack dropped, stated),
  import re-canonicalizes and rejects tampering/foreign
  formats.
- D14: live capability gate — subject command dispatched
  under a read-only grant; write-class E05/E12/E13/E14
  denied `capability_denied` by the real dispatch path,
  read-class (incl. E01 `viewport_state` action=get,
  read-scoped in its handler) succeed with typed checks.
- D16: content-free metrics namespaced by the real
  command plus ok/degraded status line carrying the
  subject hash.
- D18: checksummed journal over subject canonical
  states: edit, undo to the exact original, redo,
  serialize/restore, torn-write rejection.
- D19: diff + three-way merge over real entries;
  disjoint edits merge, same-entry edits are a named
  conflict.
- D31: subject command re-executed on a freshly seeded
  manager, digest-equal (deterministic native session
  runtime; real-display verdict stays the user's).
- D33: versioned content cache keyed by subject hash
  (stale version is a miss) + bounded-chunk streaming
  reassembling byte-identical.
- D37: cost = real entry count x distinct authored
  per-workstream coefficient + canonical-byte term, cap
  enforced (over-cap refused). D38: approval gate scaled
  by touched entries vs distinct authored threshold, with
  the subject command's real registry approval class
  consulted (E13 destructive always gated).
- D39: snapshot manifest written to a real temp file,
  restored digest-equal, corrupted file refused.
- D40: revision-checked store; two real threads contend
  one revision, exactly one commit wins, stale writer
  refused.
- D43: subject bound to a real referenced asset from the
  shipped `asset_list` inventory of its project
  (no-project subjects bind to fox-dialogue); inventory
  SHA-256/size verified against actual file bytes;
  relink by content hash, unknown hash refused.
- D48: acceptance over real state — export -> import ->
  cache -> journal edit/undo -> metrics, final hash equal
  to the original subject.
- D20: archived old-format fixtures migrated through the
  shipped `migrate_to_v4` (table below), distinct
  migrated aspect per workstream.
- D27: the tutorial below, executed step by step in CI;
  the test asserts this doc still contains each tutorial
  title, command and project, so print and execution
  cannot drift silently.
- D35: distinct authored preview/review/final plans per
  workstream (scales + named losses all differ; the
  fix-phase single template shape is asserted gone),
  applied to the real subject, plus shipped
  `RenderProfile` preview/standard/film applied to each
  workstream's migrated fixture project (settings pinned,
  validated, RON round-tripped, unknown tier refused).
- D46: genuinely legacy `preview_cancel` alias (registry:
  "Alias of job_cancel for preview jobs"), deprecated in
  Wave 3, executed per workstream bound to its editor
  subject hash; warning names replacement + removal
  window, `job_cancel` proven equivalent and unwarned.

## D20 old fixtures migrated

| WS | RM | Old fixture | Distinct migrated aspect |
| --- | --- | --- | --- |
| E01 | RM-6020 | projects/examples/spinning-cube (v1) | viewport camera position/fov preserved |
| E02 | RM-6070 | tests/fixtures/format-v1 | outliner objects preserved, uids assigned |
| E03 | RM-6120 | tests/fixtures/format-v3 | inspector header name/dims/fps preserved |
| E04 | RM-6170 | projects/examples/fox-dialogue (v3) | timeline dialogue clips + duration preserved |
| E05 | RM-6220 | tests/fixtures/format-v2 | curve camera track + tracks preserved |
| E06 | RM-6270 | template:product-scene (v3) | material background + look profile preserved |
| E07 | RM-6320 | projects/examples/character-walk (v2) | rig characters + actions preserved |
| E08 | RM-6370 | projects/examples/fox-dialogue (v3) | asset inventory hashes filled, verify clean |
| E09 | RM-6420 | template:explainer-short (v3) | script-editable tracks + objects preserved |
| E10 | RM-6470 | tests/fixtures/format-v1 | debug reparse: idempotent, RON round-trips |
| E11 | RM-6520 | template:title-sequence (v3) | palette-insertable transitions + layers preserved |
| E12 | RM-6570 | tests/fixtures/format-v3 | history downgrade back to v3 for handoff |
| E13 | RM-6620 | projects/examples/fox-dialogue (v3) | recovery asset paths stay inside project |
| E14 | RM-6670 | template:social-clip (v3) | layout portrait width/height preserved |
| E15 | RM-6720 | template:dialogue-scene (v3) | a11y subtitle style preserved |
| E16 | RM-6770 | template:bangla-lesson (v3) | localization layers + transitions preserved |
| E17 | RM-6820 | projects/examples/fox-dialogue (v3) | review audio clips + dialogue preserved |
| E18 | RM-6870 | projects/examples/spinning-cube (v1) | perf fps/duration schedule preserved |
| E19 | RM-6920 | template:product-scene (v3) | plugin-visible asset inventory covers references |
| E20 | RM-6970 | tests/fixtures/format-v2 | testing entity uids observable and unique |

Templates are instantiated through real
`template_instantiate` dispatch first (they carry
`{{variables}}`). Every case also asserts: old version
< 4, migrated version 4, one wrapped scene, duration
preserved, validates, scene uid assigned.

## D27 tutorial (user-runnable, executed in CI)

Run each tutorial by sending the commands, in order, to
a RustMotion session (MCP tool call or session dispatch)
with the repo as workspace root. Args are the Wave 2
case args in `crates/rm-session/src/adopt_e_surfaces.rs`
(`SURFACE_CASES`); verify the typed result named.

- Tutorial E01: open `projects/examples/scene-graph-showcase`,
  run `viewport_state` — camera, gizmo mode, projection.
- Tutorial E02: open `projects/examples/scene-graph-showcase`,
  run `scene_nodes` — >10 outliner rows incl. `orb`.
- Tutorial E03: open `projects/examples/scene-graph-showcase`,
  run `node_get` — inspected `orb` authored fields.
- Tutorial E04: open `projects/examples/fox-dialogue`,
  run `timeline_summary` — 4 dialogue clips, duration.
- Tutorial E05: open `projects/examples/fox-dialogue`,
  run `animation_track_set` — curve edit, one undo step.
- Tutorial E06: run `shader_inspect` — 4 IR instructions,
  generated WGSL.
- Tutorial E07: open `projects/examples/fox-dialogue`,
  run `rig_inspect` — 24 fox bones, rig healthy.
- Tutorial E08: open `projects/examples/fox-dialogue`,
  run `asset_list` — referenced assets with hash+size.
- Tutorial E09: run `script_diagnostics` — unknown-function
  diagnostic code + document symbols.
- Tutorial E10: open `projects/examples/fox-dialogue`,
  run `script_debug_start` — debug session paused.
- Tutorial E11: run `editor_pack_palette_inspect` —
  `project_open` top palette hit with classification.
- Tutorial E12: open `projects/examples/fox-dialogue`,
  apply the setup `edit_apply`, then run `undo` — edit
  consumed, redo available.
- Tutorial E13: open `projects/examples/fox-dialogue`,
  run `project_save_as` to
  `target/adopt-e-wave4-tutorial-autosave` — saved copy,
  asset copy complete; reopen it to recover.
- Tutorial E14: run `editor_pack_layout_apply` — layout
  effect plan, console hidden.
- Tutorial E15: run `editor_pack_a11y_inspect` — a11y
  contract ok, no problems.
- Tutorial E16: open `projects/examples/fox-dialogue`,
  run `subtitles_list` — >=4 cues with language+text.
- Tutorial E17: open `projects/examples/fox-dialogue`,
  run `comments_list` — open/resolved counts, sidecar.
- Tutorial E18: open `projects/examples/scene-graph-showcase`,
  run `viewport_stats` — authored nodes, triangle estimate.
- Tutorial E19: open `projects/examples/fox-dialogue`,
  run `plugins_list` — shipped `subtitle-lint` discovered.
- Tutorial E20: open `projects/examples/fox-dialogue`,
  run `project_validate` — valid, 4 dialogue lines.

Mutating rows (E05/E12/E13/E14) edit in-memory session
state or the named copy only; example projects on disk
are never saved.

## Counted: 340 cells

- D08 import/export x20: RM-6008, RM-6058, RM-6108,
  RM-6158, RM-6208, RM-6258, RM-6308, RM-6358, RM-6408,
  RM-6458, RM-6508, RM-6558, RM-6608, RM-6658, RM-6708,
  RM-6758, RM-6808, RM-6858, RM-6908, RM-6958.
- D14 security/capability x20: RM-6014, RM-6064, RM-6114,
  RM-6164, RM-6214, RM-6264, RM-6314, RM-6364, RM-6414,
  RM-6464, RM-6514, RM-6564, RM-6614, RM-6664, RM-6714,
  RM-6764, RM-6814, RM-6864, RM-6914, RM-6964.
- D16 observability x20: RM-6016, RM-6066, RM-6116,
  RM-6166, RM-6216, RM-6266, RM-6316, RM-6366, RM-6416,
  RM-6466, RM-6516, RM-6566, RM-6616, RM-6666, RM-6716,
  RM-6766, RM-6816, RM-6866, RM-6916, RM-6966.
- D18 undo/recovery x20: RM-6018, RM-6068, RM-6118,
  RM-6168, RM-6218, RM-6268, RM-6318, RM-6368, RM-6418,
  RM-6468, RM-6518, RM-6568, RM-6618, RM-6668, RM-6718,
  RM-6768, RM-6818, RM-6868, RM-6918, RM-6968.
- D19 collaboration/diff x20: RM-6019, RM-6069, RM-6119,
  RM-6169, RM-6219, RM-6269, RM-6319, RM-6369, RM-6419,
  RM-6469, RM-6519, RM-6569, RM-6619, RM-6669, RM-6719,
  RM-6769, RM-6819, RM-6869, RM-6919, RM-6969.
- D20 versioning/migration x20: RM-6020, RM-6070, RM-6120,
  RM-6170, RM-6220, RM-6270, RM-6320, RM-6370, RM-6420,
  RM-6470, RM-6520, RM-6570, RM-6620, RM-6670, RM-6720,
  RM-6770, RM-6820, RM-6870, RM-6920, RM-6970.
- D27 tutorial x20: RM-6027, RM-6077, RM-6127, RM-6177,
  RM-6227, RM-6277, RM-6327, RM-6377, RM-6427, RM-6477,
  RM-6527, RM-6577, RM-6627, RM-6677, RM-6727, RM-6777,
  RM-6827, RM-6877, RM-6927, RM-6977.
- D31 native runtime x20: RM-6031, RM-6081, RM-6131,
  RM-6181, RM-6231, RM-6281, RM-6331, RM-6381, RM-6431,
  RM-6481, RM-6531, RM-6581, RM-6631, RM-6681, RM-6731,
  RM-6781, RM-6831, RM-6881, RM-6931, RM-6981.
- D33 cache/streaming x20: RM-6033, RM-6083, RM-6133,
  RM-6183, RM-6233, RM-6283, RM-6333, RM-6383, RM-6433,
  RM-6483, RM-6533, RM-6583, RM-6633, RM-6683, RM-6733,
  RM-6783, RM-6833, RM-6883, RM-6933, RM-6983.
- D35 quality tiers x20: RM-6035, RM-6085, RM-6135,
  RM-6185, RM-6235, RM-6285, RM-6335, RM-6385, RM-6435,
  RM-6485, RM-6535, RM-6585, RM-6635, RM-6685, RM-6735,
  RM-6785, RM-6835, RM-6885, RM-6935, RM-6985.
- D37 cost controls x20: RM-6037, RM-6087, RM-6137,
  RM-6187, RM-6237, RM-6287, RM-6337, RM-6387, RM-6437,
  RM-6487, RM-6537, RM-6587, RM-6637, RM-6687, RM-6737,
  RM-6787, RM-6837, RM-6887, RM-6937, RM-6987.
- D38 approval gates x20: RM-6038, RM-6088, RM-6138,
  RM-6188, RM-6238, RM-6288, RM-6338, RM-6388, RM-6438,
  RM-6488, RM-6538, RM-6588, RM-6638, RM-6688, RM-6738,
  RM-6788, RM-6838, RM-6888, RM-6938, RM-6988.
- D39 backup/recovery x20: RM-6039, RM-6089, RM-6139,
  RM-6189, RM-6239, RM-6289, RM-6339, RM-6389, RM-6439,
  RM-6489, RM-6539, RM-6589, RM-6639, RM-6689, RM-6739,
  RM-6789, RM-6839, RM-6889, RM-6939, RM-6989.
- D40 concurrency x20: RM-6040, RM-6090, RM-6140, RM-6190,
  RM-6240, RM-6290, RM-6340, RM-6390, RM-6440, RM-6490,
  RM-6540, RM-6590, RM-6640, RM-6690, RM-6740, RM-6790,
  RM-6840, RM-6890, RM-6940, RM-6990.
- D43 asset pipeline x20: RM-6043, RM-6093, RM-6143,
  RM-6193, RM-6243, RM-6293, RM-6343, RM-6393, RM-6443,
  RM-6493, RM-6543, RM-6593, RM-6643, RM-6693, RM-6743,
  RM-6793, RM-6843, RM-6893, RM-6943, RM-6993.
- D46 deprecation x20: RM-6046, RM-6096, RM-6146, RM-6196,
  RM-6246, RM-6296, RM-6346, RM-6396, RM-6446, RM-6496,
  RM-6546, RM-6596, RM-6646, RM-6696, RM-6746, RM-6796,
  RM-6846, RM-6896, RM-6946, RM-6996.
- D48 acceptance x20: RM-6048, RM-6098, RM-6148, RM-6198,
  RM-6248, RM-6298, RM-6348, RM-6398, RM-6448, RM-6498,
  RM-6548, RM-6598, RM-6648, RM-6698, RM-6748, RM-6798,
  RM-6848, RM-6898, RM-6948, RM-6998.

340 counted, 0 zeroed in scope. If promoted after CI
green: 4,516 + 340 = 4,856/10,000 (before other Wave 4
domains); Domain E 426 + 340 = 766/1,000.

## Limits, stated plainly

- The subject-state engines (D08/D16/D18/D19/D33/D37/
  D38/D39/D40) are new/reused code in this module fed
  real per-workstream editor state; they are not yet
  wired into a shipped host path beyond the tests. D14/
  D20/D27/D31/D43/D46 and the RenderProfile leg of D35
  execute shipped surfaces.
- D37 enforces an authored cost cap over real subject
  size; no real spend exists to enforce. D38's gate
  consults the real registry approval class but is not
  yet consulted in the live command path.
- D31 proves deterministic native session execution, not
  a real-display/Tauri verdict (user's). D35 tier plans
  are authored editor plans applied to real state plus
  shipped render profiles; no tier pixels are judged
  (human) and no frame is rendered.
- D46's warning is emitted by the Wave 3 module entry
  point; raw `SessionManager::dispatch("preview_cancel")`
  does not warn yet (shared-file wiring, coordinator).
- D48 acceptance is executed end-to-end on real state in
  CI, not a rendered demo; the user-visible demo verdict
  stays human. No visual/animation-quality, GPU,
  real-display or screen-reader claim anywhere.
- Remaining Domain E zero pool after this wave (234):
  D02 catalog-only x6, D05 x3, D12 x20, D22/D23/D25 x20
  each, D28 x9, D32/D36/D42/D47/D49/D50 x20 each,
  D41 x16 — external/human/other-tranche cells, not
  claimed here.

## Coordinator wiring

1. Add `pub mod adopt_e_wave4;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. Requires `adopt_a_wave3` and
   `adopt_c_wave3` wired (already in tree). No
   Cargo.toml/Cargo.lock change: `serde_json`, `sha2`
   (via adopt_c_wave3), `rm-core` already dependencies.
2. Editor: `editor/src/adoptEWave4.test.tsx` is picked
   up by vitest's default glob; no config change.
3. CI gates: `cargo fmt --all --check` (Rust file
   rustfmt'd), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`, editor
   vitest + `tsc --noEmit`. E13 save-as copies land
   under `target/adopt-e-wave4-*` inside the repo and are
   removed; D39 backups and D20 template instantiations
   use OS temp dirs, removed after.
4. Promote the 340 RM ids above only on CI green.
