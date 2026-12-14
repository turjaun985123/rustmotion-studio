# Adoption Wave 2, Domain E — invented surfaces adopted (112 of 160)

Scope: the 160 invented-surface cells zeroed in
`docs/mega/fix-e-audit.md` (D04/D05/D07/D29 x20 each plus
D28/D41/D45/D46 x20 each; Editor/HCI RM-6001..7000).
Counted 3,816/10,000 + Wave 1 pending. Nothing here counts
until the coordinator wires the files and CI is green on
the merged commit; this doc is the exact claim to promote
then. Partition is asserted in code
(`counted_ids_partition_against_fix_e_zeroed_pool`):
112 counted + 48 zeroed = 160, disjoint and exhaustive
against the fix-e zeroed pool for these eight dimensions.
No cell counted in the fix phase (D13/D15/D44 x20) or
prior-counted is recounted; the w-e template code is not
the evidence — the real surfaces below are.

## Files

- `crates/rm-session/src/adopt_e_surfaces.rs` — D04
  `SURFACE_CASES`, D05 `SCRIPT_CASES`, D28/D41 execution
  tests, D45 `D45_PINS_E`, `COUNTED_IDS`/`ZEROED`
  partition tables.
- `crates/rm-mcp/src/adopt_e_surfaces.rs` — D07 leg: the
  same 20 cases as real MCP tools via
  `McpServer::handle_line` `tools/call` (MCP leg lives in
  rm-mcp; a dev-cycle in rm-session would duplicate the
  `rm_session` type).
- `crates/rm-cli/src/adopt_e_surfaces.rs` — D29 leg:
  shipped verb handlers executed in-process (rm-cli
  modules are cfg(test)).
- This doc. No `lib.rs`/`main.rs`/`PROGRAM_STATUS.md`
  edits (coordinator wiring below).

## Subject and execution shape

Real subjects: shipped examples `scene-graph-showcase`
(orb node hierarchy) and `fox-dialogue` (Fox GLB,
dialogue/subtitle cues), `material-studio`,
`animation-showcase`, shipped templates, shipped example
script, shipped subtitle-lint plugin. Every counted cell
executes its surface on a workstream-tied subject with
distinct command/builtin/verb and typed assertion per
workstream within each dimension (distinctness asserted
in `adoption_tables_are_distinct_and_registered`, which
also checks D04 names against `COMMAND_REGISTRY` and D05
names against `rm_script::all_builtin_names()`; the MCP
leg checks D07 names against `tool_definitions()`).

- D04: `SessionManager::dispatch` per workstream.
- D07: MCP `tools/call` per workstream, `isError == false`
  and typed `structuredContent` asserted with the same
  checks as D04. MCP tools mirror session commands 1:1
  by design (ADR-002); the MCP transport + catalogue are
  the executed surface.
- D05: `script_run` through the session script host;
  edit-collecting builtins run applied (edit must
  deserialize, validate and commit), not dry-run.
- D29: shipped verb handlers in-process (`cmd_world`,
  `cmd_inspect`, `cmd_anim`, `cmd_material`, `cmd_rig`,
  `cmd_asset`, `cmd_script`, `cmd_pack`, `cmd_host`,
  `cmd_migrate`, `cmd_subtitles`, `cmd_comment`,
  `cmd_plugin`, `cmd_validate`). Handlers print JSON and
  return `()`, so D29 asserts success on the real subject
  plus output-file contents where the verb writes one
  (SRT cue timings, journal file creation).
- D28: shipped preset/template content loaded and used
  through dispatch (preset application, template
  instantiation into a temp workspace, shipped manifest/
  script loading).
- D41: hooks execute through the real plugin runtime —
  the Wave 5 subprocess host behind `plugin_run` running
  the one shipped runnable plugin, `plugins/subtitle-lint`,
  on the real fox-dialogue cues (temp workspace copy).
- D45: two real registry commands pinned per workstream
  (category/mutating/journaled/capability/approval/
  confirm arg, plus pack arg schemas where they exist),
  checked by the executed
  `adopt_a_surfaces::registry_compat_problems` with a
  drifted-pin negative control, and served live by
  `command_registry` dispatch.

## Counted: 112 cells

### D04 command/session API — 20

RM-6004 viewport_state, RM-6054 scene_nodes,
RM-6104 node_get, RM-6154 timeline_summary,
RM-6204 animation_track_set, RM-6254 shader_inspect
(material-graph compile), RM-6304 rig_inspect,
RM-6354 asset_list, RM-6404 script_diagnostics,
RM-6454 script_debug_start, RM-6504
editor_pack_palette_inspect, RM-6554 undo (after a real
edit), RM-6604 project_save_as (+ reopen/validate in
test), RM-6654 editor_pack_layout_apply,
RM-6704 editor_pack_a11y_inspect, RM-6754 subtitles_list,
RM-6804 comments_list, RM-6854 viewport_stats,
RM-6904 plugins_list, RM-6954 project_validate.

### D07 agent/MCP tool — 20

RM-6007, RM-6057, RM-6107, RM-6157, RM-6207, RM-6257,
RM-6307, RM-6357, RM-6407, RM-6457, RM-6507, RM-6557,
RM-6607, RM-6657, RM-6707, RM-6757, RM-6807, RM-6857,
RM-6907, RM-6957 — same commands as D04 per workstream,
executed as MCP tools (see ADR-002 note above).

### D05 RMScript API — 17

RM-6005 set_camera, RM-6055 scene_nodes,
RM-6105 node_query, RM-6155 timeline_summary,
RM-6205 curve_sample, RM-6255 material_presets,
RM-6305 rig_template, RM-6355 asset_report,
RM-6405 lint_quick_fixes, RM-6455 log,
RM-6655 add_text_layer, RM-6705 contrast_ratio,
RM-6755 add_subtitle_cue, RM-6805 add_marker,
RM-6855 scene_stats, RM-6905 capability_check,
RM-6955 assert_approx.

### D29 CLI surface — 20

RM-6029 pack render-pack-camera inspect,
RM-6079 world --name orb, RM-6129 inspect Fox.glb,
RM-6179 anim events, RM-6229 anim evaluate,
RM-6279 material graph-compile, RM-6329 rig inspect,
RM-6379 asset deps, RM-6429 script check (shipped
fox-story.rms), RM-6479 script run --dry-run (shipped
runtime-test.rms), RM-6529 pack editor-pack-palette
inspect, RM-6579 host journal-check,
RM-6629 migrate --dry-run, RM-6679 pack
editor-pack-layout apply, RM-6729 pack editor-pack-a11y
inspect, RM-6779 subtitles srt, RM-6829 comment list,
RM-6879 pack perf-frame-budget inspect,
RM-6929 plugin list, RM-6979 validate.

### D28 template/preset — 11

RM-6028 E01 golden-hour lighting preset applied,
RM-6178 E04 dialogue-scene template instantiated +
timeline loaded, RM-6228 E05 easing preset table
(ease-in-out bezier pinned), RM-6278 E06 material preset
definitions loaded, RM-6328 E07 quadruped rig template
instantiated, RM-6378 E08 explainer-short template
instantiated + asset inventory, RM-6428 E09 shipped
fox-story.rms starter script diagnostic-clean,
RM-6778 E16 bangla-lesson template validated + Bangla
variables, RM-6878 E18 named perf profiles loaded,
RM-6928 E19 panel-declarative example manifest loaded
(panel zone/widgets pinned, nothing granted),
RM-6978 E20 whole 6-template catalog validates.

### D41 plugin boundary — 4

RM-6741 E15 reading-speed (chars/sec) gate flips the
lint verdict, RM-6791 E16 strict cue-length lint over
real cues via the plugin's `subtitles_list` callback,
RM-6841 E17 read-only plugin's `comment_add` callback
denied, no comment written, RM-6941 E19 host discovers
and runs the shipped plugin, lenient run passes.

### D45 API compatibility — 20

RM-6045, RM-6095, RM-6145, RM-6195, RM-6245, RM-6295,
RM-6345, RM-6395, RM-6445, RM-6495, RM-6545, RM-6595,
RM-6645, RM-6695, RM-6745, RM-6795, RM-6845, RM-6895,
RM-6945, RM-6995 — two pinned registry commands per
workstream (the D04 command plus its workstream sibling;
pack arg schemas pinned for palette/layout/a11y/perf).

## Zeroed: 48 cells, with reasons

- D05 x3: RM-6505 (E11 palette: no shipped builtin lists
  or ranks palette commands), RM-6555 (E12 history: no
  undo/redo builtin), RM-6605 (E13 recovery: no
  autosave/recovery builtin).
- D28 x9: RM-6078 E02, RM-6128 E03, RM-6478 E10,
  RM-6528 E11, RM-6578 E12, RM-6628 E13, RM-6678 E14
  (layout names exist but no shipped layout preset
  content is loaded by any surface), RM-6728 E15,
  RM-6828 E17 — no shipped preset/template content tied
  to the workstream.
- D41 x16: RM-6041, RM-6091, RM-6141, RM-6191, RM-6241,
  RM-6291, RM-6341, RM-6391, RM-6441, RM-6491, RM-6541,
  RM-6591, RM-6641, RM-6691 (panel-declarative example is
  manifest-only, no panel hook executes), RM-6891,
  RM-6991 — the only runnable plugin is subtitle-lint;
  it has no genuine hook point for these workstreams.
  Next step: ship runnable plugins for those hook
  points, then execute them the same way.
- D46 x20: RM-6046, RM-6096, RM-6146, RM-6196, RM-6246,
  RM-6296, RM-6346, RM-6396, RM-6446, RM-6496, RM-6546,
  RM-6596, RM-6646, RM-6696, RM-6746, RM-6796, RM-6846,
  RM-6896, RM-6946, RM-6996 — no shipped API is
  deprecated and no shipped deprecation warning exists
  to execute (no `#[deprecated]` in the workspace, no
  legacy-alias warning in dispatch/script/CLI).
  Manufacturing a deprecated alias in a new file would
  be invented surface. Next step: deprecate a real API
  in shipped code with a warning, then execute it per
  workstream.

112 counted + 48 zeroed = 160, the full invented-surface
scope for these dimensions. If promoted after CI green
(and Wave 1 promotion): Domain E 314 + 112 = 426/1,000.

## Limits, stated plainly

- E13 D04/D07: no autosave dispatch command exists (the
  bridge autosave is frontend-driven, not a session
  command); the counted surface is `project_save_as`
  copy + reopen/validate in the D04 test. D29 E13 is
  `migrate --dry-run` (format-recovery report, no
  writes). E12 D29 is `host journal-check` (history
  journal), not an undo verb — no undo CLI verb ships.
- E14 layout apply is an effect plan
  (`set_editor_layout`) the editor executes; the session
  validates panels and records the plan, it does not
  itself move panels. E15 a11y inspect validates a
  surface descriptor against the shipped contract; it is
  not a screen-reader verdict (user's).
- E10 D29 uses `script run --dry-run` on the shipped
  runtime-test script; the stdin-driven `script debug`
  verb is not executed in-process (would block on test
  stdin). The debugger surface itself is counted at
  D04/D07 (`script_debug_start`).
- D28 E01 is a lighting look preset applied to the
  viewport subject, not a camera/viewport preset (none
  ships). D28 E19 loads the declarative panel manifest;
  no panel is hosted/rendered by that dispatch.
- D41 counts only where subtitle-lint genuinely serves
  the workstream; `rm-plugin` contributions remain
  manifest models and are not counted.
- D45 non-pack commands carry no argument schema in the
  registry, so their pins cover registry fields only.
- No visual/animation-quality, GPU, real-display, or
  screen-reader claim anywhere in this wave.

## Coordinator wiring

1. Add `pub mod adopt_e_surfaces;` to
   `crates/rm-session/src/lib.rs` (with the other
   `adopt_*` modules) and `crates/rm-mcp/src/lib.rs`.
2. Add `#[cfg(test)] mod adopt_e_surfaces;` to
   `crates/rm-cli/src/main.rs` (with the other cfg(test)
   adopt modules).
3. No Cargo.toml/Cargo.lock change: all dependencies
   already exist (rm-session already depends on
   rm-script; rm-mcp/rm-cli already depend on rm-session).
4. CI gates: `cargo fmt --all --check` (files
   rustfmt'd), `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo test --workspace`. The D04/D07
   E13 case writes under `target/adopt-e-wave2-autosave`
   inside the repo (session workspace root) and removes
   it; D28/D41/D29 temp workspaces are under the OS temp
   dir and removed. The D41 test spawns `python3` for
   the subtitle-lint plugin, same as the existing collab
   plugin test.
5. Promote the 112 RM ids above only on CI green; the
   48 zeroed ids stay zero with the reasons given.
