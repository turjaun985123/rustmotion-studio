//! Wave 5 editor bridge commands: review comments, diff,
//! templates, plugins.
//!
//! The Tauri shell exposes these as exactly-named commands
//! (`comments_list`, `comment_add`, `comment_reply`,
//! `comment_resolve`, `review_report`, `project_diff`,
//! `templates_list`, `template_instantiate`, `plugins_list`,
//! `plugin_run`); argument names follow the existing bridge
//! convention (Rust snake_case parameters, camelCase keys from
//! the frontend: `entityUid`, `rangeStart`, `otherPath`,
//! `templateId`, `pluginId`, `timeoutSeconds`, …). View structs
//! serialize camelCase for the frontend.
//!
//! Discovery roots without a workspace concept: templates from
//! `$RUSTMOTION_TEMPLATES_DIR` or `./templates`; plugins from
//! `<project>/plugins` shadowing `$RUSTMOTION_PLUGINS_DIR` or
//! `./plugins`; the plugin registry and audit log live in
//! `<project>/.rustmotion/`.
//!
//! Plugin callbacks here dispatch to this session directly (the
//! bridge has no `rm-session` above it — that would be a cycle).
//! The supported callback subset is the editor's own surface;
//! commands with no bridge equivalent (`render_frames`,
//! `subtitles_export`, `audio_mix`, `job_status`, …) answer a
//! structured `unsupported_in_editor_bridge` error instead of
//! pretending. Capability gating is identical to the session
//! host: it happens in `rm-collab` before any callback runs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rm_collab::comments::{
    review_report_markdown, Anchor, Approval, ApprovalState, Comment, CommentFilter, CommentStore,
};
use rm_collab::diff::{diff_projects, diff_text, ProjectDiff};
use rm_collab::plugins::{
    discover_plugins, run_plugin, CallbackError, PluginDiscovery, PluginRunOutcome,
    DEFAULT_PLUGIN_TIMEOUT,
};
use rm_collab::templates::{
    instantiate_template, list_templates, template_dir, InstantiateOutcome, TemplateInfo,
};
use rm_collab::{append_audit, unix_now, CollabError};
use rm_core::Project;
use serde::Serialize;
use serde_json::{json, Value};

use crate::{subtitles, Edit, EditorError, EditorSession};

impl From<CollabError> for EditorError {
    fn from(error: CollabError) -> EditorError {
        EditorError::Collab(error.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsView {
    pub comments: Vec<Comment>,
    pub approvals: Vec<Approval>,
    pub open: usize,
    pub resolved: usize,
    pub sidecar: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewReportView {
    pub markdown: String,
    pub open: usize,
    pub resolved: usize,
    pub approvals: Vec<Approval>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDiffView {
    pub diff: ProjectDiff,
    pub text: String,
    pub empty: bool,
}

fn templates_root(root: Option<&Path>) -> PathBuf {
    if let Some(root) = root {
        return root.to_path_buf();
    }
    match std::env::var("RUSTMOTION_TEMPLATES_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from("templates"),
    }
}

/// `templates_list` bridge command (no open project needed).
pub fn templates_list(root: Option<&Path>) -> Result<Vec<TemplateInfo>, EditorError> {
    Ok(list_templates(&templates_root(root))?)
}

/// `template_instantiate` bridge command (no open project
/// needed; the frontend opens the result afterwards).
pub fn template_instantiate(
    template_id: &str,
    dest: &Path,
    variables: &BTreeMap<String, String>,
    root: Option<&Path>,
) -> Result<InstantiateOutcome, EditorError> {
    let dir = template_dir(&templates_root(root), template_id)?;
    Ok(instantiate_template(&dir, dest, variables)?)
}

impl EditorSession {
    fn comment_store(&self) -> CommentStore {
        CommentStore::new(self.project_dir.clone())
    }

    fn plugin_roots(&self) -> Vec<PathBuf> {
        let shared = match std::env::var("RUSTMOTION_PLUGINS_DIR") {
            Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => PathBuf::from("plugins"),
        };
        vec![self.project_dir.join("plugins"), shared]
    }

    fn plugin_registry_path(&self) -> PathBuf {
        self.project_dir
            .join(".rustmotion")
            .join("plugin-registry.json")
    }

    fn audit_path(&self) -> PathBuf {
        self.project_dir.join(".rustmotion").join("audit.jsonl")
    }

    /// `comments_list` bridge command.
    pub fn comments_list(
        &self,
        status: Option<String>,
        author: Option<String>,
    ) -> Result<CommentsView, EditorError> {
        let store = self.comment_store();
        let comments = store.list(&CommentFilter {
            status,
            author,
            assignee: None,
        })?;
        let review = store.load()?;
        Ok(CommentsView {
            comments,
            approvals: review.approvals,
            open: review.comments.iter().filter(|c| c.is_open()).count(),
            resolved: review.comments.iter().filter(|c| !c.is_open()).count(),
            sidecar: store.path().display().to_string(),
        })
    }

    /// `comment_add` bridge command.
    #[allow(clippy::too_many_arguments)]
    pub fn comment_add(
        &self,
        author: String,
        body: String,
        frame: Option<u64>,
        entity_uid: Option<String>,
        range_start: Option<u64>,
        range_end: Option<u64>,
        assignee: Option<String>,
    ) -> Result<Comment, EditorError> {
        Ok(self.comment_store().add(
            &author,
            &body,
            Anchor {
                frame,
                entity_uid,
                range_start,
                range_end,
            },
            assignee,
            unix_now(),
        )?)
    }

    /// `comment_reply` bridge command.
    pub fn comment_reply(
        &self,
        id: String,
        author: String,
        body: String,
    ) -> Result<Comment, EditorError> {
        Ok(self
            .comment_store()
            .reply(&id, &author, &body, unix_now())?)
    }

    /// `comment_resolve` bridge command.
    pub fn comment_resolve(&self, id: String, author: String) -> Result<Comment, EditorError> {
        Ok(self.comment_store().resolve(&id, &author, unix_now())?)
    }

    /// `comment_reopen` bridge command.
    pub fn comment_reopen(&self, id: String) -> Result<Comment, EditorError> {
        Ok(self.comment_store().reopen(&id)?)
    }

    /// `review_report` bridge command.
    pub fn review_report(&self) -> Result<ReviewReportView, EditorError> {
        let review = self.comment_store().load()?;
        Ok(ReviewReportView {
            markdown: review_report_markdown(&self.project.name, self.project.fps, &review),
            open: review.comments.iter().filter(|c| c.is_open()).count(),
            resolved: review.comments.iter().filter(|c| !c.is_open()).count(),
            approvals: review.approvals,
        })
    }

    /// `project_diff` bridge command: open project (in-memory,
    /// including unsaved edits) versus another project on disk.
    pub fn project_diff(&self, other_path: &Path) -> Result<ProjectDiffView, EditorError> {
        let (other, _) = Project::load(other_path)?;
        let diff = diff_projects(&self.project, &other);
        Ok(ProjectDiffView {
            text: diff_text(&diff),
            empty: diff.is_empty(),
            diff,
        })
    }

    /// `plugins_list` bridge command.
    pub fn plugins_list(&self) -> Result<PluginDiscovery, EditorError> {
        Ok(discover_plugins(
            &self.plugin_roots(),
            &self.plugin_registry_path(),
        )?)
    }

    /// `plugin_run` bridge command. Callbacks dispatch to this
    /// editor session; see the module docs for the supported
    /// subset. Denied calls and the run itself are audit-logged
    /// to `<project>/.rustmotion/audit.jsonl`.
    pub fn plugin_run(
        &mut self,
        plugin_id: &str,
        args: Value,
        timeout_seconds: Option<u64>,
    ) -> Result<PluginRunOutcome, EditorError> {
        let discovery = self.plugins_list()?;
        let plugin = discovery
            .plugins
            .into_iter()
            .find(|p| p.manifest.id == plugin_id)
            .ok_or_else(|| {
                EditorError::Collab(format!(
                    "no plugin '{plugin_id}' discovered under the project or plugins directory"
                ))
            })?;
        let project_dir = self.project_dir.clone();
        let audit_path = self.audit_path();
        let timeout = timeout_seconds
            .map(Duration::from_secs)
            .unwrap_or(DEFAULT_PLUGIN_TIMEOUT);
        let mut callback =
            |command: &str, command_args: &Value| self.plugin_callback(command, command_args);
        let outcome = run_plugin(
            &plugin,
            &project_dir,
            &args,
            timeout,
            Some((&audit_path, "editor")),
            &mut callback,
        );
        append_audit(
            &audit_path,
            "editor",
            &format!("plugin_run:{plugin_id}"),
            &args,
            match &outcome {
                Ok(_) => "ok",
                Err(e) => match e.code() {
                    "capability_denied" => "error:capability_denied",
                    "timeout" => "error:timeout",
                    _ => "error:plugin_error",
                },
            },
        );
        Ok(outcome?)
    }

    fn plugin_callback(&mut self, command: &str, args: &Value) -> Result<Value, CallbackError> {
        let arg = |key: &str| args.get(key).and_then(Value::as_str);
        let required = |key: &str| -> Result<&str, CallbackError> {
            arg(key).ok_or_else(|| {
                CallbackError::new(
                    "invalid_argument",
                    format!("missing string argument '{key}'"),
                )
            })
        };
        let editor_error = |e: EditorError| CallbackError::new("editor_error", e.to_string());
        let to_value = |value: Value| Ok(value);
        match command {
            "project_state" => to_value(json!({
                "project_name": self.project.name,
                "format_version": self.project.format_version,
                "project_dir": self.project_dir.display().to_string(),
                "width": self.project.width,
                "height": self.project.height,
                "fps": self.project.fps,
                "duration_frames": self.project.duration_frames,
                "dirty": self.dirty,
                "scenes": self.project.scenes.len(),
            })),
            "project_validate" => {
                let report = self.validate();
                serde_json::to_value(report)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "scene_summary" | "timeline_summary" => to_value(json!({
                "project_name": self.project.name,
                "duration_frames": self.project.duration_frames,
                "fps": self.project.fps,
                "scenes": self.project.scenes.iter().map(|s| json!({
                    "id": s.id, "name": s.name, "duration_frames": s.duration_frames,
                    "objects": s.objects.len(), "characters": s.characters.len(),
                    "dialogue_lines": s.dialogue.len(), "layers": s.layers.len(),
                })).collect::<Vec<_>>(),
                "objects": self.project.objects.len(),
                "characters": self.project.characters.len(),
                "dialogue_lines": self.project.dialogue.len(),
                "layers": self.project.layers.len(),
            })),
            "asset_list" => serde_json::to_value(self.list_assets())
                .map_err(|e| CallbackError::new("serialize_failed", e.to_string())),
            "subtitles_list" => {
                let fps = self.project.fps.max(1);
                let cues: Vec<Value> = subtitles::cues_from_project(&self.project)
                    .iter()
                    .map(|cue| {
                        json!({
                            "start_seconds": cue.start_seconds,
                            "end_seconds": cue.end_seconds,
                            "start_frame": (cue.start_seconds * f64::from(fps)).round() as u64,
                            "end_frame": (cue.end_seconds * f64::from(fps)).round() as u64,
                            "text": cue.text,
                            "language": cue.language,
                        })
                    })
                    .collect();
                to_value(json!({"fps": fps, "cues": cues}))
            }
            "comments_list" => {
                let view = self
                    .comments_list(
                        arg("status").map(str::to_string),
                        arg("author").map(str::to_string),
                    )
                    .map_err(editor_error)?;
                serde_json::to_value(view)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "comment_add" => {
                let comment = self
                    .comment_add(
                        required("author")?.to_string(),
                        required("body")?.to_string(),
                        args.get("frame").and_then(Value::as_u64),
                        arg("entity_uid").map(str::to_string),
                        args.get("range_start").and_then(Value::as_u64),
                        args.get("range_end").and_then(Value::as_u64),
                        arg("assignee").map(str::to_string),
                    )
                    .map_err(editor_error)?;
                serde_json::to_value(comment)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "comment_reply" => {
                let comment = self
                    .comment_reply(
                        required("id")?.to_string(),
                        required("author")?.to_string(),
                        required("body")?.to_string(),
                    )
                    .map_err(editor_error)?;
                serde_json::to_value(comment)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "comment_resolve" => {
                let comment = self
                    .comment_resolve(required("id")?.to_string(), required("author")?.to_string())
                    .map_err(editor_error)?;
                serde_json::to_value(comment)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "comment_reopen" => {
                let comment = self
                    .comment_store()
                    .reopen(required("id")?)
                    .map_err(|e| CallbackError::new(e.code(), e.to_string()))?;
                serde_json::to_value(comment)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "comment_assign" => {
                let assignee = match args.get("assignee") {
                    Some(Value::String(name)) => Some(name.clone()),
                    _ => None,
                };
                let comment = self
                    .comment_store()
                    .assign(required("id")?, assignee)
                    .map_err(|e| CallbackError::new(e.code(), e.to_string()))?;
                serde_json::to_value(comment)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "review_report" => {
                let view = self.review_report().map_err(editor_error)?;
                serde_json::to_value(view)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "approvals_list" => {
                let approvals = self
                    .comment_store()
                    .approvals()
                    .map_err(|e| CallbackError::new(e.code(), e.to_string()))?;
                to_value(json!({"approvals": approvals}))
            }
            "approval_set" => {
                let state = ApprovalState::parse(required("state")?)
                    .map_err(|e| CallbackError::new(e.code(), e.to_string()))?;
                let approval = self
                    .comment_store()
                    .set_approval(
                        arg("scope").unwrap_or("project"),
                        state,
                        required("author")?,
                        arg("note").map(str::to_string),
                        unix_now(),
                    )
                    .map_err(|e| CallbackError::new(e.code(), e.to_string()))?;
                serde_json::to_value(approval)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "project_diff" => {
                let view = self
                    .project_diff(Path::new(required("other_path")?))
                    .map_err(editor_error)?;
                serde_json::to_value(view)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "templates_list" => {
                let templates =
                    templates_list(arg("root").map(|r| Path::new(r))).map_err(editor_error)?;
                to_value(json!({"templates": templates}))
            }
            "plugins_list" => {
                let discovery = self.plugins_list().map_err(editor_error)?;
                serde_json::to_value(discovery)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "edit_apply" => {
                let raw = args.get("edit").cloned().ok_or_else(|| {
                    CallbackError::new("invalid_argument", "missing object argument 'edit'")
                })?;
                let edit: Edit = serde_json::from_value(raw).map_err(|e| {
                    CallbackError::new("invalid_argument", format!("invalid edit: {e}"))
                })?;
                self.apply(&edit).map_err(editor_error)?;
                to_value(json!({"dirty": self.dirty}))
            }
            "edit_apply_batch" => {
                let raw = args.get("edits").cloned().ok_or_else(|| {
                    CallbackError::new("invalid_argument", "missing array argument 'edits'")
                })?;
                let edits: Vec<Edit> = serde_json::from_value(raw).map_err(|e| {
                    CallbackError::new("invalid_argument", format!("invalid edit batch: {e}"))
                })?;
                self.apply_batch(&edits).map_err(editor_error)?;
                to_value(json!({"dirty": self.dirty}))
            }
            "undo" => {
                self.undo().map_err(editor_error)?;
                to_value(json!({"dirty": self.dirty}))
            }
            "redo" => {
                self.redo().map_err(editor_error)?;
                to_value(json!({"dirty": self.dirty}))
            }
            "project_save" => {
                self.save().map_err(editor_error)?;
                to_value(json!({"dirty": self.dirty}))
            }
            "template_instantiate" => {
                let mut variables: BTreeMap<String, String> = BTreeMap::new();
                if let Some(object) = args.get("variables").and_then(Value::as_object) {
                    for (name, value) in object {
                        if let Some(text) = value.as_str() {
                            variables.insert(name.clone(), text.to_string());
                        }
                    }
                }
                let outcome = template_instantiate(
                    required("template_id")?,
                    Path::new(required("dest")?),
                    &variables,
                    arg("root").map(|r| Path::new(r)),
                )
                .map_err(editor_error)?;
                serde_json::to_value(outcome)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            "preview_frame" => {
                let frame = args.get("frame").and_then(Value::as_u64).unwrap_or(0);
                let force = args
                    .get("force_fallback_adapter")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let preview = self.preview_frame(frame, force).map_err(editor_error)?;
                to_value(json!({
                    "frame": preview.frame,
                    "width": preview.width,
                    "height": preview.height,
                    "mime_type": "image/png",
                    "png_base64": preview.png_base64,
                }))
            }
            "export_mp4" => {
                let output = required("output")?.to_string();
                let quality = arg("quality").unwrap_or("standard").to_string();
                let force = args
                    .get("force_fallback_adapter")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let mut progress = |_p: crate::ExportProgress| {};
                let outcome = self
                    .export_mp4(Path::new(&output), &quality, force, &mut progress)
                    .map_err(editor_error)?;
                serde_json::to_value(outcome)
                    .map_err(|e| CallbackError::new("serialize_failed", e.to_string()))
            }
            other => Err(CallbackError::new(
                "unsupported_in_editor_bridge",
                format!(
                    "command '{other}' has no editor-bridge equivalent; \
                     run this plugin through the session/MCP host instead"
                ),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn bridge_comments_diff_templates() {
        // Copy spinning-cube to a temp dir so the sidecar never
        // lands in the repo examples.
        let root = std::env::temp_dir().join(format!(
            "rm-bridge-wave5-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        std::fs::copy(
            repo_root().join("projects/examples/spinning-cube/project.ron"),
            root.join("project.ron"),
        )
        .expect("copy project");
        let session = EditorSession::open(&root).expect("open");
        let comment = session
            .comment_add(
                "reviewer-a".into(),
                "cube spins too fast @reviewer-b".into(),
                Some(30),
                None,
                None,
                None,
                None,
            )
            .expect("comment add");
        session
            .comment_reply(comment.id.clone(), "reviewer-b".into(), "agreed".into())
            .expect("reply");
        let resolved = session
            .comment_resolve(comment.id.clone(), "reviewer-b".into())
            .expect("resolve");
        assert!(resolved.resolved.is_some());
        let view = session.comments_list(None, None).expect("list");
        assert_eq!(view.resolved, 1);
        assert_eq!(view.open, 0);
        let report = session.review_report().expect("report");
        assert!(
            report.markdown.contains("reviewer-a"),
            "{}",
            report.markdown
        );
        assert!(
            report.markdown.contains("00:00:01:00"),
            "{}",
            report.markdown
        );

        let diff = session
            .project_diff(&repo_root().join("projects/examples/fox-dialogue"))
            .expect("diff");
        assert!(!diff.empty);
        assert!(diff.text.contains("diff"), "{}", diff.text);

        let templates = templates_list(Some(&repo_root().join("templates"))).expect("templates");
        assert_eq!(templates.len(), 3);
        let dest = root.join("from-template");
        let outcome = template_instantiate(
            "explainer-short",
            &dest,
            &BTreeMap::new(),
            Some(&repo_root().join("templates")),
        )
        .expect("instantiate");
        assert_eq!(outcome.template_id, "explainer-short");
        assert!(dest.join("project.ron").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
