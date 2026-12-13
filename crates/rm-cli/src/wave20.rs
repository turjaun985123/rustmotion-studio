//! Wave 20 CLI: `rustmotion finish ...` production rendering,
//! audio, subtitles & finishing (RM-1701..1750). See
//! docs/FINISHING.md.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_compositor::{caption_glyph_issues, subtitles};
use rm_core::{NodeKind, Project};
use rm_encoding::finishing::{
    batch_plan, batch_resume_state, delivery_profile, delivery_profiles, encode_finish,
    explain_unsupported, manifest_entry, preflight, production_templates, resolve_range,
    sequence_file_name, sha256_file, sha256_hex, validate_camera_selection, verify_output,
    write_exr_rgba, write_tar, BatchJob, ColorSpec, FinishRequest, FrameRange, OutputExpectations,
    PreflightInput, ProofManifest, SceneSpan, SequenceSidecar, SubtitleTrack,
};
use rm_encoding::{Chapter, Codec, LoudnessTarget, Quality};
use serde_json::json;

use crate::{
    load_assets, load_compositor, load_project, log_event, project_dir, render_one_frame, CliError,
    GovernanceArgs,
};

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum FinishCommand {
    /// List delivery profiles/presets as JSON.
    Profiles,
    /// List production templates (product demo, dialogue, social).
    Templates,
    /// Export a project (or range/scene/shot) with a delivery
    /// preset: render + finished audio mix + soft subtitles +
    /// chapters/metadata + encode + verification + manifest.
    Export {
        project: PathBuf,
        #[arg(long)]
        output: PathBuf,
        /// Delivery preset (see `finish profiles`).
        #[arg(long, default_value = "final")]
        preset: String,
        /// Range: all | 0-89 | scene:1 | scene:<id> | shot:<id>.
        #[arg(long, default_value = "all")]
        range: String,
        /// Camera node name for this output (default: main).
        #[arg(long)]
        camera: Option<String>,
        #[arg(long)]
        codec: Option<String>,
        #[arg(long)]
        quality: Option<String>,
        #[arg(long)]
        crf: Option<u32>,
        #[arg(long)]
        bitrate_kbps: Option<u32>,
        #[arg(long)]
        keyframe_interval: Option<u32>,
        /// bt709 | srgb | hdr10 | hlg
        #[arg(long)]
        color: Option<String>,
        #[arg(long)]
        alpha: bool,
        #[arg(long)]
        two_pass: bool,
        /// youtube | podcast | broadcast-ebu | broadcast-atsc | none
        #[arg(long)]
        loudness: Option<String>,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        /// Burn-in subtitles are on by default; this disables the
        /// compositor subtitle pass for a clean plate.
        #[arg(long)]
        no_burn_in: bool,
        #[arg(long)]
        no_soft_subtitles: bool,
        /// Default soft-subtitle language (default: first track).
        #[arg(long)]
        subtitle_language: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        author: Option<String>,
        #[arg(long)]
        copyright: Option<String>,
        #[arg(long)]
        description: Option<String>,
        /// Keep rendered frames in this directory (resumable:
        /// existing frames with matching hashes are reused).
        #[arg(long)]
        frames_dir: Option<PathBuf>,
        #[arg(long)]
        resume: bool,
        #[arg(long)]
        force_fallback_adapter: bool,
        #[command(flatten)]
        governance: GovernanceArgs,
    },
    /// Encode an existing PNG frame sequence (distributed /
    /// resumable path) with finishing settings.
    Encode {
        #[arg(long)]
        frames_dir: PathBuf,
        #[arg(long, default_value_t = 0)]
        start_frame: u64,
        #[arg(long)]
        frame_count: u64,
        #[arg(long, default_value_t = 30)]
        fps: u32,
        #[arg(long)]
        audio: Option<PathBuf>,
        #[arg(long)]
        subtitles: Option<PathBuf>,
        #[arg(long, default_value = "en")]
        subtitle_language: String,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "h264")]
        codec: String,
        #[arg(long, default_value = "standard")]
        quality: String,
        #[arg(long)]
        crf: Option<u32>,
        #[arg(long)]
        bitrate_kbps: Option<u32>,
        #[arg(long)]
        keyframe_interval: Option<u32>,
        #[arg(long, default_value = "bt709")]
        color: String,
        #[arg(long)]
        alpha: bool,
        #[arg(long)]
        two_pass: bool,
        #[arg(long)]
        loudness: Option<String>,
        #[arg(long)]
        title: Option<String>,
    },
    /// Batch export presets x languages with a resumable queue
    /// file. Completed verified outputs are skipped on re-run.
    Batch {
        project: PathBuf,
        /// Comma-separated preset names.
        #[arg(long)]
        presets: String,
        /// Comma-separated subtitle languages (optional).
        #[arg(long)]
        languages: Option<String>,
        #[arg(long, default_value = "all")]
        range: String,
        #[arg(long, default_value = "output")]
        output_dir: PathBuf,
        /// Queue JSON file (default: <output_dir>/batch-queue.json).
        #[arg(long)]
        queue: Option<PathBuf>,
        #[arg(long)]
        force_fallback_adapter: bool,
        #[command(flatten)]
        governance: GovernanceArgs,
    },
    /// Export an image sequence (PNG or EXR) + metadata sidecar.
    Sequence {
        project: PathBuf,
        #[arg(long)]
        output_dir: PathBuf,
        /// png | exr
        #[arg(long, default_value = "png")]
        format: String,
        #[arg(long, default_value = "frame")]
        prefix: String,
        #[arg(long, default_value = "all")]
        range: String,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        alpha: bool,
        #[arg(long)]
        force_fallback_adapter: bool,
        #[command(flatten)]
        governance: GovernanceArgs,
    },
    /// Audio finishing: stems + finished mix + QA report.
    Audio {
        project: PathBuf,
        #[arg(long)]
        output_dir: PathBuf,
        /// WAV bit depth: 16 | 24 | 32
        #[arg(long, default_value = "24")]
        bit_depth: String,
        #[arg(long, default_value_t = 48_000)]
        sample_rate: u32,
        #[arg(long, default_value_t = 2)]
        channels: usize,
        #[arg(long, default_value_t = 8.0)]
        duck_db: f32,
        #[arg(long, default_value_t = -1.0)]
        ceiling_dbtp: f32,
    },
    /// Caption QA (reading speed, overlap, line length, safe
    /// area, missing glyphs) as JSON.
    CaptionQa {
        project: PathBuf,
        #[arg(long, default_value_t = 20.0)]
        max_cps: f64,
    },
    /// Export subtitles: srt | vtt | ass | json, optionally one
    /// file per language into a directory.
    Subtitles {
        project: PathBuf,
        #[arg(long, default_value = "ass")]
        format: String,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        per_language: bool,
    },
    /// Preflight: camera/rig/material/font/audio/caption/output.
    Preflight {
        project: PathBuf,
        #[arg(long, default_value = "final")]
        preset: String,
    },
    /// Verify a finished output (probe + decode + loudness).
    Verify {
        file: PathBuf,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        fps: Option<u32>,
        #[arg(long)]
        duration: Option<f64>,
        #[arg(long)]
        codec: Option<String>,
        #[arg(long)]
        audio: bool,
        #[arg(long)]
        subtitle_tracks: Option<usize>,
        #[arg(long)]
        chapters: Option<usize>,
        #[arg(long)]
        alpha: bool,
        /// Expected integrated loudness, LUFS.
        #[arg(long)]
        loudness_lufs: Option<f64>,
    },
    /// Contact sheet + thumbnails from a frame directory.
    ContactSheet {
        #[arg(long)]
        frames_dir: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 4)]
        columns: u32,
        #[arg(long, default_value_t = 320)]
        thumb_width: u32,
    },
    /// Review/publishing package: deterministic tar with video,
    /// captions, notes, credits, report and proof manifest.
    Package {
        project: PathBuf,
        /// Finished video file to include.
        #[arg(long)]
        video: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        approver: Option<String>,
    },
    /// Explain why a codec/container/color/alpha combo is or is
    /// not supported, in plain language.
    Explain {
        #[arg(long, default_value = "h264")]
        codec: String,
        #[arg(long, default_value = "mp4")]
        container: String,
        #[arg(long, default_value = "bt709")]
        color: String,
        #[arg(long)]
        alpha: bool,
    },
}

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
    let mut collect = |nodes: &[rm_core::SceneNode]| {
        for node in nodes {
            if matches!(node.kind, NodeKind::Camera { .. }) {
                names.push(node.name.clone());
            }
        }
    };
    collect(&project.nodes);
    for scene in &project.scenes {
        collect(&scene.nodes);
    }
    names
}

fn apply_camera_selection(project: &mut Project, selected: &str) {
    if selected == "main" {
        return;
    }
    let apply = |nodes: &mut [rm_core::SceneNode]| {
        for node in nodes {
            if let NodeKind::Camera { active, .. } = &mut node.kind {
                *active = node.name == selected;
            }
        }
    };
    apply(&mut project.nodes);
    for scene in &mut project.scenes {
        apply(&mut scene.nodes);
    }
}

fn validation<T>(result: Result<T, rm_encoding::EncodingError>) -> Result<T, CliError> {
    result.map_err(|e| CliError::validation(e.to_string()))
}

struct ExportOptions {
    preset: String,
    range: String,
    camera: Option<String>,
    codec: Option<String>,
    quality: Option<String>,
    crf: Option<u32>,
    bitrate_kbps: Option<u32>,
    keyframe_interval: Option<u32>,
    color: Option<String>,
    alpha: bool,
    two_pass: Option<bool>,
    loudness: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    no_burn_in: bool,
    no_soft_subtitles: bool,
    subtitle_language: Option<String>,
    metadata: BTreeMap<String, String>,
    frames_dir: Option<PathBuf>,
    resume: bool,
    force_fallback_adapter: bool,
}

/// Render frames for a range into `frames_dir`, reusing verified
/// frames when resuming (hash sidecar). Returns frame hashes.
#[allow(clippy::too_many_arguments)]
fn render_range(
    project: &Project,
    file: &Path,
    range: FrameRange,
    width: u32,
    height: u32,
    frames_dir: &Path,
    force_fallback_adapter: bool,
    resume: bool,
) -> Result<Vec<(u64, String)>, CliError> {
    std::fs::create_dir_all(frames_dir)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", frames_dir.display())))?;
    let hash_file = frames_dir.join("frame-hashes.json");
    let mut recorded: BTreeMap<String, String> = if resume && hash_file.exists() {
        std::fs::read_to_string(&hash_file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    } else {
        BTreeMap::new()
    };
    let assets = load_assets(project, file)?;
    let mut compositor = load_compositor(project, file)?;
    let renderer = rm_render::Renderer::new(force_fallback_adapter)
        .map_err(|e| CliError::render(e.to_string()))?;
    let mut hashes = Vec::new();
    let mut reused = 0u64;
    for frame in range.start..=range.end_inclusive {
        let path = frames_dir.join(format!("frame_{frame:06}.png"));
        let key = frame.to_string();
        let reusable = resume
            && path.exists()
            && recorded
                .get(&key)
                .map(|expected| sha256_file(&path).ok().as_ref() == Some(expected))
                .unwrap_or(false);
        if reusable {
            reused += 1;
        } else {
            render_one_frame(
                &renderer,
                project,
                file,
                &assets,
                &mut compositor,
                frame,
                width,
                height,
                &path,
            )?;
            recorded.insert(
                key.clone(),
                sha256_file(&path).map_err(|e| CliError::io(e.to_string()))?,
            );
        }
        hashes.push((frame, recorded[&key].clone()));
    }
    std::fs::write(
        &hash_file,
        serde_json::to_string_pretty(&recorded).unwrap_or_default(),
    )
    .map_err(|e| CliError::io(e.to_string()))?;
    log_event(json!({
        "event": "finish.render",
        "frames": range.count(),
        "reused_frames": reused,
        "adapter": renderer.adapter_info(),
    }));
    Ok(hashes)
}

/// Finished audio for a range: bus mix + ducking + chain, then
/// trimmed to the range. Returns (wav path, QA json).
fn finished_audio_wav(
    project: &Project,
    file: &Path,
    range: FrameRange,
    frames_dir: &Path,
) -> Result<(PathBuf, serde_json::Value), CliError> {
    let settings = rm_audio::finishing::FinishSettings::default();
    let finished = rm_audio::finishing::finish_project(project, &project_dir(file), &settings)
        .map_err(|e| CliError::validation(e.to_string()))?;
    // Trim to range (sample-exact at 48 kHz).
    let samples_per_frame = rm_audio::MIX_SAMPLE_RATE as f64 / project.fps.max(1) as f64;
    let start = (range.start as f64 * samples_per_frame).round() as usize * rm_audio::MIX_CHANNELS;
    let count =
        (range.count() as f64 * samples_per_frame).round() as usize * rm_audio::MIX_CHANNELS;
    let trimmed: Vec<f32> = finished
        .samples
        .iter()
        .skip(start)
        .take(count)
        .copied()
        .collect();
    let path = frames_dir.join("mix-finished.wav");
    rm_audio::finishing::write_wav_depth(
        &path,
        &trimmed,
        rm_audio::MIX_SAMPLE_RATE,
        rm_audio::MIX_CHANNELS,
        rm_audio::finishing::WavDepth::Pcm24,
    )
    .map_err(|e| CliError::io(e.to_string()))?;
    let qa =
        rm_audio::finishing::audio_qa(&trimmed, rm_audio::MIX_SAMPLE_RATE, rm_audio::MIX_CHANNELS);
    Ok((
        path,
        json!({
            "qa": qa,
            "ducked_seconds": finished.ducked_seconds,
            "stems": finished.stem_reports,
        }),
    ))
}

/// Soft-subtitle track files per language, shifted to the range.
fn subtitle_tracks(
    project: &Project,
    range: FrameRange,
    frames_dir: &Path,
    default_language: Option<&str>,
) -> Result<Vec<SubtitleTrack>, CliError> {
    let fps = project.fps.max(1) as f64;
    let start_seconds = range.start as f64 / fps;
    let end_seconds = (range.end_inclusive + 1) as f64 / fps;
    let cues: Vec<subtitles::Cue> = subtitles::cues_from_project(project)
        .into_iter()
        .filter(|cue| cue.end_seconds > start_seconds && cue.start_seconds < end_seconds)
        .map(|mut cue| {
            cue.start_seconds = (cue.start_seconds - start_seconds).max(0.0);
            cue.end_seconds = (cue.end_seconds - start_seconds).max(cue.start_seconds + 0.01);
            for word in &mut cue.words {
                word.start_seconds = (word.start_seconds - start_seconds).max(0.0);
                word.end_seconds = (word.end_seconds - start_seconds).max(word.start_seconds);
            }
            cue
        })
        .collect();
    let grouped = subtitles::cues_by_language(&cues);
    let mut tracks = Vec::new();
    for (index, (language, group)) in grouped.iter().enumerate() {
        let path = frames_dir.join(format!("subtitles-{language}.srt"));
        std::fs::write(&path, subtitles::to_srt(group)).map_err(|e| CliError::io(e.to_string()))?;
        let is_default = match default_language {
            Some(wanted) => wanted == language,
            None => index == 0,
        };
        tracks.push(SubtitleTrack {
            path,
            language: language.clone(),
            title: language.clone(),
            default: is_default,
            forced: false,
        });
    }
    Ok(tracks)
}

fn export_project(
    project_path: &Path,
    output: &Path,
    options: &ExportOptions,
    governance: &GovernanceArgs,
) -> Result<serde_json::Value, CliError> {
    let limits = governance.resolve()?;
    let preset = validation(delivery_profile(&options.preset))?;
    let (mut project, file) = load_project(project_path)?;
    governance.apply_render_profile(&mut project)?;
    let duration = project.computed_duration_frames();
    let range = validation(resolve_range(
        &options.range,
        duration,
        &scene_spans(&project),
    ))?;
    let camera = validation(validate_camera_selection(
        options.camera.as_deref(),
        &camera_names(&project),
    ))?;
    let mut render_project = project.clone();
    apply_camera_selection(&mut render_project, &camera);
    let width = options.width.or(preset.width).unwrap_or(project.width);
    let height = options.height.or(preset.height).unwrap_or(project.height);
    limits
        .check_resolution(width, height)
        .map_err(|e| CliError::validation(e.to_string()))?;
    let codec = match &options.codec {
        Some(text) => validation(Codec::parse(text))?,
        None => preset.codec,
    };
    let quality = match &options.quality {
        Some(text) => validation(Quality::parse(text))?,
        None => preset.quality,
    };
    let alpha = options.alpha || preset.alpha;
    if alpha {
        render_project.background.a = 0.0;
        for scene in &mut render_project.scenes {
            scene.background.a = 0.0;
        }
    }
    if options.no_burn_in {
        // Clean plate: clear cues/dialogue in the render copy
        // only; audio and soft tracks use the original project.
        render_project.subtitle_cues.clear();
        render_project.dialogue.clear();
        for scene in &mut render_project.scenes {
            scene.subtitle_cues.clear();
            scene.dialogue.clear();
        }
    }
    let loudness = match options.loudness.as_deref() {
        Some("none") => None,
        Some(text) => Some(validation(LoudnessTarget::parse(text))?),
        None => preset
            .loudness
            .map(|name| validation(LoudnessTarget::parse(name)))
            .transpose()?,
    };
    let color = match &options.color {
        Some(text) => validation(ColorSpec::parse(text))?,
        None => ColorSpec::default(),
    };

    let explicit_frames = options.frames_dir.is_some();
    let frames_dir = options.frames_dir.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!(
            "rustmotion-finish-{}-{}",
            std::process::id(),
            preset.name
        ))
    });
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", frames_dir.display())))?;

    let result = (|| -> Result<serde_json::Value, CliError> {
        // Audio first: missing assets fail before rendering.
        let (audio_wav, audio_report) = finished_audio_wav(&project, &file, range, &frames_dir)?;
        let tracks = if options.no_soft_subtitles {
            Vec::new()
        } else {
            subtitle_tracks(
                &project,
                range,
                &frames_dir,
                options.subtitle_language.as_deref(),
            )?
        };
        let frame_hashes = render_range(
            &render_project,
            &file,
            range,
            width,
            height,
            &frames_dir,
            options.force_fallback_adapter,
            options.resume,
        )?;
        // Chapters inside the range, shifted to range start.
        let fps = project.fps.max(1) as f64;
        let range_start = range.start as f64 / fps;
        let range_end = (range.end_inclusive + 1) as f64 / fps;
        let chapters: Vec<Chapter> = project
            .chapters()
            .into_iter()
            .filter(|(start, _)| *start >= range_start && *start < range_end)
            .map(|(start, title)| Chapter {
                start_seconds: start - range_start,
                title,
            })
            .collect();
        let mut metadata = options.metadata.clone();
        metadata
            .entry("title".into())
            .or_insert_with(|| project.name.clone());
        let request = FinishRequest {
            frames_dir: frames_dir.clone(),
            start_frame: range.start,
            frame_count: range.count(),
            fps: project.fps,
            audio_wav: Some(audio_wav),
            subtitle_tracks: tracks.clone(),
            output: output.to_path_buf(),
            codec,
            quality,
            crf: options.crf,
            bitrate_kbps: options.bitrate_kbps,
            keyframe_interval: options.keyframe_interval,
            color: color.clone(),
            alpha,
            two_pass: options.two_pass.unwrap_or(preset.two_pass),
            loudness,
            chapters: chapters.clone(),
            metadata,
            threads: limits.workers,
            ..Default::default()
        };
        let report = encode_finish(&request).map_err(|e| CliError::encode(e.to_string()))?;
        let expectations = OutputExpectations {
            width: Some(width),
            height: Some(height),
            fps: Some(project.fps),
            duration_seconds: Some(range.count() as f64 / fps),
            video_codec: Some(codec.as_str().to_string()),
            expect_audio: true,
            expect_subtitle_tracks: Some(tracks.len()),
            expect_chapters: Some(chapters.len()),
            alpha,
            loudness_target_lufs: loudness.map(|t| t.integrated_lufs),
            loudness_tolerance_lu: 1.5,
        };
        let verification =
            verify_output(output, &expectations).map_err(|e| CliError::encode(e.to_string()))?;
        // Proof manifest beside the output.
        let project_bytes = std::fs::read(&file).map_err(|e| CliError::io(e.to_string()))?;
        let mut manifest = ProofManifest::new(&project.name, &sha256_hex(&project_bytes));
        manifest.scenes = scene_spans(&project);
        for asset in &project.assets {
            let path = project_dir(&file).join(&asset.path);
            if path.exists() {
                if let Ok(entry) = manifest_entry(&project_dir(&file), &path) {
                    manifest.assets.push(entry);
                }
            }
        }
        manifest.frames = frame_hashes
            .iter()
            .map(|(frame, hash)| rm_encoding::finishing::ManifestEntry {
                path: format!("frame_{frame:06}.png"),
                sha256: hash.clone(),
                bytes: std::fs::metadata(frames_dir.join(format!("frame_{frame:06}.png")))
                    .map(|m| m.len())
                    .unwrap_or(0),
            })
            .collect();
        let output_dir = output.parent().unwrap_or(Path::new("."));
        if let Ok(entry) = manifest_entry(output_dir, output) {
            manifest.outputs.push(entry);
        }
        manifest.settings = json!({
            "preset": preset.name,
            "range": options.range,
            "camera": camera,
            "width": width,
            "height": height,
            "codec": codec.as_str(),
            "quality": format!("{quality:?}"),
            "alpha": alpha,
            "color": color,
            "loudness": loudness.map(|t| t.name),
            "two_pass": request.two_pass,
        });
        manifest.tool_versions.insert(
            "ffmpeg".into(),
            rm_encoding::ffmpeg_version().unwrap_or_else(|_| "unknown".into()),
        );
        manifest
            .tool_versions
            .insert("rustmotion".into(), env!("CARGO_PKG_VERSION").into());
        manifest.verification = if verification.ok {
            vec![format!(
                "probe+decode+loudness verified: {} LUFS readback",
                verification
                    .measured_loudness_lufs
                    .map(|v| format!("{v:.2}"))
                    .unwrap_or_else(|| "n/a".into())
            )]
        } else {
            verification.failures.clone()
        };
        let manifest_path = output.with_extension("manifest.json");
        std::fs::write(&manifest_path, validation(manifest.to_json())?)
            .map_err(|e| CliError::io(e.to_string()))?;
        let summary = json!({
            "event": "finish.export.complete",
            "output": output.display().to_string(),
            "preset": preset.name,
            "range": {"start": range.start, "end_inclusive": range.end_inclusive, "frames": range.count()},
            "camera": camera,
            "width": width,
            "height": height,
            "probe": report.probe,
            "stages": report.stages,
            "encoder": report.encoder,
            "pix_fmt": report.pix_fmt,
            "audio": audio_report,
            "verification": {
                "ok": verification.ok,
                "failures": verification.failures,
                "warnings": verification.warnings,
                "decode_ok": verification.decode_ok,
                "measured_loudness_lufs": verification.measured_loudness_lufs,
                "measured_true_peak_dbtp": verification.measured_true_peak_dbtp,
            },
            "manifest": manifest_path.display().to_string(),
        });
        if verification.ok {
            Ok(summary)
        } else {
            log_event(summary);
            Err(CliError::verify(format!(
                "finished output failed verification: {}",
                verification.failures.join("; ")
            )))
        }
    })();
    if !explicit_frames {
        let _ = std::fs::remove_dir_all(&frames_dir);
    }
    result
}

fn contact_sheet(
    frames_dir: &Path,
    output: &Path,
    columns: u32,
    thumb_width: u32,
) -> Result<serde_json::Value, CliError> {
    let mut frames: Vec<PathBuf> = std::fs::read_dir(frames_dir)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", frames_dir.display())))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().starts_with("frame_"))
                .unwrap_or(false)
                && path.extension().map(|e| e == "png").unwrap_or(false)
        })
        .collect();
    frames.sort();
    if frames.is_empty() {
        return Err(CliError::validation(format!(
            "no frame_*.png in {}",
            frames_dir.display()
        )));
    }
    // Sample at most 24 frames evenly.
    let step = (frames.len() as f64 / 24.0).ceil().max(1.0) as usize;
    let sampled: Vec<&PathBuf> = frames.iter().step_by(step).take(24).collect();
    let columns = columns.max(1);
    let rows = (sampled.len() as u32).div_ceil(columns);
    let first = image::open(sampled[0]).map_err(|e| CliError::io(e.to_string()))?;
    let thumb_height = (thumb_width * first.height() / first.width().max(1)).max(1);
    let label_h = 18u32;
    let sheet_w = columns * thumb_width;
    let sheet_h = rows * (thumb_height + label_h);
    let mut sheet = image::RgbaImage::from_pixel(sheet_w, sheet_h, image::Rgba([24, 24, 28, 255]));
    for (index, path) in sampled.iter().enumerate() {
        let img = image::open(path).map_err(|e| CliError::io(e.to_string()))?;
        let thumb = img
            .resize_exact(
                thumb_width,
                thumb_height,
                image::imageops::FilterType::Triangle,
            )
            .to_rgba8();
        let x = (index as u32 % columns) * thumb_width;
        let y = (index as u32 / columns) * (thumb_height + label_h);
        image::imageops::overlay(&mut sheet, &thumb, x as i64, y as i64);
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| CliError::io(e.to_string()))?;
        }
    }
    sheet
        .save(output)
        .map_err(|e| CliError::io(e.to_string()))?;
    Ok(json!({
        "event": "finish.contact_sheet",
        "output": output.display().to_string(),
        "frames_available": frames.len(),
        "frames_sampled": sampled.len(),
        "width": sheet_w,
        "height": sheet_h,
    }))
}

pub fn cmd_finish(command: FinishCommand) -> Result<(), CliError> {
    match command {
        FinishCommand::Profiles => {
            log_event(json!({
                "event": "finish.profiles",
                "profiles": delivery_profiles(),
                "loudness_targets": LoudnessTarget::all(),
                "invariants": rm_encoding::finishing::PRODUCTION_INVARIANTS,
            }));
            Ok(())
        }
        FinishCommand::Templates => {
            log_event(json!({
                "event": "finish.templates",
                "templates": production_templates(),
            }));
            Ok(())
        }
        FinishCommand::Explain {
            codec,
            container,
            color,
            alpha,
        } => {
            let codec = validation(Codec::parse(&codec))?;
            let color = validation(ColorSpec::parse(&color))?;
            let reasons = explain_unsupported(codec, &container, &color, alpha);
            log_event(json!({
                "event": "finish.explain",
                "supported": reasons.is_empty(),
                "reasons": reasons,
            }));
            Ok(())
        }
        FinishCommand::Export {
            project,
            output,
            preset,
            range,
            camera,
            codec,
            quality,
            crf,
            bitrate_kbps,
            keyframe_interval,
            color,
            alpha,
            two_pass,
            loudness,
            width,
            height,
            no_burn_in,
            no_soft_subtitles,
            subtitle_language,
            title,
            author,
            copyright,
            description,
            frames_dir,
            resume,
            force_fallback_adapter,
            governance,
        } => {
            let mut metadata = BTreeMap::new();
            if let Some(title) = title {
                metadata.insert("title".into(), title);
            }
            if let Some(author) = author {
                metadata.insert("artist".into(), author);
            }
            if let Some(copyright) = copyright {
                metadata.insert("copyright".into(), copyright);
            }
            if let Some(description) = description {
                metadata.insert("description".into(), description);
            }
            let options = ExportOptions {
                preset,
                range,
                camera,
                codec,
                quality,
                crf,
                bitrate_kbps,
                keyframe_interval,
                color,
                alpha,
                two_pass: if two_pass { Some(true) } else { None },
                loudness,
                width,
                height,
                no_burn_in,
                no_soft_subtitles,
                subtitle_language,
                metadata,
                frames_dir,
                resume,
                force_fallback_adapter,
            };
            let summary = export_project(&project, &output, &options, &governance)?;
            log_event(summary);
            Ok(())
        }
        FinishCommand::Encode {
            frames_dir,
            start_frame,
            frame_count,
            fps,
            audio,
            subtitles: subtitle_path,
            subtitle_language,
            output,
            codec,
            quality,
            crf,
            bitrate_kbps,
            keyframe_interval,
            color,
            alpha,
            two_pass,
            loudness,
            title,
        } => {
            let mut tracks = Vec::new();
            if let Some(path) = subtitle_path {
                let mut track = SubtitleTrack::new(path, &subtitle_language);
                track.default = true;
                tracks.push(track);
            }
            let mut metadata = BTreeMap::new();
            if let Some(title) = title {
                metadata.insert("title".into(), title);
            }
            let codec = validation(Codec::parse(&codec))?;
            let request = FinishRequest {
                frames_dir,
                start_frame,
                frame_count,
                fps,
                audio_wav: audio,
                subtitle_tracks: tracks,
                output: output.clone(),
                codec,
                quality: validation(Quality::parse(&quality))?,
                crf,
                bitrate_kbps,
                keyframe_interval,
                color: validation(ColorSpec::parse(&color))?,
                alpha,
                two_pass,
                loudness: loudness
                    .as_deref()
                    .map(|text| validation(LoudnessTarget::parse(text)))
                    .transpose()?,
                metadata,
                ..Default::default()
            };
            let report = encode_finish(&request).map_err(|e| CliError::encode(e.to_string()))?;
            let verification = verify_output(
                &output,
                &OutputExpectations {
                    fps: Some(fps),
                    duration_seconds: Some(frame_count as f64 / fps as f64),
                    video_codec: Some(codec.as_str().to_string()),
                    alpha,
                    ..Default::default()
                },
            )
            .map_err(|e| CliError::encode(e.to_string()))?;
            log_event(json!({
                "event": "finish.encode.complete",
                "output": output.display().to_string(),
                "probe": report.probe,
                "stages": report.stages,
                "verification_ok": verification.ok,
                "verification_failures": verification.failures,
            }));
            if verification.ok {
                Ok(())
            } else {
                Err(CliError::verify(verification.failures.join("; ")))
            }
        }
        FinishCommand::Batch {
            project,
            presets,
            languages,
            range,
            output_dir,
            queue,
            force_fallback_adapter,
            governance,
        } => {
            let (loaded, _file) = load_project(&project)?;
            let preset_names: Vec<String> = presets
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let language_names: Vec<String> = languages
                .as_deref()
                .unwrap_or("")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            std::fs::create_dir_all(&output_dir).map_err(|e| CliError::io(e.to_string()))?;
            let queue_path = queue.unwrap_or_else(|| output_dir.join("batch-queue.json"));
            let mut jobs: Vec<BatchJob> = if queue_path.exists() {
                std::fs::read_to_string(&queue_path)
                    .ok()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            if jobs.is_empty() {
                jobs = validation(batch_plan(
                    &preset_names,
                    &language_names,
                    &range,
                    &output_dir.display().to_string(),
                    &loaded.name,
                ))?;
            }
            batch_resume_state(&mut jobs, Path::new("."));
            let save_queue = |jobs: &[BatchJob]| -> Result<(), CliError> {
                std::fs::write(
                    &queue_path,
                    serde_json::to_string_pretty(jobs).unwrap_or_default(),
                )
                .map_err(|e| CliError::io(e.to_string()))
            };
            save_queue(&jobs)?;
            let mut failures = Vec::new();
            for index in 0..jobs.len() {
                if jobs[index].status == "skipped-verified" {
                    log_event(json!({
                        "event": "finish.batch.skip",
                        "output": jobs[index].output,
                        "reason": "completed output hash verified",
                    }));
                    continue;
                }
                let job = jobs[index].clone();
                let options = ExportOptions {
                    preset: job.preset.clone(),
                    range: job.range.clone(),
                    camera: None,
                    codec: None,
                    quality: None,
                    crf: None,
                    bitrate_kbps: None,
                    keyframe_interval: None,
                    color: None,
                    alpha: false,
                    two_pass: None,
                    loudness: None,
                    width: None,
                    height: None,
                    no_burn_in: false,
                    no_soft_subtitles: false,
                    subtitle_language: job.language.clone(),
                    metadata: BTreeMap::new(),
                    frames_dir: None,
                    resume: false,
                    force_fallback_adapter,
                };
                match export_project(&project, Path::new(&job.output), &options, &governance) {
                    Ok(summary) => {
                        log_event(summary);
                        jobs[index].status = "done".into();
                        jobs[index].sha256 = sha256_file(Path::new(&job.output)).ok();
                        jobs[index].note = String::new();
                    }
                    Err(error) => {
                        // Preserve completed artifacts; mark this
                        // job partial/failed and continue the batch.
                        jobs[index].status = "partial".into();
                        jobs[index].note = error.message.clone();
                        failures.push(format!("{}: {}", job.output, error.message));
                    }
                }
                save_queue(&jobs)?;
            }
            log_event(json!({
                "event": "finish.batch.complete",
                "queue": queue_path.display().to_string(),
                "jobs": jobs,
                "failures": failures,
            }));
            if failures.is_empty() {
                Ok(())
            } else {
                Err(CliError::verify(format!(
                    "batch finished with {} failed job(s): {}",
                    failures.len(),
                    failures.join("; ")
                )))
            }
        }
        FinishCommand::Sequence {
            project,
            output_dir,
            format,
            prefix,
            range,
            width,
            height,
            alpha,
            force_fallback_adapter,
            governance,
        } => {
            let limits = governance.resolve()?;
            let (mut loaded, file) = load_project(&project)?;
            governance.apply_render_profile(&mut loaded)?;
            let duration = loaded.computed_duration_frames();
            let range = validation(resolve_range(&range, duration, &scene_spans(&loaded)))?;
            let width = width.unwrap_or(loaded.width);
            let height = height.unwrap_or(loaded.height);
            limits
                .check_resolution(width, height)
                .map_err(|e| CliError::validation(e.to_string()))?;
            if alpha {
                loaded.background.a = 0.0;
                for scene in &mut loaded.scenes {
                    scene.background.a = 0.0;
                }
            }
            let format = format.to_ascii_lowercase();
            if format != "png" && format != "exr" {
                return Err(CliError::validation(format!(
                    "sequence format '{format}' unsupported (png|exr)"
                )));
            }
            std::fs::create_dir_all(&output_dir).map_err(|e| CliError::io(e.to_string()))?;
            let assets = load_assets(&loaded, &file)?;
            let mut compositor = load_compositor(&loaded, &file)?;
            let renderer = rm_render::Renderer::new(force_fallback_adapter)
                .map_err(|e| CliError::render(e.to_string()))?;
            let mut entries = Vec::new();
            for frame in range.start..=range.end_inclusive {
                let name = sequence_file_name(&prefix, frame, &format);
                let path = output_dir.join(&name);
                if format == "png" {
                    render_one_frame(
                        &renderer,
                        &loaded,
                        &file,
                        &assets,
                        &mut compositor,
                        frame,
                        width,
                        height,
                        &path,
                    )?;
                } else {
                    let rendered = rm_compositor::render_global_frame(
                        &renderer,
                        &assets,
                        &mut compositor,
                        &loaded,
                        &project_dir(&file),
                        frame,
                        width,
                        height,
                    )
                    .map_err(CliError::render)?;
                    validation(write_exr_rgba(&path, width, height, &rendered.rgba))?;
                }
                entries.push(rm_encoding::finishing::ManifestEntry {
                    path: name,
                    sha256: sha256_file(&path).map_err(|e| CliError::io(e.to_string()))?,
                    bytes: std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
                });
            }
            let sidecar = SequenceSidecar {
                format: format.clone(),
                prefix: prefix.clone(),
                start_frame: range.start,
                end_frame: range.end_inclusive,
                fps: loaded.fps,
                width,
                height,
                alpha,
                color: ColorSpec::default(),
                frames: entries,
            };
            let sidecar_path = output_dir.join(format!("{prefix}-sequence.json"));
            std::fs::write(
                &sidecar_path,
                serde_json::to_string_pretty(&sidecar).unwrap_or_default(),
            )
            .map_err(|e| CliError::io(e.to_string()))?;
            log_event(json!({
                "event": "finish.sequence.complete",
                "output_dir": output_dir.display().to_string(),
                "format": format,
                "frames": sidecar.frames.len(),
                "sidecar": sidecar_path.display().to_string(),
                "adapter": renderer.adapter_info(),
            }));
            Ok(())
        }
        FinishCommand::Audio {
            project,
            output_dir,
            bit_depth,
            sample_rate,
            channels,
            duck_db,
            ceiling_dbtp,
        } => {
            let (loaded, file) = load_project(&project)?;
            let settings = rm_audio::finishing::FinishSettings {
                duck_db,
                ceiling_dbtp,
                ..Default::default()
            };
            let finished =
                rm_audio::finishing::finish_project(&loaded, &project_dir(&file), &settings)
                    .map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::create_dir_all(&output_dir).map_err(|e| CliError::io(e.to_string()))?;
            let depth = rm_audio::finishing::WavDepth::parse(&bit_depth)
                .map_err(|e| CliError::validation(e.to_string()))?;
            let write = |name: &str, samples: &[f32]| -> Result<PathBuf, CliError> {
                let converted = rm_audio::finishing::convert_rate_channels(
                    samples,
                    finished.sample_rate,
                    finished.channels,
                    sample_rate,
                    channels,
                );
                let path = output_dir.join(name);
                rm_audio::finishing::write_wav_depth(
                    &path,
                    &converted,
                    sample_rate,
                    channels,
                    depth,
                )
                .map_err(|e| CliError::io(e.to_string()))?;
                Ok(path)
            };
            let mix_path = write("mix-finished.wav", &finished.samples)?;
            let mut stem_paths = Vec::new();
            for (bus, samples) in &finished.stems {
                stem_paths.push(
                    write(&format!("stem-{}.wav", bus.as_str()), samples)?
                        .display()
                        .to_string(),
                );
            }
            let report = json!({
                "event": "finish.audio.complete",
                "mix": mix_path.display().to_string(),
                "stems": stem_paths,
                "stem_reports": finished.stem_reports,
                "qa": finished.qa,
                "ducked_seconds": finished.ducked_seconds,
                "bit_depth": depth.bits(),
                "sample_rate": sample_rate,
                "channels": channels,
            });
            std::fs::write(
                output_dir.join("audio-qa.json"),
                serde_json::to_string_pretty(&report).unwrap_or_default(),
            )
            .map_err(|e| CliError::io(e.to_string()))?;
            log_event(report);
            Ok(())
        }
        FinishCommand::CaptionQa { project, max_cps } => {
            let (loaded, _file) = load_project(&project)?;
            let cues = subtitles::cues_from_project(&loaded);
            let options = subtitles::CaptionQaOptions {
                max_chars_per_second: max_cps,
                frame_width: loaded.width,
                ..Default::default()
            };
            let report = subtitles::caption_qa(&cues, &options);
            let glyph_issues = caption_glyph_issues(&cues);
            log_event(json!({
                "event": "finish.caption_qa",
                "report": report,
                "glyph_issues": glyph_issues,
            }));
            if glyph_issues.is_empty() {
                Ok(())
            } else {
                Err(CliError::verify(glyph_issues.join("; ")))
            }
        }
        FinishCommand::Subtitles {
            project,
            format,
            output,
            per_language,
        } => {
            let (loaded, _file) = load_project(&project)?;
            let cues = subtitles::cues_from_project(&loaded);
            let render = |group: &[subtitles::Cue]| -> Result<String, CliError> {
                Ok(match format.to_ascii_lowercase().as_str() {
                    "srt" => subtitles::to_srt(group),
                    "vtt" => subtitles::to_vtt(group),
                    "ass" => subtitles::to_ass(
                        group,
                        &subtitles::AssStyle::default(),
                        loaded.width,
                        loaded.height,
                    ),
                    "json" => subtitles::to_json(group)
                        .map_err(|e| CliError::validation(e.to_string()))?,
                    other => {
                        return Err(CliError::validation(format!(
                            "subtitle format '{other}' unsupported (srt|vtt|ass|json)"
                        )))
                    }
                })
            };
            let mut written = Vec::new();
            if per_language {
                std::fs::create_dir_all(&output).map_err(|e| CliError::io(e.to_string()))?;
                for (language, group) in subtitles::cues_by_language(&cues) {
                    let path = output.join(format!(
                        "subtitles-{language}.{}",
                        format.to_ascii_lowercase()
                    ));
                    std::fs::write(&path, render(&group)?)
                        .map_err(|e| CliError::io(e.to_string()))?;
                    written.push(path.display().to_string());
                }
            } else {
                if let Some(parent) = output.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent).map_err(|e| CliError::io(e.to_string()))?;
                    }
                }
                std::fs::write(&output, render(&cues)?).map_err(|e| CliError::io(e.to_string()))?;
                written.push(output.display().to_string());
            }
            log_event(json!({
                "event": "finish.subtitles.complete",
                "files": written,
                "cues": cues.len(),
            }));
            Ok(())
        }
        FinishCommand::Preflight { project, preset } => {
            let (loaded, file) = load_project(&project)?;
            let preset = validation(delivery_profile(&preset))?;
            let cues = subtitles::cues_from_project(&loaded);
            let caption_report = subtitles::caption_qa(
                &cues,
                &subtitles::CaptionQaOptions {
                    frame_width: preset.width.unwrap_or(loaded.width),
                    ..Default::default()
                },
            );
            let mut missing_audio = Vec::new();
            let mut audio_issues = Vec::new();
            match rm_audio::finishing::finish_project(
                &loaded,
                &project_dir(&file),
                &rm_audio::finishing::FinishSettings::default(),
            ) {
                Ok(finished) => {
                    audio_issues.extend(finished.qa.issues.iter().cloned());
                }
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
            let input = PreflightInput {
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
            };
            let report = preflight(&input);
            log_event(json!({
                "event": "finish.preflight",
                "preset": preset.name,
                "report": report,
            }));
            if report.pass {
                Ok(())
            } else {
                Err(CliError::validation(format!(
                    "preflight failed: {}",
                    report.errors.join("; ")
                )))
            }
        }
        FinishCommand::Verify {
            file,
            width,
            height,
            fps,
            duration,
            codec,
            audio,
            subtitle_tracks,
            chapters,
            alpha,
            loudness_lufs,
        } => {
            let report = verify_output(
                &file,
                &OutputExpectations {
                    width,
                    height,
                    fps,
                    duration_seconds: duration,
                    video_codec: codec,
                    expect_audio: audio,
                    expect_subtitle_tracks: subtitle_tracks,
                    expect_chapters: chapters,
                    alpha,
                    loudness_target_lufs: loudness_lufs,
                    loudness_tolerance_lu: 1.5,
                },
            )
            .map_err(|e| CliError::encode(e.to_string()))?;
            log_event(json!({
                "event": "finish.verify",
                "report": report,
            }));
            if report.ok {
                Ok(())
            } else {
                Err(CliError::verify(report.failures.join("; ")))
            }
        }
        FinishCommand::ContactSheet {
            frames_dir,
            output,
            columns,
            thumb_width,
        } => {
            log_event(contact_sheet(&frames_dir, &output, columns, thumb_width)?);
            Ok(())
        }
        FinishCommand::Package {
            project,
            video,
            output,
            notes,
            approver,
        } => {
            let (loaded, file) = load_project(&project)?;
            let video_bytes = std::fs::read(&video)
                .map_err(|e| CliError::io(format!("cannot read {}: {e}", video.display())))?;
            let video_name = video
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "video.mp4".into());
            let cues = subtitles::cues_from_project(&loaded);
            let credits = rm_core::assets::credits_manifest(&loaded);
            let project_bytes = std::fs::read(&file).map_err(|e| CliError::io(e.to_string()))?;
            let mut manifest = ProofManifest::new(&loaded.name, &sha256_hex(&project_bytes));
            manifest.scenes = scene_spans(&loaded);
            for asset in &loaded.assets {
                let path = project_dir(&file).join(&asset.path);
                if path.exists() {
                    if let Ok(entry) = manifest_entry(&project_dir(&file), &path) {
                        manifest.assets.push(entry);
                    }
                }
            }
            manifest
                .outputs
                .push(rm_encoding::finishing::ManifestEntry {
                    path: video_name.clone(),
                    sha256: sha256_hex(&video_bytes),
                    bytes: video_bytes.len() as u64,
                });
            manifest.settings = json!({"package": "review", "video": video_name});
            manifest.tool_versions.insert(
                "ffmpeg".into(),
                rm_encoding::ffmpeg_version().unwrap_or_else(|_| "unknown".into()),
            );
            if let Some(approver) = approver {
                manifest.approval = Some(rm_encoding::finishing::DeliveryApproval {
                    approver,
                    verdict: "approved".into(),
                    note: notes.clone().unwrap_or_default(),
                });
            }
            let mut entries: Vec<(String, Vec<u8>)> = vec![
                (video_name.clone(), video_bytes),
                ("captions.srt".into(), subtitles::to_srt(&cues).into_bytes()),
                ("captions.vtt".into(), subtitles::to_vtt(&cues).into_bytes()),
                (
                    "captions.ass".into(),
                    subtitles::to_ass(
                        &cues,
                        &subtitles::AssStyle::default(),
                        loaded.width,
                        loaded.height,
                    )
                    .into_bytes(),
                ),
                (
                    "credits.md".into(),
                    rm_core::assets::credits_markdown(&credits).into_bytes(),
                ),
                (
                    "credits.json".into(),
                    serde_json::to_string_pretty(&credits)
                        .unwrap_or_default()
                        .into_bytes(),
                ),
                (
                    "notes.md".into(),
                    format!(
                        "# Review notes — {}\n\n{}\n",
                        loaded.name,
                        notes.unwrap_or_default()
                    )
                    .into_bytes(),
                ),
                (
                    "report.md".into(),
                    manifest.report_markdown(&[]).into_bytes(),
                ),
                (
                    "manifest.json".into(),
                    validation(manifest.to_json())?.into_bytes(),
                ),
            ];
            // Contact sheet when frames sit beside the video.
            if let Some(parent) = video.parent() {
                let sheet = parent.join("contact-sheet.png");
                if sheet.exists() {
                    if let Ok(bytes) = std::fs::read(&sheet) {
                        entries.push(("contact-sheet.png".into(), bytes));
                    }
                }
            }
            let archive = validation(write_tar(&entries))?;
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| CliError::io(e.to_string()))?;
                }
            }
            std::fs::write(&output, &archive).map_err(|e| CliError::io(e.to_string()))?;
            log_event(json!({
                "event": "finish.package.complete",
                "output": output.display().to_string(),
                "bytes": archive.len(),
                "sha256": sha256_hex(&archive),
                "entries": entries.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            }));
            Ok(())
        }
    }
}
