//! Semantic diff (RM-1786), three-way merge (RM-1787),
//! branches (RM-1788), immutable snapshots (RM-1789), history
//! timelines (RM-1790) and selective restore (RM-1791).
//!
//! Model: a project revision is a map of stable-id entities to
//! field maps (scene graph nodes, script units, rigs,
//! animation clips share this shape). Diff/merge operate on
//! that semantic level, never on text lines. Pure logic.
//! Plan 3: G04/G14 (D02/D03/D15/D18/D19/D20/D21/D39/D40).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const MERGE_MODEL_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MergeError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("unknown: {0}")]
    Unknown(String),
    #[error("conflict: {0}")]
    Conflict(String),
}
pub type MResult<T> = Result<T, MergeError>;
fn invalid(m: impl Into<String>) -> MergeError {
    MergeError::Invalid(m.into())
}
pub fn fnv_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    SceneNode,
    ScriptUnit,
    Rig,
    AnimationClip,
    Asset,
    Parameter,
}
impl EntityKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SceneNode => "scene_node",
            Self::ScriptUnit => "script_unit",
            Self::Rig => "rig",
            Self::AnimationClip => "animation_clip",
            Self::Asset => "asset",
            Self::Parameter => "parameter",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub kind: EntityKind,
    pub fields: BTreeMap<String, String>,
}
impl Entity {
    pub fn new(id: &str, kind: EntityKind, fields: &[(&str, &str)]) -> MResult<Self> {
        if id.is_empty() {
            return Err(invalid("entity id required (stable id)"));
        }
        Ok(Self {
            id: id.into(),
            kind,
            fields: fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        })
    }
    pub fn digest(&self) -> String {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        fnv_hex(format!("{}|{}|{}", self.id, self.kind.as_str(), fields.join(",")).as_bytes())
    }
}

/// One immutable project revision (entity map).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Revision {
    pub entities: BTreeMap<String, Entity>,
}
impl Revision {
    pub fn from_entities(entities: Vec<Entity>) -> MResult<Self> {
        let mut map = BTreeMap::new();
        for e in entities {
            if map.insert(e.id.clone(), e).is_some() {
                return Err(invalid("duplicate entity id in revision"));
            }
        }
        Ok(Self { entities: map })
    }
    pub fn digest(&self) -> String {
        let parts: Vec<String> = self
            .entities
            .values()
            .map(|e| format!("{}:{}", e.id, e.digest()))
            .collect();
        fnv_hex(parts.join("\n").as_bytes())
    }
    pub fn get(&self, id: &str) -> Option<&Entity> {
        self.entities.get(id)
    }
}

// ---------- RM-1786 semantic diff ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldChange {
    pub entity_id: String,
    pub field: String,
    pub before: Option<String>,
    pub after: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SemanticDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<FieldChange>,
    pub kind_changed: Vec<String>,
}
impl SemanticDiff {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.changed.is_empty()
            && self.kind_changed.is_empty()
    }
    pub fn summary(&self) -> String {
        format!(
            "+{} -{} ~{} fields, {} kind changes",
            self.added.len(),
            self.removed.len(),
            self.changed.len(),
            self.kind_changed.len()
        )
    }
    pub fn touched_entities(&self) -> BTreeSet<String> {
        let mut set: BTreeSet<String> = self.added.iter().chain(&self.removed).cloned().collect();
        set.extend(self.changed.iter().map(|c| c.entity_id.clone()));
        set.extend(self.kind_changed.iter().cloned());
        set
    }
}
pub fn diff_revisions(before: &Revision, after: &Revision) -> SemanticDiff {
    let mut diff = SemanticDiff::default();
    for (id, entity) in &after.entities {
        match before.entities.get(id) {
            None => diff.added.push(id.clone()),
            Some(old) => {
                if old.kind != entity.kind {
                    diff.kind_changed.push(id.clone());
                }
                let fields: BTreeSet<&String> =
                    old.fields.keys().chain(entity.fields.keys()).collect();
                for field in fields {
                    let (b, a) = (old.fields.get(field), entity.fields.get(field));
                    if b != a {
                        diff.changed.push(FieldChange {
                            entity_id: id.clone(),
                            field: field.clone(),
                            before: b.cloned(),
                            after: a.cloned(),
                        });
                    }
                }
            }
        }
    }
    for id in before.entities.keys() {
        if !after.entities.contains_key(id) {
            diff.removed.push(id.clone());
        }
    }
    diff
}

// ---------- RM-1787 three-way merge ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeConflict {
    pub entity_id: String,
    pub field: Option<String>,
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeOutcome {
    pub merged: Revision,
    pub conflicts: Vec<MergeConflict>,
    pub auto_merged_entities: Vec<String>,
}
impl MergeOutcome {
    pub fn is_clean(&self) -> bool {
        self.conflicts.is_empty()
    }
}

/// Three-way merge on stable ids + fields. Rules:
/// - one side changed -> take it; both changed identically -> take it
/// - both changed differently -> explicit conflict, base kept
/// - delete vs modify -> conflict, modified kept (no silent loss)
/// - add vs add different -> conflict, ours kept, flagged
pub fn three_way_merge(base: &Revision, ours: &Revision, theirs: &Revision) -> MergeOutcome {
    let mut merged = Revision::default();
    let mut conflicts = Vec::new();
    let mut auto = Vec::new();
    let ids: BTreeSet<&String> = base
        .entities
        .keys()
        .chain(ours.entities.keys())
        .chain(theirs.entities.keys())
        .collect();
    for id in ids {
        let (b, o, t) = (
            base.entities.get(id),
            ours.entities.get(id),
            theirs.entities.get(id),
        );
        match (b, o, t) {
            (None, Some(o), None) => {
                merged.entities.insert(id.clone(), o.clone());
                auto.push(id.clone());
            }
            (None, None, Some(t)) => {
                merged.entities.insert(id.clone(), t.clone());
                auto.push(id.clone());
            }
            (None, Some(o), Some(t)) => {
                if o == t {
                    merged.entities.insert(id.clone(), o.clone());
                } else {
                    conflicts.push(MergeConflict {
                        entity_id: id.clone(),
                        field: None,
                        base: None,
                        ours: Some(o.digest()),
                        theirs: Some(t.digest()),
                        reason: "added on both sides with different content".into(),
                    });
                    merged.entities.insert(id.clone(), o.clone());
                }
            }
            (Some(_), None, None) => {} // deleted both sides
            (Some(b), Some(o), None) => {
                if o == b {
                    // deleted by theirs, untouched by ours: delete
                    auto.push(id.clone());
                } else {
                    conflicts.push(MergeConflict {
                        entity_id: id.clone(),
                        field: None,
                        base: Some(b.digest()),
                        ours: Some(o.digest()),
                        theirs: None,
                        reason: "deleted by theirs, modified by ours".into(),
                    });
                    merged.entities.insert(id.clone(), o.clone());
                }
            }
            (Some(b), None, Some(t)) => {
                if t == b {
                    auto.push(id.clone());
                } else {
                    conflicts.push(MergeConflict {
                        entity_id: id.clone(),
                        field: None,
                        base: Some(b.digest()),
                        ours: None,
                        theirs: Some(t.digest()),
                        reason: "deleted by ours, modified by theirs".into(),
                    });
                    merged.entities.insert(id.clone(), t.clone());
                }
            }
            (Some(b), Some(o), Some(t)) => {
                if o == t {
                    merged.entities.insert(id.clone(), o.clone());
                } else if o == b {
                    merged.entities.insert(id.clone(), t.clone());
                    auto.push(id.clone());
                } else if t == b {
                    merged.entities.insert(id.clone(), o.clone());
                    auto.push(id.clone());
                } else {
                    // Field-level merge.
                    let mut entity = b.clone();
                    entity.kind = o.kind;
                    let fields: BTreeSet<&String> = b
                        .fields
                        .keys()
                        .chain(o.fields.keys())
                        .chain(t.fields.keys())
                        .collect();
                    let mut entity_conflicts = 0;
                    for field in fields {
                        let (bv, ov, tv) = (
                            b.fields.get(field),
                            o.fields.get(field),
                            t.fields.get(field),
                        );
                        let chosen = if ov == tv {
                            ov
                        } else if ov == bv {
                            tv
                        } else if tv == bv {
                            ov
                        } else {
                            entity_conflicts += 1;
                            conflicts.push(MergeConflict {
                                entity_id: id.clone(),
                                field: Some(field.clone()),
                                base: bv.cloned(),
                                ours: ov.cloned(),
                                theirs: tv.cloned(),
                                reason: "both sides changed the same field".into(),
                            });
                            bv // keep base until resolved
                        };
                        match chosen {
                            Some(v) => {
                                entity.fields.insert(field.clone(), v.clone());
                            }
                            None => {
                                entity.fields.remove(field);
                            }
                        }
                    }
                    if o.kind != t.kind && o.kind != b.kind && t.kind != b.kind {
                        conflicts.push(MergeConflict {
                            entity_id: id.clone(),
                            field: Some("__kind".into()),
                            base: Some(b.kind.as_str().into()),
                            ours: Some(o.kind.as_str().into()),
                            theirs: Some(t.kind.as_str().into()),
                            reason: "both sides changed entity kind".into(),
                        });
                        entity.kind = b.kind;
                    } else if t.kind != b.kind && o.kind == b.kind {
                        entity.kind = t.kind;
                    }
                    if entity_conflicts == 0 {
                        auto.push(id.clone());
                    }
                    merged.entities.insert(id.clone(), entity);
                }
            }
            (None, None, None) => unreachable!("id came from some revision"),
        }
    }
    MergeOutcome {
        merged,
        conflicts,
        auto_merged_entities: auto,
    }
}

/// Resolve one field conflict by choosing a side.
pub fn resolve_conflict(
    outcome: &mut MergeOutcome,
    entity_id: &str,
    field: &str,
    choose_theirs: bool,
) -> MResult<()> {
    let pos = outcome
        .conflicts
        .iter()
        .position(|c| c.entity_id == entity_id && c.field.as_deref() == Some(field))
        .ok_or_else(|| MergeError::Unknown(format!("conflict {entity_id}.{field}")))?;
    let conflict = outcome.conflicts.remove(pos);
    let value = if choose_theirs {
        conflict.theirs
    } else {
        conflict.ours
    };
    let entity = outcome
        .merged
        .entities
        .get_mut(entity_id)
        .ok_or_else(|| MergeError::Unknown(entity_id.into()))?;
    match value {
        Some(v) => {
            entity.fields.insert(field.into(), v);
        }
        None => {
            entity.fields.remove(field);
        }
    }
    Ok(())
}

// ---------- RM-1788 branches, RM-1789 snapshots ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub label: String,
    pub revision_digest: String,
    pub revision: Revision,
    pub created_by: String,
    pub created_at: u64,
    pub parent_snapshot: Option<String>,
}
impl Snapshot {
    pub fn new(
        id: &str,
        label: &str,
        revision: Revision,
        created_by: &str,
        now: u64,
        parent_snapshot: Option<String>,
    ) -> MResult<Self> {
        if id.is_empty() || label.is_empty() || created_by.is_empty() {
            return Err(invalid("snapshot id/label/creator required"));
        }
        let revision_digest = revision.digest();
        Ok(Self {
            id: id.into(),
            label: label.into(),
            revision_digest,
            revision,
            created_by: created_by.into(),
            created_at: now,
            parent_snapshot,
        })
    }
    /// Immutable: digest must still match content.
    pub fn verify(&self) -> bool {
        self.revision.digest() == self.revision_digest
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Branch {
    pub name: String,
    pub purpose: String, // alternate-shot | character-variant | client-version | ...
    pub head_snapshot: String,
    pub base_snapshot: String,
    pub created_by: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VersionStore {
    pub version: u32,
    pub snapshots: BTreeMap<String, Snapshot>,
    pub branches: BTreeMap<String, Branch>,
}
impl VersionStore {
    pub fn new() -> Self {
        Self {
            version: MERGE_MODEL_VERSION,
            ..Default::default()
        }
    }
    pub fn add_snapshot(&mut self, snapshot: Snapshot) -> MResult<()> {
        if !snapshot.verify() {
            return Err(MergeError::Conflict("snapshot digest mismatch".into()));
        }
        if self.snapshots.contains_key(&snapshot.id) {
            return Err(MergeError::Conflict(format!(
                "snapshot {} already exists (immutable)",
                snapshot.id
            )));
        }
        self.snapshots.insert(snapshot.id.clone(), snapshot);
        Ok(())
    }
    pub fn create_branch(
        &mut self,
        name: &str,
        purpose: &str,
        from_snapshot: &str,
        created_by: &str,
        now: u64,
    ) -> MResult<()> {
        if name.is_empty() || self.branches.contains_key(name) {
            return Err(invalid(format!("empty or duplicate branch '{name}'")));
        }
        if !self.snapshots.contains_key(from_snapshot) {
            return Err(MergeError::Unknown(from_snapshot.into()));
        }
        self.branches.insert(
            name.into(),
            Branch {
                name: name.into(),
                purpose: purpose.into(),
                head_snapshot: from_snapshot.into(),
                base_snapshot: from_snapshot.into(),
                created_by: created_by.into(),
                created_at: now,
            },
        );
        Ok(())
    }
    pub fn advance_branch(&mut self, name: &str, snapshot_id: &str) -> MResult<()> {
        if !self.snapshots.contains_key(snapshot_id) {
            return Err(MergeError::Unknown(snapshot_id.into()));
        }
        let branch = self
            .branches
            .get_mut(name)
            .ok_or_else(|| MergeError::Unknown(name.into()))?;
        branch.head_snapshot = snapshot_id.into();
        Ok(())
    }
    /// Merge a branch into a target revision using the branch's
    /// base snapshot as the merge base.
    pub fn merge_branch(&self, branch_name: &str, target: &Revision) -> MResult<MergeOutcome> {
        let branch = self
            .branches
            .get(branch_name)
            .ok_or_else(|| MergeError::Unknown(branch_name.into()))?;
        let base = &self
            .snapshots
            .get(&branch.base_snapshot)
            .ok_or_else(|| MergeError::Unknown(branch.base_snapshot.clone()))?
            .revision;
        let head = &self
            .snapshots
            .get(&branch.head_snapshot)
            .ok_or_else(|| MergeError::Unknown(branch.head_snapshot.clone()))?
            .revision;
        Ok(three_way_merge(base, target, head))
    }
}

// ---------- RM-1790 history, RM-1791 selective restore ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryKind {
    Edit,
    ScriptRun,
    Render,
    Approval,
    Snapshot,
    Branch,
    Merge,
    Restore,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub seq: u64,
    pub at: u64,
    pub kind: HistoryKind,
    pub actor: String,
    pub actor_is_agent: bool,
    pub summary: String,
    pub snapshot_id: Option<String>,
    pub entity_ids: Vec<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryTimeline {
    pub events: Vec<HistoryEvent>,
}
impl HistoryTimeline {
    #[allow(clippy::too_many_arguments)]
    pub fn append(
        &mut self,
        at: u64,
        kind: HistoryKind,
        actor: &str,
        actor_is_agent: bool,
        summary: &str,
        snapshot_id: Option<String>,
        entity_ids: Vec<String>,
    ) -> u64 {
        let seq = self.events.len() as u64;
        self.events.push(HistoryEvent {
            seq,
            at,
            kind,
            actor: actor.into(),
            actor_is_agent,
            summary: summary.into(),
            snapshot_id,
            entity_ids,
        });
        seq
    }
    pub fn for_entity<'a>(&'a self, entity_id: &'a str) -> Vec<&'a HistoryEvent> {
        self.events
            .iter()
            .filter(|e| e.entity_ids.iter().any(|id| id == entity_id))
            .collect()
    }
    pub fn between(&self, from: u64, to: u64) -> Vec<&HistoryEvent> {
        self.events
            .iter()
            .filter(|e| e.at >= from && e.at <= to)
            .collect()
    }
    pub fn by_kind(&self, kind: HistoryKind) -> Vec<&HistoryEvent> {
        self.events.iter().filter(|e| e.kind == kind).collect()
    }
}

/// RM-1791: restore selected entities (scene/rig/clip/asset/
/// parameter) from a snapshot into the current revision,
/// leaving everything else untouched. Returns the diff the
/// restore applies, for review before committing.
pub fn selective_restore(
    current: &Revision,
    snapshot: &Snapshot,
    entity_ids: &BTreeSet<String>,
) -> MResult<(Revision, SemanticDiff)> {
    if !snapshot.verify() {
        return Err(MergeError::Conflict("snapshot digest mismatch".into()));
    }
    let mut restored = current.clone();
    for id in entity_ids {
        match snapshot.revision.entities.get(id) {
            Some(entity) => {
                restored.entities.insert(id.clone(), entity.clone());
            }
            None => {
                // Entity did not exist then: restoring removes it.
                restored.entities.remove(id);
            }
        }
    }
    let diff = diff_revisions(current, &restored);
    Ok((restored, diff))
}
/// Restore by kind (e.g. all rigs) from a snapshot.
pub fn selective_restore_kind(
    current: &Revision,
    snapshot: &Snapshot,
    kind: EntityKind,
) -> MResult<(Revision, SemanticDiff)> {
    let ids: BTreeSet<String> = current
        .entities
        .values()
        .chain(snapshot.revision.entities.values())
        .filter(|e| e.kind == kind)
        .map(|e| e.id.clone())
        .collect();
    selective_restore(current, snapshot, &ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rev(entities: Vec<Entity>) -> Revision {
        Revision::from_entities(entities).unwrap()
    }
    fn fox(tail: &str, color: &str) -> Entity {
        Entity::new("fox", EntityKind::Rig, &[("tail", tail), ("color", color)]).unwrap()
    }
    #[test]
    fn semantic_diff_categories() {
        let before = rev(vec![fox("up", "orange")]);
        let after = rev(vec![
            fox("down", "orange"),
            Entity::new("tree", EntityKind::SceneNode, &[("x", "1")]).unwrap(),
        ]);
        let diff = diff_revisions(&before, &after);
        assert_eq!(diff.added, vec!["tree"]);
        assert_eq!(diff.changed.len(), 1);
        assert_eq!(diff.changed[0].field, "tail");
        assert!(diff_revisions(&before, &before).is_empty());
    }
    #[test]
    fn merge_disjoint_fields_auto() {
        let base = rev(vec![fox("up", "orange")]);
        let ours = rev(vec![fox("down", "orange")]);
        let theirs = rev(vec![fox("up", "red")]);
        let outcome = three_way_merge(&base, &ours, &theirs);
        assert!(outcome.is_clean());
        let fox = &outcome.merged.entities["fox"];
        assert_eq!(fox.fields["tail"], "down");
        assert_eq!(fox.fields["color"], "red");
    }
    #[test]
    fn merge_same_field_conflict_and_resolve() {
        let base = rev(vec![fox("up", "orange")]);
        let ours = rev(vec![fox("down", "orange")]);
        let theirs = rev(vec![fox("curled", "orange")]);
        let mut outcome = three_way_merge(&base, &ours, &theirs);
        assert_eq!(outcome.conflicts.len(), 1);
        assert_eq!(outcome.merged.entities["fox"].fields["tail"], "up"); // base kept
        resolve_conflict(&mut outcome, "fox", "tail", true).unwrap();
        assert!(outcome.is_clean());
        assert_eq!(outcome.merged.entities["fox"].fields["tail"], "curled");
    }
    #[test]
    fn merge_delete_vs_modify_conflicts() {
        let base = rev(vec![fox("up", "orange")]);
        let ours = rev(vec![]);
        let theirs = rev(vec![fox("down", "orange")]);
        let outcome = three_way_merge(&base, &ours, &theirs);
        assert_eq!(outcome.conflicts.len(), 1);
        assert!(outcome.merged.entities.contains_key("fox")); // no silent loss
                                                              // Delete vs untouched deletes cleanly.
        let clean = three_way_merge(&base, &ours, &base);
        assert!(clean.is_clean());
        assert!(clean.merged.entities.is_empty());
    }
    #[test]
    fn branches_snapshots_merge() {
        let base_rev = rev(vec![fox("up", "orange")]);
        let mut store = VersionStore::new();
        store
            .add_snapshot(
                Snapshot::new("snap-1", "v1", base_rev.clone(), "alice", 100, None).unwrap(),
            )
            .unwrap();
        assert!(store
            .add_snapshot(Snapshot::new("snap-1", "dup", base_rev, "alice", 101, None).unwrap())
            .is_err());
        store
            .create_branch("client-cut", "client-version", "snap-1", "alice", 110)
            .unwrap();
        let branch_rev = rev(vec![fox("up", "red")]);
        store
            .add_snapshot(
                Snapshot::new(
                    "snap-2",
                    "red fox",
                    branch_rev,
                    "bob",
                    120,
                    Some("snap-1".into()),
                )
                .unwrap(),
            )
            .unwrap();
        store.advance_branch("client-cut", "snap-2").unwrap();
        let target = rev(vec![fox("down", "orange")]);
        let outcome = store.merge_branch("client-cut", &target).unwrap();
        assert!(outcome.is_clean());
        assert_eq!(outcome.merged.entities["fox"].fields["color"], "red");
        assert_eq!(outcome.merged.entities["fox"].fields["tail"], "down");
    }
    #[test]
    fn snapshot_immutable_verify() {
        let mut snap =
            Snapshot::new("s", "label", rev(vec![fox("up", "orange")]), "a", 1, None).unwrap();
        assert!(snap.verify());
        snap.revision
            .entities
            .get_mut("fox")
            .unwrap()
            .fields
            .insert("tail".into(), "down".into());
        assert!(!snap.verify());
    }
    #[test]
    fn selective_restore_entities_and_kind() {
        let snap = Snapshot::new(
            "s1",
            "before",
            rev(vec![
                fox("up", "orange"),
                Entity::new("tree", EntityKind::SceneNode, &[("x", "1")]).unwrap(),
            ]),
            "alice",
            100,
            None,
        )
        .unwrap();
        let current = rev(vec![
            fox("down", "red"),
            Entity::new("tree", EntityKind::SceneNode, &[("x", "9")]).unwrap(),
            Entity::new("rock", EntityKind::SceneNode, &[("x", "2")]).unwrap(),
        ]);
        let (restored, diff) =
            selective_restore(&current, &snap, &["fox".to_string()].into()).unwrap();
        assert_eq!(restored.entities["fox"].fields["tail"], "up");
        assert_eq!(restored.entities["tree"].fields["x"], "9"); // untouched
        assert_eq!(diff.changed.len(), 2);
        let (restored2, _) =
            selective_restore_kind(&current, &snap, EntityKind::SceneNode).unwrap();
        assert_eq!(restored2.entities["tree"].fields["x"], "1");
        assert!(!restored2.entities.contains_key("rock")); // absent then
        assert_eq!(restored2.entities["fox"].fields["tail"], "down");
    }
    #[test]
    fn history_timeline_queries() {
        let mut history = HistoryTimeline::default();
        history.append(
            100,
            HistoryKind::Edit,
            "alice",
            false,
            "pose fox",
            None,
            vec!["fox".into()],
        );
        history.append(
            200,
            HistoryKind::ScriptRun,
            "agent-1",
            true,
            "build scene",
            None,
            vec!["tree".into()],
        );
        history.append(
            300,
            HistoryKind::Approval,
            "bob",
            false,
            "approve shot",
            None,
            vec![],
        );
        assert_eq!(history.for_entity("fox").len(), 1);
        assert_eq!(history.between(150, 300).len(), 2);
        assert_eq!(history.by_kind(HistoryKind::ScriptRun).len(), 1);
        assert_eq!(history.events[1].seq, 1);
    }
}
