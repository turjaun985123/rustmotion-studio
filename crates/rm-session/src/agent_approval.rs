//! Agentic Studio pack (Plan 3, domain A): human approval and
//! intervention, autonomy levels, review/diff proposals.
//!
//! Covers A12 (human approval and intervention,
//! RM-2551..RM-2600) at the pure-logic layer. Phase A
//! write-all: not yet wired into `lib.rs`; Phase B adds the
//! `mod` line and runs CI. Self-contained (std + serde).
//! Time is an abstract tick supplied by the caller (D11).
//!
//! Outcome (D01): humans can inspect, approve, reject or take
//! over risky agent actions. Autonomy is an explicit level,
//! every action class maps to allow / ask / deny with a reason,
//! approval requests have a lifecycle with expiry, and agent
//! edits arrive as reviewable diff proposals with a revert
//! plan (D18/D19/D38).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_APPROVAL_SCHEMA_VERSION: u32 = 1;

/// How much an agent may do without asking (D02/D14).
/// Ordered: higher = more autonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutonomyLevel {
    /// Observe only; every mutation needs approval.
    Observe,
    /// Reversible edits allowed; risky actions ask.
    Assisted,
    /// Most work allowed; destructive/external/publish ask.
    Supervised,
    /// Only publish + spend above budget ask.
    Autonomous,
    /// No gates except hard policy denies. Human opt-in only.
    Unrestricted,
}

impl AutonomyLevel {
    pub const fn as_str(&self) -> &'static str {
        match self {
            AutonomyLevel::Observe => "observe",
            AutonomyLevel::Assisted => "assisted",
            AutonomyLevel::Supervised => "supervised",
            AutonomyLevel::Autonomous => "autonomous",
            AutonomyLevel::Unrestricted => "unrestricted",
        }
    }
}

/// Risk class of a proposed action (mirrors registry approval
/// classes plus external/spend).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionRisk {
    ReadOnly,
    ReversibleEdit,
    Expensive,
    Destructive,
    External,
    Publish,
}

impl ActionRisk {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ActionRisk::ReadOnly => "read_only",
            ActionRisk::ReversibleEdit => "reversible_edit",
            ActionRisk::Expensive => "expensive",
            ActionRisk::Destructive => "destructive",
            ActionRisk::External => "external",
            ActionRisk::Publish => "publish",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyDecision {
    Allow,
    RequireApproval { reason: String },
    Deny { reason: String },
}

impl PolicyDecision {
    pub fn is_allow(&self) -> bool {
        matches!(self, PolicyDecision::Allow)
    }
}

/// Inputs to the approval policy (D02). Cost is in abstract
/// units; `budget_units` is the remaining approved budget.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub risk: ActionRisk,
    pub estimated_cost_units: u64,
    pub budget_units: u64,
    /// Action touches content flagged untrusted (A13 overlap):
    /// never auto-allowed above read-only.
    pub from_untrusted_content: bool,
}

/// The approval policy (A12 core, D38). Pure and total: every
/// (level, risk, cost) combination yields a decision with a
/// human-readable reason when it is not a plain allow.
pub fn decide(level: AutonomyLevel, request: &ActionRequest) -> PolicyDecision {
    if request.risk == ActionRisk::ReadOnly {
        return PolicyDecision::Allow;
    }
    if request.from_untrusted_content && level != AutonomyLevel::Unrestricted {
        return PolicyDecision::RequireApproval {
            reason: "action originates from untrusted project content".to_string(),
        };
    }
    let over_budget = request.estimated_cost_units > request.budget_units;
    if over_budget && level != AutonomyLevel::Unrestricted {
        return PolicyDecision::RequireApproval {
            reason: format!(
                "estimated cost {} exceeds remaining budget {}",
                request.estimated_cost_units, request.budget_units
            ),
        };
    }
    let ask = |what: &str| PolicyDecision::RequireApproval {
        reason: format!(
            "{what} requires human approval at {} autonomy",
            level.as_str()
        ),
    };
    match level {
        AutonomyLevel::Observe => ask(request.risk.as_str()),
        AutonomyLevel::Assisted => match request.risk {
            ActionRisk::ReversibleEdit => PolicyDecision::Allow,
            _ => ask(request.risk.as_str()),
        },
        AutonomyLevel::Supervised => match request.risk {
            ActionRisk::ReversibleEdit | ActionRisk::Expensive => PolicyDecision::Allow,
            _ => ask(request.risk.as_str()),
        },
        AutonomyLevel::Autonomous => match request.risk {
            ActionRisk::Publish => ask("publish"),
            _ => PolicyDecision::Allow,
        },
        AutonomyLevel::Unrestricted => PolicyDecision::Allow,
    }
}

// ----------------------------------------------------------------
// Approval request lifecycle
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    Pending,
    Approved,
    Rejected,
    Expired,
    /// Human took over the task; agent must stop (A12).
    TakenOver,
    /// Agent withdrew the request.
    Withdrawn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: String,
    pub agent_id: String,
    pub action_summary: String,
    pub risk: ActionRisk,
    pub state: ApprovalState,
    pub created_tick: u64,
    pub expires_tick: u64,
    pub decided_by: Option<String>,
    pub decision_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalError {
    NotPending { state: ApprovalState },
    AlreadyExpired,
}

impl ApprovalError {
    pub fn code(&self) -> &'static str {
        match self {
            ApprovalError::NotPending { .. } => "agent.approval_not_pending",
            ApprovalError::AlreadyExpired => "agent.approval_expired",
        }
    }
}

impl std::fmt::Display for ApprovalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for ApprovalError {}

impl ApprovalRequest {
    pub fn new(
        id: &str,
        agent_id: &str,
        action_summary: &str,
        risk: ActionRisk,
        now_tick: u64,
        ttl_ticks: u64,
    ) -> ApprovalRequest {
        ApprovalRequest {
            id: id.to_string(),
            agent_id: agent_id.to_string(),
            action_summary: action_summary.to_string(),
            risk,
            state: ApprovalState::Pending,
            created_tick: now_tick,
            expires_tick: now_tick.saturating_add(ttl_ticks),
            decided_by: None,
            decision_note: None,
        }
    }

    /// Refresh expiry: a pending request past its deadline
    /// becomes Expired (fail closed, never auto-approved).
    pub fn refresh(&mut self, now_tick: u64) {
        if self.state == ApprovalState::Pending && now_tick >= self.expires_tick {
            self.state = ApprovalState::Expired;
        }
    }

    fn decide(
        &mut self,
        now_tick: u64,
        human_id: &str,
        note: Option<String>,
        state: ApprovalState,
    ) -> Result<(), ApprovalError> {
        self.refresh(now_tick);
        if self.state == ApprovalState::Expired {
            return Err(ApprovalError::AlreadyExpired);
        }
        if self.state != ApprovalState::Pending {
            return Err(ApprovalError::NotPending { state: self.state });
        }
        self.state = state;
        self.decided_by = Some(human_id.to_string());
        self.decision_note = note;
        Ok(())
    }

    pub fn approve(
        &mut self,
        now_tick: u64,
        human_id: &str,
        note: Option<String>,
    ) -> Result<(), ApprovalError> {
        self.decide(now_tick, human_id, note, ApprovalState::Approved)
    }

    pub fn reject(
        &mut self,
        now_tick: u64,
        human_id: &str,
        note: Option<String>,
    ) -> Result<(), ApprovalError> {
        self.decide(now_tick, human_id, note, ApprovalState::Rejected)
    }

    pub fn take_over(&mut self, now_tick: u64, human_id: &str) -> Result<(), ApprovalError> {
        self.decide(now_tick, human_id, None, ApprovalState::TakenOver)
    }

    pub fn withdraw(&mut self, now_tick: u64) -> Result<(), ApprovalError> {
        self.refresh(now_tick);
        if self.state != ApprovalState::Pending {
            return Err(ApprovalError::NotPending { state: self.state });
        }
        self.state = ApprovalState::Withdrawn;
        Ok(())
    }
}

// ----------------------------------------------------------------
// Review / diff proposals (D19)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffChangeKind {
    Added,
    Modified,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffEntry {
    pub target_uid: String,
    pub kind: DiffChangeKind,
    /// Human-readable field-level summary, e.g. "x: 1.0 -> 2.5".
    pub summary: String,
}

/// An agent's proposed change set for human review (D02/D19).
/// `base_state_hash` pins the proposal to the state it was
/// computed against; applying onto a moved state is a conflict,
/// not a silent merge (D40 stale-state rejection).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffProposal {
    pub id: String,
    pub agent_id: String,
    pub title: String,
    pub base_state_hash: String,
    pub entries: Vec<DiffEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffSummary {
    pub added: usize,
    pub modified: usize,
    pub removed: usize,
    pub touches_removal: bool,
    pub headline: String,
}

impl DiffProposal {
    pub fn summarize(&self) -> DiffSummary {
        let added = self
            .entries
            .iter()
            .filter(|e| e.kind == DiffChangeKind::Added)
            .count();
        let modified = self
            .entries
            .iter()
            .filter(|e| e.kind == DiffChangeKind::Modified)
            .count();
        let removed = self
            .entries
            .iter()
            .filter(|e| e.kind == DiffChangeKind::Removed)
            .count();
        DiffSummary {
            added,
            modified,
            removed,
            touches_removal: removed > 0,
            headline: format!("{}: +{added} ~{modified} -{removed}", self.title),
        }
    }

    /// Risk implied by the diff itself: removals are
    /// destructive, pure additions/modifications reversible.
    pub fn implied_risk(&self) -> ActionRisk {
        if self
            .entries
            .iter()
            .any(|e| e.kind == DiffChangeKind::Removed)
        {
            ActionRisk::Destructive
        } else if self.entries.is_empty() {
            ActionRisk::ReadOnly
        } else {
            ActionRisk::ReversibleEdit
        }
    }

    /// Check the proposal still applies to the live state.
    pub fn check_base(&self, live_state_hash: &str) -> Result<(), String> {
        if self.base_state_hash == live_state_hash {
            Ok(())
        } else {
            Err(format!(
                "proposal '{}' was computed against state {} but live state is {}; recompute the diff",
                self.id, self.base_state_hash, live_state_hash
            ))
        }
    }

    /// Inverse operations that undo this proposal (D18):
    /// added -> remove, removed -> restore, modified -> revert.
    pub fn revert_plan(&self) -> Vec<String> {
        self.entries
            .iter()
            .rev()
            .map(|entry| match entry.kind {
                DiffChangeKind::Added => format!("remove {}", entry.target_uid),
                DiffChangeKind::Removed => format!("restore {}", entry.target_uid),
                DiffChangeKind::Modified => format!("revert {}", entry.target_uid),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(risk: ActionRisk) -> ActionRequest {
        ActionRequest {
            risk,
            estimated_cost_units: 1,
            budget_units: 100,
            from_untrusted_content: false,
        }
    }

    #[test]
    fn policy_matrix() {
        assert!(decide(AutonomyLevel::Observe, &request(ActionRisk::ReadOnly)).is_allow());
        assert!(!decide(AutonomyLevel::Observe, &request(ActionRisk::ReversibleEdit)).is_allow());
        assert!(decide(
            AutonomyLevel::Assisted,
            &request(ActionRisk::ReversibleEdit)
        )
        .is_allow());
        assert!(!decide(AutonomyLevel::Assisted, &request(ActionRisk::Expensive)).is_allow());
        assert!(decide(AutonomyLevel::Supervised, &request(ActionRisk::Expensive)).is_allow());
        assert!(!decide(AutonomyLevel::Supervised, &request(ActionRisk::Destructive)).is_allow());
        assert!(decide(AutonomyLevel::Autonomous, &request(ActionRisk::Destructive)).is_allow());
        assert!(!decide(AutonomyLevel::Autonomous, &request(ActionRisk::Publish)).is_allow());
        assert!(decide(AutonomyLevel::Unrestricted, &request(ActionRisk::Publish)).is_allow());
    }

    #[test]
    fn budget_and_untrusted_force_approval() {
        let mut req = request(ActionRisk::ReversibleEdit);
        req.estimated_cost_units = 10_000;
        match decide(AutonomyLevel::Autonomous, &req) {
            PolicyDecision::RequireApproval { reason } => assert!(reason.contains("budget")),
            other => panic!("expected approval, got {other:?}"),
        }
        let mut req = request(ActionRisk::ReversibleEdit);
        req.from_untrusted_content = true;
        assert!(!decide(AutonomyLevel::Autonomous, &req).is_allow());
        // Read-only stays allowed even from untrusted content.
        let mut req = request(ActionRisk::ReadOnly);
        req.from_untrusted_content = true;
        assert!(decide(AutonomyLevel::Observe, &req).is_allow());
    }

    #[test]
    fn approval_lifecycle() {
        let mut req = ApprovalRequest::new(
            "ap-1",
            "agent-1",
            "render final",
            ActionRisk::Publish,
            0,
            100,
        );
        req.approve(10, "human", Some("go".to_string())).unwrap();
        assert_eq!(req.state, ApprovalState::Approved);
        assert!(req.reject(11, "human", None).is_err());

        let mut req = ApprovalRequest::new(
            "ap-2",
            "agent-1",
            "delete scene",
            ActionRisk::Destructive,
            0,
            10,
        );
        assert_eq!(
            req.approve(20, "human", None),
            Err(ApprovalError::AlreadyExpired)
        );
        assert_eq!(req.state, ApprovalState::Expired);

        let mut req = ApprovalRequest::new(
            "ap-3",
            "agent-1",
            "edit",
            ActionRisk::ReversibleEdit,
            0,
            100,
        );
        req.take_over(5, "human").unwrap();
        assert_eq!(req.state, ApprovalState::TakenOver);
    }

    #[test]
    fn diff_proposal_summary_risk_and_revert() {
        let proposal = DiffProposal {
            id: "diff-1".to_string(),
            agent_id: "agent-1".to_string(),
            title: "Move fox".to_string(),
            base_state_hash: "abc".to_string(),
            entries: vec![
                DiffEntry {
                    target_uid: "fox".to_string(),
                    kind: DiffChangeKind::Modified,
                    summary: "x: 1 -> 2".to_string(),
                },
                DiffEntry {
                    target_uid: "old-prop".to_string(),
                    kind: DiffChangeKind::Removed,
                    summary: "removed".to_string(),
                },
            ],
        };
        let summary = proposal.summarize();
        assert_eq!(summary.modified, 1);
        assert!(summary.touches_removal);
        assert_eq!(proposal.implied_risk(), ActionRisk::Destructive);
        assert!(proposal.check_base("abc").is_ok());
        assert!(proposal.check_base("xyz").is_err());
        assert_eq!(
            proposal.revert_plan(),
            vec!["restore old-prop".to_string(), "revert fox".to_string()]
        );
    }
}
