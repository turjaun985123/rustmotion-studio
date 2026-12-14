//! Video import with proxy generation and frame-rate metadata
//! (RM-1610).
//!
//! [`crate::assets::probe_asset`] can read ISO-BMFF box
//! metadata (timescale/duration/dimensions) from bytes alone,
//! but it cannot report a frame rate, a codec, or generate
//! derivatives — that needs a real decoder. This module is
//! that path: it drives `ffprobe`/`ffmpeg` as subprocesses
//! (the same external-tool pattern `rm-encoding` uses for
//! export), probes fps/duration/resolution/codec, generates a
//! low-resolution H.264 proxy and a poster frame, and
//! registers the result as [`AssetMetadata`] / [`AssetRef`]
//! with the frame-rate metadata preserved in `extra` and the
//! proxy recorded as a resolution variant.
//!
//! Honesty rules, same as the rest of the asset pipeline:
//! missing tools, undecodable files, and files with no video
//! stream are typed errors naming the problem — never a
//! fabricated probe, a silent skip, or a proxy that does not
//! exist. The proxy preserves the source frame rate exactly
//! (no fps conversion): frame-rate metadata is the point of
//! the import, so the proxy must not rewrite it.
//!
//! This is import/derivative generation only. It does not add
//! video playback to the renderer; a registered video asset is
//! inventory + proxy + poster until a timeline video-clip
//! surface consumes it.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::assets::{
    detect_format, kind_for_format, AssetKind, AssetMetadata, AssetVariant, ProvenanceRecord,
    MAX_ASSET_BYTES,
};
use crate::{sha256_hex, AssetRef, Project};

/// Typed failures for video probing/import.
#[derive(Debug, Clone, PartialEq)]
pub enum VideoImportError {
    /// `ffprobe`/`ffmpeg` not found on PATH.
    ToolMissing {
        tool: String,
    },
    /// A tool ran and failed; carries the stderr tail.
    ToolFailed {
        tool: String,
        code: String,
        stderr_tail: String,
    },
    Io(String),
    /// ffprobe output could not be parsed or lacked the fields
    /// a video import requires.
    Parse(String),
    Validation(String),
    Unsupported(String),
}

impl VideoImportError {
    pub fn code(&self) -> &'static str {
        match self {
            VideoImportError::ToolMissing { .. } => "video_tool_missing",
            VideoImportError::ToolFailed { .. } => "video_tool_failed",
            VideoImportError::Io(_) => "video_io",
            VideoImportError::Parse(_) => "video_probe_parse",
            VideoImportError::Validation(_) => "video_validation",
            VideoImportError::Unsupported(_) => "video_unsupported",
        }
    }
}

impl std::fmt::Display for VideoImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VideoImportError::ToolMissing { tool } => write!(
                f,
                "{tool} not found on PATH — install FFmpeg to import video \
                 (metadata-only probing via assets::probe_asset works without it)"
            ),
            VideoImportError::ToolFailed {
                tool,
                code,
                stderr_tail,
            } => write!(f, "{tool} failed (exit {code}): {stderr_tail}"),
            VideoImportError::Io(m)
            | VideoImportError::Parse(m)
            | VideoImportError::Validation(m)
            | VideoImportError::Unsupported(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for VideoImportError {}

pub type VideoImportResult<T> = Result<T, VideoImportError>;

/// Frame-rate / geometry / codec facts for one video file, as
/// reported by ffprobe. `fps_num`/`fps_den` keep the exact
/// rational (30000/1001 for 29.97) so frame-exact consumers
/// never have to reconstruct it from the float.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoProbe {
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pub fps: f64,
    pub duration_seconds: f64,
    /// Container-reported frame count when ffprobe provides it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_count: Option<u64>,
    pub has_audio: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    /// Container format name(s), e.g. `mov,mp4,m4a,3gp,...`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bit_rate: Option<u64>,
}

impl VideoProbe {
    /// Exact rational frame rate as `num/den`.
    pub fn fps_rational(&self) -> String {
        format!("{}/{}", self.fps_num, self.fps_den)
    }

    /// Frame count estimated from duration × fps when the
    /// container does not report one.
    pub fn estimated_frame_count(&self) -> u64 {
        self.frame_count
            .unwrap_or_else(|| (self.duration_seconds * self.fps).round() as u64)
    }
}

fn parse_rational(text: &str) -> Option<(u32, u32)> {
    let (num, den) = text.split_once('/')?;
    let num: u32 = num.trim().parse().ok()?;
    let den: u32 = den.trim().parse().ok()?;
    if num == 0 || den == 0 {
        return None;
    }
    Some((num, den))
}

/// Parse `ffprobe -show_streams -show_format -of json` output.
/// Pure; unit-tested on recorded ffprobe JSON without ffprobe
/// present. The first video stream wins; a file with no video
/// stream, zero dimensions, or no usable frame rate is a
/// typed parse error, not a zero-filled probe.
pub fn parse_ffprobe_json(text: &str) -> VideoImportResult<VideoProbe> {
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|e| VideoImportError::Parse(format!("ffprobe JSON: {e}")))?;
    let streams = value
        .get("streams")
        .and_then(|s| s.as_array())
        .ok_or_else(|| VideoImportError::Parse("ffprobe output has no streams".into()))?;
    let video = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(|v| v.as_str()) == Some("video"))
        .ok_or_else(|| {
            VideoImportError::Unsupported(
                "file has no video stream; import it as audio/image instead".into(),
            )
        })?;
    let audio = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(|v| v.as_str()) == Some("audio"));

    let codec = video
        .get("codec_name")
        .and_then(|v| v.as_str())
        .filter(|v| !v.is_empty() && *v != "unknown")
        .ok_or_else(|| VideoImportError::Parse("video stream has no codec_name".into()))?
        .to_string();
    let width = video
        .get("width")
        .and_then(|v| v.as_u64())
        .filter(|v| *v > 0)
        .ok_or_else(|| VideoImportError::Parse("video stream has no width".into()))?
        as u32;
    let height = video
        .get("height")
        .and_then(|v| v.as_u64())
        .filter(|v| *v > 0)
        .ok_or_else(|| VideoImportError::Parse("video stream has no height".into()))?
        as u32;

    // avg_frame_rate is the measured rate; r_frame_rate is the
    // container's nominal rate and the fallback when the
    // average is 0/0 (seen on some VFR captures).
    let (fps_num, fps_den) = video
        .get("avg_frame_rate")
        .and_then(|v| v.as_str())
        .and_then(parse_rational)
        .or_else(|| {
            video
                .get("r_frame_rate")
                .and_then(|v| v.as_str())
                .and_then(parse_rational)
        })
        .ok_or_else(|| {
            VideoImportError::Parse(
                "video stream reports no usable frame rate (avg_frame_rate/r_frame_rate)".into(),
            )
        })?;

    let duration_seconds = value
        .pointer("/format/duration")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .or_else(|| {
            video
                .get("duration")
                .and_then(|v| v.as_str())
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| *v > 0.0)
        })
        .ok_or_else(|| VideoImportError::Parse("ffprobe output has no duration".into()))?;

    let frame_count = video
        .get("nb_frames")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|v| *v > 0);
    let container = value
        .pointer("/format/format_name")
        .and_then(|v| v.as_str())
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    let bit_rate = value
        .pointer("/format/bit_rate")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<u64>().ok());

    Ok(VideoProbe {
        codec,
        width,
        height,
        fps_num,
        fps_den,
        fps: fps_num as f64 / fps_den as f64,
        duration_seconds,
        frame_count,
        has_audio: audio.is_some(),
        audio_codec: audio
            .and_then(|a| a.get("codec_name"))
            .and_then(|v| v.as_str())
            .map(str::to_string),
        container,
        bit_rate,
    })
}

fn run_tool(tool: &str, args: &[String]) -> VideoImportResult<String> {
    let output = Command::new(tool).args(args).output().map_err(|source| {
        if source.kind() == std::io::ErrorKind::NotFound {
            VideoImportError::ToolMissing {
                tool: tool.to_string(),
            }
        } else {
            VideoImportError::Io(format!("cannot run {tool}: {source}"))
        }
    })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .lines()
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        Err(VideoImportError::ToolFailed {
            tool: tool.to_string(),
            code: output
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".to_string()),
            stderr_tail: tail,
        })
    }
}

/// ffprobe argument list for [`probe_video`] (pure, so the
/// exact command is testable without the tool).
pub fn ffprobe_args(path: &Path) -> Vec<String> {
    vec![
        "-v".into(),
        "error".into(),
        "-show_streams".into(),
        "-show_format".into(),
        "-of".into(),
        "json".into(),
        path.display().to_string(),
    ]
}

/// Probe one video file with ffprobe.
pub fn probe_video(path: &Path) -> VideoImportResult<VideoProbe> {
    probe_video_with("ffprobe", path)
}

pub fn probe_video_with(ffprobe: &str, path: &Path) -> VideoImportResult<VideoProbe> {
    if !path.is_file() {
        return Err(VideoImportError::Io(format!(
            "video file {} does not exist",
            path.display()
        )));
    }
    let text = run_tool(ffprobe, &ffprobe_args(path))?;
    parse_ffprobe_json(&text)
}

/// Proxy generation settings. Defaults: 540p-class H.264
/// proxy (the recommendation `assets::probe_mp4` already
/// recorded), CRF 23 veryfast, source frame rate preserved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProxySpec {
    pub max_width: u32,
    pub max_height: u32,
    pub crf: u32,
    pub preset: String,
}

impl Default for ProxySpec {
    fn default() -> ProxySpec {
        ProxySpec {
            max_width: 960,
            max_height: 540,
            crf: 23,
            preset: "veryfast".to_string(),
        }
    }
}

/// Proxy dimensions: aspect preserved, never upscaled, both
/// dimensions even (H.264 yuv420p requires it) and at least 2.
pub fn proxy_dimensions(width: u32, height: u32, spec: &ProxySpec) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (2, 2);
    }
    let scale = (spec.max_width as f64 / width as f64)
        .min(spec.max_height as f64 / height as f64)
        .min(1.0);
    let even = |value: f64| -> u32 {
        let rounded = (value.round() as u32).max(2);
        if rounded.is_multiple_of(2) {
            rounded
        } else {
            rounded - 1
        }
        .max(2)
    };
    (even(width as f64 * scale), even(height as f64 * scale))
}

/// ffmpeg arguments for the proxy encode (pure). No `-r` /
/// fps filter: the source frame rate is preserved exactly.
pub fn proxy_ffmpeg_args(
    input: &Path,
    output: &Path,
    probe: &VideoProbe,
    spec: &ProxySpec,
) -> Vec<String> {
    let (width, height) = proxy_dimensions(probe.width, probe.height, spec);
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.display().to_string(),
        "-map".into(),
        "0:v:0".into(),
    ];
    if probe.has_audio {
        args.extend(["-map".into(), "0:a:0?".into()]);
    }
    args.extend([
        "-vf".into(),
        format!("scale={width}:{height}:flags=bicubic"),
        "-c:v".into(),
        "libx264".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-crf".into(),
        spec.crf.to_string(),
        "-preset".into(),
        spec.preset.clone(),
    ]);
    if probe.has_audio {
        args.extend([
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "96k".into(),
            "-ac".into(),
            "2".into(),
        ]);
    }
    args.extend([
        "-movflags".into(),
        "+faststart".into(),
        output.display().to_string(),
    ]);
    args
}

/// Poster timestamp: 1 s in when the clip is long enough to
/// skip a fade-from-black, else the midpoint. Always strictly
/// inside the clip.
pub fn poster_time_seconds(duration_seconds: f64) -> f64 {
    if duration_seconds > 2.0 {
        1.0
    } else if duration_seconds > 0.0 {
        duration_seconds / 2.0
    } else {
        0.0
    }
}

/// ffmpeg arguments for the poster frame (pure): one PNG at
/// proxy dimensions.
pub fn poster_ffmpeg_args(
    input: &Path,
    output: &Path,
    probe: &VideoProbe,
    spec: &ProxySpec,
) -> Vec<String> {
    let (width, height) = proxy_dimensions(probe.width, probe.height, spec);
    vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-ss".into(),
        format!("{:.3}", poster_time_seconds(probe.duration_seconds)),
        "-i".into(),
        input.display().to_string(),
        "-map".into(),
        "0:v:0".into(),
        "-frames:v".into(),
        "1".into(),
        "-vf".into(),
        format!("scale={width}:{height}:flags=bicubic"),
        output.display().to_string(),
    ]
}

/// Import options. Tool names are overridable so tests and
/// non-PATH installs can point at explicit binaries.
#[derive(Debug, Clone)]
pub struct VideoImportOptions {
    pub proxy: ProxySpec,
    pub make_proxy: bool,
    pub make_poster: bool,
    /// Path recorded in the asset metadata (project-relative).
    /// Defaults to the source file name; the caller that knows
    /// the project layout should set the real relative path.
    pub asset_path: Option<String>,
    pub ffmpeg: String,
    pub ffprobe: String,
}

impl Default for VideoImportOptions {
    fn default() -> VideoImportOptions {
        VideoImportOptions {
            proxy: ProxySpec::default(),
            make_proxy: true,
            make_poster: true,
            asset_path: None,
            ffmpeg: "ffmpeg".to_string(),
            ffprobe: "ffprobe".to_string(),
        }
    }
}

/// Result of [`import_video`]: probe facts, generated
/// derivatives, and the asset registration record.
#[derive(Debug, Clone, Serialize)]
pub struct VideoImport {
    pub probe: VideoProbe,
    /// Probe of the generated proxy, verifying its dimensions
    /// and preserved frame rate. `None` when no proxy was made.
    pub proxy_probe: Option<VideoProbe>,
    pub source_sha256: String,
    pub proxy_path: Option<PathBuf>,
    pub poster_path: Option<PathBuf>,
    /// Registration record: kind `video`, frame-rate metadata
    /// in `metadata.extra`, proxy as a resolution variant.
    pub asset: AssetRef,
}

fn derivative_path(dest_dir: &Path, source: &Path, suffix: &str) -> PathBuf {
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "video".to_string());
    dest_dir.join(format!("{stem}{suffix}"))
}

fn require_non_empty(path: &Path, what: &str) -> VideoImportResult<()> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.len() > 0 => Ok(()),
        Ok(_) => Err(VideoImportError::Validation(format!(
            "{what} {} was generated empty",
            path.display()
        ))),
        Err(e) => Err(VideoImportError::Io(format!(
            "{what} {} was not generated: {e}",
            path.display()
        ))),
    }
}

/// Build the asset registration record for a probed video.
/// Pure (no I/O): frame-rate metadata lands in
/// `metadata.extra` under `video_*` keys, the proxy becomes a
/// `resolution` variant, and provenance records the import.
pub fn video_asset_metadata(
    asset_path: &str,
    format: &str,
    source_bytes: &[u8],
    probe: &VideoProbe,
    proxy_rel_path: Option<&str>,
    poster_rel_path: Option<&str>,
) -> AssetMetadata {
    let mut metadata = AssetMetadata::new(asset_path, format, source_bytes);
    metadata.kind = AssetKind::Video.as_str().to_string();
    let extra = &mut metadata.extra;
    extra.insert("video_codec".into(), probe.codec.clone());
    extra.insert("video_width".into(), probe.width.to_string());
    extra.insert("video_height".into(), probe.height.to_string());
    extra.insert("video_fps".into(), format!("{:.6}", probe.fps));
    extra.insert("video_fps_rational".into(), probe.fps_rational());
    extra.insert(
        "video_duration_seconds".into(),
        format!("{:.6}", probe.duration_seconds),
    );
    extra.insert(
        "video_frame_count".into(),
        probe.estimated_frame_count().to_string(),
    );
    extra.insert("video_has_audio".into(), probe.has_audio.to_string());
    if let Some(audio_codec) = &probe.audio_codec {
        extra.insert("video_audio_codec".into(), audio_codec.clone());
    }
    if let Some(container) = &probe.container {
        extra.insert("video_container".into(), container.clone());
    }
    if let Some(poster) = poster_rel_path {
        extra.insert("video_poster_path".into(), poster.to_string());
    }
    if let Some(proxy) = proxy_rel_path {
        metadata.variants.push(AssetVariant {
            name: "proxy".to_string(),
            axis: "resolution".to_string(),
            path: proxy.to_string(),
            sha256: None,
            note: format!(
                "H.264 proxy, source frame rate {} preserved",
                probe.fps_rational()
            ),
        });
    }
    metadata.provenance.push(ProvenanceRecord {
        action: "imported".to_string(),
        source: asset_path.to_string(),
        tool: "ffprobe/ffmpeg (rm-core video_import)".to_string(),
        detail: format!(
            "{} {}x{} @ {} fps, {:.3}s",
            probe.codec,
            probe.width,
            probe.height,
            probe.fps_rational(),
            probe.duration_seconds
        ),
        at: String::new(),
    });
    metadata
}

/// Import one video file: probe it, generate proxy + poster
/// into `dest_dir`, verify the derivatives, and build the
/// asset registration record.
///
/// The source file itself is not copied or modified; where it
/// lives in the project is the caller's decision
/// (`options.asset_path` records that decision).
pub fn import_video(
    source: &Path,
    dest_dir: &Path,
    options: &VideoImportOptions,
) -> VideoImportResult<VideoImport> {
    let file_meta = std::fs::metadata(source)
        .map_err(|e| VideoImportError::Io(format!("cannot stat {}: {e}", source.display())))?;
    if file_meta.len() > MAX_ASSET_BYTES {
        return Err(VideoImportError::Validation(format!(
            "video {} is {} bytes, over the {MAX_ASSET_BYTES}-byte asset limit",
            source.display(),
            file_meta.len()
        )));
    }
    let bytes = std::fs::read(source)
        .map_err(|e| VideoImportError::Io(format!("cannot read {}: {e}", source.display())))?;
    let source_name = source
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "video".to_string());
    let format = detect_format(&source_name, &bytes);
    if kind_for_format(&format) != AssetKind::Video {
        return Err(VideoImportError::Unsupported(format!(
            "{} detected as '{format}', not a video container (mp4/mov/webm/mkv)",
            source.display()
        )));
    }

    let probe = probe_video_with(&options.ffprobe, source)?;

    std::fs::create_dir_all(dest_dir)
        .map_err(|e| VideoImportError::Io(format!("cannot create {}: {e}", dest_dir.display())))?;

    let proxy_path = if options.make_proxy {
        let path = derivative_path(dest_dir, source, ".proxy.mp4");
        run_tool(
            &options.ffmpeg,
            &proxy_ffmpeg_args(source, &path, &probe, &options.proxy),
        )?;
        require_non_empty(&path, "proxy")?;
        Some(path)
    } else {
        None
    };
    let proxy_probe = match &proxy_path {
        Some(path) => {
            let generated = probe_video_with(&options.ffprobe, path)?;
            let (want_w, want_h) = proxy_dimensions(probe.width, probe.height, &options.proxy);
            if generated.width != want_w || generated.height != want_h {
                return Err(VideoImportError::Validation(format!(
                    "proxy is {}x{}, expected {want_w}x{want_h}",
                    generated.width, generated.height
                )));
            }
            if (generated.fps - probe.fps).abs() > 0.01 {
                return Err(VideoImportError::Validation(format!(
                    "proxy frame rate {} does not preserve source {}",
                    generated.fps_rational(),
                    probe.fps_rational()
                )));
            }
            Some(generated)
        }
        None => None,
    };

    let poster_path = if options.make_poster {
        let path = derivative_path(dest_dir, source, ".poster.png");
        run_tool(
            &options.ffmpeg,
            &poster_ffmpeg_args(source, &path, &probe, &options.proxy),
        )?;
        require_non_empty(&path, "poster")?;
        Some(path)
    } else {
        None
    };

    let asset_path = options.asset_path.clone().unwrap_or(source_name);
    let rel = |path: &Path| {
        path.file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let metadata = video_asset_metadata(
        &asset_path,
        &format,
        &bytes,
        &probe,
        proxy_path.as_deref().map(rel).as_deref(),
        poster_path.as_deref().map(rel).as_deref(),
    );
    let asset = metadata.to_asset_ref();

    Ok(VideoImport {
        probe,
        proxy_probe,
        source_sha256: sha256_hex(&bytes),
        proxy_path,
        poster_path,
        asset,
    })
}

/// Register (or replace) the imported video in a project's
/// asset inventory. Replacement is by asset id, so
/// re-importing the same file updates its record instead of
/// duplicating it. Returns true when an existing record was
/// replaced.
pub fn register_in_project(project: &mut Project, import: &VideoImport) -> bool {
    if let Some(existing) = project
        .assets
        .iter_mut()
        .find(|asset| asset.id == import.asset.id)
    {
        *existing = import.asset.clone();
        true
    } else {
        project.assets.push(import.asset.clone());
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded ffprobe JSON shape (29.97 fps NTSC-rate clip
    /// with AAC audio), as emitted by
    /// `ffprobe -show_streams -show_format -of json`.
    const RECORDED_PROBE: &str = r#"{
        "streams": [
            {
                "index": 0,
                "codec_name": "h264",
                "codec_type": "video",
                "width": 1920,
                "height": 1080,
                "r_frame_rate": "30000/1001",
                "avg_frame_rate": "30000/1001",
                "duration": "12.512000",
                "nb_frames": "375"
            },
            {
                "index": 1,
                "codec_name": "aac",
                "codec_type": "audio",
                "sample_rate": "48000",
                "channels": 2
            }
        ],
        "format": {
            "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
            "duration": "12.533000",
            "bit_rate": "8451200"
        }
    }"#;

    #[test]
    fn parses_recorded_ffprobe_json_with_exact_fps_rational() {
        let probe = parse_ffprobe_json(RECORDED_PROBE).expect("parse");
        assert_eq!(probe.codec, "h264");
        assert_eq!((probe.width, probe.height), (1920, 1080));
        assert_eq!(probe.fps_rational(), "30000/1001");
        assert!((probe.fps - 29.970_029_97).abs() < 1e-6);
        assert_eq!(probe.frame_count, Some(375));
        assert_eq!(probe.estimated_frame_count(), 375);
        assert!(probe.has_audio);
        assert_eq!(probe.audio_codec.as_deref(), Some("aac"));
        assert_eq!(probe.bit_rate, Some(8_451_200));
        assert!((probe.duration_seconds - 12.533).abs() < 1e-9);
    }

    #[test]
    fn fps_falls_back_to_r_frame_rate_and_rejects_non_video() {
        let vfr = r#"{"streams":[{"codec_name":"vp9","codec_type":"video",
            "width":640,"height":360,"avg_frame_rate":"0/0",
            "r_frame_rate":"30/1","duration":"2.0"}],
            "format":{"format_name":"matroska,webm","duration":"2.0"}}"#;
        let probe = parse_ffprobe_json(vfr).expect("fallback fps");
        assert_eq!(probe.fps_rational(), "30/1");
        assert!(!probe.has_audio);
        assert_eq!(probe.estimated_frame_count(), 60);

        let audio_only = r#"{"streams":[{"codec_name":"aac","codec_type":"audio"}],
            "format":{"duration":"2.0"}}"#;
        let err = parse_ffprobe_json(audio_only).expect_err("no video stream");
        assert_eq!(err.code(), "video_unsupported");

        let no_fps = r#"{"streams":[{"codec_name":"h264","codec_type":"video",
            "width":640,"height":360,"avg_frame_rate":"0/0","r_frame_rate":"0/0"}],
            "format":{"duration":"2.0"}}"#;
        let err = parse_ffprobe_json(no_fps).expect_err("no fps");
        assert_eq!(err.code(), "video_probe_parse");

        assert!(parse_ffprobe_json("not json").is_err());
        assert!(parse_ffprobe_json("{}").is_err());
    }

    #[test]
    fn proxy_dimensions_preserve_aspect_even_and_never_upscale() {
        let spec = ProxySpec::default();
        assert_eq!(proxy_dimensions(1920, 1080, &spec), (960, 540));
        assert_eq!(proxy_dimensions(640, 360, &spec), (640, 360));
        assert_eq!(proxy_dimensions(1080, 1920, &spec), (304, 540));
        assert_eq!(proxy_dimensions(641, 361, &spec), (640, 360));
        assert_eq!(proxy_dimensions(0, 0, &spec), (2, 2));
    }

    #[test]
    fn ffmpeg_args_preserve_fps_and_poster_time_is_inside_clip() {
        let probe = parse_ffprobe_json(RECORDED_PROBE).expect("parse");
        let spec = ProxySpec::default();
        let args = proxy_ffmpeg_args(
            Path::new("in.mp4"),
            Path::new("in.proxy.mp4"),
            &probe,
            &spec,
        );
        let joined = args.join(" ");
        assert!(joined.contains("scale=960:540"), "{joined}");
        assert!(joined.contains("libx264"), "{joined}");
        assert!(joined.contains("-c:a aac"), "{joined}");
        // Frame rate is preserved, never converted.
        assert!(!args.iter().any(|a| a == "-r"), "{joined}");
        assert!(!joined.contains("fps="), "{joined}");

        let poster = poster_ffmpeg_args(
            Path::new("in.mp4"),
            Path::new("in.poster.png"),
            &probe,
            &spec,
        );
        assert!(poster.join(" ").contains("-ss 1.000"));
        assert_eq!(poster_time_seconds(12.5), 1.0);
        assert_eq!(poster_time_seconds(1.0), 0.5);
        assert_eq!(poster_time_seconds(0.0), 0.0);
    }

    #[test]
    fn metadata_carries_frame_rate_and_proxy_variant() {
        let probe = parse_ffprobe_json(RECORDED_PROBE).expect("parse");
        let metadata = video_asset_metadata(
            "assets/clip.mp4",
            "mp4",
            b"fake-source-bytes",
            &probe,
            Some("clip.proxy.mp4"),
            Some("clip.poster.png"),
        );
        assert_eq!(metadata.kind, "video");
        assert_eq!(metadata.extra["video_fps_rational"], "30000/1001");
        assert_eq!(metadata.extra["video_codec"], "h264");
        assert_eq!(metadata.extra["video_frame_count"], "375");
        assert_eq!(metadata.extra["video_poster_path"], "clip.poster.png");
        assert_eq!(metadata.variants.len(), 1);
        assert_eq!(metadata.variants[0].axis, "resolution");
        assert_eq!(metadata.variants[0].path, "clip.proxy.mp4");
        let asset = metadata.to_asset_ref();
        assert_eq!(asset.kind, "video");
        assert!(asset.metadata.is_some());
    }

    #[test]
    fn import_rejects_non_video_and_missing_files() {
        let dir = std::env::temp_dir().join(format!("rm-video-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let text = dir.join("notes.txt");
        std::fs::write(&text, b"not a video").expect("write");
        let err = import_video(&text, &dir, &VideoImportOptions::default())
            .expect_err("non-video rejected before probing");
        assert_eq!(err.code(), "video_unsupported");

        let err = import_video(
            &dir.join("missing.mp4"),
            &dir,
            &VideoImportOptions::default(),
        )
        .expect_err("missing file");
        assert_eq!(err.code(), "video_io");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// End-to-end with a tiny generated fixture. CI installs
    /// ffmpeg/ffprobe in the build-test-render job
    /// (.github/workflows/ci.yml), so this executes for real
    /// there; on a machine without the tools it returns early
    /// instead of failing — the parser/arg tests above still
    /// cover the pure logic, and this test must not be cited
    /// as proof on a tool-less machine.
    #[test]
    fn import_generated_video_end_to_end_when_ffmpeg_available() {
        let dir = std::env::temp_dir().join(format!("rm-video-import-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let source = dir.join("tiny.mp4");
        let generated = Command::new("ffmpeg")
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=128x72:rate=12:duration=1",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&source)
            .output();
        match generated {
            Ok(output) if output.status.success() => {}
            // No ffmpeg (or no libx264) on this machine: the
            // CI job provides both; see the doc comment above.
            _ => {
                let _ = std::fs::remove_dir_all(&dir);
                return;
            }
        }

        let dest = dir.join("derivatives");
        let import = import_video(&source, &dest, &VideoImportOptions::default())
            .expect("import generated video");
        assert_eq!(import.probe.codec, "h264");
        assert_eq!((import.probe.width, import.probe.height), (128, 72));
        assert_eq!(import.probe.fps_rational(), "12/1");
        assert!(import.probe.has_audio);
        assert!((import.probe.duration_seconds - 1.0).abs() < 0.2);

        let proxy = import.proxy_path.clone().expect("proxy path");
        assert!(proxy.is_file());
        let proxy_probe = import.proxy_probe.clone().expect("proxy probe");
        // Source is already below the proxy ceiling: no upscale,
        // frame rate preserved.
        assert_eq!((proxy_probe.width, proxy_probe.height), (128, 72));
        assert_eq!(proxy_probe.fps_rational(), "12/1");
        let poster = import.poster_path.clone().expect("poster path");
        assert!(poster.is_file());
        assert_eq!(import.asset.kind, "video");
        let metadata = import.asset.metadata.as_ref().expect("metadata");
        assert_eq!(metadata.extra["video_fps_rational"], "12/1");
        assert_eq!(metadata.variants[0].path, "tiny.proxy.mp4");

        // Registration replaces by id instead of duplicating.
        let mut project = Project::from_ron(
            "(format_version: 1, name: \"t\", width: 640, height: 360, \
             fps: 30, duration_frames: 60, objects: [(id: \"cube\", kind: Cube)])",
        )
        .expect("minimal project");
        assert!(!register_in_project(&mut project, &import));
        assert_eq!(project.assets.len(), 1);
        assert!(register_in_project(&mut project, &import));
        assert_eq!(project.assets.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
