//! Phase H writer 1 (domain A): validator tying the
//! claimed/missing partition in `docs/mega/h-a-cells.md`
//! to the per-workstream real proofs in `proof_a_01_05` ..
//! `proof_a_16_20` and the evidence prose in
//! `docs/mega/h-a-evidence.md`.
//!
//! Invariants checked (returns issue strings, never panics):
//! - prior (Phase B/E/F counted) + claimed (Phase H) +
//!   missing partition the D08 + D11–D49 slice exactly for
//!   every A01–A20 workstream — no double claim, no gap;
//! - D30/D32/D36/D42/D47 are never claimed here (no web,
//!   distributed, telemetry, DCC or release proof exists);
//! - every claimed dimension has an `A0n Dxx` marker in the
//!   proof sources, and both docs name every workstream and
//!   every claimed RM cell.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Dimensions in this phase's slice: D08 plus D11–D49.
pub const PROOF_A_DIMS: &[u8] = &[
    8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33,
    34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
];

/// Dimensions deliberately never claimed by this phase.
pub const PROOF_A_NEVER_CLAIMED: &[u8] = &[30, 32, 36, 42, 47];

pub struct ProofAEntry {
    pub workstream: &'static str,
    pub title: &'static str,
    pub prior_dims: &'static [u8],
    pub claimed_dims: &'static [u8],
    pub missing_dims: &'static [u8],
}

/// Claimed here: 220 cells. Prior-counted in slice: 252.
/// Missing/not claimed: 328. 20 workstreams x 40 dims = 800.
pub const PROOF_A: &[ProofAEntry] = &[
    ProofAEntry {
        workstream: "A01",
        title: "Agent skill routing and discovery",
        prior_dims: &[
            11, 14, 15, 16, 17, 20, 21, 22, 25, 26, 27, 28, 31, 41, 45, 46, 48,
        ],
        claimed_dims: &[8, 12, 18, 19, 23, 24, 29, 34, 38, 39, 40, 49],
        missing_dims: &[13, 30, 32, 33, 35, 36, 37, 42, 43, 44, 47],
    },
    ProofAEntry {
        workstream: "A02",
        title: "Natural-language production intent",
        prior_dims: &[11, 13, 15, 16, 17, 21, 22, 25, 26, 27, 31, 48],
        claimed_dims: &[8, 12, 14, 18, 23, 24, 29, 39, 44, 45, 49],
        missing_dims: &[
            19, 20, 28, 30, 32, 33, 34, 35, 36, 37, 38, 40, 41, 42, 43, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A03",
        title: "Agent planning and decomposition",
        prior_dims: &[
            11, 13, 14, 15, 16, 18, 21, 22, 25, 26, 27, 28, 31, 37, 38, 40, 48,
        ],
        claimed_dims: &[8, 12, 17, 23, 24, 29, 34, 39, 41, 44, 45, 49],
        missing_dims: &[19, 20, 30, 32, 33, 35, 36, 42, 43, 46, 47],
    },
    ProofAEntry {
        workstream: "A04",
        title: "Typed command synthesis",
        prior_dims: &[11, 13, 14, 15, 16, 18, 21, 22, 24, 25, 26, 27, 31],
        claimed_dims: &[8, 12, 23, 39, 41, 43, 44, 48, 49],
        missing_dims: &[
            17, 19, 20, 28, 29, 30, 32, 33, 34, 35, 36, 37, 38, 40, 42, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A05",
        title: "RMScript generation and repair",
        prior_dims: &[11, 12, 14, 17, 21, 22, 24, 25, 26, 27, 31],
        claimed_dims: &[8, 15, 16, 18, 19, 23, 28, 29, 39, 41, 44, 45, 48, 49],
        missing_dims: &[13, 20, 30, 32, 33, 34, 35, 36, 37, 38, 40, 42, 43, 46, 47],
    },
    ProofAEntry {
        workstream: "A06",
        title: "Visual grounding and reference analysis",
        prior_dims: &[11, 15, 16, 21, 24, 25, 26],
        claimed_dims: &[8, 12, 14, 17, 22, 23, 27, 28, 31, 39, 43, 48, 49],
        missing_dims: &[
            13, 18, 19, 20, 29, 30, 32, 33, 34, 35, 36, 37, 38, 40, 41, 42, 44, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A07",
        title: "Scene inspection and reasoning",
        prior_dims: &[11, 14, 16, 19, 21, 22, 25, 26, 27, 31],
        claimed_dims: &[8, 12, 15, 17, 23, 24, 39, 43, 48, 49],
        missing_dims: &[
            13, 18, 20, 28, 29, 30, 32, 33, 34, 35, 36, 37, 38, 40, 41, 42, 44, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A08",
        title: "Rig and animation reasoning",
        prior_dims: &[11, 14, 16, 21, 22, 25, 26, 27, 31, 42],
        claimed_dims: &[8, 12, 13, 15, 17, 19, 23, 24, 39, 48, 49],
        missing_dims: &[
            18, 20, 28, 29, 30, 32, 33, 34, 35, 36, 37, 38, 40, 41, 43, 44, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A09",
        title: "Preview critique and iteration",
        prior_dims: &[11, 12, 14, 16, 21, 22, 23, 24, 25, 26, 27, 31, 35, 37, 49],
        claimed_dims: &[8, 17, 19, 28, 38, 39, 43, 44, 48],
        missing_dims: &[
            13, 15, 18, 20, 29, 30, 32, 33, 34, 36, 40, 41, 42, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A10",
        title: "Multi-agent coordination",
        prior_dims: &[11, 13, 14, 15, 16, 19, 21, 22, 25, 26, 27, 31, 33, 40],
        claimed_dims: &[8, 12, 17, 18, 23, 24, 34, 37, 39, 44, 48, 49],
        missing_dims: &[20, 28, 29, 30, 32, 35, 36, 38, 41, 42, 43, 45, 46, 47],
    },
    ProofAEntry {
        workstream: "A11",
        title: "Agent memory and session continuity",
        prior_dims: &[11, 13, 18, 20, 21, 25, 26, 33, 34, 39, 44],
        claimed_dims: &[8, 12, 14, 15, 16, 22, 23, 24, 27, 31, 37, 40, 48, 49],
        missing_dims: &[17, 19, 28, 29, 30, 32, 35, 36, 38, 41, 42, 43, 45, 46, 47],
    },
    ProofAEntry {
        workstream: "A12",
        title: "Human approval and intervention",
        prior_dims: &[
            11, 14, 15, 16, 18, 19, 21, 22, 25, 26, 27, 31, 37, 38, 39, 40,
        ],
        claimed_dims: &[8, 12, 17, 23, 24, 35, 44, 48, 49],
        missing_dims: &[13, 20, 28, 29, 30, 32, 33, 34, 36, 41, 42, 43, 45, 46, 47],
    },
    ProofAEntry {
        workstream: "A13",
        title: "Agent safety and prompt-injection defense",
        prior_dims: &[11, 13, 14, 15, 16, 17, 21, 22, 24, 25, 26, 27, 31, 44, 48],
        claimed_dims: &[8, 12, 18, 23, 29, 33, 35, 38, 39, 40, 45, 49],
        missing_dims: &[19, 20, 28, 30, 32, 34, 36, 37, 41, 42, 43, 46, 47],
    },
    ProofAEntry {
        workstream: "A14",
        title: "Agent evaluation and benchmarks",
        prior_dims: &[11, 15, 16, 19, 21, 24, 25, 26, 49],
        claimed_dims: &[8, 12, 22, 23, 27, 31, 37, 39, 48],
        missing_dims: &[
            13, 14, 17, 18, 20, 28, 29, 30, 32, 33, 34, 35, 36, 38, 40, 41, 42, 43, 44, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A15",
        title: "Agent tool observability",
        prior_dims: &[11, 12, 14, 15, 16, 21, 22, 24, 25, 26, 27, 31, 44],
        claimed_dims: &[8, 19, 23, 37, 38, 39, 48, 49],
        missing_dims: &[
            13, 17, 18, 20, 28, 29, 30, 32, 33, 34, 35, 36, 40, 41, 42, 43, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A16",
        title: "Autonomous QA and regression triage",
        prior_dims: &[11, 14, 16, 21, 22, 24, 25, 26, 27, 31, 49],
        claimed_dims: &[8, 12, 15, 17, 23, 38, 39, 44, 48],
        missing_dims: &[
            13, 18, 19, 20, 28, 29, 30, 32, 33, 34, 35, 36, 37, 40, 41, 42, 43, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A17",
        title: "Agent-driven asset research and licensing",
        prior_dims: &[8, 11, 14, 15, 16, 21, 22, 25, 26, 31, 42, 43],
        claimed_dims: &[12, 17, 23, 24, 27, 35, 39, 44, 48, 49],
        missing_dims: &[
            13, 18, 19, 20, 28, 29, 30, 32, 33, 34, 36, 37, 38, 40, 41, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A18",
        title: "Agent-driven production scheduling",
        prior_dims: &[
            11, 12, 13, 14, 15, 16, 18, 21, 22, 25, 26, 27, 28, 31, 37, 38, 40,
        ],
        claimed_dims: &[8, 17, 19, 23, 24, 39, 44, 48, 49],
        missing_dims: &[20, 29, 30, 32, 33, 34, 35, 36, 41, 42, 43, 45, 46, 47],
    },
    ProofAEntry {
        workstream: "A19",
        title: "Agent handoff and documentation",
        prior_dims: &[11, 15, 16, 19, 21, 25, 26],
        claimed_dims: &[
            8, 12, 14, 17, 18, 22, 23, 24, 27, 28, 31, 39, 43, 44, 48, 49,
        ],
        missing_dims: &[
            13, 20, 29, 30, 32, 33, 34, 35, 36, 37, 38, 40, 41, 42, 45, 46, 47,
        ],
    },
    ProofAEntry {
        workstream: "A20",
        title: "Agent marketplace and skill packaging",
        prior_dims: &[8, 11, 14, 15, 18, 20, 21, 22, 25, 26, 27, 28, 31, 41, 43],
        claimed_dims: &[12, 16, 19, 23, 24, 34, 35, 39, 44, 48, 49],
        missing_dims: &[13, 17, 29, 30, 32, 33, 36, 37, 38, 40, 42, 45, 46, 47],
    },
];

/// RM cell number for a workstream/dimension pair.
pub fn proof_a_rm_id(workstream: &str, dim: u8) -> u32 {
    let n: u32 = workstream[1..].parse().unwrap_or(0);
    2001 + (n - 1) * 50 + u32::from(dim) - 1
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo_file(root: &Path, rel: &str) -> Option<String> {
    std::fs::read_to_string(root.join(rel)).ok()
}

/// Validate the whole Phase H domain-A claim set.
pub fn validate_proof_a() -> Vec<String> {
    let root = repo_root();
    let mut issues = Vec::new();
    let cells = read_repo_file(&root, "docs/mega/h-a-cells.md").unwrap_or_default();
    let evidence = read_repo_file(&root, "docs/mega/h-a-evidence.md").unwrap_or_default();
    if cells.is_empty() {
        issues.push("docs/mega/h-a-cells.md missing or empty".to_string());
    }
    if evidence.is_empty() {
        issues.push("docs/mega/h-a-evidence.md missing or empty".to_string());
    }
    let mut sources = String::new();
    for file in [
        "crates/rm-session/src/proof_a_common.rs",
        "crates/rm-session/src/proof_a_01_05.rs",
        "crates/rm-session/src/proof_a_06_10.rs",
        "crates/rm-session/src/proof_a_11_15.rs",
        "crates/rm-session/src/proof_a_16_20.rs",
    ] {
        match read_repo_file(&root, file) {
            Some(text) => sources.push_str(&text),
            None => issues.push(format!("{file} missing")),
        }
    }
    for entry in PROOF_A {
        let ws = entry.workstream;
        let mut seen: BTreeSet<u8> = BTreeSet::new();
        for (label, dims) in [
            ("prior", entry.prior_dims),
            ("claimed", entry.claimed_dims),
            ("missing", entry.missing_dims),
        ] {
            for dim in dims {
                if !PROOF_A_DIMS.contains(dim) {
                    issues.push(format!("{ws}: {label} D{dim:02} outside slice"));
                }
                if !seen.insert(*dim) {
                    issues.push(format!("{ws}: D{dim:02} in two partitions"));
                }
            }
        }
        for dim in PROOF_A_DIMS {
            if !seen.contains(dim) {
                issues.push(format!("{ws}: D{dim:02} in no partition"));
            }
        }
        for dim in entry.claimed_dims {
            if PROOF_A_NEVER_CLAIMED.contains(dim) {
                issues.push(format!("{ws}: D{dim:02} must never be claimed here"));
            }
            let marker = format!("{ws} D{dim:02}");
            if !sources.contains(&marker) {
                issues.push(format!("{ws}: claimed D{dim:02} has no proof marker"));
            }
            let rm = format!("RM-{}", proof_a_rm_id(ws, *dim));
            // h-a-cells.md lists claimed cells as bare numbers
            // in its table (ranges carry the RM- prefix).
            let bare = proof_a_rm_id(ws, *dim).to_string();
            let in_cells = cells.contains(&rm)
                || cells.contains(&format!(" {bare},"))
                || cells.contains(&format!(" {bare} |"));
            if !in_cells {
                issues.push(format!("{ws}: {rm} absent from h-a-cells.md"));
            }
            if !evidence.contains(&rm) {
                issues.push(format!("{ws}: {rm} absent from h-a-evidence.md"));
            }
        }
        if !cells.contains(ws) || !evidence.contains(ws) {
            issues.push(format!("{ws}: absent from docs"));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_a_partition_and_docs_are_consistent() {
        let issues = validate_proof_a();
        assert!(issues.is_empty(), "proof_a issues: {issues:?}");
        let claimed: usize = PROOF_A.iter().map(|e| e.claimed_dims.len()).sum();
        assert_eq!(claimed, 220, "claimed cell count");
    }
}
