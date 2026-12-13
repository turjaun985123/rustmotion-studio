//! Anchored comments (RM-1781), frame-accurate review
//! annotations (RM-1782), approval states (RM-1783), review
//! packages (RM-1792), share links (RM-1793) and notification
//! routing (RM-1794). Pure state machines over injected time;
//! transport/storage are integration concerns. Complements
//! the existing `comments` module with the production-review
//! model (anchors, timecode, approvals, sharing).
//! Plan 3: G05/G17/G19 (D02/D03/D09/D15/D17/D19/D21/D38/D44).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const REVIEW_MODEL_VERSION: u32 = 1;
pub const MAX_COMMENT_LEN: usize = 8000;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReviewError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("unknown: {0}")]
    Unknown(String),
    #[error("denied: {0}")]
    Denied(String),
    #[error("conflict: {0}")]
    Conflict(String),
}
pub type RResult<T> = Result<T, ReviewError>;
fn invalid(m: impl Into<String>) -> ReviewError {
    ReviewError::Invalid(m.into())
}

/// Deterministic FNV-1a hex (identity/dedupe only, NOT crypto;
/// rm-collab has no sha2 dependency).
pub fn fnv_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// RM-1781 comment anchor: exactly what the comment pins to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "anchor", rename_all = "snake_case")]
pub enum CommentAnchor {
    Entity {
        entity_id: String,
    },
    Frame {
        frame: u64,
    },
    Shot {
        shot_id: String,
    },
    Rig {
        rig_id: String,
        bone: Option<String>,
    },
    Script {
        script_id: String,
        line: u32,
    },
    Scene {
        scene_id: String,
    },
}
impl CommentAnchor {
    pub fn validate(&self) -> RResult<()> {
        let empty = match self {
            Self::Entity { entity_id } => entity_id.is_empty(),
            Self::Shot { shot_id } => shot_id.is_empty(),
            Self::Rig { rig_id, .. } => rig_id.is_empty(),
            Self::Script { script_id, line } => script_id.is_empty() || *line == 0,
            Self::Scene { scene_id } => scene_id.is_empty(),
            Self::Frame { .. } => false,
        };
        if empty {
            Err(invalid("anchor id must be non-empty (script line >= 1)"))
        } else {
            Ok(())
        }
    }
    pub fn key(&self) -> String {
        match self {
            Self::Entity { entity_id } => format!("entity:{entity_id}"),
            Self::Frame { frame } => format!("frame:{frame}"),
            Self::Shot { shot_id } => format!("shot:{shot_id}"),
            Self::Rig { rig_id, bone } => {
                format!("rig:{rig_id}:{}", bone.as_deref().unwrap_or("-"))
            }
            Self::Script { script_id, line } => format!("script:{script_id}:{line}"),
            Self::Scene { scene_id } => format!("scene:{scene_id}"),
        }
    }
}

/// RM-1782 timecode: frame-accurate, fps-explicit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Timecode {
    pub frame: u64,
    pub fps_num: u32,
    pub fps_den: u32,
}
impl Timecode {
    pub fn new(frame: u64, fps_num: u32, fps_den: u32) -> RResult<Self> {
        if fps_num == 0 || fps_den == 0 {
            return Err(invalid("fps numerator/denominator must be > 0"));
        }
        Ok(Self {
            frame,
            fps_num,
            fps_den,
        })
    }
    pub fn seconds(&self) -> f64 {
        self.frame as f64 * f64::from(self.fps_den) / f64::from(self.fps_num)
    }
    /// HH:MM:SS:FF at the nominal (rounded) fps.
    pub fn label(&self) -> String {
        let fps = (u64::from(self.fps_num) + u64::from(self.fps_den) / 2) / u64::from(self.fps_den);
        let fps = fps.max(1);
        let total_secs = self.frame / fps;
        let ff = self.frame % fps;
        format!(
            "{:02}:{:02}:{:02}:{:02}",
            total_secs / 3600,
            (total_secs / 60) % 60,
            total_secs % 60,
            ff
        )
    }
    pub fn rescale(&self, fps_num: u32, fps_den: u32) -> RResult<Timecode> {
        let secs = self.seconds();
        let frame = (secs * f64::from(fps_num) / f64::from(fps_den)).round() as u64;
        Timecode::new(frame, fps_num, fps_den)
    }
}

/// Camera metadata pinned to an annotation so a reviewer sees
/// exactly what the annotator saw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraMeta {
    pub camera_id: String,
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub fov_degrees: f64,
}
impl CameraMeta {
    pub fn validate(&self) -> RResult<()> {
        if self.camera_id.is_empty() {
            return Err(invalid("camera_id required"));
        }
        if !(1.0..=179.0).contains(&self.fov_degrees) {
            return Err(invalid("fov_degrees must be 1..=179"));
        }
        if self
            .position
            .iter()
            .chain(&self.target)
            .any(|v| !v.is_finite())
        {
            return Err(invalid("camera vectors must be finite"));
        }
        Ok(())
    }
    pub fn digest(&self) -> String {
        fnv_hex(
            format!(
                "{}|{:?}|{:?}|{}",
                self.camera_id, self.position, self.target, self.fov_degrees
            )
            .as_bytes(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CommentState {
    #[default]
    Open,
    Resolved,
    WontFix,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: String,
    pub tenant: String,
    pub project: String,
    pub anchor: CommentAnchor,
    pub timecode: Option<Timecode>,
    pub camera: Option<CameraMeta>,
    pub author: String,
    pub author_is_agent: bool,
    pub body: String,
    pub mentions: Vec<String>,
    pub state: CommentState,
    pub created_at: u64,
    pub updated_at: u64,
    pub parent_id: Option<String>,
    pub resolved_by: Option<String>,
}
impl ReviewComment {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        tenant: &str,
        project: &str,
        anchor: CommentAnchor,
        author: &str,
        author_is_agent: bool,
        body: &str,
        now: u64,
    ) -> RResult<Self> {
        anchor.validate()?;
        if id.is_empty() || tenant.is_empty() || author.is_empty() {
            return Err(invalid("id/tenant/author required"));
        }
        if body.is_empty() || body.chars().count() > MAX_COMMENT_LEN {
            return Err(invalid("comment body must be 1..=8000 chars"));
        }
        Ok(Self {
            id: id.into(),
            tenant: tenant.into(),
            project: project.into(),
            anchor,
            timecode: None,
            camera: None,
            author: author.into(),
            author_is_agent,
            body: body.into(),
            mentions: extract_mentions(body),
            state: CommentState::Open,
            created_at: now,
            updated_at: now,
            parent_id: None,
            resolved_by: None,
        })
    }
    pub fn with_frame_annotation(mut self, tc: Timecode, camera: CameraMeta) -> RResult<Self> {
        camera.validate()?;
        self.timecode = Some(tc);
        self.camera = Some(camera);
        Ok(self)
    }
    pub fn resolve(&mut self, by: &str, wont_fix: bool, now: u64) -> RResult<()> {
        if self.state != CommentState::Open {
            return Err(ReviewError::Conflict(format!(
                "comment {} already {:?}",
                self.id, self.state
            )));
        }
        self.state = if wont_fix {
            CommentState::WontFix
        } else {
            CommentState::Resolved
        };
        self.resolved_by = Some(by.into());
        self.updated_at = now;
        Ok(())
    }
    pub fn reopen(&mut self, now: u64) -> RResult<()> {
        if self.state == CommentState::Open {
            return Err(ReviewError::Conflict("comment already open".into()));
        }
        self.state = CommentState::Open;
        self.resolved_by = None;
        self.updated_at = now;
        Ok(())
    }
}

/// `@name` mentions, deduped in first-seen order.
pub fn extract_mentions(body: &str) -> Vec<String> {
    let mut mentions: Vec<String> = Vec::new();
    for word in body.split_whitespace() {
        if let Some(name) = word.strip_prefix('@') {
            let name: String = name
                .chars()
                .take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
                .collect();
            if !name.is_empty() && !mentions.contains(&name) {
                mentions.push(name);
            }
        }
    }
    mentions
}

// ---------- RM-1783 approvals ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    #[default]
    Pending,
    Approved,
    ChangesRequested,
    Rejected,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalTarget {
    Shot,
    Scene,
    FinalDelivery,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Approval {
    pub target_kind: ApprovalTarget,
    pub target_id: String,
    pub revision_digest: String,
    pub state: ApprovalState,
    pub decided_by: Option<String>,
    pub decided_at: Option<u64>,
    pub note: String,
    /// Approvals required (quorum) and received so far.
    pub quorum: u32,
    pub approvals: BTreeSet<String>,
}
impl Approval {
    pub fn new(
        target_kind: ApprovalTarget,
        target_id: &str,
        revision_digest: &str,
        quorum: u32,
    ) -> RResult<Self> {
        if target_id.is_empty() || revision_digest.is_empty() || quorum == 0 {
            return Err(invalid("target/digest required, quorum >= 1"));
        }
        Ok(Self {
            target_kind,
            target_id: target_id.into(),
            revision_digest: revision_digest.into(),
            state: ApprovalState::Pending,
            decided_by: None,
            decided_at: None,
            note: String::new(),
            quorum,
            approvals: BTreeSet::new(),
        })
    }
    /// Approve a specific revision. Approving a stale revision
    /// (content changed since review started) is a conflict,
    /// never a silent pass.
    pub fn approve(&mut self, by: &str, revision_digest: &str, now: u64) -> RResult<ApprovalState> {
        if revision_digest != self.revision_digest {
            return Err(ReviewError::Conflict(
                "revision changed since review; re-review required".into(),
            ));
        }
        if matches!(self.state, ApprovalState::Rejected) {
            return Err(ReviewError::Conflict(
                "rejected approval cannot be approved".into(),
            ));
        }
        self.approvals.insert(by.into());
        if self.approvals.len() as u32 >= self.quorum {
            self.state = ApprovalState::Approved;
            self.decided_by = Some(by.into());
            self.decided_at = Some(now);
        }
        Ok(self.state)
    }
    pub fn request_changes(&mut self, by: &str, note: &str, now: u64) -> RResult<()> {
        if note.is_empty() {
            return Err(invalid("changes-requested requires a note"));
        }
        self.state = ApprovalState::ChangesRequested;
        self.approvals.clear();
        self.decided_by = Some(by.into());
        self.decided_at = Some(now);
        self.note = note.into();
        Ok(())
    }
    pub fn reject(&mut self, by: &str, note: &str, now: u64) -> RResult<()> {
        self.state = ApprovalState::Rejected;
        self.decided_by = Some(by.into());
        self.decided_at = Some(now);
        self.note = note.into();
        Ok(())
    }
    /// New revision resets the decision (history lives in the
    /// timeline module, collab_merge).
    pub fn new_revision(&mut self, revision_digest: &str) {
        self.revision_digest = revision_digest.into();
        self.state = ApprovalState::Pending;
        self.approvals.clear();
        self.decided_by = None;
        self.decided_at = None;
        self.note.clear();
    }
    pub fn is_final_gate_open(&self) -> bool {
        self.state == ApprovalState::Approved
    }
}

/// Delivery gate: every shot/scene approved + final approved +
/// no open comments on the delivery anchors.
pub fn delivery_gate(
    approvals: &[Approval],
    comments: &[ReviewComment],
) -> Result<(), Vec<String>> {
    let mut blockers = Vec::new();
    for a in approvals {
        if a.state != ApprovalState::Approved {
            blockers.push(format!(
                "{:?} {} is {:?}",
                a.target_kind, a.target_id, a.state
            ));
        }
    }
    let open = comments
        .iter()
        .filter(|c| c.state == CommentState::Open)
        .count();
    if open > 0 {
        blockers.push(format!("{open} open review comments"));
    }
    if approvals.is_empty() {
        blockers.push("no approvals recorded".into());
    }
    if blockers.is_empty() {
        Ok(())
    } else {
        Err(blockers)
    }
}

// ---------- RM-1792 review packages ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageEntry {
    pub path: String,
    pub kind: String, // video|captions|notes|manifest|contact_sheet
    pub digest: String,
    pub size_bytes: u64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewPackage {
    pub id: String,
    pub project: String,
    pub revision_digest: String,
    pub entries: Vec<PackageEntry>,
    pub created_at: u64,
    pub package_digest: String,
}
impl ReviewPackage {
    pub fn build(
        id: &str,
        project: &str,
        revision_digest: &str,
        mut entries: Vec<PackageEntry>,
        now: u64,
    ) -> RResult<Self> {
        let required = ["video", "captions", "notes", "manifest"];
        for kind in required {
            if !entries.iter().any(|e| e.kind == kind) {
                return Err(invalid(format!("review package missing {kind} entry")));
            }
        }
        let mut paths = BTreeSet::new();
        for e in &entries {
            if e.path.is_empty() || e.path.contains("..") || e.path.starts_with('/') {
                return Err(invalid(format!("unsafe package path '{}'", e.path)));
            }
            if !paths.insert(e.path.clone()) {
                return Err(invalid(format!("duplicate package path '{}'", e.path)));
            }
            if e.digest.is_empty() {
                return Err(invalid("package entry digest required"));
            }
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let manifest: Vec<String> = entries
            .iter()
            .map(|e| format!("{}|{}|{}|{}", e.path, e.kind, e.digest, e.size_bytes))
            .collect();
        let package_digest =
            fnv_hex(format!("{project}|{revision_digest}|{}", manifest.join("\n")).as_bytes());
        Ok(Self {
            id: id.into(),
            project: project.into(),
            revision_digest: revision_digest.into(),
            entries,
            created_at: now,
            package_digest,
        })
    }
    pub fn total_bytes(&self) -> u64 {
        self.entries.iter().map(|e| e.size_bytes).sum()
    }
}

// ---------- RM-1793 share links ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareScope {
    View,
    Comment,
    Approve,
    Download,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: String,
    pub tenant: String,
    pub project: String,
    /// Hash of the bearer token; the token itself is shown once
    /// at creation and never stored.
    pub token_hash: String,
    pub scopes: BTreeSet<ShareScope>,
    pub expires_at: u64,
    pub revoked: bool,
    pub watermark: Option<String>,
    pub created_by: String,
    pub created_at: u64,
    pub max_uses: Option<u32>,
    pub uses: u32,
}
impl ShareLink {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        tenant: &str,
        project: &str,
        token: &str,
        scopes: BTreeSet<ShareScope>,
        expires_at: u64,
        watermark: Option<String>,
        created_by: &str,
        now: u64,
    ) -> RResult<Self> {
        if token.len() < 16 {
            return Err(invalid("share token must be at least 16 chars"));
        }
        if scopes.is_empty() {
            return Err(invalid("share link needs at least one scope"));
        }
        if expires_at <= now {
            return Err(invalid("share link expiry must be in the future"));
        }
        Ok(Self {
            id: id.into(),
            tenant: tenant.into(),
            project: project.into(),
            token_hash: fnv_hex(token.as_bytes()),
            scopes,
            expires_at,
            revoked: false,
            watermark,
            created_by: created_by.into(),
            created_at: now,
            max_uses: None,
            uses: 0,
        })
    }
    pub fn authorize(&mut self, token: &str, scope: ShareScope, now: u64) -> RResult<()> {
        if self.revoked {
            return Err(ReviewError::Denied("share link revoked".into()));
        }
        if now >= self.expires_at {
            return Err(ReviewError::Denied("share link expired".into()));
        }
        if fnv_hex(token.as_bytes()) != self.token_hash {
            return Err(ReviewError::Denied("invalid share token".into()));
        }
        if !self.scopes.contains(&scope) {
            return Err(ReviewError::Denied(format!("scope {scope:?} not granted")));
        }
        if let Some(max) = self.max_uses {
            if self.uses >= max {
                return Err(ReviewError::Denied("share link use limit reached".into()));
            }
        }
        self.uses += 1;
        Ok(())
    }
    pub fn revoke(&mut self) {
        self.revoked = true;
    }
}

// ---------- RM-1794 notifications ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Mention,
    ApprovalRequested,
    Approved,
    ChangesRequested,
    JobFailed,
    JobCompleted,
    CommentResolved,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notification {
    pub id: String,
    pub recipient: String,
    pub kind: NotificationKind,
    pub subject: String,
    pub body: String,
    pub created_at: u64,
    pub read_at: Option<u64>,
    /// Dedupe key: same event never notifies twice.
    pub dedupe_key: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationBox {
    pub items: BTreeMap<String, Notification>,
    pub dedupe: BTreeSet<String>,
    pub muted_kinds: BTreeMap<String, BTreeSet<String>>, // user -> kind names
}
impl NotificationBox {
    pub fn push(&mut self, n: Notification) -> bool {
        if self.dedupe.contains(&n.dedupe_key) {
            return false;
        }
        if self
            .muted_kinds
            .get(&n.recipient)
            .map(|kinds| kinds.contains(&format!("{:?}", n.kind)))
            .unwrap_or(false)
        {
            return false;
        }
        self.dedupe.insert(n.dedupe_key.clone());
        self.items.insert(n.id.clone(), n);
        true
    }
    pub fn unread_for(&self, recipient: &str) -> Vec<&Notification> {
        let mut items: Vec<&Notification> = self
            .items
            .values()
            .filter(|n| n.recipient == recipient && n.read_at.is_none())
            .collect();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(a.id.cmp(&b.id)));
        items
    }
    pub fn mark_read(&mut self, id: &str, recipient: &str, now: u64) -> RResult<()> {
        let n = self
            .items
            .get_mut(id)
            .filter(|n| n.recipient == recipient)
            .ok_or_else(|| ReviewError::Unknown(id.into()))?;
        n.read_at = Some(now);
        Ok(())
    }
    /// Fan-out for a comment: mentions get Mention, the anchor
    /// owner gets notified, author never notifies themselves.
    pub fn notify_comment(
        &mut self,
        comment: &ReviewComment,
        anchor_owner: Option<&str>,
        now: u64,
    ) -> usize {
        let mut sent = 0;
        let mut recipients: Vec<(String, NotificationKind)> = comment
            .mentions
            .iter()
            .map(|m| (m.clone(), NotificationKind::Mention))
            .collect();
        if let Some(owner) = anchor_owner {
            if !recipients.iter().any(|(r, _)| r == owner) {
                recipients.push((owner.into(), NotificationKind::Mention));
            }
        }
        for (recipient, kind) in recipients {
            if recipient == comment.author {
                continue;
            }
            let n = Notification {
                id: format!("{}-{}", comment.id, recipient),
                recipient: recipient.clone(),
                kind,
                subject: format!("comment on {}", comment.anchor.key()),
                body: comment.body.chars().take(200).collect(),
                created_at: now,
                read_at: None,
                dedupe_key: format!("comment:{}:{recipient}", comment.id),
            };
            if self.push(n) {
                sent += 1;
            }
        }
        sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn comment(body: &str) -> ReviewComment {
        ReviewComment::new(
            "c1",
            "tenant-a",
            "proj",
            CommentAnchor::Shot {
                shot_id: "shot-3".into(),
            },
            "alice",
            false,
            body,
            1000,
        )
        .unwrap()
    }
    #[test]
    fn anchors_and_mentions() {
        let c = comment("hey @bob and @carol-2, check @bob again");
        assert_eq!(c.mentions, vec!["bob", "carol-2"]);
        assert_eq!(c.anchor.key(), "shot:shot-3");
        assert!(CommentAnchor::Script {
            script_id: "s".into(),
            line: 0
        }
        .validate()
        .is_err());
        assert!(CommentAnchor::Rig {
            rig_id: "fox".into(),
            bone: Some("tail".into())
        }
        .validate()
        .is_ok());
    }
    #[test]
    fn timecode_frame_accurate() {
        let tc = Timecode::new(90, 30, 1).unwrap();
        assert_eq!(tc.label(), "00:00:03:00");
        assert_eq!(tc.seconds(), 3.0);
        let tc24 = tc.rescale(24, 1).unwrap();
        assert_eq!(tc24.frame, 72);
        let ntsc = Timecode::new(30000, 30000, 1001).unwrap();
        assert!((ntsc.seconds() - 1001.0).abs() < 0.01);
    }
    #[test]
    fn frame_annotation_with_camera() {
        let c = comment("fox paw clips")
            .with_frame_annotation(
                Timecode::new(135, 30, 1).unwrap(),
                CameraMeta {
                    camera_id: "cam-a".into(),
                    position: [0.0, 1.6, 5.0],
                    target: [0.0, 1.0, 0.0],
                    fov_degrees: 50.0,
                },
            )
            .unwrap();
        assert_eq!(c.timecode.unwrap().label(), "00:00:04:15");
        assert!(!c.camera.unwrap().digest().is_empty());
    }
    #[test]
    fn comment_resolve_reopen() {
        let mut c = comment("fix tail");
        c.resolve("bob", false, 1100).unwrap();
        assert!(c.resolve("bob", false, 1200).is_err());
        c.reopen(1300).unwrap();
        assert_eq!(c.state, CommentState::Open);
        assert!(c.resolved_by.is_none());
    }
    #[test]
    fn approval_quorum_and_stale_revision() {
        let mut a = Approval::new(ApprovalTarget::Shot, "shot-3", "rev1", 2).unwrap();
        assert_eq!(
            a.approve("alice", "rev1", 100).unwrap(),
            ApprovalState::Pending
        );
        assert!(a.approve("bob", "rev2", 101).is_err()); // stale revision
        assert_eq!(
            a.approve("bob", "rev1", 102).unwrap(),
            ApprovalState::Approved
        );
        a.new_revision("rev2");
        assert_eq!(a.state, ApprovalState::Pending);
        assert!(a.approvals.is_empty());
        a.request_changes("alice", "tail clips at f135", 103)
            .unwrap();
        assert_eq!(a.state, ApprovalState::ChangesRequested);
    }
    #[test]
    fn delivery_gate_blockers() {
        let mut shot = Approval::new(ApprovalTarget::Shot, "s1", "r", 1).unwrap();
        shot.approve("alice", "r", 1).unwrap();
        let open = comment("still open");
        let blockers = delivery_gate(std::slice::from_ref(&shot), &[open]).unwrap_err();
        assert_eq!(blockers.len(), 1);
        let mut resolved = comment("done");
        resolved.resolve("bob", false, 2).unwrap();
        assert!(delivery_gate(&[shot], &[resolved]).is_ok());
        assert!(delivery_gate(&[], &[]).is_err());
    }
    #[test]
    fn review_package_requires_entries() {
        let entry = |path: &str, kind: &str| PackageEntry {
            path: path.into(),
            kind: kind.into(),
            digest: "d".into(),
            size_bytes: 10,
        };
        let pkg = ReviewPackage::build(
            "pkg1",
            "proj",
            "rev1",
            vec![
                entry("video.mp4", "video"),
                entry("captions.vtt", "captions"),
                entry("notes.md", "notes"),
                entry("manifest.json", "manifest"),
            ],
            1000,
        )
        .unwrap();
        assert_eq!(pkg.total_bytes(), 40);
        assert!(ReviewPackage::build("p", "proj", "r", vec![entry("v.mp4", "video")], 0).is_err());
        assert!(ReviewPackage::build(
            "p",
            "proj",
            "r",
            vec![
                entry("../evil", "video"),
                entry("c.vtt", "captions"),
                entry("n.md", "notes"),
                entry("m.json", "manifest"),
            ],
            0
        )
        .is_err());
    }
    #[test]
    fn share_link_expiry_scope_revoke() {
        let mut link = ShareLink::new(
            "link1",
            "tenant-a",
            "proj",
            "0123456789abcdef-token",
            [ShareScope::View, ShareScope::Comment].into(),
            2000,
            Some("CLIENT REVIEW".into()),
            "alice",
            1000,
        )
        .unwrap();
        assert!(link
            .authorize("0123456789abcdef-token", ShareScope::View, 1500)
            .is_ok());
        assert!(link
            .authorize("0123456789abcdef-token", ShareScope::Download, 1500)
            .is_err());
        assert!(link
            .authorize("wrong-token-wrong-token", ShareScope::View, 1500)
            .is_err());
        assert!(link
            .authorize("0123456789abcdef-token", ShareScope::View, 2000)
            .is_err());
        link.revoke();
        assert!(link
            .authorize("0123456789abcdef-token", ShareScope::View, 1500)
            .is_err());
        assert!(!link.token_hash.contains("0123"));
    }
    #[test]
    fn notifications_dedupe_and_fanout() {
        let mut box_ = NotificationBox::default();
        let c = comment("@bob please check");
        assert_eq!(box_.notify_comment(&c, Some("carol"), 1000), 2);
        assert_eq!(box_.notify_comment(&c, Some("carol"), 1001), 0); // dedupe
        assert_eq!(box_.unread_for("bob").len(), 1);
        box_.mark_read("c1-bob", "bob", 1100).unwrap();
        assert!(box_.unread_for("bob").is_empty());
        assert!(box_.mark_read("c1-carol", "bob", 1100).is_err()); // not recipient
    }
}
