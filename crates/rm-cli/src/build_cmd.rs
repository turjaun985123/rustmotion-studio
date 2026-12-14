//! `rustmotion build` (RM-0054): the complete
//! validate → render → mix → encode pipeline as one verb.
//!
//! `export` already renders + mixes + encodes, but it does not
//! run the standalone `validate` gate first (asset opening,
//! audio decode, hashed-asset verification) and it reports
//! through log events only. `build` is the CI/agent verb: it
//! runs the four stages in order, stops at the first failure,
//! attributes that failure to its stage, and emits one
//! structured [`BuildReport`] (JSON) describing every stage —
//! completed, failed, or skipped — plus the ffprobe facts of
//! the encoded output. A green build therefore carries its
//! own proof; a red build says exactly which stage broke.
//!
//! Stage implementations are the existing command functions,
//! not copies: `cmd_validate`, `cmd_render`, `cmd_mix`, and
//! `rm_encoding::encode_mp4` + `validate_report_for_codec`
//! (the same encode/verify pair `export` uses). The
//! orchestration core ([`execute_plan`]) is pure with respect
//! to stage execution — it takes a stage runner — so plan,
//! report, and failure-attribution logic are unit-tested
//! without a GPU or FFmpeg.

use std::path::{Path, PathBuf};

use clap::Args;
use rm_compositor::subtitles;
use rm_core::Project;
use serde::Serialize;
use serde_json::{json, Value};

use crate::{cmd_mix, cmd_render, cmd_validate, load_project, log_event, CliError, GovernanceArgs};

/// Arguments for `rustmotion build`.
#[derive(Args, Debug, Clone)]
pub struct BuildArgs {
    /// Project directory or .ron file.
    pub project: PathBuf,
    /// Output MP4 file.
    #[arg(long)]
    pub output: PathBuf,
    /// draft | standard | high
    #[arg(long, default_value = "standard")]
    pub quality: String,
    /// Video codec: h264 | hevc | av1 | vp9.
    #[arg(long, default_value = "h264")]
    pub codec: String,
    /// Directory for rendered frames + mix.wav + subtitles.srt
    /// (default: `<output-stem>.frames` beside the output).
    /// An explicit directory is always kept.
    #[arg(long)]
    pub frames_dir: Option<PathBuf>,
    /// Keep the default frames directory after a successful
    /// build (default: removed; the MP4 + report remain).
    #[arg(long)]
    pub keep_frames: bool,
    /// Do not embed a mov_text soft subtitle track (burn-in
    /// subtitles are unaffected).
    #[arg(long)]
    pub no_soft_subtitles: bool,
    /// Two-pass loudness normalization to -14 LUFS.
    #[arg(long)]
    pub loudnorm: bool,
    /// Require the software (fallback) adapter — CI proof mode.
    #[arg(long)]
    pub force_fallback_adapter: bool,
    #[command(flatten)]
    pub governance: GovernanceArgs,
}

/// The four build stages, in execution order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildStage {
    Validate,
    Render,
    Mix,
    Encode,
}

impl BuildStage {
    pub const ALL: [BuildStage; 4] = [
        BuildStage::Validate,
        BuildStage::Render,
        BuildStage::Mix,
        BuildStage::Encode,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            BuildStage::Validate => "validate",
            BuildStage::Render => "render",
            BuildStage::Mix => "mix",
            BuildStage::Encode => "encode",
        }
    }

    /// Exit code a failure in this stage maps to when the
    /// stage runner does not supply a more specific one
    /// (mirrors the CLI exit-code contract).
    pub fn default_exit_code(self) -> u8 {
        match self {
            BuildStage::Validate => 2,
            BuildStage::Render => 3,
            BuildStage::Mix => 2,
            BuildStage::Encode => 6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Completed,
    Failed,
    Skipped,
}

/// One stage's outcome in a [`BuildReport`].
#[derive(Debug, Clone, Serialize)]
pub struct StageOutcome {
    pub stage: BuildStage,
    pub status: StageStatus,
    /// Stage-specific facts (frame count, mix path, probe
    /// summary, ...); empty object when there is nothing to
    /// report.
    pub detail: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Project facts the plan is built from (loaded once, before
/// any stage runs).
#[derive(Debug, Clone)]
pub struct ProjectFacts {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_frames: u64,
    pub subtitle_cues: usize,
}

impl ProjectFacts {
    pub fn from_project(project: &Project) -> ProjectFacts {
        ProjectFacts {
            name: project.name.clone(),
            width: project.width,
            height: project.height,
            fps: project.fps,
            duration_frames: project.duration_frames,
            subtitle_cues: subtitles::cues_from_project(project).len(),
        }
    }
}

/// Everything one build will do, resolved before stage one.
/// Pure data: [`plan_build`] validates options against project
/// facts without touching the filesystem or a GPU.
#[derive(Debug, Clone, Serialize)]
pub struct BuildPlan {
    pub project: PathBuf,
    pub project_name: String,
    pub output: PathBuf,
    pub frames_dir: PathBuf,
    /// True when the frames directory survives a successful
    /// build (explicit `--frames-dir` or `--keep-frames`).
    pub frames_kept: bool,
    pub mix_wav: PathBuf,
    /// Soft-subtitle SRT to embed; `None` when the project has
    /// no cues or `--no-soft-subtitles` was passed.
    pub subtitles_srt: Option<PathBuf>,
    pub quality: String,
    pub codec: String,
    pub loudnorm: bool,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u64,
}

/// A stage failure with its exit code. The orchestration core
/// attributes it to the stage that produced it.
#[derive(Debug, Clone)]
pub struct StageError {
    pub message: String,
    pub exit_code: u8,
}

impl StageError {
    pub fn new(message: impl Into<String>, exit_code: u8) -> StageError {
        StageError {
            message: message.into(),
            exit_code,
        }
    }
}

impl From<CliError> for StageError {
    fn from(error: CliError) -> StageError {
        StageError {
            message: error.message,
            exit_code: error.code,
        }
    }
}

/// Structured result of one build, success or failure.
#[derive(Debug, Clone, Serialize)]
pub struct BuildReport {
    pub success: bool,
    pub project: String,
    pub project_name: String,
    pub output: String,
    pub frames_dir: String,
    pub frames_kept: bool,
    pub quality: String,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u64,
    pub stages: Vec<StageOutcome>,
    /// Stage that failed; `None` on success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_stage: Option<BuildStage>,
    /// ffprobe report of the encoded MP4 (encode stage).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<Value>,
    /// ffprobe validation failures; empty on a verified build.
    pub validation_failures: Vec<String>,
}

impl BuildReport {
    fn from_plan(plan: &BuildPlan) -> BuildReport {
        BuildReport {
            success: false,
            project: plan.project.display().to_string(),
            project_name: plan.project_name.clone(),
            output: plan.output.display().to_string(),
            frames_dir: plan.frames_dir.display().to_string(),
            frames_kept: plan.frames_kept,
            quality: plan.quality.clone(),
            codec: plan.codec.clone(),
            width: plan.width,
            height: plan.height,
            fps: plan.fps,
            frame_count: plan.frame_count,
            stages: Vec::new(),
            failed_stage: None,
            probe: None,
            validation_failures: Vec::new(),
        }
    }
}

/// A failed build: the full report (with per-stage outcomes)
/// plus the failing stage and the CLI exit code to return.
#[derive(Debug)]
pub struct BuildFailure {
    pub report: BuildReport,
    pub stage: BuildStage,
    pub message: String,
    pub exit_code: u8,
}

impl BuildFailure {
    pub fn into_cli_error(self) -> CliError {
        CliError {
            code: self.exit_code,
            message: format!(
                "build failed at {} stage: {}",
                self.stage.as_str(),
                self.message
            ),
        }
    }
}

impl std::fmt::Display for BuildFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "build failed at {} stage: {}",
            self.stage.as_str(),
            self.message
        )
    }
}
impl std::error::Error for BuildFailure {}

/// Resolve and validate a build plan. Rejects (exit 2)
/// unknown quality/codec, a non-MP4 output name, and empty
/// timelines before any stage runs.
pub fn plan_build(args: &BuildArgs, facts: &ProjectFacts) -> Result<BuildPlan, CliError> {
    rm_encoding::Quality::parse(&args.quality).map_err(|e| CliError::validation(e.to_string()))?;
    let codec =
        rm_encoding::Codec::parse(&args.codec).map_err(|e| CliError::validation(e.to_string()))?;
    if codec == rm_encoding::Codec::ProRes {
        return Err(CliError::validation(
            "build encodes MP4; ProRes needs a MOV container \
             (use `rustmotion finish export --codec prores`)",
        ));
    }
    if args
        .output
        .extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
        != Some("mp4".to_string())
    {
        return Err(CliError::validation(format!(
            "build output {} must end in .mp4",
            args.output.display()
        )));
    }
    if facts.duration_frames == 0 || facts.fps == 0 {
        return Err(CliError::validation(
            "project has an empty timeline (duration_frames/fps is 0)",
        ));
    }
    let explicit_frames_dir = args.frames_dir.is_some();
    let frames_dir = args
        .frames_dir
        .clone()
        .unwrap_or_else(|| default_frames_dir(&args.output));
    let subtitles_srt = if facts.subtitle_cues > 0 && !args.no_soft_subtitles {
        Some(frames_dir.join("subtitles.srt"))
    } else {
        None
    };
    Ok(BuildPlan {
        project: args.project.clone(),
        project_name: facts.name.clone(),
        output: args.output.clone(),
        mix_wav: frames_dir.join("mix.wav"),
        frames_dir,
        frames_kept: explicit_frames_dir || args.keep_frames,
        subtitles_srt,
        quality: args.quality.clone(),
        codec: args.codec.clone(),
        loudnorm: args.loudnorm,
        width: facts.width,
        height: facts.height,
        fps: facts.fps,
        frame_count: facts.duration_frames,
    })
}

/// Orchestration core: run the four stages in order through
/// `run_stage`, stop at the first failure, mark the remaining
/// stages skipped, and attribute the failure. The encode
/// stage's detail may carry `probe` and `validation_failures`
/// keys, which are lifted into the report; non-empty
/// validation failures fail the build at the encode stage
/// (exit 5) even when ffmpeg itself succeeded.
#[allow(clippy::result_large_err)] // BuildFailure is the structured report
pub fn execute_plan<F>(plan: &BuildPlan, mut run_stage: F) -> Result<BuildReport, BuildFailure>
where
    F: FnMut(BuildStage, &BuildPlan) -> Result<Value, StageError>,
{
    let mut report = BuildReport::from_plan(plan);
    for (index, stage) in BuildStage::ALL.into_iter().enumerate() {
        match run_stage(stage, plan) {
            Ok(detail) => {
                if stage == BuildStage::Encode {
                    if let Some(probe) = detail.get("probe") {
                        report.probe = Some(probe.clone());
                    }
                    if let Some(failures) = detail.get("validation_failures") {
                        if let Ok(failures) =
                            serde_json::from_value::<Vec<String>>(failures.clone())
                        {
                            report.validation_failures = failures;
                        }
                    }
                }
                report.stages.push(StageOutcome {
                    stage,
                    status: StageStatus::Completed,
                    detail,
                    error: None,
                });
                if stage == BuildStage::Encode && !report.validation_failures.is_empty() {
                    let message = format!(
                        "encoded MP4 failed ffprobe validation: {}",
                        report.validation_failures.join("; ")
                    );
                    // The encode ran but its output did not
                    // verify: record the stage as failed so the
                    // report never shows four green stages on a
                    // red build.
                    if let Some(last) = report.stages.last_mut() {
                        last.status = StageStatus::Failed;
                        last.error = Some(message.clone());
                    }
                    report.failed_stage = Some(stage);
                    return Err(BuildFailure {
                        report,
                        stage,
                        message,
                        exit_code: 5,
                    });
                }
            }
            Err(error) => {
                report.stages.push(StageOutcome {
                    stage,
                    status: StageStatus::Failed,
                    detail: json!({}),
                    error: Some(error.message.clone()),
                });
                for skipped in &BuildStage::ALL[index + 1..] {
                    report.stages.push(StageOutcome {
                        stage: *skipped,
                        status: StageStatus::Skipped,
                        detail: json!({}),
                        error: None,
                    });
                }
                report.failed_stage = Some(stage);
                return Err(BuildFailure {
                    report,
                    stage,
                    message: error.message,
                    exit_code: error.exit_code,
                });
            }
        }
    }
    report.success = true;
    Ok(report)
}

/// Run one real build. Emits `build.start`, per-stage log
/// events from the reused stage commands, and a final
/// `build.complete` / `build.failed` event carrying the full
/// structured report.
#[allow(clippy::result_large_err)]
pub fn run_build(args: &BuildArgs) -> Result<BuildReport, BuildFailure> {
    let (project, _file) = load_project(&args.project).map_err(|error| {
        // Plan-less failure: attribute to validate, the first
        // stage that would have loaded the project.
        let facts = ProjectFacts {
            name: String::new(),
            width: 0,
            height: 0,
            fps: 0,
            duration_frames: 0,
            subtitle_cues: 0,
        };
        let plan = BuildPlan {
            project: args.project.clone(),
            project_name: facts.name.clone(),
            output: args.output.clone(),
            frames_dir: args
                .frames_dir
                .clone()
                .unwrap_or_else(|| default_frames_dir(&args.output)),
            frames_kept: args.frames_dir.is_some() || args.keep_frames,
            mix_wav: PathBuf::new(),
            subtitles_srt: None,
            quality: args.quality.clone(),
            codec: args.codec.clone(),
            loudnorm: args.loudnorm,
            width: 0,
            height: 0,
            fps: 0,
            frame_count: 0,
        };
        let mut report = BuildReport::from_plan(&plan);
        report.failed_stage = Some(BuildStage::Validate);
        report.stages = BuildStage::ALL
            .into_iter()
            .map(|stage| StageOutcome {
                stage,
                status: if stage == BuildStage::Validate {
                    StageStatus::Failed
                } else {
                    StageStatus::Skipped
                },
                detail: json!({}),
                error: (stage == BuildStage::Validate).then(|| error.message.clone()),
            })
            .collect();
        BuildFailure {
            report,
            stage: BuildStage::Validate,
            message: error.message.clone(),
            exit_code: error.code,
        }
    })?;
    let facts = ProjectFacts::from_project(&project);
    let plan = plan_build(args, &facts).map_err(|error| {
        let mut report = BuildReport::from_plan(&BuildPlan {
            project: args.project.clone(),
            project_name: facts.name.clone(),
            output: args.output.clone(),
            frames_dir: args
                .frames_dir
                .clone()
                .unwrap_or_else(|| default_frames_dir(&args.output)),
            frames_kept: args.frames_dir.is_some() || args.keep_frames,
            mix_wav: PathBuf::new(),
            subtitles_srt: None,
            quality: args.quality.clone(),
            codec: args.codec.clone(),
            loudnorm: args.loudnorm,
            width: facts.width,
            height: facts.height,
            fps: facts.fps,
            frame_count: facts.duration_frames,
        });
        report.failed_stage = Some(BuildStage::Validate);
        report.stages = BuildStage::ALL
            .into_iter()
            .map(|stage| StageOutcome {
                stage,
                status: if stage == BuildStage::Validate {
                    StageStatus::Failed
                } else {
                    StageStatus::Skipped
                },
                detail: json!({}),
                error: (stage == BuildStage::Validate).then(|| error.message.clone()),
            })
            .collect();
        BuildFailure {
            report,
            stage: BuildStage::Validate,
            message: error.message.clone(),
            exit_code: error.code,
        }
    })?;

    log_event(json!({
        "event": "build.start",
        "project": plan.project_name,
        "output": plan.output.display().to_string(),
        "frames_dir": plan.frames_dir.display().to_string(),
        "frame_count": plan.frame_count,
        "fps": plan.fps,
        "quality": plan.quality,
        "codec": plan.codec,
        "stages": ["validate", "render", "mix", "encode"],
    }));

    let result = execute_plan(&plan, |stage, plan| {
        run_real_stage(stage, plan, args, &project)
    });

    match &result {
        Ok(report) => {
            if !plan.frames_kept {
                let _ = std::fs::remove_dir_all(&plan.frames_dir);
            }
            log_event(json!({
                "event": "build.complete",
                "report": report,
            }));
        }
        Err(failure) => {
            // Frames stay on failure: they are the evidence for
            // debugging the stage that broke.
            log_event(json!({
                "event": "build.failed",
                "failed_stage": failure.stage.as_str(),
                "message": failure.message,
                "report": failure.report,
            }));
        }
    }
    result
}

fn run_real_stage(
    stage: BuildStage,
    plan: &BuildPlan,
    args: &BuildArgs,
    project: &Project,
) -> Result<Value, StageError> {
    match stage {
        BuildStage::Validate => {
            cmd_validate(&plan.project).map_err(StageError::from)?;
            Ok(json!({
                "project_name": plan.project_name,
                "duration_frames": plan.frame_count,
                "fps": plan.fps,
            }))
        }
        BuildStage::Render => {
            let frames = format!("0-{}", plan.frame_count - 1);
            cmd_render(
                &plan.project,
                &frames,
                &plan.frames_dir,
                None,
                None,
                args.force_fallback_adapter,
                None,
                &args.governance,
            )
            .map_err(StageError::from)?;
            Ok(json!({
                "frames_rendered": plan.frame_count,
                "frames_dir": plan.frames_dir.display().to_string(),
                "manifest": plan.frames_dir.join("render-manifest.json").display().to_string(),
            }))
        }
        BuildStage::Mix => {
            cmd_mix(&plan.project, &plan.mix_wav).map_err(StageError::from)?;
            Ok(json!({
                "mix_wav": plan.mix_wav.display().to_string(),
                "sample_rate": rm_audio::MIX_SAMPLE_RATE,
                "channels": rm_audio::MIX_CHANNELS,
            }))
        }
        BuildStage::Encode => {
            let quality = rm_encoding::Quality::parse(&plan.quality)
                .map_err(|e| StageError::new(e.to_string(), 2))?;
            let codec = rm_encoding::Codec::parse(&plan.codec)
                .map_err(|e| StageError::new(e.to_string(), 2))?;
            let limits = args
                .governance
                .resolve()
                .map_err(|e| StageError::new(e.message, e.code))?;
            if let Some(srt_path) = &plan.subtitles_srt {
                let cues = subtitles::cues_from_project(project);
                std::fs::write(srt_path, subtitles::to_srt(&cues)).map_err(|e| {
                    StageError::new(format!("cannot write {}: {e}", srt_path.display()), 4)
                })?;
            }
            let probe = rm_encoding::encode_mp4(&rm_encoding::EncodeRequest {
                frames_dir: plan.frames_dir.clone(),
                start_frame: 0,
                frame_count: plan.frame_count,
                fps: plan.fps,
                audio_wav: Some(plan.mix_wav.clone()),
                subtitles_srt: plan.subtitles_srt.clone(),
                output: plan.output.clone(),
                quality,
                codec,
                loudnorm: plan.loudnorm,
                chapters: project
                    .chapters()
                    .into_iter()
                    .map(|(start_seconds, title)| rm_encoding::Chapter {
                        start_seconds,
                        title,
                    })
                    .collect(),
                threads: limits.workers,
            })
            .map_err(|e| StageError::new(e.to_string(), BuildStage::Encode.default_exit_code()))?;
            let expected_duration = plan.frame_count as f64 / plan.fps as f64;
            let failures = rm_encoding::validate_report_for_codec(
                &probe,
                codec,
                plan.width,
                plan.height,
                plan.fps,
                expected_duration,
                true,
            );
            Ok(json!({
                "output": plan.output.display().to_string(),
                "probe": probe,
                "validation_failures": failures,
            }))
        }
    }
}

/// CLI entry point for `rustmotion build` (wired in main.rs).
pub fn cmd_build(args: BuildArgs) -> Result<(), CliError> {
    run_build(&args)
        .map(|_| ())
        .map_err(BuildFailure::into_cli_error)
}

/// Default frames directory for an output path
/// (`film.mp4` → `film.frames`). Exposed for tests/docs.
pub fn default_frames_dir(output: &Path) -> PathBuf {
    output.with_extension("frames")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> ProjectFacts {
        ProjectFacts {
            name: "fox-dialogue".to_string(),
            width: 640,
            height: 360,
            fps: 30,
            duration_frames: 360,
            subtitle_cues: 4,
        }
    }

    fn args() -> BuildArgs {
        BuildArgs {
            project: PathBuf::from("projects/examples/fox-dialogue"),
            output: PathBuf::from("output/fox.mp4"),
            quality: "standard".to_string(),
            codec: "h264".to_string(),
            frames_dir: None,
            keep_frames: false,
            no_soft_subtitles: false,
            loudnorm: false,
            force_fallback_adapter: true,
            governance: GovernanceArgs::default(),
        }
    }

    #[test]
    fn plan_resolves_defaults_and_subtitle_track() {
        let plan = plan_build(&args(), &facts()).expect("plan");
        assert_eq!(plan.frames_dir, PathBuf::from("output/fox.frames"));
        assert_eq!(plan.mix_wav, PathBuf::from("output/fox.frames/mix.wav"));
        assert_eq!(
            plan.subtitles_srt,
            Some(PathBuf::from("output/fox.frames/subtitles.srt"))
        );
        assert!(!plan.frames_kept);
        assert_eq!(plan.frame_count, 360);
        assert_eq!(
            default_frames_dir(Path::new("a/b.mp4")),
            PathBuf::from("a/b.frames")
        );

        let mut no_cues = facts();
        no_cues.subtitle_cues = 0;
        let plan = plan_build(&args(), &no_cues).expect("plan without cues");
        assert_eq!(plan.subtitles_srt, None);

        let mut explicit = args();
        explicit.frames_dir = Some(PathBuf::from("work/frames"));
        let plan = plan_build(&explicit, &facts()).expect("explicit frames dir");
        assert!(plan.frames_kept, "explicit frames dir is always kept");
        assert_eq!(plan.mix_wav, PathBuf::from("work/frames/mix.wav"));
    }

    #[test]
    fn plan_rejects_bad_options_before_any_stage() {
        let mut bad = args();
        bad.quality = "ultra".to_string();
        assert_eq!(plan_build(&bad, &facts()).expect_err("quality").code, 2);

        let mut bad = args();
        bad.codec = "prores".to_string();
        assert_eq!(plan_build(&bad, &facts()).expect_err("prores").code, 2);

        let mut bad = args();
        bad.output = PathBuf::from("output/fox.mov");
        assert_eq!(plan_build(&bad, &facts()).expect_err("extension").code, 2);

        let mut empty = facts();
        empty.duration_frames = 0;
        assert_eq!(plan_build(&args(), &empty).expect_err("empty").code, 2);
    }

    #[test]
    fn execute_plan_runs_stages_in_order_and_reports_success() {
        let plan = plan_build(&args(), &facts()).expect("plan");
        let mut seen = Vec::new();
        let report = execute_plan(&plan, |stage, _plan| {
            seen.push(stage);
            Ok(match stage {
                BuildStage::Encode => json!({
                    "probe": {"duration_seconds": 12.0},
                    "validation_failures": [],
                }),
                _ => json!({}),
            })
        })
        .expect("build succeeds");
        assert_eq!(seen, BuildStage::ALL);
        assert!(report.success);
        assert_eq!(report.failed_stage, None);
        assert_eq!(report.stages.len(), 4);
        assert!(report
            .stages
            .iter()
            .all(|s| s.status == StageStatus::Completed));
        assert_eq!(
            report.probe.as_ref().expect("probe")["duration_seconds"],
            12.0
        );
        let text = serde_json::to_string(&report).expect("report serializes");
        assert!(text.contains("\"success\":true"));
        assert!(text.contains("\"stage\":\"encode\""));
    }

    #[test]
    fn execute_plan_attributes_failure_and_skips_the_rest() {
        let plan = plan_build(&args(), &facts()).expect("plan");
        for failing in BuildStage::ALL {
            let failure = execute_plan(&plan, |stage, _plan| {
                if stage == failing {
                    Err(StageError::new(
                        format!("{} broke", stage.as_str()),
                        stage.default_exit_code(),
                    ))
                } else {
                    Ok(json!({}))
                }
            })
            .expect_err("build fails");
            assert_eq!(failure.stage, failing);
            assert_eq!(failure.exit_code, failing.default_exit_code());
            assert!(!failure.report.success);
            assert_eq!(failure.report.failed_stage, Some(failing));
            assert_eq!(failure.report.stages.len(), 4);
            let index = BuildStage::ALL.iter().position(|s| *s == failing).unwrap();
            for (i, outcome) in failure.report.stages.iter().enumerate() {
                let expected = if i < index {
                    StageStatus::Completed
                } else if i == index {
                    StageStatus::Failed
                } else {
                    StageStatus::Skipped
                };
                assert_eq!(outcome.status, expected, "stage {i} when {failing:?} fails");
            }
            assert_eq!(
                failure.report.stages[index].error.as_deref(),
                Some(format!("{} broke", failing.as_str()).as_str())
            );
        }
    }

    #[test]
    fn probe_validation_failure_fails_encode_stage_with_exit_5() {
        let plan = plan_build(&args(), &facts()).expect("plan");
        let failure = execute_plan(&plan, |stage, _plan| {
            Ok(match stage {
                BuildStage::Encode => json!({
                    "probe": {"duration_seconds": 3.0},
                    "validation_failures": ["duration is 3.000s, expected 12.000s"],
                }),
                _ => json!({}),
            })
        })
        .expect_err("unverified output fails the build");
        assert_eq!(failure.stage, BuildStage::Encode);
        assert_eq!(failure.exit_code, 5);
        assert_eq!(failure.report.validation_failures.len(), 1);
        assert_eq!(
            failure.report.stages[3].status,
            StageStatus::Failed,
            "no four-green-stages report on a red build"
        );
        let cli_error = failure.into_cli_error();
        assert_eq!(cli_error.code, 5);
        assert!(cli_error.message.contains("encode stage"));
    }
}
