//! Phase E writer 1: per-workstream evidence catalog for domains
//! A (agentic studio) and B (RMScript), dimensions
//! D01/D02/D03/D09/D10/D26/D27/D50. Companion docs:
//! `docs/mega/e-ab-evidence.md` (prose evidence) and
//! `docs/mega/e-ab-cells.md` (explicit claimed cells).
//!
//! `prior_dims` are dimensions already claimed in
//! `docs/mega/agent-cells.md` / `script-cells.md` and counted in
//! Phase B; `claimed_new_dims` must stay disjoint from them
//! (enforced in `evidence_ab_validate`). Command/builtin/error
//! names are host bindings validated against the live registry,
//! builtin catalog and error-code registry — not free text.

/// One workstream's evidence entry (domains A+B only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceEntry {
    /// Workstream id, e.g. `"A01"` or `"B12"`.
    pub workstream: &'static str,
    /// Workstream title from `analysis/plan-3/01|02`.
    pub title: &'static str,
    /// First RM cell of the workstream (dimension Dxx is
    /// `base + xx - 1`).
    pub base: u32,
    /// Dimensions in this slice already counted in Phase B.
    pub prior_dims: &'static [u8],
    /// Dimensions newly claimed by the Phase E evidence doc.
    pub claimed_new_dims: &'static [u8],
    /// Real `COMMAND_REGISTRY` names the tutorial/runbook uses.
    pub commands: &'static [&'static str],
    /// Real `all_builtin_names()` names the tutorial uses.
    pub builtins: &'static [&'static str],
    /// Stable error codes: session `ERROR_CODES` spellings,
    /// `agent.*` code() strings, or RMS diagnostic codes.
    pub error_codes: &'static [&'static str],
    /// Real type/constant names backing D02 (documentation
    /// binding; version constants are checked in validate).
    pub schema_refs: &'static [&'static str],
    /// True only when D27 is claimed with a runnable tutorial.
    pub tutorial_runnable: bool,
}

/// Dimensions covered by this evidence slice.
pub const EVIDENCE_DIMS: &[u8] = &[1, 2, 3, 9, 10, 26, 27, 50];

/// All 40 workstreams, A01..A20 then B01..B20, in order.
pub const EVIDENCE_AB: &[EvidenceEntry] = &[
    EvidenceEntry {
        workstream: "A01",
        title: "Agent skill routing and discovery",
        base: 2001,
        prior_dims: &[1, 2, 3, 9, 10, 26],
        claimed_new_dims: &[27, 50],
        commands: &[
            "command_registry",
            "agent_plan_inspect",
            "agent_skill_apply",
        ],
        builtins: &[],
        error_codes: &["unknown_tool"],
        schema_refs: &[
            "agent_routing::SkillDescriptor",
            "AGENT_SKILL_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A02",
        title: "Natural-language production intent",
        base: 2051,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[27, 50],
        commands: &["agent_intent_inspect"],
        builtins: &[],
        error_codes: &["invalid_argument"],
        schema_refs: &[
            "agent_intent::ProductionIntent",
            "AGENT_INTENT_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A03",
        title: "Agent planning and decomposition",
        base: 2101,
        prior_dims: &[1, 2, 3, 9, 10, 26],
        claimed_new_dims: &[27, 50],
        commands: &["agent_plan_inspect", "agent_plan_apply"],
        builtins: &[],
        error_codes: &["validation_failed"],
        schema_refs: &["agent_planning::TaskPlan", "AGENT_PLAN_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A04",
        title: "Typed command synthesis",
        base: 2151,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["command_registry", "edit_apply", "edit_apply_batch"],
        builtins: &[],
        error_codes: &[
            "unknown_tool",
            "capability_denied",
            "path_outside_workspace",
        ],
        schema_refs: &["agent_commands::ToolSpec", "AGENT_COMMAND_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A05",
        title: "RMScript generation and repair",
        base: 2201,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &[
            "agent_script_lint_inspect",
            "script_diagnostics",
            "script_run",
        ],
        builtins: &[],
        error_codes: &["script_error", "parse_error"],
        schema_refs: &[
            "agent_commands::ScriptDiagnostic",
            "AGENT_COMMAND_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A06",
        title: "Visual grounding and reference analysis",
        base: 2251,
        prior_dims: &[1, 2, 26],
        claimed_new_dims: &[9, 50],
        commands: &["preview_frame", "frame_compare"],
        builtins: &[],
        error_codes: &[],
        schema_refs: &[
            "agent_grounding::ReferenceConstraint",
            "AGENT_GROUNDING_SCHEMA_VERSION",
        ],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "A07",
        title: "Scene inspection and reasoning",
        base: 2301,
        prior_dims: &[1, 2, 3, 9, 10, 26],
        claimed_new_dims: &[27, 50],
        commands: &["scene_nodes", "scene_summary", "node_query", "node_bounds"],
        builtins: &[],
        error_codes: &[
            "world_duplicate_uid",
            "world_broken_reference",
            "world_cycle",
        ],
        schema_refs: &[
            "agent_grounding::SceneNodeInfo",
            "AGENT_GROUNDING_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A08",
        title: "Rig and animation reasoning",
        base: 2351,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["rig_state", "rig_validate", "rig_inspect"],
        builtins: &["rig_health", "rig_state"],
        error_codes: &[],
        schema_refs: &[
            "agent_grounding::BoneInfo",
            "AGENT_GROUNDING_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A09",
        title: "Preview critique and iteration",
        base: 2401,
        prior_dims: &[1, 2, 9, 26],
        claimed_new_dims: &[27, 50],
        commands: &["preview_frame", "frame_compare", "visual_validate"],
        builtins: &["visual_validate"],
        error_codes: &[],
        schema_refs: &[
            "agent_critique::PreviewMetrics",
            "AGENT_CRITIQUE_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A10",
        title: "Multi-agent coordination",
        base: 2451,
        prior_dims: &[1, 2, 26],
        claimed_new_dims: &[3, 9, 10, 27, 50],
        commands: &["viewport_agent_presence", "job_events"],
        builtins: &[],
        error_codes: &["conflict"],
        schema_refs: &[
            "agent_coordination::WorkLease",
            "AGENT_COORDINATION_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A11",
        title: "Agent memory and session continuity",
        base: 2501,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 50],
        commands: &["project_state"],
        builtins: &[],
        error_codes: &["journal_corrupt"],
        schema_refs: &[
            "agent_coordination::AgentCheckpoint",
            "AGENT_COORDINATION_SCHEMA_VERSION",
        ],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "A12",
        title: "Human approval and intervention",
        base: 2551,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["approvals_list", "approval_set", "project_diff"],
        builtins: &[],
        error_codes: &["approval_required"],
        schema_refs: &[
            "agent_approval::ApprovalRequest",
            "AGENT_APPROVAL_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A13",
        title: "Agent safety and prompt-injection defense",
        base: 2601,
        prior_dims: &[1, 2, 9, 10, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["agent_safety_inspect"],
        builtins: &[],
        error_codes: &["capability_denied"],
        schema_refs: &["agent_safety::SafetyScan", "AGENT_SAFETY_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A14",
        title: "Agent evaluation and benchmarks",
        base: 2651,
        prior_dims: &[1, 2, 26],
        claimed_new_dims: &[3, 9, 50],
        commands: &["proof_claim_inspect"],
        builtins: &[],
        error_codes: &[],
        schema_refs: &["agent_eval::EvalResult", "AGENT_EVAL_SCHEMA_VERSION"],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "A15",
        title: "Agent tool observability",
        base: 2701,
        prior_dims: &[1, 2, 26],
        claimed_new_dims: &[3, 9, 27, 50],
        commands: &["job_events", "job_status", "command_registry"],
        builtins: &[],
        error_codes: &["audit_log_unwritable"],
        schema_refs: &["agent_eval::ToolSpan", "AGENT_EVAL_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A16",
        title: "Autonomous QA and regression triage",
        base: 2751,
        prior_dims: &[1, 2, 9, 26],
        claimed_new_dims: &[27, 50],
        commands: &["project_validate", "visual_validate"],
        builtins: &["validate", "visual_validate"],
        error_codes: &[],
        schema_refs: &[
            "agent_critique::QaObservation",
            "AGENT_CRITIQUE_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A17",
        title: "Agent-driven asset research and licensing",
        base: 2801,
        prior_dims: &[1, 2, 9, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["asset_list", "asset_credits", "asset_preflight"],
        builtins: &[],
        error_codes: &["asset_error"],
        schema_refs: &["agent_eval::AssetCandidate", "AGENT_EVAL_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A18",
        title: "Agent-driven production scheduling",
        base: 2851,
        prior_dims: &[1, 2, 9, 26],
        claimed_new_dims: &[3, 27, 50],
        commands: &["agent_plan_inspect", "agent_plan_apply"],
        builtins: &[],
        error_codes: &["validation_failed"],
        schema_refs: &["agent_planning::BudgetReport", "AGENT_PLAN_SCHEMA_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "A19",
        title: "Agent handoff and documentation",
        base: 2901,
        prior_dims: &[1, 2, 26],
        claimed_new_dims: &[9, 50],
        commands: &["project_state", "job_status"],
        builtins: &[],
        error_codes: &[],
        schema_refs: &["agent_eval::HandoffState", "AGENT_EVAL_SCHEMA_VERSION"],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "A20",
        title: "Agent marketplace and skill packaging",
        base: 2951,
        prior_dims: &[1, 2, 3, 9, 10, 26],
        claimed_new_dims: &[27, 50],
        commands: &["templates_list", "agent_skill_apply"],
        builtins: &[],
        error_codes: &["unknown_tool"],
        schema_refs: &[
            "agent_routing::SkillPackageManifest",
            "AGENT_SKILL_SCHEMA_VERSION",
        ],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B01",
        title: "Language grammar",
        base: 3001,
        prior_dims: &[1, 2, 10, 26],
        claimed_new_dims: &[3, 9, 27, 50],
        commands: &["script_pack_names_inspect", "script_diagnostics"],
        builtins: &["is_keyword", "is_valid_identifier"],
        error_codes: &["parse_error"],
        schema_refs: &["pack_types::Production", "LANGUAGE_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B02",
        title: "Type system",
        base: 3051,
        prior_dims: &[2, 3, 9, 10],
        claimed_new_dims: &[1, 26, 27, 50],
        commands: &["script_pack_builtins_inspect", "script_diagnostics"],
        builtins: &["diagnostic_catalog", "diagnostic_info"],
        error_codes: &["script_error"],
        schema_refs: &["pack_types::Type", "pack_types::Unit"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B03",
        title: "Standard library",
        base: 3101,
        prior_dims: &[2, 26],
        claimed_new_dims: &[1, 3, 9, 27, 50],
        commands: &["script_run", "script_pack_builtins_inspect"],
        builtins: &["remap", "smootherstep", "vec3_add", "assert"],
        error_codes: &[],
        schema_refs: &["pack_stdlib::stdlib_modules", "STDLIB_VERSION"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B04",
        title: "Scene API",
        base: 3151,
        prior_dims: &[3, 9],
        claimed_new_dims: &[1, 2, 10, 26, 27, 50],
        commands: &["script_run", "scene_summary", "project_validate"],
        builtins: &["add_scene", "add_object", "validate_id", "set_camera"],
        error_codes: &[
            "validation_failed",
            "world_duplicate_uid",
            "world_broken_reference",
        ],
        schema_refs: &["pack_scene::SceneBuilder", "pack_scene::EditRecord"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B05",
        title: "Animation API",
        base: 3201,
        prior_dims: &[2],
        claimed_new_dims: &[1, 3, 9, 26, 27, 50],
        commands: &["animation_state", "script_run"],
        builtins: &[
            "curve_sample",
            "state_machine_tick",
            "anim_track",
            "state_machine",
        ],
        error_codes: &[],
        schema_refs: &["pack_scene::Curve", "pack_scene::StateMachine"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B06",
        title: "Rigging API",
        base: 3251,
        prior_dims: &[2, 9],
        claimed_new_dims: &[1, 3, 26, 27, 50],
        commands: &["rig_validate", "rig_set"],
        builtins: &["two_bone_ik", "skin_weight_problems", "set_rig"],
        error_codes: &[],
        schema_refs: &["pack_scene::RigBuilder", "pack_scene::Pose"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B07",
        title: "Asset API",
        base: 3301,
        prior_dims: &[3, 9],
        claimed_new_dims: &[1, 2, 10, 26, 27, 50],
        commands: &["asset_list", "asset_preflight", "asset_credits"],
        builtins: &["asset_kind_for", "asset_preflight", "asset_report"],
        error_codes: &["asset_error"],
        schema_refs: &["pack_scene::AssetRef", "pack_scene::AssetKind"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B08",
        title: "UI and editor API",
        base: 3351,
        prior_dims: &[],
        claimed_new_dims: &[1, 2, 3, 9, 26, 50],
        commands: &["plugins_list"],
        builtins: &[],
        error_codes: &["capability_denied"],
        schema_refs: &["pack_reactive::ExtensionManifest"],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "B09",
        title: "Reactive state",
        base: 3401,
        prior_dims: &[2],
        claimed_new_dims: &[1, 3, 9, 26, 50],
        commands: &["script_run"],
        builtins: &[],
        error_codes: &[],
        schema_refs: &["pack_reactive::ReactiveGraph"],
        tutorial_runnable: false,
    },
    EvidenceEntry {
        workstream: "B10",
        title: "Event system",
        base: 3451,
        prior_dims: &[2],
        claimed_new_dims: &[1, 3, 9, 26, 27, 50],
        commands: &["animation_state", "script_run"],
        builtins: &["anim_event", "state_machine"],
        error_codes: &[],
        schema_refs: &["pack_reactive::EventQueue", "pack_reactive::Subscriptions"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B11",
        title: "Deterministic scheduler",
        base: 3501,
        prior_dims: &[2],
        claimed_new_dims: &[1, 3, 9, 26, 27, 50],
        commands: &["script_run"],
        builtins: &["frames", "seconds_of", "at", "over"],
        error_codes: &[],
        schema_refs: &["pack_reactive::Scheduler", "pack_reactive::FixedStepper"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B12",
        title: "Sandbox and capabilities",
        base: 3551,
        prior_dims: &[9],
        claimed_new_dims: &[1, 2, 3, 10, 26, 27, 50],
        commands: &["script_pack_sandbox_apply", "script_run"],
        builtins: &["capability_check", "validate"],
        error_codes: &["capability_denied"],
        schema_refs: &["pack_sandbox::GrantSet", "pack_sandbox::BudgetTracker"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B13",
        title: "Package manager",
        base: 3601,
        prior_dims: &[3],
        claimed_new_dims: &[1, 2, 9, 26, 27, 50],
        commands: &["script_diagnostics"],
        builtins: &["semver_parse", "import"],
        error_codes: &[],
        schema_refs: &["package::PackageManifest", "package::Lockfile"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B14",
        title: "Compiler optimization",
        base: 3651,
        prior_dims: &[],
        claimed_new_dims: &[1, 9, 26, 27, 50],
        commands: &["script_compile", "script_pack_compile_inspect"],
        builtins: &["is_pure_builtin"],
        error_codes: &[],
        schema_refs: &["pack_compiler::Expr", "pack_compiler::OptStats"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B15",
        title: "VM performance",
        base: 3701,
        prior_dims: &[],
        claimed_new_dims: &[1, 9, 26, 27, 50],
        commands: &["script_run"],
        builtins: &[],
        error_codes: &["timeout"],
        schema_refs: &["pack_compiler::CostModel", "vm::Profile"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B16",
        title: "Debugger",
        base: 3751,
        prior_dims: &[],
        claimed_new_dims: &[1, 2, 3, 9, 26, 27, 50],
        commands: &[
            "script_debug_start",
            "script_debug_state",
            "script_debug_watch",
            "script_debug_step",
            "script_debug_stop",
        ],
        builtins: &[],
        error_codes: &["script_error", "not_found"],
        schema_refs: &["debug::DebugSession", "pack_debug::BreakpointSet"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B17",
        title: "Profiler",
        base: 3801,
        prior_dims: &[],
        claimed_new_dims: &[1, 9, 26, 27, 50],
        commands: &["script_run"],
        builtins: &[],
        error_codes: &[],
        schema_refs: &["pack_debug::Profiler", "vm::Profile"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B18",
        title: "Language server",
        base: 3851,
        prior_dims: &[10, 26],
        claimed_new_dims: &[1, 3, 9, 27, 50],
        commands: &["script_diagnostics"],
        builtins: &["lint_quick_fixes", "format_source"],
        error_codes: &["parse_error", "script_error"],
        schema_refs: &["analysis::Diagnostic", "pack_lsp::Position"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B19",
        title: "Testing framework",
        base: 3901,
        prior_dims: &[],
        claimed_new_dims: &[1, 3, 9, 26, 27, 50],
        commands: &["script_run", "script_diagnostics"],
        builtins: &["assert", "assert_approx", "compare_golden"],
        error_codes: &[],
        schema_refs: &["pack_debug::TestCase", "pack_debug::TestReport"],
        tutorial_runnable: true,
    },
    EvidenceEntry {
        workstream: "B20",
        title: "Language evolution and compatibility",
        base: 3951,
        prior_dims: &[],
        claimed_new_dims: &[1, 2, 3, 9, 26, 27, 50],
        commands: &["script_pack_compile_inspect"],
        builtins: &["script_compatibility", "edition_features"],
        error_codes: &[],
        schema_refs: &["LANGUAGE_VERSION", "STDLIB_VERSION", "BYTECODE_VERSION"],
        tutorial_runnable: true,
    },
];

/// RM cell id for a workstream base + dimension number.
pub fn rm_id(base: u32, dim: u8) -> u32 {
    base + u32::from(dim) - 1
}

/// Explicit newly claimed RM cell ids for one entry, ascending.
pub fn claimed_rm_ids(entry: &EvidenceEntry) -> Vec<u32> {
    entry
        .claimed_new_dims
        .iter()
        .map(|dim| rm_id(entry.base, *dim))
        .collect()
}

/// Total newly claimed cells across domains A+B in this slice.
pub fn total_claimed_new() -> usize {
    EVIDENCE_AB.iter().map(|e| e.claimed_new_dims.len()).sum()
}

/// Look up one workstream entry by id (e.g. `"B12"`).
pub fn evidence_for(workstream: &str) -> Option<&'static EvidenceEntry> {
    EVIDENCE_AB.iter().find(|e| e.workstream == workstream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_forty_workstreams_in_order() {
        assert_eq!(EVIDENCE_AB.len(), 40);
        assert_eq!(EVIDENCE_AB[0].workstream, "A01");
        assert_eq!(EVIDENCE_AB[19].workstream, "A20");
        assert_eq!(EVIDENCE_AB[20].workstream, "B01");
        assert_eq!(EVIDENCE_AB[39].workstream, "B20");
        for (index, entry) in EVIDENCE_AB.iter().enumerate() {
            let expected_base = if index < 20 {
                2001 + (index as u32) * 50
            } else {
                3001 + ((index - 20) as u32) * 50
            };
            assert_eq!(entry.base, expected_base, "{}", entry.workstream);
        }
    }

    #[test]
    fn claimed_cells_are_explicit_and_disjoint_from_prior() {
        assert_eq!(total_claimed_new(), 165);
        let mut all_ids: Vec<u32> = EVIDENCE_AB.iter().flat_map(claimed_rm_ids).collect();
        let count = all_ids.len();
        all_ids.sort_unstable();
        all_ids.dedup();
        assert_eq!(all_ids.len(), count, "duplicate claimed RM cell");
        for entry in EVIDENCE_AB {
            for dim in entry.claimed_new_dims {
                assert!(EVIDENCE_DIMS.contains(dim), "{} D{dim}", entry.workstream);
                assert!(
                    !entry.prior_dims.contains(dim),
                    "{} D{dim} double claim",
                    entry.workstream
                );
            }
            assert_eq!(
                entry.tutorial_runnable,
                entry.claimed_new_dims.contains(&27),
                "{}",
                entry.workstream
            );
        }
    }

    #[test]
    fn rm_id_math_matches_plan3_ranges() {
        assert_eq!(rm_id(2001, 1), 2001);
        assert_eq!(rm_id(2001, 50), 2050);
        assert_eq!(rm_id(3951, 50), 4000);
        let b12 = evidence_for("B12").expect("B12 entry");
        assert!(claimed_rm_ids(b12).contains(&3600), "B12 D50");
        assert!(evidence_for("C01").is_none());
    }
}
