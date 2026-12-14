# Adoption Wave 1, Domain C — surface adoption (D04/D05/D06/D07/D29)

Base: main `86bc77d`, counted 3,816/10,000. Scope: the 100
invented-surface cells zeroed in `docs/mega/fix-c-audit.md`
(D04/D05/D06/D07/D29 ×20, RM-4001..5000). Partition check
against that audit: none of these 100 was prior-counted
(Phase E/F/G counted D01/D02/D03/D09/D10/D11/D12-partial/
D13-partial/D21/D22/D23-partial/D24/D25/D26/D34-partial/
D35-partial/D49; fix-C counted D15/D20/D34/D35 slices), so
every cell below is newly countable or stays zero, with no
overlap. Result: **91 counted, 9 zero** (pending wiring +
CI green on the exact commit; nothing here is verified
until then).

Files (new only):

- `crates/rm-session/src/adopt_c_surfaces.rs` — D04/D05/
  D07/D29 execution. Placed in `rm-session`, not
  `rm-render`: session dispatch lives there, and
  `rm-render` cannot reach the session/MCP/CLI/RMScript
  hosts.
- `editor/src/adoptCWave1.test.ts` — D06 SSR evidence
  (createElement, no JSX, per the `.ts` file list).

## Counted: 91 cells

### D04 Command/session API — 20

Each workstream dispatches a distinct real
`COMMAND_REGISTRY` command through
`SessionManager::dispatch` on a shipped example project
(scene-graph-showcase / material-studio / sim-showcase /
fox-dialogue; the two pack-inspect cases use authored
scene values) and asserts the typed result. Command names
are asserted against the registry in-test; commands are
unique per workstream (distinctness test).

| WS | Command | Subject |
| --- | --- | --- |
| C01 | `scene_nodes` | scene-graph-showcase evaluated nodes |
| C02 | `node_world_transform` | node `orb`, 4×4 world matrix |
| C03 | `asset_inspect` | Fox.glb meshes/triangles/vertices |
| C04 | `material_inspect` | `preset-metal`, hero-metal roughness 0.14 |
| C05 | `visual_validate` | material-studio, 5 textures |
| C06 | `light_mixer` | key + softbox lights |
| C07 | `light_mixer_set` | key `cast_shadow` off, verified via mixer |
| C08 | `viewport_frame` | frame `orb`, fit distance |
| C09 | `viewport_marquee` | mesh-kind marquee hits |
| C10 | `viewport_stats` | draw-call/triangle estimates |
| C11 | `render_graph` | material-studio declared passes |
| C12 | `web_capabilities` | webgpu tier selection |
| C13 | `renderer_contract` | webgl2 backend contract |
| C14 | `post_stack_set` | Ssao/Bloom/Grading resolved order |
| C15 | `render_pack_color_inspect` | key-light sRGB triple, ACES, gamut |
| C16 | `sim_emitter_set` | emitter upsert, verified via `sim_state` |
| C17 | `sim_ground` | ground query at origin |
| C18 | `finish_caption_qa` | fox-dialogue caption cues |
| C19 | `perf_frame_budget_inspect` | playback budget, `measured: false` |
| C20 | `scene_snapshot` | deterministic SHA-256 snapshot hash |

RM-4004, RM-4054, RM-4104, RM-4154, RM-4204, RM-4254,
RM-4304, RM-4354, RM-4404, RM-4454, RM-4504, RM-4554,
RM-4604, RM-4654, RM-4704, RM-4754, RM-4804, RM-4854,
RM-4904, RM-4954 (20).

### D07 Agent/MCP tool — 20

The same 20 commands executed as real MCP tools:
`rm_mcp::McpServer::handle_line` with JSON-RPC
`tools/call` (project opened via the `project_open` tool
first where needed), `isError: false` and the same typed
`structuredContent` assertions as D04. Tool names asserted
against `rm_mcp::tool_definitions()` in-test.

RM-4007, RM-4057, RM-4107, RM-4157, RM-4207, RM-4257,
RM-4307, RM-4357, RM-4407, RM-4457, RM-4507, RM-4557,
RM-4607, RM-4657, RM-4707, RM-4757, RM-4807, RM-4857,
RM-4907, RM-4957 (20).

### D29 CLI surface — 20

Real shipped `rustmotion` verbs executed as the built
binary from the test, first stdout JSON line asserted per
workstream: `world` (C01/C02/C09/C10, distinct
filter/pick/stats args), `inspect` Fox.glb (C03),
`material inspect/validate/presets/lut-validate/compare`
(C04/C05/C06/C15/C20), `renderer contract/graph`
(C07/C11/C13), `pack render-pack-camera inspect` (C08),
`web capabilities --webgpu` (C12),
`pack render-pack-settings apply --dry-run` (C14),
`sim evaluate/ground` (C16/C17), `finish caption-qa`
(C18), `pack perf-frame-budget inspect` (C19).

Deviation, stated plainly: this is subprocess execution
of the shipped binary, not an in-process call, because
`rm-cli` is binary-only (no lib target) — there is no
in-process surface to call from `rm-session`. Executing
the shipped binary is stronger evidence than descriptor
resolution; if the coordinator holds an in-process-only
rule, these 20 move back to zero without code changes
elsewhere. Binary location: `RUSTMOTION_BIN` env, else
`target/<profile>/rustmotion` beside the test binary
(workspace `cargo test` builds it first); the test panics
with that instruction if absent rather than skipping.

RM-4029, RM-4079, RM-4129, RM-4179, RM-4229, RM-4279,
RM-4329, RM-4379, RM-4429, RM-4479, RM-4529, RM-4579,
RM-4629, RM-4679, RM-4729, RM-4779, RM-4829, RM-4879,
RM-4929, RM-4979 (20).

### D05 RMScript API — 17

Real builtins executed via the shipped `script_run` host
on example projects; builtin names asserted against
`rm_script::all_builtin_names()`, edits/output asserted
per workstream: `add_node` (C01), `move_node` (C02),
`add_object` (C03), `set_material_preset` (C04),
`set_material_library` full texture registry (C05),
`apply_lighting_preset` (C06), `set_lights` cast-shadow
(C07), `set_camera` (C08), `set_node_flags`
render_enabled (C09), `instantiate_prefab` (C10),
`set_post` (C14), `kelvin_rgb` (C15), `add_sim_emitter`
(C16), `set_environment` (C17), `add_text_layer` Bangla
(C18), `scene_stats` (C19), `visual_validate` (C20).

RM-4005, RM-4055, RM-4105, RM-4155, RM-4205, RM-4255,
RM-4305, RM-4355, RM-4405, RM-4455, RM-4655, RM-4705,
RM-4755, RM-4805, RM-4855, RM-4905, RM-4955 (17).

### D06 Editor surface — 14

SSR (`renderToStaticMarkup`) evidence for workstreams
with a real panel mounted in `App.tsx`, distinct
section/props/assertion per workstream: C01/C02/C08/C09
ViewportPanel (node selection / gizmo+transform delta /
camera+projection / marquee-isolate-hide), C03
AssetBrowser Fox.glb inspect, C06/C07 LightsInspector
(light fields / cast-shadow+bias+extent), C11
RenderPanel, C12/C13 WebRuntimePanel (webgpu vs webgl2
tier), C16 SimulationPanel emitters, C18 FinishingPanel
Bangla caption check, C19 PerfPanel, C20 ProofPanel.

RM-4006, RM-4056, RM-4106, RM-4256, RM-4306, RM-4356,
RM-4406, RM-4506, RM-4556, RM-4606, RM-4756, RM-4856,
RM-4906, RM-4956 (14).

Note for adjudication: C01/C02/C08/C09 share the
ViewportPanel component (distinct mounted sections and
controls), C06/C07 share LightsInspector, C12/C13 share
WebRuntimePanel. If the coordinator requires one panel
component per cell, the duplicates trim to one each.

## Zero: 9 cells

- D05 ×3 — RM-4505 (C11 render graph), RM-4555 (C12
  WebGPU), RM-4605 (C13 WebGL2): no shipped RMScript
  builtin addresses render-graph passes or backend tier
  selection (checked core `builtin_names` + pack catalog;
  pack builtins are B-domain math/scene/tools). Forcing a
  generic builtin would be template evidence. Next step:
  ship `render_graph()` / backend-tier builtins in
  `rm-script`, then recount.
- D06 ×6 — RM-4156 (C04 materials), RM-4656 (C14 post),
  RM-4706 (C15 color): the material/look/color controls
  live in unexported inspector sections inside `App.tsx`;
  no mounted panel component exists to render or dispatch
  from. RM-4206 (C05 textures/samplers), RM-4456 (C10
  instancing/batching), RM-4806 (C17 terrain/environment):
  no editor panel exists at all. A generic asset list or
  a kelvin field is not counted as a sampler or
  color-pipeline surface. Next step: extract/mount real
  panels (material, texture/sampler, batching, post,
  color, environment), then recount.

## Wiring (coordinator)

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_c_surfaces;`
2. `crates/rm-session/Cargo.toml`: add dev-dependency
   `rm-mcp = { path = "../rm-mcp" }` (D07 test only;
   dev-dependency cycle with `rm-mcp`'s normal dependency
   on `rm-session` is allowed by Cargo). Refresh
   `Cargo.lock` for `--locked` CI.
3. Editor test is auto-discovered by vitest's default
   `src/*.test.ts` glob; no config change.
4. CI: `cargo clippy --workspace --all-targets --locked
   -- -D warnings`, `cargo test --workspace --locked`
   (builds the `rustmotion` binary the D29 test spawns),
   editor `npm run typecheck` + `npm test`. No local
   builds were run by this writer (CI-only law); all
   counting above is conditional on green CI on the exact
   commit.

## Honest limits

- No GPU rendering, frame, or visual-quality claim: D04/
  D07/D29 subjects are session state, declared graph,
  budgets, and file inspection on shipped examples.
  C19 numbers are budget data labelled `measured: false`.
- D12 hardware (Vega 7), D23 table goldens, and D50
  owners remain blocked-human exactly as in fix-C; this
  wave does not touch them.
- Mutating cases (C07/C14/C16) edit in-memory session
  state only; example projects on disk are never saved.
