//! Write-all domain B catalog: exact remaining-cell partition.
//! Remaining = 1000 B cells minus cells counted before this
//! slice (script pack, Phase E, Phase B+F prior in Phase G,
//! Phase C D05/D06 surfaces) minus the 282 Phase H envelope-
//! replaced cells (`mega/h-b`, read to avoid rewriting them).
//! That leaves 330 cells: the 144 H not-replaced cells,
//! D32/D36/D47 (60), D42 (18; B07/B18 prior), and 108
//! surface/define cells (D02-D05/D07/D10/D20/D22/D27/D29-
//! D31/D45/D48 where still open). D50 was claimed in Phase E
//! for every B workstream; fixtures also execute it as
//! strengthening (20 tags), never as new count.

use crate::write_b_core::*;
use crate::write_b_ops::WriteReport;
use crate::write_b_runtime::*;
use crate::write_b_tools::*;

/// One workstream row: remaining dimensions to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub workstream: &'static str,
    pub title: &'static str,
    pub base: u32,
    pub remaining: &'static [u8],
}

impl Row {
    pub fn rm_ids(&self) -> Vec<u32> {
        self.remaining
            .iter()
            .map(|d| self.base + u32::from(*d) - 1)
            .collect()
    }
}

pub const ROWS: &[Row] = &[
    Row {
        workstream: "B01",
        title: "Language grammar",
        base: 3001,
        remaining: &[
            4, 7, 15, 18, 19, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47,
        ],
    },
    Row {
        workstream: "B02",
        title: "Type system",
        base: 3051,
        remaining: &[
            4, 7, 14, 15, 18, 19, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 42, 43, 44, 47,
        ],
    },
    Row {
        workstream: "B03",
        title: "Standard library",
        base: 3101,
        remaining: &[
            4, 7, 10, 15, 18, 19, 29, 30, 32, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47,
        ],
    },
    Row {
        workstream: "B04",
        title: "Scene API",
        base: 3151,
        remaining: &[7, 29, 30, 32, 33, 35, 36, 39, 41, 42, 46, 47],
    },
    Row {
        workstream: "B05",
        title: "Animation API",
        base: 3201,
        remaining: &[
            4, 7, 10, 15, 18, 29, 30, 32, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47,
        ],
    },
    Row {
        workstream: "B06",
        title: "Rigging API",
        base: 3251,
        remaining: &[
            4, 7, 10, 15, 18, 20, 29, 30, 32, 33, 35, 36, 38, 39, 41, 42, 43, 44, 46, 47,
        ],
    },
    Row {
        workstream: "B07",
        title: "Asset API",
        base: 3301,
        remaining: &[
            4, 7, 15, 18, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 46, 47,
        ],
    },
    Row {
        workstream: "B08",
        title: "UI and editor API",
        base: 3351,
        remaining: &[
            4, 7, 10, 15, 18, 22, 27, 29, 30, 31, 32, 33, 34, 35, 36, 39, 42, 43, 45, 46, 47, 48,
        ],
    },
    Row {
        workstream: "B09",
        title: "Reactive state",
        base: 3401,
        remaining: &[
            4, 5, 7, 10, 15, 22, 27, 29, 30, 31, 32, 34, 35, 36, 38, 39, 41, 42, 43, 44, 45, 46, 47,
        ],
    },
    Row {
        workstream: "B10",
        title: "Event system",
        base: 3451,
        remaining: &[
            4, 5, 7, 10, 29, 30, 32, 35, 36, 38, 39, 42, 43, 44, 45, 46, 47,
        ],
    },
    Row {
        workstream: "B11",
        title: "Deterministic scheduler",
        base: 3501,
        remaining: &[
            4, 5, 7, 10, 29, 30, 32, 35, 36, 38, 41, 42, 43, 44, 45, 46, 47,
        ],
    },
    Row {
        workstream: "B12",
        title: "Sandbox and capabilities",
        base: 3551,
        remaining: &[4, 7, 29, 30, 32, 33, 36, 39, 42, 43, 47],
    },
    Row {
        workstream: "B13",
        title: "Package manager",
        base: 3601,
        remaining: &[4, 7, 10, 29, 30, 32, 34, 35, 36, 42, 47],
    },
    Row {
        workstream: "B14",
        title: "Compiler optimization",
        base: 3651,
        remaining: &[
            2, 3, 4, 7, 10, 18, 29, 30, 32, 36, 39, 40, 42, 43, 44, 46, 47,
        ],
    },
    Row {
        workstream: "B15",
        title: "VM performance",
        base: 3701,
        remaining: &[2, 3, 4, 5, 7, 10, 29, 30, 32, 36, 42, 43, 44, 46, 47],
    },
    Row {
        workstream: "B16",
        title: "Debugger",
        base: 3751,
        remaining: &[5, 7, 10, 29, 30, 32, 33, 35, 36, 39, 42, 43, 46, 47],
    },
    Row {
        workstream: "B17",
        title: "Profiler",
        base: 3801,
        remaining: &[
            2, 3, 4, 5, 7, 10, 18, 29, 30, 32, 36, 38, 40, 42, 43, 46, 47,
        ],
    },
    Row {
        workstream: "B18",
        title: "Language server",
        base: 3851,
        remaining: &[2, 4, 7, 29, 30, 32, 33, 36, 43, 47],
    },
    Row {
        workstream: "B19",
        title: "Testing framework",
        base: 3901,
        remaining: &[2, 4, 7, 10, 29, 30, 32, 36, 40, 42, 43, 44, 46, 47],
    },
    Row {
        workstream: "B20",
        title: "Language evolution and compatibility",
        base: 3951,
        remaining: &[4, 7, 10, 29, 30, 32, 33, 36, 42, 43, 44, 47],
    },
];

/// Total remaining B cells written here (excludes D50).
pub const WRITTEN_REMAINING: usize = 330;
/// D50 strengthening tags (Phase E already claimed D50).
pub const WRITTEN_D50_STRENGTHENING: usize = 20;

/// Run every fixture and validate the partition mechanically.
pub fn validate() -> Result<Vec<WriteReport>, String> {
    let reports = vec![
        write_b01()?,
        write_b02()?,
        write_b03()?,
        write_b04()?,
        write_b05()?,
        write_b06()?,
        write_b07()?,
        write_b08()?,
        write_b09()?,
        write_b10()?,
        write_b11()?,
        write_b12()?,
        write_b13()?,
        write_b14()?,
        write_b15()?,
        write_b16()?,
        write_b17()?,
        write_b18()?,
        write_b19()?,
        write_b20()?,
    ];
    if reports.len() != ROWS.len() {
        return Err("report/row count mismatch".into());
    }
    let mut total = 0usize;
    let mut all_ids: Vec<u32> = Vec::new();
    let mut digests: Vec<u64> = Vec::new();
    for (row, report) in ROWS.iter().zip(reports.iter()) {
        if report.workstream != row.workstream || report.base != row.base {
            return Err(format!("report mismatch for {}", row.workstream));
        }
        let mut expected: Vec<u8> = row.remaining.to_vec();
        expected.push(50);
        expected.sort_unstable();
        if report.dims() != expected {
            return Err(format!(
                "{} dims {:?} != expected {expected:?}",
                row.workstream,
                report.dims()
            ));
        }
        total += row.remaining.len();
        all_ids.extend(row.rm_ids());
        digests.push(report.digest);
    }
    if total != WRITTEN_REMAINING {
        return Err(format!("written {total} != {WRITTEN_REMAINING}"));
    }
    all_ids.sort_unstable();
    let before = all_ids.len();
    all_ids.dedup();
    if all_ids.len() != before {
        return Err("duplicate RM cell written".into());
    }
    if all_ids.iter().any(|id| !(3001..=4000).contains(id)) {
        return Err("RM cell outside domain B".into());
    }
    digests.sort_unstable();
    digests.dedup();
    if digests.len() != reports.len() {
        return Err("fixture digests not distinct".into());
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_validates_all_remaining_b_cells() {
        let reports = validate().unwrap();
        assert_eq!(reports.len(), 20);
        assert_eq!(reports.iter().map(|r| r.checks.len()).sum::<usize>(), 350);
    }
}
