//! Tauri shell for the RustMotion Studio editor.
//!
//! Thin command wrappers only — all editor logic lives in
//! `rm-editor-bridge`, which is tested without a GUI. Commands
//! return `SessionState` so the frontend redraws from one shape.

use std::path::PathBuf;
use std::sync::Mutex;

use rm_character::InspectReport;
use rm_editor_bridge::{
    inspect_asset as bridge_inspect, list_examples as bridge_list_examples, Edit, EditorSession,
    ExampleProject, ExportOutcome, PreviewFrame, SessionState,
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
) -> Result<PreviewFrame, String> {
    with_session(&state, |s| {
        s.preview_frame(frame, force_fallback_adapter)
            .map_err(|e| e.to_string())
    })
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
            export_mp4,
            inspect_asset,
            list_examples,
        ])
        .run(tauri::generate_context!())
        .expect("error while running RustMotion Studio editor");
}
