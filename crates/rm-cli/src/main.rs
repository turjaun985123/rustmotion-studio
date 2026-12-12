//! `rustmotion` CLI: scaffold, validate, preview, render, and verify
//! RustMotion projects without a GUI. All status output is one JSON
//! object per line so AI agents and CI can parse it reliably.
//!
//! Exit codes: 0 success, 2 usage/validation, 3 render/GPU failure,
//! 4 I/O failure, 5 frame verification failure.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use image::GenericImageView;
use rm_character::Model;
use rm_core::Project;
use rm_render::{LoadedAssets, Renderer};
use sha2::{Digest, Sha256};

#[derive(Parser)]
#[command(name = "rustmotion", version, about = "RustMotion Studio CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold a new project directory with a working example scene.
    New {
        /// Directory to create (must not already contain files).
        dir: PathBuf,
    },
    /// Validate a project directory or project.ron file.
    Validate {
        /// Project directory or .ron file.
        project: PathBuf,
    },
    /// Render a frame range to a PNG sequence plus render-manifest.json.
    Render {
        /// Project directory or .ron file.
        project: PathBuf,
        /// Frame range, e.g. 0-59 (inclusive) or a single frame.
        #[arg(long)]
        frames: String,
        /// Output directory for frame_XXXXXX.png files.
        #[arg(long)]
        output: PathBuf,
        /// Override project width.
        #[arg(long)]
        width: Option<u32>,
        /// Override project height.
        #[arg(long)]
        height: Option<u32>,
        /// Require the software (fallback) adapter — CI proof mode.
        #[arg(long)]
        force_fallback_adapter: bool,
    },
    /// Render a single frame to one PNG file.
    Preview {
        /// Project directory or .ron file.
        project: PathBuf,
        /// Frame number to render.
        #[arg(long, default_value_t = 0)]
        frame: u64,
        /// Output PNG file.
        #[arg(long)]
        output: PathBuf,
        /// Require the software (fallback) adapter — CI proof mode.
        #[arg(long)]
        force_fallback_adapter: bool,
    },
    /// Inspect a glTF/GLB model: joints, clips, meshes, materials
    /// as JSON — the AI-agent-facing asset manifest.
    Inspect {
        /// Path to a .glb or .gltf file.
        model: PathBuf,
    },
    /// Verify a rendered frame sequence: count, dimensions,
    /// non-blank content, and motion between first/mid frames.
    /// This is the seed of distributed-render verification.
    VerifyFrames {
        /// Directory containing frame_*.png files.
        dir: PathBuf,
        #[arg(long)]
        expect_count: usize,
        #[arg(long)]
        width: u32,
        #[arg(long)]
        height: u32,
    },
}

#[derive(Debug)]
struct CliError {
    code: u8,
    message: String,
}

impl CliError {
    fn validation(message: impl Into<String>) -> Self {
        Self {
            code: 2,
            message: message.into(),
        }
    }
    fn render(message: impl Into<String>) -> Self {
        Self {
            code: 3,
            message: message.into(),
        }
    }
    fn io(message: impl Into<String>) -> Self {
        Self {
            code: 4,
            message: message.into(),
        }
    }
    fn verify(message: impl Into<String>) -> Self {
        Self {
            code: 5,
            message: message.into(),
        }
    }
}

fn log_event(value: serde_json::Value) {
    println!("{value}");
}

fn load_project(path: &Path) -> Result<(Project, PathBuf), CliError> {
    Project::load(path).map_err(|e| CliError::validation(e.to_string()))
}

/// Directory asset paths resolve against (the project file's dir).
fn project_dir(file: &Path) -> PathBuf {
    file.parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Load character assets, surfacing missing files / unknown clips
/// as validation errors.
fn load_assets(project: &Project, file: &Path) -> Result<LoadedAssets, CliError> {
    LoadedAssets::load(project, &project_dir(file)).map_err(|e| CliError::validation(e.to_string()))
}

fn parse_frame_range(text: &str) -> Result<(u64, u64), CliError> {
    let bad = || {
        CliError::validation(format!(
            "invalid --frames '{text}'; expected START-END (inclusive) or a single frame"
        ))
    };
    match text.split_once('-') {
        Some((start, end)) => {
            let start: u64 = start.trim().parse().map_err(|_| bad())?;
            let end: u64 = end.trim().parse().map_err(|_| bad())?;
            if end < start {
                return Err(bad());
            }
            Ok((start, end))
        }
        None => {
            let frame: u64 = text.trim().parse().map_err(|_| bad())?;
            Ok((frame, frame))
        }
    }
}

const SCAFFOLD_PROJECT: &str = r#"// RustMotion Studio project. Colors are linear-space;
// the renderer outputs sRGB PNGs. Render with:
//   rustmotion render . --frames 0-59 --output output/frames
(
    format_version: 2,
    name: "__NAME__",
    width: 640,
    height: 360,
    fps: 30,
    duration_frames: 60,
    background: (r: 0.015, g: 0.025, b: 0.06, a: 1.0),
    camera: (
        position: (x: 3.2, y: 2.0, z: 4.6),
        look_at: (x: 0.0, y: 0.0, z: 0.0),
        fov_degrees: 45.0,
        near: 0.1,
        far: 100.0,
    ),
    lights: (
        directional: Some((
            direction: (x: -0.5, y: 1.0, z: 0.45),
            color: (r: 1.0, g: 0.95, b: 0.88, a: 1.0),
            intensity: 1.15,
        )),
        ambient: (
            color: (r: 0.7, g: 0.8, b: 1.0, a: 1.0),
            intensity: 0.28,
        ),
    ),
    objects: [
        (
            id: "ground",
            kind: Plane,
            transform: (
                position: (x: 0.0, y: -0.75, z: 0.0),
                rotation_euler_deg: (x: 0.0, y: 0.0, z: 0.0),
                scale: (x: 14.0, y: 1.0, z: 14.0),
            ),
            material: (base_color: (r: 0.10, g: 0.14, b: 0.12, a: 1.0)),
        ),
        (
            id: "cube",
            kind: Cube,
            transform: (
                position: (x: 0.0, y: 0.0, z: 0.0),
                rotation_euler_deg: (x: 18.0, y: 0.0, z: 0.0),
                scale: (x: 1.25, y: 1.25, z: 1.25),
            ),
            material: (base_color: (r: 0.85, g: 0.30, b: 0.05, a: 1.0)),
        ),
    ],
    tracks: [
        (
            target: "cube",
            property: RotationEulerDeg,
            loop_mode: Once,
            keys: [
                (time: 0.0, value: (x: 18.0, y: 0.0, z: 0.0), easing: Linear),
                (time: 2.0, value: (x: 18.0, y: 360.0, z: 0.0), easing: Linear),
            ],
        ),
    ],
)
"#;

fn cmd_new(dir: &Path) -> Result<(), CliError> {
    if dir.exists() {
        let mut entries = std::fs::read_dir(dir)
            .map_err(|e| CliError::io(format!("cannot read {}: {e}", dir.display())))?;
        if entries.next().is_some() {
            return Err(CliError::validation(format!(
                "{} already exists and is not empty",
                dir.display()
            )));
        }
    }
    std::fs::create_dir_all(dir)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", dir.display())))?;
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "my-film".to_string());
    let text = SCAFFOLD_PROJECT.replace("__NAME__", &name.replace('"', ""));
    // Prove the scaffold is valid before writing it.
    Project::from_ron(&text).map_err(|e| CliError::validation(e.to_string()))?;
    let file = dir.join(rm_core::PROJECT_FILE_NAME);
    std::fs::write(&file, text)
        .map_err(|e| CliError::io(format!("cannot write {}: {e}", file.display())))?;
    log_event(serde_json::json!({
        "event": "project.created",
        "path": file.display().to_string(),
        "name": name,
    }));
    Ok(())
}

fn cmd_validate(path: &Path) -> Result<(), CliError> {
    let (project, file) = load_project(path)?;
    // Open referenced GLB assets and check named clips exist, so a
    // typo fails validation instead of a render at frame 500.
    let assets = load_assets(&project, &file)?;
    log_event(serde_json::json!({
        "event": "project.valid",
        "path": file.display().to_string(),
        "name": project.name,
        "format_version": project.format_version,
        "width": project.width,
        "height": project.height,
        "fps": project.fps,
        "duration_frames": project.duration_frames,
        "objects": project.objects.len(),
        "tracks": project.tracks.len(),
        "characters": project.characters.len(),
        "character_assets_loaded": assets.len(),
        "actions": project.actions.len(),
        "camera_track": project.camera_track.is_some(),
    }));
    Ok(())
}

fn cmd_inspect(path: &Path) -> Result<(), CliError> {
    let model = Model::load(path).map_err(|e| CliError::validation(e.to_string()))?;
    let report = model.inspect();
    log_event(serde_json::json!({
        "event": "model.inspect",
        "path": path.display().to_string(),
        "report": report,
    }));
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn cmd_render(
    path: &Path,
    frames: &str,
    output: &Path,
    width: Option<u32>,
    height: Option<u32>,
    force_fallback_adapter: bool,
) -> Result<(), CliError> {
    let (project, file) = load_project(path)?;
    let (start, end) = parse_frame_range(frames)?;
    let width = width.unwrap_or(project.width);
    let height = height.unwrap_or(project.height);
    if width == 0 || height == 0 {
        return Err(CliError::validation("width/height must be positive"));
    }
    std::fs::create_dir_all(output)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", output.display())))?;

    let assets = load_assets(&project, &file)?;
    let renderer =
        Renderer::new(force_fallback_adapter).map_err(|e| CliError::render(e.to_string()))?;
    let adapter = renderer.adapter_info().clone();
    log_event(serde_json::json!({
        "event": "render.start",
        "project": project.name,
        "frames": [start, end],
        "width": width,
        "height": height,
        "fps": project.fps,
        "characters": project.characters.len(),
        "adapter": adapter,
    }));

    let mut frame_files = Vec::new();
    for frame in start..=end {
        let rendered = renderer
            .render_frame_with_assets(&project, &assets, frame, width, height)
            .map_err(|e| CliError::render(e.to_string()))?;
        let name = format!("frame_{frame:06}.png");
        rendered
            .save_png(&output.join(&name))
            .map_err(|e| CliError::io(e.to_string()))?;
        frame_files.push(name);
    }

    let project_bytes = std::fs::read(&file)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))?;
    let manifest = serde_json::json!({
        "tool": "rustmotion",
        "tool_version": env!("CARGO_PKG_VERSION"),
        "project_name": project.name,
        "project_file": file.display().to_string(),
        "project_sha256": sha256_hex(&project_bytes),
        "format_version": project.format_version,
        "frame_start": start,
        "frame_end": end,
        "frame_count": frame_files.len(),
        "width": width,
        "height": height,
        "fps": project.fps,
        "characters": project.characters.iter().map(|c| serde_json::json!({
            "id": c.id,
            "asset": c.asset,
            "root_motion": c.root_motion,
        })).collect::<Vec<_>>(),
        "adapter": adapter,
        "frames": frame_files,
    });
    let manifest_path = output.join("render-manifest.json");
    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).expect("manifest serializes"),
    )
    .map_err(|e| CliError::io(format!("cannot write {}: {e}", manifest_path.display())))?;

    log_event(serde_json::json!({
        "event": "render.complete",
        "frames_rendered": frame_files.len(),
        "output": output.display().to_string(),
        "manifest": manifest_path.display().to_string(),
    }));
    Ok(())
}

fn cmd_preview(
    path: &Path,
    frame: u64,
    output: &Path,
    force_fallback_adapter: bool,
) -> Result<(), CliError> {
    let (project, file) = load_project(path)?;
    let assets = load_assets(&project, &file)?;
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CliError::io(format!("cannot create {}: {e}", parent.display())))?;
        }
    }
    let renderer =
        Renderer::new(force_fallback_adapter).map_err(|e| CliError::render(e.to_string()))?;
    let rendered = renderer
        .render_frame_with_assets(&project, &assets, frame, project.width, project.height)
        .map_err(|e| CliError::render(e.to_string()))?;
    rendered
        .save_png(output)
        .map_err(|e| CliError::io(e.to_string()))?;
    log_event(serde_json::json!({
        "event": "preview.complete",
        "frame": frame,
        "output": output.display().to_string(),
        "adapter": renderer.adapter_info(),
    }));
    Ok(())
}

/// Luminance standard deviation of an RGBA buffer (0 for a flat image).
fn luminance_stddev(rgba: &[u8]) -> f64 {
    let pixels = rgba.len() / 4;
    if pixels == 0 {
        return 0.0;
    }
    let luminance = |i: usize| {
        0.2126 * rgba[i * 4] as f64
            + 0.7152 * rgba[i * 4 + 1] as f64
            + 0.0722 * rgba[i * 4 + 2] as f64
    };
    let mean = (0..pixels).map(luminance).sum::<f64>() / pixels as f64;
    let variance = (0..pixels)
        .map(|i| (luminance(i) - mean).powi(2))
        .sum::<f64>()
        / pixels as f64;
    variance.sqrt()
}

/// Mean absolute per-channel difference between two RGBA buffers.
fn mean_abs_diff(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::INFINITY;
    }
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (*x as f64 - *y as f64).abs())
        .sum::<f64>()
        / a.len() as f64
}

fn cmd_verify_frames(
    dir: &Path,
    expect_count: usize,
    width: u32,
    height: u32,
) -> Result<(), CliError> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", dir.display())))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with("frame_"))
                .unwrap_or(false)
                && p.extension().map(|e| e == "png").unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut failures: Vec<String> = Vec::new();
    if files.len() != expect_count {
        failures.push(format!(
            "expected {expect_count} frames, found {}",
            files.len()
        ));
    }

    let mut buffers: Vec<Vec<u8>> = Vec::new();
    for file in &files {
        let img = image::open(file)
            .map_err(|e| CliError::io(format!("cannot open {}: {e}", file.display())))?;
        let (w, h) = img.dimensions();
        if w != width || h != height {
            failures.push(format!(
                "{} is {w}x{h}, expected {width}x{height}",
                file.display()
            ));
        }
        buffers.push(img.to_rgba8().into_raw());
    }

    let stddevs: Vec<f64> = buffers.iter().map(|b| luminance_stddev(b)).collect();
    let min_stddev = stddevs.iter().copied().fold(f64::INFINITY, f64::min);
    // A real shaded scene has substantial variance; a blank or
    // clear-color-only frame is near zero.
    if !buffers.is_empty() && min_stddev < 2.0 {
        failures.push(format!(
            "frame content looks blank (min luminance stddev {min_stddev:.3} < 2.0)"
        ));
    }

    let motion_diff = if buffers.len() >= 2 {
        mean_abs_diff(&buffers[0], &buffers[buffers.len() / 2])
    } else {
        0.0
    };
    if buffers.len() >= 2 && motion_diff < 0.5 {
        failures.push(format!(
            "first and mid frames barely differ (mean abs diff {motion_diff:.3} < 0.5); animation may not be moving"
        ));
    }

    log_event(serde_json::json!({
        "event": "verify_frames.report",
        "dir": dir.display().to_string(),
        "frame_count": files.len(),
        "expected_count": expect_count,
        "width": width,
        "height": height,
        "min_luminance_stddev": if min_stddev.is_finite() { min_stddev } else { 0.0 },
        "first_mid_mean_abs_diff": motion_diff,
        "failures": failures,
    }));

    if failures.is_empty() {
        Ok(())
    } else {
        Err(CliError::verify(failures.join("; ")))
    }
}

fn run(cli: Cli) -> Result<(), CliError> {
    match cli.command {
        Command::New { dir } => cmd_new(&dir),
        Command::Validate { project } => cmd_validate(&project),
        Command::Render {
            project,
            frames,
            output,
            width,
            height,
            force_fallback_adapter,
        } => cmd_render(
            &project,
            &frames,
            &output,
            width,
            height,
            force_fallback_adapter,
        ),
        Command::Preview {
            project,
            frame,
            output,
            force_fallback_adapter,
        } => cmd_preview(&project, frame, &output, force_fallback_adapter),
        Command::Inspect { model } => cmd_inspect(&model),
        Command::VerifyFrames {
            dir,
            expect_count,
            width,
            height,
        } => cmd_verify_frames(&dir, expect_count, width, height),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::from(0),
        Err(error) => {
            eprintln!(
                "{}",
                serde_json::json!({"event": "error", "code": error.code, "message": error.message})
            );
            ExitCode::from(error.code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_range_parsing() {
        assert_eq!(parse_frame_range("0-59").unwrap(), (0, 59));
        assert_eq!(parse_frame_range("7").unwrap(), (7, 7));
        assert!(parse_frame_range("59-0").is_err());
        assert!(parse_frame_range("abc").is_err());
        assert!(parse_frame_range("").is_err());
    }

    #[test]
    fn scaffold_project_is_valid() {
        let text = SCAFFOLD_PROJECT.replace("__NAME__", "demo");
        let project = Project::from_ron(&text).expect("scaffold parses and validates");
        assert_eq!(project.name, "demo");
        assert_eq!(project.objects.len(), 2);
    }

    #[test]
    fn blank_frame_has_zero_stddev_and_no_motion() {
        let blank = [10u8, 20, 30, 255].repeat(100);
        assert_eq!(luminance_stddev(&blank), 0.0);
        assert_eq!(mean_abs_diff(&blank, &blank), 0.0);
        let mut varied = blank.clone();
        varied[0] = 250;
        assert!(luminance_stddev(&varied) > 0.0);
        assert!(mean_abs_diff(&blank, &varied) > 0.0);
    }
}
