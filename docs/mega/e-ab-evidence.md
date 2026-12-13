# Phase E writer 1 — Per-workstream evidence, domains A+B (host bindings)

Branch `mega/e-ab` off main `0487a33` (ledger 1,581/10,000). Scope: the 40
workstreams A01–A20 (RM-2001–3000) and B01–B20 (RM-3001–4000), dimensions
D01 outcome/scope, D02 model/schema, D03 identity/references, D09 validation,
D10 error taxonomy, D26 documentation, D27 tutorial, D50 ownership/runbook
(`analysis/plan-3/00-dimensions.md` required proofs). New files only; nothing
wired into any `lib.rs` by this writer — the integrator declares
`evidence_ab_catalog` + `evidence_ab_validate` in `crates/rm-session/src/lib.rs`,
runs CI, and only then may the ledger promote cells. No local builds/tests
were run (workspace law: GitHub Actions is the judge).

## Counting honesty

- **Prior-counted**: dimensions already claimed in `docs/mega/agent-cells.md`
  (183) / `script-cells.md` (92) and counted in Phase B. Listed for completeness,
  **never re-claimed** here (validator enforces disjointness).
- **New claim**: only where this document + existing wired code/tests genuinely
  meet the dimension's required proof. D01/D26/D50 proof is the concrete text
  below (outcome/non-goals/user; reference+limitations; named owner role,
  support path, escalation, operational notes). D02/D03/D09/D10 claims require
  real types/validators/codes named per workstream. D27 requires a runnable
  tutorial against real registry commands / real builtins / real example files.
- **Missing**: stated plainly per workstream; no cell claimed. Generic deep-pack
  canonical evidence (Phase D audit, 0/4,085) is **not** used as proof here.
- **Newly claimed here: 165 cells** (explicit list in `docs/mega/e-ab-cells.md`),
  pending integrator wiring + CI green. 0 cells closed by this branch alone.

## Host bindings (what the validators tie to)

- Session/MCP/CLI commands: `COMMAND_REGISTRY` in `crates/rm-session/src/registry.rs`
  (257 commands; agent pack = `agent_intent_inspect`, `agent_plan_inspect`,
  `agent_plan_apply`, `agent_safety_inspect`, `agent_script_lint_inspect`,
  `agent_skill_apply`; script pack = `script_pack_builtins_inspect`,
  `script_pack_compile_inspect`, `script_pack_names_inspect`,
  `script_pack_sandbox_apply`). Every command named below must exist there.
- RMScript builtins: `rm_script::all_builtin_names()` = core `builtin_names()` +
  69 pack builtins (`builtin_pack_registry::PACK_BUILTINS`, workstream-tagged).
  Every builtin named below must exist there.
- Error codes: `ERROR_CODES` (`crates/rm-session/src/error_codes.rs`, mirrored in
  `docs/ERROR_CODES.md`), agent `code()` strings (`agent.*`), and the RMScript
  diagnostic catalog RMS001–RMS016 (`pack_types::diagnostic_catalog()`).
- Schema versions: `AGENT_*_SCHEMA_VERSION = 1` constants, `LANGUAGE_VERSION` /
  `STDLIB_VERSION` / `BYTECODE_VERSION`; skill identity via
  `agent_routing::builtin_catalog()` workstream tags.
- Support path (all workstreams): GitHub issues on
  `turjaun985123/rustmotion-studio`, no SLA promised
  (`docs/mega/product-support-runbook.md`); security via private disclosure
  (`SECURITY.md`), never a public issue; real-GPU/real-display verdicts escalate
  to the user (Vega 7 PC is the production renderer). Owner below is a named
  role + code path, not an invented person.

## A01 Agent skill routing and discovery (RM-2001–RM-2050)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: An agent given a production request deterministically selects a builtin-catalog skill, with blockers explained when capability is ungranted. Non-goals: No marketplace install, no learned ranking, no execution of the skill itself. Target user: Agent operators and MCP clients choosing a workflow.
- **D02 model/schema [prior-counted Phase B]** SkillDescriptor/SkillVersion/SkillPackageManifest in agent_routing.rs, AGENT_SKILL_SCHEMA_VERSION=1; validate_catalog rejects duplicate/invalid ids.
- **D03 identity/references [prior-counted Phase B]** Skill ids validated by validate_skill_id; SkillVersion::satisfies semver ranges; renaming an id breaks agent_skill_apply assignments and saved plans.
- **D09 validation/preflight [prior-counted Phase B]** route/discover fail closed on ungranted SkillCapability and explain blockers; tests routing_picks_best_and_explains, routing_blocks_ungranted_capability_but_shows_it.
- **D10 error taxonomy [prior-counted Phase B]** RoutingError codes in agent_routing.rs; host agent_skill_apply refuses unknown skill ids (unknown_command_and_skill_refused test).
- **D26 documentation [prior-counted Phase B]** docs/MCP.md (agent tools), docs/mega/agent-cells.md; limitation: catalog is builtin-only, no registry fetch. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Run MCP command_registry, then agent_plan_inspect for a film goal, then agent_skill_apply assigning a builtin skill id from builtin_catalog() to a plan task; unknown id must be refused.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: First check: command_registry lists agent_skill_apply; if assignment refused, compare id against builtin_catalog() ids, do not invent ids.
- Host bindings: commands: `command_registry`, `agent_plan_inspect`, `agent_skill_apply`; error codes: `unknown_tool`; schema refs: `agent_routing::SkillDescriptor`, `AGENT_SKILL_SCHEMA_VERSION`.

## A02 Natural-language production intent (RM-2051–RM-2100)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: A free-text request (English or Bangla) becomes a typed ProductionIntent with deliverable, duration, aspect, language, constraints, assumptions and open questions instead of silent guesses. Non-goals: No LLM call, no plan execution, no project mutation. Target user: Directors/agents turning a brief into explicit production goals.
- **D02 model/schema [prior-counted Phase B]** ProductionIntent/IntentConstraint/AspectRatio in agent_intent.rs, AGENT_INTENT_SCHEMA_VERSION=1, MAX_INTENT_CHARS bound.
- **D03 identity/references [missing — not claimed]** MISSING: intent has no stable id or reference graph; it is a transient parse result, so D03 is not claimed.
- **D09 validation/preflight [prior-counted Phase B]** parse_intent errors on contradictions (contradictions_are_errors), asks open questions for unknown deliverable, Bangla/mixed detection tested.
- **D10 error taxonomy [prior-counted Phase B]** IntentError variants in agent_intent.rs; host surfaces parse failure as structured session error, never a guessed intent.
- **D26 documentation [prior-counted Phase B]** docs/MCP.md agent_intent_inspect; limitation: keyword/rule parser, not semantic understanding. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call agent_intent_inspect with a 60s vertical Bangla short request; check deliverable/duration/aspect/language fields and that assumptions/open_questions are explicit.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: If parse looks wrong, shorten request and state duration/aspect/language explicitly; file issue with exact request text.
- Host bindings: commands: `agent_intent_inspect`; error codes: `invalid_argument`; schema refs: `agent_intent::ProductionIntent`, `AGENT_INTENT_SCHEMA_VERSION`.

## A03 Agent planning and decomposition (RM-2101–RM-2150)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: A film goal decomposes into an inspectable TaskPlan DAG (scene/rig/animation/render tasks) with topo order, parallel waves and critical path before anything executes. Non-goals: No scheduling on real workers, no cost billing, no auto-execution. Target user: Agents and humans reviewing a multi-step production plan.
- **D02 model/schema [prior-counted Phase B]** PlanTask/TaskPlan in agent_planning.rs, AGENT_PLAN_SCHEMA_VERSION=1, MAX_PLAN_TASKS bound; decompose_film template.
- **D03 identity/references [prior-counted Phase B]** Task ids unique (DuplicateTaskId), dependencies must exist (UnknownDependency), self-dependency and cycles rejected with path; id rename breaks checkpoint completed/pending lists (A11).
- **D09 validation/preflight [prior-counted Phase B]** TaskPlan::validate + execution_order/parallel_waves; tests validation_catches_problems, decompose_film_is_valid_and_ordered.
- **D10 error taxonomy [prior-counted Phase B]** PlanError::code() agent.empty_plan/agent.plan_too_large/agent.duplicate_task_id/agent.unknown_dependency/agent.self_dependency/agent.plan_cycle/agent.invalid_task_id.
- **D26 documentation [prior-counted Phase B]** docs/MCP.md agent_plan_inspect/apply; limitation: estimates are units, not measured minutes/cost. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call agent_plan_inspect on a film goal, inspect waves/critical path, then agent_plan_apply (dry-run first) to adopt it; over-budget plans refuse unless allow_over_budget.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Blocked apply: read budget report, raise budget or split goal; never force-apply an invalid DAG.
- Host bindings: commands: `agent_plan_inspect`, `agent_plan_apply`; error codes: `validation_failed`; schema refs: `agent_planning::TaskPlan`, `AGENT_PLAN_SCHEMA_VERSION`.

## A04 Typed command synthesis (RM-2151–RM-2200)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Agents produce ToolCall/EditOp values validated against ToolSpec (arg types, capability, path confinement) before dispatch, instead of brittle UI actions. Non-goals: No free-form shell, no unvalidated JSON passthrough, no new command invention. Target user: Agent/MCP tool authors.
- **D02 model/schema [prior-counted Phase B]** ToolSpec/ArgSpec/ToolCall/EditOp in agent_commands.rs, AGENT_COMMAND_SCHEMA_VERSION=1, MAX_TOOL_ARG_BYTES/MAX_BATCH_OPS bounds.
- **D03 identity/references [NEW CLAIM]** Tool identity is the registry name in COMMAND_REGISTRY (257 commands); validate_tool_call rejects unknown tools and suggests near names; renaming a registry command is a breaking MCP/CLI change.
- **D09 validation/preflight [prior-counted Phase B]** validate_tool_call + validate_edit_batch + path_is_confined; tests valid_call_dispatches, capability_and_path_confinement, edit_batch_validation.
- **D10 error taxonomy [prior-counted Phase B]** ToolCallIssue verdicts with suggestions; host codes unknown_tool/capability_denied/path_outside_workspace in ERROR_CODES with hints/retryability.
- **D26 documentation [prior-counted Phase B]** docs/MCP.md, docs/ERROR_CODES.md; limitation: edit-batch ops are the ALLOWED_EDIT_OPS subset, not every Edit. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call command_registry, pick edit_apply, send a deliberately mistyped arg via MCP and confirm a structured refusal with hint, then send the corrected typed call.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Refusal loop: read issue suggestion, fix arg type/path, do not retry unchanged (retryable=false).
- Host bindings: commands: `command_registry`, `edit_apply`, `edit_apply_batch`; error codes: `unknown_tool`, `capability_denied`, `path_outside_workspace`; schema refs: `agent_commands::ToolSpec`, `AGENT_COMMAND_SCHEMA_VERSION`.

## A05 RMScript generation and repair (RM-2201–RM-2250)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Agent-authored RMScript is linted against the known-builtin surface with did-you-mean diagnostics and a bounded repair-loop decision, never executed during lint. Non-goals: No auto-rewrite of user scripts, no execution in lint, no unbounded repair loop. Target user: Agents writing RMScript; humans reviewing generated scripts.
- **D02 model/schema [prior-counted Phase B]** ScriptDiagnostic/RepairDecision in agent_commands.rs (AGENT_COMMAND_SCHEMA_VERSION=1); KNOWN_BUILTINS surface.
- **D03 identity/references [NEW CLAIM]** Builtin identity is the all_builtin_names() name (core + 69 pack builtins); lint_rmscript flags unknown names with edit_distance suggestions; renaming a builtin breaks scripts and lint lists together.
- **D09 validation/preflight [prior-counted Phase B]** lint_rmscript + repair_decision; tests lint_finds_problems_and_suggests; host agent_script_lint_inspect never executes code.
- **D10 error taxonomy [prior-counted Phase B]** ScriptDiagnostic codes/messages; script_diagnostics returns stable codes with spans for the same source.
- **D26 documentation [prior-counted Phase B]** docs/RMSCRIPT.md, docs/RMSCRIPT_COOKBOOK.md; limitation: lint is surface-level, type errors surface at script_run/script_diagnostics. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call agent_script_lint_inspect on a script calling a misspelled builtin, apply the suggestion, re-lint clean, then script_diagnostics for span-precise check.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Repair loop stuck: stop after repair_decision says exhausted, hand source+diagnostics to human.
- Host bindings: commands: `agent_script_lint_inspect`, `script_diagnostics`, `script_run`; error codes: `script_error`, `parse_error`; schema refs: `agent_commands::ScriptDiagnostic`, `AGENT_COMMAND_SCHEMA_VERSION`.

## A06 Visual grounding and reference analysis (RM-2251–RM-2300)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Reference constraints (hue, coverage, luminance etc. with target+tolerance+source) are judged fail-closed against measured metrics so agents cannot claim a match they did not measure. Non-goals: No image measurement in this pack (callers supply metrics), no reference-image ingestion. Target user: Agents comparing renders to references; reviewers.
- **D02 model/schema [prior-counted Phase B]** ReferenceConstraint/ConstraintVerdict in agent_grounding.rs, AGENT_GROUNDING_SCHEMA_VERSION=1.
- **D03 identity/references [missing — not claimed]** MISSING: constraints carry source string only, no stable constraint id or reference-asset identity; D03 not claimed.
- **D09 validation/preflight [NEW CLAIM]** evaluate_constraints + constraint_score, hue wrap, non-finite fails closed; test constraints_judged_with_hue_wrap.
- **D10 error taxonomy [missing — not claimed]** MISSING: verdicts are within_tolerance booleans without stable error codes/hints; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/mega/agent-cells.md; limitation: measurement producer (preview/frame stats) is a separate host concern. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no session/MCP command exposes evaluate_constraints yet; preview_frame + frame_compare exist but do not judge ReferenceConstraint values. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: If verdict disputed, re-measure with preview_frame/frame_compare and record metrics; do not widen tolerance silently.
- Host bindings: commands: `preview_frame`, `frame_compare`; schema refs: `agent_grounding::ReferenceConstraint`, `AGENT_GROUNDING_SCHEMA_VERSION`.

## A07 Scene inspection and reasoning (RM-2301–RM-2350)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Agents query hierarchy, descendants, blast radius and material users from SceneNodeInfo uids before editing, so impact is known pre-mutation. Non-goals: No scene mutation, no render, no material editing. Target user: Agents/humans inspecting a project scene graph.
- **D02 model/schema [prior-counted Phase B]** SceneNodeInfo/SceneSummary in agent_grounding.rs, AGENT_GROUNDING_SCHEMA_VERSION=1.
- **D03 identity/references [prior-counted Phase B]** uid/parent_uid/depends_on references validated: DuplicateUid, UnknownParent, UnknownDependency, Cycle, UnknownUid (SceneReasoningError::code agent.*).
- **D09 validation/preflight [prior-counted Phase B]** summarize_scene/descendants/blast_radius/material_users; tests scene_summary_and_queries, scene_validation_errors.
- **D10 error taxonomy [prior-counted Phase B]** agent.duplicate_uid/agent.unknown_parent/agent.unknown_dependency/agent.scene_cycle/agent.unknown_uid; host world_* codes mirror in ERROR_CODES.
- **D26 documentation [prior-counted Phase B]** docs/WORLD_MODEL.md, docs/SCENE_AUTHORING.md; limitation: reasoning over supplied node list, live host is scene_nodes/node_query. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Open a project, call scene_nodes + scene_summary, pick a uid, call node_query/node_bounds for it, and confirm parent/dependency uids resolve before any edit.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Unknown uid: re-list scene_nodes after edits; uids from a stale listing must not be reused.
- Host bindings: commands: `scene_nodes`, `scene_summary`, `node_query`, `node_bounds`; error codes: `world_duplicate_uid`, `world_broken_reference`, `world_cycle`; schema refs: `agent_grounding::SceneNodeInfo`, `AGENT_GROUNDING_SCHEMA_VERSION`.

## A08 Rig and animation reasoning (RM-2351–RM-2400)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Agents inspect BoneInfo chains, joint limits, skin weights, pose validity and retarget coverage before rig edits, with IK reach checked analytically. Non-goals: No rig authoring, no skinning render, no motion capture. Target user: Agents/riggers validating a rig or retarget.
- **D02 model/schema [prior-counted Phase B]** BoneInfo/RigIssue/RetargetReport in agent_grounding.rs, AGENT_GROUNDING_SCHEMA_VERSION=1.
- **D03 identity/references [NEW CLAIM]** Bone identity by name+parent; inspect_rig codes agent.duplicate_bone/agent.unknown_bone_parent/agent.bone_self_parent; renaming a bone breaks pose/retarget maps.
- **D09 validation/preflight [prior-counted Phase B]** inspect_rig/ik_reachable/chain_reach/validate_weights/validate_pose/retarget_report; tests rig_inspection_and_reach, weights_and_pose_validation.
- **D10 error taxonomy [prior-counted Phase B]** RigIssue codes agent.empty_rig/agent.rig_no_root/agent.invalid_bone_length/agent.inverted_joint_limit/agent.invalid_weight/agent.joint_limit_exceeded.
- **D26 documentation [prior-counted Phase B]** docs/RIGGING.md; limitation: analytic reach, not solver-verified pose. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call rig_state + rig_validate on an open project, then rig_health via script builtin rig_health in a query script; fix any RigIssue code before rig_set.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Invalid weights/limits: correct in rig source, re-validate; do not clamp silently.
- Host bindings: commands: `rig_state`, `rig_validate`, `rig_inspect`; builtins: `rig_health`, `rig_state`; schema refs: `agent_grounding::BoneInfo`, `AGENT_GROUNDING_SCHEMA_VERSION`.

## A09 Preview critique and iteration (RM-2401–RM-2450)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: PreviewMetrics are scored against CritiqueThresholds into a CritiqueReport with issues and an iteration accept/stuck/exhausted decision, so agents iterate on evidence not vibes. Non-goals: No pixel measurement producer, no automatic scene fixing. Target user: Agents iterating on previews; human reviewers.
- **D02 model/schema [prior-counted Phase B]** PreviewMetrics/CritiqueThresholds/CritiqueReport in agent_critique.rs, AGENT_CRITIQUE_SCHEMA_VERSION=1, report carries schema_version.
- **D03 identity/references [missing — not claimed]** MISSING: metrics/report have no stable preview id binding them to a frame hash; D03 not claimed.
- **D09 validation/preflight [prior-counted Phase B]** critique_preview fail-closed on non-finite metrics; iteration_decision; tests dark_tiny_unreadable_blocked, non_finite_metrics_fail_closed.
- **D10 error taxonomy [missing — not claimed]** MISSING: CritiqueIssue code strings exist but no catalog with hints/retryability/ownership; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/RENDERING.md; limitation: thresholds are defaults, final look is human verdict on real display. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call preview_frame, then frame_compare against the previous preview, and use visual_validate; only iterate when metrics move, stop when comparison is unchanged.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Stuck loop: iteration_decision exhausted means escalate to human with both previews, do not keep rendering.
- Host bindings: commands: `preview_frame`, `frame_compare`, `visual_validate`; builtins: `visual_validate`; schema refs: `agent_critique::PreviewMetrics`, `AGENT_CRITIQUE_SCHEMA_VERSION`.

## A10 Multi-agent coordination (RM-2451–RM-2500)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Multiple agents share presence, a bounded activity feed, work leases and duplicate-claim detection so they do not overwrite each other's work. Non-goals: No distributed consensus, no cross-machine locking, no chat. Target user: Multi-agent production runs in one session.
- **D02 model/schema [prior-counted Phase B]** AgentPresence/ActivityFeed/WorkLease/LeaseTable in agent_coordination.rs, AGENT_COORDINATION_SCHEMA_VERSION=1, MAX_ACTIVITY_ENTRIES bound.
- **D03 identity/references [NEW CLAIM]** agent_id + resource_id identity; LeaseTable::acquire/release/holder/reclaim_expired; a lease holder id must match to release.
- **D09 validation/preflight [NEW CLAIM]** duplicate_claims detection, presence staleness, bounded feed eviction counted; tests leases_prevent_duplicate_work, duplicate_claims_detected.
- **D10 error taxonomy [NEW CLAIM]** LeaseError::code agent.lease_held_by_other/agent.lease_not_holder/agent.lease_invalid_duration with holder named; retry after expiry/reclaim.
- **D26 documentation [prior-counted Phase B]** docs/COLLABORATION.md; limitation: in-process model, host presence surface is viewport_agent_presence. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call viewport_agent_presence during a session to see live agents/activity, then check job_events for monotonic sequence before claiming new work.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Lease held: wait for expiry or ask holder; never steal a live lease.
- Host bindings: commands: `viewport_agent_presence`, `job_events`; error codes: `conflict`; schema refs: `agent_coordination::WorkLease`, `AGENT_COORDINATION_SCHEMA_VERSION`.

## A11 Agent memory and session continuity (RM-2501–RM-2550)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Long productions checkpoint goal, completed/pending task ids, decisions and state hash, and select context within a token budget with pinned items never silently dropped. Non-goals: No unbounded prompt growth, no vector memory, no cross-project recall. Target user: Agents resuming long productions.
- **D02 model/schema [prior-counted Phase B]** AgentCheckpoint/ContextItem/ContextSelection in agent_coordination.rs, AGENT_COORDINATION_SCHEMA_VERSION=1, MAX_CONTEXT_ITEMS bound.
- **D03 identity/references [NEW CLAIM]** completed/pending task ids reference A03 PlanTask ids; validate_checkpoint rejects overlap and state-hash mismatch.
- **D09 validation/preflight [prior-counted Phase B]** select_context pinned-overflow reported not dropped; validate_checkpoint; tests context_budget_keeps_pinned_and_best_density, pinned_overflow_is_reported_not_dropped.
- **D10 error taxonomy [prior-counted Phase B]** CheckpointError::code agent.checkpoint_schema_mismatch/agent.checkpoint_state_mismatch/agent.checkpoint_overlapping_tasks/agent.checkpoint_empty_goal.
- **D26 documentation [prior-counted Phase B]** docs/mega/agent-cells.md; limitation: no session command persists checkpoints yet (model + journal are separate). This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no MCP/session command writes or resumes an AgentCheckpoint; journal recovery exists but is not this checkpoint surface. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Resume mismatch: trust project_state_hash over memory, re-plan from current project_state.
- Host bindings: commands: `project_state`; error codes: `journal_corrupt`; schema refs: `agent_coordination::AgentCheckpoint`, `AGENT_COORDINATION_SCHEMA_VERSION`.

## A12 Human approval and intervention (RM-2551–RM-2600)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Risky agent actions go through an autonomy/risk policy matrix into ApprovalRequest lifecycle (approve/reject/take-over/expire) and DiffProposal base-hash checks before applying. Non-goals: No silent destructive action, no approval bypass for untrusted content. Target user: Humans supervising agents; agents requesting approval.
- **D02 model/schema [prior-counted Phase B]** ActionRequest/ApprovalRequest/DiffProposal in agent_approval.rs, AGENT_APPROVAL_SCHEMA_VERSION=1.
- **D03 identity/references [NEW CLAIM]** ApprovalRequest.id/agent_id and DiffProposal.id/base_state_hash/entry target_uid; check_base rejects stale-base proposals.
- **D09 validation/preflight [prior-counted Phase B]** decide policy matrix, budget/untrusted force approval; tests policy_matrix, budget_and_untrusted_force_approval, approval_lifecycle.
- **D10 error taxonomy [prior-counted Phase B]** ApprovalError::code agent.approval_not_pending/agent.approval_expired; host approval_required in ERROR_CODES.
- **D26 documentation [prior-counted Phase B]** docs/COLLABORATION.md, docs/MCP.md; limitation: approval UI is editor/host surface, model is policy+lifecycle. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call approvals_list, then approval_set on a pending item, and project_diff to inspect what would change before approving.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Expired approval: re-request with fresh diff; never approve a stale base hash.
- Host bindings: commands: `approvals_list`, `approval_set`, `project_diff`; error codes: `approval_required`; schema refs: `agent_approval::ApprovalRequest`, `AGENT_APPROVAL_SCHEMA_VERSION`.

## A13 Agent safety and prompt-injection defense (RM-2601–RM-2650)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Untrusted project/tool content is scanned for injection and secret shapes, redacted, and hash-chained into provenance before it can influence agent behavior. Non-goals: Pattern scan is a floor not a proof; no exfiltration channel, no secret storage. Target user: Agents ingesting project files, comments, tool output.
- **D02 model/schema [prior-counted Phase B]** SafetyScan/SafetyFinding/ProvenanceLog in agent_safety.rs, AGENT_SAFETY_SCHEMA_VERSION=1, MAX_SCAN_CHARS bound.
- **D03 identity/references [NEW CLAIM]** ProvenanceEntry sequence + fnv1a64 hash chain; verify detects tamper; entry identity is position+hash, renaming/reordering breaks verification.
- **D09 validation/preflight [prior-counted Phase B]** scan_untrusted safe_as_data verdict, redact_secrets, recovery_action; tests injection_detected, benign_content_passes, provenance_chain_verifies_and_detects_tamper.
- **D10 error taxonomy [prior-counted Phase B]** SafetyFinding severities; host capability_denied/path_outside_workspace remain the enforcement codes.
- **D26 documentation [prior-counted Phase B]** docs/mega/security-cells.md, SECURITY.md; limitation: real boundary is capability+approval, scan only flags. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call agent_safety_inspect on untrusted text containing an instruction to ignore rules; confirm safe_as_data=false and treat it as data only.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Suspected injection: quarantine content, do not follow it, escalate with scan findings.
- Host bindings: commands: `agent_safety_inspect`; error codes: `capability_denied`; schema refs: `agent_safety::SafetyScan`, `AGENT_SAFETY_SCHEMA_VERSION`.

## A14 Agent evaluation and benchmarks (RM-2651–RM-2700)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: EvalResult cases aggregate into EvalSummary/EvalComparison with pass rate, mean score and newly failing/passing case ids so agent quality is measured, not demoed. Non-goals: No public benchmark suite or leaderboard yet, no model training. Target user: Maintainers evaluating agent changes.
- **D02 model/schema [prior-counted Phase B]** EvalResult/EvalSummary/EvalComparison in agent_eval.rs, AGENT_EVAL_SCHEMA_VERSION=1, summary carries schema_version.
- **D03 identity/references [NEW CLAIM]** case_id identity; compare_eval newly_failing/newly_passing reference case ids across runs; renaming a case breaks regression comparison.
- **D09 validation/preflight [NEW CLAIM]** summarize_eval/compare_eval, non-finite scores drag mean (fail-closed); tests eval_summary_and_comparison, eval_non_finite_scores_drag_mean.
- **D10 error taxonomy [missing — not claimed]** MISSING: no stable eval error codes; regression is a boolean/delta, D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/mega/agent-cells.md; limitation: aggregation model only, benchmark corpus/host runner not built. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no command runs an eval suite or emits EvalSummary; proof_claim_inspect is not an eval runner. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Regression: bisect by newly_failing case ids, do not average away a failing case.
- Host bindings: commands: `proof_claim_inspect`; schema refs: `agent_eval::EvalResult`, `AGENT_EVAL_SCHEMA_VERSION`.

## A15 Agent tool observability (RM-2701–RM-2750)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: Every tool call is a ToolSpan (span/parent/agent/task/tool/ticks/status) summarized into TraceSummary with malformed spans named, so runs are debuggable. Non-goals: No distributed tracing backend, no telemetry upload. Target user: Operators debugging agent runs.
- **D02 model/schema [prior-counted Phase B]** ToolSpan/TraceSummary in agent_eval.rs, AGENT_EVAL_SCHEMA_VERSION=1.
- **D03 identity/references [NEW CLAIM]** span_id/parent_span_id/agent_id/task_id identity; summarize_trace flags malformed_span_ids (bad parent/tick order).
- **D09 validation/preflight [NEW CLAIM]** summarize_trace error rate, slowest tools, malformed detection; test trace_summary_flags_malformed.
- **D10 error taxonomy [missing — not claimed]** MISSING: malformed spans are ids in a summary, no stable code/hint catalog; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/MCP.md job_events/audit; limitation: span model, host audit log is the live trace today. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call job_events during a render/export job and command_registry to map tool names; check sequence monotonicity and error spans.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Missing events: check audit log writability (audit_log_unwritable) before blaming the agent.
- Host bindings: commands: `job_events`, `job_status`, `command_registry`; error codes: `audit_log_unwritable`; schema refs: `agent_eval::ToolSpan`, `AGENT_EVAL_SCHEMA_VERSION`.

## A16 Autonomous QA and regression triage (RM-2751–RM-2800)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: QaObservation metric deltas classify into TriageVerdict with owner hint and proposed action, gated by QaGateSummary, so regressions get routed not just reported. Non-goals: No auto-fix, no visual diffing producer, no CI mutation. Target user: Agents/maintainers triaging regressions.
- **D02 model/schema [prior-counted Phase B]** QaObservation/TriageVerdict/QaGateSummary in agent_critique.rs, AGENT_CRITIQUE_SCHEMA_VERSION=1.
- **D03 identity/references [missing — not claimed]** MISSING: observations keyed by metric string only, no stable observation/run id; D03 not claimed.
- **D09 validation/preflight [prior-counted Phase B]** triage_observations + qa_gate, non-finite current is regression; tests triage_classifies_and_gates, triage_non_finite_is_regression.
- **D10 error taxonomy [missing — not claimed]** MISSING: owner_hint/proposed_action are text, no stable triage codes; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/TROUBLESHOOTING.md; limitation: classification model, metric producers are CI/host checks. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call project_validate + visual_validate on a project, feed any failing metric as an observation, and confirm the gate blocks until it clears.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Gate red: fix worst_metric first, re-run validation; do not waive by editing thresholds.
- Host bindings: commands: `project_validate`, `visual_validate`; builtins: `validate`, `visual_validate`; schema refs: `agent_critique::QaObservation`, `AGENT_CRITIQUE_SCHEMA_VERSION`.

## A17 Agent-driven asset research and licensing (RM-2801–RM-2850)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: AssetCandidate license/source/checksum are judged fail-closed against DistributionPolicy so discovered assets respect license and provenance before import. Non-goals: No asset downloading, no legal advice, unknown licenses never allowed. Target user: Agents researching assets; producers clearing rights.
- **D02 model/schema [prior-counted Phase B]** AssetCandidate/LicenseVerdict/DistributionPolicy in agent_eval.rs, AGENT_EVAL_SCHEMA_VERSION=1.
- **D03 identity/references [NEW CLAIM]** asset_id + checksum_sha256 identity; verdict references asset_id; replacing bytes without checksum change is detectable.
- **D09 validation/preflight [prior-counted Phase B]** judge_asset fail-closed unknown license, attribution required flag; test license_policy.
- **D10 error taxonomy [missing — not claimed]** MISSING: reasons are text strings without stable codes; host asset_error covers load failure only. D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/ASSETS.md; limitation: small explicit license table, not a legal database. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call asset_list + asset_credits + asset_preflight on a project; any asset without license/credit must block distribution until cleared.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Unknown license: stop, obtain license proof or replace asset; never assume permissive.
- Host bindings: commands: `asset_list`, `asset_credits`, `asset_preflight`; error codes: `asset_error`; schema refs: `agent_eval::AssetCandidate`, `AGENT_EVAL_SCHEMA_VERSION`.

## A18 Agent-driven production scheduling (RM-2851–RM-2900)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: A TaskPlan is budget-reported and capped-scheduled (schedule_within_budget drops honestly) with critical path, so compute/review/delivery stages fit a stated budget. Non-goals: No real worker dispatch, no billing, estimates are units not money. Target user: Agents/producers planning compute within budget.
- **D02 model/schema [prior-counted Phase B]** BudgetReport/CappedSchedule over agent_planning TaskPlan, AGENT_PLAN_SCHEMA_VERSION=1.
- **D03 identity/references [NEW CLAIM]** Task ids from A03 plan; capped schedule references kept/dropped task ids, dropped work is named not hidden.
- **D09 validation/preflight [prior-counted Phase B]** budget_report + schedule_within_budget; tests budget_cap_drops_honestly, critical_path_and_totals.
- **D10 error taxonomy [missing — not claimed]** MISSING: over-budget is a report/refusal at apply, no dedicated stable scheduling code; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/WORKERS.md; limitation: planning model, execution hosts are Phase D transport/worker. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call agent_plan_inspect with a small budget, confirm dropped tasks are listed, then agent_plan_apply without allow_over_budget and confirm refusal.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Over budget: cut scope or raise budget explicitly; dropped tasks must be re-planned, not forgotten.
- Host bindings: commands: `agent_plan_inspect`, `agent_plan_apply`; error codes: `validation_failed`; schema refs: `agent_planning::BudgetReport`, `AGENT_PLAN_SCHEMA_VERSION`.

## A19 Agent handoff and documentation (RM-2901–RM-2950)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: HandoffState (goal/done/in-progress/next/decisions/blockers/artifacts/verification) renders to a resumable handoff and scores completeness with missing sections named. Non-goals: No auto-generated prose beyond the structured state, no chat summarization. Target user: Agents/humans resuming another agent's work.
- **D02 model/schema [prior-counted Phase B]** HandoffState/HandoffScore in agent_eval.rs, AGENT_EVAL_SCHEMA_VERSION=1.
- **D03 identity/references [missing — not claimed]** MISSING: handoff has no id or artifact reference validation (artifacts are strings); D03 not claimed.
- **D09 validation/preflight [NEW CLAIM]** score_handoff rubric + render_handoff; test handoff_render_and_score.
- **D10 error taxonomy [missing — not claimed]** MISSING: missing sections are names in HandoffScore, no stable codes; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/mega/agent-cells.md; limitation: rubric checks presence, not truth of contents. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no session/MCP command renders or scores a handoff yet. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Non-resumable handoff: fill missing sections from project_state/job_status before handing over.
- Host bindings: commands: `project_state`, `job_status`; schema refs: `agent_eval::HandoffState`, `AGENT_EVAL_SCHEMA_VERSION`.

## A20 Agent marketplace and skill packaging (RM-2951–RM-3000)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: SkillPackageManifest validates id/version/license/checksum shape so reusable skills can be versioned and evaluated before any registry exists. Non-goals: No registry, no signature verification, no paid marketplace, no install execution. Target user: Skill authors and agent operators.
- **D02 model/schema [prior-counted Phase B]** SkillPackageManifest/SkillVersion in agent_routing.rs, AGENT_SKILL_SCHEMA_VERSION=1, ALLOWED_SKILL_LICENSES.
- **D03 identity/references [prior-counted Phase B]** Skill id rules + semver satisfies; manifest checksum format validated; id/version change is a new package identity.
- **D09 validation/preflight [prior-counted Phase B]** validate_package + validate_catalog; tests version_parse_and_satisfies, skill_id_rules.
- **D10 error taxonomy [prior-counted Phase B]** RoutingError/package validation messages; unknown skill assignment refused at host.
- **D26 documentation [prior-counted Phase B]** docs/PLUGINS.md; limitation: manifest shape only, signing/registry are external-service blocked. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call templates_list to see packaged starting points, then agent_skill_apply with a builtin skill id; a fabricated id must be refused, proving no unregistered install path.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-session agent-pack owner (`crates/rm-session/src/agent_*.rs`, `cmdpack_agent.rs`, `actuator_agent.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Bad manifest: fix id/license/checksum shape; do not bypass by renaming to a builtin id.
- Host bindings: commands: `templates_list`, `agent_skill_apply`; error codes: `unknown_tool`; schema refs: `agent_routing::SkillPackageManifest`, `AGENT_SKILL_SCHEMA_VERSION`.

## B01 Language grammar (RM-3001–RM-3050)

- **D01 outcome/scope [prior-counted Phase B]** Outcome: RMScript grammar is inventoried as teachable productions with operator precedence and identifier/keyword rules matching the lexer/parser surface. Non-goals: No new syntax in this evidence pass, no annotation grammar yet. Target user: Script authors and language maintainers.
- **D02 model/schema [prior-counted Phase B]** Production/grammar_productions/operator_precedence/KEYWORDS in pack_types.rs; LANGUAGE_VERSION=1.0 in rm-script lib.rs.
- **D03 identity/references [NEW CLAIM]** is_valid_identifier (Bangla alphabetic allowed, keywords rejected); pack builtins is_keyword/is_valid_identifier expose the rule; renaming a keyword is a language break.
- **D09 validation/preflight [NEW CLAIM]** grammar inventory uniqueness + precedence tests; script_pack_names_inspect checks candidate identifiers live.
- **D10 error taxonomy [prior-counted Phase B]** Diagnostic catalog RMS001-RMS016 in pack_types.rs with severity/hint/retryable; script_diagnostics spans.
- **D26 documentation [prior-counted Phase B]** docs/RMSCRIPT.md; limitation: inventory must stay in sync with parser.rs productions. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call script_pack_names_inspect with a Bangla identifier and a keyword; first passes, second is rejected; then script_diagnostics on a snippet using the valid name.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Identifier rejected: check keyword list and Unicode start rule; do not rename user Bangla identifiers to ASCII as a workaround.
- Host bindings: commands: `script_pack_names_inspect`, `script_diagnostics`; builtins: `is_keyword`, `is_valid_identifier`; error codes: `parse_error`; schema refs: `pack_types::Production`, `LANGUAGE_VERSION`.

## B02 Type system (RM-3051–RM-3100)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Units, handles, records, optionals and interfaces (Type/Unit/HandleKind) prevent invalid scenes via assignability, join, unit algebra and narrowing rules. Non-goals: Checker not yet wired into parser/VM execution; no annotation syntax claimed. Target user: Script authors; tooling authors.
- **D02 model/schema [prior-counted Phase B]** Type/Unit/Handle/InterfaceRegistry in pack_types.rs; diagnostic_info/diagnostic_catalog pack builtins.
- **D03 identity/references [prior-counted Phase B]** HandleKind identity for scene/rig/asset handles; Type::parse/display round-trip; interface names in InterfaceRegistry.
- **D09 validation/preflight [prior-counted Phase B]** is_assignable/binary_result/join/narrow_after_not_null/narrow_by_type_name; tests assignability_rules, unit_conversions_are_exact_where_defined.
- **D10 error taxonomy [prior-counted Phase B]** RMS001-RMS016 catalog with hints; unknown type syntax returns None for caller to report a D10 code.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: model checker, runtime values remain dynamically checked in interp/vm. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call script_pack_builtins_inspect to see typed builtin signatures, then script_diagnostics on a script mixing seconds/frames to see span diagnostics.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Type diagnostic: read RMS code hint, fix unit/handle mismatch at source; runtime dynamic check is not a substitute.
- Host bindings: commands: `script_pack_builtins_inspect`, `script_diagnostics`; builtins: `diagnostic_catalog`, `diagnostic_info`; error codes: `script_error`; schema refs: `pack_types::Type`, `pack_types::Unit`.

## B03 Standard library (RM-3101–RM-3150)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Math/vec3/easing/seeded RNG/noise/Unicode strings/collections/time/color helpers are deterministic pure functions exposed as pack builtins. Non-goals: No I/O, no ambient randomness, no wall clock in stdlib. Target user: All RMScript authors.
- **D02 model/schema [prior-counted Phase B]** pack_stdlib.rs (Vec3/Easing/Rng/Color/stdlib_modules), STDLIB_VERSION=1.0; 49 B03 pack builtins registered.
- **D03 identity/references [NEW CLAIM]** Builtin/module identity via stdlib_modules inventory and all_builtin_names(); renaming a builtin breaks scripts, lint and docs together.
- **D09 validation/preflight [NEW CLAIM]** Easing endpoints/monotonic, RNG deterministic bounded, Unicode-safe strings tests; validate_catalog rejects duplicate/colliding builtin names.
- **D10 error taxonomy [missing — not claimed]** MISSING: stdlib helpers return Option/null on domain errors (e.g. inverse_lerp a==b) without stable codes; D10 not claimed.
- **D26 documentation [prior-counted Phase B]** docs/RMSCRIPT.md, docs/RMSCRIPT_COOKBOOK.md; limitation: pure slice, host-query builtins are core builtins.rs. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Write a .rms using remap/smootherstep/vec3_add with assert, run rustmotion script check, then script_run dry-run via MCP and confirm deterministic output.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Wrong stdlib result: reproduce with assert in scratch .rms, check null domain cases (zero denominator) before filing.
- Host bindings: commands: `script_run`, `script_pack_builtins_inspect`; builtins: `remap`, `smootherstep`, `vec3_add`, `assert`; schema refs: `pack_stdlib::stdlib_modules`, `STDLIB_VERSION`.

## B04 Scene API (RM-3151–RM-3200)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scripts build/mutate scenes through validated typed edit records with stable ids (SceneBuilder/EditRecord) and core scene builtins applied atomically as one undo step. Non-goals: No direct project-file writes, no unvalidated mutation. Target user: Script authors building scenes.
- **D02 model/schema [NEW CLAIM]** SceneBuilder/EditRecord/NodeKind in pack_scene.rs over project format v4 (docs/PROJECT_FORMAT.md); digest() over edits.
- **D03 identity/references [prior-counted Phase B]** validate_id + duplicate/dangling checks in SceneBuilder; core add_object/add_scene ids; pack builtin validate_id.
- **D09 validation/preflight [prior-counted Phase B]** scene_builder_catches_duplicates_and_dangling, id_validation tests; host project_validate structural+asset diagnostics.
- **D10 error taxonomy [NEW CLAIM]** Host codes validation_failed/world_duplicate_uid/world_broken_reference/not_found in ERROR_CODES with hints/retryability.
- **D26 documentation [NEW CLAIM]** docs/SCENE_AUTHORING.md, docs/RMSCRIPT_COOKBOOK.md; limitation: pack EditRecord JSON must be serialized by host to real Edit. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Run examples/scripts/fox-story.rms against a scaffold project (header in file), then scene_summary/project_validate to confirm 3 scenes and no diagnostics.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Scene build fails: run project_validate, fix duplicate/dangling id named in diagnostic, re-run script dry-run before save.
- Host bindings: commands: `script_run`, `scene_summary`, `project_validate`; builtins: `add_scene`, `add_object`, `validate_id`, `set_camera`; error codes: `validation_failed`, `world_duplicate_uid`, `world_broken_reference`; schema refs: `pack_scene::SceneBuilder`, `pack_scene::EditRecord`.

## B05 Animation API (RM-3201–RM-3250)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Curves, clips, event tracks and state machines are scriptable deterministically (Curve/ClipSpec/EventTrack/StateMachine) with core anim builtins. Non-goals: No renderer binding claim beyond existing animation surfaces. Target user: Animators scripting motion.
- **D02 model/schema [prior-counted Phase B]** Curve/Keyframe/ClipSpec/AnimEvent/StateMachine in pack_scene.rs; pack builtins curve_sample/state_machine_tick.
- **D03 identity/references [NEW CLAIM]** Clip/state/event identity by name+frame; StateMachine unreachable_states names dead states; renaming a state breaks transitions.
- **D09 validation/preflight [NEW CLAIM]** Curve sampling/retime, clip/event ordering, state machine tick determinism tests; animation_state host query.
- **D10 error taxonomy [missing — not claimed]** MISSING: invalid curve/state inputs return values/empty, no stable animation script codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/ANIMATION.md; limitation: pack model binds to rm-animation via host anim_* builtins, not directly. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** In a .rms call curve_sample and state_machine_tick with assert on expected values, script check, then animation_state on an open project.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Animation mismatch: compare curve_sample/state_machine_tick asserts against animation_state frames; check event frame ordering.
- Host bindings: commands: `animation_state`, `script_run`; builtins: `curve_sample`, `state_machine_tick`, `anim_track`, `state_machine`; schema refs: `pack_scene::Curve`, `pack_scene::StateMachine`.

## B06 Rigging API (RM-3251–RM-3300)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Bones, poses, limits, skin weights and two-bone IK are safely scriptable (RigBuilder/Pose/two_bone_ik/validate_skin_weights). Non-goals: No auto-rig quality claim, no solver beyond analytic IK in pack. Target user: Riggers scripting rigs/poses.
- **D02 model/schema [prior-counted Phase B]** RigBuilder/BoneSpec/Pose in pack_scene.rs; pack builtins two_bone_ik/skin_weight_problems.
- **D03 identity/references [NEW CLAIM]** Bone name+parent chain identity (chain_to/total_chain_length); duplicate/dangling bones rejected by builder/pose validate.
- **D09 validation/preflight [prior-counted Phase B]** Pose::validate, validate_skin_weights, IK reach tests; host rig_validate.
- **D10 error taxonomy [missing — not claimed]** MISSING: validation returns problem strings, no stable rig-script code catalog; D10 not claimed (agent RigIssue codes are A08).
- **D26 documentation [NEW CLAIM]** docs/RIGGING.md; limitation: real rig engine binding via rig_* commands/builtins. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call two_bone_ik + skin_weight_problems in a checked .rms with asserts, then rig_validate on an open project before rig_set.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Rig validation fails: fix bone parent/limit/weight named in problem list; re-validate before rig_set.
- Host bindings: commands: `rig_validate`, `rig_set`; builtins: `two_bone_ik`, `skin_weight_problems`, `set_rig`; schema refs: `pack_scene::RigBuilder`, `pack_scene::Pose`.

## B07 Asset API (RM-3301–RM-3350)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scripts reference and preflight assets through AssetRef/asset_preflight and core asset builtins, with hashed inventory identity in the project. Non-goals: No network fetch in scripts, no unlicensed asset use. Target user: Script authors using models/images/audio.
- **D02 model/schema [NEW CLAIM]** AssetRef/AssetKind in pack_scene.rs over hashed asset inventory (docs/ASSETS.md, docs/PROJECT_FORMAT.md).
- **D03 identity/references [prior-counted Phase B]** Asset id + canonical path + SHA-256 inventory; AssetKind::from_extension; relink/replace preserve id.
- **D09 validation/preflight [prior-counted Phase B]** asset_preflight problems, host asset_preflight/asset_deps/asset_credits checks before render.
- **D10 error taxonomy [NEW CLAIM]** Host asset_error in ERROR_CODES (retryable) + preflight problem list naming missing/mismatched assets.
- **D26 documentation [NEW CLAIM]** docs/ASSETS.md; limitation: load/package execution is host asset_* commands, script side is reference+preflight. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call asset_list, asset_preflight and asset_credits on a project; in .rms call asset_kind_for/asset_preflight builtins with asserts.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Asset preflight fails: relink/replace by asset id, verify SHA-256 inventory, clear credits before distribution.
- Host bindings: commands: `asset_list`, `asset_preflight`, `asset_credits`; builtins: `asset_kind_for`, `asset_preflight`, `asset_report`; error codes: `asset_error`; schema refs: `pack_scene::AssetRef`, `pack_scene::AssetKind`.

## B08 UI and editor API (RM-3351–RM-3400)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scripts extend the editor only through a capability-scoped ExtensionManifest (commands, EditorCapability gates, approval for risky caps). Non-goals: No arbitrary editor DOM/code execution, no panel wiring claimed here. Target user: Editor extension authors.
- **D02 model/schema [NEW CLAIM]** ExtensionManifest/ExtensionCommand/EditorCapability in pack_reactive.rs; validate/effective/can_run.
- **D03 identity/references [NEW CLAIM]** Extension/command identity by manifest id+command name; EditorCapability::from_name rejects unknown capabilities.
- **D09 validation/preflight [NEW CLAIM]** ExtensionManifest::validate + can_run gates; test extension_manifest_and_gates.
- **D10 error taxonomy [missing — not claimed]** MISSING: validate returns problem strings, no stable extension error codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/EDITOR.md, docs/PLUGINS.md; limitation: contract model, editor panel/command wiring is Phase C/E surface work. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no editor surface installs an ExtensionManifest yet; plugins_list/plugin_run are the plugin host, not this script extension API. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Extension blocked: check effective capabilities vs granted; never grant approval-requiring caps silently.
- Host bindings: commands: `plugins_list`; error codes: `capability_denied`; schema refs: `pack_reactive::ExtensionManifest`.

## B09 Reactive state (RM-3401–RM-3450)

- **D01 outcome/scope [NEW CLAIM]** Outcome: ReactiveGraph derived cells propagate deterministically with cycle rejection, dependents query and snapshot diff, no hidden loops. Non-goals: No binding to live scene/editor state claimed yet. Target user: Script/editor state authors.
- **D02 model/schema [prior-counted Phase B]** ReactiveGraph/DerivedOp in pack_reactive.rs; version()/snapshot()/snapshot_diff.
- **D03 identity/references [NEW CLAIM]** Cell identity by name; define_derived rejects cycles and unknown dependencies by name.
- **D09 validation/preflight [NEW CLAIM]** reactive_graph_evaluates_and_rejects_cycles, snapshot_diff_reports_changes tests.
- **D10 error taxonomy [missing — not claimed]** MISSING: cycle/unknown errors are strings, no stable reactive codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: graph model, host propagation in session is future wiring. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [missing — not claimed]** MISSING runnable tutorial: no builtin/command exposes ReactiveGraph cells to a script user yet. D27 not claimed.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Cycle reported: break the named dependency loop; do not add iteration caps as a fix.
- Host bindings: commands: `script_run`; schema refs: `pack_reactive::ReactiveGraph`.

## B10 Event system (RM-3451–RM-3500)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Input/timeline/script/production events queue with stable total order (tick, priority, sequence), subscriptions with wildcards, and golden trace rendering. Non-goals: No live input device binding claimed. Target user: Script authors handling events.
- **D02 model/schema [prior-counted Phase B]** Event/EventKind/EventQueue/Subscriptions/trace_events in pack_reactive.rs.
- **D03 identity/references [NEW CLAIM]** Event identity by owner+kind+sequence; Subscriptions handlers_for wildcard matching; unsubscribe by owner.
- **D09 validation/preflight [NEW CLAIM]** event_order_is_total_and_stable, subscriptions_wildcard_and_idempotent tests; drain_until/pending/purge_owner bounds.
- **D10 error taxonomy [missing — not claimed]** MISSING: no stable event error codes; ordering violations are test failures, not runtime codes. D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: queue model, emitters (input/timeline) are host surfaces. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Use anim_event/state_machine builtins in a checked .rms to emit timeline events, then animation_state to confirm ordering by frame.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Event order disputed: capture trace by frame, check priority/sequence; do not add sleeps to reorder.
- Host bindings: commands: `animation_state`, `script_run`; builtins: `anim_event`, `state_machine`; schema refs: `pack_reactive::EventQueue`, `pack_reactive::Subscriptions`.

## B11 Deterministic scheduler (RM-3501–RM-3550)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scheduler timers, FixedStepper and TaskPlan produce reproducible tick ordering without drift for updates/tasks/jobs. Non-goals: No wall-clock scheduling, no OS threads in model. Target user: Runtime/script authors needing replayable timing.
- **D02 model/schema [prior-counted Phase B]** Timer/Scheduler/FixedStepper/TaskPlan in pack_reactive.rs.
- **D03 identity/references [NEW CLAIM]** Timer/task identity by id/name; cancel by id; advance() fires in tick order.
- **D09 validation/preflight [NEW CLAIM]** scheduler_timers_fire_in_order_without_drift test; FixedStepper alpha interpolation bounds.
- **D10 error taxonomy [missing — not claimed]** MISSING: no stable scheduler error codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: host tick integration (render loop) not claimed. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** In .rms use frames/seconds_of/at/over builtins with asserts for frame timing, script check, then script_run dry-run twice and compare output.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Timing drift: compare frame counts via frames/seconds_of asserts on both engines; wall clock must not enter script logic.
- Host bindings: commands: `script_run`; builtins: `frames`, `seconds_of`, `at`, `over`; schema refs: `pack_reactive::Scheduler`, `pack_reactive::FixedStepper`.

## B12 Sandbox and capabilities (RM-3551–RM-3600)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scripts cannot escape granted capabilities: forbidden network/fs/process/env are never granted, GrantSet/BudgetTracker bound steps/heap/edits/logs. Non-goals: Subprocess/plugin confinement is not an OS sandbox; no network grant exists. Target user: Script/package authors; security reviewers.
- **D02 model/schema [NEW CLAIM]** Capability/GrantSet/Budget/BudgetTracker in pack_sandbox.rs; host Capabilities/Limits in rm-script; pack builtin capability_check.
- **D03 identity/references [NEW CLAIM]** Capability identity by name (Capability::from_name/is_forbidden); grant names round-trip via names/from_names.
- **D09 validation/preflight [prior-counted Phase B]** forbidden_capabilities_never_granted, budget_accounting_is_checked_not_clamped tests; script_pack_sandbox_apply requires confirm_sandbox for write grants.
- **D10 error taxonomy [NEW CLAIM]** Host capability_denied in ERROR_CODES; GrantSet::require names missing capability; forbidden grants rejected, never dropped.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md, SECURITY.md; limitation: enforcement is interpreter/VM capability checks, not OS confinement. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call script_pack_sandbox_apply without confirm_sandbox for a write grant and confirm refusal; in .rms call capability_check builtin.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Capability denied: request only needed grant with confirm flag; forbidden network/fs/process/env can never be granted.
- Host bindings: commands: `script_pack_sandbox_apply`, `script_run`; builtins: `capability_check`, `validate`; error codes: `capability_denied`; schema refs: `pack_sandbox::GrantSet`, `pack_sandbox::BudgetTracker`.

## B13 Package manager (RM-3601–RM-3650)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Script libraries are versioned/locked/reproducible via PackageManifest/Lockfile/resolve with checksum verification and capability/engine rejection. Non-goals: No hosted registry, no signature verification scheme yet. Target user: Package authors/consumers.
- **D02 model/schema [NEW CLAIM]** PackageManifest/LockedPackage/Lockfile in package.rs; SemVer/VersionReq/LockModel/SignatureRecord in pack_sandbox.rs; pack builtin semver_parse.
- **D03 identity/references [prior-counted Phase B]** Package name+version identity; lock entries pin version+checksum; diff_locks names added/removed/changed.
- **D09 validation/preflight [NEW CLAIM]** manifest_validation, resolve cycle/missing/conflict, checksum_and_lockfile_tamper_detection tests.
- **D10 error taxonomy [missing — not claimed]** MISSING: resolve/manifest errors are strings without stable package codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md packages; examples/packages/fox-story-app, examples/registry/fox-helpers; limitation: local registry scan only. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Inspect examples/packages/fox-story-app/main.rms + manifest, run script check on it, and semver_parse builtin asserts in a scratch .rms.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Package resolve fails: check lockfile checksum/version requirements, remove tampered lock entry and re-resolve locally.
- Host bindings: commands: `script_diagnostics`; builtins: `semver_parse`, `import`; schema refs: `package::PackageManifest`, `package::Lockfile`.

## B14 Compiler optimization (RM-3651–RM-3700)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Pure IR optimizations (constant folding, algebraic simplification, branch pruning, dead bindings, CSE candidates) preserve semantics via check_equivalence. Non-goals: Passes not yet applied to real bytecode compiler; no speed claim. Target user: Compiler maintainers.
- **D02 model/schema [missing — not claimed]** Expr/Val/OptStats/Binding in pack_compiler.rs; pack builtin is_pure_builtin.
- **D03 identity/references [missing — not claimed]** MISSING: bindings identified by name in IR only, no stable symbol identity across compile units; D03 not claimed.
- **D09 validation/preflight [NEW CLAIM]** optimize/optimize_fully + check_equivalence gate; tests division_by_zero_is_not_folded, effectful_multiply_by_zero_is_kept, equivalence_gate_catches_bad_optimization.
- **D10 error taxonomy [missing — not claimed]** MISSING: equivalence failure is boolean/report, no stable optimizer codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: model IR, differential VM-vs-interpreter is the live gate (vm.rs tests). This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Call script_compile / script_pack_compile_inspect on a script with constant expressions and inspect disassembly + bytecode version.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Compile mismatch: compare script_compile disassembly across engines; equivalence failure blocks optimization, not the script.
- Host bindings: commands: `script_compile`, `script_pack_compile_inspect`; builtins: `is_pure_builtin`; schema refs: `pack_compiler::Expr`, `pack_compiler::OptStats`.

## B15 VM performance (RM-3701–RM-3750)

- **D01 outcome/scope [NEW CLAIM]** Outcome: VM cost is modeled per OpClass (CostModel/estimate_cost/DispatchStats) so budgets can be reasoned about before measurement. Non-goals: No measured numbers claimed; calibration needs CI + user Vega 7 profiles. Target user: Runtime maintainers; script authors with frame budgets.
- **D02 model/schema [missing — not claimed]** CostModel/DispatchStats/OpClass in pack_compiler.rs; vm.rs Profile instruction counts.
- **D03 identity/references [missing — not claimed]** MISSING: op classes are cost buckets, not stable instruction identity for profiling attribution; D03 not claimed.
- **D09 validation/preflight [NEW CLAIM]** fits_budget + hot_classes/cold_sites; cost model tests in pack_compiler.
- **D10 error taxonomy [missing — not claimed]** MISSING: over-budget is boolean, no stable perf error code; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: ceilings/model only, never present as measured performance. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Run script_run with profile=true on examples/scripts/runtime-test.rms and read instruction counts; compare interpreter vs vm engine output.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Slow script: profile instruction counts first, optimize hottest function; never quote cost model as measured time.
- Host bindings: commands: `script_run`; error codes: `timeout`; schema refs: `pack_compiler::CostModel`, `vm::Profile`.

## B16 Debugger (RM-3751–RM-3800)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Breakpoints, stepping (into/over/out/continue), watches and call stacks work via DebugSession over the VM, paused before first instruction. Non-goals: No editor debugger UI claim here; web debugger parity not claimed. Target user: Script authors debugging.
- **D02 model/schema [NEW CLAIM]** DebugSession/DebugState/StepMode in debug.rs; BreakpointSet/StepState/WatchList/DebugSessionModel in pack_debug.rs.
- **D03 identity/references [NEW CLAIM]** debug_id session identity; breakpoint identity by line; watch expressions evaluated read-only in innermost frame.
- **D09 validation/preflight [NEW CLAIM]** breakpoint_step_watch_continue, step_into_enters_function tests; script_debug_* registry commands.
- **D10 error taxonomy [missing — not claimed]** Host script_error/not_found for unknown debug_id; watch write capability revoked during evaluation.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: native session surface, editor panel is separate. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** script_debug_start with a breakpoint line, script_debug_state, script_debug_watch a local, script_debug_step into, script_debug_stop.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Debug session stuck: script_debug_state, then stop and restart with fewer breakpoints; unknown debug_id means session ended.
- Host bindings: commands: `script_debug_start`, `script_debug_state`, `script_debug_watch`, `script_debug_step`, `script_debug_stop`; error codes: `script_error`, `not_found`; schema refs: `debug::DebugSession`, `pack_debug::BreakpointSet`.

## B17 Profiler (RM-3801–RM-3850)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Script cost attributes to functions/lines via Profiler self/total accounting, hot lists, merge and report; VM Profile gives instruction counts. Non-goals: No sampling profiler, no renderer GPU timestamps. Target user: Script authors optimizing hot paths.
- **D02 model/schema [missing — not claimed]** FunctionProfile/Profiler in pack_debug.rs; vm::Profile::to_markdown.
- **D03 identity/references [missing — not claimed]** MISSING: attribution by function/line strings, no stable source-id registry across edits; D03 not claimed.
- **D09 validation/preflight [NEW CLAIM]** profiler_attributes_self_and_total, profiler_merge_aggregates tests; charge/enter/exit accounting invariants.
- **D10 error taxonomy [missing — not claimed]** MISSING: no stable profiler error codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT.md; limitation: instruction charging hooks in VM are profile counts, not wall time. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** script_run profile=true on a loop-heavy .rms, read per-function counts, optimize hottest function, re-run and compare counts.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Profile unclear: re-run with profile=true on smaller input, compare function counts before/after change.
- Host bindings: commands: `script_run`; schema refs: `pack_debug::Profiler`, `vm::Profile`.

## B18 Language server (RM-3851–RM-3900)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Completion, hover, diagnostics, symbols, references, rename plan and semantic tokens work over UTF-16/Bangla-safe positions (analysis.rs + pack_lsp.rs). Non-goals: No LSP transport/editor-IDE conformance claim yet. Target user: Editor/IDE users writing RMScript.
- **D02 model/schema [missing — not claimed]** Diagnostic/Symbol/Completion in analysis.rs; Position/CompletionItem/SignatureHelp/DocSymbol in pack_lsp.rs; pack builtins lint_quick_fixes/format_source.
- **D03 identity/references [NEW CLAIM]** Symbol identity by name+span; plan_rename occurrences skip strings/comments; identifier_occurrences tested.
- **D09 validation/preflight [NEW CLAIM]** diagnostics unknown-function suggestion, duplicate function, positions_round_trip_with_bangla_and_emoji, formatter idempotent tests.
- **D10 error taxonomy [prior-counted Phase B]** Diagnostic stable codes + spans via script_diagnostics; lint rules RMS-L01-L07 with quick fixes.
- **D26 documentation [prior-counted Phase B]** docs/RMSCRIPT.md; limitation: analysis library, LSP server transport is future wiring. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** script_diagnostics on a script with unknown function + Bangla identifier; apply suggestion, then format_source builtin assert in scratch .rms.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Diagnostics wrong span: reproduce with Bangla/emoji prefix, check UTF-16 position conversion; file with exact source.
- Host bindings: commands: `script_diagnostics`; builtins: `lint_quick_fixes`, `format_source`; error codes: `parse_error`, `script_error`; schema refs: `analysis::Diagnostic`, `pack_lsp::Position`.

## B19 Testing framework (RM-3901–RM-3950)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Scripts test scenes/behavior deterministically with assert/assert_approx/compare_golden/generated_cases and a TestReport runner model. Non-goals: No self-testing package or CI gate step for user scripts yet. Target user: Script authors writing tests.
- **D02 model/schema [missing — not claimed]** TestCase/TestOutcome/TestReport in pack_debug.rs; core assert builtin; pack builtins assert_approx/compare_golden.
- **D03 identity/references [NEW CLAIM]** Test case identity by name; select_cases filters by name pattern; golden identity by expected value/hash supplied by author.
- **D09 validation/preflight [NEW CLAIM]** testing_framework_model test; run_cases aggregates passed/failed/skipped, is_green gate.
- **D10 error taxonomy [missing — not claimed]** MISSING: assertion failures are messages, no stable test-framework codes; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/RMSCRIPT_COOKBOOK.md; limitation: model + builtins, package-level test command not built. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** Write test.rms with assert/assert_approx/compare_golden, rustmotion script check + script_run dry-run; break an assert and confirm failure surfaces.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Test failure: run single assert case dry-run, compare golden expected vs actual; do not update golden to hide regression.
- Host bindings: commands: `script_run`, `script_diagnostics`; builtins: `assert`, `assert_approx`, `compare_golden`; schema refs: `pack_debug::TestCase`, `pack_debug::TestReport`.

## B20 Language evolution and compatibility (RM-3951–RM-4000)

- **D01 outcome/scope [NEW CLAIM]** Outcome: Language/stdlib/bytecode versions, deprecation warnings with migration window, edition features and validate_change discipline govern evolution. Non-goals: Edition-2 feature set undecided; pre-release semver rejected by design. Target user: Language maintainers; script authors upgrading.
- **D02 model/schema [NEW CLAIM]** LANGUAGE_VERSION/STDLIB_VERSION/BYTECODE_VERSION; Compatibility/LanguageChange/Deprecation in pack_sandbox.rs; pack builtins script_compatibility/edition_features.
- **D03 identity/references [NEW CLAIM]** Version identity is the compatibility key; script_runs_on checks script version vs runtime; deprecation status_at by version.
- **D09 validation/preflight [NEW CLAIM]** evolution_discipline test; validate_change + Deprecation::validate/warning.
- **D10 error taxonomy [missing — not claimed]** MISSING: deprecation warning text exists, no stable compatibility error code catalog; D10 not claimed.
- **D26 documentation [NEW CLAIM]** docs/COMPATIBILITY.md, docs/RMSCRIPT.md; limitation: multi-version fixture matrix not yet built. This section is the per-workstream reference/limitations entry; examples are the D27 tutorial below where runnable.
- **D27 tutorial/example [NEW CLAIM]** In scratch .rms call script_compatibility + edition_features with asserts, script check; script_pack_compile_inspect shows bytecode version.
- **D50 ownership/runbook [NEW CLAIM]** Owner: rm-script owner (`crates/rm-script/src/pack_*.rs`, `builtins.rs`, `builtin_pack_*.rs`; session surface `cmdpack_script.rs`). Support: GitHub issues (no SLA), security private disclosure, hardware verdicts to user. Escalation: usage → docs/issue `question`; bug with repro → issue with fixture; data corruption → attach minimal project, loader must fail typed. Operational notes: Compatibility failure: check script_compatibility output and deprecation warning migration path before editing script.
- Host bindings: commands: `script_pack_compile_inspect`; builtins: `script_compatibility`, `edition_features`; schema refs: `LANGUAGE_VERSION`, `STDLIB_VERSION`, `BYTECODE_VERSION`.

