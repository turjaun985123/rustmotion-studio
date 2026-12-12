//! MP4 encoding via an FFmpeg subprocess, validated with ffprobe.
//!
//! FFmpeg is an external tool, not a linked library: the encoder
//! locates `ffmpeg`/`ffprobe` on PATH, checks they run, encodes a
//! PNG frame sequence plus a mixed WAV into H.264/AAC MP4
//! (yuv420p, faststart, optional mov_text soft subtitles), then
//! probes the result and returns a structured report. Frames stay
//! on disk as files — the whole video is never loaded into RAM.
//! If FFmpeg is absent the error says so plainly; nothing is faked.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum EncodingError {
    #[error("ffmpeg not found on PATH — install FFmpeg to export MP4 (frames/WAV export works without it)")]
    FfmpegMissing,
    #[error("ffprobe not found on PATH — install FFmpeg to validate MP4 output")]
    FfprobeMissing,
    #[error("{tool} failed (exit {code}): {stderr_tail}")]
    ToolFailed {
        tool: String,
        code: String,
        stderr_tail: String,
    },
    #[error("cannot run {tool}: {source}")]
    Spawn {
        tool: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid encode request: {0}")]
    Validation(String),
    #[error("ffprobe output could not be parsed: {0}")]
    ProbeParse(String),
}

/// Export quality preset: x264 CRF/preset + AAC bitrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Quality {
    Draft,
    Standard,
    High,
}

impl Quality {
    pub fn parse(text: &str) -> Result<Quality, EncodingError> {
        match text.to_ascii_lowercase().as_str() {
            "draft" => Ok(Quality::Draft),
            "standard" => Ok(Quality::Standard),
            "high" => Ok(Quality::High),
            other => Err(EncodingError::Validation(format!(
                "unknown quality '{other}' (expected draft|standard|high)"
            ))),
        }
    }
    pub fn crf(self) -> u32 {
        match self {
            Quality::Draft => 28,
            Quality::Standard => 20,
            Quality::High => 16,
        }
    }
    pub fn x264_preset(self) -> &'static str {
        match self {
            Quality::Draft => "veryfast",
            Quality::Standard => "medium",
            Quality::High => "slow",
        }
    }
    pub fn audio_bitrate(self) -> &'static str {
        match self {
            Quality::Draft => "96k",
            Quality::Standard => "160k",
            Quality::High => "256k",
        }
    }
}

/// Everything needed for one encode. Frame files must be named
/// `frame_000000.png`, `frame_000001.png`, ... in `frames_dir`
/// starting at `start_frame` (the CLI render naming).
#[derive(Debug, Clone)]
pub struct EncodeRequest {
    pub frames_dir: PathBuf,
    pub start_frame: u64,
    pub frame_count: u64,
    pub fps: u32,
    /// Mixed WAV to mux as the audio track (None = silent video,
    /// no audio stream — stated in the report, never faked).
    pub audio_wav: Option<PathBuf>,
    /// SRT file to embed as a mov_text soft subtitle track.
    pub subtitles_srt: Option<PathBuf>,
    pub output: PathBuf,
    pub quality: Quality,
    /// FFmpeg encoder thread bound (resource governance workers).
    /// 0 = let FFmpeg decide (legacy default for library callers).
    pub threads: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct StreamInfo {
    pub codec_type: String,
    pub codec_name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProbeReport {
    pub path: String,
    pub duration_seconds: f64,
    pub size_bytes: u64,
    pub streams: Vec<StreamInfo>,
}

impl ProbeReport {
    pub fn has_stream(&self, codec_type: &str, codec_name: &str) -> bool {
        self.streams
            .iter()
            .any(|s| s.codec_type == codec_type && s.codec_name == codec_name)
    }
    pub fn video(&self) -> Option<&StreamInfo> {
        self.streams.iter().find(|s| s.codec_type == "video")
    }
}

fn run_tool(tool: &str, args: &[String]) -> Result<String, EncodingError> {
    let output = Command::new(tool).args(args).output().map_err(|source| {
        if source.kind() == std::io::ErrorKind::NotFound {
            match tool {
                "ffmpeg" => EncodingError::FfmpegMissing,
                "ffprobe" => EncodingError::FfprobeMissing,
                _ => EncodingError::Spawn {
                    tool: tool.to_string(),
                    source,
                },
            }
        } else {
            EncodingError::Spawn {
                tool: tool.to_string(),
                source,
            }
        }
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .lines()
            .rev()
            .take(12)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(EncodingError::ToolFailed {
            tool: tool.to_string(),
            code: output
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".into()),
            stderr_tail: tail,
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Version string of the ffmpeg on PATH (first line), or a typed
/// missing-tool error.
pub fn ffmpeg_version() -> Result<String, EncodingError> {
    let out = run_tool("ffmpeg", &["-version".to_string()])?;
    Ok(out.lines().next().unwrap_or("ffmpeg").to_string())
}

/// Build the ffmpeg argument list for a request. Pure function,
/// unit-tested; `encode_mp4` is the only place that runs it.
pub fn ffmpeg_args(request: &EncodeRequest) -> Vec<String> {
    let pattern = request
        .frames_dir
        .join("frame_%06d.png")
        .display()
        .to_string();
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-framerate".into(),
        request.fps.to_string(),
        "-start_number".into(),
        request.start_frame.to_string(),
        "-i".into(),
        pattern,
    ];
    let mut next_input = 1usize;
    let audio_input = request.audio_wav.as_ref().map(|wav| {
        args.push("-i".into());
        args.push(wav.display().to_string());
        let index = next_input;
        next_input += 1;
        index
    });
    let subtitle_input = request.subtitles_srt.as_ref().map(|srt| {
        args.push("-i".into());
        args.push(srt.display().to_string());
        let index = next_input;
        next_input += 1;
        index
    });
    let _ = next_input;

    args.push("-map".into());
    args.push("0:v:0".into());
    if let Some(index) = audio_input {
        args.push("-map".into());
        args.push(format!("{index}:a:0"));
    }
    if let Some(index) = subtitle_input {
        args.push("-map".into());
        args.push(format!("{index}:s:0"));
    }

    args.extend([
        "-frames:v".to_string(),
        request.frame_count.to_string(),
        "-c:v".into(),
        "libx264".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-crf".into(),
        request.quality.crf().to_string(),
        "-preset".into(),
        request.quality.x264_preset().into(),
        "-r".into(),
        request.fps.to_string(),
    ]);
    if audio_input.is_some() {
        args.extend([
            "-c:a".to_string(),
            "aac".into(),
            "-b:a".into(),
            request.quality.audio_bitrate().into(),
            "-ar".into(),
            "48000".into(),
            "-ac".into(),
            "2".into(),
        ]);
    }
    if subtitle_input.is_some() {
        args.extend(["-c:s".to_string(), "mov_text".into()]);
    }
    if request.threads > 0 {
        args.extend(["-threads".to_string(), request.threads.to_string()]);
    }
    args.extend([
        "-movflags".to_string(),
        "+faststart".into(),
        request.output.display().to_string(),
    ]);
    args
}

/// Encode the MP4, then probe and return the validation report.
pub fn encode_mp4(request: &EncodeRequest) -> Result<ProbeReport, EncodingError> {
    if request.frame_count == 0 {
        return Err(EncodingError::Validation(
            "frame_count must be at least 1".into(),
        ));
    }
    if request.fps == 0 {
        return Err(EncodingError::Validation("fps must be at least 1".into()));
    }
    let first = request
        .frames_dir
        .join(format!("frame_{:06}.png", request.start_frame));
    if !first.exists() {
        return Err(EncodingError::Validation(format!(
            "first frame {} does not exist",
            first.display()
        )));
    }
    if let Some(parent) = request.output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|source| EncodingError::Spawn {
                tool: "mkdir".into(),
                source,
            })?;
        }
    }
    ffmpeg_version()?;
    run_tool("ffmpeg", &ffmpeg_args(request))?;
    probe(&request.output)
}

/// Probe a media file with ffprobe (JSON output).
pub fn probe(path: &Path) -> Result<ProbeReport, EncodingError> {
    let out = run_tool(
        "ffprobe",
        &[
            "-v".to_string(),
            "error".into(),
            "-show_streams".into(),
            "-show_format".into(),
            "-of".into(),
            "json".into(),
            path.display().to_string(),
        ],
    )?;
    parse_probe_json(path, &out)
}

/// Parse ffprobe JSON. Pure; unit-tested without ffprobe present.
pub fn parse_probe_json(path: &Path, json: &str) -> Result<ProbeReport, EncodingError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| EncodingError::ProbeParse(e.to_string()))?;
    let duration = value
        .pointer("/format/duration")
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);
    let mut streams = Vec::new();
    if let Some(list) = value.get("streams").and_then(|s| s.as_array()) {
        for stream in list {
            let fps = stream
                .get("avg_frame_rate")
                .and_then(|r| r.as_str())
                .and_then(parse_frame_rate)
                .filter(|rate| *rate > 0.0)
                .or_else(|| {
                    stream
                        .get("r_frame_rate")
                        .and_then(|r| r.as_str())
                        .and_then(parse_frame_rate)
                });
            streams.push(StreamInfo {
                codec_type: stream
                    .get("codec_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                codec_name: stream
                    .get("codec_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                width: stream
                    .get("width")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32),
                height: stream
                    .get("height")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32),
                fps,
            });
        }
    }
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(ProbeReport {
        path: path.display().to_string(),
        duration_seconds: duration,
        size_bytes,
        streams,
    })
}

fn parse_frame_rate(text: &str) -> Option<f64> {
    let (num, den) = text.split_once('/')?;
    let num: f64 = num.parse().ok()?;
    let den: f64 = den.parse().ok()?;
    if den == 0.0 {
        None
    } else {
        Some(num / den)
    }
}

/// Check a probe report against expectations; returns every
/// mismatch found (empty = valid).
pub fn validate_report(
    report: &ProbeReport,
    expect_width: u32,
    expect_height: u32,
    expect_fps: u32,
    expect_duration_seconds: f64,
    expect_audio: bool,
) -> Vec<String> {
    let mut failures = Vec::new();
    match report.video() {
        Some(video) => {
            if video.codec_name != "h264" {
                failures.push(format!(
                    "video codec is {}, expected h264",
                    video.codec_name
                ));
            }
            if video.width != Some(expect_width) || video.height != Some(expect_height) {
                failures.push(format!(
                    "video is {:?}x{:?}, expected {expect_width}x{expect_height}",
                    video.width, video.height
                ));
            }
            if let Some(fps) = video.fps {
                if (fps - expect_fps as f64).abs() > 0.6 {
                    failures.push(format!("video fps is {fps:.2}, expected {expect_fps}"));
                }
            }
        }
        None => failures.push("no video stream".into()),
    }
    if expect_audio && !report.has_stream("audio", "aac") {
        failures.push("expected an AAC audio stream, none found".into());
    }
    // One frame of slack plus container rounding.
    let tolerance = 1.5 / expect_fps.max(1) as f64 + 0.05;
    if (report.duration_seconds - expect_duration_seconds).abs() > tolerance {
        failures.push(format!(
            "duration is {:.3}s, expected {:.3}s",
            report.duration_seconds, expect_duration_seconds
        ));
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> EncodeRequest {
        EncodeRequest {
            frames_dir: PathBuf::from("output/frames"),
            start_frame: 0,
            frame_count: 360,
            fps: 30,
            audio_wav: Some(PathBuf::from("output/mix.wav")),
            subtitles_srt: Some(PathBuf::from("output/subs.srt")),
            output: PathBuf::from("output/final.mp4"),
            quality: Quality::Standard,
            threads: 2,
        }
    }

    #[test]
    fn ffmpeg_args_map_all_streams() {
        let args = ffmpeg_args(&request());
        let joined = args.join(" ");
        assert!(joined.contains("-framerate 30"));
        assert!(joined.contains("frame_%06d.png"));
        assert!(joined.contains("-map 0:v:0"));
        assert!(joined.contains("-map 1:a:0"));
        assert!(joined.contains("-map 2:s:0"));
        assert!(joined.contains("-c:v libx264"));
        assert!(joined.contains("-pix_fmt yuv420p"));
        assert!(joined.contains("-crf 20"));
        assert!(joined.contains("-c:a aac"));
        assert!(joined.contains("-c:s mov_text"));
        assert!(joined.contains("+faststart"));
        assert_eq!(args.last().unwrap(), "output/final.mp4");

        let mut silent = request();
        silent.audio_wav = None;
        silent.subtitles_srt = None;
        let joined = ffmpeg_args(&silent).join(" ");
        assert!(!joined.contains("-c:a"));
        assert!(!joined.contains("mov_text"));
    }

    #[test]
    fn quality_presets_parse() {
        assert_eq!(Quality::parse("draft").unwrap(), Quality::Draft);
        assert_eq!(Quality::parse("HIGH").unwrap(), Quality::High);
        assert!(Quality::parse("ultra").is_err());
        assert!(Quality::Draft.crf() > Quality::High.crf());
    }

    #[test]
    fn probe_json_parsing_and_validation() {
        let json = r#"{
            "streams": [
                {"codec_type": "video", "codec_name": "h264",
                 "width": 640, "height": 360, "avg_frame_rate": "30/1"},
                {"codec_type": "audio", "codec_name": "aac",
                 "avg_frame_rate": "0/0"},
                {"codec_type": "subtitle", "codec_name": "mov_text"}
            ],
            "format": {"duration": "12.000000"}
        }"#;
        let report = parse_probe_json(Path::new("final.mp4"), json).expect("parse");
        assert_eq!(report.duration_seconds, 12.0);
        assert!(report.has_stream("audio", "aac"));
        assert!(report.has_stream("subtitle", "mov_text"));
        assert_eq!(report.video().unwrap().fps, Some(30.0));
        assert!(validate_report(&report, 640, 360, 30, 12.0, true).is_empty());
        assert!(!validate_report(&report, 1280, 720, 30, 12.0, true).is_empty());
        assert!(!validate_report(&report, 640, 360, 30, 9.0, true).is_empty());
    }
}
