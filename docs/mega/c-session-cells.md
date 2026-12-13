# Phase C writer 1 — Session/MCP/CLI surfaces for Phase A packs (D04/D07/D29)

Branch `mega/c-session` off main `8d75bbe` (1,294/10,000, CI
49157864805 green). Scope: the surface-wiring remainder named
in `PROGRAM_STATUS.md` — session commands (D04), MCP tools
(D07), CLI subcommands (D29) for the Phase A packs — written
as new files only. **No existing file is edited**: the
integrator wires registry/dispatch/MCP/CLI. Nothing here is
counted closed; cells promote only through the
`surface_matrix` gates (model_only → wired → ci_verified →
closed) once wiring lands CI-green.

## What was written

15 new files, 3,907 lines, 47 unit tests (written, not run —
no local builds; GitHub Actions is the judge):

| File | Lines | Commands | Model source |
| --- | ---: | ---: | --- |
| `crates/rm-session/src/cmdpack_common.rs` | 525 | — | shared contract (below) |
| `crates/rm-session/src/cmdpack_index.rs` | 153 | 53 total | aggregator + collision check |
| `crates/rm-session/src/cmdpack_agent.rs` | 253 | 6 | `agent_intent/planning/safety/commands/routing/coordination` (in-crate) |
| `crates/rm-session/src/cmdpack_pipeline.rs` | 310 | 5 | JSON contract mirroring `rm-distributed::pipeline_queue` constants (no dep) |
| `crates/rm-session/src/cmdpack_perf.rs` | 207 | 4 | `rm-core::perf_budgets/perf_kernels` |
| `crates/rm-session/src/cmdpack_security.rs` | 243 | 5 | `security_audit/capability/injection/paths/redact` (in-crate) |
| `crates/rm-session/src/cmdpack_plugin.rs` | 298 | 3 | JSON contract mirroring `rm-plugin` manifest/capability/lifecycle (no dep) |
| `crates/rm-session/src/cmdpack_trust.rs` | 190 | 3 | `rm-core::trust_license` |
| `crates/rm-session/src/cmdpack_proof.rs` | 247 | 4 | `rm-core::proof_manifest/proof_golden` |
| `crates/rm-session/src/cmdpack_production.rs` | 239 | 4 | `rm-encoding::pack_delivery/pack_schedule_cost/pack_compliance`, `rm-audio::pack_audio_qa` |
| `crates/rm-session/src/cmdpack_script.rs` | 217 | 4 | `rm-script` builtins/compile, `pack_compiler/pack_types/pack_sandbox` |
| `crates/rm-session/src/cmdpack_render.rs` | 268 | 4 | `rm-core::render_pack_color/camera/lighting` |
| `crates/rm-session/src/cmdpack_rig.rs` | 238 | 4 | `rm-character::pack_facial/pack_retarget/pack_control_rig` |
| `crates/rm-session/src/cmdpack_web.rs` | 232 | 4 | `rm-web::pack_capability/pack_api/pack_embed/pack_player` |
| `crates/rm-session/src/cmdpack_editor.rs` | 287 | 3 | live `COMMAND_REGISTRY` palette ranking; layout/a11y contracts mirroring `editor/src/pack*.ts` |

## The shared contract (`cmdpack_common`)

One `PackSpec` per command carries exactly the
`registry::CommandInfo` classification (category, mutating,
journaled, capability, approval, confirm_arg, journal
exclusion, description) plus argument schema and kebab CLI
path. From that single source it generates all three
surfaces, preserving the live 1:1 mirror law:

- **D04** `registry_row()` — row to append to
  `COMMAND_REGISTRY`; journal partition derives from it.
- **D07** `mcp_tool()` — same shape as `rm-mcp::tool()`
  (x-schema-version 1, injected `session_id`,
  `openWorldHint: false`). One deliberate delta:
  `destructiveHint` is derived from the approval class
  instead of the current hardcoded `false`.
- **D29** `cli_descriptor()` — kebab path, `--json` always,
  `--dry-run` iff mutating, exit codes 0/2 per `rm-cli`.

Handlers are pure `handle(name, args) -> SessionResult<Value>`:
inspect never mutates; apply validates the full payload
(schema, unknown-arg rejection, confirm gates), honours
`dry_run`, and returns a deterministic effect plan
(`effects: [...]`, FNV `plan_digest`) instead of performing
I/O. The integrator's dispatch arm executes effects against
session state; journaling in `dispatch_inner` then records
journaled commands as today. `PackSpec::validate()` enforces
the registry classification rules (mutating ⇒ journaled or
exactly one non-read-only exclusion; read-only ⇒ never
journaled, no approval class; mutating pack commands must
declare a capability) and every pack's tests run it over its
whole table. `cmdpack_index::collisions()` additionally
proves no name collides with the live 204-command registry
or another pack.

Classification summary across the 53 commands: inspect
commands are read-capability, journal-excluded `read_only`;
apply commands are write/export capability, journaled
except job-control (pipeline submit/cancel) and artifact
(production delivery) exclusions; destructive approval +
confirm arg on security grant, plugin lifecycle/grant,
trust license decision, script sandbox grant; expensive on
pipeline submit; final-delivery on production delivery.
Conditional confirm gates (trust class, plugin risk/
escalation, sandbox write capability) are enforced in the
handler and declared in the spec for registry/MCP honesty.

## Cells addressed (not closed)

Each command addresses one D04, one D07 and one D29 surface
instance for its pack's domain workstreams:
53 commands × 3 dimensions = **159 surface instances**
addressed at handler-logic level. Per domain (cell RM =
`2001 + domain_index*1000 + (workstream-1)*50 + dimension-1`,
per `surfaces-cells.md`):

| Pack | Domain | D04 | D07 | D29 | Workstreams primarily served |
| --- | ---: | ---: | ---: | ---: | --- |
| agent | A | 6 | 6 | 6 | A02 intent, A03 planning, A04 commands, A12 approval-adjacent safety |
| script | B | 4 | 4 | 4 | B03 stdlib/builtins, B12 sandbox, B14 compiler |
| render | C | 4 | 4 | 4 | C08 cameras, C15 color, C07 shadows |
| rig | D | 4 | 4 | 4 | D03 control rigs, D06 retargeting, D07 facial |
| editor | E | 3 | 3 | 3 | E11 palette, E14 layout, E15 accessibility |
| web | F | 4 | 4 | 4 | F01/F04 ABI+API, F05 embed, F10 quality |
| pipeline | G | 5 | 5 | 5 | G06 queue, G08 distributed, G09 artifacts-adjacent |
| production | G | 4 | 4 | 4 | G14–G20 delivery/finishing remainder |
| security | H | 5 | 5 | 5 | H security slice (audit/paths/injection/redact) |
| plugin | H | 3 | 3 | 3 | H06 plugin SDK, H07 marketplace-adjacent |
| trust | H | 3 | 3 | 3 | H02 supply-chain/license, entitlement core features |
| perf | cross | 4 | 4 | 4 | C19/E18/F10 perf surfaces (budget data only, RM-1850) |
| proof | cross | 4 | 4 | 4 | proof/verify claims across domains |

This does **not** close the 160×3 = 480 D04/D07/D29 cells in
the surfaces pack: most workstreams still owe their own
richer surface (the floor inspect/apply pair per workstream
remains `model_only` there), and these 53 commands count
only when wired and CI-verified. Existing richer commands
(e.g. `plugins_list`, `script_run`, `web_capabilities`,
`rig_state`) are not re-claimed.

## Remaining wiring (integrator)

1. `lib.rs`: `pub mod cmdpack_common; pub mod cmdpack_index;`
   plus the twelve pack modules.
2. `registry.rs`: append the 53 rows (transcribe
   `cmdpack_index::registry_rows()` into the const table, or
   make the registry lazily built). Registry/dispatch parity
   tests will then demand the dispatch arms.
3. `dispatch_command`: one arm per name →
   `cmdpack_index::handle`, with `require(capability)` first
   and effect-plan execution against session/project state
   when `applied` is true (dry-run returns the plan only).
   Effect execution is the real remaining work per pack:
   task-plan adoption, grant application, delivery
   scheduling, facial pose, layout, quality, etc.
4. `rm-mcp::tool_definitions`: extend with
   `cmdpack_index::mcp_tools()`; MCP/registry parity test
   then covers the new tools.
5. `rm-cli`: clap subcommands from
   `cmdpack_index::cli_descriptors()` (`--json`, `--dry-run`
   when mutating, exit 2 on validation).
6. Optional dependency swaps: add `rm-distributed` /
   `rm-plugin` to `rm-session` and replace the pipeline/
   plugin JSON-contract validation with model calls.
7. CI fix rounds (fmt/clippy/compile/tests), then ledger
   promotion per dimension with the green run as evidence.

Honest limits: handlers validate and plan; they do not
execute effects, persist, transport, or render. Perf
handlers report budget data, never measured numbers. Web
tier selection from probe flags is not WebGPU proof. Editor
handlers are the session side of RM-1600; panel execution
stays in the editor.
