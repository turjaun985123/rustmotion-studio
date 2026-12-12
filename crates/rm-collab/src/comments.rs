//! Review comments and approvals: a `comments.json` sidecar in
//! the project directory.
//!
//! The sidecar is deliberately *not* part of `project.ron`:
//! review state changes on a different cadence than the film,
//! reviewers should not need to touch the project file (or fight
//! its merge conflicts) to leave a note, and deleting the
//! sidecar loses discussion, never the project. The file is
//! pretty-printed JSON with a schema version so it diffs cleanly
//! in git and future fields can be added additively.
//!
//! Concurrency honesty: writes are atomic (temp + rename), but
//! there is no locking or merge — two writers racing on the same
//! sidecar last-writer-wins. The intended workflow is one writer
//! per checkout, merged through git like any other text file.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{invalid, read_json, unix_now, write_json_pretty, CollabError, CollabResult};

/// Sidecar file name inside a project directory.
pub const COMMENTS_FILE_NAME: &str = "comments.json";

/// Current sidecar schema version. Newer files are rejected with
/// an upgrade error rather than silently mangled.
pub const COMMENTS_SCHEMA_VERSION: u32 = 1;

/// Where a comment attaches. Every field is optional and they
/// combine: a frame, an entity UID, and/or a frame range. An
/// empty anchor is a project-level comment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<u64>,
    /// Stable entity UID (see `rm-core` `stable_uid`); survives
    /// renames/reorders once the project has been saved as v4.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_uid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_start: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_end: Option<u64>,
}

impl Anchor {
    fn validate(&self) -> CollabResult<()> {
        if let (Some(start), Some(end)) = (self.range_start, self.range_end) {
            if end < start {
                return Err(invalid(format!(
                    "anchor range {start}..{end} ends before it starts"
                )));
            }
        }
        if let Some(uid) = &self.entity_uid {
            if uid.trim().is_empty() {
                return Err(invalid("anchor entity_uid must not be empty"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
    pub by: String,
    /// Unix seconds.
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub author: String,
    /// Unix seconds.
    pub at: u64,
    pub body: String,
    /// `@name` mentions parsed from `body` at write time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    /// Stable id (`rm-comment-<hex>`), assigned at creation and
    /// never reused within the sidecar.
    pub id: String,
    pub author: String,
    /// Unix seconds.
    pub created_at: u64,
    pub body: String,
    #[serde(default)]
    pub anchor: Anchor,
    /// `None` = open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replies: Vec<Reply>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// `@name` mentions parsed from `body` at write time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<String>,
}

impl Comment {
    pub fn is_open(&self) -> bool {
        self.resolved.is_none()
    }
}

/// Approval state for a scene or the whole project
/// (RM-0905/0906-ish).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalState {
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "changes_requested")]
    ChangesRequested,
}

impl ApprovalState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ApprovalState::Approved => "approved",
            ApprovalState::ChangesRequested => "changes_requested",
        }
    }

    pub fn parse(text: &str) -> CollabResult<ApprovalState> {
        match text {
            "approved" | "approve" => Ok(ApprovalState::Approved),
            "changes_requested" | "request-changes" | "request_changes" => {
                Ok(ApprovalState::ChangesRequested)
            }
            other => Err(invalid(format!(
                "unknown approval state '{other}' (approved|changes_requested)"
            ))),
        }
    }
}

/// One reviewer's verdict on one scope. The latest verdict per
/// (scope, author) wins; different reviewers' verdicts coexist so
/// a two-reviewer sign-off is representable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    /// `"project"` or a scene id/UID.
    pub scope: String,
    pub state: ApprovalState,
    pub author: String,
    /// Unix seconds.
    pub at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The whole sidecar document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewFile {
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub approvals: Vec<Approval>,
}

impl Default for ReviewFile {
    fn default() -> Self {
        ReviewFile {
            schema_version: COMMENTS_SCHEMA_VERSION,
            comments: Vec::new(),
            approvals: Vec::new(),
        }
    }
}

/// Filter for [`CommentStore::list`]. `status` is `"open"` or
/// `"resolved"`.
#[derive(Debug, Clone, Default)]
pub struct CommentFilter {
    pub status: Option<String>,
    pub author: Option<String>,
    pub assignee: Option<String>,
}

/// Parse `@name` mentions from a body. A mention is a
/// whitespace-delimited token starting with `@` followed by
/// `[A-Za-z0-9_.-]+`; trailing punctuation is trimmed and
/// duplicates are removed, preserving first-seen order. An
/// email-like `a@b` token is not a mention (it does not start
/// with `@`).
pub fn parse_mentions(body: &str) -> Vec<String> {
    let mut mentions: Vec<String> = Vec::new();
    for token in body.split_whitespace() {
        let Some(rest) = token.strip_prefix('@') else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
            .collect();
        let name = name.trim_end_matches(['.', '-']).to_string();
        if !name.is_empty() && !mentions.contains(&name) {
            mentions.push(name);
        }
    }
    mentions
}

fn require_text(field: &str, value: &str) -> CollabResult<()> {
    if value.trim().is_empty() {
        Err(invalid(format!("{field} must not be empty")))
    } else {
        Ok(())
    }
}

/// Read/write access to one project's `comments.json`.
#[derive(Debug, Clone)]
pub struct CommentStore {
    project_dir: PathBuf,
}

impl CommentStore {
    pub fn new(project_dir: impl Into<PathBuf>) -> CommentStore {
        CommentStore {
            project_dir: project_dir.into(),
        }
    }

    pub fn project_dir(&self) -> &Path {
        &self.project_dir
    }

    pub fn path(&self) -> PathBuf {
        self.project_dir.join(COMMENTS_FILE_NAME)
    }

    /// Load the sidecar; a missing file is an empty review, not
    /// an error. A newer schema version is rejected.
    pub fn load(&self) -> CollabResult<ReviewFile> {
        let path = self.path();
        if !path.is_file() {
            return Ok(ReviewFile::default());
        }
        let review: ReviewFile = read_json(&path)?;
        if review.schema_version > COMMENTS_SCHEMA_VERSION {
            return Err(invalid(format!(
                "{} has schema_version {} but this build reads up to {}; \
                 upgrade RustMotion to read newer review files",
                path.display(),
                review.schema_version,
                COMMENTS_SCHEMA_VERSION
            )));
        }
        Ok(review)
    }

    pub fn save(&self, review: &ReviewFile) -> CollabResult<()> {
        write_json_pretty(&self.path(), review)
    }

    fn mutate<T>(&self, f: impl FnOnce(&mut ReviewFile) -> CollabResult<T>) -> CollabResult<T> {
        let mut review = self.load()?;
        let value = f(&mut review)?;
        self.save(&review)?;
        Ok(value)
    }

    fn find_mut<'a>(review: &'a mut ReviewFile, id: &str) -> CollabResult<&'a mut Comment> {
        review
            .comments
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| CollabError::NotFound(format!("no comment with id '{id}'")))
    }

    /// Add a comment. `now` is unix seconds (injected so tests
    /// and CI are deterministic; surfaces pass [`unix_now`]).
    pub fn add(
        &self,
        author: &str,
        body: &str,
        anchor: Anchor,
        assignee: Option<String>,
        now: u64,
    ) -> CollabResult<Comment> {
        require_text("author", author)?;
        require_text("body", body)?;
        anchor.validate()?;
        self.mutate(|review| {
            // Deterministic id from content + position; the
            // counter loop guarantees uniqueness even for two
            // identical comments in the same second.
            let mut counter = review.comments.len();
            let id = loop {
                let seed = format!("{author}\0{now}\0{body}\0{counter}");
                let candidate = rm_core::stable_uid("comment", &seed);
                if review.comments.iter().all(|c| c.id != candidate) {
                    break candidate;
                }
                counter += 1;
            };
            let comment = Comment {
                id,
                author: author.to_string(),
                created_at: now,
                body: body.to_string(),
                anchor,
                resolved: None,
                replies: Vec::new(),
                assignee,
                mentions: parse_mentions(body),
            };
            review.comments.push(comment.clone());
            Ok(comment)
        })
    }

    pub fn list(&self, filter: &CommentFilter) -> CollabResult<Vec<Comment>> {
        if let Some(status) = &filter.status {
            if status != "open" && status != "resolved" {
                return Err(invalid(format!(
                    "unknown comment status filter '{status}' (open|resolved)"
                )));
            }
        }
        let review = self.load()?;
        Ok(review
            .comments
            .into_iter()
            .filter(|c| match filter.status.as_deref() {
                Some("open") => c.is_open(),
                Some("resolved") => !c.is_open(),
                _ => true,
            })
            .filter(|c| filter.author.as_ref().is_none_or(|a| &c.author == a))
            .filter(|c| {
                filter
                    .assignee
                    .as_ref()
                    .is_none_or(|a| c.assignee.as_ref() == Some(a))
            })
            .collect())
    }

    pub fn reply(&self, id: &str, author: &str, body: &str, now: u64) -> CollabResult<Comment> {
        require_text("author", author)?;
        require_text("body", body)?;
        self.mutate(|review| {
            let comment = Self::find_mut(review, id)?;
            comment.replies.push(Reply {
                author: author.to_string(),
                at: now,
                body: body.to_string(),
                mentions: parse_mentions(body),
            });
            Ok(comment.clone())
        })
    }

    /// Resolve a comment. Idempotent: resolving an already
    /// resolved comment returns it unchanged (the first
    /// resolver keeps credit).
    pub fn resolve(&self, id: &str, by: &str, now: u64) -> CollabResult<Comment> {
        require_text("author", by)?;
        self.mutate(|review| {
            let comment = Self::find_mut(review, id)?;
            if comment.resolved.is_none() {
                comment.resolved = Some(Resolution {
                    by: by.to_string(),
                    at: now,
                });
            }
            Ok(comment.clone())
        })
    }

    /// Reopen a comment. Idempotent for already-open comments.
    pub fn reopen(&self, id: &str) -> CollabResult<Comment> {
        self.mutate(|review| {
            let comment = Self::find_mut(review, id)?;
            comment.resolved = None;
            Ok(comment.clone())
        })
    }

    /// Assign (or with `None`, unassign) a comment.
    pub fn assign(&self, id: &str, assignee: Option<String>) -> CollabResult<Comment> {
        if let Some(name) = &assignee {
            require_text("assignee", name)?;
        }
        self.mutate(|review| {
            let comment = Self::find_mut(review, id)?;
            comment.assignee = assignee;
            Ok(comment.clone())
        })
    }

    /// Record a reviewer's verdict on a scope (`"project"` or a
    /// scene id/UID), replacing that reviewer's previous verdict
    /// on the same scope.
    pub fn set_approval(
        &self,
        scope: &str,
        state: ApprovalState,
        author: &str,
        note: Option<String>,
        now: u64,
    ) -> CollabResult<Approval> {
        require_text("scope", scope)?;
        require_text("author", author)?;
        self.mutate(|review| {
            let approval = Approval {
                scope: scope.to_string(),
                state,
                author: author.to_string(),
                at: now,
                note,
            };
            review
                .approvals
                .retain(|a| !(a.scope == approval.scope && a.author == approval.author));
            review.approvals.push(approval.clone());
            Ok(approval)
        })
    }

    pub fn approvals(&self) -> CollabResult<Vec<Approval>> {
        Ok(self.load()?.approvals)
    }

    /// Convenience for surfaces: add with the current time.
    pub fn add_now(
        &self,
        author: &str,
        body: &str,
        anchor: Anchor,
        assignee: Option<String>,
    ) -> CollabResult<Comment> {
        self.add(author, body, anchor, assignee, unix_now())
    }
}

/// `HH:MM:SS:FF` timecode for a frame at `fps`.
pub fn frame_timecode(frame: u64, fps: u32) -> String {
    let fps = u64::from(fps.max(1));
    let total_seconds = frame / fps;
    format!(
        "{:02}:{:02}:{:02}:{:02}",
        total_seconds / 3600,
        (total_seconds / 60) % 60,
        total_seconds % 60,
        frame % fps
    )
}

fn anchor_label(anchor: &Anchor, fps: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let (Some(start), Some(end)) = (anchor.range_start, anchor.range_end) {
        parts.push(format!(
            "frames {start}–{end} ({}–{})",
            frame_timecode(start, fps),
            frame_timecode(end, fps)
        ));
    } else if let Some(frame) = anchor.frame {
        parts.push(format!("frame {frame} ({})", frame_timecode(frame, fps)));
    } else if let Some(start) = anchor.range_start {
        parts.push(format!(
            "from frame {start} ({})",
            frame_timecode(start, fps)
        ));
    }
    if let Some(uid) = &anchor.entity_uid {
        parts.push(format!("entity `{uid}`"));
    }
    if parts.is_empty() {
        "project".to_string()
    } else {
        parts.join(", ")
    }
}

fn comment_markdown(out: &mut String, comment: &Comment, fps: u32) {
    out.push_str(&format!(
        "- **{}** ({}) — {}\n",
        comment.author,
        anchor_label(&comment.anchor, fps),
        comment.body
    ));
    let mut meta: Vec<String> = vec![format!("id `{}`", comment.id)];
    if let Some(assignee) = &comment.assignee {
        meta.push(format!("assigned to {assignee}"));
    }
    if !comment.mentions.is_empty() {
        meta.push(format!(
            "mentions {}",
            comment
                .mentions
                .iter()
                .map(|m| format!("@{m}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if let Some(resolution) = &comment.resolved {
        let by = &resolution.by;
        meta.push(format!("resolved by {by}"));
    }
    out.push_str(&format!("  - {}\n", meta.join(" · ")));
    for reply in &comment.replies {
        out.push_str(&format!("  - **{}**: {}\n", reply.author, reply.body));
    }
}

/// Human review report: approvals first, then open comments,
/// then resolved, with frame timecodes. Deterministic for a
/// given sidecar (no wall-clock in the output).
pub fn review_report_markdown(project_name: &str, fps: u32, review: &ReviewFile) -> String {
    let open: Vec<&Comment> = review.comments.iter().filter(|c| c.is_open()).collect();
    let resolved: Vec<&Comment> = review.comments.iter().filter(|c| !c.is_open()).collect();
    let mut out = format!("# Review report: {project_name}\n\n");
    out.push_str(&format!(
        "{} open, {} resolved, {} approval verdict(s).\n\n",
        open.len(),
        resolved.len(),
        review.approvals.len()
    ));
    out.push_str("## Approvals\n\n");
    if review.approvals.is_empty() {
        out.push_str("No approval verdicts recorded.\n\n");
    } else {
        for approval in &review.approvals {
            out.push_str(&format!(
                "- `{}`: **{}** by {}",
                approval.scope,
                approval.state.as_str(),
                approval.author
            ));
            if let Some(note) = &approval.note {
                out.push_str(&format!(" — {note}"));
            }
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(&format!("## Open comments ({})\n\n", open.len()));
    if open.is_empty() {
        out.push_str("None.\n\n");
    } else {
        for comment in &open {
            comment_markdown(&mut out, comment, fps);
        }
        out.push('\n');
    }
    out.push_str(&format!("## Resolved comments ({})\n\n", resolved.len()));
    if resolved.is_empty() {
        out.push_str("None.\n");
    } else {
        for comment in &resolved {
            comment_markdown(&mut out, comment, fps);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rm-collab-comments-{tag}-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn mentions_parse_and_dedup() {
        assert_eq!(
            parse_mentions("hi @reviewer-b, ping @reviewer-a and @reviewer-b again"),
            ["reviewer-b", "reviewer-a"]
        );
        assert!(parse_mentions("mail me at a@b.example").is_empty());
        assert!(parse_mentions("no mentions").is_empty());
    }

    #[test]
    fn two_author_lifecycle_and_report() {
        let dir = temp_dir("lifecycle");
        let store = CommentStore::new(&dir);
        let comment = store
            .add(
                "reviewer-a",
                "Fox clip pops at the cut, @reviewer-b please check",
                Anchor {
                    frame: Some(150),
                    entity_uid: Some("rm-character-abc".into()),
                    range_start: Some(140),
                    range_end: Some(160),
                },
                Some("reviewer-b".into()),
                1_700_000_000,
            )
            .expect("add");
        assert!(comment.id.starts_with("rm-comment-"));
        assert_eq!(comment.mentions, ["reviewer-b"]);
        assert!(comment.is_open());

        // Sidecar is pretty JSON on disk with a schema version.
        let text = std::fs::read_to_string(dir.join(COMMENTS_FILE_NAME)).expect("sidecar");
        assert!(text.contains("\"schema_version\": 1"), "{text}");
        assert!(text.contains("\"reviewer-a\""), "{text}");

        let replied = store
            .reply(
                &comment.id,
                "reviewer-b",
                "Confirmed, fixing the blend",
                1_700_000_100,
            )
            .expect("reply");
        assert_eq!(replied.replies.len(), 1);
        assert_eq!(replied.replies[0].author, "reviewer-b");

        let resolved = store
            .resolve(&comment.id, "reviewer-b", 1_700_000_200)
            .expect("resolve");
        assert!(!resolved.is_open());
        // Idempotent resolve keeps the first resolver.
        let again = store
            .resolve(&comment.id, "reviewer-a", 1_700_000_300)
            .expect("resolve again");
        assert_eq!(again.resolved.expect("resolved").by, "reviewer-b");

        assert_eq!(
            store
                .list(&CommentFilter {
                    status: Some("open".into()),
                    ..Default::default()
                })
                .expect("open list")
                .len(),
            0
        );
        assert_eq!(
            store
                .list(&CommentFilter {
                    author: Some("reviewer-a".into()),
                    ..Default::default()
                })
                .expect("author list")
                .len(),
            1
        );

        let reopened = store.reopen(&comment.id).expect("reopen");
        assert!(reopened.is_open());
        store
            .resolve(&comment.id, "reviewer-b", 1_700_000_400)
            .expect("resolve 2");

        // Approvals: two reviewers coexist, same reviewer replaces.
        store
            .set_approval(
                "project",
                ApprovalState::ChangesRequested,
                "reviewer-a",
                None,
                10,
            )
            .expect("approval a");
        store
            .set_approval("project", ApprovalState::Approved, "reviewer-b", None, 11)
            .expect("approval b");
        store
            .set_approval(
                "project",
                ApprovalState::Approved,
                "reviewer-a",
                Some("fixed".into()),
                12,
            )
            .expect("approval a2");
        let approvals = store.approvals().expect("approvals");
        assert_eq!(approvals.len(), 2);
        assert!(approvals.iter().all(|a| a.state == ApprovalState::Approved));

        let report = review_report_markdown("fox-dialogue", 30, &store.load().expect("load"));
        assert!(report.contains("reviewer-a"), "{report}");
        assert!(report.contains("reviewer-b"), "{report}");
        assert!(report.contains("Resolved comments (1)"), "{report}");
        assert!(report.contains("00:00:04:20"), "{report}"); // frame 140 @30fps
        assert!(report.contains("approved"), "{report}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validation_and_not_found() {
        let dir = temp_dir("validation");
        let store = CommentStore::new(&dir);
        assert!(store.add("", "body", Anchor::default(), None, 0).is_err());
        assert!(store.add("a", " ", Anchor::default(), None, 0).is_err());
        assert!(store
            .add(
                "a",
                "body",
                Anchor {
                    range_start: Some(10),
                    range_end: Some(5),
                    ..Default::default()
                },
                None,
                0
            )
            .is_err());
        let err = store
            .reply("rm-comment-nope", "a", "hi", 0)
            .expect_err("missing");
        assert_eq!(err.code(), "not_found");
        // Newer schema is rejected, not mangled.
        std::fs::write(
            dir.join(COMMENTS_FILE_NAME),
            "{\"schema_version\": 99, \"comments\": []}",
        )
        .expect("write future sidecar");
        assert!(store.load().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
