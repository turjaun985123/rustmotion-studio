//! Phase H writer 2, domain B catalog: the exact partition of
//! the 426 Phase G envelope-claimed B01-B20 cells into
//! envelope-replaced (282, backed by a dimension-tagged check
//! in that workstream's executed fixture), prior-strengthened
//! (10 tags on cells already counted in Phase B+F, never
//! re-claimed), and not-replaced (144, still open).
//!
//! `validate` is mechanical: it runs every fixture, requires
//! each report's dimension tags to equal replaced +
//! prior_strengthened exactly, requires replaced to be a
//! subset of the envelope list, checks digests are distinct,
//! and checks both docs name every replaced RM cell and the
//! not-replaced count. The integrator may still downgrade a
//! cell whose fixture check it judges too thin; the mapping
//! cell -> check line is explicit in each report's `checks`.

use crate::proof_b_core::ProofReport;

/// One workstream row of the envelope partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub workstream: &'static str,
    pub title: &'static str,
    /// First RM id of the workstream (dimension Dxx = base+xx-1).
    pub base: u32,
    /// Dimensions claimed by the Phase G seeded envelope
    /// (`docs/mega/g-ab-cells.md`), counted zero in Phase G.
    pub envelope: &'static [u8],
    /// Envelope dimensions replaced by real fixture proof here.
    pub replaced: &'static [u8],
    /// Fixture tags on dimensions already counted before
    /// Phase G; strengthened, never re-claimed.
    pub prior_strengthened: &'static [u8],
}

impl Row {
    pub fn replaced_rm_ids(&self) -> Vec<u32> {
        self.replaced
            .iter()
            .map(|dim| self.base + u32::from(*dim) - 1)
            .collect()
    }

    pub fn not_replaced(&self) -> Vec<u8> {
        self.envelope
            .iter()
            .copied()
            .filter(|dim| !self.replaced.contains(dim))
            .collect()
    }
}

pub const ROWS: &[Row] = &[
    Row {
        workstream: "B01",
        title: "Language grammar",
        base: 3001,
        envelope: &[
            8, 12, 13, 14, 15, 18, 19, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46,
            49,
        ],
        replaced: &[8, 12, 13, 14, 23, 24, 28, 37, 45, 49],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B02",
        title: "Type system",
        base: 3051,
        envelope: &[
            12, 13, 14, 15, 17, 18, 19, 20, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45,
            46, 48, 49,
        ],
        replaced: &[12, 13, 17, 20, 23, 24, 28, 37, 45, 46, 48, 49],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B03",
        title: "Standard library",
        base: 3101,
        envelope: &[
            12, 13, 15, 18, 19, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46, 49,
        ],
        replaced: &[12, 13, 23, 24, 28, 33, 34, 37, 45, 49],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B04",
        title: "Scene API",
        base: 3151,
        envelope: &[12, 13, 17, 20, 33, 34, 35, 37, 38, 39, 40, 41, 44, 45, 46],
        replaced: &[12, 13, 17, 20, 34, 37, 38, 40, 44, 45],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B05",
        title: "Animation API",
        base: 3201,
        envelope: &[
            8, 12, 13, 15, 17, 18, 20, 24, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46, 49,
        ],
        replaced: &[8, 12, 13, 17, 20, 24, 33, 34, 37, 45, 49],
        prior_strengthened: &[23, 28],
    },
    Row {
        workstream: "B06",
        title: "Rigging API",
        base: 3251,
        envelope: &[
            8, 12, 13, 15, 17, 18, 20, 23, 24, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46, 49,
        ],
        replaced: &[8, 12, 13, 17, 23, 24, 34, 37, 40, 45, 49],
        prior_strengthened: &[28],
    },
    Row {
        workstream: "B07",
        title: "Asset API",
        base: 3301,
        envelope: &[
            12, 13, 15, 17, 18, 19, 20, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 44, 45, 46, 48,
            49,
        ],
        replaced: &[12, 13, 17, 19, 20, 23, 24, 28, 37, 44, 45, 48, 49],
        prior_strengthened: &[43],
    },
    Row {
        workstream: "B08",
        title: "UI and editor API",
        base: 3351,
        envelope: &[
            8, 12, 13, 15, 17, 18, 19, 20, 22, 23, 24, 28, 31, 33, 34, 35, 37, 39, 40, 43, 44, 45,
            46, 48, 49,
        ],
        replaced: &[8, 12, 13, 17, 19, 20, 23, 24, 28, 37, 40, 44, 49],
        prior_strengthened: &[38, 41],
    },
    Row {
        workstream: "B09",
        title: "Reactive state",
        base: 3401,
        envelope: &[
            8, 12, 13, 14, 15, 17, 18, 20, 22, 23, 28, 31, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44,
            45, 46, 48, 49,
        ],
        replaced: &[8, 12, 13, 14, 17, 18, 20, 23, 28, 33, 37, 40, 48, 49],
        prior_strengthened: &[19],
    },
    Row {
        workstream: "B10",
        title: "Event system",
        base: 3451,
        envelope: &[
            8, 12, 13, 16, 17, 18, 19, 20, 24, 28, 34, 35, 37, 38, 39, 41, 43, 44, 45, 46, 48, 49,
        ],
        replaced: &[8, 12, 13, 16, 17, 18, 19, 20, 24, 28, 34, 37, 41, 48, 49],
        prior_strengthened: &[23],
    },
    Row {
        workstream: "B11",
        title: "Deterministic scheduler",
        base: 3501,
        envelope: &[
            8, 13, 15, 16, 17, 18, 19, 20, 23, 24, 28, 33, 35, 37, 38, 39, 41, 43, 44, 45, 46, 48,
            49,
        ],
        replaced: &[
            8, 13, 15, 16, 17, 18, 19, 20, 23, 24, 28, 33, 37, 39, 48, 49,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B12",
        title: "Sandbox and capabilities",
        base: 3551,
        envelope: &[8, 17, 18, 19, 20, 23, 28, 33, 35, 39, 40, 43, 45, 46, 49],
        replaced: &[8, 17, 18, 19, 20, 23, 28, 35, 40, 45, 46, 49],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B13",
        title: "Package manager",
        base: 3601,
        envelope: &[12, 13, 17, 18, 23, 24, 33, 34, 35, 37, 38, 40, 44],
        replaced: &[12, 13, 17, 18, 23, 24, 33, 37, 38, 40, 44],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B14",
        title: "Compiler optimization",
        base: 3651,
        envelope: &[
            8, 13, 14, 15, 16, 17, 18, 19, 23, 28, 34, 35, 38, 39, 40, 41, 43, 44, 45, 46, 48, 49,
        ],
        replaced: &[
            8, 13, 14, 15, 16, 17, 19, 23, 28, 34, 35, 38, 41, 45, 48, 49,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B15",
        title: "VM performance",
        base: 3701,
        envelope: &[
            8, 14, 15, 17, 18, 19, 20, 28, 33, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46, 48, 49,
        ],
        replaced: &[
            8, 14, 15, 17, 18, 19, 20, 28, 33, 35, 37, 38, 39, 40, 41, 45, 48, 49,
        ],
        prior_strengthened: &[16, 23],
    },
    Row {
        workstream: "B16",
        title: "Debugger",
        base: 3751,
        envelope: &[
            8, 12, 13, 15, 17, 18, 19, 20, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45,
            46, 49,
        ],
        replaced: &[
            8, 12, 13, 15, 17, 18, 19, 20, 23, 24, 28, 34, 37, 38, 40, 41, 44, 45, 49,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B17",
        title: "Profiler",
        base: 3801,
        envelope: &[
            8, 13, 14, 17, 18, 19, 20, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46,
        ],
        replaced: &[
            8, 13, 14, 17, 19, 20, 23, 24, 28, 33, 34, 35, 37, 39, 41, 44, 45,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B18",
        title: "Language server",
        base: 3851,
        envelope: &[
            12, 13, 15, 18, 20, 23, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 46, 49,
        ],
        replaced: &[
            12, 13, 15, 18, 20, 23, 28, 34, 35, 37, 38, 39, 40, 41, 44, 46, 49,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B19",
        title: "Testing framework",
        base: 3901,
        envelope: &[
            8, 11, 12, 13, 14, 17, 18, 19, 20, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 45, 46,
        ],
        replaced: &[
            8, 11, 12, 13, 14, 17, 18, 19, 20, 33, 34, 35, 37, 38, 39, 41, 45,
        ],
        prior_strengthened: &[],
    },
    Row {
        workstream: "B20",
        title: "Language evolution and compatibility",
        base: 3951,
        envelope: &[
            8, 12, 13, 14, 15, 17, 18, 19, 23, 24, 28, 33, 34, 35, 37, 38, 39, 40, 41, 43, 44, 48,
            49,
        ],
        replaced: &[
            8, 12, 13, 14, 15, 17, 18, 19, 23, 24, 28, 34, 35, 37, 38, 39, 40, 41, 48, 49,
        ],
        prior_strengthened: &[],
    },
];

/// Run all twenty fixtures in workstream order.
pub fn all_reports() -> Result<Vec<ProofReport>, String> {
    Ok(vec![
        crate::proof_b_core::proof_b01()?,
        crate::proof_b_core::proof_b02()?,
        crate::proof_b_core::proof_b03()?,
        crate::proof_b_core::proof_b04()?,
        crate::proof_b_core::proof_b05()?,
        crate::proof_b_core::proof_b06()?,
        crate::proof_b_core::proof_b07()?,
        crate::proof_b_runtime::proof_b08()?,
        crate::proof_b_runtime::proof_b09()?,
        crate::proof_b_runtime::proof_b10()?,
        crate::proof_b_runtime::proof_b11()?,
        crate::proof_b_runtime::proof_b12()?,
        crate::proof_b_runtime::proof_b13()?,
        crate::proof_b_tools::proof_b14()?,
        crate::proof_b_tools::proof_b15()?,
        crate::proof_b_tools::proof_b16()?,
        crate::proof_b_tools::proof_b17()?,
        crate::proof_b_tools::proof_b18()?,
        crate::proof_b_tools::proof_b19()?,
        crate::proof_b_tools::proof_b20()?,
    ])
}

/// Total envelope cells replaced by real proof (282 of 426).
pub fn replaced_total() -> usize {
    ROWS.iter().map(|row| row.replaced.len()).sum()
}

/// Total envelope cells not replaced (144, still open).
pub fn not_replaced_total() -> usize {
    ROWS.iter().map(|row| row.not_replaced().len()).sum()
}

/// Mechanical validation of the whole slice. Returns every
/// problem found; empty means fixtures, partition and docs
/// agree exactly.
pub fn validate() -> Vec<String> {
    let mut problems = Vec::new();
    if ROWS.len() != 20 {
        problems.push(format!("expected 20 rows, got {}", ROWS.len()));
    }
    let envelope_total: usize = ROWS.iter().map(|row| row.envelope.len()).sum();
    if envelope_total != 426 {
        problems.push(format!("envelope total {envelope_total} != 426"));
    }
    if replaced_total() != 282 {
        problems.push(format!("replaced total {} != 282", replaced_total()));
    }
    if not_replaced_total() != 144 {
        problems.push(format!(
            "not-replaced total {} != 144",
            not_replaced_total()
        ));
    }
    for row in ROWS {
        for dim in row.replaced {
            if !row.envelope.contains(dim) {
                problems.push(format!(
                    "{} replaced D{dim:02} is not an envelope cell",
                    row.workstream
                ));
            }
        }
        for dim in row.prior_strengthened {
            if row.envelope.contains(dim) {
                problems.push(format!(
                    "{} prior-strengthened D{dim:02} is an envelope cell",
                    row.workstream
                ));
            }
        }
    }

    let reports = match all_reports() {
        Ok(reports) => reports,
        Err(error) => {
            problems.push(format!("fixture execution failed: {error}"));
            return problems;
        }
    };
    if reports.len() != ROWS.len() {
        problems.push("report count != row count".to_string());
        return problems;
    }
    let mut digests: Vec<&str> = Vec::new();
    for (row, report) in ROWS.iter().zip(reports.iter()) {
        if report.workstream != row.workstream {
            problems.push(format!(
                "report order: {} != {}",
                report.workstream, row.workstream
            ));
        }
        let mut expected_tags: Vec<u8> = row
            .replaced
            .iter()
            .chain(row.prior_strengthened.iter())
            .copied()
            .collect();
        expected_tags.sort_unstable();
        if report.dimension_tags() != expected_tags {
            problems.push(format!(
                "{} tags {:?} != replaced+prior {:?}",
                row.workstream,
                report.dimension_tags(),
                expected_tags
            ));
        }
        if report.checks.len() < row.replaced.len() {
            problems.push(format!(
                "{} has {} checks for {} replaced cells",
                row.workstream,
                report.checks.len(),
                row.replaced.len()
            ));
        }
        if digests.contains(&report.digest.as_str()) {
            problems.push(format!("{} digest collides", row.workstream));
        }
        digests.push(&report.digest);
    }

    // Docs must name every replaced RM cell and the honest
    // not-replaced total, so the ledger cannot drift silently.
    let cells = include_str!("../../../docs/mega/h-b-cells.md");
    let evidence = include_str!("../../../docs/mega/h-b-evidence.md");
    for row in ROWS {
        for rm in row.replaced_rm_ids() {
            if !cells.contains(&format!("RM-{rm}")) {
                problems.push(format!("h-b-cells.md missing RM-{rm}"));
            }
        }
        if !evidence.contains(row.workstream) {
            problems.push(format!("h-b-evidence.md missing {}", row.workstream));
        }
    }
    if !cells.contains("282") || !cells.contains("144") {
        problems.push("h-b-cells.md must state 282 replaced / 144 not".to_string());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_partition_and_fixtures_validate() {
        let problems = validate();
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(replaced_total(), 282);
        assert_eq!(not_replaced_total(), 144);
    }

    #[test]
    fn reports_are_distinct_and_tagged() {
        let reports = all_reports().expect("all fixtures");
        assert_eq!(reports.len(), 20);
        for report in &reports {
            assert!(!report.dimension_tags().is_empty(), "{}", report.workstream);
            assert!(report.instructions > 0, "{}", report.workstream);
        }
    }
}
