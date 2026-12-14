//! Phase G writer 1 (A+B remaining): validators tying the
//! evidence catalog (`evidence3_ab_catalog`, prose in
//! `docs/mega/g-ab-evidence.md`, cells in
//! `docs/mega/g-ab-cells.md`) to live host bindings, the concrete
//! dimension models, and the docs:
//!
//! - prior (Phase B+F) / claimed (Phase G) / missing dimensions
//!   partition the 36-dimension slice exactly — no double claim,
//!   no silent gap;
//! - D32/D36/D42/D47 are never claimed by this phase;
//! - every claimed dimension maps to a concrete model symbol that
//!   occurs in `evidence3_ab_models.rs` or `evidence3_ab_hosts.rs`;
//! - commands against `crate::COMMAND_REGISTRY`, builtins against
//!   `rm_script::all_builtin_names()`, documentation path exists;
//! - host binding, tutorial execution, acceptance demo and proof
//!   manifest all succeed, and the seed golden hash matches;
//! - both docs name every workstream and every claimed RM cell.
//!
//! Validation returns issue strings instead of panicking so an
//! integrator/CI gate can report every drift at once.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::evidence3_ab_catalog::{rm_id3, Evidence3Entry, EVIDENCE3_AB, EVIDENCE3_DIMS};
use crate::evidence3_ab_hosts::{acceptance_demo, bind_host, proof_manifest, run_tutorial};
use crate::evidence3_ab_models::dim_model_symbol;
use crate::COMMAND_REGISTRY;

/// Dimensions this phase deliberately never claims: distributed
/// dispatch, telemetry transport, DCC exchange, release proof.
pub const NEVER_CLAIMED: &[u8] = &[32, 36, 42, 47];

/// Repo root, derived from this crate's manifest dir
/// (`crates/rm-session` -> repo root), as in the Phase E/F gates.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo_file(root: &Path, rel: &str) -> Option<String> {
    std::fs::read_to_string(root.join(rel)).ok()
}

/// Validate one catalog entry against live bindings, models and
/// the partition invariant.
pub fn validate_entry3(entry: &Evidence3Entry, root: &Path) -> Vec<String> {
    let mut issues = Vec::new();
    let ws = entry.workstream;
    if entry.title.is_empty() {
        issues.push(format!("{ws}: empty title"));
    }
    if read_repo_file(root, entry.doc).is_none() {
        issues.push(format!("{ws}: doc {} does not exist", entry.doc));
    }
    // Partition: prior + claimed + missing == slice, disjoint.
    let mut seen: BTreeSet<u8> = BTreeSet::new();
    for (label, dims) in [
        ("prior", entry.prior_dims),
        ("claimed", entry.claimed_new_dims),
        ("missing", entry.missing_dims),
    ] {
        for dim in dims {
            if !EVIDENCE3_DIMS.contains(dim) {
                issues.push(format!("{ws}: {label} D{dim:02} outside evidence slice"));
            }
            if !seen.insert(*dim) {
                issues.push(format!(
                    "{ws}: D{dim:02} appears twice across prior/claimed/missing"
                ));
            }
        }
    }
    for dim in EVIDENCE3_DIMS {
        if !seen.contains(dim) {
            issues.push(format!(
                "{ws}: D{dim:02} in neither prior, claimed nor missing"
            ));
        }
    }
    for dim in entry.claimed_new_dims {
        if NEVER_CLAIMED.contains(dim) {
            issues.push(format!(
                "{ws}: D{dim:02} must stay unclaimed in Phase G"
            ));
        }
        match dim_model_symbol(*dim) {
            None => issues.push(format!("{ws}: D{dim:02} claimed with no model symbol")),
            Some(symbol) => {
                let models = read_repo_file(
                    root,
                    "crates/rm-session/src/evidence3_ab_models.rs",
                )
                .unwrap_or_default();
                let hosts =
                    read_repo_file(root, "crates/rm-session/src/evidence3_ab_hosts.rs")
                        .unwrap_or_default();
                if !models.contains(symbol) && !hosts.contains(symbol) {
                    issues.push(format!(
                        "{ws}: D{dim:02} model symbol {symbol} absent from models/hosts"
                    ));
                }
            }
        }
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
    if let Err(err) = bind_host(entry) {
        issues.push(err);
    }
    match run_tutorial(entry) {
        Ok(report) => {
            if report.seed_hash != entry.golden_hash {
                issues.push(format!("{ws}: tutorial seed hash drift"));
            }
        }
        Err(err) => issues.push(err),
    }
    if let Err(err) = acceptance_demo(entry) {
        issues.push(err);
    }
    if let Err(err) = proof_manifest(entry) {
        issues.push(err);
    }
    issues
}

/// Validate the whole catalog plus cross-entry invariants:
/// 40 workstreams, unique ids/bases, no duplicate claimed cell,
/// and both docs naming every claimed cell.
pub fn validate_catalog3() -> Vec<String> {
    let root = repo_root();
    let mut issues = Vec::new();
    if EVIDENCE3_AB.len() != 40 {
        issues.push(format!(
            "catalog has {} entries, expected 40",
            EVIDENCE3_AB.len()
        ));
    }
    let evidence_doc =
        read_repo_file(&root, "docs/mega/g-ab-evidence.md").unwrap_or_default();
    let cells_doc = read_repo_file(&root, "docs/mega/g-ab-cells.md").unwrap_or_default();
    if evidence_doc.is_empty() {
        issues.push("docs/mega/g-ab-evidence.md missing or empty".to_string());
    }
    if cells_doc.is_empty() {
        issues.push("docs/mega/g-ab-cells.md missing or empty".to_string());
    }
    let mut ids = BTreeSet::new();
    let mut bases = BTreeSet::new();
    let mut cells = BTreeSet::new();
    for entry in EVIDENCE3_AB {
        if !ids.insert(entry.workstream) {
            issues.push(format!("duplicate workstream {}", entry.workstream));
        }
        if !bases.insert(entry.base) {
            issues.push(format!(
                "duplicate base {} ({})",
                entry.base, entry.workstream
            ));
        }
        if !evidence_doc.contains(entry.workstream) {
            issues.push(format!("{} absent from g-ab-evidence.md", entry.workstream));
        }
        if !cells_doc.contains(entry.workstream) {
            issues.push(format!("{} absent from g-ab-cells.md", entry.workstream));
        }
        for dim in entry.claimed_new_dims {
            let cell = rm_id3(entry.base, *dim);
            if !cells.insert(cell) {
                issues.push(format!("duplicate claimed RM cell {cell}"));
            }
            if !cells_doc.contains(&cell.to_string()) {
                issues.push(format!(
                    "{} D{dim:02} RM-{cell} absent from g-ab-cells.md",
                    entry.workstream
                ));
            }
        }
        issues.extend(validate_entry3(entry, &root));
    }
    issues
}

/// Total Phase G claimed cells across the catalog.
pub fn claimed_cell_count() -> usize {
    EVIDENCE3_AB
        .iter()
        .map(|entry| entry.claimed_new_dims.len())
        .sum()
}

/// Total still-missing cells across the catalog.
pub fn missing_cell_count() -> usize {
    EVIDENCE3_AB
        .iter()
        .map(|entry| entry.missing_dims.len())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence3_ab_catalog::evidence3_for;

    #[test]
    fn catalog_validates_against_live_bindings_models_and_docs() {
        let issues = validate_catalog3();
        assert!(issues.is_empty(), "evidence drift: {issues:?}");
    }

    #[test]
    fn partition_and_counts_are_exact() {
        let prior: usize = EVIDENCE3_AB.iter().map(|e| e.prior_dims.len()).sum();
        assert_eq!(prior, 433);
        assert_eq!(claimed_cell_count(), 851);
        assert_eq!(missing_cell_count(), 156);
        assert_eq!(prior + claimed_cell_count() + missing_cell_count(), 1440);
    }

    #[test]
    fn double_claims_unknown_bindings_and_never_claimed_are_rejected() {
        let root = repo_root();
        let mut bad = *evidence3_for("A01").expect("A01 entry");
        bad.commands = &["agent_no_such_command"];
        bad.builtins = &["no_such_builtin"];
        bad.claimed_new_dims = &[11, 32, 32];
        let issues = validate_entry3(&bad, &root);
        for needle in [
            "unknown registry command",
            "unknown RMScript builtin",
            "appears twice",
            "must stay unclaimed",
            "in neither prior, claimed nor missing",
        ] {
            assert!(
                issues.iter().any(|i| i.contains(needle)),
                "missing {needle:?} in {issues:?}"
            );
        }
    }
}
