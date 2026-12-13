//! Tauri shell for the RustMotion Studio editor.
//!
//! Thin command wrappers only — all editor logic lives in
//! `rm-editor-bridge`, which is tested without a GUI. Commands
//! return `SessionState` so the frontend redraws from one shape.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use rm_editor_bridge::{
    inspect_asset as bridge_inspect, list_examples as bridge_list_examples,
    list_recent as bridge_list_recent,
    template_instantiate as bridge_template_instantiate,
    templates_list as bridge_templates_list, AssetInfo, Comment, CommentsView, Edit,
    EditorSession, ExampleProject, ExportOutcome, ImportOutcome, InspectReport,
    InstantiateOutcome, PluginDiscovery, PluginRunOutcome, PreviewFrame, ProjectDiffView,
    RecentProject, RenderProfile, ReviewReportView, SessionState, TemplateInfo,
};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct EditorState {
    session: Mutex<Option<EditorSession>>,
    /// Phase C pack-command session (rm-session): created
    /// lazily on first pack_command, rooted at the process
    /// working directory. Pack applies record validated
    /// effect plans in this session; they do not edit the
    /// open project (that stays with EditorSession above).
    pack_session: Mutex<Option<rm_session::SessionManager>>,
}

fn with_session<T>(
    state: &State<'_, EditorState>,
    f: impl FnOnce(&mut EditorSession) -> Result<T, String>,
) -> Result<T, String> {
    let mut guard = state
        .session
        .lock()
        .map_err(|_| "editor state lock poisoned".to_string())?;
    let session = guard
        .as_mut()
        .ok_or_else(|| "no project is open".to_string())?;
    f(session)
}

#[tauri::command]
fn open_project(state: State<'_, EditorState>, path: String) -> Result<SessionState, String> {
    let session = EditorSession::open(&PathBuf::from(&path)).map_err(|e| e.to_string())?;
    let snapshot = session.state();
    *state
        .session
        .lock()
        .map_err(|_| "editor state lock poisoned".to_string())? = Some(session);
    Ok(snapshot)
}

#[tauri::command]
fn create_project(
    state: State<'_, EditorState>,
    path: String,
    name: String,
) -> Result<SessionState, String> {
    let session = EditorSession::create(&PathBuf::from(&path), &name).map_err(|e| e.to_string())?;
    let snapshot = session.state();
    *state
        .session
        .lock()
        .map_err(|_| "editor state lock poisoned".to_string())? = Some(session);
    Ok(snapshot)
}

#[tauri::command]
fn save_project(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| s.save().map_err(|e| e.to_string()))
}

#[tauri::command]
fn save_project_as(state: State<'_, EditorState>, path: String) -> Result<SessionState, String> {
    with_session(&state, |s| {
        s.save_as(&PathBuf::from(&path)).map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn apply_edit(state: State<'_, EditorState>, edit: Edit) -> Result<SessionState, String> {
    with_session(&state, |s| s.apply(&edit).map_err(|e| e.to_string()))
}

#[tauri::command]
fn undo(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| s.undo().map_err(|e| e.to_string()))
}

#[tauri::command]
fn redo(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| s.redo().map_err(|e| e.to_string()))
}

#[tauri::command]
fn validate_project(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| {
        s.validate();
        Ok(s.state())
    })
}

#[tauri::command]
fn preview_frame(
    state: State<'_, EditorState>,
    frame: u64,
    force_fallback_adapter: bool,
    profile: Option<String>,
) -> Result<PreviewFrame, String> {
    let profile = match profile.as_deref() {
        None | Some("") => None,
        Some(name) => Some(RenderProfile::parse(name)?),
    };
    with_session(&state, |s| {
        s.preview_frame_with_profile(frame, force_fallback_adapter, profile)
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn list_assets(state: State<'_, EditorState>) -> Result<Vec<AssetInfo>, String> {
    with_session(&state, |s| Ok(s.list_assets()))
}

#[tauri::command]
fn import_asset(state: State<'_, EditorState>, source: String) -> Result<ImportOutcome, String> {
    with_session(&state, |s| {
        s.import_asset(&PathBuf::from(&source))
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn relink_asset(
    state: State<'_, EditorState>,
    asset_path: String,
    source: String,
) -> Result<ImportOutcome, String> {
    with_session(&state, |s| {
        s.relink_asset(&asset_path, &PathBuf::from(&source))
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn write_autosave(state: State<'_, EditorState>) -> Result<String, String> {
    with_session(&state, |s| s.write_autosave().map_err(|e| e.to_string()))
}

#[tauri::command]
fn restore_recovery(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| s.restore_recovery().map_err(|e| e.to_string()))
}

#[tauri::command]
fn discard_recovery(state: State<'_, EditorState>) -> Result<SessionState, String> {
    with_session(&state, |s| s.discard_recovery().map_err(|e| e.to_string()))
}

#[tauri::command]
fn list_recent() -> Result<Vec<RecentProject>, String> {
    Ok(bridge_list_recent())
}

#[tauri::command]
fn export_mp4(
    app: AppHandle,
    state: State<'_, EditorState>,
    output: String,
    quality: String,
    force_fallback_adapter: bool,
) -> Result<ExportOutcome, String> {
    with_session(&state, |s| {
        let mut progress = |p: rm_editor_bridge::ExportProgress| {
            let _ = app.emit("export-progress", p);
        };
        s.export_mp4(
            &PathBuf::from(&output),
            &quality,
            force_fallback_adapter,
            &mut progress,
        )
        .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn inspect_asset(path: String) -> Result<InspectReport, String> {
    bridge_inspect(&PathBuf::from(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_examples(root: String) -> Result<Vec<ExampleProject>, String> {
    bridge_list_examples(&PathBuf::from(&root)).map_err(|e| e.to_string())
}


// ---- Wave 5: collaboration & ecosystem ---------------------------
// Command names and argument keys follow the existing bridge
// convention (snake_case command, camelCase argument keys from
// the frontend: entityUid, rangeStart, otherPath, templateId,
// pluginId, timeoutSeconds).

#[tauri::command]
fn comments_list(
    state: State<'_, EditorState>,
    status: Option<String>,
    author: Option<String>,
) -> Result<CommentsView, String> {
    with_session(&state, |s| {
        s.comments_list(status, author).map_err(|e| e.to_string())
    })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn comment_add(
    state: State<'_, EditorState>,
    author: String,
    body: String,
    frame: Option<u64>,
    entity_uid: Option<String>,
    range_start: Option<u64>,
    range_end: Option<u64>,
    assignee: Option<String>,
) -> Result<Comment, String> {
    with_session(&state, |s| {
        s.comment_add(
            author, body, frame, entity_uid, range_start, range_end, assignee,
        )
        .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn comment_reply(
    state: State<'_, EditorState>,
    id: String,
    author: String,
    body: String,
) -> Result<Comment, String> {
    with_session(&state, |s| {
        s.comment_reply(id, author, body).map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn comment_resolve(
    state: State<'_, EditorState>,
    id: String,
    author: String,
) -> Result<Comment, String> {
    with_session(&state, |s| {
        s.comment_resolve(id, author).map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn comment_reopen(state: State<'_, EditorState>, id: String) -> Result<Comment, String> {
    with_session(&state, |s| s.comment_reopen(id).map_err(|e| e.to_string()))
}

#[tauri::command]
fn review_report(state: State<'_, EditorState>) -> Result<ReviewReportView, String> {
    with_session(&state, |s| s.review_report().map_err(|e| e.to_string()))
}

#[tauri::command]
fn project_diff(
    state: State<'_, EditorState>,
    other_path: String,
) -> Result<ProjectDiffView, String> {
    with_session(&state, |s| {
        s.project_diff(&PathBuf::from(&other_path))
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
fn templates_list(root: Option<String>) -> Result<Vec<TemplateInfo>, String> {
    bridge_templates_list(root.as_deref().map(PathBuf::from).as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn template_instantiate(
    template_id: String,
    dest: String,
    variables: BTreeMap<String, String>,
    root: Option<String>,
) -> Result<InstantiateOutcome, String> {
    bridge_template_instantiate(
        &template_id,
        &PathBuf::from(&dest),
        &variables,
        root.as_deref().map(PathBuf::from).as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn plugins_list(state: State<'_, EditorState>) -> Result<PluginDiscovery, String> {
    with_session(&state, |s| s.plugins_list().map_err(|e| e.to_string()))
}

#[tauri::command]
fn plugin_run(
    state: State<'_, EditorState>,
    plugin_id: String,
    args: serde_json::Value,
    timeout_seconds: Option<u64>,
) -> Result<PluginRunOutcome, String> {
    with_session(&state, |s| {
        s.plugin_run(&plugin_id, args, timeout_seconds)
            .map_err(|e| e.to_string())
    })
}

// ---- Wave 7: RMScript -------------------------------------------
// run_script executes RMScript against the open project via
// rm-editor-bridge (EditorSession::run_script). The reply carries
// the post-run SessionState alongside the script outcome so the
// frontend redraws from one shape, like every other edit. With
// dry_run the bridge reports the edits without applying them, so
// `state` is the unchanged session. Script errors surface as the
// EditorError Display string, which carries line/col span info.

#[derive(serde::Serialize)]
struct RunScriptOutcome {
    state: SessionState,
    output: serde_json::Value,
    logs: Vec<String>,
    edits_applied: usize,
    dry_run: bool,
}

#[tauri::command]
fn run_script(
    state: State<'_, EditorState>,
    source: String,
    dry_run: bool,
) -> Result<RunScriptOutcome, String> {
    with_session(&state, |s| {
        let outcome = s.run_script(&source, dry_run).map_err(|e| e.to_string())?;
        Ok(RunScriptOutcome {
            state: s.state(),
            output: outcome.output,
            logs: outcome.logs,
            edits_applied: outcome.edits_applied,
            dry_run: outcome.dry_run,
        })
    })
}

/// Phase C: dispatch one pack command (cmdpack_* registry
/// names only) through rm-session, so the editor panels get
/// the same capability/confirm/journal rules as MCP/CLI.
#[tauri::command]
fn pack_command(
    state: State<'_, EditorState>,
    command: String,
    args: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if rm_session::cmdpack_index::spec_for(&command).is_none() {
        return Err(format!("unknown pack command '{command}'"));
    }
    let mut guard = state
        .pack_session
        .lock()
        .map_err(|_| "editor state lock poisoned".to_string())?;
    if guard.is_none() {
        let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let manager = rm_session::SessionManager::new(rm_session::SessionConfig::new(root))
            .map_err(|e| e.to_string())?;
        *guard = Some(manager);
    }
    let manager = guard.as_mut().expect("pack session initialized");
    manager
        .dispatch(&command, &args)
        .map_err(|e| format!("[{}] {}", e.code, e.message))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(EditorState::default())
        .invoke_handler(tauri::generate_handler![
            open_project,
            create_project,
            save_project,
            save_project_as,
            apply_edit,
            undo,
            redo,
            validate_project,
            preview_frame,
            list_assets,
            import_asset,
            relink_asset,
            write_autosave,
            restore_recovery,
            discard_recovery,
            list_recent,
            export_mp4,
            inspect_asset,
            list_examples,
            comments_list,
            comment_add,
            comment_reply,
            comment_resolve,
            comment_reopen,
            review_report,
            project_diff,
            templates_list,
            template_instantiate,
            plugins_list,
            plugin_run,
            run_script,
            pack_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running RustMotion Studio editor");
}
