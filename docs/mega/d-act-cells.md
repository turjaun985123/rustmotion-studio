# Phase D writer 2 — Effect-plan actuators + panel dispatch translations

Branch `mega/d-act` off main `8cdb630` (1,559/10,000).
Status: **code-exists, unverified** — no local build/test was
run (workspace law: GitHub Actions CI is the only judge).
Nothing here counts as closed until the integrator wires it
(below), CI is green on the merged commit, and the ledger
promotes per dimension. New files only; no existing file is
edited.

Scope: the Phase C remainder named in `PROGRAM_STATUS.md` —
"Effect-plan actuators: pack applies record validated plans
in session state; domain execution (delivery scheduling,
grants, layout, facial pose, quality) still lands per pack.
Panel dispatch translations beyond pipeline-cancel/script-run."

## What was written

9 new files, 3,594 lines before this doc, 21 Rust unit tests
+ 10 vitest tests (written, not run):

| File | Lines | Contents |
| --- | ---: | --- |
| `crates/rm-session/src/actuator_common.rs` | 1,140 | `PackState`, plan/commit/undo/replay, record integrity, command/op table |
| `crates/rm-session/src/actuator_agent.rs` | 240 | `create_task_plan`, `assign_skill` |
| `crates/rm-session/src/actuator_pipeline.rs` | 238 | `enqueue_job`, `cancel_job` (+ retry requeue) |
| `crates/rm-session/src/actuator_grants.rs` | 422 | security/plugin/script grants, plugin lifecycle, license decision |
| `crates/rm-session/src/actuator_production.rs` | 220 | `schedule_delivery`, `record_proof_claim` |
| `crates/rm-session/src/actuator_project.rs` | 407 | render `SetLook` edit, facial pose, layout, perf profile, web quality |
| `editor/src/panelDispatchTable.ts` | 207 | 13-row panel→session translation table + laws |
| `editor/src/panelDispatch.ts` | 476 | `translatePanelAction`, EN/Bangla status text |
| `editor/src/panelDispatch.test.ts` | 244 | table coverage + every translation/block |

## Actuator contract

Phase C handlers validate and return effect plans;
`cmd_cmdpack` records applied plans in `pack_records` and
nothing executes them. Actuators execute a recorded plan
against real state, per pack — all **16 mutating pack
commands** (the full `ACTUATOR_TABLE`, test-asserted against
`cmdpack_index::all_specs()` mutating rows):

| Command | Op | Real state executed against |
| --- | --- | --- |
| `agent_plan_apply` | `create_task_plan` | `PackState.task_plans` (DAG-validated adoption) |
| `agent_skill_apply` | `assign_skill` | task in exactly one adopted plan; ambiguity refuses |
| `pipeline_job_apply` | `enqueue_job` | `PackState.jobs` as `pack-job-<dedupe_key>`, `Queued` |
| `pipeline_job_cancel_apply` | `cancel_job` | known job only; lease/artifact obligations recorded |
| `perf_profile_apply` | `set_perf_profile` | session perf profile (tier re-derived, `measured:false`) |
| `security_grant_apply` | `grant_capability` | grant recorded `pending_server_config` (effect names integrator as applier) |
| `plugin_lifecycle_apply` | `plugin_lifecycle` | lifecycle state; stale `from_state` refuses |
| `plugin_grant_apply` | `grant_plugin_capabilities` | grants merged; revoked/uninstalled refuse |
| `trust_license_decision_apply` | `record_license_decision` | decision per asset; SPDX class re-derived |
| `proof_claim_apply` | `record_proof_claim` | claim only with required evidence kinds present |
| `production_delivery_apply` | `schedule_delivery` | delivery + materialized chunk plan, status `scheduled` |
| `script_pack_sandbox_apply` | `grant_script_capabilities` | grants per package; `write_capable` recomputed |
| `render_pack_settings_apply` | `set_render_pack_settings` | typed `Edit::SetLook` (per-scene `InScene` when multi-scene) |
| `rig_pack_facial_apply` | `set_facial_pose` | pose per character, validated against open project |
| `web_pack_quality_apply` | `set_web_quality` | quality per bundle id |
| `editor_pack_layout_apply` | `set_editor_layout` | layout visibility; hidden = complement, viewport pinned |

Laws:

- **Pure, two-phase.** `plan_actuation(state, record,
  project)` validates and computes `next_state` + typed
  `Edit`s without mutating; the integrator applies edits
  through the editor bridge first, then `commit_actuation`.
  A failed edit therefore never leaves session state claiming
  success. Undo mirrors it (`plan_undo` exposes inverse
  edits, `commit_undo` mutates after they apply). Every
  actuation captures inverse/undo data; the coverage test
  actuates all 16 commands from real handler records and
  undoes back to exactly `PackState::default()`.
- **All-or-nothing + re-validation.** Records are untrusted
  at actuation time (journal replay, tampering): command/op
  pairing, pack ownership, `plan_digest` integrity over the
  effects, strict per-op field sets, enum/range/catalog
  checks, and state preconditions all refuse with
  `actuation_blocked` (or `no_project_open`) and no mutation.
- **Idempotent replay, state-aware retry.** An already
  actuated `command:plan_digest` plans as a duplicate no-op.
  Pipeline enqueue/cancel are the exception: re-dispatching
  the identical enqueue after a cancel is the retry path and
  requeues the job; re-dispatching cancel after a requeue
  cancels again. Digest alone cannot tell replay from
  re-intent; job status can.
- **No fake execution.** Queued jobs, scheduled deliveries,
  pending-enforcement grants, and session facial poses are
  state for hosts (worker, encoder, server config, renderer)
  to consume. Nothing here claims I/O ran, a job executed, or
  a sandbox enforced a grant.
- **Unrepresentable refuses.** Render `agx`/`neutral` tone
  mappers have no `ToneMapping` variant in the project model;
  actuation blocks instead of substituting ACES. Facial pose
  is session state because the project model has channel
  definitions/presets but no authored pose field.

## Panel dispatch translations

`translatePanelAction(command, args, context)` is pure and
returns a pack command for `bridge.packCommand`, a script
run, or a blocked result (`code`, `reason`, `missing`,
`panelFix`) the UI shows verbatim. Table: 13 panel actions
(12 panels, pipeline cancel+retry) = **2 faithful + 3
context + 8 blocked**, coverage-tested against
`PANEL_REGISTRY`.

Newly faithful beyond Phase C's pipeline-cancel/script-run:

- **Pipeline retry** → `pipeline_job_apply` with the original
  job spec from integrator context (panel carries only
  jobId); actuator requeues the cancelled job.
- **Plugin enable/disable** → `plugin_lifecycle_apply` with
  the real `from_state` from context (panel's
  `enabled:boolean` cannot distinguish
  installed/disabled/quarantined/revoked); transition table
  re-checked, non-namespaced ids refuse.
- **Production social presets** (youtube/shorts/reels/
  tiktok/square) → `production_delivery_apply` with platform
  mapping + project duration/fps from context + explicit
  confirmation from context. Encode presets
  (final/archival/preview/...) block: an encode is not a
  delivery schedule.

Blocked with named panel fixes (never faked): agent macro
approval (≠ plan adoption), perf tier (≠ named profile),
telemetry opt-in and local-only retention (no session
command exists), proof gates (no claim form), render graph
and rig pose (counts are not content), web export (≠ set
quality). Translators never invent required arguments and
never synthesize confirm args from a click.

## Cells addressed (not closed)

- Actuators address the execution dimension behind the 16
  D04 pack apply commands counted in Phase C (their D07/D29
  mirrors share the same dispatch path): plan recording
  becomes state execution with undo. Per-domain closure still
  needs the consuming hosts (below) and CI evidence.
- Panel translations address D06 wiring honesty for the 12
  pack panels: 5 of 13 actions now dispatch faithfully
  (2 direct + 3 context), 8 block with a recorded reason and
  fix instead of a generic "not wired" status.

## Integrator wiring (remaining)

1. `lib.rs`: `pub mod actuator_agent; pub mod
   actuator_common; pub mod actuator_grants; pub mod
   actuator_pipeline; pub mod actuator_production; pub mod
   actuator_project;`
2. `Session`: add `pack_state: actuator_common::PackState`
   (reset on project open/create like `script_reload`).
3. `cmd_cmdpack`: on applied plan, `plan_actuation` →
   apply `plan.edits` via `editor.apply_batch` (skip when
   empty; project snapshot from `editor.state().project`,
   `None` when no project open) → `commit_actuation`; keep
   the `pack_records` push for audit, add `pack_state` to
   `state_json`, surface `plan.to_json()` outcomes/duplicate
   in the reply. Decide blocked-actuation reply semantics
   (error vs recorded-but-blocked) — actuators return
   structured errors and mutate nothing either way.
4. Undo surface: expose `plan_undo`/`commit_undo` (apply
   inverse edits first) wherever pack undo is offered;
   journal replay should use `replay_records` for
   edit-free records and the bridge path for render edits.
5. `App.tsx` `packDispatch`: replace the two hardcoded
   translations with `translatePanelAction` + context
   (pipeline job specs by id, plugin lifecycle states,
   project duration/fps, delivery confirmation UI);
   `describePanelTranslation` for the status line (EN/BN).
6. CI fix rounds (fmt/clippy/compile/tests, typecheck/
   vitest), then ledger promotion with the green run.

## Remaining after wiring

- Execution hosts consume `PackState`: pipeline worker
  leasing `Queued` jobs (honouring cancel obligations),
  delivery encoder executing chunk plans, server-config
  enforcement of security grants, plugin/script sandbox
  enforcement, renderer consumption of facial poses and
  perf/web-quality settings, editor consumption of layout.
- Project model: `ToneMapping` AgX/Neutral variants (then
  render actuation unblocks those mappers); authored facial
  pose field if poses should persist in the project file.
- Panel payloads for the 8 blocked actions (see table
  `panelFix` column) and the session commands several need
  (telemetry consent, retention, render-graph apply, web
  export host).
- Real-device verdicts remain the user's: Packs tab layout,
  Bangla status text on screen, screen reader.
