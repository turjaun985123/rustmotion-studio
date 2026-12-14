# Adoption Wave 1, Domain D — invented surfaces adopted (92 of 98)

Scope: the 98 invented-surface cells zeroed in
`docs/mega/fix-d-audit.md` (D04/D07/D29 x20 each, D05/D06
x19 each; WS12's D05 cell and WS3's D06 cell were
prior-counted and are not in the 98). Main `86bc77d`,
counted 3,816/10,000. Nothing here counts until the
coordinator wires the files and CI is green on the merged
commit; this doc is the exact claim to promote then.

## Files

- `crates/rm-cli/src/adopt_d_surfaces.rs` — D04/D05/D07/D29
  mapping tables (`D04_ROWS`/`D05_ROWS`/`D07_ROWS`/
  `D29_ROWS`, `ZEROED`) plus execution tests. Placement
  deviation, stated plainly: the task named
  `crates/rm-character/src/adopt_d_surfaces.rs` (or
  rm-session), but `rm-character` depends only on
  rm-core/rm-animation and reaches none of the four
  surfaces, and `rm-session` reaches only D04/D05
  (`rm-mcp`/`rm-cli` depend on it; `rm-cli` is bin-only, no
  library target, so its verb handlers cannot be imported
  from elsewhere). `rm-cli` is the only crate whose graph
  reaches session dispatch, MCP dispatch, RMScript (via the
  session script host) and the shipped CLI handlers, so the
  file lives there. No other file was edited.
- `editor/src/adoptDWave1.test.ts` — D06 SSR tests over the
  genuinely mounted panels.
- This doc.

## Subject and execution shape

Real subject: shipped example
`projects/examples/fox-dialogue` (Fox GLB, Bangla/English
dialogue, Survey/Walk/Run clips), seeded through real
session dispatch with a quadruped template rig bound to the
fox (IK chain over verified template leg bones), a
locomotion/facial acting profile, a unified animation
system (FOV curve track, Walk clip/strip, state machine,
speed parameter, spring procedural motion), and where
needed a simulation system (pinned cloth, rigid body,
emitter) and a crowd group. Every counted cell executes
its surface on that subject and asserts a typed field of
the result. Surfaces are distinct per workstream within
each dimension, enforced by
`adoption_tables_are_distinct_and_registered`, which also
checks every D04/D07 name against
`rm_session::COMMAND_REGISTRY`, every D07 name against
`rm_mcp::tool_definitions()`, and every D05 name against
`rm_script::all_builtin_names()`.

- D04: `SessionManager::dispatch` per workstream.
- D07: `McpServer::handle_line` — `initialize`,
  `tools/list` catalogue check, then `tools/call` per
  workstream, asserting `isError == false` and typed
  `structuredContent`. MCP tools mirror session commands
  1:1 by design (ADR-002); where a distinct tool exists it
  is used (e.g. WS5 `rig_evaluate` vs D04 `rig_ik_set`,
  WS15 `sim_evaluate` vs `sim_body_set`), otherwise the
  same command name is dispatched through the MCP
  transport, which is the dimension's surface.
- D05: `script_run` through the session script host;
  edit-collecting builtins run applied (edit must
  deserialize, validate and commit), not dry-run.
- D29: shipped verb handlers executed in-process
  (`wave12`..`wave15` `cmd_anim`/`cmd_rig`/`cmd_character`/
  `cmd_sim`, `cmdpack_cmd::cmd_pack` for pack verbs)
  against a saved copy of the seeded project (assets
  copied, temp dir under `target/`, cleaned up). Handlers
  return `Result<(), CliError>` and print JSON events, so
  D29 asserts success on the real subject (plus the sim
  bake output file's cache key/frames), not a typed
  payload.
- D06: `RigPanel`/`CharacterPanel`/`AnimationPanel`/
  `SimulationPanel` are mounted as App.tsx bottom tabs
  (`rig`/`character`/`animation`/`simulation`); SSR-rendered
  over the shipped demo project (real rig/animation/acting
  data) plus a typed simulation system, asserting the
  distinct section per workstream. The Phase C pack
  `panelRig.tsx` is mounted but data-less in App and its
  dispatch button names `rig_editor_apply`, which is not in
  the session registry — it is not claimed here.

## Counted: 92 cells

### D04 command/session API — 20

RM-5004 rig_inspect, RM-5054 rig_weights,
RM-5104 rig_pack_control_inspect, RM-5154 rig_auto,
RM-5204 rig_ik_set, RM-5254 rig_retarget,
RM-5304 rig_pack_facial_inspect, RM-5354 character_lipsync,
RM-5404 character_state (locomotion config),
RM-5454 animation_state_machine_set,
RM-5504 animation_timeline_op, RM-5554 animation_track_set,
RM-5604 animation_evaluate (procedural spring offset),
RM-5654 character_crowd_set, RM-5704 sim_body_set,
RM-5754 sim_set (pinned cloth), RM-5804 sim_emitter_set,
RM-5854 sim_bake, RM-5904 character_compress,
RM-5954 character_validate.

### D07 agent/MCP tool — 20

RM-5007 rig_state, RM-5057 rig_weights,
RM-5107 rig_pack_control_inspect, RM-5157 rig_auto,
RM-5207 rig_evaluate (IK chain errors),
RM-5257 rig_pack_retarget_inspect,
RM-5307 rig_pack_facial_apply (clamped, dry-run),
RM-5357 character_lipsync, RM-5407 character_inspect
(movement_state walk), RM-5457 animation_state,
RM-5507 animation_clip_set (strip), RM-5557 animation_bake,
RM-5607 animation_evaluate, RM-5657 character_crowd_set,
RM-5707 sim_evaluate, RM-5757 sim_state (cloths),
RM-5807 sim_emitter_set, RM-5857 sim_bake,
RM-5907 character_compress, RM-5957 sim_validate.

### D05 RMScript API — 18

RM-5005 rig_state, RM-5055 skin_weight_problems,
RM-5105 add_rig_template, RM-5155 rig_template,
RM-5205 two_bone_ik, RM-5255 detect_role, RM-5305 blink_at,
RM-5355 viseme_for, RM-5405 character_inspect,
RM-5455 state_machine, RM-5505 anim_strip,
RM-5605 animation_evaluate, RM-5655 set_crowd,
RM-5705 add_sim_body, RM-5755 set_simulation (cloth),
RM-5805 add_sim_emitter, RM-5855 sim_evaluate (cache key),
RM-5955 rig_health.

### D29 CLI surface — 19

RM-5029 rig inspect, RM-5079 rig weights,
RM-5129 pack rig-pack-control inspect, RM-5229 rig evaluate,
RM-5279 rig retarget, RM-5329 pack rig-pack-facial inspect,
RM-5379 character visemes, RM-5429 character evaluate,
RM-5479 anim inspect, RM-5529 anim events,
RM-5579 anim bake, RM-5629 anim evaluate,
RM-5679 character export, RM-5729 sim evaluate,
RM-5779 sim inspect, RM-5829 sim metrics,
RM-5879 sim bake, RM-5929 character compress,
RM-5979 character validate.

### D06 editor surface — 15

RM-5006 RigPanel bone tree, RM-5056 RigPanel weight view,
RM-5206 RigPanel IK chains,
RM-5256 CharacterPanel retarget profile summary,
RM-5306 CharacterPanel facial preview,
RM-5356 CharacterPanel lip-sync, RM-5406 CharacterPanel
locomotion, RM-5456 AnimationPanel state-machine graph,
RM-5506 AnimationPanel clips, RM-5556 AnimationPanel
unified curves, RM-5606 AnimationPanel procedural summary,
RM-5656 CharacterPanel crowd, RM-5706 SimulationPanel
bodies, RM-5756 SimulationPanel cloths,
RM-5806 SimulationPanel emitters.

## Zeroed: 6 cells, with reasons

- RM-5905 (D05 WS19 compression): no shipped RMScript
  builtin compresses animation keys; `character_compress`
  exists only as session/MCP/CLI surface.
- RM-5179 (D29 WS4 auto-rigging): no shipped CLI verb
  auto-rigs; `rig_auto` is session/MCP only and
  `rig template` is template generation, not auto-rigging
  from bounds/landmarks.
- RM-5156 (D06 WS4 auto-rigging): no mounted editor
  section.
- RM-5856 (D06 WS18 sim caching): cache exists in the
  editor data model (`SimulationSystem.cache`) but no
  mounted panel displays it.
- RM-5906 (D06 WS19 compression): no mounted editor
  section.
- RM-5956 (D06 WS20 character validation): no mounted
  character-validation section (SimulationPanel problems
  are simulation validation, not character validation).

92 counted + 6 zeroed = 98, the full invented-surface
scope. Partition vs `fix-d-audit.md`: that audit counted
58 of the 699 written D cells (D15 x11, D20 x10, D34 x19,
D35 x18) and zeroed 641, including these 98 invented-
surface cells. This wave re-audits only the 98; no cell
counted there is recounted here (disjoint dimension sets:
D04/D05/D06/D07/D29 vs D15/D20/D34/D35), and the w-d
template code is not the evidence — the real surfaces
above are. If promoted after CI green: 3,816 + 92 =
3,908/10,000; Domain D 359 + 92 = 451/1,000.

## Limits, stated plainly

- D29 verb handlers print JSON and return `()`; success on
  the seeded real project is asserted, typed payloads are
  not (except the sim-bake file). Generic verbs carry
  workstream subjects: WS5 `rig evaluate` (IK errors in
  output), WS9 `character evaluate` (locomotion state),
  WS10 `anim inspect` (state-machine counts), WS14
  `character export` (crowd groups), WS16 `sim inspect`
  (cloth list), WS17 `sim metrics` (particle budget).
- D05 WS3 `add_rig_template` / WS4 `rig_template` are rig
  construction/generation builtins; no control-rig-specific
  or bounds-based auto-rig builtin ships.
- D06 WS6 retarget and WS13 procedural are summary lines
  in mounted panels, not dedicated sections; counted as
  mounted workstream data display, labelled as such.
- D07 tools mirror session commands 1:1 (ADR-002); the
  MCP transport + catalogue are the executed surface.
- No visual/animation-quality, GPU, or real-device claim;
  editor evidence is SSR markup of mounted components,
  not a running Tauri window.

## Coordinator wiring

1. Add `mod adopt_d_surfaces;` to `crates/rm-cli/src/main.rs`
   (alphabetical with the other `mod` lines). No Cargo.toml
   or Cargo.lock change: all dependencies already exist.
2. `editor/src/adoptDWave1.test.ts` needs no wiring
   (vitest picks up `*.test.ts`); typecheck covers it.
3. CI gates: `cargo fmt --all --check` (file rustfmt'd),
   `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, editor typecheck + vitest.
   The D29 test writes under `target/adopt-d-wave1-<pid>`
   inside the repo (session workspace root) and removes it.
4. Promote the 92 RM ids above only on CI green; the 6
   zeroed ids stay zero with the reasons given.
