//! Human/agent presence (RM-1784) and entity locks + intent
//! announcements (RM-1785). Presence is best-effort (RM-1800
//! semantics); locks are the safety mechanism and fence by
//! generation. Pure logic over injected time.
//! Plan 3: G04/G05 (D15/D19/D21/D40).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const PRESENCE_MODEL_VERSION: u32 = 1;
pub const DEFAULT_PRESENCE_TTL_SECS: u64 = 30;
pub const DEFAULT_LOCK_TTL_SECS: u64 = 120;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PresenceError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("lock conflict: {0}")]
    LockConflict(String),
    #[error("unknown: {0}")]
    Unknown(String),
}
pub type PResult<T> = Result<T, PresenceError>;
fn invalid(m: impl Into<String>) -> PresenceError {
    PresenceError::Invalid(m.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    Human,
    Agent,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Presence {
    pub actor_id: String,
    pub kind: ActorKind,
    pub display_name: String,
    pub tenant: String,
    pub project: String,
    pub scene_id: Option<String>,
    pub selection: Vec<String>,
    pub task_context: String,
    pub color: String,
    pub joined_at: u64,
    pub last_seen: u64,
}
impl Presence {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        actor_id: &str,
        kind: ActorKind,
        display_name: &str,
        tenant: &str,
        project: &str,
        task_context: &str,
        now: u64,
    ) -> PResult<Self> {
        if actor_id.is_empty() || display_name.is_empty() || tenant.is_empty() {
            return Err(invalid("actor/display_name/tenant required"));
        }
        Ok(Self {
            actor_id: actor_id.into(),
            kind,
            display_name: display_name.into(),
            tenant: tenant.into(),
            project: project.into(),
            scene_id: None,
            selection: Vec::new(),
            task_context: task_context.into(),
            color: color_for(actor_id),
            joined_at: now,
            last_seen: now,
        })
    }
    pub fn is_live(&self, now: u64, ttl_secs: u64) -> bool {
        now.saturating_sub(self.last_seen) <= ttl_secs
    }
}
/// Stable per-actor color from a fixed palette (deterministic).
pub fn color_for(actor_id: &str) -> String {
    const PALETTE: [&str; 8] = [
        "#e6194b", "#3cb44b", "#4363d8", "#f58231", "#911eb4", "#42d4f4", "#f032e6", "#bfef45",
    ];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in actor_id.bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    PALETTE[(hash % 8) as usize].into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceRoom {
    pub version: u32,
    pub ttl_secs: u64,
    pub members: BTreeMap<String, Presence>,
}
impl Default for PresenceRoom {
    fn default() -> Self {
        Self {
            version: PRESENCE_MODEL_VERSION,
            ttl_secs: DEFAULT_PRESENCE_TTL_SECS,
            members: BTreeMap::new(),
        }
    }
}
impl PresenceRoom {
    pub fn join(&mut self, presence: Presence) {
        self.members.insert(presence.actor_id.clone(), presence);
    }
    pub fn heartbeat(
        &mut self,
        actor_id: &str,
        scene_id: Option<String>,
        selection: Vec<String>,
        task_context: &str,
        now: u64,
    ) -> PResult<()> {
        let p = self
            .members
            .get_mut(actor_id)
            .ok_or_else(|| PresenceError::Unknown(actor_id.into()))?;
        p.scene_id = scene_id;
        p.selection = selection;
        p.task_context = task_context.into();
        p.last_seen = now;
        Ok(())
    }
    pub fn leave(&mut self, actor_id: &str) -> bool {
        self.members.remove(actor_id).is_some()
    }
    /// Live members of one tenant+project (isolation by filter).
    pub fn live(&self, tenant: &str, project: &str, now: u64) -> Vec<&Presence> {
        self.members
            .values()
            .filter(|p| p.tenant == tenant && p.project == project && p.is_live(now, self.ttl_secs))
            .collect()
    }
    /// Who else has `entity_id` selected right now (collision
    /// warning before an edit, not a lock).
    pub fn selectors_of(&self, entity_id: &str, except: &str, now: u64) -> Vec<String> {
        self.members
            .values()
            .filter(|p| {
                p.actor_id != except
                    && p.is_live(now, self.ttl_secs)
                    && p.selection.iter().any(|s| s == entity_id)
            })
            .map(|p| p.actor_id.clone())
            .collect()
    }
    pub fn prune_expired(&mut self, now: u64) -> Vec<String> {
        let expired: Vec<String> = self
            .members
            .values()
            .filter(|p| !p.is_live(now, self.ttl_secs))
            .map(|p| p.actor_id.clone())
            .collect();
        for id in &expired {
            self.members.remove(id);
        }
        expired
    }
}

// ---------- RM-1785 entity locks + intents ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockMode {
    Exclusive,
    Shared,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityLock {
    pub entity_id: String,
    pub holder: String,
    pub holder_kind: ActorKind,
    pub mode: LockMode,
    pub intent: String,
    pub generation: u64,
    pub acquired_at: u64,
    pub expires_at: u64,
}
impl EntityLock {
    pub fn is_expired(&self, now: u64) -> bool {
        now >= self.expires_at
    }
}

/// Intent announcement: "I am about to edit X" without holding
/// a lock. Expires quickly; conflicts surface as warnings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Intent {
    pub actor_id: String,
    pub entity_ids: BTreeSet<String>,
    pub description: String,
    pub announced_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockTable {
    pub lock_ttl_secs: u64,
    pub locks: BTreeMap<String, EntityLock>, // entity_id -> lock
    pub intents: BTreeMap<String, Intent>,   // actor_id -> intent
    pub next_generation: u64,
}
impl Default for LockTable {
    fn default() -> Self {
        Self {
            lock_ttl_secs: DEFAULT_LOCK_TTL_SECS,
            locks: BTreeMap::new(),
            intents: BTreeMap::new(),
            next_generation: 1,
        }
    }
}
impl LockTable {
    fn live_lock(&self, entity_id: &str, now: u64) -> Option<&EntityLock> {
        self.locks.get(entity_id).filter(|l| !l.is_expired(now))
    }
    /// Acquire an exclusive lock. Re-acquiring your own lock
    /// renews it (same generation); another holder conflicts
    /// with their intent named. Expired locks are stealable.
    pub fn acquire(
        &mut self,
        entity_id: &str,
        holder: &str,
        holder_kind: ActorKind,
        intent: &str,
        now: u64,
    ) -> PResult<EntityLock> {
        if entity_id.is_empty() || holder.is_empty() || intent.is_empty() {
            return Err(invalid("entity/holder/intent required"));
        }
        if let Some(existing) = self.live_lock(entity_id, now) {
            if existing.holder != holder {
                return Err(PresenceError::LockConflict(format!(
                    "{entity_id} locked by {} ({:?}): {}",
                    existing.holder, existing.holder_kind, existing.intent
                )));
            }
            let generation = existing.generation;
            let lock = EntityLock {
                entity_id: entity_id.into(),
                holder: holder.into(),
                holder_kind,
                mode: LockMode::Exclusive,
                intent: intent.into(),
                generation,
                acquired_at: existing.acquired_at,
                expires_at: now + self.lock_ttl_secs,
            };
            self.locks.insert(entity_id.into(), lock.clone());
            return Ok(lock);
        }
        let generation = self.next_generation;
        self.next_generation += 1;
        let lock = EntityLock {
            entity_id: entity_id.into(),
            holder: holder.into(),
            holder_kind,
            mode: LockMode::Exclusive,
            intent: intent.into(),
            generation,
            acquired_at: now,
            expires_at: now + self.lock_ttl_secs,
        };
        self.locks.insert(entity_id.into(), lock.clone());
        Ok(lock)
    }
    /// All-or-nothing multi-entity acquire (agent edit batches):
    /// on any conflict nothing is locked.
    pub fn acquire_all(
        &mut self,
        entity_ids: &[String],
        holder: &str,
        holder_kind: ActorKind,
        intent: &str,
        now: u64,
    ) -> PResult<Vec<EntityLock>> {
        for id in entity_ids {
            if let Some(existing) = self.live_lock(id, now) {
                if existing.holder != holder {
                    return Err(PresenceError::LockConflict(format!(
                        "{id} locked by {}: {}",
                        existing.holder, existing.intent
                    )));
                }
            }
        }
        let mut locks = Vec::new();
        for id in entity_ids {
            locks.push(self.acquire(id, holder, holder_kind, intent, now)?);
        }
        Ok(locks)
    }
    pub fn release(&mut self, entity_id: &str, holder: &str, generation: u64) -> PResult<()> {
        match self.locks.get(entity_id) {
            Some(lock) if lock.holder == holder && lock.generation == generation => {
                self.locks.remove(entity_id);
                Ok(())
            }
            Some(_) => Err(PresenceError::LockConflict(format!(
                "cannot release {entity_id}: not your current lock"
            ))),
            None => Ok(()), // idempotent release
        }
    }
    pub fn release_all(&mut self, holder: &str) -> usize {
        let mine: Vec<String> = self
            .locks
            .values()
            .filter(|l| l.holder == holder)
            .map(|l| l.entity_id.clone())
            .collect();
        let n = mine.len();
        for id in mine {
            self.locks.remove(&id);
        }
        n
    }
    /// Fencing check before committing an edit: holder +
    /// generation + not expired.
    pub fn check_fence(
        &self,
        entity_id: &str,
        holder: &str,
        generation: u64,
        now: u64,
    ) -> PResult<()> {
        match self.live_lock(entity_id, now) {
            Some(lock) if lock.holder == holder && lock.generation == generation => Ok(()),
            _ => Err(PresenceError::LockConflict(format!(
                "stale lock fence for {entity_id}"
            ))),
        }
    }
    pub fn announce_intent(
        &mut self,
        actor_id: &str,
        entity_ids: BTreeSet<String>,
        description: &str,
        ttl_secs: u64,
        now: u64,
    ) -> PResult<Vec<String>> {
        if actor_id.is_empty() || description.is_empty() || ttl_secs == 0 {
            return Err(invalid("actor/description/ttl required"));
        }
        // Warn about overlapping live intents from others.
        let warnings: Vec<String> = self
            .intents
            .values()
            .filter(|i| i.actor_id != actor_id && now < i.expires_at)
            .filter(|i| !i.entity_ids.is_disjoint(&entity_ids))
            .map(|i| format!("{}: {}", i.actor_id, i.description))
            .collect();
        self.intents.insert(
            actor_id.into(),
            Intent {
                actor_id: actor_id.into(),
                entity_ids,
                description: description.into(),
                announced_at: now,
                expires_at: now + ttl_secs,
            },
        );
        Ok(warnings)
    }
    pub fn live_intents(&self, now: u64) -> Vec<&Intent> {
        self.intents
            .values()
            .filter(|i| now < i.expires_at)
            .collect()
    }
    pub fn prune(&mut self, now: u64) -> (usize, usize) {
        let locks_before = self.locks.len();
        self.locks.retain(|_, l| !l.is_expired(now));
        let intents_before = self.intents.len();
        self.intents.retain(|_, i| now < i.expires_at);
        (
            locks_before - self.locks.len(),
            intents_before - self.intents.len(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn presence(id: &str, kind: ActorKind, now: u64) -> Presence {
        Presence::new(id, kind, id, "tenant-a", "proj", "reviewing shot-3", now).unwrap()
    }
    #[test]
    fn presence_lifecycle_and_isolation() {
        let mut room = PresenceRoom::default();
        room.join(presence("alice", ActorKind::Human, 1000));
        room.join(presence("agent-1", ActorKind::Agent, 1000));
        room.heartbeat(
            "alice",
            Some("scene-1".into()),
            vec!["fox".into()],
            "editing fox",
            1010,
        )
        .unwrap();
        assert_eq!(room.live("tenant-a", "proj", 1020).len(), 2);
        assert_eq!(room.live("tenant-b", "proj", 1020).len(), 0);
        assert_eq!(room.selectors_of("fox", "agent-1", 1020), vec!["alice"]);
        // agent-1 expires (last seen 1000, ttl 30), alice live.
        let pruned = room.prune_expired(1041);
        assert_eq!(pruned, vec!["agent-1"]);
        assert!(room.leave("alice"));
        assert_eq!(color_for("alice"), color_for("alice"));
    }
    #[test]
    fn lock_exclusive_renew_steal_expired() {
        let mut table = LockTable::default();
        let lock = table
            .acquire("fox", "alice", ActorKind::Human, "posing tail", 1000)
            .unwrap();
        assert!(table
            .acquire("fox", "agent-1", ActorKind::Agent, "retarget", 1010)
            .is_err());
        let renewed = table
            .acquire("fox", "alice", ActorKind::Human, "posing tail", 1050)
            .unwrap();
        assert_eq!(renewed.generation, lock.generation);
        assert!(renewed.expires_at > lock.expires_at);
        // After expiry another actor steals; old fence fails.
        let stolen = table
            .acquire("fox", "agent-1", ActorKind::Agent, "retarget", 2000)
            .unwrap();
        assert!(stolen.generation > lock.generation);
        assert!(table
            .check_fence("fox", "alice", lock.generation, 2001)
            .is_err());
        assert!(table
            .check_fence("fox", "agent-1", stolen.generation, 2001)
            .is_ok());
    }
    #[test]
    fn acquire_all_atomic_and_release() {
        let mut table = LockTable::default();
        table
            .acquire("tree", "bob", ActorKind::Human, "pruning", 1000)
            .unwrap();
        let batch = vec!["fox".to_string(), "tree".to_string()];
        assert!(table
            .acquire_all(&batch, "alice", ActorKind::Human, "scene pass", 1010)
            .is_err());
        // Nothing locked for alice.
        assert!(table
            .acquire("fox", "carol", ActorKind::Human, "x", 1011)
            .is_ok());
        table.release_all("carol");
        let locks = table
            .acquire_all(
                &["fox".to_string()],
                "alice",
                ActorKind::Human,
                "pose",
                1020,
            )
            .unwrap();
        table.release("fox", "alice", locks[0].generation).unwrap();
        table.release("fox", "alice", locks[0].generation).unwrap(); // idempotent
        assert_eq!(table.release_all("bob"), 1);
    }
    #[test]
    fn intents_warn_on_overlap_and_expire() {
        let mut table = LockTable::default();
        let entities: BTreeSet<String> = ["fox".to_string()].into();
        assert!(table
            .announce_intent("alice", entities.clone(), "pose fox", 60, 1000)
            .unwrap()
            .is_empty());
        let warnings = table
            .announce_intent("agent-1", entities, "retarget fox", 60, 1010)
            .unwrap();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("alice"));
        assert_eq!(table.live_intents(1030).len(), 2);
        assert_eq!(table.prune(2000), (0, 2));
    }
    #[test]
    fn conflict_names_holder_and_intent() {
        let mut table = LockTable::default();
        table
            .acquire("fox", "alice", ActorKind::Human, "posing tail", 1000)
            .unwrap();
        let err = table
            .acquire("fox", "bob", ActorKind::Human, "scale", 1001)
            .unwrap_err();
        assert!(err.to_string().contains("alice"));
        assert!(err.to_string().contains("posing tail"));
    }
}
