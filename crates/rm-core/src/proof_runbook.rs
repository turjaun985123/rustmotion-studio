//! Ownership, runbook completeness, and verification-
//! coverage accounting (Phase A write-all, proof pack).
//!
//! Plan 3 dimensions: D50 (ownership and runbook) primary,
//! D21/D22 for the test-inventory model. Cross-domain:
//! every workstream A01-H20 needs a named owner, a support
//! path, and evidence across D21-D25 + D47-D50; this module
//! makes the gaps enumerable instead of vibes.
//!
//! Complement, not duplicate: `trust_support` models
//! severity/SLA/incident lifecycle (H10), `trust_governance`
//! models proposals/quorum (H09), product docs carry the
//! support runbook prose. This module is the registry and
//! completeness judging behind those docs. Naming actual
//! owners is a human/governance decision: an unnamed owner
//! is reported as a gap here, never invented.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The nine dimensions this pack governs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ProofDimension {
    D21UnitTests,
    D22IntegrationTests,
    D23GoldenFixtures,
    D24FuzzProperty,
    D25CiGate,
    D47ReleaseGate,
    D48AcceptanceDemo,
    D49ProofArtifact,
    D50OwnershipRunbook,
}

impl ProofDimension {
    pub fn all() -> [ProofDimension; 9] {
        use ProofDimension::*;
        [
            D21UnitTests,
            D22IntegrationTests,
            D23GoldenFixtures,
            D24FuzzProperty,
            D25CiGate,
            D47ReleaseGate,
            D48AcceptanceDemo,
            D49ProofArtifact,
            D50OwnershipRunbook,
        ]
    }

    pub fn code(&self) -> &'static str {
        match self {
            ProofDimension::D21UnitTests => "D21",
            ProofDimension::D22IntegrationTests => "D22",
            ProofDimension::D23GoldenFixtures => "D23",
            ProofDimension::D24FuzzProperty => "D24",
            ProofDimension::D25CiGate => "D25",
            ProofDimension::D47ReleaseGate => "D47",
            ProofDimension::D48AcceptanceDemo => "D48",
            ProofDimension::D49ProofArtifact => "D49",
            ProofDimension::D50OwnershipRunbook => "D50",
        }
    }
}

/// Evidence state for one dimension of one workstream.
/// `ModelOnly` is the Phase A state: machinery/spec exists,
/// producer wiring and CI proof do not. It must never be
/// reported as `Proven`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceState {
    Missing,
    ModelOnly,
    /// Wired and exercised, but not yet CI-green.
    WiredUnverified,
    /// Implemented and tested in CI at a named commit.
    Proven,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkstreamProof {
    /// e.g. `A01`, `C20`, `H03`.
    pub workstream: String,
    pub states: Vec<(ProofDimension, EvidenceState)>,
}

impl WorkstreamProof {
    pub fn state(&self, dimension: ProofDimension) -> EvidenceState {
        self.states
            .iter()
            .find(|(d, _)| *d == dimension)
            .map(|(_, state)| *state)
            .unwrap_or(EvidenceState::Missing)
    }

    /// Dimensions not yet Proven, in dimension order: the
    /// honest remaining list for a workstream.
    pub fn remaining(&self) -> Vec<&'static str> {
        ProofDimension::all()
            .into_iter()
            .filter(|d| self.state(*d) != EvidenceState::Proven)
            .map(|d| d.code())
            .collect()
    }

    pub fn proven_count(&self) -> usize {
        ProofDimension::all()
            .into_iter()
            .filter(|d| self.state(*d) == EvidenceState::Proven)
            .count()
    }
}

/// Coverage summary across workstreams: per-dimension
/// counts by state, so a report can say "D23: 0 proven,
/// 160 model-only" instead of inflating model work into
/// closed cells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageRow {
    pub dimension: ProofDimension,
    pub missing: usize,
    pub model_only: usize,
    pub wired_unverified: usize,
    pub proven: usize,
}

pub fn coverage_summary(workstreams: &[WorkstreamProof]) -> Vec<CoverageRow> {
    ProofDimension::all()
        .into_iter()
        .map(|dimension| {
            let mut row = CoverageRow {
                dimension,
                missing: 0,
                model_only: 0,
                wired_unverified: 0,
                proven: 0,
            };
            for workstream in workstreams {
                match workstream.state(dimension) {
                    EvidenceState::Missing => row.missing += 1,
                    EvidenceState::ModelOnly => row.model_only += 1,
                    EvidenceState::WiredUnverified => row.wired_unverified += 1,
                    EvidenceState::Proven => row.proven += 1,
                }
            }
            row
        })
        .collect()
}

/// Ownership record. `owner` is a role or named person
/// supplied by governance; empty means unowned and is a
/// reported gap, not a default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ownership {
    pub workstream: String,
    pub owner: String,
    pub backup_owner: Option<String>,
    /// Where a user/operator goes first, e.g. issue label,
    /// doc path, channel name.
    pub support_path: String,
    /// Escalation target when the owner cannot resolve.
    pub escalation: String,
}

pub fn judge_ownership(records: &[Ownership], expected_workstreams: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for record in records {
        if !seen.insert(record.workstream.clone()) {
            problems.push(format!(
                "duplicate ownership record for {}",
                record.workstream
            ));
        }
        if record.owner.trim().is_empty() {
            problems.push(format!("{}: no named owner", record.workstream));
        }
        if record.support_path.trim().is_empty() {
            problems.push(format!("{}: no support path", record.workstream));
        }
        if record.escalation.trim().is_empty() {
            problems.push(format!("{}: no escalation path", record.workstream));
        }
        if record.backup_owner.is_none() {
            problems.push(format!(
                "{}: no backup owner (single point of failure)",
                record.workstream
            ));
        }
    }
    for workstream in expected_workstreams {
        if !seen.contains(*workstream) {
            problems.push(format!("{workstream}: missing from ownership registry"));
        }
    }
    problems.sort();
    problems
}

/// Runbook completeness: the sections an operator needs at
/// 3 a.m. Presence is judged, quality is human review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RunbookSection {
    Purpose,
    SignalsAndDashboards,
    FirstChecks,
    CommonFailures,
    Rollback,
    Escalation,
    VerificationAfterFix,
}

impl RunbookSection {
    pub fn required() -> [RunbookSection; 7] {
        use RunbookSection::*;
        [
            Purpose,
            SignalsAndDashboards,
            FirstChecks,
            CommonFailures,
            Rollback,
            Escalation,
            VerificationAfterFix,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runbook {
    pub workstream: String,
    pub sections_present: BTreeSet<RunbookSection>,
    /// Unix seconds of last drill/review; caller supplies.
    pub last_drilled_unix: Option<i64>,
}

pub fn judge_runbook(runbook: &Runbook, now_unix: i64, max_drill_age_days: i64) -> Vec<String> {
    let mut problems = Vec::new();
    for section in RunbookSection::required() {
        if !runbook.sections_present.contains(&section) {
            problems.push(format!(
                "{}: runbook missing {:?} section",
                runbook.workstream, section
            ));
        }
    }
    match runbook.last_drilled_unix {
        None => problems.push(format!(
            "{}: runbook has never been drilled",
            runbook.workstream
        )),
        Some(drilled) => {
            let age_days = (now_unix - drilled) / 86_400;
            if age_days > max_drill_age_days {
                problems.push(format!(
                    "{}: runbook last drilled {age_days} days ago, over {max_drill_age_days}-day bound",
                    runbook.workstream
                ));
            }
        }
    }
    problems
}

/// Test inventory per suite kind (D21/D22 accounting):
/// counts supplied by the runner/CI, judged for the
/// degenerate cases that hide missing coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestInventory {
    pub unit: u32,
    pub integration: u32,
    pub golden: u32,
    pub fuzz_cases: u32,
    pub editor: u32,
    pub ignored: u32,
}

pub fn judge_test_inventory(inventory: &TestInventory) -> Vec<String> {
    let mut problems = Vec::new();
    if inventory.unit == 0 {
        problems.push("zero unit tests".to_string());
    }
    if inventory.integration == 0 {
        problems.push("zero integration tests: units alone do not prove wiring".to_string());
    }
    if inventory.golden == 0 {
        problems.push("zero golden fixtures".to_string());
    }
    let total = inventory.unit + inventory.integration + inventory.editor;
    if total > 0 && inventory.ignored * 10 > total {
        problems.push(format!(
            "{} ignored tests exceed 10% of {total} runnable: ignored tests are silent coverage loss",
            inventory.ignored
        ));
    }
    problems
}

/// All 160 Plan 3 workstream ids, A01-H20, for registry
/// completeness checks. Generated, not hand-listed, so it
/// cannot drift from the 8x20 structure.
pub fn all_workstream_ids() -> Vec<String> {
    let mut ids = Vec::with_capacity(160);
    for domain in b'A'..=b'H' {
        for index in 1..=20u32 {
            ids.push(format!("{}{index:02}", domain as char));
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proof(states: Vec<(ProofDimension, EvidenceState)>) -> WorkstreamProof {
        WorkstreamProof {
            workstream: "C20".to_string(),
            states,
        }
    }

    #[test]
    fn remaining_lists_unproven_dimensions_in_order() {
        let workstream = proof(vec![
            (ProofDimension::D21UnitTests, EvidenceState::Proven),
            (ProofDimension::D23GoldenFixtures, EvidenceState::ModelOnly),
        ]);
        assert_eq!(workstream.proven_count(), 1);
        assert_eq!(
            workstream.remaining(),
            vec!["D22", "D23", "D24", "D25", "D47", "D48", "D49", "D50"]
        );
        assert_eq!(
            workstream.state(ProofDimension::D50OwnershipRunbook),
            EvidenceState::Missing
        );
    }

    #[test]
    fn coverage_summary_never_counts_model_only_as_proven() {
        let workstreams = vec![
            proof(vec![(
                ProofDimension::D23GoldenFixtures,
                EvidenceState::ModelOnly,
            )]),
            proof(vec![(
                ProofDimension::D23GoldenFixtures,
                EvidenceState::Proven,
            )]),
        ];
        let rows = coverage_summary(&workstreams);
        let golden = rows
            .iter()
            .find(|r| r.dimension == ProofDimension::D23GoldenFixtures)
            .expect("row exists");
        assert_eq!(golden.model_only, 1);
        assert_eq!(golden.proven, 1);
        assert_eq!(golden.missing, 0);
        let fuzz = rows
            .iter()
            .find(|r| r.dimension == ProofDimension::D24FuzzProperty)
            .expect("row exists");
        assert_eq!(fuzz.missing, 2);
    }

    #[test]
    fn ownership_gaps_are_named_not_defaulted() {
        let records = vec![Ownership {
            workstream: "A01".to_string(),
            owner: String::new(),
            backup_owner: None,
            support_path: "docs/mega/proof-runbooks.md".to_string(),
            escalation: String::new(),
        }];
        let problems = judge_ownership(&records, &["A01", "A02"]);
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn complete_ownership_passes() {
        let records = vec![Ownership {
            workstream: "H03".to_string(),
            owner: "release-owner".to_string(),
            backup_owner: Some("maintainer".to_string()),
            support_path: "GitHub issues label release".to_string(),
            escalation: "maintainer".to_string(),
        }];
        assert!(judge_ownership(&records, &["H03"]).is_empty());
    }

    #[test]
    fn runbook_needs_all_sections_and_a_fresh_drill() {
        let complete = Runbook {
            workstream: "G08".to_string(),
            sections_present: RunbookSection::required().into_iter().collect(),
            last_drilled_unix: Some(1_000_000),
        };
        assert!(judge_runbook(&complete, 1_000_000 + 86_400, 90).is_empty());
        let mut stale = complete.clone();
        stale.last_drilled_unix = Some(0);
        assert_eq!(judge_runbook(&stale, 200 * 86_400, 90).len(), 1);
        let empty = Runbook {
            workstream: "G08".to_string(),
            sections_present: BTreeSet::new(),
            last_drilled_unix: None,
        };
        assert_eq!(judge_runbook(&empty, 0, 90).len(), 8);
    }

    #[test]
    fn test_inventory_flags_degenerate_coverage() {
        let good = TestInventory {
            unit: 436,
            integration: 40,
            golden: 3,
            fuzz_cases: 10_000,
            editor: 338,
            ignored: 5,
        };
        assert!(judge_test_inventory(&good).is_empty());
        let bad = TestInventory {
            unit: 10,
            integration: 0,
            golden: 0,
            fuzz_cases: 0,
            editor: 0,
            ignored: 5,
        };
        assert_eq!(judge_test_inventory(&bad).len(), 3);
    }

    #[test]
    fn workstream_ids_cover_a01_to_h20() {
        let ids = all_workstream_ids();
        assert_eq!(ids.len(), 160);
        assert_eq!(ids.first().map(String::as_str), Some("A01"));
        assert_eq!(ids.last().map(String::as_str), Some("H20"));
        assert!(ids.contains(&"C20".to_string()));
    }

    #[test]
    fn dimension_codes_are_stable() {
        let codes: Vec<&str> = ProofDimension::all().iter().map(|d| d.code()).collect();
        assert_eq!(
            codes,
            vec!["D21", "D22", "D23", "D24", "D25", "D47", "D48", "D49", "D50"]
        );
    }
}
