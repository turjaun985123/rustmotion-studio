//! Tauri shell for the RustMotion Studio editor.
//!
//! Thin command wrappers only — all editor logic lives in
//! `rm-editor-bridge`, which is tested without a GUI. Commands
//! return `SessionState` so the frontend redraws from one shape.

use std::path::PathBuf;
use std::sync::Mutex;

use rm_editor_bridge::{
    inspect_asset as bridge_inspect, list_examples as bridge_list_examples,
    list_recent as bridge_list_recent, AssetInfo, Edit, EditorSession, ExampleProject,
    ExportOutcome, ImportOutcome, InspectReport, PreviewFrame, RecentProject, RenderProfile,
    SessionState,
};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct EditorState {
    session: Mutex<Option<EditorSession>>,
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running RustMotion Studio editor");
}
