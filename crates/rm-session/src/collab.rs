//! Wave 5 session commands: review comments/approvals, entity
//! diff, templates, capability-gated plugins, subtitle listing.
//!
//! These dispatch through the same `SessionManager::dispatch`
//! contract as every Wave 1 command (capability scopes, audit
//! log, structured errors), so MCP tools and plugin callbacks
//! share one implementation. Comments operate on the open
//! project's `comments.json` sidecar; templates and plugins are
//! discovered under the workspace root (`templates/`,
//! `plugins/`, plus `<project>/plugins/` shadowing repo
//! plugins); the plugin registry lives at
//! `<root>/.rustmotion/plugin-registry.json`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use rm_collab::comments::{
    review_report_markdown, Anchor, ApprovalState, CommentFilter, CommentStore,
};
use rm_collab::diff::{diff_projects, diff_text};
use rm_collab::plugins::{
    discover_plugins, run_plugin, set_plugin_enabled, CallbackError, DEFAULT_PLUGIN_TIMEOUT,
};
use rm_collab::templates::{instantiate_template, list_templates, template_dir, validate_template};
use rm_collab::CollabError;
use rm_core::Project;
use serde_json::{json, Value};

use crate::{
    arg_str, arg_str_opt, arg_u64_opt, invalid, subtitles, unix_now, SessionManager, SessionResult,
    StructuredError,
};

fn collab_error(error: CollabError) -> StructuredError {
    StructuredError::new(error.code(), error.to_string())
}

fn to_json<T: serde::Serialize>(value: T) -> SessionResult<Value> {
    serde_json::to_value(value).map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
}

impl SessionManager {
    fn open_project_dir(&mut self, session_id: &str) -> SessionResult<PathBuf> {
        let session = self.session_mut(session_id);
        Ok(session.editor()?.project_dir().to_path_buf())
    }

    fn comment_store(&mut self, session_id: &str) -> SessionResult<CommentStore> {
        Ok(CommentStore::new(self.open_project_dir(session_id)?))
    }

    pub(crate) fn cmd_comments_list(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let store = self.comment_store(session_id)?;
        let filter = CommentFilter {
            status: arg_str_opt(args, "status").map(str::to_string),
            author: arg_str_opt(args, "author").map(str::to_string),
            assignee: arg_str_opt(args, "assignee").map(str::to_string),
        };
        let comments = store.list(&filter).map_err(collab_error)?;
        let review = store.load().map_err(collab_error)?;
        Ok(json!({
            "comments": comments,
            "approvals": review.approvals,
            "open": review.comments.iter().filter(|c| c.is_open()).count(),
            "resolved": review.comments.iter().filter(|c| !c.is_open()).count(),
            "sidecar": store.path().display().to_string(),
        }))
    }

    pub(crate) fn cmd_comment_add(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        let anchor = Anchor {
            frame: arg_u64_opt(args, "frame"),
            entity_uid: arg_str_opt(args, "entity_uid").map(str::to_string),
            range_start: arg_u64_opt(args, "range_start"),
            range_end: arg_u64_opt(args, "range_end"),
        };
        let comment = store
            .add(
                arg_str(args, "author")?,
                arg_str(args, "body")?,
                anchor,
                arg_str_opt(args, "assignee").map(str::to_string),
                unix_now(),
            )
            .map_err(collab_error)?;
        self.emit(
            session_id,
            "comment_added",
            json!({"comment_id": comment.id, "author": comment.author}),
        );
        to_json(comment)
    }

    pub(crate) fn cmd_comment_reply(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        let comment = store
            .reply(
                arg_str(args, "id")?,
                arg_str(args, "author")?,
                arg_str(args, "body")?,
                unix_now(),
            )
            .map_err(collab_error)?;
        to_json(comment)
    }

    pub(crate) fn cmd_comment_resolve(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        let comment = store
            .resolve(arg_str(args, "id")?, arg_str(args, "author")?, unix_now())
            .map_err(collab_error)?;
        to_json(comment)
    }

    pub(crate) fn cmd_comment_reopen(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        to_json(store.reopen(arg_str(args, "id")?).map_err(collab_error)?)
    }

    pub(crate) fn cmd_comment_assign(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        let assignee = match args.get("assignee") {
            Some(Value::Null) | None => None,
            Some(Value::String(name)) => Some(name.clone()),
            Some(_) => return Err(invalid("assignee must be a string or null")),
        };
        to_json(
            store
                .assign(arg_str(args, "id")?, assignee)
                .map_err(collab_error)?,
        )
    }

    pub(crate) fn cmd_review_report(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let store = self.comment_store(session_id)?;
        let review = store.load().map_err(collab_error)?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let markdown = review_report_markdown(&project.name, project.fps, &review);
        Ok(json!({
            "markdown": markdown,
            "open": review.comments.iter().filter(|c| c.is_open()).count(),
            "resolved": review.comments.iter().filter(|c| !c.is_open()).count(),
            "approvals": review.approvals,
        }))
    }

    pub(crate) fn cmd_approval_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let store = self.comment_store(session_id)?;
        let state = ApprovalState::parse(arg_str(args, "state")?).map_err(collab_error)?;
        let approval = store
            .set_approval(
                arg_str_opt(args, "scope").unwrap_or("project"),
                state,
                arg_str(args, "author")?,
                arg_str_opt(args, "note").map(str::to_string),
                unix_now(),
            )
            .map_err(collab_error)?;
        self.emit(
            session_id,
            "approval_set",
            json!({"scope": approval.scope, "state": approval.state.as_str(), "author": approval.author}),
        );
        to_json(approval)
    }

    pub(crate) fn cmd_approvals_list(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let store = self.comment_store(session_id)?;
        Ok(json!({"approvals": store.approvals().map_err(collab_error)?}))
    }

    pub(crate) fn cmd_project_diff(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (before, after) = if let (Some(a), Some(b)) =
            (arg_str_opt(args, "path_a"), arg_str_opt(args, "path_b"))
        {
            let path_a = self.resolve_in_root(a)?;
            let path_b = self.resolve_in_root(b)?;
            let (before, _) = Project::load(&path_a).map_err(|e| {
                StructuredError::new("project_error", format!("cannot load {a}: {e}"))
            })?;
            let (after, _) = Project::load(&path_b).map_err(|e| {
                StructuredError::new("project_error", format!("cannot load {b}: {e}"))
            })?;
            (before, after)
        } else {
            // Default: open project (in-memory model, including
            // unsaved edits) versus another project on disk.
            let other = self.resolve_in_root(arg_str(args, "other_path")?)?;
            let (after, _) = Project::load(&other).map_err(|e| {
                StructuredError::new("project_error", format!("cannot load other project: {e}"))
            })?;
            let session = self.session_mut(session_id);
            let before = session.editor()?.project().clone();
            (before, after)
        };
        let diff = diff_projects(&before, &after);
        let mut value = to_json(&diff)?;
        value["text"] = json!(diff_text(&diff));
        value["empty"] = json!(diff.is_empty());
        Ok(value)
    }

    pub(crate) fn cmd_subtitles_list(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let fps = project.fps.max(1);
        let cues: Vec<Value> = subtitles::cues_from_project(project)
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
        Ok(json!({"fps": fps, "cues": cues}))
    }

    fn templates_root(&self, args: &Value) -> SessionResult<PathBuf> {
        self.resolve_in_root(arg_str_opt(args, "root").unwrap_or("templates"))
    }

    pub(crate) fn cmd_templates_list(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let root = self.templates_root(args)?;
        let templates = list_templates(&root).map_err(collab_error)?;
        Ok(json!({"templates": templates, "root": root.display().to_string()}))
    }

    pub(crate) fn cmd_template_validate(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let root = self.templates_root(args)?;
        match arg_str_opt(args, "template_id") {
            Some(id) => {
                let dir = template_dir(&root, id).map_err(collab_error)?;
                to_json(validate_template(&dir).map_err(collab_error)?)
            }
            None => {
                let mut validated = Vec::new();
                for template in list_templates(&root).map_err(collab_error)? {
                    validated.push(
                        validate_template(std::path::Path::new(&template.path))
                            .map_err(collab_error)?,
                    );
                }
                Ok(json!({"templates": validated, "valid": true}))
            }
        }
    }

    pub(crate) fn cmd_template_instantiate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let root = self.templates_root(args)?;
        let dir = template_dir(&root, arg_str(args, "template_id")?).map_err(collab_error)?;
        let dest = self.resolve_in_root(arg_str(args, "dest")?)?;
        let mut variables: BTreeMap<String, String> = BTreeMap::new();
        if let Some(raw) = args.get("variables") {
            let object = raw
                .as_object()
                .ok_or_else(|| invalid("variables must be an object of name -> string"))?;
            for (name, value) in object {
                let text = value
                    .as_str()
                    .ok_or_else(|| invalid(format!("variable '{name}' must be a string")))?;
                variables.insert(name.clone(), text.to_string());
            }
        }
        let outcome = instantiate_template(&dir, &dest, &variables).map_err(collab_error)?;
        self.emit(
            session_id,
            "template_instantiated",
            json!({"template_id": outcome.template_id, "dest": outcome.dest}),
        );
        to_json(outcome)
    }

    fn plugin_registry_path(&self) -> PathBuf {
        self.root.join(".rustmotion").join("plugin-registry.json")
    }

    fn plugin_roots(&mut self, session_id: &str) -> Vec<PathBuf> {
        // Project plugins shadow workspace plugins (first root
        // wins on duplicate ids).
        let mut roots = Vec::new();
        if let Ok(dir) = self.open_project_dir(session_id) {
            roots.push(dir.join("plugins"));
        }
        roots.push(self.root.join("plugins"));
        roots
    }

    pub(crate) fn cmd_plugins_list(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let roots = self.plugin_roots(session_id);
        let discovery =
            discover_plugins(&roots, &self.plugin_registry_path()).map_err(collab_error)?;
        to_json(discovery)
    }

    pub(crate) fn cmd_plugin_set_enabled(
        &mut self,
        session_id: &str,
        args: &Value,
        enabled: bool,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let id = arg_str(args, "id")?.to_string();
        let roots = self.plugin_roots(session_id);
        let discovery =
            discover_plugins(&roots, &self.plugin_registry_path()).map_err(collab_error)?;
        if !discovery.plugins.iter().any(|p| p.manifest.id == id) {
            return Err(StructuredError::new(
                "not_found",
                format!("no plugin '{id}' discovered under the workspace or project"),
            ));
        }
        set_plugin_enabled(&self.plugin_registry_path(), &id, enabled).map_err(collab_error)?;
        Ok(json!({"id": id, "enabled": enabled}))
    }

    pub(crate) fn cmd_plugin_run(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        // Running a plugin executes code: the server itself must
        // hold the write scope even for a read-only plugin. The
        // plugin's declared capabilities then gate every
        // session_command callback inside rm-collab.
        self.require("write")?;
        let id = arg_str(args, "id")?.to_string();
        let plugin_args = args.get("args").cloned().unwrap_or_else(|| json!({}));
        let timeout = arg_u64_opt(args, "timeout_seconds")
            .map(Duration::from_secs)
            .unwrap_or(DEFAULT_PLUGIN_TIMEOUT);
        let project_dir = self.open_project_dir(session_id)?;
        let roots = self.plugin_roots(session_id);
        let discovery =
            discover_plugins(&roots, &self.plugin_registry_path()).map_err(collab_error)?;
        let plugin = discovery
            .plugins
            .into_iter()
            .find(|p| p.manifest.id == id)
            .ok_or_else(|| {
                StructuredError::new(
                    "not_found",
                    format!("no plugin '{id}' discovered under the workspace or project"),
                )
            })?;
        let audit_path = self.audit_log.clone();
        let callback_session = session_id.to_string();
        let mut callback = |command: &str, command_args: &Value| {
            // Plugins act on the caller's session only; a
            // session_id in plugin args is overridden, never
            // honoured.
            let mut scoped = command_args.clone();
            if let Some(object) = scoped.as_object_mut() {
                object.insert("session_id".into(), json!(callback_session));
            }
            let result = self.dispatch_inner(command, &callback_session, &scoped);
            let outcome = match &result {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("error:{}", e.code),
            };
            self.audit(
                &callback_session,
                &format!("plugin:{id}:session_command:{command}"),
                &scoped,
                &outcome,
            );
            result.map_err(|e| CallbackError::new(&e.code, e.message))
        };
        let audit_sink = audit_path.as_deref().map(|path| (path, session_id));
        let outcome = run_plugin(
            &plugin,
            &project_dir,
            &plugin_args,
            timeout,
            audit_sink,
            &mut callback,
        )
        .map_err(collab_error)?;
        self.emit(
            session_id,
            "plugin_run",
            json!({
                "plugin_id": outcome.plugin_id,
                "calls": outcome.calls,
                "denied_calls": outcome.denied_calls.len(),
            }),
        );
        to_json(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capabilities, SessionConfig};
    use std::path::Path;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn wave5_commands_on_repo_root() {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("manager");
        let templates = mgr
            .dispatch("templates_list", &json!({}))
            .expect("templates");
        assert_eq!(templates["templates"].as_array().expect("list").len(), 3);
        let validated = mgr
            .dispatch(
                "template_validate",
                &json!({"template_id": "dialogue-scene"}),
            )
            .expect("validate template");
        assert_eq!(validated["id"], "dialogue-scene");
        let plugins = mgr.dispatch("plugins_list", &json!({})).expect("plugins");
        assert!(
            plugins["plugins"]
                .as_array()
                .expect("plugin list")
                .iter()
                .any(|p| p["id"] == "subtitle-lint"),
            "{plugins}"
        );
        let diff = mgr
            .dispatch(
                "project_diff",
                &json!({
                    "path_a": "projects/examples/spinning-cube",
                    "path_b": "projects/examples/fox-dialogue",
                }),
            )
            .expect("diff");
        assert_eq!(diff["empty"], false);
        assert!(diff["text"].as_str().expect("text").contains("diff"));
    }

    #[test]
    fn comments_and_plugin_via_session() {
        // Temp workspace root with a copied project + plugin so
        // the sidecar never lands in the repo examples.
        let root = std::env::temp_dir().join(format!(
            "rm-session-wave5-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let plugin_dir = root.join("plugins/subtitle-lint");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        for file in ["plugin.json", "subtitle_lint.py"] {
            std::fs::copy(
                repo_root().join("plugins/subtitle-lint").join(file),
                plugin_dir.join(file),
            )
            .expect("copy plugin file");
        }
        let audit = root.join("audit.jsonl");
        let mut config = SessionConfig::new(root.clone());
        config.audit_log = Some(audit.clone());
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open");
        let comment = mgr
            .dispatch(
                "comment_add",
                &json!({"author": "reviewer-a", "body": "check @reviewer-b", "frame": 150}),
            )
            .expect("comment add");
        let id = comment["id"].as_str().expect("comment id").to_string();
        mgr.dispatch(
            "comment_reply",
            &json!({"id": id, "author": "reviewer-b", "body": "on it"}),
        )
        .expect("reply");
        mgr.dispatch(
            "comment_resolve",
            &json!({"id": id, "author": "reviewer-b"}),
        )
        .expect("resolve");
        let report = mgr.dispatch("review_report", &json!({})).expect("report");
        let markdown = report["markdown"].as_str().expect("markdown");
        assert!(markdown.contains("reviewer-a"), "{markdown}");
        assert!(markdown.contains("reviewer-b"), "{markdown}");
        assert!(project_dir.join("comments.json").is_file());

        // Read-only plugin runs; its write attempt is denied and
        // audit-logged, and no extra comment appears.
        let outcome = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint", "args": {"try_write": true}}),
            )
            .expect("plugin run");
        assert_eq!(outcome["result"]["write_attempt"], "denied");
        assert_eq!(outcome["denied_calls"].as_array().expect("denied").len(), 1);
        let comments = mgr.dispatch("comments_list", &json!({})).expect("list");
        assert_eq!(comments["comments"].as_array().expect("comments").len(), 1);
        let audit_text = std::fs::read_to_string(&audit).expect("audit");
        assert!(audit_text.contains("capability_denied"), "{audit_text}");
        assert!(audit_text.contains("plugin_run"), "{audit_text}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn read_only_server_denies_comment_add_and_plugin_run() {
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open");
        let err = mgr
            .dispatch("comment_add", &json!({"author": "a", "body": "b"}))
            .expect_err("write denied");
        assert_eq!(err.code, "capability_denied");
        let err = mgr
            .dispatch("plugin_run", &json!({"id": "subtitle-lint"}))
            .expect_err("plugin run denied");
        assert_eq!(err.code, "capability_denied");
    }
}
