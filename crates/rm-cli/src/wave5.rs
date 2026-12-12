//! Wave 5 CLI surfaces: comments/approvals, diff, templates,
//! plugins, worker queue. Kept in its own module so `main.rs`
//! only gains the subcommand variants and dispatch arms.
//!
//! Output follows the CLI convention (one JSON object per line)
//! except `comment report` without `--output` and
//! `diff --format text`, which print human text for terminals.
//! Exit codes reuse the existing scheme: 2 validation/not-found,
//! 3 plugin/render failure, 4 I/O, 5 conflict/verification.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_collab::comments::{
    review_report_markdown, Anchor, ApprovalState, CommentFilter, CommentStore,
};
use rm_collab::diff::{diff_frame_stats, diff_png_dirs, diff_project_paths, diff_text};
use rm_collab::plugins::{discover_plugins, set_plugin_enabled};
use rm_collab::templates::{instantiate_template, list_templates, template_dir, validate_template};
use rm_collab::{unix_now, CollabError};
use rm_distributed::queue::{manifest_digest, Queue, QueueError};
use rm_session::{SessionConfig, SessionManager};

use crate::{cmd_render_chunk, load_project, log_event, project_dir, CliError, GovernanceArgs};

fn collab_error(error: CollabError) -> CliError {
    match error.code() {
        "io_error" => CliError::io(error.to_string()),
        "conflict" => CliError::verify(error.to_string()),
        "plugin_error" | "timeout" => CliError::render(error.to_string()),
        _ => CliError::validation(error.to_string()),
    }
}

fn queue_error(error: QueueError) -> CliError {
    match error {
        QueueError::Io { .. } => CliError::io(error.to_string()),
        QueueError::Conflict(_) => CliError::verify(error.to_string()),
        _ => CliError::validation(error.to_string()),
    }
}

fn comment_store(project: &Path) -> Result<CommentStore, CliError> {
    let (_project, file) = load_project(project)?;
    Ok(CommentStore::new(project_dir(&file)))
}

// ---- comments & approvals -------------------------------------------------

#[derive(Subcommand)]
pub(crate) enum CommentCommand {
    /// Add a review comment to the project's comments.json sidecar.
    Add {
        /// Project directory or .ron file.
        project: PathBuf,
        #[arg(long)]
        author: String,
        #[arg(long)]
        body: String,
        /// Anchor frame.
        #[arg(long)]
        frame: Option<u64>,
        /// Anchor entity UID.
        #[arg(long)]
        entity_uid: Option<String>,
        #[arg(long)]
        range_start: Option<u64>,
        #[arg(long)]
        range_end: Option<u64>,
        #[arg(long)]
        assignee: Option<String>,
    },
    /// List review comments (filter by status/author/assignee).
    List {
        project: PathBuf,
        /// open | resolved
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        author: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
    },
    /// Reply to a comment.
    Reply {
        project: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        author: String,
        #[arg(long)]
        body: String,
    },
    /// Resolve a comment (idempotent).
    Resolve {
        project: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        author: String,
    },
    /// Reopen a resolved comment.
    Reopen {
        project: PathBuf,
        #[arg(long)]
        id: String,
    },
    /// Assign a comment (or --clear to unassign).
    Assign {
        project: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long, conflicts_with = "clear")]
        assignee: Option<String>,
        #[arg(long)]
        clear: bool,
    },
    /// Markdown review report (approvals, open/resolved, timecodes).
    Report {
        project: PathBuf,
        /// Write markdown here instead of stdout.
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

pub(crate) fn cmd_comment(command: CommentCommand) -> Result<(), CliError> {
    match command {
        CommentCommand::Add {
            project,
            author,
            body,
            frame,
            entity_uid,
            range_start,
            range_end,
            assignee,
        } => {
            let store = comment_store(&project)?;
            let comment = store
                .add(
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
                )
                .map_err(collab_error)?;
            log_event(serde_json::json!({
                "event": "comment.added",
                "comment": comment,
                "sidecar": store.path().display().to_string(),
            }));
            Ok(())
        }
        CommentCommand::List {
            project,
            status,
            author,
            assignee,
        } => {
            let store = comment_store(&project)?;
            let comments = store
                .list(&CommentFilter {
                    status,
                    author,
                    assignee,
                })
                .map_err(collab_error)?;
            let review = store.load().map_err(collab_error)?;
            log_event(serde_json::json!({
                "event": "comment.list",
                "comments": comments,
                "approvals": review.approvals,
                "open": review.comments.iter().filter(|c| c.is_open()).count(),
                "resolved": review.comments.iter().filter(|c| !c.is_open()).count(),
            }));
            Ok(())
        }
        CommentCommand::Reply {
            project,
            id,
            author,
            body,
        } => {
            let store = comment_store(&project)?;
            let comment = store
                .reply(&id, &author, &body, unix_now())
                .map_err(collab_error)?;
            log_event(serde_json::json!({"event": "comment.replied", "comment": comment}));
            Ok(())
        }
        CommentCommand::Resolve {
            project,
            id,
            author,
        } => {
            let store = comment_store(&project)?;
            let comment = store
                .resolve(&id, &author, unix_now())
                .map_err(collab_error)?;
            log_event(serde_json::json!({"event": "comment.resolved", "comment": comment}));
            Ok(())
        }
        CommentCommand::Reopen { project, id } => {
            let store = comment_store(&project)?;
            let comment = store.reopen(&id).map_err(collab_error)?;
            log_event(serde_json::json!({"event": "comment.reopened", "comment": comment}));
            Ok(())
        }
        CommentCommand::Assign {
            project,
            id,
            assignee,
            clear,
        } => {
            let store = comment_store(&project)?;
            let comment = store
                .assign(&id, if clear { None } else { assignee })
                .map_err(collab_error)?;
            log_event(serde_json::json!({"event": "comment.assigned", "comment": comment}));
            Ok(())
        }
        CommentCommand::Report { project, output } => {
            let (loaded, file) = load_project(&project)?;
            let store = CommentStore::new(project_dir(&file));
            let review = store.load().map_err(collab_error)?;
            let markdown = review_report_markdown(&loaded.name, loaded.fps, &review);
            match output {
                Some(path) => {
                    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                        std::fs::create_dir_all(parent).map_err(|e| {
                            CliError::io(format!("cannot create {}: {e}", parent.display()))
                        })?;
                    }
                    std::fs::write(&path, &markdown).map_err(|e| {
                        CliError::io(format!("cannot write {}: {e}", path.display()))
                    })?;
                    log_event(serde_json::json!({
                        "event": "review.report",
                        "output": path.display().to_string(),
                        "open": review.comments.iter().filter(|c| c.is_open()).count(),
                        "resolved": review.comments.iter().filter(|c| !c.is_open()).count(),
                        "approvals": review.approvals.len(),
                    }));
                }
                None => print!("{markdown}"),
            }
            Ok(())
        }
    }
}

pub(crate) fn cmd_approve(
    project: &Path,
    author: &str,
    scene: Option<&str>,
    request_changes: bool,
    note: Option<&str>,
) -> Result<(), CliError> {
    let store = comment_store(project)?;
    let state = if request_changes {
        ApprovalState::ChangesRequested
    } else {
        ApprovalState::Approved
    };
    let approval = store
        .set_approval(
            scene.unwrap_or("project"),
            state,
            author,
            note.map(str::to_string),
            unix_now(),
        )
        .map_err(collab_error)?;
    log_event(serde_json::json!({"event": "approval.set", "approval": approval}));
    Ok(())
}

pub(crate) fn cmd_approvals(project: &Path) -> Result<(), CliError> {
    let store = comment_store(project)?;
    log_event(serde_json::json!({
        "event": "approval.list",
        "approvals": store.approvals().map_err(collab_error)?,
    }));
    Ok(())
}

// ---- diff -----------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub(crate) fn cmd_diff(
    before: &Path,
    after: &Path,
    format: &str,
    frames_before: Option<&Path>,
    frames_after: Option<&Path>,
    stats_before: Option<&Path>,
    stats_after: Option<&Path>,
    threshold: f64,
) -> Result<(), CliError> {
    let diff = diff_project_paths(before, after).map_err(collab_error)?;
    let frame_diff = match (frames_before, frames_after) {
        (Some(a), Some(b)) => Some(diff_png_dirs(a, b, threshold).map_err(collab_error)?),
        (None, None) => None,
        _ => {
            return Err(CliError::validation(
                "--frames-before and --frames-after must be given together",
            ))
        }
    };
    let stats_diff = match (stats_before, stats_after) {
        (Some(a), Some(b)) => {
            let read = |path: &Path| -> Result<serde_json::Value, CliError> {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| CliError::io(format!("cannot read {}: {e}", path.display())))?;
                serde_json::from_str(&text).map_err(|e| {
                    CliError::validation(format!("cannot parse {}: {e}", path.display()))
                })
            };
            Some(diff_frame_stats(&read(a)?, &read(b)?).map_err(collab_error)?)
        }
        (None, None) => None,
        _ => {
            return Err(CliError::validation(
                "--frame-stats-before and --frame-stats-after must be given together",
            ))
        }
    };
    match format {
        "text" => {
            print!("{}", diff_text(&diff));
            if let Some(frame_diff) = &frame_diff {
                println!(
                    "frames: {} compared, {} changed, {} only-before, {} only-after",
                    frame_diff.compared,
                    frame_diff.changed_frames,
                    frame_diff.only_in_before.len(),
                    frame_diff.only_in_after.len()
                );
                for frame in &frame_diff.frames {
                    if frame.changed_blocks > 0 {
                        println!(
                            "  {}: {}/{} blocks changed (mean abs diff {:.3})",
                            frame.file,
                            frame.changed_blocks,
                            frame.total_blocks,
                            frame.mean_abs_diff
                        );
                    }
                }
            }
            if let Some(stats_diff) = &stats_diff {
                println!(
                    "frame-stats: {}/{} blocks changed ({} -> {})",
                    stats_diff.changed_blocks,
                    stats_diff.total_blocks,
                    stats_diff.before_block_hash,
                    stats_diff.after_block_hash
                );
            }
            Ok(())
        }
        "json" => {
            log_event(serde_json::json!({
                "event": "project.diff",
                "empty": diff.is_empty(),
                "diff": diff,
                "text": diff_text(&diff),
                "frame_diff": frame_diff,
                "frame_stats_diff": stats_diff,
            }));
            Ok(())
        }
        other => Err(CliError::validation(format!(
            "unknown --format '{other}' (json|text)"
        ))),
    }
}

// ---- templates --------------------------------------------------------------

#[derive(Subcommand)]
pub(crate) enum TemplateCommand {
    /// List templates under --root.
    List {
        #[arg(long, default_value = "templates")]
        root: PathBuf,
    },
    /// Validate one template by id, or all of them.
    Validate {
        /// Template id (default: validate every template).
        id: Option<String>,
        #[arg(long, default_value = "templates")]
        root: PathBuf,
    },
    /// Instantiate a template into a new empty directory.
    Instantiate {
        /// Template id.
        id: String,
        /// Destination directory (must not already contain files).
        #[arg(long)]
        dest: PathBuf,
        #[arg(long, default_value = "templates")]
        root: PathBuf,
        /// Variable override, repeatable: --var title="My Film".
        #[arg(long = "var")]
        variables: Vec<String>,
    },
}

pub(crate) fn cmd_template(command: TemplateCommand) -> Result<(), CliError> {
    match command {
        TemplateCommand::List { root } => {
            let templates = list_templates(&root).map_err(collab_error)?;
            log_event(serde_json::json!({
                "event": "template.list",
                "root": root.display().to_string(),
                "templates": templates,
            }));
            Ok(())
        }
        TemplateCommand::Validate { id, root } => {
            let validated = match id {
                Some(id) => {
                    let dir = template_dir(&root, &id).map_err(collab_error)?;
                    vec![validate_template(&dir).map_err(collab_error)?]
                }
                None => {
                    let mut all = Vec::new();
                    for template in list_templates(&root).map_err(collab_error)? {
                        all.push(
                            validate_template(Path::new(&template.path)).map_err(collab_error)?,
                        );
                    }
                    all
                }
            };
            log_event(serde_json::json!({
                "event": "template.valid",
                "templates": validated.iter().map(|t| t.manifest.id.clone()).collect::<Vec<_>>(),
            }));
            Ok(())
        }
        TemplateCommand::Instantiate {
            id,
            dest,
            root,
            variables,
        } => {
            let mut overrides: BTreeMap<String, String> = BTreeMap::new();
            for pair in &variables {
                let (name, value) = pair.split_once('=').ok_or_else(|| {
                    CliError::validation(format!("invalid --var '{pair}'; expected name=value"))
                })?;
                overrides.insert(name.to_string(), value.to_string());
            }
            let dir = template_dir(&root, &id).map_err(collab_error)?;
            let outcome = instantiate_template(&dir, &dest, &overrides).map_err(collab_error)?;
            log_event(serde_json::json!({
                "event": "template.instantiated",
                "template_id": outcome.template_id,
                "dest": outcome.dest,
                "project_name": outcome.project_name,
                "variables": outcome.variables,
                "assets": outcome.assets,
            }));
            Ok(())
        }
    }
}

// ---- plugins ----------------------------------------------------------------

#[derive(Subcommand)]
pub(crate) enum PluginCommand {
    /// List discovered plugins (project plugins shadow --plugins-root).
    List {
        /// Project whose plugins/ directory shadows the shared root.
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long, default_value = "plugins")]
        plugins_root: PathBuf,
        #[arg(long, default_value = ".rustmotion/plugin-registry.json")]
        registry: PathBuf,
    },
    /// Run a plugin against a project through the session host.
    /// The project must live inside --workspace-root.
    Run {
        /// Plugin id.
        id: String,
        #[arg(long)]
        project: PathBuf,
        /// Plugin args as a JSON object.
        #[arg(long, default_value = "{}")]
        args_json: String,
        #[arg(long, default_value_t = 30)]
        timeout_seconds: u64,
        #[arg(long, default_value = ".")]
        workspace_root: PathBuf,
        /// Audit log path (default <workspace-root>/.rustmotion/audit.jsonl).
        #[arg(long)]
        audit_log: Option<PathBuf>,
        #[arg(long)]
        force_fallback_adapter: bool,
    },
    /// Enable a plugin in the registry.
    Enable {
        id: String,
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long, default_value = "plugins")]
        plugins_root: PathBuf,
        #[arg(long, default_value = ".rustmotion/plugin-registry.json")]
        registry: PathBuf,
    },
    /// Disable a plugin in the registry (refused at run time).
    Disable {
        id: String,
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long, default_value = "plugins")]
        plugins_root: PathBuf,
        #[arg(long, default_value = ".rustmotion/plugin-registry.json")]
        registry: PathBuf,
    },
}

fn plugin_roots(project: Option<&Path>, plugins_root: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(project) = project {
        let dir = if project.is_dir() {
            project.to_path_buf()
        } else {
            project_dir(project)
        };
        roots.push(dir.join("plugins"));
    }
    roots.push(plugins_root.to_path_buf());
    roots
}

pub(crate) fn cmd_plugin(command: PluginCommand) -> Result<(), CliError> {
    match command {
        PluginCommand::List {
            project,
            plugins_root,
            registry,
        } => {
            let discovery =
                discover_plugins(&plugin_roots(project.as_deref(), &plugins_root), &registry)
                    .map_err(collab_error)?;
            log_event(serde_json::json!({
                "event": "plugin.list",
                "plugins": discovery.plugins,
                "warnings": discovery.warnings,
            }));
            Ok(())
        }
        PluginCommand::Run {
            id,
            project,
            args_json,
            timeout_seconds,
            workspace_root,
            audit_log,
            force_fallback_adapter,
        } => {
            let plugin_args: serde_json::Value = serde_json::from_str(&args_json)
                .map_err(|e| CliError::validation(format!("--args-json is not JSON: {e}")))?;
            if !plugin_args.is_object() {
                return Err(CliError::validation("--args-json must be a JSON object"));
            }
            let mut config = SessionConfig::new(workspace_root.clone());
            config.audit_log =
                Some(audit_log.unwrap_or_else(|| workspace_root.join(".rustmotion/audit.jsonl")));
            config.force_fallback_adapter = force_fallback_adapter;
            let mut manager =
                SessionManager::new(config).map_err(|e| CliError::validation(e.to_string()))?;
            manager
                .dispatch(
                    "project_open",
                    &serde_json::json!({"path": project.display().to_string()}),
                )
                .map_err(|e| CliError::validation(e.to_string()))?;
            let outcome = manager
                .dispatch(
                    "plugin_run",
                    &serde_json::json!({
                        "id": id,
                        "args": plugin_args,
                        "timeout_seconds": timeout_seconds,
                    }),
                )
                .map_err(|e| match e.code.as_str() {
                    "capability_denied" | "not_found" | "invalid_argument" => {
                        CliError::validation(e.to_string())
                    }
                    _ => CliError::render(e.to_string()),
                })?;
            log_event(serde_json::json!({
                "event": "plugin.run",
                "plugin_id": outcome["plugin_id"],
                "calls": outcome["calls"],
                "denied_calls": outcome["denied_calls"],
                "result": outcome["result"],
            }));
            Ok(())
        }
        PluginCommand::Enable {
            id,
            project,
            plugins_root,
            registry,
        } => cmd_plugin_set_enabled(&id, project.as_deref(), &plugins_root, &registry, true),
        PluginCommand::Disable {
            id,
            project,
            plugins_root,
            registry,
        } => cmd_plugin_set_enabled(&id, project.as_deref(), &plugins_root, &registry, false),
    }
}

fn cmd_plugin_set_enabled(
    id: &str,
    project: Option<&Path>,
    plugins_root: &Path,
    registry: &Path,
    enabled: bool,
) -> Result<(), CliError> {
    let discovery =
        discover_plugins(&plugin_roots(project, plugins_root), registry).map_err(collab_error)?;
    if !discovery.plugins.iter().any(|p| p.manifest.id == id) {
        return Err(CliError::validation(format!(
            "no plugin '{id}' discovered (see `rustmotion plugin list`)"
        )));
    }
    set_plugin_enabled(registry, id, enabled).map_err(collab_error)?;
    log_event(serde_json::json!({
        "event": if enabled { "plugin.enabled" } else { "plugin.disabled" },
        "id": id,
        "registry": registry.display().to_string(),
    }));
    Ok(())
}

// ---- worker queue -----------------------------------------------------------

#[derive(Subcommand)]
pub(crate) enum WorkerCommand {
    /// Register a worker in the queue.
    Register {
        #[arg(long)]
        queue: PathBuf,
        #[arg(long)]
        id: String,
        /// Comma-separated capability tags.
        #[arg(long, default_value = "render")]
        capabilities: String,
        /// Adapter description (say "llvmpipe" for software rendering).
        #[arg(long, default_value = "unknown")]
        adapter: String,
    },
    /// Refresh a worker's last_seen timestamp.
    Heartbeat {
        #[arg(long)]
        queue: PathBuf,
        #[arg(long)]
        id: String,
    },
    /// Claim the next job without rendering it (lease proof / ops).
    Claim {
        #[arg(long)]
        queue: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long, default_value_t = 300)]
        lease_seconds: u64,
    },
    /// Claim one chunk, render it via the render-chunk path, and
    /// commit its manifest digest. Exits 0 with worker.idle when
    /// no job is claimable.
    RunOnce {
        #[arg(long)]
        queue: PathBuf,
        #[arg(long)]
        id: String,
        /// Directory receiving chunk-<index> subdirectories.
        #[arg(long)]
        chunks: PathBuf,
        #[arg(long, default_value_t = 1800)]
        lease_seconds: u64,
        #[arg(long)]
        force_fallback_adapter: bool,
        #[command(flatten)]
        governance: GovernanceArgs,
    },
}

#[derive(Subcommand)]
pub(crate) enum QueueCommand {
    /// Submit every chunk of a render plan as a queue job.
    Submit {
        #[arg(long)]
        queue: PathBuf,
        /// plan.json from `rustmotion plan`.
        #[arg(long)]
        plan: PathBuf,
        /// Project path workers will render (spelled as workers see it).
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = rm_distributed::queue::DEFAULT_MAX_ATTEMPTS)]
        max_attempts: u32,
    },
    /// Queue summary, workers, and jobs.
    Status {
        #[arg(long)]
        queue: PathBuf,
    },
    /// Force a job's lease to expire (simulate a dead worker).
    ExpireLease {
        #[arg(long)]
        queue: PathBuf,
        /// Job id (or use --chunk).
        #[arg(long, conflicts_with = "chunk")]
        job: Option<String>,
        /// Chunk index whose leased job should expire.
        #[arg(long)]
        chunk: Option<usize>,
    },
    /// Reclaim every expired lease back to pending/failed.
    Reclaim {
        #[arg(long)]
        queue: PathBuf,
    },
}

pub(crate) fn cmd_worker(command: WorkerCommand) -> Result<(), CliError> {
    match command {
        WorkerCommand::Register {
            queue,
            id,
            capabilities,
            adapter,
        } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let worker = queue
                .register_worker(
                    &id,
                    capabilities
                        .split(',')
                        .map(|c| c.trim().to_string())
                        .filter(|c| !c.is_empty())
                        .collect(),
                    &adapter,
                    unix_now(),
                )
                .map_err(queue_error)?;
            log_event(serde_json::json!({"event": "worker.registered", "worker": worker}));
            Ok(())
        }
        WorkerCommand::Heartbeat { queue, id } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let worker = queue
                .heartbeat_worker(&id, unix_now())
                .map_err(queue_error)?;
            log_event(serde_json::json!({"event": "worker.heartbeat", "worker": worker}));
            Ok(())
        }
        WorkerCommand::Claim {
            queue,
            id,
            lease_seconds,
        } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            match queue
                .claim(&id, lease_seconds, unix_now())
                .map_err(queue_error)?
            {
                Some(job) => {
                    log_event(serde_json::json!({"event": "worker.claimed", "job": job}));
                }
                None => {
                    log_event(serde_json::json!({"event": "worker.idle", "worker_id": id}));
                }
            }
            Ok(())
        }
        WorkerCommand::RunOnce {
            queue: queue_dir,
            id,
            chunks,
            lease_seconds,
            force_fallback_adapter,
            governance,
        } => {
            let queue = Queue::open(&queue_dir).map_err(queue_error)?;
            let Some(job) = queue
                .claim(&id, lease_seconds, unix_now())
                .map_err(queue_error)?
            else {
                log_event(serde_json::json!({"event": "worker.idle", "worker_id": id}));
                return Ok(());
            };
            log_event(serde_json::json!({
                "event": "worker.claimed",
                "worker_id": id,
                "job": job,
            }));
            let plan_path = queue.plan_path(&job.plan_hash);
            let output = chunks.join(format!("chunk-{}", job.chunk_index));
            let render = cmd_render_chunk(
                Path::new(&job.project_path),
                &plan_path,
                job.chunk_index,
                &output,
                force_fallback_adapter,
                &governance,
            );
            if let Err(error) = render {
                let _ = queue.fail(&job.id, &id, &error.message, None, unix_now());
                return Err(error);
            }
            let digest = manifest_digest(&output.join(rm_distributed::CHUNK_MANIFEST_NAME))
                .map_err(queue_error)?;
            let completed = queue
                .complete(
                    &job.id,
                    &id,
                    &output.display().to_string(),
                    &digest,
                    unix_now(),
                )
                .map_err(queue_error)?;
            log_event(serde_json::json!({
                "event": "worker.completed",
                "worker_id": id,
                "job": completed,
            }));
            Ok(())
        }
    }
}

pub(crate) fn cmd_queue(command: QueueCommand) -> Result<(), CliError> {
    match command {
        QueueCommand::Submit {
            queue,
            plan,
            project,
            max_attempts,
        } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let plan = rm_distributed::RenderPlan::load(&plan).map_err(crate::distributed_error)?;
            let jobs = queue
                .submit_plan(
                    &plan,
                    &project.display().to_string(),
                    max_attempts,
                    unix_now(),
                )
                .map_err(queue_error)?;
            log_event(serde_json::json!({
                "event": "queue.submitted",
                "plan_hash": plan.plan_hash,
                "jobs": jobs,
            }));
            Ok(())
        }
        QueueCommand::Status { queue } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let status = queue.status().map_err(queue_error)?;
            log_event(serde_json::json!({
                "event": "queue.status",
                "queue_dir": status.queue_dir,
                "summary": status.summary,
                "workers": status.workers,
                "jobs": status.jobs,
            }));
            Ok(())
        }
        QueueCommand::ExpireLease { queue, job, chunk } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let job_id = match (job, chunk) {
                (Some(id), _) => id,
                (None, Some(chunk)) => {
                    let matches: Vec<_> = queue
                        .jobs()
                        .map_err(queue_error)?
                        .into_iter()
                        .filter(|j| j.chunk_index == chunk)
                        .collect();
                    match matches.len() {
                        1 => matches[0].id.clone(),
                        0 => {
                            return Err(CliError::validation(format!(
                                "no job for chunk {chunk} in the queue"
                            )))
                        }
                        n => {
                            return Err(CliError::validation(format!(
                                "{n} jobs match chunk {chunk} (multiple plans); use --job"
                            )))
                        }
                    }
                }
                (None, None) => {
                    return Err(CliError::validation("give --job or --chunk"));
                }
            };
            let expired = queue
                .expire_lease(&job_id, unix_now())
                .map_err(queue_error)?;
            log_event(serde_json::json!({"event": "queue.lease_expired", "job": expired}));
            Ok(())
        }
        QueueCommand::Reclaim { queue } => {
            let queue = Queue::open(queue).map_err(queue_error)?;
            let reclaimed = queue.reclaim_expired(unix_now()).map_err(queue_error)?;
            log_event(serde_json::json!({"event": "queue.reclaimed", "count": reclaimed}));
            Ok(())
        }
    }
}
