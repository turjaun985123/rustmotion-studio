# Adoption Wave 2 — Domain G (Production/Cloud RM-8001..9000)

Scope: the 136 invented-surface cells zeroed in
`docs/mega/fix-g-audit.md` — D04 ×19, D05 ×20, D06 ×20,
D07 ×19, D28 ×19, D29 ×19, D41 ×20 (G19's D04/D07/D29 and
G17's D28 were prior-counted and are not in the 136) — plus
Plan 2 WS16/WS17 items where genuinely adoptable.

**Nothing here counts until the coordinator wires the
modules (below) and CI is green.** No local build/test was
run (standing law); only `rustfmt` on the new Rust files.

## Files

- `crates/rm-session/src/adopt_g_surfaces.rs` — D04, D05,
  D28, D41 + shared `SURFACE_CASES` for D07.
- `crates/rm-mcp/src/adopt_g_surfaces.rs` — D07 + WS16
  RM-1780.
- `crates/rm-cli/src/adopt_g_surfaces.rs` — D29.
- `editor/src/adoptGWave2.test.tsx` — D06 (vitest, no
  wiring needed).
- This doc.

## Coordinator wiring (shared files, not edited here)

- `crates/rm-session/src/lib.rs`: `pub mod adopt_g_surfaces;`
- `crates/rm-mcp/src/lib.rs`: `pub mod adopt_g_surfaces;`
- `crates/rm-cli/src/main.rs`: `#[cfg(test)] mod adopt_g_surfaces;`
- No Cargo change expected (`rm-mcp` already depends on
  `rm-session`; session already depends on `rm-script`).

## Result: 102 counted / 34 zero of 136, +1 WS16 item

| Dim | Counted | Zero | Surface executed |
| --- | ---: | ---: | --- |
| D04 session command | 19 | 0 | distinct registry command per workstream via `SessionManager::dispatch`, typed result asserted |
| D07 MCP tool | 19 | 0 | same subjects via JSON-RPC `tools/call`, `isError`/`content`/`structuredContent` asserted |
| D29 CLI verb | 19 | 0 | shipped verb handlers in-process, success + file side effects |
| D05 RMScript builtin | 13 | 7 | distinct shipped builtin per workstream via `script_run` |
| D06 editor panel | 16 | 4 | SSR of genuinely mounted App panels, distinct section per workstream |
| D28 preset/template | 12 | 7 | shipped templates / delivery profiles / production templates loaded via dispatch |
| D41 plugin hook | 4 | 16 | `plugins/subtitle-lint` through the subprocess plugin runtime |
| **Total** | **102** | **34** | |

Plus Plan 2 **WS16 RM-1780** (MCP submit/monitor production
jobs) — see limits. No WS17 item claimed (budgets/judges
remain unmeasured; hardware items blocked).

If all 102 promote, Domain G moves 232 → 334/1,000 cells
(fix-G baseline) and the adoption-map total gains +102
cells (+1 WS16 item), subject to the coordinator's ledger
and parallel waves.

## Counted cells

### D04 (19) — `SURFACE_CASES`, distinct command each

RM-8004 `asset_import_plan` · RM-8054 `asset_matrix` ·
RM-8104 `project_validate` · RM-8154 `project_diff` ·
RM-8204 `review_report` · RM-8254 `pipeline_queue_inspect`
· RM-8304 `job_status` (real preview job) · RM-8354
`production_schedule_inspect` · RM-8404 `asset_pack` ·
RM-8454 `agent_plan_inspect` · RM-8504
`pipeline_job_inspect` · RM-8554 `security_redact_inspect`
· RM-8604 `job_events` (real preview job) · RM-8654
`asset_unpack` · RM-8704 `finish_preflight` · RM-8754
`finish_caption_qa` · RM-8804 `production_delivery_inspect`
· RM-8854 `asset_credits` · RM-8954 `proof_claim_inspect`.

### D07 (19)

Same 19 tools through MCP: RM-8007, 8057, 8107, 8157,
8207, 8257, 8307, 8357, 8407, 8457, 8507, 8557, 8607,
8657, 8707, 8757, 8807, 8857, 8957. MCP tools mirror
session commands 1:1 by design; transport/catalogue
execution is the D07 surface.

### D29 (19) — distinct shipped verb each

RM-8029 `asset import --dry-run` · RM-8079 `asset matrix`
· RM-8129 `validate` · RM-8179 `diff` · RM-8229
`approvals` · RM-8279 `queue submit` · RM-8329 `worker
register` · RM-8379 `plan` · RM-8429 `asset pack` ·
RM-8479 `pack agent-plan inspect` · RM-8529 `pack
pipeline-job inspect` · RM-8579 `pack security-redact
inspect` · RM-8629 `host journal-check` · RM-8679 `asset
unpack` · RM-8729 `finish profiles` · RM-8779 `finish
subtitles` · RM-8829 `finish templates` · RM-8879 `asset
licenses` · RM-8979 `pack proof-claim inspect`.

### D05 (13) — distinct shipped builtin each

RM-8005 `asset_kind_for` · RM-8055 `asset_matrix` ·
RM-8105 `validate` · RM-8155 `compare_golden` · RM-8405
`asset_report` · RM-8555 `capability_check` · RM-8605
`log` · RM-8705 `delivery_presets` · RM-8755
`caption_cps` · RM-8805 `loudness_targets` · RM-8855
`asset_preflight` · RM-8905 `state_machine_tick` ·
RM-8955 `assert_approx`.

### D06 (16) — mounted panel section each

RM-8006 ImportWizard import-plan · RM-8056 ImportWizard
interchange matrix · RM-8106 TemplatesPanel · RM-8156
DiffPanel · RM-8206 CommentsPanel · RM-8256 PipelinePanel
· RM-8356 FinishingPanel batch command · RM-8406
ImportWizard relink · RM-8556 SecurityPanel · RM-8606
EventLogPanel · RM-8706 FinishingPanel preset · RM-8756
FinishingPanel caption/loudness · RM-8806 ProductionPanel
· RM-8856 ImportWizard credits · RM-8906 AgentPanel ·
RM-8956 ProofPanel.

### D28 (12) — shipped content each

RM-8028 template `product-scene` · RM-8128 template
`dialogue-scene` · RM-8228 profile `review` · RM-8328
profile `low-resource` · RM-8378 production template
`social-explainer` · RM-8428 profile `archival` · RM-8478
profile `preview` · RM-8728 profile `final` · RM-8778
production template `character-dialogue` · RM-8878
template `bangla-lesson` (MIT, classified permissive) ·
RM-8928 production template `product-demo` · RM-8978
template `explainer-short` (instantiated in temp
workspace, opened, `project_validate` passes).

### D41 (4) — subtitle-lint hook aspects

RM-8241 review write (`comment_add`) denied, no comment
written · RM-8591 read-only host refuses `plugin_run`
(`capability_denied`) · RM-8791 strict lint over real fox
cues · RM-8991 acceptance verdict flips by threshold.

### WS16 (1)

RM-1780 MCP tools for submitting and monitoring production
jobs: `preview_start` submits a real session job,
`job_status`/`job_events` monitor it, `pipeline_queue_inspect`
/ `pipeline_job_inspect` execute. **Limit:** submission is
a session worker-thread job, not enqueue into a hosted
distributed queue (`pipeline_job_apply` is an effect plan
with no transport). Coordinator may downgrade to partial.

## Zeroed cells (34) with reasons

D05 (7): RM-8205 no review builtin · RM-8255 no queue
builtin · RM-8305 no worker builtin · RM-8355
`chunk_list` is generic stdlib, not distributed render ·
RM-8455 no cost builtin · RM-8505 no tenant builtin ·
RM-8655 no backup builtin (generic JSON ≠ backup).

D06 (4): RM-8306 no fleet panel · RM-8456 PerfPanel frame
budget ≠ production cost · RM-8506 TrustPanel ≠ tenant
admin · RM-8656 no backup panel.

D28 (7): RM-8078 no DCC preset · RM-8178 no merge preset
· RM-8278 no queue preset · RM-8528 no tenant preset ·
RM-8578 no sandbox preset · RM-8628 no observability
preset · RM-8678 no backup preset (archival counted for
G09, not reused).

D41 (16): RM-8041, 8091, 8141, 8191, 8291, 8341, 8391,
8441, 8491, 8541, 8641, 8691, 8741, 8841, 8891, 8941 —
the only shipped runnable plugin is subtitle-lint; it has
no hook for those workstreams. Example plugin manifests
(asset-importer, render-pass, template-pack, agent-tool)
have no runnable module.

## Honest limits

- Pack inspect/apply commands validate and plan; they do
  not enqueue to a hosted queue, provision tenants, or
  spend money. G10 budget = plan cost units; G11 tenant =
  validated isolation field on a job submission.
- G07/G13 observe a real session preview job on its worker
  thread; no fleet registry or metrics exporter exists.
- D06 supplied typed props prove component surface; App
  mounts pack panels without jobs/log/command props, so
  App data wiring is not claimed. Raw pack dispatch names
  (`pipeline_jobs_apply`, `security_capability_apply`,
  `agent_studio_apply`) are translated/blocked by
  `panelDispatch.ts`, not claimed as session commands.
  DiffPanel SSR covers the initial surface only.
- D29 handlers print JSON and return `Result`; success +
  side-effect files are the evidence. G13 uses
  `host journal-check`, not the heavier `host check`. G15
  uses `finish profiles` (preflight pass/fail depends on
  an ffmpeg binary in CI).
- D28 G01/G08/G10 ties are preset-content ties (product
  asset template, social-cut batch bundle, cheap preview
  tier), not ingestion/distributed/cost execution.
- D41 G20 is a subtitle-QA acceptance gate, not full
  production acceptance.
- Shipped examples are never mutated: pack/unpack,
  queue/plan, template instantiation, and plugin runs all
  use temp/scratch dirs, cleaned up.

## CI gates (coordinator)

Wire the three modules, then CI must pass: `rm-session`,
`rm-mcp`, `rm-cli` test suites (new tests:
`adoption_tables_are_distinct_and_registered`,
`d04_adopted_cells_execute_real_session_commands`,
`d05_adopted_cells_execute_shipped_builtins`,
`d28_shipped_presets_and_templates_load`,
`d41_subtitle_lint_hook_executes_through_plugin_runtime`,
`d07_adopted_cells_execute_registered_mcp_tools`,
`ws16_rm1780_mcp_submit_and_monitor_production_job`,
`d29_rows_are_distinct`,
`d29_adopted_cells_execute_shipped_cli_verbs`) and the
editor vitest suite (`adoptGWave2.test.tsx`, 16 tests).
Until then: **unverified**.
