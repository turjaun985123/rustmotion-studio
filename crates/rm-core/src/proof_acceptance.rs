//! Acceptance-demo judging and cross-domain release gate
//! (Phase A write-all, verification/proof pack).
//!
//! Plan 3 dimensions: D48 (acceptance demo) and D47
//! (release gate) primary. Cross-domain: each domain A-H
//! demonstrates its workstream with an end-to-end scenario
//! and merges/releases through one gate shape.
//!
//! Complement, not duplicate: `trust_release` models
//! semver, channels, deprecation and a release checklist
//! (H03); `product-release-policy` is the policy doc;
//! pipeline G20 acceptance and product acceptance docs
//! carry domain scenarios. This module is the judging
//! machinery: scenario step results, the honest
//! "undecidable on software rendering" verdict for
//! hardware criteria (CI llvmpipe numbers are correctness
//! proof, never GPU performance; real-GPU verdicts belong
//! to the user's Vega 7 PC), human-eyeball requirements,
//! waiver discipline, and rollback readiness.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CriterionKind {
    /// Checkable by a machine from artifacts/numbers.
    Machine,
    /// Needs a human looking at stills/video/UI. Green CI
    /// never substitutes for this (workspace law).
    HumanEyeball,
    /// Needs real hardware (GPU, device, display).
    RealHardware,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceCriterion {
    pub id: String,
    pub statement: String,
    pub kind: CriterionKind,
    /// Blocking criteria decide the demo; non-blocking are
    /// recorded flaws, named in the report either way.
    pub blocking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CriterionOutcome {
    Passed,
    Failed,
    /// Not run / not yet judged.
    Pending,
    /// Environment cannot decide it (e.g. hardware
    /// criterion judged from llvmpipe output).
    UndecidableHere,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CriterionResult {
    pub criterion_id: String,
    pub outcome: CriterionOutcome,
    /// Evidence location or note; required for Passed.
    pub evidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcceptanceVerdict {
    /// All blocking criteria passed with evidence.
    Accepted,
    /// Blocking failures, named.
    Rejected(Vec<String>),
    /// Blocking criteria pending/undecidable: not accepted,
    /// not rejected — the honest middle state. Callers must
    /// not round this up to Accepted.
    AwaitingVerdict(Vec<String>),
}

/// Judge an acceptance demo. Rules:
/// - a Passed criterion without evidence does not count;
/// - blocking Failed => Rejected;
/// - blocking Pending/UndecidableHere => AwaitingVerdict;
/// - non-blocking failures are tolerated only because they
///   are recorded in the results the caller reports.
pub fn judge_acceptance(
    criteria: &[AcceptanceCriterion],
    results: &[CriterionResult],
) -> AcceptanceVerdict {
    if criteria.is_empty() {
        return AcceptanceVerdict::AwaitingVerdict(vec![
            "acceptance demo has no criteria: nothing was demonstrated".to_string(),
        ]);
    }
    let mut rejected = Vec::new();
    let mut awaiting = Vec::new();
    for criterion in criteria {
        let result = results.iter().find(|r| r.criterion_id == criterion.id);
        let outcome = match result {
            None => CriterionOutcome::Pending,
            Some(r) if r.outcome == CriterionOutcome::Passed && r.evidence.trim().is_empty() => {
                awaiting.push(format!(
                    "{}: passed without evidence does not count",
                    criterion.id
                ));
                continue;
            }
            Some(r) => r.outcome,
        };
        if !criterion.blocking {
            continue;
        }
        match outcome {
            CriterionOutcome::Passed => {}
            CriterionOutcome::Failed => {
                rejected.push(format!("{}: {}", criterion.id, criterion.statement));
            }
            CriterionOutcome::Pending | CriterionOutcome::UndecidableHere => {
                awaiting.push(format!(
                    "{}: {:?} ({:?} criterion)",
                    criterion.id, outcome, criterion.kind
                ));
            }
        }
    }
    if !rejected.is_empty() {
        AcceptanceVerdict::Rejected(rejected)
    } else if !awaiting.is_empty() {
        AcceptanceVerdict::AwaitingVerdict(awaiting)
    } else {
        AcceptanceVerdict::Accepted
    }
}

/// Environment honesty: a RealHardware criterion judged in
/// a software-rendering environment is UndecidableHere by
/// construction, whatever number was measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JudgeEnvironment {
    CiSoftwareRender,
    UserRealHardware,
    BrowserHeadless,
    BrowserRealDevice,
}

pub fn outcome_in_environment(
    kind: CriterionKind,
    environment: JudgeEnvironment,
    measured_pass: bool,
) -> CriterionOutcome {
    match (kind, environment) {
        (CriterionKind::RealHardware, JudgeEnvironment::CiSoftwareRender)
        | (CriterionKind::RealHardware, JudgeEnvironment::BrowserHeadless) => {
            CriterionOutcome::UndecidableHere
        }
        (CriterionKind::HumanEyeball, JudgeEnvironment::CiSoftwareRender)
        | (CriterionKind::HumanEyeball, JudgeEnvironment::BrowserHeadless) => {
            // Stills can be produced in CI, but the eyeball
            // verdict itself is still pending a human.
            CriterionOutcome::Pending
        }
        _ => {
            if measured_pass {
                CriterionOutcome::Passed
            } else {
                CriterionOutcome::Failed
            }
        }
    }
}

/// One domain's input to the cross-domain release gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainGateInput {
    /// Domain letter A-H plus workstream, e.g. `C20`.
    pub workstream: String,
    pub ci_green: bool,
    pub golden_passing: bool,
    pub docs_updated: bool,
    pub migration_checked: bool,
    pub acceptance: AcceptanceVerdict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiver {
    pub workstream: String,
    /// Which requirement is waived, by name.
    pub requirement: String,
    pub approver: String,
    pub reason: String,
    /// Unix seconds; caller supplies time.
    pub expires_unix: i64,
}

/// Requirements that can never be waived: a red CI or a
/// failing golden is evidence the change is broken, and
/// waiving evidence is how broken releases ship.
pub const NON_WAIVABLE: [&str; 2] = ["ci_green", "golden_passing"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReleaseVerdict {
    Ready,
    Blocked(Vec<String>),
}

/// Aggregate the release gate across domains. A requirement
/// is satisfied when true, or waived by an unexpired waiver
/// with approver and reason (non-waivable excluded).
/// Acceptance must be Accepted; AwaitingVerdict blocks a
/// release exactly like Rejected, but is reported as
/// awaiting so the owner knows what to go and judge.
pub fn judge_release_gate(
    inputs: &[DomainGateInput],
    waivers: &[Waiver],
    now_unix: i64,
) -> ReleaseVerdict {
    if inputs.is_empty() {
        return ReleaseVerdict::Blocked(vec!["release gate has no domain inputs".to_string()]);
    }
    let mut blocked = Vec::new();
    for input in inputs {
        let requirements = [
            ("ci_green", input.ci_green),
            ("golden_passing", input.golden_passing),
            ("docs_updated", input.docs_updated),
            ("migration_checked", input.migration_checked),
        ];
        for (name, satisfied) in requirements {
            if satisfied {
                continue;
            }
            if NON_WAIVABLE.contains(&name) {
                blocked.push(format!(
                    "{}: {name} is false and non-waivable",
                    input.workstream
                ));
                continue;
            }
            let waived = waivers.iter().any(|w| {
                w.workstream == input.workstream
                    && w.requirement == name
                    && !w.approver.trim().is_empty()
                    && !w.reason.trim().is_empty()
                    && w.expires_unix > now_unix
            });
            if !waived {
                blocked.push(format!(
                    "{}: {name} is false and not validly waived",
                    input.workstream
                ));
            }
        }
        match &input.acceptance {
            AcceptanceVerdict::Accepted => {}
            AcceptanceVerdict::Rejected(lines) => {
                blocked.push(format!(
                    "{}: acceptance rejected ({})",
                    input.workstream,
                    lines.join("; ")
                ));
            }
            AcceptanceVerdict::AwaitingVerdict(lines) => {
                blocked.push(format!(
                    "{}: acceptance awaiting verdict ({})",
                    input.workstream,
                    lines.join("; ")
                ));
            }
        }
    }
    if blocked.is_empty() {
        ReleaseVerdict::Ready
    } else {
        ReleaseVerdict::Blocked(blocked)
    }
}

/// Rollback readiness: a release is not ready unless the
/// way back is named before it is needed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackPlan {
    pub previous_version: String,
    /// Exact steps, in order; empty is not a plan.
    pub steps: Vec<String>,
    /// Format/data migration is reversible, or the plan
    /// states the data-loss boundary explicitly.
    pub data_boundary_stated: bool,
    pub drilled: bool,
}

pub fn judge_rollback(plan: &RollbackPlan) -> Vec<String> {
    let mut problems = Vec::new();
    if plan.previous_version.trim().is_empty() {
        problems.push("rollback plan names no previous version".to_string());
    }
    if plan.steps.is_empty() || plan.steps.iter().any(|s| s.trim().is_empty()) {
        problems.push("rollback plan needs non-empty ordered steps".to_string());
    }
    if !plan.data_boundary_stated {
        problems.push(
            "rollback plan must state the data/migration boundary (what survives, what is lost)"
                .to_string(),
        );
    }
    if !plan.drilled {
        problems.push("rollback has never been drilled".to_string());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn criterion(id: &str, kind: CriterionKind, blocking: bool) -> AcceptanceCriterion {
        AcceptanceCriterion {
            id: id.to_string(),
            statement: format!("criterion {id}"),
            kind,
            blocking,
        }
    }

    fn result(id: &str, outcome: CriterionOutcome) -> CriterionResult {
        CriterionResult {
            criterion_id: id.to_string(),
            outcome,
            evidence: "output/proof".to_string(),
        }
    }

    #[test]
    fn accepted_only_when_blocking_criteria_pass_with_evidence() {
        let criteria = vec![
            criterion("renders", CriterionKind::Machine, true),
            criterion("looks-right", CriterionKind::HumanEyeball, true),
            criterion("nice-to-have", CriterionKind::Machine, false),
        ];
        let results = vec![
            result("renders", CriterionOutcome::Passed),
            result("looks-right", CriterionOutcome::Passed),
            result("nice-to-have", CriterionOutcome::Failed),
        ];
        assert_eq!(
            judge_acceptance(&criteria, &results),
            AcceptanceVerdict::Accepted
        );
    }

    #[test]
    fn pending_human_verdict_is_awaiting_not_accepted() {
        let criteria = vec![criterion("looks-right", CriterionKind::HumanEyeball, true)];
        let results = vec![result("looks-right", CriterionOutcome::Pending)];
        assert!(matches!(
            judge_acceptance(&criteria, &results),
            AcceptanceVerdict::AwaitingVerdict(_)
        ));
        assert!(matches!(
            judge_acceptance(&criteria, &[]),
            AcceptanceVerdict::AwaitingVerdict(_)
        ));
    }

    #[test]
    fn passed_without_evidence_and_blocking_failure() {
        let criteria = vec![criterion("renders", CriterionKind::Machine, true)];
        let mut no_evidence = result("renders", CriterionOutcome::Passed);
        no_evidence.evidence = String::new();
        assert!(matches!(
            judge_acceptance(&criteria, &[no_evidence]),
            AcceptanceVerdict::AwaitingVerdict(_)
        ));
        assert!(matches!(
            judge_acceptance(&criteria, &[result("renders", CriterionOutcome::Failed)]),
            AcceptanceVerdict::Rejected(_)
        ));
    }

    #[test]
    fn hardware_criterion_is_undecidable_on_software_render() {
        assert_eq!(
            outcome_in_environment(
                CriterionKind::RealHardware,
                JudgeEnvironment::CiSoftwareRender,
                true
            ),
            CriterionOutcome::UndecidableHere
        );
        assert_eq!(
            outcome_in_environment(
                CriterionKind::RealHardware,
                JudgeEnvironment::UserRealHardware,
                true
            ),
            CriterionOutcome::Passed
        );
        assert_eq!(
            outcome_in_environment(
                CriterionKind::HumanEyeball,
                JudgeEnvironment::CiSoftwareRender,
                true
            ),
            CriterionOutcome::Pending
        );
        assert_eq!(
            outcome_in_environment(
                CriterionKind::Machine,
                JudgeEnvironment::CiSoftwareRender,
                false
            ),
            CriterionOutcome::Failed
        );
    }

    fn domain_input() -> DomainGateInput {
        DomainGateInput {
            workstream: "C20".to_string(),
            ci_green: true,
            golden_passing: true,
            docs_updated: true,
            migration_checked: true,
            acceptance: AcceptanceVerdict::Accepted,
        }
    }

    #[test]
    fn release_ready_when_all_domains_satisfied() {
        assert_eq!(
            judge_release_gate(&[domain_input()], &[], 1_000),
            ReleaseVerdict::Ready
        );
        assert!(matches!(
            judge_release_gate(&[], &[], 1_000),
            ReleaseVerdict::Blocked(_)
        ));
    }

    #[test]
    fn ci_and_golden_are_non_waivable() {
        let mut input = domain_input();
        input.ci_green = false;
        let waiver = Waiver {
            workstream: "C20".to_string(),
            requirement: "ci_green".to_string(),
            approver: "maintainer".to_string(),
            reason: "known flake".to_string(),
            expires_unix: 9_999,
        };
        assert!(matches!(
            judge_release_gate(&[input], &[waiver], 1_000),
            ReleaseVerdict::Blocked(_)
        ));
    }

    #[test]
    fn docs_waiver_needs_approver_reason_and_fresh_expiry() {
        let mut input = domain_input();
        input.docs_updated = false;
        let good = Waiver {
            workstream: "C20".to_string(),
            requirement: "docs_updated".to_string(),
            approver: "maintainer".to_string(),
            reason: "docs PR follows in same release".to_string(),
            expires_unix: 9_999,
        };
        assert_eq!(
            judge_release_gate(
                std::slice::from_ref(&input),
                std::slice::from_ref(&good),
                1_000
            ),
            ReleaseVerdict::Ready
        );
        let mut expired = good;
        expired.expires_unix = 500;
        assert!(matches!(
            judge_release_gate(&[input], &[expired], 1_000),
            ReleaseVerdict::Blocked(_)
        ));
    }

    #[test]
    fn awaiting_acceptance_blocks_release() {
        let mut input = domain_input();
        input.acceptance = AcceptanceVerdict::AwaitingVerdict(vec!["looks-right".to_string()]);
        match judge_release_gate(&[input], &[], 1_000) {
            ReleaseVerdict::Blocked(lines) => {
                assert!(lines[0].contains("awaiting"), "{lines:?}");
            }
            other => panic!("expected Blocked, got {other:?}"),
        }
    }

    #[test]
    fn rollback_plan_must_be_named_bounded_and_drilled() {
        let good = RollbackPlan {
            previous_version: "0.1.0".to_string(),
            steps: vec![
                "reinstall previous tag".to_string(),
                "restore project backup".to_string(),
            ],
            data_boundary_stated: true,
            drilled: true,
        };
        assert!(judge_rollback(&good).is_empty());
        let bad = RollbackPlan {
            previous_version: String::new(),
            steps: Vec::new(),
            data_boundary_stated: false,
            drilled: false,
        };
        assert_eq!(judge_rollback(&bad).len(), 4);
    }
}
