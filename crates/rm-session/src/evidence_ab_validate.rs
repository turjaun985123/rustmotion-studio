//! Phase E writer 1: validators tying the A+B evidence catalog
//! (`evidence_ab_catalog`, prose in `docs/mega/e-ab-evidence.md`)
//! to real host bindings, so a claimed cell cannot cite a command,
//! builtin, error code or schema version that does not exist:
//!
//! - commands against `crate::COMMAND_REGISTRY` (session/MCP/CLI
//!   single source of truth),
//! - builtins against `rm_script::all_builtin_names()` (core +
//!   69 pack builtins),
//! - session error codes against `crate::ERROR_CODES`, `agent.*`
//!   codes against the known `code()` spellings, RMS codes
//!   against `rm_script::pack_types::diagnostic_catalog()`,
//! - schema versions against the live `AGENT_*_SCHEMA_VERSION`
//!   constants and RMScript language/stdlib/bytecode versions,
//! - skill identity against `agent_routing::builtin_catalog()`
//!   workstream tags (A01..A20 only).
//!
//! Validation returns issue strings instead of panicking so an
//! integrator/CI gate can report every drift at once.

use std::collections::BTreeSet;

use crate::agent_approval::AGENT_APPROVAL_SCHEMA_VERSION;
use crate::agent_commands::AGENT_COMMAND_SCHEMA_VERSION;
use crate::agent_coordination::AGENT_COORDINATION_SCHEMA_VERSION;
use crate::agent_critique::AGENT_CRITIQUE_SCHEMA_VERSION;
use crate::agent_eval::AGENT_EVAL_SCHEMA_VERSION;
use crate::agent_grounding::AGENT_GROUNDING_SCHEMA_VERSION;
use crate::agent_intent::AGENT_INTENT_SCHEMA_VERSION;
use crate::agent_planning::AGENT_PLAN_SCHEMA_VERSION;
use crate::agent_routing::{builtin_catalog, AGENT_SKILL_SCHEMA_VERSION};
use crate::agent_safety::AGENT_SAFETY_SCHEMA_VERSION;
use crate::evidence_ab_catalog::{EvidenceEntry, EVIDENCE_AB, EVIDENCE_DIMS};
use crate::{COMMAND_REGISTRY, ERROR_CODES};

/// `agent.*` stable code spellings emitted by agent-pack
/// `code()` methods and `RigIssue` construction. Kept explicit
/// so renaming a code in its owning module breaks this gate
/// until the evidence doc is updated in the same change.
pub const KNOWN_AGENT_CODES: &[&str] = &[
    "agent.approval_expired",
    "agent.approval_not_pending",
    "agent.bone_self_parent",
    "agent.checkpoint_empty_goal",
    "agent.checkpoint_overlapping_tasks",
    "agent.checkpoint_schema_mismatch",
    "agent.checkpoint_state_mismatch",
    "agent.duplicate_bone",
    "agent.duplicate_task_id",
    "agent.duplicate_uid",
    "agent.empty_plan",
    "agent.empty_rig",
    "agent.invalid_bone_length",
    "agent.invalid_joint_angle",
    "agent.invalid_task_id",
    "agent.invalid_weight",
    "agent.inverted_joint_limit",
    "agent.joint_limit_exceeded",
    "agent.lease_held_by_other",
    "agent.lease_invalid_duration",
    "agent.lease_not_holder",
    "agent.plan_cycle",
    "agent.plan_too_large",
    "agent.rig_no_root",
    "agent.scene_cycle",
    "agent.self_dependency",
    "agent.unknown_bone_parent",
    "agent.unknown_dependency",
    "agent.unknown_joint",
    "agent.unknown_parent",
    "agent.unknown_uid",
];

/// Live schema/language versions the evidence doc cites. A bump
/// in any owning module must update the evidence in the same
/// change; this function is the single place that reads them.
pub fn host_schema_versions() -> Vec<(&'static str, String)> {
    vec![
        (
            "AGENT_SKILL_SCHEMA_VERSION",
            AGENT_SKILL_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_INTENT_SCHEMA_VERSION",
            AGENT_INTENT_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_PLAN_SCHEMA_VERSION",
            AGENT_PLAN_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_COMMAND_SCHEMA_VERSION",
            AGENT_COMMAND_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_GROUNDING_SCHEMA_VERSION",
            AGENT_GROUNDING_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_CRITIQUE_SCHEMA_VERSION",
            AGENT_CRITIQUE_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_COORDINATION_SCHEMA_VERSION",
            AGENT_COORDINATION_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_APPROVAL_SCHEMA_VERSION",
            AGENT_APPROVAL_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_SAFETY_SCHEMA_VERSION",
            AGENT_SAFETY_SCHEMA_VERSION.to_string(),
        ),
        (
            "AGENT_EVAL_SCHEMA_VERSION",
            AGENT_EVAL_SCHEMA_VERSION.to_string(),
        ),
        ("LANGUAGE_VERSION", rm_script::LANGUAGE_VERSION.to_string()),
        ("STDLIB_VERSION", rm_script::STDLIB_VERSION.to_string()),
        ("BYTECODE_VERSION", rm_script::BYTECODE_VERSION.to_string()),
    ]
}

/// Counts of live host bindings, for integrator/CI reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostBindingSummary {
    /// Entries in `COMMAND_REGISTRY`.
    pub registry_commands: usize,
    /// Names in `rm_script::all_builtin_names()`.
    pub builtins: usize,
    /// Entries in `ERROR_CODES`.
    pub session_error_codes: usize,
    /// Entries in the RMS diagnostic catalog.
    pub diagnostic_codes: usize,
    /// Skills in `agent_routing::builtin_catalog()`.
    pub builtin_skills: usize,
}

/// Measure the live host bindings (no cached numbers).
pub fn host_binding_summary() -> HostBindingSummary {
    HostBindingSummary {
        registry_commands: COMMAND_REGISTRY.len(),
        builtins: rm_script::all_builtin_names().len(),
        session_error_codes: ERROR_CODES.len(),
        diagnostic_codes: rm_script::pack_types::diagnostic_catalog().len(),
        builtin_skills: builtin_catalog().len(),
    }
}

fn is_known_error_code(code: &str) -> bool {
    if ERROR_CODES.iter().any(|info| info.code == code) {
        return true;
    }
    if KNOWN_AGENT_CODES.contains(&code) {
        return true;
    }
    rm_script::pack_types::diagnostic_catalog()
        .iter()
        .any(|info| info.code == code)
}

/// Validate one evidence entry against the live host bindings.
/// Returns every issue found; empty means the entry's claimed
/// cells cite only real commands/builtins/codes and do not
/// double-claim a Phase B dimension.
pub fn validate_entry(entry: &EvidenceEntry) -> Vec<String> {
    let mut issues = Vec::new();
    let ws = entry.workstream;
    if entry.title.is_empty() {
        issues.push(format!("{ws}: empty title"));
    }
    if entry.schema_refs.is_empty() {
        issues.push(format!("{ws}: no schema refs for D02 evidence"));
    }
    let mut seen_dims = BTreeSet::new();
    for dim in entry.claimed_new_dims {
        if !EVIDENCE_DIMS.contains(dim) {
            issues.push(format!("{ws}: D{dim:02} outside evidence slice"));
        }
        if entry.prior_dims.contains(dim) {
            issues.push(format!("{ws}: D{dim:02} double-claims a Phase B cell"));
        }
        if !seen_dims.insert(*dim) {
            issues.push(format!("{ws}: D{dim:02} claimed twice"));
        }
    }
    for dim in entry.prior_dims {
        if !EVIDENCE_DIMS.contains(dim) {
            issues.push(format!("{ws}: prior D{dim:02} outside evidence slice"));
        }
    }
    if entry.tutorial_runnable != entry.claimed_new_dims.contains(&27) {
        issues.push(format!("{ws}: tutorial_runnable disagrees with D27 claim"));
    }
    if entry.tutorial_runnable && entry.commands.is_empty() && entry.builtins.is_empty() {
        issues.push(format!("{ws}: D27 claimed with no runnable host binding"));
    }
    if entry.claimed_new_dims.contains(&10) && entry.error_codes.is_empty() {
        issues.push(format!("{ws}: D10 claimed with no stable error code"));
    }
    for command in entry.commands {
        if !COMMAND_REGISTRY.iter().any(|info| info.name == *command) {
            issues.push(format!("{ws}: unknown registry command {command}"));
        }
    }
    let builtins = rm_script::all_builtin_names();
    for builtin in entry.builtins {
        if !builtins.contains(builtin) {
            issues.push(format!("{ws}: unknown RMScript builtin {builtin}"));
        }
    }
    for code in entry.error_codes {
        if !is_known_error_code(code) {
            issues.push(format!("{ws}: unknown stable error code {code}"));
        }
    }
    issues
}

/// Validate the whole A+B catalog plus cross-entry invariants:
/// 40 workstreams, unique ids/bases, no duplicate claimed RM
/// cell, schema versions at the documented values, and builtin
/// skill workstream tags inside domain A.
pub fn validate_catalog() -> Vec<String> {
    let mut issues = Vec::new();
    if EVIDENCE_AB.len() != 40 {
        issues.push(format!(
            "catalog has {} entries, expected 40",
            EVIDENCE_AB.len()
        ));
    }
    let mut ids = BTreeSet::new();
    let mut bases = BTreeSet::new();
    let mut cells = BTreeSet::new();
    for entry in EVIDENCE_AB {
        if !ids.insert(entry.workstream) {
            issues.push(format!("duplicate workstream {}", entry.workstream));
        }
        if !bases.insert(entry.base) {
            issues.push(format!(
                "duplicate base {} ({})",
                entry.base, entry.workstream
            ));
        }
        for dim in entry.claimed_new_dims {
            let cell = crate::evidence_ab_catalog::rm_id(entry.base, *dim);
            if !cells.insert(cell) {
                issues.push(format!("duplicate claimed RM cell {cell}"));
            }
        }
        issues.extend(validate_entry(entry));
    }
    for (name, version) in host_schema_versions() {
        let expected = if name.starts_with("AGENT_") {
            "1"
        } else {
            "1.0"
        };
        // BYTECODE_VERSION is numeric and versioned independently;
        // only require it to be present and non-zero.
        if name == "BYTECODE_VERSION" {
            if version == "0" || version.is_empty() {
                issues.push(format!("{name} is {version}, expected non-zero"));
            }
        } else if version != expected {
            issues.push(format!("{name} is {version}, evidence doc says {expected}"));
        }
    }
    for skill in builtin_catalog() {
        for tag in &skill.workstreams {
            let known = EVIDENCE_AB
                .iter()
                .any(|entry| entry.workstream == tag.as_str() && tag.starts_with('A'));
            if !known {
                issues.push(format!("skill {} tags unknown workstream {tag}", skill.id));
            }
        }
        if skill.id.is_empty() {
            issues.push("builtin skill with empty id".to_string());
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence_ab_catalog::evidence_for;

    #[test]
    fn catalog_validates_against_live_host_bindings() {
        let issues = validate_catalog();
        assert!(issues.is_empty(), "evidence drift: {issues:?}");
    }

    #[test]
    fn host_bindings_are_real_and_nonempty() {
        let summary = host_binding_summary();
        assert!(summary.registry_commands >= 257, "{summary:?}");
        assert!(summary.builtins >= 236, "{summary:?}");
        assert!(summary.session_error_codes >= 40, "{summary:?}");
        assert_eq!(summary.diagnostic_codes, 16, "{summary:?}");
        assert!(summary.builtin_skills > 0, "{summary:?}");
        assert_eq!(host_schema_versions().len(), 13);
    }

    #[test]
    fn unknown_bindings_and_double_claims_are_rejected() {
        let mut bad = *evidence_for("A01").expect("A01 entry");
        bad.commands = &["agent_no_such_command"];
        bad.builtins = &["no_such_builtin"];
        bad.error_codes = &["agent.no_such_code"];
        bad.claimed_new_dims = &[1, 27, 27];
        let issues = validate_entry(&bad);
        assert!(
            issues
                .iter()
                .any(|i| i.contains("unknown registry command")),
            "{issues:?}"
        );
        assert!(
            issues
                .iter()
                .any(|i| i.contains("unknown RMScript builtin")),
            "{issues:?}"
        );
        assert!(
            issues
                .iter()
                .any(|i| i.contains("unknown stable error code")),
            "{issues:?}"
        );
        assert!(
            issues.iter().any(|i| i.contains("double-claims")),
            "{issues:?}"
        );
        assert!(
            issues.iter().any(|i| i.contains("claimed twice")),
            "{issues:?}"
        );
    }

    #[test]
    fn d27_and_d10_claims_require_bindings() {
        let mut bad = *evidence_for("B19").expect("B19 entry");
        bad.commands = &[];
        bad.builtins = &[];
        bad.error_codes = &[];
        bad.claimed_new_dims = &[10, 27];
        bad.tutorial_runnable = true;
        let issues = validate_entry(&bad);
        assert!(
            issues
                .iter()
                .any(|i| i.contains("no runnable host binding")),
            "{issues:?}"
        );
        assert!(
            issues.iter().any(|i| i.contains("no stable error code")),
            "{issues:?}"
        );
    }

    #[test]
    fn agent_and_rms_codes_resolve() {
        assert!(is_known_error_code("capability_denied"));
        assert!(is_known_error_code("agent.lease_held_by_other"));
        assert!(is_known_error_code("RMS001"));
        assert!(!is_known_error_code("RMS999"));
        assert!(!is_known_error_code("not_a_real_code"));
    }
    #[test]
    fn phase_e_evidence_doc_has_concrete_sections() {
        // D01/D26/D27 counting gate: the evidence doc must
        // carry a concrete section per workstream, and every
        // D27 claim in the catalog must be runnable-flagged
        // with real command/builtin refs (checked above
        // against the live registry/builtin catalog).
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let doc = std::fs::read_to_string(root.join("docs/mega/e-ab-evidence.md"))
            .expect("e-ab evidence doc");
        for entry in EVIDENCE_AB {
            assert!(doc.contains(entry.workstream), "{}", entry.workstream);
            if entry.claimed_new_dims.contains(&27) {
                assert!(entry.tutorial_runnable, "{}", entry.workstream);
                assert!(
                    !entry.commands.is_empty() || !entry.builtins.is_empty(),
                    "{} D27 without runnable refs",
                    entry.workstream
                );
            }
        }
    }
}
