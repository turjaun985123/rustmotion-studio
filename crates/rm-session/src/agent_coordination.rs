//! Agentic Studio pack (Plan 3, domain A): multi-agent
//! coordination, presence/activity, memory and session
//! continuity, context budgeting.
//!
//! Covers A10 (multi-agent coordination, RM-2451..RM-2500) and
//! A11 (agent memory and session continuity, RM-2501..RM-2550)
//! at the pure-logic layer. Phase A write-all: not yet wired
//! into `lib.rs`; Phase B adds the `mod` line and runs CI.
//! Self-contained (std + serde). Time is an abstract monotonic
//! tick supplied by the caller — no wall clock (D11).
//!
//! Outcome (D01): multiple agents edit without overwriting or
//! duplicating work (leases with expiry, presence, bounded
//! activity feed), and long productions preserve useful context
//! without unbounded prompt growth (priority context budgeting,
//! checkpoints that validate before resume).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_COORDINATION_SCHEMA_VERSION: u32 = 1;
/// Bounded activity feed (D13 memory budget).
pub const MAX_ACTIVITY_ENTRIES: usize = 512;
pub const MAX_CONTEXT_ITEMS: usize = 10_000;

// ----------------------------------------------------------------
// A10: presence and activity
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Working,
    WaitingApproval,
    Blocked,
    Offline,
}

impl AgentState {
    pub const fn as_str(&self) -> &'static str {
        match self {
            AgentState::Idle => "idle",
            AgentState::Working => "working",
            AgentState::WaitingApproval => "waiting_approval",
            AgentState::Blocked => "blocked",
            AgentState::Offline => "offline",
        }
    }
}

/// Presence record for one agent (D02). `last_seen_tick` is in
/// caller ticks; staleness is judged against a threshold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentPresence {
    pub agent_id: String,
    pub display_name: String,
    pub state: AgentState,
    pub current_task_id: Option<String>,
    pub last_seen_tick: u64,
}

impl AgentPresence {
    pub fn is_stale(&self, now_tick: u64, stale_after_ticks: u64) -> bool {
        now_tick.saturating_sub(self.last_seen_tick) > stale_after_ticks
    }

    /// Effective state: a stale agent reads as offline whatever
    /// it last claimed (never trust a dead heartbeat, D16).
    pub fn effective_state(&self, now_tick: u64, stale_after_ticks: u64) -> AgentState {
        if self.is_stale(now_tick, stale_after_ticks) {
            AgentState::Offline
        } else {
            self.state
        }
    }
}

/// One activity-feed entry (D15/D16): who did what, when (tick).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub tick: u64,
    pub agent_id: String,
    pub action: String,
    pub target: String,
    pub detail: String,
}

/// Bounded ring of activity entries, oldest evicted first.
/// Eviction is counted, not silent (D13/D16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivityFeed {
    pub entries: Vec<ActivityEntry>,
    pub evicted_count: u64,
}

impl Default for ActivityFeed {
    fn default() -> Self {
        ActivityFeed {
            entries: Vec::new(),
            evicted_count: 0,
        }
    }
}

impl ActivityFeed {
    pub fn push(&mut self, entry: ActivityEntry) {
        self.entries.push(entry);
        if self.entries.len() > MAX_ACTIVITY_ENTRIES {
            let excess = self.entries.len() - MAX_ACTIVITY_ENTRIES;
            self.entries.drain(..excess);
            self.evicted_count += excess as u64;
        }
    }

    /// Entries for one agent, newest last (chronological).
    pub fn for_agent(&self, agent_id: &str) -> Vec<&ActivityEntry> {
        self.entries
            .iter()
            .filter(|e| e.agent_id == agent_id)
            .collect()
    }

    /// Entries at or after a tick (resume cursor, A11).
    pub fn since(&self, tick: u64) -> Vec<&ActivityEntry> {
        self.entries.iter().filter(|e| e.tick >= tick).collect()
    }
}

// ----------------------------------------------------------------
// A10: leases (no duplicate / overwriting work, D40)
// ----------------------------------------------------------------

/// Exclusive lease on a task or entity (D02/D40).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkLease {
    pub resource_id: String,
    pub holder_agent_id: String,
    pub acquired_tick: u64,
    pub expires_tick: u64,
}

impl WorkLease {
    pub fn is_live(&self, now_tick: u64) -> bool {
        now_tick < self.expires_tick
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeaseError {
    HeldByOther { resource: String, holder: String },
    NotHolder { resource: String },
    InvalidDuration,
}

impl LeaseError {
    pub fn code(&self) -> &'static str {
        match self {
            LeaseError::HeldByOther { .. } => "agent.lease_held_by_other",
            LeaseError::NotHolder { .. } => "agent.lease_not_holder",
            LeaseError::InvalidDuration => "agent.lease_invalid_duration",
        }
    }
}

impl std::fmt::Display for LeaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for LeaseError {}

/// Lease table: at most one live holder per resource.
/// Expired leases are reclaimable; live ones are never stolen
/// (D40 concurrency, stale-state rejection).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LeaseTable {
    pub leases: Vec<WorkLease>,
}

impl LeaseTable {
    pub fn acquire(
        &mut self,
        resource_id: &str,
        agent_id: &str,
        now_tick: u64,
        duration_ticks: u64,
    ) -> Result<WorkLease, LeaseError> {
        if duration_ticks == 0 {
            return Err(LeaseError::InvalidDuration);
        }
        if let Some(existing) = self
            .leases
            .iter()
            .find(|l| l.resource_id == resource_id && l.is_live(now_tick))
        {
            if existing.holder_agent_id != agent_id {
                return Err(LeaseError::HeldByOther {
                    resource: resource_id.to_string(),
                    holder: existing.holder_agent_id.clone(),
                });
            }
        }
        self.leases.retain(|l| l.resource_id != resource_id);
        let lease = WorkLease {
            resource_id: resource_id.to_string(),
            holder_agent_id: agent_id.to_string(),
            acquired_tick: now_tick,
            expires_tick: now_tick.saturating_add(duration_ticks),
        };
        self.leases.push(lease.clone());
        Ok(lease)
    }

    pub fn release(&mut self, resource_id: &str, agent_id: &str) -> Result<(), LeaseError> {
        match self.leases.iter().find(|l| l.resource_id == resource_id) {
            Some(lease) if lease.holder_agent_id == agent_id => {
                self.leases.retain(|l| l.resource_id != resource_id);
                Ok(())
            }
            _ => Err(LeaseError::NotHolder {
                resource: resource_id.to_string(),
            }),
        }
    }

    pub fn holder(&self, resource_id: &str, now_tick: u64) -> Option<&str> {
        self.leases
            .iter()
            .find(|l| l.resource_id == resource_id && l.is_live(now_tick))
            .map(|l| l.holder_agent_id.as_str())
    }

    /// Drop expired leases; returns how many were reclaimed.
    pub fn reclaim_expired(&mut self, now_tick: u64) -> usize {
        let before = self.leases.len();
        self.leases.retain(|l| l.is_live(now_tick));
        before - self.leases.len()
    }
}

/// Detect duplicate work: two agents claiming the same task in
/// their presence records (A10 simulation fixture).
pub fn duplicate_claims(presence: &[AgentPresence]) -> Vec<(String, Vec<String>)> {
    let mut by_task: Vec<(String, Vec<String>)> = Vec::new();
    for agent in presence {
        if let Some(task) = &agent.current_task_id {
            if agent.state == AgentState::Offline {
                continue;
            }
            match by_task.iter_mut().find(|(t, _)| t == task) {
                Some((_, agents)) => agents.push(agent.agent_id.clone()),
                None => by_task.push((task.clone(), vec![agent.agent_id.clone()])),
            }
        }
    }
    by_task.retain(|(_, agents)| agents.len() > 1);
    by_task.sort_by(|a, b| a.0.cmp(&b.0));
    by_task
}

// ----------------------------------------------------------------
// A11: context budgeting
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextKind {
    /// Must always fit (goal, constraints, safety rules).
    Pinned,
    Decision,
    TaskState,
    SceneSummary,
    History,
    Reference,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextItem {
    pub id: String,
    pub kind: ContextKind,
    /// Estimated tokens; caller-measured, never guessed here.
    pub tokens: u32,
    /// Higher survives longer under budget pressure.
    pub priority: i32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextSelection {
    pub kept_ids: Vec<String>,
    pub dropped_ids: Vec<String>,
    pub used_tokens: u64,
    pub budget_tokens: u64,
    /// True when even pinned items exceed the budget: the
    /// caller must shrink pinned content, not silently drop it.
    pub pinned_overflow: bool,
}

/// Select context under a token budget (A11 core, D13):
/// pinned items always kept (overflow reported), the rest by
/// priority density (priority per token), ties by id. Output
/// order is deterministic (D11); dropped items are listed.
pub fn select_context(items: &[ContextItem], budget_tokens: u64) -> ContextSelection {
    let mut kept: Vec<&ContextItem> = Vec::new();
    let mut dropped: Vec<String> = Vec::new();
    let mut used: u64 = 0;
    for item in items.iter().filter(|i| i.kind == ContextKind::Pinned) {
        used = used.saturating_add(item.tokens as u64);
        kept.push(item);
    }
    let pinned_overflow = used > budget_tokens;
    let mut rest: Vec<&ContextItem> = items
        .iter()
        .filter(|i| i.kind != ContextKind::Pinned)
        .collect();
    rest.sort_by(|a, b| {
        let density = |item: &ContextItem| -> f64 {
            item.priority as f64 / (item.tokens.max(1) as f64)
        };
        density(b)
            .partial_cmp(&density(a))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.priority.cmp(&a.priority))
            .then_with(|| a.id.cmp(&b.id))
    });
    for item in rest {
        let cost = item.tokens as u64;
        if used + cost <= budget_tokens {
            used += cost;
            kept.push(item);
        } else {
            dropped.push(item.id.clone());
        }
    }
    let mut kept_ids: Vec<String> = kept.iter().map(|i| i.id.clone()).collect();
    kept_ids.sort();
    dropped.sort();
    ContextSelection {
        kept_ids,
        dropped_ids: dropped,
        used_tokens: used,
        budget_tokens,
        pinned_overflow,
    }
}

/// Rough token estimate for budgeting when no tokenizer is
/// available: ~4 chars/token, documented as an estimate (D26).
pub fn estimate_tokens(text: &str) -> u32 {
    let chars = text.chars().count() as u64;
    ((chars + 3) / 4).min(u32::MAX as u64) as u32
}

// ----------------------------------------------------------------
// A11: checkpoints and resume
// ----------------------------------------------------------------

/// Resumable production checkpoint (D02/D18 recovery).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentCheckpoint {
    pub schema_version: u32,
    pub goal: String,
    pub completed_task_ids: Vec<String>,
    pub pending_task_ids: Vec<String>,
    pub decisions: Vec<String>,
    pub open_questions: Vec<String>,
    pub activity_cursor_tick: u64,
    /// Hash of the project state this checkpoint belongs to;
    /// resuming against a different state is rejected.
    pub project_state_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointError {
    SchemaMismatch { found: u32 },
    StateHashMismatch,
    OverlappingTasks(Vec<String>),
    EmptyGoal,
}

impl CheckpointError {
    pub fn code(&self) -> &'static str {
        match self {
            CheckpointError::SchemaMismatch { .. } => "agent.checkpoint_schema_mismatch",
            CheckpointError::StateHashMismatch => "agent.checkpoint_state_mismatch",
            CheckpointError::OverlappingTasks(_) => "agent.checkpoint_overlapping_tasks",
            CheckpointError::EmptyGoal => "agent.checkpoint_empty_goal",
        }
    }
}

impl std::fmt::Display for CheckpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for CheckpointError {}

/// Validate a checkpoint before resume (D09/D18): schema,
/// goal present, no task both done and pending, and the
/// project state hash matches the live project.
pub fn validate_checkpoint(
    checkpoint: &AgentCheckpoint,
    live_project_state_hash: &str,
) -> Result<(), CheckpointError> {
    if checkpoint.schema_version != AGENT_COORDINATION_SCHEMA_VERSION {
        return Err(CheckpointError::SchemaMismatch {
            found: checkpoint.schema_version,
        });
    }
    if checkpoint.goal.trim().is_empty() {
        return Err(CheckpointError::EmptyGoal);
    }
    let overlap: Vec<String> = checkpoint
        .completed_task_ids
        .iter()
        .filter(|id| checkpoint.pending_task_ids.contains(id))
        .cloned()
        .collect();
    if !overlap.is_empty() {
        return Err(CheckpointError::OverlappingTasks(overlap));
    }
    if checkpoint.project_state_hash != live_project_state_hash {
        return Err(CheckpointError::StateHashMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn presence(id: &str, task: Option<&str>, tick: u64) -> AgentPresence {
        AgentPresence {
            agent_id: id.to_string(),
            display_name: id.to_string(),
            state: AgentState::Working,
            current_task_id: task.map(|t| t.to_string()),
            last_seen_tick: tick,
        }
    }

    #[test]
    fn presence_staleness() {
        let agent = presence("a1", Some("t1"), 100);
        assert!(!agent.is_stale(110, 20));
        assert!(agent.is_stale(121, 20));
        assert_eq!(agent.effective_state(121, 20), AgentState::Offline);
        assert_eq!(agent.effective_state(110, 20), AgentState::Working);
    }

    #[test]
    fn activity_feed_is_bounded_and_counted() {
        let mut feed = ActivityFeed::default();
        for i in 0..(MAX_ACTIVITY_ENTRIES + 5) {
            feed.push(ActivityEntry {
                tick: i as u64,
                agent_id: "a1".to_string(),
                action: "edit".to_string(),
                target: "fox".to_string(),
                detail: String::new(),
            });
        }
        assert_eq!(feed.entries.len(), MAX_ACTIVITY_ENTRIES);
        assert_eq!(feed.evicted_count, 5);
        assert_eq!(feed.since(MAX_ACTIVITY_ENTRIES as u64).len(), 5);
    }

    #[test]
    fn leases_prevent_duplicate_work() {
        let mut table = LeaseTable::default();
        table.acquire("scene-1", "a1", 0, 100).unwrap();
        assert_eq!(
            table.acquire("scene-1", "a2", 10, 100),
            Err(LeaseError::HeldByOther {
                resource: "scene-1".to_string(),
                holder: "a1".to_string()
            })
        );
        // Holder may renew.
        table.acquire("scene-1", "a1", 10, 100).unwrap();
        // After expiry another agent may claim.
        table.acquire("scene-1", "a2", 200, 50).unwrap();
        assert_eq!(table.holder("scene-1", 210), Some("a2"));
        assert!(table.release("scene-1", "a1").is_err());
        table.release("scene-1", "a2").unwrap();
        assert_eq!(table.holder("scene-1", 210), None);
        assert!(matches!(
            table.acquire("x", "a1", 0, 0),
            Err(LeaseError::InvalidDuration)
        ));
    }

    #[test]
    fn duplicate_claims_detected() {
        let agents = vec![
            presence("a1", Some("t1"), 0),
            presence("a2", Some("t1"), 0),
            presence("a3", Some("t2"), 0),
        ];
        let dup = duplicate_claims(&agents);
        assert_eq!(dup.len(), 1);
        assert_eq!(dup[0].0, "t1");
    }

    fn item(id: &str, kind: ContextKind, tokens: u32, priority: i32) -> ContextItem {
        ContextItem {
            id: id.to_string(),
            kind,
            tokens,
            priority,
            text: String::new(),
        }
    }

    #[test]
    fn context_budget_keeps_pinned_and_best_density() {
        let items = vec![
            item("goal", ContextKind::Pinned, 100, 0),
            item("decision", ContextKind::Decision, 50, 100),
            item("history", ContextKind::History, 500, 10),
            item("scene", ContextKind::SceneSummary, 100, 50),
        ];
        let selection = select_context(&items, 300);
        assert!(selection.kept_ids.contains(&"goal".to_string()));
        assert!(selection.kept_ids.contains(&"decision".to_string()));
        assert!(selection.dropped_ids.contains(&"history".to_string()));
        assert!(selection.used_tokens <= 300);
        assert!(!selection.pinned_overflow);
    }

    #[test]
    fn pinned_overflow_is_reported_not_dropped() {
        let items = vec![item("goal", ContextKind::Pinned, 1_000, 0)];
        let selection = select_context(&items, 100);
        assert!(selection.pinned_overflow);
        assert_eq!(selection.kept_ids, vec!["goal".to_string()]);
    }

    #[test]
    fn checkpoint_validation() {
        let checkpoint = AgentCheckpoint {
            schema_version: AGENT_COORDINATION_SCHEMA_VERSION,
            goal: "fox short".to_string(),
            completed_task_ids: vec!["research".to_string()],
            pending_task_ids: vec!["render".to_string()],
            decisions: vec!["9:16".to_string()],
            open_questions: Vec::new(),
            activity_cursor_tick: 42,
            project_state_hash: "abc".to_string(),
        };
        assert!(validate_checkpoint(&checkpoint, "abc").is_ok());
        assert_eq!(
            validate_checkpoint(&checkpoint, "xyz"),
            Err(CheckpointError::StateHashMismatch)
        );
        let mut bad = checkpoint.clone();
        bad.pending_task_ids.push("research".to_string());
        assert!(matches!(
            validate_checkpoint(&bad, "abc"),
            Err(CheckpointError::OverlappingTasks(_))
        ));
    }

    #[test]
    fn token_estimate() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1);
        assert_eq!(estimate_tokens("abcde"), 2);
    }
}
