//! Editor backend for RustMotion Studio (Phase 4).
//!
//! This crate is the whole editor brain, deliberately independent
//! of Tauri: open a project into an editable model, apply typed
//! edits with undo/redo, save atomically back to RON, render a
//! preview frame through the same rm-render + rm-compositor path
//! the CLI uses (so preview pixels == export pixels), inspect
//! character assets, and export MP4 through rm-encoding.
//!
//! The Tauri shell in `editor/src-tauri` is a thin command wrapper
//! over [`EditorSession`]; the React frontend talks to it through
//! those commands, or runs the same edit operations in-memory in
//! browser demo mode. All edit validation goes through
//! `Project::validate`, so the editor can never save a project the
//! CLI would reject.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use rm_character::Model;

/// Re-exported so the Tauri shell needs no direct rm-character
/// dependency for the inspect command's return type.
pub use rm_character::InspectReport;
use rm_compositor::{subtitles, Compositor};
use rm_core::{
    Camera, Color, Project, ProjectError, SubtitleStyle, Transform, CURRENT_FORMAT_VERSION,
    PROJECT_FILE_NAME,
};
use rm_render::{AdapterInfo, LoadedAssets, Renderer};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum EditorError {
    #[error("{0}")]
    Project(#[from] ProjectError),
    #[error("invalid edit: {0}")]
    Edit(String),
    #[error("no project is open")]
    NoProject,
    #[error("io error: {0}")]
    Io(String),
    #[error("preview render failed: {0}")]
    Render(String),
    #[error("export failed: {0}")]
    Export(String),
    #[error("asset error: {0}")]
    Asset(String),
}

fn io_err(context: &str, e: std::io::Error) -> EditorError {
    EditorError::Io(format!("{context}: {e}"))
}

/// Result of opening/validating a project: structural validation
/// plus asset checks (GLB clips, overlay images/fonts, audio
/// decode). Asset problems are reported, not fatal to opening —
/// the editor must open a broken project so the user can fix it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub objects: usize,
    pub characters: usize,
    pub actions: usize,
    pub audio_clips: usize,
    pub dialogue_lines: usize,
    pub subtitle_cues: usize,
    pub layers: usize,
}

/// Everything the frontend needs to redraw after any operation.
#[derive(Debug, Clone, Serialize)]
pub struct SessionState {
    pub project: Project,
    pub project_dir: String,
    pub project_file: String,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub validation: ValidationReport,
}

/// One preview frame as PNG bytes (base64 for the webview) plus
/// the adapter that rendered it — adapter honesty applies in the
/// editor too.
#[derive(Debug, Clone, Serialize)]
pub struct PreviewFrame {
    pub frame: u64,
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
    pub adapter: AdapterInfo,
}

/// Export progress, reported through a callback so the Tauri shell
/// can forward it as an event and tests can collect it.
#[derive(Debug, Clone, Serialize)]
pub struct ExportProgress {
    /// "audio" | "render" | "encode" | "validate" | "done"
    pub stage: String,
    pub frame: u64,
    pub total_frames: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportOutcome {
    pub output: String,
    pub quality: String,
    pub adapter: AdapterInfo,
    pub probe: rm_encoding::ProbeReport,
    pub validation_failures: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExampleProject {
    pub name: String,
    pub path: String,
}

/// One typed edit. Serialized as JSON with a `type` tag; the
/// frontend sends exactly this shape to the Tauri command, and the
/// demo-mode TypeScript implementation mirrors it operation for
/// operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Edit {
    MoveAction {
        index: usize,
        start_frame: u64,
    },
    TrimAction {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    SetAction {
        index: usize,
        clip: String,
        speed: f32,
        blend_in_frames: u64,
        loop_mode: rm_animation::LoopMode,
    },
    SplitAction {
        index: usize,
        at_frame: u64,
    },
    DuplicateAction {
        index: usize,
    },
    DeleteAction {
        index: usize,
    },
    MoveAudio {
        index: usize,
        start_frame: u64,
    },
    TrimAudio {
        index: usize,
        start_frame: u64,
        duration_frames: Option<u64>,
    },
    SetAudio {
        index: usize,
        gain_db: f32,
        fade_in_frames: u64,
        fade_out_frames: u64,
    },
    SplitAudio {
        index: usize,
        at_frame: u64,
    },
    DuplicateAudio {
        index: usize,
    },
    DeleteAudio {
        index: usize,
    },
    MoveDialogue {
        index: usize,
        start_frame: u64,
    },
    TrimDialogue {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    EditDialogue {
        index: usize,
        text: String,
        language: String,
        emotion: Option<String>,
    },
    DuplicateDialogue {
        index: usize,
    },
    DeleteDialogue {
        index: usize,
    },
    MoveCue {
        index: usize,
        start_frame: u64,
    },
    TrimCue {
        index: usize,
        start_frame: u64,
        end_frame: u64,
    },
    EditCueText {
        index: usize,
        text: String,
    },
    DuplicateCue {
        index: usize,
    },
    DeleteCue {
        index: usize,
    },
    MoveLayer {
        index: usize,
        start_frame: u64,
    },
    TrimLayer {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    SetLayer {
        index: usize,
        opacity: f32,
        position_x: f32,
        position_y: f32,
    },
    SplitLayer {
        index: usize,
        at_frame: u64,
    },
    DuplicateLayer {
        index: usize,
    },
    DeleteLayer {
        index: usize,
    },
    SetObjectTransform {
        id: String,
        transform: Transform,
    },
    SetObjectColor {
        id: String,
        color: Color,
    },
    SetCharacterTransform {
        id: String,
        transform: Transform,
        root_motion: bool,
    },
    SetCamera {
        camera: Camera,
    },
    SetSubtitleStyle {
        style: SubtitleStyle,
    },
    SetProjectSettings {
        name: String,
        width: u32,
        height: u32,
        fps: u32,
        duration_frames: u64,
    },
}

const HISTORY_CAP: usize = 100;

/// An open project plus edit history and render caches. Caches
/// (character models, compositor, renderer) are invalidated on
/// every edit so a preview never shows a stale scene; the renderer
/// itself is created lazily on first preview and reused.
pub struct EditorSession {
    project: Project,
    project_dir: PathBuf,
    project_file: PathBuf,
    dirty: bool,
    undo_stack: Vec<Project>,
    redo_stack: Vec<Project>,
    validation: ValidationReport,
    renderer: Option<Renderer>,
    force_fallback_adapter: bool,
    assets: Option<LoadedAssets>,
    compositor: Option<Option<Compositor>>,
}

impl EditorSession {
    /// Open a project directory (or `.ron` file). Structural
    /// parse/validation errors are fatal; asset problems land in
    /// the validation report so the project still opens.
    pub fn open(path: &Path) -> Result<EditorSession, EditorError> {
        let (project, file) = Project::load(path)?;
        let project_dir = file
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let validation = validate_assets(&project, &project_dir);
        Ok(EditorSession {
            project,
            project_dir,
            project_file: file,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            validation,
            renderer: None,
            force_fallback_adapter: false,
            assets: None,
            compositor: None,
        })
    }

    /// Create a new project (spinning-cube scaffold, same shape as
    /// `rustmotion new`) in `dir` and open it. Refuses a non-empty
    /// directory.
    pub fn create(dir: &Path, name: &str) -> Result<EditorSession, EditorError> {
        if dir.exists() {
            let mut entries = std::fs::read_dir(dir)
                .map_err(|e| io_err(&format!("cannot read {}", dir.display()), e))?;
            if entries.next().is_some() {
                return Err(EditorError::Edit(format!(
                    "{} already exists and is not empty",
                    dir.display()
                )));
            }
        }
        std::fs::create_dir_all(dir)
            .map_err(|e| io_err(&format!("cannot create {}", dir.display()), e))?;
        let project = scaffold_project(name);
        project.validate()?;
        let file = dir.join(PROJECT_FILE_NAME);
        atomic_write(&file, project.to_ron()?.as_bytes())?;
        EditorSession::open(dir)
    }

    pub fn state(&self) -> SessionState {
        SessionState {
            project: self.project.clone(),
            project_dir: self.project_dir.display().to_string(),
            project_file: self.project_file.display().to_string(),
            dirty: self.dirty,
            can_undo: !self.undo_stack.is_empty(),
            can_redo: !self.redo_stack.is_empty(),
            validation: self.validation.clone(),
        }
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Re-run structural + asset validation on the current model.
    pub fn validate(&mut self) -> ValidationReport {
        self.validation = match self.project.validate() {
            Ok(()) => validate_assets(&self.project, &self.project_dir),
            Err(e) => {
                let mut report = validate_assets(&self.project, &self.project_dir);
                report.valid = false;
                report.errors.insert(0, e.to_string());
                report
            }
        };
        self.validation.clone()
    }

    /// Apply one edit. The edit is applied to a clone and only
    /// committed if the result passes `Project::validate`; a
    /// rejected edit leaves the session untouched.
    pub fn apply(&mut self, edit: &Edit) -> Result<SessionState, EditorError> {
        let mut next = self.project.clone();
        apply_edit(&mut next, edit)?;
        next.validate()
            .map_err(|e| EditorError::Edit(e.to_string()))?;
        self.undo_stack.push(self.project.clone());
        if self.undo_stack.len() > HISTORY_CAP {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.project = next;
        self.after_model_change();
        Ok(self.state())
    }

    /// Apply a batch of edits atomically: all edits land on a
    /// clone, the result is validated once, and only then is it
    /// committed as a single undo step. Any failure leaves the
    /// session untouched.
    pub fn apply_batch(&mut self, edits: &[Edit]) -> Result<SessionState, EditorError> {
        if edits.is_empty() {
            return Err(EditorError::Edit("edit batch is empty".into()));
        }
        let mut next = self.project.clone();
        for edit in edits {
            apply_edit(&mut next, edit)?;
        }
        next.validate()
            .map_err(|e| EditorError::Edit(e.to_string()))?;
        self.undo_stack.push(self.project.clone());
        if self.undo_stack.len() > HISTORY_CAP {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.project = next;
        self.after_model_change();
        Ok(self.state())
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn project_dir(&self) -> &Path {
        &self.project_dir
    }

    pub fn project_file(&self) -> &Path {
        &self.project_file
    }

    pub fn undo(&mut self) -> Result<SessionState, EditorError> {
        let Some(previous) = self.undo_stack.pop() else {
            return Err(EditorError::Edit("nothing to undo".into()));
        };
        self.redo_stack.push(self.project.clone());
        self.project = previous;
        self.after_model_change();
        Ok(self.state())
    }

    pub fn redo(&mut self) -> Result<SessionState, EditorError> {
        let Some(next) = self.redo_stack.pop() else {
            return Err(EditorError::Edit("nothing to redo".into()));
        };
        self.undo_stack.push(self.project.clone());
        self.project = next;
        self.after_model_change();
        Ok(self.state())
    }

    fn after_model_change(&mut self) {
        self.dirty = true;
        self.assets = None;
        self.compositor = None;
        self.validation = validate_assets(&self.project, &self.project_dir);
    }

    /// Save back to the opened project file, atomically (write to
    /// a sibling temp file, then rename over the original).
    pub fn save(&mut self) -> Result<SessionState, EditorError> {
        self.project.validate()?;
        let text = self.project.to_ron()?;
        atomic_write(&self.project_file, text.as_bytes())?;
        self.dirty = false;
        Ok(self.state())
    }

    /// Save into another directory (created if needed) and switch
    /// the session to it. Assets are NOT copied — documented in
    /// docs/EDITOR.md; the validation report will flag missing
    /// asset files in the new location.
    pub fn save_as(&mut self, dir: &Path) -> Result<SessionState, EditorError> {
        std::fs::create_dir_all(dir)
            .map_err(|e| io_err(&format!("cannot create {}", dir.display()), e))?;
        self.project.validate()?;
        let file = dir.join(PROJECT_FILE_NAME);
        atomic_write(&file, self.project.to_ron()?.as_bytes())?;
        self.project_dir = dir.to_path_buf();
        self.project_file = file;
        self.dirty = false;
        self.assets = None;
        self.compositor = None;
        self.validation = validate_assets(&self.project, &self.project_dir);
        Ok(self.state())
    }

    /// Render one exact frame through rm-render + rm-compositor —
    /// the same path as `rustmotion preview`, so what the editor
    /// shows is what export produces.
    pub fn preview_frame(
        &mut self,
        frame: u64,
        force_fallback_adapter: bool,
    ) -> Result<PreviewFrame, EditorError> {
        if frame >= self.project.duration_frames {
            return Err(EditorError::Edit(format!(
                "frame {frame} is outside the project ({} frames)",
                self.project.duration_frames
            )));
        }
        if self.renderer.is_none() || self.force_fallback_adapter != force_fallback_adapter {
            self.renderer = Some(
                Renderer::new(force_fallback_adapter)
                    .map_err(|e| EditorError::Render(e.to_string()))?,
            );
            self.force_fallback_adapter = force_fallback_adapter;
        }
        if self.assets.is_none() {
            self.assets = Some(
                LoadedAssets::load(&self.project, &self.project_dir)
                    .map_err(|e| EditorError::Asset(e.to_string()))?,
            );
        }
        if self.compositor.is_none() {
            self.compositor = Some(if Compositor::has_overlays(&self.project) {
                Some(
                    Compositor::new(&self.project, &self.project_dir)
                        .map_err(|e| EditorError::Asset(e.to_string()))?,
                )
            } else {
                None
            });
        }
        let renderer = self
            .renderer
            .as_ref()
            .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?;
        let assets = self
            .assets
            .as_ref()
            .ok_or_else(|| EditorError::Asset("assets unavailable".into()))?;
        let mut rendered = renderer
            .render_frame_with_assets(
                &self.project,
                assets,
                frame,
                self.project.width,
                self.project.height,
            )
            .map_err(|e| EditorError::Render(e.to_string()))?;
        if let Some(Some(compositor)) = self.compositor.as_mut() {
            compositor.apply(
                &mut rendered.rgba,
                rendered.width,
                rendered.height,
                &self.project,
                frame,
            );
        }
        let png = encode_png(&rendered.rgba, rendered.width, rendered.height)?;
        Ok(PreviewFrame {
            frame,
            width: rendered.width,
            height: rendered.height,
            png_base64: base64_encode(&png),
            adapter: renderer.adapter_info().clone(),
        })
    }

    /// Export the whole project to MP4: mix audio first (missing
    /// voice files fail before rendering), render every frame to a
    /// temp directory, encode + ffprobe-validate via rm-encoding.
    pub fn export_mp4(
        &mut self,
        output: &Path,
        quality: &str,
        force_fallback_adapter: bool,
        progress: &mut dyn FnMut(ExportProgress),
    ) -> Result<ExportOutcome, EditorError> {
        let quality =
            rm_encoding::Quality::parse(quality).map_err(|e| EditorError::Export(e.to_string()))?;
        rm_encoding::ffmpeg_version().map_err(|e| EditorError::Export(e.to_string()))?;
        let total = self.project.duration_frames;
        let report = |stage: &str, frame: u64, message: String| ExportProgress {
            stage: stage.to_string(),
            frame,
            total_frames: total,
            message,
        };

        let frames_dir = std::env::temp_dir().join(format!(
            "rustmotion-editor-export-{}-{}",
            std::process::id(),
            self.project
                .name
                .replace(|c: char| !c.is_ascii_alphanumeric(), "-")
        ));
        std::fs::create_dir_all(&frames_dir)
            .map_err(|e| io_err(&format!("cannot create {}", frames_dir.display()), e))?;
        let result = self.export_inner(
            output,
            quality,
            force_fallback_adapter,
            &frames_dir,
            progress,
            &report,
        );
        let _ = std::fs::remove_dir_all(&frames_dir);
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn export_inner(
        &mut self,
        output: &Path,
        quality: rm_encoding::Quality,
        force_fallback_adapter: bool,
        frames_dir: &Path,
        progress: &mut dyn FnMut(ExportProgress),
        report: &dyn Fn(&str, u64, String) -> ExportProgress,
    ) -> Result<ExportOutcome, EditorError> {
        progress(report("audio", 0, "mixing audio".into()));
        let mix = rm_audio::mix_project(&self.project, &self.project_dir)
            .map_err(|e| EditorError::Export(e.to_string()))?;
        let mix_path = frames_dir.join("mix.wav");
        rm_audio::write_wav(
            &mix_path,
            &mix.samples,
            rm_audio::MIX_SAMPLE_RATE,
            rm_audio::MIX_CHANNELS,
        )
        .map_err(|e| EditorError::Export(e.to_string()))?;

        let cues = subtitles::cues_from_project(&self.project);
        let srt_path = if cues.is_empty() {
            None
        } else {
            let path = frames_dir.join("subtitles.srt");
            std::fs::write(&path, subtitles::to_srt(&cues))
                .map_err(|e| io_err("cannot write subtitles.srt", e))?;
            Some(path)
        };

        if self.assets.is_none() {
            self.assets = Some(
                LoadedAssets::load(&self.project, &self.project_dir)
                    .map_err(|e| EditorError::Asset(e.to_string()))?,
            );
        }
        if self.compositor.is_none() {
            self.compositor = Some(if Compositor::has_overlays(&self.project) {
                Some(
                    Compositor::new(&self.project, &self.project_dir)
                        .map_err(|e| EditorError::Asset(e.to_string()))?,
                )
            } else {
                None
            });
        }
        if self.renderer.is_none() || self.force_fallback_adapter != force_fallback_adapter {
            self.renderer = Some(
                Renderer::new(force_fallback_adapter)
                    .map_err(|e| EditorError::Render(e.to_string()))?,
            );
            self.force_fallback_adapter = force_fallback_adapter;
        }
        let adapter = self
            .renderer
            .as_ref()
            .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?
            .adapter_info()
            .clone();

        for frame in 0..self.project.duration_frames {
            progress(report(
                "render",
                frame,
                format!(
                    "rendering frame {frame} of {}",
                    self.project.duration_frames
                ),
            ));
            let renderer = self
                .renderer
                .as_ref()
                .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?;
            let assets = self
                .assets
                .as_ref()
                .ok_or_else(|| EditorError::Asset("assets unavailable".into()))?;
            let mut rendered = renderer
                .render_frame_with_assets(
                    &self.project,
                    assets,
                    frame,
                    self.project.width,
                    self.project.height,
                )
                .map_err(|e| EditorError::Render(e.to_string()))?;
            if let Some(Some(compositor)) = self.compositor.as_mut() {
                compositor.apply(
                    &mut rendered.rgba,
                    rendered.width,
                    rendered.height,
                    &self.project,
                    frame,
                );
            }
            rendered
                .save_png(&frames_dir.join(format!("frame_{frame:06}.png")))
                .map_err(|e| EditorError::Export(e.to_string()))?;
        }

        progress(report(
            "encode",
            self.project.duration_frames,
            "encoding MP4".into(),
        ));
        if let Some(parent) = output.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| io_err(&format!("cannot create {}", parent.display()), e))?;
            }
        }
        let probe = rm_encoding::encode_mp4(&rm_encoding::EncodeRequest {
            frames_dir: frames_dir.to_path_buf(),
            start_frame: 0,
            frame_count: self.project.duration_frames,
            fps: self.project.fps,
            audio_wav: Some(mix_path),
            subtitles_srt: srt_path,
            output: output.to_path_buf(),
            quality,
            threads: 4,
        })
        .map_err(|e| EditorError::Export(e.to_string()))?;

        progress(report(
            "validate",
            self.project.duration_frames,
            "validating MP4".into(),
        ));
        let expected_duration = self.project.duration_frames as f64 / self.project.fps as f64;
        let validation_failures = rm_encoding::validate_report(
            &probe,
            self.project.width,
            self.project.height,
            self.project.fps,
            expected_duration,
            true,
        );
        progress(report(
            "done",
            self.project.duration_frames,
            "export complete".into(),
        ));
        Ok(ExportOutcome {
            output: output.display().to_string(),
            quality: format!("{quality:?}"),
            adapter,
            probe,
            validation_failures,
        })
    }
}

/// Inspect a GLB/glTF asset (joints, clips, meshes) — the same
/// manifest as `rustmotion inspect`.
pub fn inspect_asset(path: &Path) -> Result<InspectReport, EditorError> {
    let model = Model::load(path).map_err(|e| EditorError::Asset(e.to_string()))?;
    Ok(model.inspect())
}

/// List example projects under a root directory (subdirectories
/// containing `project.ron`), sorted by name.
pub fn list_examples(root: &Path) -> Result<Vec<ExampleProject>, EditorError> {
    let mut examples = Vec::new();
    let entries = std::fs::read_dir(root)
        .map_err(|e| io_err(&format!("cannot read {}", root.display()), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| io_err("cannot read directory entry", e))?;
        let path = entry.path();
        if path.is_dir() && path.join(PROJECT_FILE_NAME).is_file() {
            examples.push(ExampleProject {
                name: entry.file_name().to_string_lossy().into_owned(),
                path: path.display().to_string(),
            });
        }
    }
    examples.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(examples)
}

fn validate_assets(project: &Project, project_dir: &Path) -> ValidationReport {
    let mut report = ValidationReport {
        valid: true,
        errors: Vec::new(),
        warnings: Vec::new(),
        objects: project.objects.len(),
        characters: project.characters.len(),
        actions: project.actions.len(),
        audio_clips: project.audio_clips.len(),
        dialogue_lines: project.dialogue.len(),
        subtitle_cues: subtitles::cues_from_project(project).len(),
        layers: project.layers.len(),
    };
    if let Err(e) = LoadedAssets::load(project, project_dir) {
        report.valid = false;
        report.errors.push(e.to_string());
    }
    if Compositor::has_overlays(project) {
        if let Err(e) = Compositor::new(project, project_dir) {
            report.valid = false;
            report.errors.push(e.to_string());
        }
    }
    if let Err(e) = rm_audio::prepare_project_mix(project, project_dir) {
        report.valid = false;
        report.errors.push(e.to_string());
    }
    report
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), EditorError> {
    let tmp = path.with_extension("ron.tmp");
    std::fs::write(&tmp, bytes)
        .map_err(|e| io_err(&format!("cannot write {}", tmp.display()), e))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| io_err(&format!("cannot replace {}", path.display()), e))?;
    Ok(())
}

fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, EditorError> {
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| EditorError::Render("preview buffer size mismatch".into()))?;
    let mut bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Png,
    )
    .map_err(|e| EditorError::Render(format!("cannot encode preview PNG: {e}")))?;
    Ok(bytes)
}

/// Standard base64 (RFC 4648, padded). Small enough to own rather
/// than add a dependency for one webview data URL.
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn scaffold_project(name: &str) -> Project {
    use rm_animation::{Easing, LoopMode};
    use rm_core::{
        AnimatedProperty, AnimationTrack, Camera, Color, Lights, Material, PrimitiveKind,
        SceneObject, Transform, Vec3, Vec3Keyframe,
    };
    Project {
        format_version: CURRENT_FORMAT_VERSION,
        name: if name.trim().is_empty() {
            "my-film".to_string()
        } else {
            name.to_string()
        },
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 60,
        background: Color::new(0.015, 0.025, 0.06, 1.0),
        camera: Camera {
            position: Vec3::new(0.0, 1.4, 4.2),
            look_at: Vec3::new(0.0, 0.1, 0.0),
            ..Camera::default()
        },
        lights: Lights::default(),
        objects: vec![
            SceneObject {
                id: "ground".into(),
                kind: PrimitiveKind::Plane,
                transform: Transform {
                    position: Vec3::new(0.0, -0.75, 0.0),
                    rotation_euler_deg: Vec3::ZERO,
                    scale: Vec3::new(14.0, 1.0, 14.0),
                },
                material: Material {
                    base_color: Color::new(0.10, 0.14, 0.12, 1.0),
                },
            },
            SceneObject {
                id: "cube".into(),
                kind: PrimitiveKind::Cube,
                transform: Transform {
                    position: Vec3::ZERO,
                    rotation_euler_deg: Vec3::new(18.0, 0.0, 0.0),
                    scale: Vec3::new(1.25, 1.25, 1.25),
                },
                material: Material {
                    base_color: Color::new(0.85, 0.30, 0.05, 1.0),
                },
            },
        ],
        tracks: vec![AnimationTrack {
            target: "cube".into(),
            property: AnimatedProperty::RotationEulerDeg,
            loop_mode: LoopMode::Once,
            keys: vec![
                Vec3Keyframe {
                    time: 0.0,
                    value: Vec3::new(18.0, 0.0, 0.0),
                    easing: Easing::Linear,
                },
                Vec3Keyframe {
                    time: 2.0,
                    value: Vec3::new(18.0, 360.0, 0.0),
                    easing: Easing::Linear,
                },
            ],
        }],
        characters: Vec::new(),
        actions: Vec::new(),
        camera_track: None,
        audio_clips: Vec::new(),
        dialogue: Vec::new(),
        subtitle_cues: Vec::new(),
        subtitle_style: None,
        layers: Vec::new(),
        transitions: Vec::new(),
    }
}

fn get_mut<'a, T>(items: &'a mut [T], index: usize, what: &str) -> Result<&'a mut T, EditorError> {
    let len = items.len();
    items.get_mut(index).ok_or_else(|| {
        EditorError::Edit(format!("{what} index {index} out of range ({len} items)"))
    })
}

fn check_index(len: usize, index: usize, what: &str) -> Result<(), EditorError> {
    if index >= len {
        return Err(EditorError::Edit(format!(
            "{what} index {index} out of range ({len} items)"
        )));
    }
    Ok(())
}

/// Shift word timings by a frame delta, saturating at 0. Moving a
/// dialogue line moves its karaoke words with it.
fn shift_words(words: &mut [rm_core::WordTiming], delta: i64) {
    for word in words.iter_mut() {
        word.start_frame = (word.start_frame as i64 + delta).max(0) as u64;
        word.end_frame = (word.end_frame as i64 + delta).max(0) as u64;
    }
}

fn apply_edit(project: &mut Project, edit: &Edit) -> Result<(), EditorError> {
    match edit {
        Edit::MoveAction { index, start_frame } => {
            get_mut(&mut project.actions, *index, "action")?.start_frame = *start_frame;
        }
        Edit::TrimAction {
            index,
            start_frame,
            duration_frames,
        } => {
            let action = get_mut(&mut project.actions, *index, "action")?;
            action.start_frame = *start_frame;
            action.duration_frames = *duration_frames;
        }
        Edit::SetAction {
            index,
            clip,
            speed,
            blend_in_frames,
            loop_mode,
        } => {
            let action = get_mut(&mut project.actions, *index, "action")?;
            action.clip = clip.clone();
            action.speed = *speed;
            action.blend_in_frames = *blend_in_frames;
            action.loop_mode = *loop_mode;
        }
        Edit::SplitAction { index, at_frame } => {
            check_index(project.actions.len(), *index, "action")?;
            let action = project.actions[*index].clone();
            if *at_frame <= action.start_frame || *at_frame >= action.end_frame() {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside action {}..{}",
                    action.start_frame,
                    action.end_frame()
                )));
            }
            let mut second = action.clone();
            second.start_frame = *at_frame;
            second.duration_frames = action.end_frame() - at_frame;
            second.blend_in_frames = 0;
            project.actions[*index].duration_frames = at_frame - action.start_frame;
            project.actions.insert(index + 1, second);
        }
        Edit::DuplicateAction { index } => {
            check_index(project.actions.len(), *index, "action")?;
            let mut copy = project.actions[*index].clone();
            copy.start_frame = copy.end_frame();
            copy.blend_in_frames = 0;
            project.actions.insert(index + 1, copy);
        }
        Edit::DeleteAction { index } => {
            check_index(project.actions.len(), *index, "action")?;
            project.actions.remove(*index);
        }
        Edit::MoveAudio { index, start_frame } => {
            get_mut(&mut project.audio_clips, *index, "audio clip")?.start_frame = *start_frame;
        }
        Edit::TrimAudio {
            index,
            start_frame,
            duration_frames,
        } => {
            let clip = get_mut(&mut project.audio_clips, *index, "audio clip")?;
            clip.start_frame = *start_frame;
            clip.duration_frames = *duration_frames;
        }
        Edit::SetAudio {
            index,
            gain_db,
            fade_in_frames,
            fade_out_frames,
        } => {
            let clip = get_mut(&mut project.audio_clips, *index, "audio clip")?;
            clip.gain_db = *gain_db;
            clip.fade_in_frames = *fade_in_frames;
            clip.fade_out_frames = *fade_out_frames;
        }
        Edit::SplitAudio { index, at_frame } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            let clip = project.audio_clips[*index].clone();
            let duration = clip.duration_frames.ok_or_else(|| {
                EditorError::Edit(
                    "cannot split an audio clip with implicit duration; set duration first".into(),
                )
            })?;
            let end = clip.start_frame + duration;
            if *at_frame <= clip.start_frame || *at_frame >= end {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside audio clip {}..{end}",
                    clip.start_frame
                )));
            }
            let mut second = clip.clone();
            second.id = unique_id(&format!("{}-b", clip.id), project);
            second.start_frame = *at_frame;
            second.duration_frames = Some(end - at_frame);
            second.trim_start_seconds +=
                (*at_frame - clip.start_frame) as f64 / project.fps.max(1) as f64;
            second.fade_in_frames = 0;
            project.audio_clips[*index].duration_frames = Some(at_frame - clip.start_frame);
            project.audio_clips[*index].fade_out_frames = 0;
            project.audio_clips.insert(index + 1, second);
        }
        Edit::DuplicateAudio { index } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            let mut copy = project.audio_clips[*index].clone();
            copy.id = unique_id(&format!("{}-copy", copy.id), project);
            if let Some(duration) = copy.duration_frames {
                copy.start_frame += duration;
            }
            project.audio_clips.insert(index + 1, copy);
        }
        Edit::DeleteAudio { index } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            project.audio_clips.remove(*index);
        }
        Edit::MoveDialogue { index, start_frame } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            let delta = *start_frame as i64 - line.start_frame as i64;
            line.start_frame = *start_frame;
            shift_words(&mut line.words, delta);
        }
        Edit::TrimDialogue {
            index,
            start_frame,
            duration_frames,
        } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            let delta = *start_frame as i64 - line.start_frame as i64;
            line.start_frame = *start_frame;
            line.duration_frames = *duration_frames;
            shift_words(&mut line.words, delta);
            let end = line.end_frame();
            line.words
                .retain(|w| w.start_frame >= line.start_frame && w.end_frame <= end);
        }
        Edit::EditDialogue {
            index,
            text,
            language,
            emotion,
        } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            line.text = text.clone();
            line.language = language.clone();
            line.emotion = emotion.clone();
        }
        Edit::DuplicateDialogue { index } => {
            check_index(project.dialogue.len(), *index, "dialogue line")?;
            let mut copy = project.dialogue[*index].clone();
            let delta = copy.duration_frames as i64;
            copy.start_frame += copy.duration_frames;
            shift_words(&mut copy.words, delta);
            project.dialogue.insert(index + 1, copy);
        }
        Edit::DeleteDialogue { index } => {
            check_index(project.dialogue.len(), *index, "dialogue line")?;
            project.dialogue.remove(*index);
        }
        Edit::MoveCue { index, start_frame } => {
            let cue = get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?;
            let delta = *start_frame as i64 - cue.start_frame as i64;
            cue.start_frame = *start_frame;
            cue.end_frame = (cue.end_frame as i64 + delta).max(0) as u64;
            shift_words(&mut cue.words, delta);
        }
        Edit::TrimCue {
            index,
            start_frame,
            end_frame,
        } => {
            let cue = get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?;
            let delta = *start_frame as i64 - cue.start_frame as i64;
            cue.start_frame = *start_frame;
            cue.end_frame = *end_frame;
            shift_words(&mut cue.words, delta);
        }
        Edit::EditCueText { index, text } => {
            get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?.text = text.clone();
        }
        Edit::DuplicateCue { index } => {
            check_index(project.subtitle_cues.len(), *index, "subtitle cue")?;
            let mut copy = project.subtitle_cues[*index].clone();
            let delta = (copy.end_frame - copy.start_frame) as i64;
            copy.start_frame = copy.end_frame;
            copy.end_frame = (copy.end_frame as i64 + delta).max(0) as u64;
            shift_words(&mut copy.words, delta);
            project.subtitle_cues.insert(index + 1, copy);
        }
        Edit::DeleteCue { index } => {
            check_index(project.subtitle_cues.len(), *index, "subtitle cue")?;
            project.subtitle_cues.remove(*index);
        }
        Edit::MoveLayer { index, start_frame } => {
            get_mut(&mut project.layers, *index, "layer")?.start_frame = *start_frame;
        }
        Edit::TrimLayer {
            index,
            start_frame,
            duration_frames,
        } => {
            let layer = get_mut(&mut project.layers, *index, "layer")?;
            layer.start_frame = *start_frame;
            layer.duration_frames = *duration_frames;
        }
        Edit::SetLayer {
            index,
            opacity,
            position_x,
            position_y,
        } => {
            let layer = get_mut(&mut project.layers, *index, "layer")?;
            layer.opacity = *opacity;
            layer.position = rm_core::Vec2::new(*position_x, *position_y);
        }
        Edit::SplitLayer { index, at_frame } => {
            check_index(project.layers.len(), *index, "layer")?;
            let layer = project.layers[*index].clone();
            if *at_frame <= layer.start_frame || *at_frame >= layer.end_frame() {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside layer {}..{}",
                    layer.start_frame,
                    layer.end_frame()
                )));
            }
            let mut second = layer.clone();
            second.id = unique_id(&format!("{}-b", layer.id), project);
            second.start_frame = *at_frame;
            second.duration_frames = layer.end_frame() - at_frame;
            second.fade_in_frames = 0;
            project.layers[*index].duration_frames = at_frame - layer.start_frame;
            project.layers[*index].fade_out_frames = 0;
            project.layers.insert(index + 1, second);
        }
        Edit::DuplicateLayer { index } => {
            check_index(project.layers.len(), *index, "layer")?;
            let mut copy = project.layers[*index].clone();
            copy.id = unique_id(&format!("{}-copy", copy.id), project);
            copy.start_frame = copy.end_frame();
            project.layers.insert(index + 1, copy);
        }
        Edit::DeleteLayer { index } => {
            check_index(project.layers.len(), *index, "layer")?;
            project.layers.remove(*index);
        }
        Edit::SetObjectTransform { id, transform } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.transform = *transform;
        }
        Edit::SetObjectColor { id, color } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.material.base_color = *color;
        }
        Edit::SetCharacterTransform {
            id,
            transform,
            root_motion,
        } => {
            let character = project
                .characters
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown character '{id}'")))?;
            character.transform = *transform;
            character.root_motion = *root_motion;
        }
        Edit::SetCamera { camera } => {
            project.camera = camera.clone();
        }
        Edit::SetSubtitleStyle { style } => {
            if project.format_version < 3 {
                project.format_version = 3;
            }
            project.subtitle_style = Some(style.clone());
        }
        Edit::SetProjectSettings {
            name,
            width,
            height,
            fps,
            duration_frames,
        } => {
            project.name = name.clone();
            project.width = *width;
            project.height = *height;
            project.fps = *fps;
            project.duration_frames = *duration_frames;
        }
    }
    Ok(())
}

fn unique_id(base: &str, project: &Project) -> String {
    let taken = |id: &str| {
        project.audio_clips.iter().any(|c| c.id == id)
            || project.layers.iter().any(|l| l.id == id)
            || project.objects.iter().any(|o| o.id == id)
            || project.characters.iter().any(|c| c.id == id)
    };
    if !taken(base) {
        return base.to_string();
    }
    for n in 2.. {
        let candidate = format!("{base}-{n}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    unreachable!("infinite id space")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn examples_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../projects/examples")
    }

    fn open_fox() -> EditorSession {
        EditorSession::open(&examples_root().join("fox-dialogue"))
            .expect("fox-dialogue example opens")
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rustmotion-bridge-test-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn open_fox_dialogue_reports_valid() {
        let session = open_fox();
        let state = session.state();
        assert_eq!(state.project.name, "fox-dialogue");
        assert!(state.validation.valid, "{:?}", state.validation.errors);
        assert_eq!(state.validation.dialogue_lines, 4);
        assert_eq!(state.validation.actions, 4);
        assert!(!state.dirty);
        assert!(!state.can_undo);
    }

    #[test]
    fn edit_save_reopen_roundtrip_preserves_everything_else() {
        let mut session = open_fox();
        let before = session.project().clone();
        session
            .apply(&Edit::MoveDialogue {
                index: 0,
                start_frame: 30,
            })
            .expect("move dialogue");
        session
            .apply(&Edit::EditDialogue {
                index: 1,
                text: "ক্ষমা করো, দেরি হয়ে গেল।".into(),
                language: "bn".into(),
                emotion: Some("apologetic".into()),
            })
            .expect("edit dialogue text");
        session
            .apply(&Edit::TrimAction {
                index: 3,
                start_frame: 280,
                duration_frames: 70,
            })
            .expect("trim action");
        assert!(session.is_dirty());

        let dir = temp_dir("roundtrip");
        session.save_as(&dir).expect("save as");
        assert!(!session.is_dirty());

        let reopened = EditorSession::open(&dir).expect("reopen saved project");
        let after = reopened.project();
        // Edits landed.
        assert_eq!(after.dialogue[0].start_frame, 30);
        // Karaoke words shifted with the line (+6 frames).
        assert_eq!(after.dialogue[0].words[0].start_frame, 30);
        assert_eq!(after.dialogue[1].text, "ক্ষমা করো, দেরি হয়ে গেল।");
        assert_eq!(after.actions[3].duration_frames, 70);
        // Everything else preserved.
        assert_eq!(after.characters, before.characters);
        assert_eq!(after.objects, before.objects);
        assert_eq!(after.audio_clips, before.audio_clips);
        assert_eq!(after.layers, before.layers);
        assert_eq!(after.camera_track, before.camera_track);
        assert_eq!(after.subtitle_style, before.subtitle_style);
        assert_eq!(after.dialogue[2], before.dialogue[2]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn undo_redo_walk_the_history() {
        let mut session = open_fox();
        let original_start = session.project().dialogue[0].start_frame;
        session
            .apply(&Edit::MoveDialogue {
                index: 0,
                start_frame: original_start + 12,
            })
            .expect("move");
        assert!(session.state().can_undo);
        session.undo().expect("undo");
        assert_eq!(session.project().dialogue[0].start_frame, original_start);
        assert!(session.state().can_redo);
        session.redo().expect("redo");
        assert_eq!(
            session.project().dialogue[0].start_frame,
            original_start + 12
        );
        session.undo().expect("undo again");
        assert!(session.undo().is_err(), "history exhausted");
    }

    #[test]
    fn invalid_edits_are_rejected_without_touching_the_model() {
        let mut session = open_fox();
        let before = session.project().clone();
        // Overlap Walk into Survey beyond its blend: validation rejects.
        assert!(session
            .apply(&Edit::MoveAction {
                index: 1,
                start_frame: 5,
            })
            .is_err());
        // Empty dialogue text rejected.
        assert!(session
            .apply(&Edit::EditDialogue {
                index: 0,
                text: String::new(),
                language: "bn".into(),
                emotion: None,
            })
            .is_err());
        // Out-of-range index rejected.
        assert!(session.apply(&Edit::DeleteAction { index: 99 }).is_err());
        assert_eq!(session.project(), &before);
        assert!(!session.is_dirty());
    }

    #[test]
    fn split_duplicate_delete_actions() {
        let mut session = open_fox();
        // Walk action is 35..200; split at 100.
        session
            .apply(&Edit::SplitAction {
                index: 1,
                at_frame: 100,
            })
            .expect("split walk");
        assert_eq!(session.project().actions.len(), 5);
        assert_eq!(session.project().actions[1].duration_frames, 65);
        assert_eq!(session.project().actions[2].start_frame, 100);
        assert_eq!(session.project().actions[2].duration_frames, 100);
        session
            .apply(&Edit::DeleteAction { index: 2 })
            .expect("delete split half");
        assert_eq!(session.project().actions.len(), 4);
        // Split outside the clip is an error.
        assert!(session
            .apply(&Edit::SplitAction {
                index: 0,
                at_frame: 300,
            })
            .is_err());
    }

    #[test]
    fn create_scaffold_opens_and_validates() {
        let dir = temp_dir("create").join("my-film");
        let session = EditorSession::create(&dir, "my-film").expect("create");
        assert_eq!(session.project().name, "my-film");
        assert!(session.state().validation.valid);
        assert!(EditorSession::create(&dir, "again").is_err());
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn list_examples_finds_the_three_projects() {
        let examples = list_examples(&examples_root()).expect("list examples");
        let names: Vec<&str> = examples.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["character-walk", "fox-dialogue", "spinning-cube"]);
    }

    #[test]
    fn inspect_fox_asset() {
        let report = inspect_asset(&examples_root().join("fox-dialogue/assets/Fox.glb"))
            .expect("inspect fox");
        assert_eq!(report.joints.len(), 24);
        assert!(report.clips.iter().any(|c| c.name == "Walk"));
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn edit_json_shape_matches_frontend_contract() {
        let edit: Edit =
            serde_json::from_str(r#"{"type":"moveDialogue","index":0,"start_frame":30}"#)
                .expect("frontend edit JSON parses");
        assert!(matches!(
            edit,
            Edit::MoveDialogue {
                index: 0,
                start_frame: 30
            }
        ));
    }

    /// Real preview render through wgpu. Ignored by default because
    /// it needs a Vulkan adapter; CI's editor job runs it with
    /// lavapipe installed (`-- --ignored`).
    #[test]
    #[ignore = "needs a Vulkan adapter; CI editor job runs it on lavapipe"]
    fn preview_frame_renders_real_png() {
        let mut session = open_fox();
        let preview = session
            .preview_frame(50, true)
            .expect("preview renders on software adapter");
        assert_eq!((preview.width, preview.height), (640, 360));
        // PNG magic, base64-encoded: iVBORw0KGgo
        assert!(preview.png_base64.starts_with("iVBORw0KGgo"));
        assert!(!preview.adapter.name.is_empty());
        assert!(session.preview_frame(10_000, true).is_err());
    }
}
