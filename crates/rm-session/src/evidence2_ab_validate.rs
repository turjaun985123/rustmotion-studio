//! Phase F writer 1: validators tying the A+B remaining-dimension
//! evidence catalog (`evidence2_ab_catalog`, prose in
//! `docs/mega/f-ab-evidence.md`) to live host bindings and to the
//! real files/symbols each claimed cell cites:
//!
//! - every ref path exists in the repo and contains its symbol /
//!   test / command string (no free-text evidence),
//! - commands against `crate::COMMAND_REGISTRY`,
//! - builtins against `rm_script::all_builtin_names()`,
//! - documentation path exists,
//! - claimed dimensions stay inside the Phase F slice and disjoint
//!   from Phase B prior-counted dimensions (no double claim).
//!
//! Validation returns issue strings instead of panicking so an
//! integrator/CI gate can report every drift at once.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::evidence2_ab_catalog::{Evidence2Entry, EVIDENCE2_AB, EVIDENCE2_DIMS};
use crate::COMMAND_REGISTRY;

/// Repo root, derived from this crate's manifest dir
/// (`crates/rm-session` -> repo root), as in the Phase E gate.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo_file(root: &Path, rel: &str) -> Option<String> {
    std::fs::read_to_string(root.join(rel)).ok()
}

/// Validate one evidence entry against live bindings + repo files.
pub fn validate_entry2(entry: &Evidence2Entry, root: &Path) -> Vec<String> {
    let mut issues = Vec::new();
    let ws = entry.workstream;
    if entry.title.is_empty() {
        issues.push(format!("{ws}: empty title"));
    }
    if read_repo_file(root, entry.doc).is_none() {
        issues.push(format!("{ws}: doc {} does not exist", entry.doc));
    }
    let mut seen_dims = BTreeSet::new();
    for dim in entry.claimed_new_dims {
        if !EVIDENCE2_DIMS.contains(dim) {
            issues.push(format!("{ws}: D{dim:02} outside evidence slice"));
        }
        if entry.prior_dims.contains(dim) {
            issues.push(format!("{ws}: D{dim:02} double-claims a Phase B cell"));
        }
        if !seen_dims.insert(*dim) {
            issues.push(format!("{ws}: D{dim:02} claimed twice"));
        }
        if !entry.refs.iter().any(|(d, _, _)| d == dim) {
            issues.push(format!("{ws}: D{dim:02} claimed with no concrete ref"));
        }
    }
    for dim in entry.prior_dims {
        if !EVIDENCE2_DIMS.contains(dim) {
            issues.push(format!("{ws}: prior D{dim:02} outside evidence slice"));
        }
    }
    // Cache file contents per path: many refs share one module.
    let mut cache: Vec<(&str, Option<String>)> = Vec::new();
    for (dim, path, symbol) in entry.refs {
        if !entry.claimed_new_dims.contains(dim) {
            issues.push(format!("{ws}: ref for unclaimed D{dim:02}"));
        }
        let contents = match cache.iter().find(|(p, _)| p == path) {
            Some((_, cached)) => cached.clone(),
            None => {
                let read = read_repo_file(root, path);
                cache.push((path, read.clone()));
                read
            }
        };
        match contents {
            None => issues.push(format!("{ws}: D{dim:02} ref file {path} does not exist")),
            Some(text) => {
                if !text.contains(symbol) {
                    issues.push(format!(
                        "{ws}: D{dim:02} ref symbol {symbol} absent from {path}"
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
    issues
}

/// Validate the whole catalog plus cross-entry invariants:
/// 40 workstreams, unique ids/bases, no duplicate claimed cell.
pub fn validate_catalog2() -> Vec<String> {
    let root = repo_root();
    let mut issues = Vec::new();
    if EVIDENCE2_AB.len() != 40 {
        issues.push(format!(
            "catalog has {} entries, expected 40",
            EVIDENCE2_AB.len()
        ));
    }
    let mut ids = BTreeSet::new();
    let mut bases = BTreeSet::new();
    let mut cells = BTreeSet::new();
    for entry in EVIDENCE2_AB {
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
            let cell = crate::evidence2_ab_catalog::rm_id2(entry.base, *dim);
            if !cells.insert(cell) {
                issues.push(format!("duplicate claimed RM cell {cell}"));
            }
        }
        issues.extend(validate_entry2(entry, &root));
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence2_ab_catalog::evidence2_for;

    #[test]
    fn catalog_validates_against_live_bindings_and_files() {
        let issues = validate_catalog2();
        assert!(issues.is_empty(), "evidence drift: {issues:?}");
    }

    #[test]
    fn unknown_bindings_refs_and_double_claims_are_rejected() {
        let root = repo_root();
        let mut bad = *evidence2_for("A01").expect("A01 entry");
        bad.commands = &["agent_no_such_command"];
        bad.builtins = &["no_such_builtin"];
        bad.claimed_new_dims = &[11, 25, 25];
        bad.refs = &[
            (
                11,
                "crates/rm-session/src/agent_routing.rs",
                "no_such_symbol_xyz",
            ),
            (25, "docs/mega/no-such-file.md", "cargo test"),
        ];
        let issues = validate_entry2(&bad, &root);
        for needle in [
            "unknown registry command",
            "unknown RMScript builtin",
            "double-claims",
            "claimed twice",
            "ref symbol no_such_symbol_xyz absent",
            "does not exist",
        ] {
            assert!(
                issues.iter().any(|i| i.contains(needle)),
                "missing {needle:?} in {issues:?}"
            );
        }
    }

    #[test]
    fn phase_f_evidence_doc_has_concrete_sections() {
        let root = repo_root();
        let doc = std::fs::read_to_string(root.join("docs/mega/f-ab-evidence.md"))
            .expect("f-ab evidence doc");
        let cells =
            std::fs::read_to_string(root.join("docs/mega/f-ab-cells.md")).expect("f-ab cells doc");
        for entry in EVIDENCE2_AB {
            assert!(doc.contains(entry.workstream), "{}", entry.workstream);
            assert!(cells.contains(entry.workstream), "{}", entry.workstream);
            for dim in entry.claimed_new_dims {
                let cell = crate::evidence2_ab_catalog::rm_id2(entry.base, *dim);
                assert!(
                    cells.contains(&cell.to_string()),
                    "{} D{dim:02} RM-{cell} absent from cells doc",
                    entry.workstream
                );
            }
        }
    }
}
