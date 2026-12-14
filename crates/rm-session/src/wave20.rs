//! Wave 20 finishing commands (RM-1701..1750): delivery
//! profiles, preflight, caption/audio QA, batch planning,
//! output verification, and a job-based finishing export.
//! Registry category "finishing"; export is artifact-excluded
//! from the journal like export_mp4.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rm_compositor::{caption_glyph_issues, render_global_frame, subtitles};
use rm_core::{NodeKind, Project};
use rm_encoding::finishing::{
    batch_plan, delivery_profile, delivery_profiles, encode_finish, explain_unsupported, preflight,
    resolve_range, validate_camera_selection, verify_output, ColorSpec, FinishRequest,
    OutputExpectations, PreflightInput, SceneSpan, SubtitleTrack,
};
use rm_encoding::{Chapter, LoudnessTarget};
use rm_render::{LoadedAssets, Renderer};
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str, arg_str_opt, invalid, set_job, JobState, SessionManager, SessionResult,
    StructuredError,
};

fn scene_spans(project: &Project) -> Vec<SceneSpan> {
    if project.scenes.is_empty() {
        return vec![SceneSpan {
            id: project.name.clone(),
            name: project.name.clone(),
            start_frame: 0,
            duration_frames: project.duration_frames,
        }];
    }
    let starts = project.scene_starts();
    project
        .scenes
        .iter()
        .enumerate()
        .map(|(index, scene)| SceneSpan {
            id: scene.id.clone(),
            name: if scene.name.trim().is_empty() {
                scene.id.clone()
            } else {
                scene.name.clone()
            },
            start_frame: starts[index],
            duration_frames: scene.duration_frames,
        })
        .collect()
}

fn camera_names(project: &Project) -> Vec<String> {
    let mut names = Vec::new();
    for node in project
        .nodes
        .iter()
        .chain(project.scenes.iter().flat_map(|scene| scene.nodes.iter()))
    {
        if matches!(node.kind, NodeKind::Camera { .. }) {
            names.push(node.name.clone());
        }
    }
    names
}

impl SessionManager {
    pub(crate) fn cmd_finish_profiles(&mut self, _args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        Ok(json!({
            "profiles": delivery_profiles(),
            "loudness_targets": LoudnessTarget::all(),
            "templates": rm_encoding::finishing::production_templates(),
            "invariants": rm_encoding::finishing::PRODUCTION_INVARIANTS,
            // Adoption Wave 8 D28/D35 shipped catalogs;
            // apply/select stay module functions
            // (adopt_shared_wave8::apply_preset /
            // select_tier) for handlers holding a subject.
            "wave8_presets": crate::adopt_shared_wave8::preset_catalog(),
            "wave8_tiers": crate::adopt_shared_wave8::tier_catalog(),
        }))
    }

    pub(crate) fn cmd_finish_caption_qa(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let cues = subtitles::cues_from_project(project);
        let options = subtitles::CaptionQaOptions {
            max_chars_per_second: args["max_cps"].as_f64().unwrap_or(20.0),
            frame_width: project.width,
            ..Default::default()
        };
        Ok(json!({
            "report": subtitles::caption_qa(&cues, &options),
            "glyph_issues": caption_glyph_issues(&cues),
        }))
    }

    pub(crate) fn cmd_finish_audio_qa(&mut self, session_id: &str) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let finished = rm_audio::finishing::finish_project(
            editor.project(),
            editor.project_dir(),
            &rm_audio::finishing::FinishSettings::default(),
        )
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        Ok(json!({
            "qa": finished.qa,
            "stems": finished.stem_reports,
            "ducked_seconds": finished.ducked_seconds,
        }))
    }

    pub(crate) fn cmd_finish_preflight(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let preset_name = arg_str_opt(args, "preset").unwrap_or("final");
        let preset = delivery_profile(preset_name).map_err(|e| invalid(e.to_string()))?;
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let project = editor.project();
        let cues = subtitles::cues_from_project(project);
        let caption_report = subtitles::caption_qa(
            &cues,
            &subtitles::CaptionQaOptions {
                frame_width: preset.width.unwrap_or(project.width),
                ..Default::default()
            },
        );
        let mut missing_audio = Vec::new();
        let mut audio_issues = Vec::new();
        match rm_audio::finishing::finish_project(
            project,
            editor.project_dir(),
            &rm_audio::finishing::FinishSettings::default(),
        ) {
            Ok(finished) => audio_issues.extend(finished.qa.issues.iter().cloned()),
            Err(error) => missing_audio.push(error.to_string()),
        }
        let mut output_issues = explain_unsupported(
            preset.codec,
            preset.container,
            &ColorSpec::default(),
            preset.alpha,
        );
        if let Err(error) = rm_encoding::ffmpeg_version() {
            output_issues.push(error.to_string());
        }
        let report = preflight(&PreflightInput {
            has_camera: true,
            rig_issues: Vec::new(),
            material_issues: Vec::new(),
            font_issues: caption_glyph_issues(&cues),
            missing_audio_assets: missing_audio,
            caption_issues: caption_report
                .issues
                .iter()
                .map(|issue| issue.message.clone())
                .collect(),
            audio_issues,
            output_issues,
        });
        Ok(json!({"preset": preset.name, "report": report}))
    }

    pub(crate) fn cmd_finish_plan(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let presets: Vec<String> = args["presets"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let languages: Vec<String> = args["languages"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let jobs = batch_plan(
            &presets,
            &languages,
            arg_str_opt(args, "range").unwrap_or("all"),
            arg_str_opt(args, "output_dir").unwrap_or("output"),
            &project.name,
        )
        .map_err(|e| invalid(e.to_string()))?;
        Ok(json!({"jobs": jobs, "count": jobs.len()}))
    }

    pub(crate) fn cmd_finish_verify(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let report = verify_output(
            &path,
            &OutputExpectations {
                width: args["width"].as_u64().map(|v| v as u32),
                height: args["height"].as_u64().map(|v| v as u32),
                fps: args["fps"].as_u64().map(|v| v as u32),
                duration_seconds: args["duration_seconds"].as_f64(),
                video_codec: arg_str_opt(args, "codec").map(str::to_string),
                expect_audio: arg_bool(args, "expect_audio", false),
                expect_subtitle_tracks: args["subtitle_tracks"].as_u64().map(|v| v as usize),
                expect_chapters: args["chapters"].as_u64().map(|v| v as usize),
                alpha: arg_bool(args, "alpha", false),
                loudness_target_lufs: args["loudness_lufs"].as_f64(),
                loudness_tolerance_lu: 1.5,
            },
        )
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        serde_json::to_value(report)
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
    }

    pub(crate) fn cmd_finish_export(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("export")?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        if output.exists() && !arg_bool(args, "confirm_overwrite", false) {
            return Err(StructuredError::new(
                "approval_required",
                format!("output {} already exists", output.display()),
            )
            .hint("pass confirm_overwrite=true to replace it"));
        }
        let preset_name = arg_str_opt(args, "preset").unwrap_or("final").to_string();
        let preset = delivery_profile(&preset_name).map_err(|e| invalid(e.to_string()))?;
        let range_spec = arg_str_opt(args, "range").unwrap_or("all").to_string();
        let force = arg_bool(args, "force_fallback_adapter", self.force_fallback_adapter);
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let project = editor.project().clone();
        let project_dir = editor.project_dir().to_path_buf();
        let duration = project.computed_duration_frames();
        let range = resolve_range(&range_spec, duration, &scene_spans(&project))
            .map_err(|e| invalid(e.to_string()))?;
        let camera =
            validate_camera_selection(arg_str_opt(args, "camera"), &camera_names(&project))
                .map_err(|e| invalid(e.to_string()))?;
        let width = args["width"]
            .as_u64()
            .map(|v| v as u32)
            .or(preset.width)
            .unwrap_or(project.width);
        let height = args["height"]
            .as_u64()
            .map(|v| v as u32)
            .or(preset.height)
            .unwrap_or(project.height);
        let alpha = arg_bool(args, "alpha", preset.alpha);
        let total = range.count();
        self.spawn_job(session_id, "finish_export", total, move |state, cancel| {
            finish_export_job(
                &project,
                &project_dir,
                &output,
                &preset,
                range,
                &camera,
                width,
                height,
                alpha,
                force,
                &state,
                &cancel,
            )
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_export_job(
    project: &Project,
    project_dir: &Path,
    output: &Path,
    preset: &rm_encoding::finishing::DeliveryProfile,
    range: rm_encoding::finishing::FrameRange,
    camera: &str,
    width: u32,
    height: u32,
    alpha: bool,
    force_fallback: bool,
    state: &Arc<Mutex<JobState>>,
    cancel: &AtomicBool,
) -> SessionResult<Value> {
    let total = range.count();
    set_job(state, "audio", 0, total, "finishing audio mix");
    let finished = rm_audio::finishing::finish_project(
        project,
        project_dir,
        &rm_audio::finishing::FinishSettings::default(),
    )
    .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
    let frames_dir = std::env::temp_dir().join(format!(
        "rustmotion-session-finish-{}-{}",
        std::process::id(),
        preset.name
    ));
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| StructuredError::new("io_error", e.to_string()))?;
    let result = (|| -> SessionResult<Value> {
        let samples_per_frame = rm_audio::MIX_SAMPLE_RATE as f64 / project.fps.max(1) as f64;
        let start =
            (range.start as f64 * samples_per_frame).round() as usize * rm_audio::MIX_CHANNELS;
        let count =
            (range.count() as f64 * samples_per_frame).round() as usize * rm_audio::MIX_CHANNELS;
        let trimmed: Vec<f32> = finished
            .samples
            .iter()
            .skip(start)
            .take(count)
            .copied()
            .collect();
        let audio_wav = frames_dir.join("mix-finished.wav");
        rm_audio::finishing::write_wav_depth(
            &audio_wav,
            &trimmed,
            rm_audio::MIX_SAMPLE_RATE,
            rm_audio::MIX_CHANNELS,
            rm_audio::finishing::WavDepth::Pcm24,
        )
        .map_err(|e| StructuredError::new("io_error", e.to_string()))?;

        // Soft subtitle tracks per language, shifted to range.
        let fps = project.fps.max(1) as f64;
        let start_seconds = range.start as f64 / fps;
        let end_seconds = (range.end_inclusive + 1) as f64 / fps;
        let cues: Vec<subtitles::Cue> = subtitles::cues_from_project(project)
            .into_iter()
            .filter(|cue| cue.end_seconds > start_seconds && cue.start_seconds < end_seconds)
            .map(|mut cue| {
                cue.start_seconds = (cue.start_seconds - start_seconds).max(0.0);
                cue.end_seconds = (cue.end_seconds - start_seconds).max(cue.start_seconds + 0.01);
                cue
            })
            .collect();
        let mut tracks = Vec::new();
        for (index, (language, group)) in subtitles::cues_by_language(&cues).iter().enumerate() {
            let path = frames_dir.join(format!("subtitles-{language}.srt"));
            std::fs::write(&path, subtitles::to_srt(group))
                .map_err(|e| StructuredError::new("io_error", e.to_string()))?;
            tracks.push(SubtitleTrack {
                path,
                language: language.clone(),
                title: language.clone(),
                default: index == 0,
                forced: false,
            });
        }

        let mut render_project = project.clone();
        if camera != "main" {
            for node in render_project.nodes.iter_mut().chain(
                render_project
                    .scenes
                    .iter_mut()
                    .flat_map(|scene| scene.nodes.iter_mut()),
            ) {
                if let NodeKind::Camera { active, .. } = &mut node.kind {
                    *active = node.name == camera;
                }
            }
        }
        if alpha {
            render_project.background.a = 0.0;
            for scene in &mut render_project.scenes {
                scene.background.a = 0.0;
            }
        }
        let renderer = Renderer::new(force_fallback)
            .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        let assets = LoadedAssets::load(&render_project, project_dir)
            .map_err(|e| StructuredError::new("asset_error", e.to_string()))?;
        let mut compositors = std::collections::HashMap::new();
        for frame in range.start..=range.end_inclusive {
            if cancel.load(Ordering::SeqCst) {
                return Err(StructuredError::new(
                    "job_cancelled",
                    "finish export cancelled; completed frames preserved in temp dir",
                ));
            }
            set_job(
                state,
                "render",
                frame - range.start,
                total,
                &format!("rendering frame {frame}"),
            );
            let rendered = render_global_frame(
                &renderer,
                &assets,
                &mut compositors,
                &render_project,
                project_dir,
                frame,
                width,
                height,
            )
            .map_err(|e| StructuredError::new("render_failed", e))?;
            rendered
                .save_png(&frames_dir.join(format!("frame_{frame:06}.png")))
                .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        }
        set_job(state, "encode", total, total, "encoding + verifying");
        let chapters: Vec<Chapter> = project
            .chapters()
            .into_iter()
            .filter(|(start, _)| *start >= start_seconds && *start < end_seconds)
            .map(|(start, title)| Chapter {
                start_seconds: start - start_seconds,
                title,
            })
            .collect();
        let loudness = preset
            .loudness
            .map(LoudnessTarget::parse)
            .transpose()
            .map_err(|e| invalid(e.to_string()))?;
        let mut metadata = BTreeMap::new();
        metadata.insert("title".to_string(), project.name.clone());
        let request = FinishRequest {
            frames_dir: frames_dir.clone(),
            start_frame: range.start,
            frame_count: range.count(),
            fps: project.fps,
            audio_wav: Some(audio_wav),
            subtitle_tracks: tracks.clone(),
            output: output.to_path_buf(),
            codec: preset.codec,
            quality: preset.quality,
            alpha,
            two_pass: preset.two_pass,
            loudness,
            chapters: chapters.clone(),
            metadata,
            ..Default::default()
        };
        let report = encode_finish(&request)
            .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        let verification = verify_output(
            output,
            &OutputExpectations {
                width: Some(width),
                height: Some(height),
                fps: Some(project.fps),
                duration_seconds: Some(range.count() as f64 / fps),
                video_codec: Some(preset.codec.as_str().to_string()),
                expect_audio: true,
                expect_subtitle_tracks: Some(tracks.len()),
                expect_chapters: Some(chapters.len()),
                alpha,
                loudness_target_lufs: loudness.map(|t| t.integrated_lufs),
                loudness_tolerance_lu: 1.5,
            },
        )
        .map_err(|e| StructuredError::new("export_failed", e.to_string()))?;
        if !verification.ok {
            return Err(StructuredError::new(
                "export_failed",
                format!(
                    "finished output failed verification: {}",
                    verification.failures.join("; ")
                ),
            ));
        }
        Ok(json!({
            "output": output.display().to_string(),
            "preset": preset.name,
            "camera": camera,
            "probe": report.probe,
            "stages": report.stages,
            "verification": {
                "ok": verification.ok,
                "decode_ok": verification.decode_ok,
                "measured_loudness_lufs": verification.measured_loudness_lufs,
            },
            "audio_qa": finished.qa,
        }))
    })();
    let _ = std::fs::remove_dir_all(&frames_dir);
    result
}

/// Keep PathBuf referenced for future queue-file commands.
#[allow(dead_code)]
fn _unused(_: PathBuf) {}
