//! Dimension-surfaces pack: the 1600-cell coverage matrix
//! engine (160 workstreams x D04-D08/D26-D30).
//!
//! Phase A write-all: not yet wired into `lib.rs`. Self-contained
//! (std + serde), no I/O, deterministic (sorted iteration, FNV-1a
//! digest over a canonical rendering — a change detector, not a
//! security hash).
//!
//! Honesty model: a cell's status can only move forward through
//! evidence gates, and this module enforces the gates:
//! `ModelOnly` (descriptor written, Phase A) -> `Wired`
//! (descriptor checked against the live registry/editor/CLI/web
//! surface) -> `CiVerified` (CI green on the wiring commit) ->
//! `Closed` (ledger recorded it). Skipping a gate, or claiming
//! a gate without naming its evidence, is rejected. Nothing in
//! Phase A may report above `ModelOnly`.
#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MATRIX_SCHEMA_VERSION: u32 = 1;
/// Surface dimension numbers modelled by this pack.
pub const SURFACE_DIMENSIONS: [u32; 10] = [4, 5, 6, 7, 8, 26, 27, 28, 29, 30];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellStatus {
    /// Descriptor model written; nothing wired or verified.
    ModelOnly,
    /// Descriptor cross-checked against the live surface.
    Wired,
    /// CI green on the commit that wired it.
    CiVerified,
    /// Recorded closed in the program ledger.
    Closed,
    /// Deliberately not applicable, with a stated reason.
    NotApplicable,
}

impl CellStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            CellStatus::ModelOnly => "model_only",
            CellStatus::Wired => "wired",
            CellStatus::CiVerified => "ci_verified",
            CellStatus::Closed => "closed",
            CellStatus::NotApplicable => "not_applicable",
        }
    }

    /// Forward-only promotion rank; NotApplicable is terminal
    /// and handled separately.
    fn rank(&self) -> Option<u32> {
        match self {
            CellStatus::ModelOnly => Some(0),
            CellStatus::Wired => Some(1),
            CellStatus::CiVerified => Some(2),
            CellStatus::Closed => Some(3),
            CellStatus::NotApplicable => None,
        }
    }
}

/// One workstream x surface-dimension cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceCell {
    /// RM number, e.g. 4158 for C04 x D08.
    pub rm: u32,
    /// Workstream code, e.g. `C04`.
    pub workstream: String,
    /// Dimension number: one of `SURFACE_DIMENSIONS`.
    pub dimension: u32,
    pub status: CellStatus,
    /// Evidence for the current status: descriptor file for
    /// ModelOnly, registry/editor/CLI cross-check for Wired,
    /// CI run for CiVerified, ledger entry for Closed, reason
    /// for NotApplicable. Never empty.
    pub evidence: String,
}

impl SurfaceCell {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !(2001..=10000).contains(&self.rm) {
            problems.push(format!("RM-{} outside Plan 3 range", self.rm));
        }
        if !SURFACE_DIMENSIONS.contains(&self.dimension) {
            problems.push(format!("D{:02} is not a surface dimension", self.dimension));
        }
        // RM arithmetic must agree with workstream + dimension:
        // base = 2001 + domain*1000 + (index-1)*50.
        let bytes = self.workstream.as_bytes();
        if bytes.len() == 3 && (b'A'..=b'H').contains(&bytes[0]) {
            if let Ok(index) = self.workstream[1..].parse::<u32>() {
                if (1..=20).contains(&index) {
                    let expected =
                        2001 + (bytes[0] - b'A') as u32 * 1000 + (index - 1) * 50 + self.dimension
                            - 1;
                    if expected != self.rm {
                        problems.push(format!(
                            "{} x D{:02} is RM-{expected}, not RM-{}",
                            self.workstream, self.dimension, self.rm
                        ));
                    }
                } else {
                    problems.push(format!("workstream {} index out of range", self.workstream));
                }
            } else {
                problems.push(format!(
                    "workstream {:?} is not a code like C04",
                    self.workstream
                ));
            }
        } else {
            problems.push(format!(
                "workstream {:?} is not a code like C04",
                self.workstream
            ));
        }
        if self.evidence.trim().is_empty() {
            problems.push(format!("RM-{} has no evidence for its status", self.rm));
        }
        problems
    }

    /// Attempt a status promotion. Forward one gate at a time,
    /// each with named evidence; NotApplicable requires a reason
    /// and is terminal. Returns the rejection reason on failure.
    pub fn promote(&mut self, to: CellStatus, evidence: &str) -> Result<(), String> {
        if evidence.trim().is_empty() {
            return Err("promotion requires named evidence".into());
        }
        if self.status == CellStatus::NotApplicable {
            return Err("not_applicable is terminal".into());
        }
        if to == CellStatus::NotApplicable {
            if self.status != CellStatus::ModelOnly {
                return Err("only a model_only cell may become not_applicable".into());
            }
            self.status = to;
            self.evidence = evidence.to_string();
            return Ok(());
        }
        let (from_rank, to_rank) = (self.status.rank().unwrap(), to.rank().unwrap());
        if to_rank != from_rank + 1 {
            return Err(format!(
                "cannot move {} -> {}: gates are one step at a time",
                self.status.as_str(),
                to.as_str()
            ));
        }
        self.status = to;
        self.evidence = evidence.to_string();
        Ok(())
    }
}

/// Build the full Phase A matrix: every workstream code x every
/// surface dimension, all `ModelOnly` with the descriptor file
/// that evidences the dimension. `workstreams` is
/// `(code, slug)` pairs (from `surface_catalog` in Phase B).
pub fn build_phase_a_matrix(workstreams: &[(String, String)]) -> Vec<SurfaceCell> {
    let mut cells = Vec::with_capacity(workstreams.len() * SURFACE_DIMENSIONS.len());
    for (code, _slug) in workstreams {
        let bytes = code.as_bytes();
        if bytes.len() != 3 {
            continue;
        }
        let index: u32 = code[1..].parse().unwrap_or(0);
        if !(1..=20).contains(&index) || !(b'A'..=b'H').contains(&bytes[0]) {
            continue;
        }
        let base = 2001 + (bytes[0] - b'A') as u32 * 1000 + (index - 1) * 50;
        for dimension in SURFACE_DIMENSIONS {
            cells.push(SurfaceCell {
                rm: base + dimension - 1,
                workstream: code.clone(),
                dimension,
                status: CellStatus::ModelOnly,
                evidence: evidence_file_for_dimension(dimension).to_string(),
            });
        }
    }
    cells.sort_by_key(|c| c.rm);
    cells
}

/// Descriptor module evidencing each dimension in this pack.
pub const fn evidence_file_for_dimension(dimension: u32) -> &'static str {
    match dimension {
        4 | 7 => "crates/rm-session/src/surface_command.rs",
        5 | 6 => "crates/rm-session/src/surface_script_editor.rs",
        8 | 29 | 30 => "crates/rm-session/src/surface_io.rs",
        26 | 27 | 28 => "crates/rm-session/src/surface_docs.rs",
        _ => "crates/rm-session/src/surface_catalog.rs",
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageReport {
    pub total_cells: usize,
    /// Count per status string, sorted by status name.
    pub by_status: BTreeMap<String, usize>,
    /// Count per dimension number.
    pub by_dimension: BTreeMap<u32, usize>,
    /// Count per domain letter.
    pub by_domain: BTreeMap<char, usize>,
    /// Cells at CiVerified or above (the only countable ones).
    pub verified_or_above: usize,
    /// Duplicate RM numbers or invalid cells found.
    pub problems: Vec<String>,
}

pub fn coverage_report(cells: &[SurfaceCell]) -> CoverageReport {
    let mut report = CoverageReport {
        total_cells: cells.len(),
        ..CoverageReport::default()
    };
    let mut seen_rm: Vec<u32> = Vec::new();
    for cell in cells {
        *report
            .by_status
            .entry(cell.status.as_str().to_string())
            .or_insert(0) += 1;
        *report.by_dimension.entry(cell.dimension).or_insert(0) += 1;
        if let Some(domain) = cell.workstream.chars().next() {
            *report.by_domain.entry(domain).or_insert(0) += 1;
        }
        if matches!(cell.status, CellStatus::CiVerified | CellStatus::Closed) {
            report.verified_or_above += 1;
        }
        if seen_rm.contains(&cell.rm) {
            report
                .problems
                .push(format!("duplicate cell RM-{}", cell.rm));
        }
        seen_rm.push(cell.rm);
        report.problems.extend(cell.validate());
    }
    report
}

/// Cells still missing a target status — the Phase B worklist.
/// Sorted by RM so the list is stable and diffable.
pub fn gap_list(cells: &[SurfaceCell], target: CellStatus) -> Vec<u32> {
    let target_rank = target.rank().unwrap_or(0);
    let mut gaps: Vec<u32> = cells
        .iter()
        .filter(|cell| match cell.status.rank() {
            Some(rank) => rank < target_rank,
            None => false, // not_applicable is not a gap
        })
        .map(|cell| cell.rm)
        .collect();
    gaps.sort_unstable();
    gaps
}

/// Deterministic FNV-1a digest of the matrix state, for
/// change detection between Phase A and Phase B snapshots.
pub fn matrix_digest(cells: &[SurfaceCell]) -> String {
    let mut sorted: Vec<&SurfaceCell> = cells.iter().collect();
    sorted.sort_by_key(|c| c.rm);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for cell in sorted {
        let line = format!(
            "{}|{}|D{:02}|{}|{}\n",
            cell.rm,
            cell.workstream,
            cell.dimension,
            cell.status.as_str(),
            cell.evidence
        );
        for byte in line.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("fnv1a64:{hash:016x}")
}

/// Render the coverage summary as a markdown table (the shape
/// `docs/mega/surfaces-cells.md` carries; Phase B regenerates
/// it from live data instead of hand-editing counts).
pub fn render_coverage_markdown(report: &CoverageReport) -> String {
    let mut out = String::new();
    out.push_str("| Status | Cells |\n| --- | ---: |\n");
    for (status, count) in &report.by_status {
        out.push_str(&format!("| {status} | {count} |\n"));
    }
    out.push_str(&format!(
        "| **total** | **{}** |\n\nVerified or above: {} of {}.\n",
        report.total_cells, report.verified_or_above, report.total_cells
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_workstreams() -> Vec<(String, String)> {
        let mut out = Vec::new();
        for domain in 'A'..='H' {
            for index in 1..=20 {
                out.push((
                    format!("{domain}{index:02}"),
                    format!("slug_{domain}{index}"),
                ));
            }
        }
        out
    }

    #[test]
    fn phase_a_matrix_is_1600_model_only_cells() {
        let cells = build_phase_a_matrix(&sample_workstreams());
        assert_eq!(cells.len(), 1600);
        assert!(cells.iter().all(|c| c.status == CellStatus::ModelOnly));
        let report = coverage_report(&cells);
        assert_eq!(report.problems, Vec::<String>::new());
        assert_eq!(report.by_status["model_only"], 1600);
        assert_eq!(report.verified_or_above, 0);
        for dimension in SURFACE_DIMENSIONS {
            assert_eq!(report.by_dimension[&dimension], 160);
        }
        for domain in 'A'..='H' {
            assert_eq!(report.by_domain[&domain], 200);
        }
        // First and last surface cells.
        assert_eq!(cells.first().unwrap().rm, 2004);
        assert_eq!(cells.last().unwrap().rm, 9980);
    }

    #[test]
    fn promotion_gates_are_one_step_with_evidence() {
        let mut cells = build_phase_a_matrix(&sample_workstreams());
        let cell = &mut cells[0];
        assert!(cell.promote(CellStatus::CiVerified, "ci run 1").is_err());
        assert!(cell.promote(CellStatus::Wired, "").is_err());
        cell.promote(CellStatus::Wired, "registry cross-check")
            .unwrap();
        cell.promote(CellStatus::CiVerified, "CI run 123 green")
            .unwrap();
        cell.promote(CellStatus::Closed, "PROGRAM_STATUS ledger")
            .unwrap();
        assert!(cell.promote(CellStatus::Wired, "backwards").is_err());
    }

    #[test]
    fn not_applicable_is_reasoned_and_terminal() {
        let mut cells = build_phase_a_matrix(&sample_workstreams());
        let cell = &mut cells[0];
        cell.promote(
            CellStatus::NotApplicable,
            "headless-only workstream; no web surface",
        )
        .unwrap();
        assert!(cell.promote(CellStatus::Wired, "x").is_err());
        // And it no longer counts as a gap.
        assert!(!gap_list(&cells, CellStatus::Wired).contains(&2004));
        assert_eq!(gap_list(&cells, CellStatus::Wired).len(), 1599);
    }

    #[test]
    fn invalid_cells_are_reported() {
        let bad = SurfaceCell {
            rm: 4159, // C04 x D08 is 4158
            workstream: "C04".into(),
            dimension: 8,
            status: CellStatus::ModelOnly,
            evidence: String::new(),
        };
        let problems = bad.validate();
        assert_eq!(problems.len(), 2);
        let report = coverage_report(&[bad.clone(), bad]);
        assert!(report.problems.iter().any(|p| p.contains("duplicate")));
    }

    #[test]
    fn digest_is_deterministic_and_sensitive() {
        let cells = build_phase_a_matrix(&sample_workstreams());
        let digest = matrix_digest(&cells);
        assert_eq!(digest, matrix_digest(&cells));
        let mut changed = cells.clone();
        changed[0]
            .promote(CellStatus::Wired, "registry cross-check")
            .unwrap();
        assert_ne!(digest, matrix_digest(&changed));
        let markdown = render_coverage_markdown(&coverage_report(&cells));
        assert!(markdown.contains("| model_only | 1600 |"));
        assert!(markdown.contains("Verified or above: 0 of 1600."));
    }
}
