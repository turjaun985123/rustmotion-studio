//! Phase D deepening — session-side state for the deep
//! dimension engines (`rm-core::deep_*`): approval queue
//! (D38), undo journal (D18), audit hash chain (D15),
//! optimistic-concurrency tokens + locks (D40), telemetry
//! consent (D36), backup snapshots (D39) and collaboration
//! presence (D19), keyed by Plan 3 cell.
//!
//! Self-contained (std + serde only, no `crate::` or
//! `rm_core::deep_*` references) so the integrator can wire
//! it independently; cell ids use the same formula as
//! `deep_catalog` (A=2001 .. H=9001, +50 per workstream,
//! +dimension-1). Pure logic over injected ticks: no I/O,
//! no clock, no threads. Nothing here executes a deep
//! operation; it records and gates them for the host.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub fn cell_id(domain: char, workstream: u8, dimension: u8) -> Option<u32> {
    let base = match domain {
        'A'..='H' => 2001 + u32::from(domain as u8 - b'A') * 1000,
        _ => return None,
    };
    if !(1..=20).contains(&workstream) || !(1..=50).contains(&dimension) {
        return None;
    }
    Some(base + (u32::from(workstream) - 1) * 50 + u32::from(dimension) - 1)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalState {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub id: u64,
    pub cell: u32,
    pub requester: String,
    pub approver: Option<String>,
    pub state: ApprovalState,
    pub expires_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub seq: u64,
    pub cell: u32,
    pub actor: String,
    pub action: String,
    pub state_hash: u64,
    pub prev_hash: u64,
    pub hash: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: u64,
    pub cell: u32,
    pub entries_hash: u64,
    pub created_tick: u64,
    pub verified: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepSession {
    pub approvals: Vec<Approval>,
    pub journal: Vec<JournalEntry>,
    pub undo_stack: Vec<(u32, u64)>,
    pub redo_stack: Vec<(u32, u64)>,
    /// cell -> current version (optimistic concurrency).
    pub versions: BTreeMap<u32, u64>,
    /// cell -> (holder, expires_tick)
    pub locks: BTreeMap<u32, (String, u64)>,
    /// actor -> last_seen_tick
    pub presence: BTreeMap<String, u64>,
    pub telemetry_opt_in: bool,
    pub snapshots: Vec<Snapshot>,
    next_id: u64,
}

impl DeepSession {
    pub fn new() -> Self {
        DeepSession {
            next_id: 1,
            ..DeepSession::default()
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    // D38: approval queue. Self-approval is refused; expiry
    // is evaluated against the injected tick.
    pub fn request_approval(
        &mut self,
        cell: u32,
        requester: &str,
        expires_tick: u64,
    ) -> u64 {
        let id = self.alloc_id();
        self.approvals.push(Approval {
            id,
            cell,
            requester: requester.to_string(),
            approver: None,
            state: ApprovalState::Pending,
            expires_tick,
        });
        id
    }

    pub fn decide_approval(
        &mut self,
        id: u64,
        approver: &str,
        approve: bool,
        now_tick: u64,
    ) -> Result<ApprovalState, String> {
        let approval = self
            .approvals
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or_else(|| "unknown_approval".to_string())?;
        if approval.state != ApprovalState::Pending {
            return Err("already_decided".to_string());
        }
        if now_tick >= approval.expires_tick {
            approval.state = ApprovalState::Expired;
            return Ok(ApprovalState::Expired);
        }
        if approver == approval.requester {
            return Err("self_approval".to_string());
        }
        approval.approver = Some(approver.to_string());
        approval.state = if approve {
            ApprovalState::Approved
        } else {
            ApprovalState::Rejected
        };
        Ok(approval.state)
    }

    pub fn has_approval(&self, cell: u32, now_tick: u64) -> bool {
        self.approvals.iter().any(|a| {
            a.cell == cell
                && a.state == ApprovalState::Approved
                && now_tick < a.expires_tick
        })
    }

    // D15 + D18: hash-chained journal; every mutating deep
    // operation is journaled and undoable to its prior hash.
    pub fn record(&mut self, cell: u32, actor: &str, action: &str, state_hash: u64) -> u64 {
        let seq = self.journal.len() as u64 + 1;
        let prev_hash = self.journal.last().map_or(0, |e| e.hash);
        let hash = fnv1a(
            format!("{seq}|{cell}|{actor}|{action}|{state_hash}|{prev_hash}").as_bytes(),
        );
        self.journal.push(JournalEntry {
            seq,
            cell,
            actor: actor.to_string(),
            action: action.to_string(),
            state_hash,
            prev_hash,
            hash,
        });
        self.undo_stack.push((cell, state_hash));
        self.redo_stack.clear();
        *self.versions.entry(cell).or_insert(0) += 1;
        hash
    }

    pub fn verify_journal(&self) -> bool {
        let mut prev = 0u64;
        for (i, e) in self.journal.iter().enumerate() {
            if e.seq != i as u64 + 1 || e.prev_hash != prev {
                return false;
            }
            let expect = fnv1a(
                format!(
                    "{}|{}|{}|{}|{}|{}",
                    e.seq, e.cell, e.actor, e.action, e.state_hash, e.prev_hash
                )
                .as_bytes(),
            );
            if e.hash != expect {
                return false;
            }
            prev = e.hash;
        }
        true
    }

    pub fn undo(&mut self, current_hash: u64) -> Option<(u32, u64)> {
        let entry = self.undo_stack.pop()?;
        self.redo_stack.push((entry.0, current_hash));
        Some(entry)
    }

    pub fn redo(&mut self, current_hash: u64) -> Option<(u32, u64)> {
        let entry = self.redo_stack.pop()?;
        self.undo_stack.push((entry.0, current_hash));
        Some(entry)
    }

    // D40: optimistic concurrency + expiring locks.
    pub fn version(&self, cell: u32) -> u64 {
        self.versions.get(&cell).copied().unwrap_or(0)
    }

    pub fn check_write(
        &self,
        cell: u32,
        base_version: u64,
        writer: &str,
        now_tick: u64,
    ) -> Result<(), String> {
        if base_version != self.version(cell) {
            return Err("stale_base_version".to_string());
        }
        if let Some((holder, expires)) = self.locks.get(&cell) {
            if holder != writer && *expires > now_tick {
                return Err(format!("locked_by:{holder}"));
            }
        }
        Ok(())
    }

    pub fn acquire_lock(
        &mut self,
        cell: u32,
        holder: &str,
        expires_tick: u64,
        now_tick: u64,
    ) -> Result<(), String> {
        if let Some((existing, expires)) = self.locks.get(&cell) {
            if existing != holder && *expires > now_tick {
                return Err(format!("locked_by:{existing}"));
            }
        }
        self.locks
            .insert(cell, (holder.to_string(), expires_tick));
        Ok(())
    }

    pub fn release_lock(&mut self, cell: u32, holder: &str) {
        if self.locks.get(&cell).is_some_and(|(h, _)| h == holder) {
            self.locks.remove(&cell);
        }
    }

    // D19: presence with staleness window.
    pub fn heartbeat(&mut self, actor: &str, now_tick: u64) {
        self.presence.insert(actor.to_string(), now_tick);
    }

    pub fn present(&self, now_tick: u64, window: u64) -> Vec<String> {
        self.presence
            .iter()
            .filter(|(_, seen)| now_tick.saturating_sub(**seen) <= window)
            .map(|(actor, _)| actor.clone())
            .collect()
    }

    // D36: telemetry consent is explicit and revocable;
    // emission is allowed only while opted in.
    pub fn set_telemetry_opt_in(&mut self, opt_in: bool) {
        self.telemetry_opt_in = opt_in;
    }

    pub fn may_emit_telemetry(&self) -> bool {
        self.telemetry_opt_in
    }

    // D39: backup snapshots of journal state.
    pub fn snapshot(&mut self, cell: u32, now_tick: u64) -> u64 {
        let id = self.alloc_id();
        let entries_hash = self.journal.last().map_or(0, |e| e.hash);
        self.snapshots.push(Snapshot {
            id,
            cell,
            entries_hash,
            created_tick: now_tick,
            verified: false,
        });
        id
    }

    pub fn verify_snapshot(&mut self, id: u64) -> bool {
        let journal_ok = self.verify_journal();
        match self.snapshots.iter_mut().find(|s| s.id == id) {
            Some(s) => {
                s.verified = journal_ok;
                journal_ok
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_formula_matches_catalog() {
        assert_eq!(cell_id('A', 1, 1), Some(2001));
        assert_eq!(cell_id('A', 12, 38), Some(2588));
        assert_eq!(cell_id('H', 20, 50), Some(10000));
        assert_eq!(cell_id('Z', 1, 1), None);
        assert_eq!(cell_id('A', 0, 1), None);
        assert_eq!(cell_id('A', 1, 51), None);
    }

    #[test]
    fn approval_lifecycle() {
        let mut s = DeepSession::new();
        let cell = cell_id('G', 8, 38).unwrap();
        let id = s.request_approval(cell, "agent", 100);
        assert!(s.decide_approval(id, "agent", true, 10).is_err());
        assert_eq!(
            s.decide_approval(id, "human", true, 10).unwrap(),
            ApprovalState::Approved
        );
        assert!(s.has_approval(cell, 50));
        assert!(!s.has_approval(cell, 100));
        let id2 = s.request_approval(cell, "agent", 20);
        assert_eq!(
            s.decide_approval(id2, "human", true, 25).unwrap(),
            ApprovalState::Expired
        );
    }

    #[test]
    fn journal_undo_and_concurrency() {
        let mut s = DeepSession::new();
        let cell = cell_id('C', 1, 18).unwrap();
        s.record(cell, "op", "apply", 111);
        s.record(cell, "op", "apply-2", 222);
        assert!(s.verify_journal());
        assert_eq!(s.version(cell), 2);
        assert!(s.check_write(cell, 1, "op", 0).is_err());
        assert!(s.check_write(cell, 2, "op", 0).is_ok());
        s.acquire_lock(cell, "other", 100, 0).unwrap();
        assert!(s.check_write(cell, 2, "op", 10).is_err());
        assert!(s.check_write(cell, 2, "op", 200).is_ok());
        s.release_lock(cell, "other");
        assert_eq!(s.undo(999).unwrap().1, 222);
        assert!(s.redo(222).is_some());
        let snap = s.snapshot(cell, 10);
        assert!(s.verify_snapshot(snap));
        // Tamper detection.
        s.journal[0].action = "tampered".into();
        assert!(!s.verify_journal());
    }

    #[test]
    fn presence_and_telemetry() {
        let mut s = DeepSession::new();
        s.heartbeat("a", 100);
        s.heartbeat("b", 10);
        assert_eq!(s.present(110, 30), vec!["a".to_string()]);
        assert!(!s.may_emit_telemetry());
        s.set_telemetry_opt_in(true);
        assert!(s.may_emit_telemetry());
        s.set_telemetry_opt_in(false);
        assert!(!s.may_emit_telemetry());
    }
}
