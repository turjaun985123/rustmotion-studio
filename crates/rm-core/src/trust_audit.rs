//! Trust pack (Plan 3 domain H, H02 supply chain / H09
//! governance / H18 incident evidence): build attestations,
//! chain-of-custody validation, decision records (ADRs) and
//! release evidence-bundle completeness with non-waivable
//! items. Pure validation over plain data; no signing keys,
//! no network, no claim that a digest was verified against
//! real bytes — that is fix-phase/CI work.
//!
//! Complement, not duplicate: security slice modelled the
//! hash-chained audit trail, SBOM and provenance records
//! (H02 x D15/D49). This module adds custody continuity,
//! decision-record lifecycle and *waiver discipline* for
//! evidence bundles (who may waive what, until when).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A SHA-256 digest as 64 lowercase hex characters.
pub fn is_valid_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRef {
    pub id: String,
    pub digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attestation {
    pub artifact_id: String,
    pub artifact_digest: String,
    pub builder: String,
    pub tool_version: String,
    pub inputs: Vec<InputRef>,
    pub started_day: i64,
    pub finished_day: i64,
    /// Claimed reproducible; a claim, not a proof — the
    /// double-build check lives in CI (security slice).
    pub reproducible_claim: bool,
}

impl Attestation {
    /// Structural problems, accumulated. `release_artifact`
    /// raises the bar: inputs must be named, builder must
    /// not be a personal workstation label.
    pub fn problems(&self, release_artifact: bool) -> Vec<String> {
        let mut problems = Vec::new();
        if self.artifact_id.trim().is_empty() {
            problems.push("attestation has no artifact id".to_string());
        }
        if !is_valid_digest(&self.artifact_digest) {
            problems.push(format!(
                "{}: artifact digest is not sha256 hex",
                self.artifact_id
            ));
        }
        if self.builder.trim().is_empty() {
            problems.push(format!("{}: builder not named", self.artifact_id));
        }
        if release_artifact && self.builder == "local-workstation" {
            problems.push(format!(
                "{}: release artifacts must come from CI, not a workstation",
                self.artifact_id
            ));
        }
        if self.tool_version.trim().is_empty() {
            problems.push(format!("{}: tool version not recorded", self.artifact_id));
        }
        if release_artifact && self.inputs.is_empty() {
            problems.push(format!(
                "{}: release attestation names no inputs",
                self.artifact_id
            ));
        }
        let mut seen = BTreeSet::new();
        for input in &self.inputs {
            if !seen.insert(input.id.clone()) {
                problems.push(format!(
                    "{}: duplicate input '{}'",
                    self.artifact_id, input.id
                ));
            }
            if !is_valid_digest(&input.digest) {
                problems.push(format!(
                    "{}: input '{}' digest is not sha256 hex",
                    self.artifact_id, input.id
                ));
            }
        }
        if self.finished_day < self.started_day {
            problems.push(format!("{}: finished before it started", self.artifact_id));
        }
        problems
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustodyEvent {
    pub artifact_id: String,
    /// `None` only for the creation event.
    pub from_actor: Option<String>,
    pub to_actor: String,
    pub day: i64,
    pub action: String,
}

/// Validate custody continuity for one artifact: creation
/// first, every handoff's `from` equals the previous `to`,
/// days never regress, actors/actions named. Gaps are the
/// finding — an artifact whose custody has a hole cannot
/// be trusted for release or incident evidence.
pub fn custody_problems(events: &[CustodyEvent]) -> Vec<String> {
    let mut problems = Vec::new();
    if events.is_empty() {
        return vec!["no custody events recorded".to_string()];
    }
    let artifact = &events[0].artifact_id;
    let mut previous_to: Option<&str> = None;
    let mut previous_day: Option<i64> = None;
    for (index, event) in events.iter().enumerate() {
        if &event.artifact_id != artifact {
            problems.push(format!("event {index}: mixes artifact ids"));
        }
        if event.to_actor.trim().is_empty() {
            problems.push(format!("event {index}: empty receiving actor"));
        }
        if event.action.trim().is_empty() {
            problems.push(format!("event {index}: empty action"));
        }
        match (index, &event.from_actor, previous_to) {
            (0, Some(_), _) => {
                problems.push("first custody event must be creation (from = none)".to_string())
            }
            (0, None, _) => {}
            (_, None, _) => problems.push(format!("event {index}: missing handing-off actor")),
            (_, Some(from), Some(prev)) if from != prev => problems.push(format!(
                "event {index}: custody gap — handed off by '{from}', previous holder was '{prev}'"
            )),
            _ => {}
        }
        if let Some(prev_day) = previous_day {
            if event.day < prev_day {
                problems.push(format!("event {index}: day regresses"));
            }
        }
        previous_to = Some(&event.to_actor);
        previous_day = Some(event.day);
    }
    problems
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionStatus {
    Proposed,
    Accepted,
    Rejected,
    Superseded,
}

/// Allowed ADR lifecycle transitions. Accepted decisions are
/// never edited back to Proposed; they are superseded by a
/// new record so history stays readable.
pub fn decision_transition_allowed(from: DecisionStatus, to: DecisionStatus) -> bool {
    use DecisionStatus::*;
    matches!(
        (from, to),
        (Proposed, Accepted)
            | (Proposed, Rejected)
            | (Accepted, Superseded)
            | (Rejected, Superseded)
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionRecord {
    /// `ADR-` followed by at least 4 digits, e.g. `ADR-0007`.
    pub id: String,
    pub title: String,
    pub status: DecisionStatus,
    pub supersedes: Option<String>,
    pub deciders: Vec<String>,
    pub day: i64,
}

pub fn is_valid_decision_id(id: &str) -> bool {
    id.strip_prefix("ADR-")
        .map(|rest| rest.len() >= 4 && rest.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or(false)
}

impl DecisionRecord {
    pub fn problems(&self, known_ids: &BTreeSet<String>) -> Vec<String> {
        let mut problems = Vec::new();
        if !is_valid_decision_id(&self.id) {
            problems.push(format!("decision id '{}' is not ADR-NNNN", self.id));
        }
        if self.title.trim().is_empty() {
            problems.push(format!("{}: empty title", self.id));
        }
        if self.status == DecisionStatus::Accepted && self.deciders.is_empty() {
            problems.push(format!("{}: accepted with no named deciders", self.id));
        }
        if let Some(superseded) = &self.supersedes {
            if superseded == &self.id {
                problems.push(format!("{}: supersedes itself", self.id));
            } else if !known_ids.contains(superseded) {
                problems.push(format!("{}: supersedes unknown '{superseded}'", self.id));
            }
            if self.status == DecisionStatus::Proposed {
                problems.push(format!(
                    "{}: a proposal cannot supersede until accepted",
                    self.id
                ));
            }
        }
        problems
    }
}

/// Evidence kinds every release bundle must carry.
pub const REQUIRED_EVIDENCE: &[&str] = &[
    "sbom",
    "provenance",
    "test-report",
    "changelog",
    "compat-matrix",
];

/// Kinds no waiver can excuse: without them there is
/// nothing to trust, only something to hope.
pub const NON_WAIVABLE_EVIDENCE: &[&str] = &["sbom", "provenance"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceWaiver {
    pub kind: String,
    pub reason: String,
    pub approved_by: String,
    pub expires_day: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub release_version: String,
    /// kind -> sha256 hex digest of the evidence artifact.
    pub items: BTreeMap<String, String>,
    pub waivers: Vec<EvidenceWaiver>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleVerdict {
    pub complete: bool,
    pub missing: Vec<String>,
    pub waived: Vec<String>,
    pub invalid: Vec<String>,
}

impl EvidenceBundle {
    /// Completeness at `now_day`: present-and-valid, or
    /// covered by an unexpired waiver from a named approver
    /// (non-waivable kinds never count as waived).
    pub fn verdict(&self, now_day: i64) -> BundleVerdict {
        let mut missing = Vec::new();
        let mut waived = Vec::new();
        let mut invalid = Vec::new();
        for (kind, digest) in &self.items {
            if !is_valid_digest(digest) {
                invalid.push(format!("{kind}: digest is not sha256 hex"));
            }
        }
        for kind in REQUIRED_EVIDENCE {
            let present = self
                .items
                .get(*kind)
                .is_some_and(|digest| is_valid_digest(digest));
            if present {
                continue;
            }
            let waiver = self.waivers.iter().find(|w| {
                w.kind == *kind
                    && !NON_WAIVABLE_EVIDENCE.contains(kind)
                    && w.expires_day >= now_day
                    && !w.approved_by.trim().is_empty()
                    && !w.reason.trim().is_empty()
            });
            match waiver {
                Some(_) => waived.push(kind.to_string()),
                None => missing.push(kind.to_string()),
            }
        }
        BundleVerdict {
            complete: missing.is_empty() && invalid.is_empty(),
            missing,
            waived,
            invalid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: char) -> String {
        std::iter::repeat_n(byte, 64).collect()
    }

    fn attestation() -> Attestation {
        Attestation {
            artifact_id: "rustmotion-0.2.0-linux".into(),
            artifact_digest: digest('a'),
            builder: "github-actions".into(),
            tool_version: "rustc 1.8x".into(),
            inputs: vec![InputRef {
                id: "Cargo.lock".into(),
                digest: digest('b'),
            }],
            started_day: 10,
            finished_day: 10,
            reproducible_claim: true,
        }
    }

    #[test]
    fn digest_shape() {
        assert!(is_valid_digest(&digest('f')));
        assert!(!is_valid_digest("abc"));
        assert!(!is_valid_digest(&digest('g')));
        assert!(!is_valid_digest(&digest('A')));
    }

    #[test]
    fn attestation_problems_accumulate() {
        assert!(attestation().problems(true).is_empty());
        let mut bad = attestation();
        bad.builder = "local-workstation".into();
        bad.inputs.clear();
        bad.finished_day = 9;
        let problems = bad.problems(true);
        assert_eq!(problems.len(), 3);
        // Same record is tolerable for a non-release artifact
        // except the time regression.
        assert_eq!(bad.problems(false).len(), 1);
    }

    #[test]
    fn custody_gap_is_detected() {
        let events = vec![
            CustodyEvent {
                artifact_id: "a1".into(),
                from_actor: None,
                to_actor: "ci".into(),
                day: 1,
                action: "built".into(),
            },
            CustodyEvent {
                artifact_id: "a1".into(),
                from_actor: Some("ci".into()),
                to_actor: "release".into(),
                day: 2,
                action: "published".into(),
            },
        ];
        assert!(custody_problems(&events).is_empty());
        let mut gapped = events.clone();
        gapped[1].from_actor = Some("someone-else".into());
        assert_eq!(custody_problems(&gapped).len(), 1);
        assert_eq!(custody_problems(&[]).len(), 1);
    }

    #[test]
    fn decision_record_rules() {
        assert!(is_valid_decision_id("ADR-0007"));
        assert!(!is_valid_decision_id("ADR-7"));
        assert!(!is_valid_decision_id("RFC-0007"));
        assert!(decision_transition_allowed(
            DecisionStatus::Proposed,
            DecisionStatus::Accepted
        ));
        assert!(!decision_transition_allowed(
            DecisionStatus::Accepted,
            DecisionStatus::Proposed
        ));
        let record = DecisionRecord {
            id: "ADR-0008".into(),
            title: "Local-first entitlements".into(),
            status: DecisionStatus::Accepted,
            supersedes: Some("ADR-0003".into()),
            deciders: vec!["maintainer".into()],
            day: 100,
        };
        assert!(record
            .problems(&BTreeSet::from(["ADR-0003".to_string()]))
            .is_empty());
        assert_eq!(record.problems(&BTreeSet::new()).len(), 1);
    }

    #[test]
    fn evidence_bundle_waiver_discipline() {
        let mut items = BTreeMap::new();
        for kind in REQUIRED_EVIDENCE {
            items.insert(kind.to_string(), digest('c'));
        }
        let full = EvidenceBundle {
            release_version: "0.2.0".into(),
            items: items.clone(),
            waivers: vec![],
        };
        assert!(full.verdict(100).complete);

        items.remove("compat-matrix");
        items.remove("sbom");
        let waived_bundle = EvidenceBundle {
            release_version: "0.2.0".into(),
            items,
            waivers: vec![
                EvidenceWaiver {
                    kind: "compat-matrix".into(),
                    reason: "matrix job flaky, rerun scheduled".into(),
                    approved_by: "maintainer".into(),
                    expires_day: 110,
                },
                EvidenceWaiver {
                    kind: "sbom".into(),
                    reason: "skip it".into(),
                    approved_by: "maintainer".into(),
                    expires_day: 110,
                },
            ],
        };
        let verdict = waived_bundle.verdict(100);
        assert!(!verdict.complete); // sbom is non-waivable
        assert_eq!(verdict.waived, vec!["compat-matrix".to_string()]);
        assert_eq!(verdict.missing, vec!["sbom".to_string()]);
        // Expired waiver no longer covers.
        let later = waived_bundle.verdict(111);
        assert_eq!(later.missing.len(), 2);
    }
}
