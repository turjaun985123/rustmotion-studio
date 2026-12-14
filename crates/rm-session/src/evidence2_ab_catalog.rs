//! Phase F writer 1: per-workstream evidence catalog for domains
//! A (agentic studio) and B (RMScript), remaining dimensions
//! D08, D11-D25, D28, D31-D49. Companion docs:
//! `docs/mega/f-ab-evidence.md` (prose evidence) and
//! `docs/mega/f-ab-cells.md` (explicit claimed cells).
//!
//! `prior_dims` are dimensions in this slice already claimed in
//! `docs/mega/agent-cells.md` / `script-cells.md` and counted in
//! Phase B; `claimed_new_dims` must stay disjoint from them
//! (enforced in `evidence2_ab_validate`). Every claimed dimension
//! carries at least one concrete ref (repo path + symbol/test/
//! command string that must occur in that file), validated live.
//! Generic deep-pack canonical evidence is not used as proof.

/// One workstream's Phase F evidence entry (domains A+B only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evidence2Entry {
    /// Workstream id, e.g. `"A01"` or `"B12"`.
    pub workstream: &'static str,
    /// Workstream title.
    pub title: &'static str,
    /// First RM cell (dimension Dxx is `base + xx - 1`).
    pub base: u32,
    /// Dimensions in this slice already counted in Phase B.
    pub prior_dims: &'static [u8],
    /// Dimensions newly claimed by the Phase F evidence doc.
    pub claimed_new_dims: &'static [u8],
    /// Concrete refs: (dimension, repo-relative path, symbol or
    /// test/command string that must occur in that file).
    pub refs: &'static [(u8, &'static str, &'static str)],
    /// Real `COMMAND_REGISTRY` names backing the claims.
    pub commands: &'static [&'static str],
    /// Real `all_builtin_names()` names backing the claims.
    pub builtins: &'static [&'static str],
    /// Real documentation path for this workstream.
    pub doc: &'static str,
}

/// Dimensions covered by this evidence slice.
pub const EVIDENCE2_DIMS: &[u8] = &[
    8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 28, 31, 32, 33, 34, 35, 36, 37,
    38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
];

/// All 40 workstreams, A01..A20 then B01..B20, in order.
pub const EVIDENCE2_AB: &[Evidence2Entry] = &[
    Evidence2Entry {
        workstream: "A01",
        title: "Agent skill routing and discovery",
        base: 2001,
        prior_dims: &[11, 14, 15, 16, 21, 28],
        claimed_new_dims: &[17, 20, 22, 25, 31, 41, 45, 46, 48],
        refs: &[
            (
                17,
                "crates/rm-session/src/agent_routing.rs",
                "routing_is_catalog_order_independent",
            ),
            (20, "crates/rm-session/src/agent_routing.rs", "satisfies"),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "unknown_command_and_skill_refused",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "unknown_command_and_skill_refused",
            ),
            (
                41,
                "crates/rm-session/src/agent_routing.rs",
                "routing_is_catalog_order_independent",
            ),
            (
                45,
                "crates/rm-session/src/agent_routing.rs",
                "routing_is_catalog_order_independent",
            ),
            (
                46,
                "crates/rm-session/src/agent_routing.rs",
                "routing_is_catalog_order_independent",
            ),
            (
                48,
                "crates/rm-session/src/actuator_agent.rs",
                "plan_adoption_then_skill_assignment_and_undo",
            ),
        ],
        commands: &["command_registry", "agent_skill_apply"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A02",
        title: "Natural-language production intent",
        base: 2051,
        prior_dims: &[11, 13, 15, 17, 21],
        claimed_new_dims: &[16, 22, 25, 31, 48],
        refs: &[
            (
                16,
                "crates/rm-session/src/agent_intent.rs",
                "bangla_and_mixed_detection",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
            (
                48,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
        ],
        commands: &["agent_intent_inspect"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A03",
        title: "Agent planning and decomposition",
        base: 2101,
        prior_dims: &[11, 21, 28, 40],
        claimed_new_dims: &[13, 14, 15, 16, 18, 22, 25, 31, 37, 38, 48],
        refs: &[
            (
                13,
                "crates/rm-session/src/agent_planning.rs",
                "MAX_PLAN_TASKS",
            ),
            (
                14,
                "crates/rm-session/src/agent_planning.rs",
                "order_is_deterministic",
            ),
            (
                15,
                "crates/rm-session/src/agent_planning.rs",
                "order_is_deterministic",
            ),
            (
                16,
                "crates/rm-session/src/agent_planning.rs",
                "order_is_deterministic",
            ),
            (
                18,
                "crates/rm-session/src/actuator_agent.rs",
                "plan_adoption_then_skill_assignment_and_undo",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "plan_inspect_then_apply_dry_run",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "plan_inspect_then_apply_dry_run",
            ),
            (
                37,
                "crates/rm-session/src/agent_planning.rs",
                "order_is_deterministic",
            ),
            (
                38,
                "crates/rm-session/src/agent_planning.rs",
                "order_is_deterministic",
            ),
            (
                48,
                "crates/rm-session/src/cmdpack_agent.rs",
                "plan_inspect_then_apply_dry_run",
            ),
        ],
        commands: &["agent_plan_inspect", "agent_plan_apply"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A04",
        title: "Typed command synthesis",
        base: 2151,
        prior_dims: &[13, 14, 21, 24],
        claimed_new_dims: &[11, 15, 16, 18, 22, 25, 31],
        refs: &[
            (
                11,
                "crates/rm-session/src/agent_commands.rs",
                "capability_and_path_confinement",
            ),
            (
                15,
                "crates/rm-session/src/agent_commands.rs",
                "capability_and_path_confinement",
            ),
            (
                16,
                "crates/rm-session/src/agent_commands.rs",
                "capability_and_path_confinement",
            ),
            (
                18,
                "crates/rm-session/tests/journal_recovery.rs",
                "journal_records_only_successful_mutations_and_recovers",
            ),
            (22, "crates/rm-session/src/registry.rs", "command_registry"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "command_registry"),
        ],
        commands: &["command_registry", "edit_apply", "edit_apply_batch"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A05",
        title: "RMScript generation and repair",
        base: 2201,
        prior_dims: &[11, 12, 14, 21, 24],
        claimed_new_dims: &[17, 22, 25, 31],
        refs: &[
            (
                17,
                "crates/rm-session/src/agent_commands.rs",
                "lint_never_panics_on_garbage",
            ),
            (
                22,
                "crates/rm-session/src/registry.rs",
                "agent_script_lint_inspect",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/registry.rs",
                "agent_script_lint_inspect",
            ),
        ],
        commands: &["agent_script_lint_inspect", "script_diagnostics"],
        builtins: &[],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "A06",
        title: "Visual grounding and reference analysis",
        base: 2251,
        prior_dims: &[11, 15, 21],
        claimed_new_dims: &[16, 24, 25],
        refs: &[
            (
                16,
                "crates/rm-session/src/agent_grounding.rs",
                "constraints_judged_with_hue_wrap",
            ),
            (
                24,
                "crates/rm-session/src/agent_grounding.rs",
                "constraints_judged_with_hue_wrap",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
        ],
        commands: &["preview_frame", "frame_compare"],
        builtins: &[],
        doc: "docs/mega/agent-cells.md",
    },
    Evidence2Entry {
        workstream: "A07",
        title: "Scene inspection and reasoning",
        base: 2301,
        prior_dims: &[11, 19, 21],
        claimed_new_dims: &[14, 16, 22, 25, 31],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_grounding.rs",
                "scene_summary_and_queries",
            ),
            (
                16,
                "crates/rm-session/src/agent_grounding.rs",
                "scene_summary_and_queries",
            ),
            (22, "crates/rm-session/src/registry.rs", "scene_nodes"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "scene_nodes"),
        ],
        commands: &["scene_nodes", "scene_summary", "node_query"],
        builtins: &[],
        doc: "docs/WORLD_MODEL.md",
    },
    Evidence2Entry {
        workstream: "A08",
        title: "Rig and animation reasoning",
        base: 2351,
        prior_dims: &[11, 21],
        claimed_new_dims: &[14, 16, 22, 25, 31, 42],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_grounding.rs",
                "rig_inspection_and_reach",
            ),
            (
                16,
                "crates/rm-session/src/agent_grounding.rs",
                "rig_inspection_and_reach",
            ),
            (22, "crates/rm-session/src/registry.rs", "rig_state"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "rig_state"),
            (
                42,
                "crates/rm-session/src/agent_grounding.rs",
                "rig_inspection_and_reach",
            ),
        ],
        commands: &["rig_state", "rig_validate", "rig_inspect"],
        builtins: &["rig_health"],
        doc: "docs/RIGGING.md",
    },
    Evidence2Entry {
        workstream: "A09",
        title: "Preview critique and iteration",
        base: 2401,
        prior_dims: &[11, 12, 16, 21, 37],
        claimed_new_dims: &[14, 22, 23, 24, 25, 31, 35, 49],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_critique.rs",
                "non_finite_metrics_fail_closed",
            ),
            (22, "crates/rm-session/src/registry.rs", "preview_frame"),
            (
                23,
                "crates/rm-session/src/agent_critique.rs",
                "non_finite_metrics_fail_closed",
            ),
            (
                24,
                "crates/rm-session/src/agent_critique.rs",
                "non_finite_metrics_fail_closed",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "preview_frame"),
            (
                35,
                "crates/rm-session/src/agent_critique.rs",
                "non_finite_metrics_fail_closed",
            ),
            (
                49,
                "crates/rm-session/src/agent_critique.rs",
                "non_finite_metrics_fail_closed",
            ),
        ],
        commands: &["preview_frame", "frame_compare", "visual_validate"],
        builtins: &["visual_validate"],
        doc: "docs/RENDERING.md",
    },
    Evidence2Entry {
        workstream: "A10",
        title: "Multi-agent coordination",
        base: 2451,
        prior_dims: &[11, 13, 15, 16, 19, 21, 40],
        claimed_new_dims: &[14, 22, 25, 31, 33],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_coordination.rs",
                "leases_prevent_duplicate_work",
            ),
            (
                22,
                "crates/rm-session/src/registry.rs",
                "viewport_agent_presence",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/registry.rs",
                "viewport_agent_presence",
            ),
            (
                33,
                "crates/rm-session/src/agent_coordination.rs",
                "leases_prevent_duplicate_work",
            ),
        ],
        commands: &["viewport_agent_presence", "job_events"],
        builtins: &[],
        doc: "docs/COLLABORATION.md",
    },
    Evidence2Entry {
        workstream: "A11",
        title: "Agent memory and session continuity",
        base: 2501,
        prior_dims: &[11, 13, 18, 21, 33],
        claimed_new_dims: &[20, 25, 34, 39, 44],
        refs: &[
            (
                20,
                "crates/rm-session/src/agent_coordination.rs",
                "checkpoint_schema_mismatch",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                34,
                "crates/rm-session/src/agent_coordination.rs",
                "checkpoint_validation",
            ),
            (
                39,
                "crates/rm-session/src/agent_coordination.rs",
                "checkpoint_validation",
            ),
            (
                44,
                "crates/rm-session/src/agent_coordination.rs",
                "checkpoint_validation",
            ),
        ],
        commands: &["project_state"],
        builtins: &[],
        doc: "docs/mega/agent-cells.md",
    },
    Evidence2Entry {
        workstream: "A12",
        title: "Human approval and intervention",
        base: 2551,
        prior_dims: &[11, 14, 18, 19, 21, 38, 40],
        claimed_new_dims: &[15, 16, 22, 25, 31, 37, 39],
        refs: &[
            (
                15,
                "crates/rm-session/src/agent_approval.rs",
                "diff_proposal_summary_risk_and_revert",
            ),
            (
                16,
                "crates/rm-session/src/agent_approval.rs",
                "diff_proposal_summary_risk_and_revert",
            ),
            (22, "crates/rm-session/src/registry.rs", "approvals_list"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "approvals_list"),
            (
                37,
                "crates/rm-session/src/agent_approval.rs",
                "diff_proposal_summary_risk_and_revert",
            ),
            (
                39,
                "crates/rm-session/src/agent_approval.rs",
                "diff_proposal_summary_risk_and_revert",
            ),
        ],
        commands: &["approvals_list", "approval_set", "project_diff"],
        builtins: &[],
        doc: "docs/COLLABORATION.md",
    },
    Evidence2Entry {
        workstream: "A13",
        title: "Agent safety and prompt-injection defense",
        base: 2601,
        prior_dims: &[11, 13, 14, 15, 16, 21, 24, 44],
        claimed_new_dims: &[17, 22, 25, 31, 48],
        refs: &[
            (
                17,
                "crates/rm-session/src/agent_safety.rs",
                "redaction_private_key_and_bangla_safety",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
            (
                48,
                "crates/rm-session/src/cmdpack_agent.rs",
                "intent_and_safety_inspect",
            ),
        ],
        commands: &["agent_safety_inspect"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A14",
        title: "Agent evaluation and benchmarks",
        base: 2651,
        prior_dims: &[11, 16, 21],
        claimed_new_dims: &[15, 19, 24, 25, 49],
        refs: &[
            (
                15,
                "crates/rm-session/src/agent_eval.rs",
                "eval_non_finite_scores_drag_mean",
            ),
            (
                19,
                "crates/rm-session/src/agent_eval.rs",
                "eval_non_finite_scores_drag_mean",
            ),
            (
                24,
                "crates/rm-session/src/agent_eval.rs",
                "eval_non_finite_scores_drag_mean",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                49,
                "crates/rm-session/src/agent_eval.rs",
                "eval_non_finite_scores_drag_mean",
            ),
        ],
        commands: &["proof_claim_inspect"],
        builtins: &[],
        doc: "docs/mega/agent-cells.md",
    },
    Evidence2Entry {
        workstream: "A15",
        title: "Agent tool observability",
        base: 2701,
        prior_dims: &[11, 12, 15, 16, 21],
        claimed_new_dims: &[14, 22, 24, 25, 31, 44],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_eval.rs",
                "trace_summary_flags_malformed",
            ),
            (22, "crates/rm-session/src/registry.rs", "job_events"),
            (
                24,
                "crates/rm-session/src/agent_eval.rs",
                "trace_summary_flags_malformed",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "job_events"),
            (
                44,
                "crates/rm-session/src/agent_eval.rs",
                "trace_summary_flags_malformed",
            ),
        ],
        commands: &["job_events", "job_status"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A16",
        title: "Autonomous QA and regression triage",
        base: 2751,
        prior_dims: &[11, 16, 21],
        claimed_new_dims: &[14, 22, 24, 25, 31, 49],
        refs: &[
            (
                14,
                "crates/rm-session/src/agent_critique.rs",
                "triage_classifies_and_gates",
            ),
            (22, "crates/rm-session/src/registry.rs", "project_validate"),
            (
                24,
                "crates/rm-session/src/agent_critique.rs",
                "triage_classifies_and_gates",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "project_validate"),
            (
                49,
                "crates/rm-session/src/agent_critique.rs",
                "triage_classifies_and_gates",
            ),
        ],
        commands: &["project_validate", "visual_validate"],
        builtins: &["validate"],
        doc: "docs/mega/agent-cells.md",
    },
    Evidence2Entry {
        workstream: "A17",
        title: "Agent-driven asset research and licensing",
        base: 2801,
        prior_dims: &[14, 15, 21, 43],
        claimed_new_dims: &[8, 11, 16, 22, 25, 31, 42],
        refs: &[
            (8, "crates/rm-session/src/agent_eval.rs", "license_policy"),
            (11, "crates/rm-session/src/agent_eval.rs", "license_policy"),
            (16, "crates/rm-session/src/agent_eval.rs", "license_policy"),
            (22, "crates/rm-session/src/registry.rs", "asset_list"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "asset_list"),
            (42, "crates/rm-session/src/agent_eval.rs", "license_policy"),
        ],
        commands: &[
            "asset_list",
            "asset_credits",
            "asset_preflight",
            "asset_import",
            "asset_export_scene",
        ],
        builtins: &[],
        doc: "docs/ASSETS.md",
    },
    Evidence2Entry {
        workstream: "A18",
        title: "Agent-driven production scheduling",
        base: 2851,
        prior_dims: &[11, 12, 21, 37, 40],
        claimed_new_dims: &[13, 14, 15, 16, 18, 22, 25, 28, 31, 38],
        refs: &[
            (
                13,
                "crates/rm-session/src/agent_planning.rs",
                "MAX_PLAN_TASKS",
            ),
            (
                14,
                "crates/rm-session/src/agent_planning.rs",
                "budget_cap_drops_honestly",
            ),
            (
                15,
                "crates/rm-session/src/agent_planning.rs",
                "budget_cap_drops_honestly",
            ),
            (
                16,
                "crates/rm-session/src/agent_planning.rs",
                "budget_cap_drops_honestly",
            ),
            (
                18,
                "crates/rm-session/src/actuator_agent.rs",
                "plan_adoption_then_skill_assignment_and_undo",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "plan_inspect_then_apply_dry_run",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                28,
                "crates/rm-session/src/agent_planning.rs",
                "decompose_film",
            ),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "plan_inspect_then_apply_dry_run",
            ),
            (
                38,
                "crates/rm-session/src/agent_planning.rs",
                "budget_cap_drops_honestly",
            ),
        ],
        commands: &["agent_plan_inspect", "agent_plan_apply"],
        builtins: &[],
        doc: "docs/MCP.md",
    },
    Evidence2Entry {
        workstream: "A19",
        title: "Agent handoff and documentation",
        base: 2901,
        prior_dims: &[11, 21],
        claimed_new_dims: &[15, 16, 19, 25],
        refs: &[
            (
                15,
                "crates/rm-session/src/agent_eval.rs",
                "handoff_render_and_score",
            ),
            (
                16,
                "crates/rm-session/src/agent_eval.rs",
                "handoff_render_and_score",
            ),
            (
                19,
                "crates/rm-session/src/agent_eval.rs",
                "handoff_render_and_score",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
        ],
        commands: &["project_state", "job_status"],
        builtins: &[],
        doc: "docs/mega/agent-cells.md",
    },
    Evidence2Entry {
        workstream: "A20",
        title: "Agent marketplace and skill packaging",
        base: 2951,
        prior_dims: &[14, 20, 21, 41],
        claimed_new_dims: &[8, 11, 15, 18, 22, 25, 28, 31, 43],
        refs: &[
            (
                8,
                "crates/rm-session/src/agent_routing.rs",
                "package_validation",
            ),
            (
                11,
                "crates/rm-session/src/agent_routing.rs",
                "package_validation",
            ),
            (
                15,
                "crates/rm-session/src/agent_routing.rs",
                "package_validation",
            ),
            (
                18,
                "crates/rm-session/src/actuator_agent.rs",
                "plan_adoption_then_skill_assignment_and_undo",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_agent.rs",
                "unknown_command_and_skill_refused",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (28, "crates/rm-session/src/registry.rs", "templates_list"),
            (
                31,
                "crates/rm-session/src/cmdpack_agent.rs",
                "unknown_command_and_skill_refused",
            ),
            (
                43,
                "crates/rm-session/src/agent_routing.rs",
                "package_validation",
            ),
        ],
        commands: &["templates_list", "agent_skill_apply"],
        builtins: &[],
        doc: "docs/TEMPLATES.md",
    },
    Evidence2Entry {
        workstream: "B01",
        title: "Language grammar",
        base: 3001,
        prior_dims: &[21],
        claimed_new_dims: &[11, 16, 17, 20, 22, 25, 31, 48],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_types.rs",
                "identifiers_allow_bangla_reject_keywords",
            ),
            (
                16,
                "crates/rm-script/src/pack_types.rs",
                "identifiers_allow_bangla_reject_keywords",
            ),
            (
                17,
                "crates/rm-script/src/pack_types.rs",
                "identifiers_allow_bangla_reject_keywords",
            ),
            (20, "crates/rm-script/src/lib.rs", "LANGUAGE_VERSION"),
            (
                22,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "RMScript example (script-built project renders + exports)",
            ),
        ],
        commands: &["script_pack_names_inspect", "script_diagnostics"],
        builtins: &["is_keyword", "is_valid_identifier"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B02",
        title: "Type system",
        base: 3051,
        prior_dims: &[21],
        claimed_new_dims: &[8, 11, 16, 22, 25, 31],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_types.rs",
                "type_parse_display_round_trip",
            ),
            (
                11,
                "crates/rm-script/src/pack_types.rs",
                "type_parse_display_round_trip",
            ),
            (
                16,
                "crates/rm-script/src/pack_types.rs",
                "type_parse_display_round_trip",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
        ],
        commands: &["script_pack_builtins_inspect", "script_diagnostics"],
        builtins: &["diagnostic_catalog"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B03",
        title: "Standard library",
        base: 3101,
        prior_dims: &[11, 21],
        claimed_new_dims: &[8, 14, 16, 17, 20, 22, 25, 31, 48],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_stdlib.rs",
                "string_helpers_unicode_safe",
            ),
            (
                14,
                "crates/rm-script/src/pack_stdlib.rs",
                "string_helpers_unicode_safe",
            ),
            (
                16,
                "crates/rm-script/src/pack_stdlib.rs",
                "string_helpers_unicode_safe",
            ),
            (
                17,
                "crates/rm-script/src/pack_stdlib.rs",
                "string_helpers_unicode_safe",
            ),
            (20, "crates/rm-script/src/lib.rs", "STDLIB_VERSION"),
            (
                22,
                ".github/workflows/ci.yml",
                "examples/scripts/fox-story.rms",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                ".github/workflows/ci.yml",
                "examples/scripts/fox-story.rms",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "RMScript example (script-built project renders + exports)",
            ),
        ],
        commands: &["script_run", "script_pack_builtins_inspect"],
        builtins: &["remap", "contrast_ratio"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B04",
        title: "Scene API",
        base: 3151,
        prior_dims: &[21],
        claimed_new_dims: &[
            8, 11, 14, 15, 16, 18, 19, 22, 23, 24, 25, 28, 31, 43, 48, 49,
        ],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                11,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                14,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                15,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                16,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                18,
                "crates/rm-session/tests/journal_recovery.rs",
                "journal_records_only_successful_mutations_and_recovers",
            ),
            (
                19,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "examples/scripts/fox-story.rms",
            ),
            (
                23,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                24,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (28, "examples/scripts/fox-story.rms", "add_scene"),
            (
                31,
                ".github/workflows/ci.yml",
                "examples/scripts/fox-story.rms",
            ),
            (
                43,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "RMScript example (script-built project renders + exports)",
            ),
            (
                49,
                "crates/rm-script/src/pack_scene.rs",
                "scene_builder_catches_duplicates_and_dangling",
            ),
        ],
        commands: &["script_run", "scene_summary"],
        builtins: &["validate_id"],
        doc: "docs/SCENE_AUTHORING.md",
    },
    Evidence2Entry {
        workstream: "B05",
        title: "Animation API",
        base: 3201,
        prior_dims: &[11, 21, 23],
        claimed_new_dims: &[14, 16, 19, 22, 25, 28, 31, 48],
        refs: &[
            (
                14,
                "crates/rm-script/src/pack_scene.rs",
                "state_machine_ticks_deterministically",
            ),
            (
                16,
                "crates/rm-script/src/pack_scene.rs",
                "state_machine_ticks_deterministically",
            ),
            (
                19,
                "crates/rm-script/src/pack_scene.rs",
                "state_machine_ticks_deterministically",
            ),
            (22, "crates/rm-session/src/registry.rs", "animation_state"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (28, "examples/scripts/character-fox.rms", "character"),
            (31, "crates/rm-session/src/registry.rs", "animation_state"),
            (48, "examples/scripts/character-fox.rms", "character"),
        ],
        commands: &["animation_state", "script_run"],
        builtins: &["curve_sample", "state_machine_tick"],
        doc: "docs/ANIMATION.md",
    },
    Evidence2Entry {
        workstream: "B06",
        title: "Rigging API",
        base: 3251,
        prior_dims: &[21],
        claimed_new_dims: &[11, 14, 16, 19, 22, 25, 28, 31, 48],
        refs: &[
            (11, "crates/rm-script/src/pack_scene.rs", "rig_pose_and_ik"),
            (14, "crates/rm-script/src/pack_scene.rs", "rig_pose_and_ik"),
            (16, "crates/rm-script/src/pack_scene.rs", "rig_pose_and_ik"),
            (19, "crates/rm-script/src/pack_scene.rs", "rig_pose_and_ik"),
            (22, "crates/rm-session/src/registry.rs", "rig_validate"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (28, "examples/scripts/rig-fox.rms", "rig"),
            (31, "crates/rm-session/src/registry.rs", "rig_validate"),
            (48, "examples/scripts/rig-fox.rms", "rig"),
        ],
        commands: &["rig_validate", "rig_set"],
        builtins: &["two_bone_ik", "skin_weight_problems"],
        doc: "docs/RIGGING.md",
    },
    Evidence2Entry {
        workstream: "B07",
        title: "Asset API",
        base: 3301,
        prior_dims: &[14, 21, 43],
        claimed_new_dims: &[8, 11, 16, 22, 25, 31, 42],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_scene.rs",
                "skin_weights_and_assets",
            ),
            (
                11,
                "crates/rm-script/src/pack_scene.rs",
                "skin_weights_and_assets",
            ),
            (
                16,
                "crates/rm-script/src/pack_scene.rs",
                "skin_weights_and_assets",
            ),
            (22, "crates/rm-session/src/registry.rs", "asset_list"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "asset_list"),
            (
                42,
                "crates/rm-script/src/pack_scene.rs",
                "skin_weights_and_assets",
            ),
        ],
        commands: &["asset_list", "asset_preflight", "asset_credits"],
        builtins: &["asset_kind_for", "asset_preflight"],
        doc: "docs/ASSETS.md",
    },
    Evidence2Entry {
        workstream: "B08",
        title: "UI and editor API",
        base: 3351,
        prior_dims: &[14, 21, 38, 41],
        claimed_new_dims: &[11, 16, 25],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_reactive.rs",
                "extension_manifest_and_gates",
            ),
            (
                16,
                "crates/rm-script/src/pack_reactive.rs",
                "extension_manifest_and_gates",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
        ],
        commands: &["plugins_list"],
        builtins: &[],
        doc: "docs/PLUGINS.md",
    },
    Evidence2Entry {
        workstream: "B09",
        title: "Reactive state",
        base: 3401,
        prior_dims: &[11, 19, 21],
        claimed_new_dims: &[16, 24, 25],
        refs: &[
            (
                16,
                "crates/rm-script/src/pack_reactive.rs",
                "reactive_graph_evaluates_and_rejects_cycles",
            ),
            (
                24,
                "crates/rm-script/src/pack_reactive.rs",
                "reactive_graph_evaluates_and_rejects_cycles",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
        ],
        commands: &["script_run"],
        builtins: &[],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B10",
        title: "Event system",
        base: 3451,
        prior_dims: &[11, 15, 21, 23],
        claimed_new_dims: &[14, 22, 25, 31, 33, 40],
        refs: &[
            (
                14,
                "crates/rm-script/src/pack_reactive.rs",
                "event_order_is_total_and_stable",
            ),
            (22, "crates/rm-session/src/registry.rs", "animation_state"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "animation_state"),
            (
                33,
                "crates/rm-script/src/pack_reactive.rs",
                "event_order_is_total_and_stable",
            ),
            (
                40,
                "crates/rm-script/src/pack_reactive.rs",
                "event_order_is_total_and_stable",
            ),
        ],
        commands: &["animation_state", "script_run"],
        builtins: &["anim_event"],
        doc: "docs/ANIMATION.md",
    },
    Evidence2Entry {
        workstream: "B11",
        title: "Deterministic scheduler",
        base: 3501,
        prior_dims: &[11, 12, 21],
        claimed_new_dims: &[14, 22, 25, 31, 34, 40],
        refs: &[
            (
                14,
                "crates/rm-script/src/pack_reactive.rs",
                "fixed_stepper_caps_and_reports_drops",
            ),
            (22, "crates/rm-session/src/registry.rs", "script_run"),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "script_run"),
            (
                34,
                "crates/rm-script/src/pack_reactive.rs",
                "fixed_stepper_caps_and_reports_drops",
            ),
            (
                40,
                "crates/rm-script/src/pack_reactive.rs",
                "fixed_stepper_caps_and_reports_drops",
            ),
        ],
        commands: &["script_run"],
        builtins: &["frames", "seconds_of"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B12",
        title: "Sandbox and capabilities",
        base: 3551,
        prior_dims: &[12, 13, 14, 21, 37],
        claimed_new_dims: &[11, 15, 16, 22, 24, 25, 31, 34, 38, 41, 44, 48],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                15,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                16,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                22,
                "crates/rm-session/src/cmdpack_script.rs",
                "sandbox_write_grant_needs_confirm",
            ),
            (
                24,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_script.rs",
                "sandbox_write_grant_needs_confirm",
            ),
            (
                34,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                38,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                41,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (
                44,
                "crates/rm-script/src/pack_sandbox.rs",
                "forbidden_capabilities_never_granted",
            ),
            (48, ".github/workflows/ci.yml", "capability denial missing"),
        ],
        commands: &["script_pack_sandbox_apply", "script_run"],
        builtins: &["capability_check"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B13",
        title: "Package manager",
        base: 3601,
        prior_dims: &[14, 15, 20, 21, 43],
        claimed_new_dims: &[8, 11, 16, 19, 22, 25, 28, 31, 39, 41, 45, 46, 48, 49],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                11,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                16,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                19,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "script package check examples/packages/fox-story-app",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                28,
                "examples/packages/fox-story-app/rmscript-package.json",
                "fox-story-app",
            ),
            (
                31,
                ".github/workflows/ci.yml",
                "script package check examples/packages/fox-story-app",
            ),
            (
                39,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                41,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                45,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                46,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "script package resolve examples/packages/fox-story-app",
            ),
            (
                49,
                "crates/rm-script/src/pack_sandbox.rs",
                "lockfile_validation_and_diff",
            ),
        ],
        commands: &["script_diagnostics"],
        builtins: &["semver_parse"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B14",
        title: "Compiler optimization",
        base: 3651,
        prior_dims: &[11, 12, 21, 24],
        claimed_new_dims: &[20, 22, 25, 31, 33, 37],
        refs: &[
            (20, "crates/rm-script/src/lib.rs", "BYTECODE_VERSION"),
            (
                22,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/cmdpack_script.rs",
                "builtins_compile_and_names",
            ),
            (
                33,
                "crates/rm-script/src/pack_compiler.rs",
                "equivalence_gate_catches_bad_optimization",
            ),
            (
                37,
                "crates/rm-script/src/pack_compiler.rs",
                "equivalence_gate_catches_bad_optimization",
            ),
        ],
        commands: &["script_compile", "script_pack_compile_inspect"],
        builtins: &["is_pure_builtin"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B15",
        title: "VM performance",
        base: 3701,
        prior_dims: &[12, 16, 21],
        claimed_new_dims: &[11, 13, 22, 23, 24, 25, 31, 34],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_compiler.rs",
                "cost_model_attributes_and_ranks",
            ),
            (13, "crates/rm-script/src/lib.rs", "max_heap_bytes"),
            (22, "crates/rm-session/src/registry.rs", "script_run"),
            (
                23,
                "crates/rm-script/src/pack_compiler.rs",
                "cost_model_attributes_and_ranks",
            ),
            (
                24,
                "crates/rm-script/src/pack_compiler.rs",
                "cost_model_attributes_and_ranks",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (31, "crates/rm-session/src/registry.rs", "script_run"),
            (
                34,
                "crates/rm-script/src/pack_compiler.rs",
                "cost_model_attributes_and_ranks",
            ),
        ],
        commands: &["script_run"],
        builtins: &[],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B16",
        title: "Debugger",
        base: 3751,
        prior_dims: &[16, 21],
        claimed_new_dims: &[11, 14, 22, 25, 31, 48],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_debug.rs",
                "breakpoints_hit_ignore_and_condition",
            ),
            (
                14,
                "crates/rm-script/src/pack_debug.rs",
                "breakpoints_hit_ignore_and_condition",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "script debug output/wave8/debug-target.rms",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                ".github/workflows/ci.yml",
                "script debug output/wave8/debug-target.rms",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "RMScript runtime tooling (debug/profile/repl/lsp/package)",
            ),
        ],
        commands: &[
            "script_debug_start",
            "script_debug_state",
            "script_debug_step",
        ],
        builtins: &[],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B17",
        title: "Profiler",
        base: 3801,
        prior_dims: &[12, 16, 21, 49],
        claimed_new_dims: &[11, 15, 22, 25, 31, 48],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_debug.rs",
                "profiler_attributes_self_and_total",
            ),
            (
                15,
                "crates/rm-script/src/pack_debug.rs",
                "profiler_attributes_self_and_total",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "script profile examples/scripts/fox-story.rms",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                ".github/workflows/ci.yml",
                "script profile examples/scripts/fox-story.rms",
            ),
            (48, ".github/workflows/ci.yml", "RMScript profile"),
        ],
        commands: &["script_run"],
        builtins: &[],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B18",
        title: "Language server",
        base: 3851,
        prior_dims: &[17, 21],
        claimed_new_dims: &[8, 11, 14, 16, 19, 22, 24, 25, 31, 42, 45, 48],
        refs: &[
            (
                8,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                11,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                14,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                16,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                19,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "Language server: initialize",
            ),
            (
                24,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                ".github/workflows/ci.yml",
                "Language server: initialize",
            ),
            (
                42,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (
                45,
                "crates/rm-script/src/pack_lsp.rs",
                "positions_round_trip_with_bangla_and_emoji",
            ),
            (48, ".github/workflows/ci.yml", "hoverProvider"),
        ],
        commands: &["script_diagnostics"],
        builtins: &["lint_quick_fixes", "format_source"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B19",
        title: "Testing framework",
        base: 3901,
        prior_dims: &[21, 23, 24],
        claimed_new_dims: &[15, 16, 22, 25, 28, 31, 48, 49],
        refs: &[
            (
                15,
                "crates/rm-script/src/pack_debug.rs",
                "testing_framework_model",
            ),
            (
                16,
                "crates/rm-script/src/pack_debug.rs",
                "testing_framework_model",
            ),
            (
                22,
                ".github/workflows/ci.yml",
                "script test examples/scripts/runtime-test.rms",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (28, "examples/scripts/runtime-test.rms", "assert"),
            (
                31,
                ".github/workflows/ci.yml",
                "script test examples/scripts/runtime-test.rms",
            ),
            (
                48,
                ".github/workflows/ci.yml",
                "script test examples/scripts/runtime-test.rms",
            ),
            (
                49,
                "crates/rm-script/src/pack_debug.rs",
                "testing_framework_model",
            ),
        ],
        commands: &["script_run", "script_diagnostics"],
        builtins: &["assert_approx", "compare_golden"],
        doc: "docs/RMSCRIPT.md",
    },
    Evidence2Entry {
        workstream: "B20",
        title: "Language evolution and compatibility",
        base: 3951,
        prior_dims: &[20, 21, 45, 46],
        claimed_new_dims: &[11, 16, 22, 25, 31],
        refs: &[
            (
                11,
                "crates/rm-script/src/pack_sandbox.rs",
                "evolution_discipline",
            ),
            (
                16,
                "crates/rm-script/src/pack_sandbox.rs",
                "evolution_discipline",
            ),
            (
                22,
                "crates/rm-session/src/registry.rs",
                "script_pack_compile_inspect",
            ),
            (25, ".github/workflows/ci.yml", "cargo test --workspace"),
            (
                31,
                "crates/rm-session/src/registry.rs",
                "script_pack_compile_inspect",
            ),
        ],
        commands: &["script_pack_compile_inspect"],
        builtins: &["script_compatibility", "edition_features"],
        doc: "docs/RMSCRIPT.md",
    },
];

/// RM cell id for a workstream base + dimension number.
pub fn rm_id2(base: u32, dim: u8) -> u32 {
    base + u32::from(dim) - 1
}

/// Explicit newly claimed RM cell ids for one entry, ascending.
pub fn claimed_rm_ids2(entry: &Evidence2Entry) -> Vec<u32> {
    entry
        .claimed_new_dims
        .iter()
        .map(|dim| rm_id2(entry.base, *dim))
        .collect()
}

/// Total newly claimed cells across domains A+B in this slice.
pub fn total_claimed_new2() -> usize {
    EVIDENCE2_AB.iter().map(|e| e.claimed_new_dims.len()).sum()
}

/// Look up one workstream entry by id (e.g. `"B12"`).
pub fn evidence2_for(workstream: &str) -> Option<&'static Evidence2Entry> {
    EVIDENCE2_AB.iter().find(|e| e.workstream == workstream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_forty_workstreams_in_order() {
        assert_eq!(EVIDENCE2_AB.len(), 40);
        assert_eq!(EVIDENCE2_AB[0].workstream, "A01");
        assert_eq!(EVIDENCE2_AB[19].workstream, "A20");
        assert_eq!(EVIDENCE2_AB[20].workstream, "B01");
        assert_eq!(EVIDENCE2_AB[39].workstream, "B20");
        assert_eq!(EVIDENCE2_DIMS.len(), 36);
        for (index, entry) in EVIDENCE2_AB.iter().enumerate() {
            let expected_base = if index < 20 {
                2001 + (index as u32) * 50
            } else {
                3001 + ((index - 20) as u32) * 50
            };
            assert_eq!(entry.base, expected_base, "{}", entry.workstream);
        }
    }

    #[test]
    fn claimed_cells_explicit_disjoint_and_ref_backed() {
        assert_eq!(total_claimed_new2(), 285);
        let mut all_ids: Vec<u32> = EVIDENCE2_AB.iter().flat_map(claimed_rm_ids2).collect();
        let count = all_ids.len();
        all_ids.sort_unstable();
        all_ids.dedup();
        assert_eq!(all_ids.len(), count, "duplicate claimed RM cell");
        for entry in EVIDENCE2_AB {
            for dim in entry.claimed_new_dims {
                assert!(EVIDENCE2_DIMS.contains(dim), "{} D{dim}", entry.workstream);
                assert!(
                    !entry.prior_dims.contains(dim),
                    "{} D{dim} double claim",
                    entry.workstream
                );
                assert!(
                    entry.refs.iter().any(|(d, _, _)| d == dim),
                    "{} D{dim} claimed with no concrete ref",
                    entry.workstream
                );
            }
            for (dim, path, symbol) in entry.refs {
                assert!(
                    entry.claimed_new_dims.contains(dim),
                    "{} ref for unclaimed D{dim}",
                    entry.workstream
                );
                assert!(!path.is_empty() && !symbol.is_empty());
            }
        }
    }

    #[test]
    fn rm_id_math_matches_plan3_ranges() {
        assert_eq!(rm_id2(2001, 8), 2008);
        assert_eq!(rm_id2(2001, 49), 2049);
        assert_eq!(rm_id2(3951, 49), 3999);
        let b12 = evidence2_for("B12").expect("B12 entry");
        assert!(claimed_rm_ids2(b12).contains(&3588), "B12 D38");
        assert!(evidence2_for("C01").is_none());
    }
}
