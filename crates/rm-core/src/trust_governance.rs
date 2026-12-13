//! Trust pack (Plan 3 domain H, H08 partner integrations /
//! H09 community & governance / H15 training &
//! certification / H20 long-horizon research): proposal
//! lifecycle, quorum voting with conflict-of-interest
//! recusal, code-owner approval checks, partner contract
//! certification, training rubric grading and research
//! experiment kill/continue decisions. Pure logic.
//!
//! Complement, not duplicate: product slice wrote
//! governance *docs* (RM-9426/9450) and training docs
//! (RM-9726..9728); plugin slice modelled marketplace
//! listing rules. This module encodes the checkable
//! decision machinery those docs describe. No hosted
//! community platform, no certification authority claim:
//! a grade computed here is a local rubric result.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProposalState {
    Draft,
    InReview,
    Accepted,
    Rejected,
    Withdrawn,
    Implemented,
}

pub fn proposal_transition_allowed(from: ProposalState, to: ProposalState) -> bool {
    use ProposalState::*;
    matches!(
        (from, to),
        (Draft, InReview)
            | (Draft, Withdrawn)
            | (InReview, Accepted)
            | (InReview, Rejected)
            | (InReview, Withdrawn)
            | (InReview, Draft) // sent back for rework
            | (Accepted, Implemented)
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoteChoice {
    Approve,
    Reject,
    Abstain,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vote {
    pub voter: String,
    pub choice: VoteChoice,
    /// Declared conflict of interest: the vote is recorded
    /// for transparency but excluded from the tally.
    pub conflicted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoteOutcome {
    Passed,
    Failed,
    NoQuorum,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub outcome: VoteOutcome,
    pub approve: u32,
    pub reject: u32,
    pub abstain: u32,
    pub recused: u32,
}

/// Quorum = minimum non-recused votes cast (abstentions
/// count toward quorum, not toward either side). Duplicate
/// voters are an error, not a double vote.
pub fn tally_votes(votes: &[Vote], quorum: u32) -> Result<Tally, String> {
    let mut seen = BTreeSet::new();
    let (mut approve, mut reject, mut abstain, mut recused) = (0, 0, 0, 0);
    for vote in votes {
        if !seen.insert(vote.voter.clone()) {
            return Err(format!("duplicate vote from '{}'", vote.voter));
        }
        if vote.conflicted {
            recused += 1;
            continue;
        }
        match vote.choice {
            VoteChoice::Approve => approve += 1,
            VoteChoice::Reject => reject += 1,
            VoteChoice::Abstain => abstain += 1,
        }
    }
    let cast = approve + reject + abstain;
    let outcome = if cast < quorum {
        VoteOutcome::NoQuorum
    } else if approve > reject {
        VoteOutcome::Passed
    } else {
        VoteOutcome::Failed
    };
    Ok(Tally {
        outcome,
        approve,
        reject,
        abstain,
        recused,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeOwnerRule {
    pub path_prefix: String,
    pub owners: BTreeSet<String>,
    pub min_approvals: u32,
}

/// Which owner rules a change touches, and whether the
/// recorded approvals satisfy them. The author can never
/// approve their own change toward a rule.
pub fn approval_problems(
    changed_paths: &[String],
    author: &str,
    approvals: &BTreeSet<String>,
    rules: &[CodeOwnerRule],
) -> Vec<String> {
    let mut problems = Vec::new();
    for rule in rules {
        let touched = changed_paths
            .iter()
            .any(|path| path.starts_with(&rule.path_prefix));
        if !touched {
            continue;
        }
        let valid = approvals
            .iter()
            .filter(|approver| approver.as_str() != author && rule.owners.contains(*approver))
            .count() as u32;
        if valid < rule.min_approvals {
            problems.push(format!(
                "{}: needs {} owner approval(s), has {valid}",
                rule.path_prefix, rule.min_approvals
            ));
        }
    }
    problems
}

/// Capabilities every partner integration contract must
/// declare, whatever the partner (DCC, web, cloud, agent).
pub const REQUIRED_PARTNER_CAPABILITIES: &[&str] = &[
    "versioned-contract",
    "error-taxonomy",
    "capability-scoping",
    "conformance-tests",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Certification {
    Certified,
    Provisional,
    NotCertified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartnerContract {
    pub partner: String,
    pub contract_major: u32,
    pub contract_minor: u32,
    pub capabilities: BTreeSet<String>,
    pub conformance_passed: u32,
    pub conformance_total: u32,
}

impl PartnerContract {
    pub fn missing_capabilities(&self) -> Vec<String> {
        REQUIRED_PARTNER_CAPABILITIES
            .iter()
            .filter(|cap| !self.capabilities.contains(**cap))
            .map(|cap| cap.to_string())
            .collect()
    }

    /// Certified = all required capabilities + every
    /// conformance test passing. Provisional = capabilities
    /// complete and >= 80% conformance. Anything else is
    /// not certified, however friendly the partner is.
    pub fn certification(&self) -> Certification {
        if !self.missing_capabilities().is_empty() || self.conformance_total == 0 {
            return Certification::NotCertified;
        }
        if self.conformance_passed == self.conformance_total {
            Certification::Certified
        } else if self.conformance_passed * 5 >= self.conformance_total * 4 {
            Certification::Provisional
        } else {
            Certification::NotCertified
        }
    }

    /// A partner built against an older contract major is
    /// compatible only within the deprecation window the
    /// release module defines; here: same major, or one
    /// behind with a migration plan flag.
    pub fn compatible_with(&self, engine_major: u32, migration_plan: bool) -> bool {
        self.contract_major == engine_major
            || (self.contract_major + 1 == engine_major && migration_plan)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RubricItem {
    pub id: String,
    pub max_points: u32,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    pub percent: f64,
    pub passed: bool,
    pub failed_required: Vec<String>,
}

/// Grade a training/certification attempt. Passing needs
/// at least 70% overall AND at least half marks on every
/// required item — a high average cannot hide a missing
/// core skill. Scores above an item's maximum are clamped
/// in the percent but reported via `failed_required` only
/// for required shortfalls; unknown item ids are errors.
pub fn grade_attempt(
    rubric: &[RubricItem],
    scores: &BTreeMap<String, u32>,
) -> Result<Grade, String> {
    let known: BTreeSet<&str> = rubric.iter().map(|item| item.id.as_str()).collect();
    for id in scores.keys() {
        if !known.contains(id.as_str()) {
            return Err(format!("score for unknown rubric item '{id}'"));
        }
    }
    let total_max: u32 = rubric.iter().map(|item| item.max_points).sum();
    if total_max == 0 {
        return Err("rubric has no points".to_string());
    }
    let mut earned = 0u32;
    let mut failed_required = Vec::new();
    for item in rubric {
        let score = scores
            .get(&item.id)
            .copied()
            .unwrap_or(0)
            .min(item.max_points);
        earned += score;
        if item.required && score * 2 < item.max_points {
            failed_required.push(item.id.clone());
        }
    }
    let percent = f64::from(earned) * 100.0 / f64::from(total_max);
    Ok(Grade {
        percent,
        passed: percent >= 70.0 && failed_required.is_empty(),
        failed_required,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExperimentDecision {
    Continue,
    Kill,
    Ship,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResearchExperiment {
    pub id: String,
    pub hypothesis: String,
    pub metric: String,
    pub baseline: f64,
    pub target: f64,
    pub budget_days: u32,
    pub spent_days: u32,
    pub exit_criteria: String,
}

impl ResearchExperiment {
    pub fn validate(&self) -> Result<(), String> {
        if self.hypothesis.trim().is_empty() {
            return Err(format!("{}: no hypothesis stated", self.id));
        }
        if self.metric.trim().is_empty() {
            return Err(format!("{}: no metric named", self.id));
        }
        if self.exit_criteria.trim().is_empty() {
            return Err(format!(
                "{}: no exit criteria — unbounded research",
                self.id
            ));
        }
        if self.budget_days == 0 {
            return Err(format!("{}: zero budget is not an experiment", self.id));
        }
        if !self.baseline.is_finite() || !self.target.is_finite() {
            return Err(format!("{}: baseline/target must be finite", self.id));
        }
        if self.baseline == self.target {
            return Err(format!(
                "{}: target equals baseline; nothing to prove",
                self.id
            ));
        }
        Ok(())
    }

    /// Bounded-experiment decision: target met = Ship;
    /// budget exhausted without target = Kill; otherwise
    /// Continue. Direction-agnostic (works for lower- and
    /// higher-is-better metrics).
    pub fn decide(&self, measured: f64) -> ExperimentDecision {
        let higher_is_better = self.target > self.baseline;
        let met = if higher_is_better {
            measured >= self.target
        } else {
            measured <= self.target
        };
        if met {
            ExperimentDecision::Ship
        } else if self.spent_days >= self.budget_days {
            ExperimentDecision::Kill
        } else {
            ExperimentDecision::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vote(voter: &str, choice: VoteChoice, conflicted: bool) -> Vote {
        Vote {
            voter: voter.into(),
            choice,
            conflicted,
        }
    }

    #[test]
    fn proposal_lifecycle() {
        assert!(proposal_transition_allowed(
            ProposalState::Draft,
            ProposalState::InReview
        ));
        assert!(proposal_transition_allowed(
            ProposalState::Accepted,
            ProposalState::Implemented
        ));
        assert!(!proposal_transition_allowed(
            ProposalState::Rejected,
            ProposalState::Accepted
        ));
    }

    #[test]
    fn voting_quorum_and_recusal() {
        let votes = vec![
            vote("a", VoteChoice::Approve, false),
            vote("b", VoteChoice::Approve, false),
            vote("c", VoteChoice::Reject, true), // recused
            vote("d", VoteChoice::Abstain, false),
        ];
        let tally = tally_votes(&votes, 3).unwrap();
        assert_eq!(tally.outcome, VoteOutcome::Passed);
        assert_eq!(tally.recused, 1);
        assert_eq!(
            tally_votes(&votes, 4).unwrap().outcome,
            VoteOutcome::NoQuorum
        );
        let dup = vec![
            vote("a", VoteChoice::Approve, false),
            vote("a", VoteChoice::Reject, false),
        ];
        assert!(tally_votes(&dup, 1).is_err());
    }

    #[test]
    fn code_owner_approvals_exclude_author() {
        let rules = vec![CodeOwnerRule {
            path_prefix: "crates/rm-core/".into(),
            owners: BTreeSet::from(["maintainer".to_string(), "author".to_string()]),
            min_approvals: 1,
        }];
        let paths = vec!["crates/rm-core/src/lib.rs".to_string()];
        let self_only = BTreeSet::from(["author".to_string()]);
        assert_eq!(
            approval_problems(&paths, "author", &self_only, &rules).len(),
            1
        );
        let with_owner = BTreeSet::from(["author".to_string(), "maintainer".to_string()]);
        assert!(approval_problems(&paths, "author", &with_owner, &rules).is_empty());
        let untouched = vec!["docs/readme.md".to_string()];
        assert!(approval_problems(&untouched, "author", &self_only, &rules).is_empty());
    }

    #[test]
    fn partner_certification_thresholds() {
        let mut contract = PartnerContract {
            partner: "example-dcc".into(),
            contract_major: 1,
            contract_minor: 2,
            capabilities: REQUIRED_PARTNER_CAPABILITIES
                .iter()
                .map(|s| s.to_string())
                .collect(),
            conformance_passed: 10,
            conformance_total: 10,
        };
        assert_eq!(contract.certification(), Certification::Certified);
        contract.conformance_passed = 8;
        assert_eq!(contract.certification(), Certification::Provisional);
        contract.conformance_passed = 7;
        assert_eq!(contract.certification(), Certification::NotCertified);
        contract.capabilities.remove("error-taxonomy");
        contract.conformance_passed = 10;
        assert_eq!(contract.certification(), Certification::NotCertified);
        assert!(contract.compatible_with(1, false));
        assert!(!contract.compatible_with(2, false));
        assert!(contract.compatible_with(2, true));
    }

    #[test]
    fn rubric_grading_required_items() {
        let rubric = vec![
            RubricItem {
                id: "rigging".into(),
                max_points: 50,
                required: true,
            },
            RubricItem {
                id: "polish".into(),
                max_points: 50,
                required: false,
            },
        ];
        let strong = BTreeMap::from([("rigging".to_string(), 40), ("polish".to_string(), 40)]);
        let grade = grade_attempt(&rubric, &strong).unwrap();
        assert!(grade.passed);
        assert_eq!(grade.percent, 80.0);
        // High average, missing core skill: fail.
        let lopsided = BTreeMap::from([("rigging".to_string(), 20), ("polish".to_string(), 50)]);
        let grade = grade_attempt(&rubric, &lopsided).unwrap();
        assert!(!grade.passed);
        assert_eq!(grade.failed_required, vec!["rigging".to_string()]);
        assert!(grade_attempt(&rubric, &BTreeMap::from([("nope".to_string(), 1)])).is_err());
    }

    #[test]
    fn research_experiment_decisions() {
        let experiment = ResearchExperiment {
            id: "exp-1".into(),
            hypothesis: "GPU paint matches CPU parity".into(),
            metric: "parity-diff".into(),
            baseline: 1.0,
            target: 0.01,
            budget_days: 30,
            spent_days: 10,
            exit_criteria: "ship at parity, kill at budget end".into(),
        };
        assert!(experiment.validate().is_ok());
        assert_eq!(experiment.decide(0.005), ExperimentDecision::Ship);
        assert_eq!(experiment.decide(0.5), ExperimentDecision::Continue);
        let spent = ResearchExperiment {
            spent_days: 30,
            ..experiment.clone()
        };
        assert_eq!(spent.decide(0.5), ExperimentDecision::Kill);
        let unbounded = ResearchExperiment {
            exit_criteria: String::new(),
            ..experiment
        };
        assert!(unbounded.validate().is_err());
    }
}
