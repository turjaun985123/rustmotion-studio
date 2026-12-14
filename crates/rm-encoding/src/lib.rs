//! MP4 encoding via an FFmpeg subprocess, validated with ffprobe.
//!
//! FFmpeg is an external tool, not a linked library: the encoder
//! locates `ffmpeg`/`ffprobe` on PATH, checks they run, encodes a
//! PNG frame sequence plus a mixed WAV into an MP4 (H.264 by
//! default, HEVC or AV1 on request; AAC audio, yuv420p, faststart,
//! optional mov_text soft subtitles, optional chapter markers,
//! optional two-pass loudness normalization), then probes the
//! result and returns a structured report. Frames stay on disk as
//! files — the whole video is never loaded into RAM. If FFmpeg (or
//! the encoder a codec needs) is absent the error says so plainly;
//! nothing is faked.
#![forbid(unsafe_code)]

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

pub mod finishing;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_compliance;
pub mod pack_delivery;
pub mod pack_ingest;
pub mod pack_schedule_cost;

// Domain G fix phase (docs/mega/fix-g-audit.md): write-only
// remaining-cell engines (mega/w-g encoding slice).
pub mod write_g_catalog;
pub mod write_g_finish;
pub mod write_g_harden;
pub mod write_g_proof;
pub mod write_g_surfaces;

#[derive(Debug, thiserror::Error)]
pub enum EncodingError {
    #[error("ffmpeg not found on PATH — install FFmpeg to export MP4 (frames/WAV export works without it)")]
    FfmpegMissing,
    #[error("ffprobe not found on PATH — install FFmpeg to validate MP4 output")]
    FfprobeMissing,
    /// The FFmpeg build on PATH has no encoder for the requested
    /// codec. `encoder` names what was looked for (for AV1, both
    /// accepted encoders).
    #[error(
        "ffmpeg encoder '{encoder}' needed for {codec} is not available in this FFmpeg \
         build — install an FFmpeg build that includes it (verify with `ffmpeg -encoders`), \
         or choose a different codec"
    )]
    EncoderMissing { codec: Codec, encoder: String },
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
    #[error("cannot {action} {path}: {source}")]
    Io {
        action: String,
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid encode request: {0}")]
    Validation(String),
    #[error("ffprobe output could not be parsed: {0}")]
    ProbeParse(String),
    /// The loudnorm measurement pass ran but its JSON could not be
    /// read (or was not finite, e.g. silent audio). Loudness
    /// normalization is never silently skipped when requested.
    #[error("loudnorm measurement could not be parsed: {0}")]
    LoudnormParse(String),
}

/// Video codec for the MP4 video stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    #[default]
    H264,
    Hevc,
    Av1,
    /// VP9 (WebM/MP4/MKV; alpha via yuva420p in WebM).
    Vp9,
    /// Apple ProRes (MOV; 4444 profile carries alpha).
    ProRes,
}

impl Codec {
    pub fn parse(text: &str) -> Result<Codec, EncodingError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "h264" => Ok(Codec::H264),
            "hevc" => Ok(Codec::Hevc),
            "av1" => Ok(Codec::Av1),
            "vp9" => Ok(Codec::Vp9),
            "prores" => Ok(Codec::ProRes),
            other => Err(EncodingError::Validation(format!(
                "unknown codec '{other}' (expected h264|hevc|av1|vp9|prores)"
            ))),
        }
    }

    /// Canonical name; also the `codec_name` ffprobe reports for
    /// this codec in an MP4.
    pub fn as_str(self) -> &'static str {
        match self {
            Codec::H264 => "h264",
            Codec::Hevc => "hevc",
            Codec::Av1 => "av1",
            Codec::Vp9 => "vp9",
            Codec::ProRes => "prores",
        }
    }

    /// FFmpeg encoder names that can produce this codec, in
    /// preference order. AV1 prefers SVT-AV1 (much faster than
    /// libaom at comparable quality) and falls back to libaom.
    pub fn encoder_candidates(self) -> &'static [&'static str] {
        match self {
            Codec::H264 => &["libx264"],
            Codec::Hevc => &["libx265"],
            Codec::Av1 => &["libsvtav1", "libaom-av1"],
            Codec::Vp9 => &["libvpx-vp9"],
            Codec::ProRes => &["prores_ks"],
        }
    }

    /// The encoder used when no probing has happened (command
    /// preview via [`ffmpeg_args`]).
    pub fn preferred_encoder(self) -> &'static str {
        self.encoder_candidates()[0]
    }
}

impl fmt::Display for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Export quality preset: per-codec CRF/preset + AAC bitrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum Quality {
    Draft,
    #[default]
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

    /// H.264 CRF (the original mapping, kept for existing callers).
    pub fn crf(self) -> u32 {
        self.crf_for(Codec::H264)
    }

    /// CRF for a codec. The scales differ, so the same tier maps to
    /// different numbers: x265 needs a higher CRF than x264 for
    /// comparable quality, and AV1 encoders use a 0–63 scale where
    /// ~35 is a typical "standard" value.
    pub fn crf_for(self, codec: Codec) -> u32 {
        match (codec, self) {
            (Codec::H264, Quality::Draft) => 28,
            (Codec::H264, Quality::Standard) => 20,
            (Codec::H264, Quality::High) => 16,
            (Codec::Hevc, Quality::Draft) => 32,
            (Codec::Hevc, Quality::Standard) => 26,
            (Codec::Hevc, Quality::High) => 20,
            (Codec::Av1, Quality::Draft) => 45,
            (Codec::Av1, Quality::Standard) => 35,
            (Codec::Av1, Quality::High) => 28,
            (Codec::Vp9, Quality::Draft) => 40,
            (Codec::Vp9, Quality::Standard) => 32,
            (Codec::Vp9, Quality::High) => 24,
            // ProRes has no CRF; profile selection replaces it.
            (Codec::ProRes, _) => 0,
        }
    }

    /// x264 preset name (the original mapping).
    pub fn x264_preset(self) -> &'static str {
        self.preset_for(Codec::H264)
    }

    /// `-preset` value for a codec's preferred encoder: x264/x265
    /// share the named-preset family; SVT-AV1 takes a number
    /// (lower = slower/better). libaom-av1 has no `-preset`; see
    /// [`Quality::aom_cpu_used`].
    pub fn preset_for(self, codec: Codec) -> &'static str {
        match (codec, self) {
            (Codec::Av1, Quality::Draft) => "8",
            (Codec::Av1, Quality::Standard) => "6",
            (Codec::Av1, Quality::High) => "4",
            (Codec::Vp9, Quality::Draft) => "4",
            (Codec::Vp9, Quality::Standard) => "2",
            (Codec::Vp9, Quality::High) => "1",
            (Codec::ProRes, _) => "4444",
            (_, Quality::Draft) => "veryfast",
            (_, Quality::Standard) => "medium",
            (_, Quality::High) => "slow",
        }
    }

    /// libaom-av1 `-cpu-used` (higher = faster/lower quality).
    pub fn aom_cpu_used(self) -> u32 {
        match self {
            Quality::Draft => 6,
            Quality::Standard => 4,
            Quality::High => 2,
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

/// One chapter marker in the output MP4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chapter {
    pub start_seconds: f64,
    pub title: String,
}

/// Loudness normalization target (EBU R128 integrated loudness).
/// -14 LUFS / -1.5 dBTP is the common streaming-platform target
/// (e.g. YouTube); LRA 11 LU leaves typical program dynamics room.
pub const LOUDNORM_TARGET_I: f64 = -14.0;
/// True-peak ceiling for loudness normalization, dBTP.
pub const LOUDNORM_TARGET_TP: f64 = -1.5;
/// Loudness range target for loudness normalization, LU.
pub const LOUDNORM_TARGET_LRA: f64 = 11.0;

/// Values measured by the first loudnorm pass over the mixed WAV.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LoudnormMeasured {
    pub input_i: f64,
    pub input_tp: f64,
    pub input_lra: f64,
    pub input_thresh: f64,
    pub target_offset: f64,
}

/// What loudness normalization measured and aimed for, reported
/// after a successful encode that applied it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LoudnessReport {
    /// Measured integrated loudness of the source audio, LUFS.
    pub input_i: f64,
    /// Measured true peak of the source audio, dBTP.
    pub input_tp: f64,
    /// Measured loudness range of the source audio, LU.
    pub input_lra: f64,
    pub target_i: f64,
    pub target_tp: f64,
    pub target_lra: f64,
}

impl From<&LoudnormMeasured> for LoudnessReport {
    fn from(measured: &LoudnormMeasured) -> LoudnessReport {
        LoudnessReport {
            input_i: measured.input_i,
            input_tp: measured.input_tp,
            input_lra: measured.input_lra,
            target_i: LOUDNORM_TARGET_I,
            target_tp: LOUDNORM_TARGET_TP,
            target_lra: LOUDNORM_TARGET_LRA,
        }
    }
}

/// Everything needed for one encode. Frame files must be named
/// `frame_000000.png`, `frame_000001.png`, ... in `frames_dir`
/// starting at `start_frame` (the CLI render naming).
///
/// `EncodeRequest::default()` fills the optional fields (H.264, no
/// loudnorm, no chapters, standard quality, FFmpeg-chosen threads)
/// so callers can use struct-update syntax:
/// `EncodeRequest { frames_dir, output, ..Default::default() }`.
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
    /// Video codec (default H.264).
    pub codec: Codec,
    /// Two-pass loudness normalization of the audio track to
    /// [`LOUDNORM_TARGET_I`] LUFS. No-op (reported as such) when
    /// there is no audio.
    pub loudnorm: bool,
    /// Chapter markers, sorted by start time (validated).
    pub chapters: Vec<Chapter>,
    /// FFmpeg encoder thread bound (resource governance workers).
    /// 0 = let FFmpeg decide (legacy default for library callers).
    pub threads: usize,
}

impl Default for EncodeRequest {
    fn default() -> EncodeRequest {
        EncodeRequest {
            frames_dir: PathBuf::new(),
            start_frame: 0,
            frame_count: 0,
            fps: 30,
            audio_wav: None,
            subtitles_srt: None,
            output: PathBuf::new(),
            quality: Quality::Standard,
            codec: Codec::H264,
            loudnorm: false,
            chapters: Vec::new(),
            threads: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct StreamInfo {
    pub codec_type: String,
    pub codec_name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    /// Pixel format (video), e.g. yuv420p / yuva444p12le.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pix_fmt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_space: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_transfer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_primaries: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_range: Option<String>,
    /// Audio sample rate / channel count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u32>,
    /// Stream tags (language, title, ...), sorted by key.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub tags: std::collections::BTreeMap<String, String>,
    /// Disposition flags that are set (default, forced, ...).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dispositions: Vec<String>,
}

/// One chapter marker read back from a probed file.
#[derive(Debug, Clone, Serialize)]
pub struct ProbeChapter {
    pub start_seconds: f64,
    pub end_seconds: f64,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProbeReport {
    pub path: String,
    pub duration_seconds: f64,
    pub size_bytes: u64,
    pub streams: Vec<StreamInfo>,
    /// Loudness normalization measurements, when it was requested
    /// and applied. `None` when not requested, or when requested
    /// but there was no audio (see `loudness_note`).
    /// Chapter markers embedded in the file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters: Vec<ProbeChapter>,
    /// Container format tags (title, artist, ...).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub format_tags: std::collections::BTreeMap<String, String>,
    pub loudness: Option<LoudnessReport>,
    /// Why loudness normalization did not run, when it was
    /// requested but could not apply.
    pub loudness_note: Option<String>,
}

/// The report [`encode_mp4`] returns: probe facts plus encode
/// outcomes (loudness). Alias of [`ProbeReport`].
pub type EncodeReport = ProbeReport;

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

struct ToolOutput {
    stdout: String,
    stderr: String,
}

fn run_tool_capture(tool: &str, args: &[String]) -> Result<ToolOutput, EncodingError> {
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
    Ok(ToolOutput {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn run_tool(tool: &str, args: &[String]) -> Result<String, EncodingError> {
    Ok(run_tool_capture(tool, args)?.stdout)
}

/// Version string of the ffmpeg on PATH (first line), or a typed
/// missing-tool error.
pub fn ffmpeg_version() -> Result<String, EncodingError> {
    let out = run_tool("ffmpeg", &["-version".to_string()])?;
    Ok(out.lines().next().unwrap_or("ffmpeg").to_string())
}

/// Parse `ffmpeg -encoders` output into encoder names. Pure;
/// unit-tested without FFmpeg present.
pub fn parse_encoders_output(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let (Some(flags), Some(name)) = (fields.next(), fields.next()) else {
            continue;
        };
        // Encoder rows look like ` V....D libx264   libx264 H.264…`:
        // a 6-char flag field starting with V/A/S, then the name.
        // Legend rows (` V..... = Video`) have "=" as the name.
        let is_encoder_row = flags.len() == 6
            && matches!(flags.as_bytes()[0], b'V' | b'A' | b'S')
            && flags.bytes().all(|b| b.is_ascii_alphabetic() || b == b'.')
            && name != "=";
        if is_encoder_row {
            names.push(name.to_string());
        }
    }
    names
}

/// Encoder names the FFmpeg on PATH provides.
pub fn available_encoders() -> Result<Vec<String>, EncodingError> {
    let out = run_tool(
        "ffmpeg",
        &["-hide_banner".to_string(), "-encoders".to_string()],
    )?;
    Ok(parse_encoders_output(&out))
}

/// Whether the FFmpeg on PATH provides the named encoder.
pub fn encoder_available(name: &str) -> Result<bool, EncodingError> {
    Ok(available_encoders()?.iter().any(|e| e == name))
}

/// Pick the encoder for `codec` from an available-encoders list:
/// first candidate present, else a typed [`EncodingError::EncoderMissing`].
/// Pure; unit-tested without FFmpeg present.
pub fn resolve_encoder_from(
    codec: Codec,
    available: &[String],
) -> Result<&'static str, EncodingError> {
    for &candidate in codec.encoder_candidates() {
        if available.iter().any(|e| e == candidate) {
            return Ok(candidate);
        }
    }
    Err(EncodingError::EncoderMissing {
        codec,
        encoder: codec.encoder_candidates().join(" or "),
    })
}

/// Resolve the encoder for `codec` against the FFmpeg on PATH.
pub fn resolve_encoder(codec: Codec) -> Result<&'static str, EncodingError> {
    resolve_encoder_from(codec, &available_encoders()?)
}

/// Validate chapter markers: finite, non-negative, strictly
/// increasing start times, non-empty titles.
pub fn validate_chapters(chapters: &[Chapter]) -> Result<(), EncodingError> {
    let mut previous: Option<f64> = None;
    for (index, chapter) in chapters.iter().enumerate() {
        if !chapter.start_seconds.is_finite() {
            return Err(EncodingError::Validation(format!(
                "chapter {index} start_seconds must be finite, got {}",
                chapter.start_seconds
            )));
        }
        if chapter.start_seconds < 0.0 {
            return Err(EncodingError::Validation(format!(
                "chapter {index} start_seconds must be non-negative, got {}",
                chapter.start_seconds
            )));
        }
        if let Some(prev) = previous {
            if chapter.start_seconds <= prev {
                return Err(EncodingError::Validation(format!(
                    "chapters must be sorted by strictly increasing start_seconds: \
                     chapter {index} starts at {} after {prev}",
                    chapter.start_seconds
                )));
            }
        }
        if chapter.title.trim().is_empty() {
            return Err(EncodingError::Validation(format!(
                "chapter {index} title must not be empty"
            )));
        }
        previous = Some(chapter.start_seconds);
    }
    Ok(())
}

/// Escape a value for ffmetadata: `=`, `;`, `#`, `\` and newline
/// are backslash-escaped per the ffmetadata spec.
fn escape_ffmetadata_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '=' | ';' | '#' | '\\' | '\n' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

/// Render chapters as an ffmetadata document. Each chapter ends
/// where the next begins; the last ends at `duration_seconds`.
/// Validates the chapters and that every chapter fits inside the
/// duration at millisecond resolution. Pure; unit-tested.
pub fn chapters_ffmetadata(
    chapters: &[Chapter],
    duration_seconds: f64,
) -> Result<String, EncodingError> {
    validate_chapters(chapters)?;
    if !duration_seconds.is_finite() || duration_seconds <= 0.0 {
        return Err(EncodingError::Validation(format!(
            "duration_seconds must be positive and finite, got {duration_seconds}"
        )));
    }
    let duration_ms = (duration_seconds * 1000.0).round() as i64;
    let mut text = String::from(";FFMETADATA1\n");
    for (index, chapter) in chapters.iter().enumerate() {
        let start_ms = (chapter.start_seconds * 1000.0).round() as i64;
        let end_ms = match chapters.get(index + 1) {
            Some(next) => (next.start_seconds * 1000.0).round() as i64,
            None => duration_ms,
        };
        if end_ms <= start_ms {
            return Err(EncodingError::Validation(format!(
                "chapter {index} starting at {}s does not fit inside the \
                 {duration_seconds}s duration (or is closer than 1ms to the next chapter)",
                chapter.start_seconds
            )));
        }
        text.push_str(&format!(
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={start_ms}\nEND={end_ms}\ntitle={}\n",
            escape_ffmetadata_value(&chapter.title)
        ));
    }
    Ok(text)
}

/// Format a loudnorm parameter: two decimals max, no trailing
/// zeros (`-14`, `-1.5`, `-23.45`).
fn fmt_loudnorm_value(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

/// First-pass loudnorm command arguments: measure `wav`, printing
/// the measurements as JSON (to stderr). Pure; unit-tested.
pub fn loudnorm_measure_args(wav: &Path) -> Vec<String> {
    vec![
        "-hide_banner".to_string(),
        "-i".into(),
        wav.display().to_string(),
        "-vn".into(),
        "-af".into(),
        format!(
            "loudnorm=I={}:TP={}:LRA={}:print_format=json",
            fmt_loudnorm_value(LOUDNORM_TARGET_I),
            fmt_loudnorm_value(LOUDNORM_TARGET_TP),
            fmt_loudnorm_value(LOUDNORM_TARGET_LRA),
        ),
        "-f".into(),
        "null".into(),
        "-".into(),
    ]
}

/// Parse the loudnorm JSON block FFmpeg prints to stderr in the
/// measurement pass. Pure; unit-tested from a fixture string.
pub fn parse_loudnorm_json(stderr: &str) -> Result<LoudnormMeasured, EncodingError> {
    // Anchor on the measurement key so surrounding log lines (which
    // may contain braces) cannot confuse the extraction.
    let anchor = stderr
        .find("\"input_i\"")
        .ok_or_else(|| EncodingError::LoudnormParse("no loudnorm JSON in ffmpeg output".into()))?;
    let start = stderr[..anchor]
        .rfind('{')
        .ok_or_else(|| EncodingError::LoudnormParse("no JSON block in ffmpeg output".into()))?;
    let end = stderr[anchor..]
        .find('}')
        .map(|offset| anchor + offset)
        .ok_or_else(|| EncodingError::LoudnormParse("unterminated JSON block".into()))?;
    let value: serde_json::Value = serde_json::from_str(&stderr[start..=end])
        .map_err(|e| EncodingError::LoudnormParse(e.to_string()))?;
    let field = |name: &str| -> Result<f64, EncodingError> {
        let raw = value
            .get(name)
            .ok_or_else(|| EncodingError::LoudnormParse(format!("missing '{name}'")))?;
        // FFmpeg prints these as strings ("-23.45"); accept numbers too.
        let parsed = match raw {
            serde_json::Value::String(text) => text.trim().parse::<f64>().ok(),
            serde_json::Value::Number(number) => number.as_f64(),
            _ => None,
        };
        parsed
            .ok_or_else(|| EncodingError::LoudnormParse(format!("'{name}' is not a number: {raw}")))
    };
    let measured = LoudnormMeasured {
        input_i: field("input_i")?,
        input_tp: field("input_tp")?,
        input_lra: field("input_lra")?,
        input_thresh: field("input_thresh")?,
        // Always printed by FFmpeg; default to no offset if absent.
        target_offset: field("target_offset").unwrap_or(0.0),
    };
    let values = [
        ("input_i", measured.input_i),
        ("input_tp", measured.input_tp),
        ("input_lra", measured.input_lra),
        ("input_thresh", measured.input_thresh),
        ("target_offset", measured.target_offset),
    ];
    for (name, value) in values {
        if !value.is_finite() {
            return Err(EncodingError::LoudnormParse(format!(
                "'{name}' is not finite ({value}) — the audio may be silent"
            )));
        }
    }
    Ok(measured)
}

/// Second-pass loudnorm filter applying first-pass measurements
/// with linear normalization to the target. Pure; unit-tested.
pub fn loudnorm_filter(measured: &LoudnormMeasured) -> String {
    format!(
        "loudnorm=I={}:TP={}:LRA={}:measured_I={}:measured_TP={}:measured_LRA={}\
         :measured_thresh={}:offset={}:linear=true",
        fmt_loudnorm_value(LOUDNORM_TARGET_I),
        fmt_loudnorm_value(LOUDNORM_TARGET_TP),
        fmt_loudnorm_value(LOUDNORM_TARGET_LRA),
        fmt_loudnorm_value(measured.input_i),
        fmt_loudnorm_value(measured.input_tp),
        fmt_loudnorm_value(measured.input_lra),
        fmt_loudnorm_value(measured.input_thresh),
        fmt_loudnorm_value(measured.target_offset),
    )
}

/// Run the loudnorm measurement pass over `wav`.
pub fn measure_loudnorm(wav: &Path) -> Result<LoudnormMeasured, EncodingError> {
    measure_loudnorm_target(wav, &LoudnessTarget::youtube())
}

/// A loudness delivery target (EBU R128 integrated loudness,
/// true-peak ceiling, loudness range).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LoudnessTarget {
    pub name: &'static str,
    pub integrated_lufs: f64,
    pub true_peak_dbtp: f64,
    pub loudness_range_lu: f64,
}

impl LoudnessTarget {
    /// YouTube / common streaming: -14 LUFS, -1.5 dBTP.
    pub fn youtube() -> LoudnessTarget {
        LoudnessTarget {
            name: "youtube",
            integrated_lufs: LOUDNORM_TARGET_I,
            true_peak_dbtp: LOUDNORM_TARGET_TP,
            loudness_range_lu: LOUDNORM_TARGET_LRA,
        }
    }
    /// Podcast / Apple Podcasts: -16 LUFS stereo, -1 dBTP.
    pub fn podcast() -> LoudnessTarget {
        LoudnessTarget {
            name: "podcast",
            integrated_lufs: -16.0,
            true_peak_dbtp: -1.0,
            loudness_range_lu: 11.0,
        }
    }
    /// EBU R128 broadcast: -23 LUFS, -1 dBTP.
    pub fn broadcast_ebu() -> LoudnessTarget {
        LoudnessTarget {
            name: "broadcast-ebu",
            integrated_lufs: -23.0,
            true_peak_dbtp: -1.0,
            loudness_range_lu: 20.0,
        }
    }
    /// ATSC A/85 broadcast: -24 LUFS, -2 dBTP.
    pub fn broadcast_atsc() -> LoudnessTarget {
        LoudnessTarget {
            name: "broadcast-atsc",
            integrated_lufs: -24.0,
            true_peak_dbtp: -2.0,
            loudness_range_lu: 20.0,
        }
    }
    pub fn parse(text: &str) -> Result<LoudnessTarget, EncodingError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "youtube" | "streaming" => Ok(LoudnessTarget::youtube()),
            "podcast" => Ok(LoudnessTarget::podcast()),
            "broadcast" | "broadcast-ebu" | "ebu" => Ok(LoudnessTarget::broadcast_ebu()),
            "broadcast-atsc" | "atsc" => Ok(LoudnessTarget::broadcast_atsc()),
            other => Err(EncodingError::Validation(format!(
                "unknown loudness target '{other}' (expected youtube|podcast|broadcast-ebu|broadcast-atsc)"
            ))),
        }
    }
    pub fn all() -> Vec<LoudnessTarget> {
        vec![
            LoudnessTarget::youtube(),
            LoudnessTarget::podcast(),
            LoudnessTarget::broadcast_ebu(),
            LoudnessTarget::broadcast_atsc(),
        ]
    }
    pub fn validate(&self) -> Result<(), EncodingError> {
        if !(-70.0..=0.0).contains(&self.integrated_lufs)
            || !(-20.0..=0.0).contains(&self.true_peak_dbtp)
            || !(1.0..=50.0).contains(&self.loudness_range_lu)
        {
            return Err(EncodingError::Validation(format!(
                "loudness target out of range: {} LUFS / {} dBTP / {} LU",
                self.integrated_lufs, self.true_peak_dbtp, self.loudness_range_lu
            )));
        }
        Ok(())
    }
}

pub fn loudnorm_measure_args_target(wav: &Path, target: &LoudnessTarget) -> Vec<String> {
    vec![
        "-hide_banner".to_string(),
        "-i".into(),
        wav.display().to_string(),
        "-vn".into(),
        "-af".into(),
        format!(
            "loudnorm=I={}:TP={}:LRA={}:print_format=json",
            fmt_loudnorm_value(target.integrated_lufs),
            fmt_loudnorm_value(target.true_peak_dbtp),
            fmt_loudnorm_value(target.loudness_range_lu),
        ),
        "-f".into(),
        "null".into(),
        "-".into(),
    ]
}

pub fn loudnorm_filter_target(measured: &LoudnormMeasured, target: &LoudnessTarget) -> String {
    format!(
        "loudnorm=I={}:TP={}:LRA={}:measured_I={}:measured_TP={}:measured_LRA={}         :measured_thresh={}:offset={}:linear=true",
        fmt_loudnorm_value(target.integrated_lufs),
        fmt_loudnorm_value(target.true_peak_dbtp),
        fmt_loudnorm_value(target.loudness_range_lu),
        fmt_loudnorm_value(measured.input_i),
        fmt_loudnorm_value(measured.input_tp),
        fmt_loudnorm_value(measured.input_lra),
        fmt_loudnorm_value(measured.input_thresh),
        fmt_loudnorm_value(measured.target_offset),
    )
}

pub fn measure_loudnorm_target(
    wav: &Path,
    target: &LoudnessTarget,
) -> Result<LoudnormMeasured, EncodingError> {
    target.validate()?;
    let output = run_tool_capture("ffmpeg", &loudnorm_measure_args_target(wav, target))?;
    parse_loudnorm_json(&output.stderr)
}

/// Video-encoder argument block for a resolved encoder. The H.264
/// block is byte-identical to the original command construction.
fn video_encoder_args(codec: Codec, encoder: &str, quality: Quality) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-c:v".to_string(),
        encoder.to_string(),
        "-pix_fmt".into(),
        "yuv420p".into(),
    ];
    if codec != Codec::ProRes {
        args.extend(["-crf".to_string(), quality.crf_for(codec).to_string()]);
    }
    match encoder {
        "libvpx-vp9" => {
            args.extend([
                "-b:v".to_string(),
                "0".into(),
                "-deadline".into(),
                "good".into(),
                "-cpu-used".into(),
                quality.preset_for(codec).into(),
                "-row-mt".into(),
                "1".into(),
            ]);
        }
        "prores_ks" => {
            // 4444 profile (alpha-capable); pix_fmt overridden by
            // the finishing path when alpha is requested.
            args.extend(["-profile:v".to_string(), "4".into()]);
        }
        "libaom-av1" => {
            // libaom CRF mode is constant-quality only with -b:v 0,
            // and speed is -cpu-used, not -preset.
            args.extend([
                "-b:v".to_string(),
                "0".into(),
                "-cpu-used".into(),
                quality.aom_cpu_used().to_string(),
            ]);
        }
        _ => {
            args.extend(["-preset".to_string(), quality.preset_for(codec).into()]);
            if codec == Codec::Hevc {
                // hvc1 tag: HEVC-in-MP4 playback on Apple players.
                args.extend(["-tag:v".to_string(), "hvc1".into()]);
            }
        }
    }
    args
}

/// Build the full ffmpeg argument list. Pure function, unit-tested;
/// `encode_mp4` resolves `encoder` by probing FFmpeg, measures
/// loudness into `loudnorm`, and writes `chapters_metadata`
/// before calling this.
pub fn build_ffmpeg_args(
    request: &EncodeRequest,
    encoder: &str,
    loudnorm: Option<&LoudnormMeasured>,
    chapters_metadata: Option<&Path>,
) -> Vec<String> {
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
    let chapters_input = chapters_metadata.map(|metadata| {
        args.push("-f".into());
        args.push("ffmetadata".into());
        args.push("-i".into());
        args.push(metadata.display().to_string());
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
    if let Some(index) = chapters_input {
        // -map_chapters embeds the chapter markers; -map_metadata
        // carries any global metadata from the same file.
        args.push("-map_metadata".into());
        args.push(index.to_string());
        args.push("-map_chapters".into());
        args.push(index.to_string());
    }

    args.push("-frames:v".to_string());
    args.push(request.frame_count.to_string());
    args.extend(video_encoder_args(request.codec, encoder, request.quality));
    args.extend(["-r".to_string(), request.fps.to_string()]);
    if audio_input.is_some() {
        if let Some(measured) = loudnorm {
            args.extend(["-af".to_string(), loudnorm_filter(measured)]);
        }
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

/// Build the ffmpeg argument list for a request with its codec's
/// preferred encoder and no loudnorm/chapters applied — a command
/// preview. `encode_mp4` probes for the real encoder (AV1 may
/// fall back to libaom-av1), measures loudness, and writes the
/// chapters file, so its actual command can differ when those
/// features are on. For a plain H.264 request this is exactly the
/// command that runs.
pub fn ffmpeg_args(request: &EncodeRequest) -> Vec<String> {
    build_ffmpeg_args(request, request.codec.preferred_encoder(), None, None)
}

/// Temporary ffmetadata path beside the output (removed after the
/// encode, success or failure).
fn chapters_metadata_path(output: &Path) -> PathBuf {
    let stem = output
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    output.with_file_name(format!(
        ".{stem}.{}.chapters.ffmetadata",
        std::process::id()
    ))
}

/// Encode the MP4, then probe and return the validation report.
pub fn encode_mp4(request: &EncodeRequest) -> Result<ProbeReport, EncodingError> {
    if request.frame_count == 0 {
        return Err(EncodingError::Validation(
            "frame_count must be at least 1".into(),
        ));
    }
    if request.codec == Codec::ProRes {
        return Err(EncodingError::Validation(
            "ProRes needs a MOV container; use the finishing export (rustmotion finish export --codec prores)".into(),
        ));
    }
    if request.fps == 0 {
        return Err(EncodingError::Validation("fps must be at least 1".into()));
    }
    let duration_seconds = request.frame_count as f64 / request.fps as f64;
    // Render (and thereby validate) the chapters document up front,
    // before any tool runs.
    let chapters_text = if request.chapters.is_empty() {
        None
    } else {
        Some(chapters_ffmetadata(&request.chapters, duration_seconds)?)
    };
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
    let encoder = resolve_encoder(request.codec)?;

    let mut loudness = None;
    let mut loudness_note = None;
    let mut measured = None;
    if request.loudnorm {
        match &request.audio_wav {
            Some(wav) => {
                let m = measure_loudnorm(wav)?;
                loudness = Some(LoudnessReport::from(&m));
                measured = Some(m);
            }
            None => {
                loudness_note =
                    Some("loudnorm requested but the encode has no audio track; skipped".into());
            }
        }
    }

    let chapters_path = match &chapters_text {
        Some(text) => {
            let path = chapters_metadata_path(&request.output);
            std::fs::write(&path, text).map_err(|source| EncodingError::Io {
                action: "write chapters metadata to".into(),
                path: path.display().to_string(),
                source,
            })?;
            Some(path)
        }
        None => None,
    };

    let args = build_ffmpeg_args(
        request,
        encoder,
        measured.as_ref(),
        chapters_path.as_deref(),
    );
    let encode_result = run_tool("ffmpeg", &args);
    if let Some(path) = &chapters_path {
        let _ = std::fs::remove_file(path);
    }
    encode_result?;

    let mut report = probe(&request.output)?;
    report.loudness = loudness;
    report.loudness_note = loudness_note;
    Ok(report)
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
            "-show_chapters".into(),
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
            let text_field = |name: &str| {
                stream
                    .get(name)
                    .and_then(|v| v.as_str())
                    .filter(|v| !v.is_empty() && *v != "unknown")
                    .map(str::to_string)
            };
            let mut tags = std::collections::BTreeMap::new();
            if let Some(map) = stream.get("tags").and_then(|t| t.as_object()) {
                for (key, value) in map {
                    if let Some(text) = value.as_str() {
                        tags.insert(key.clone(), text.to_string());
                    }
                }
            }
            let mut dispositions = Vec::new();
            if let Some(map) = stream.get("disposition").and_then(|d| d.as_object()) {
                for (key, value) in map {
                    if value.as_u64() == Some(1) {
                        dispositions.push(key.clone());
                    }
                }
            }
            dispositions.sort();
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
                pix_fmt: text_field("pix_fmt"),
                color_space: text_field("color_space"),
                color_transfer: text_field("color_transfer"),
                color_primaries: text_field("color_primaries"),
                color_range: text_field("color_range"),
                sample_rate: stream
                    .get("sample_rate")
                    .and_then(|v| v.as_str())
                    .and_then(|v| v.parse().ok()),
                channels: stream
                    .get("channels")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32),
                tags,
                dispositions,
            });
        }
    }
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut chapters = Vec::new();
    if let Some(list) = value.get("chapters").and_then(|c| c.as_array()) {
        for chapter in list {
            let parse_time = |name: &str| {
                chapter
                    .get(name)
                    .and_then(|v| v.as_str())
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(0.0)
            };
            chapters.push(ProbeChapter {
                start_seconds: parse_time("start_time"),
                end_seconds: parse_time("end_time"),
                title: chapter
                    .pointer("/tags/title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    let mut format_tags = std::collections::BTreeMap::new();
    if let Some(map) = value.pointer("/format/tags").and_then(|t| t.as_object()) {
        for (key, val) in map {
            if let Some(text) = val.as_str() {
                format_tags.insert(key.clone(), text.to_string());
            }
        }
    }
    Ok(ProbeReport {
        path: path.display().to_string(),
        duration_seconds: duration,
        size_bytes,
        streams,
        chapters,
        format_tags,
        loudness: None,
        loudness_note: None,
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

/// Check a probe report against expectations, expecting an H.264
/// video stream; returns every mismatch found (empty = valid).
pub fn validate_report(
    report: &ProbeReport,
    expect_width: u32,
    expect_height: u32,
    expect_fps: u32,
    expect_duration_seconds: f64,
    expect_audio: bool,
) -> Vec<String> {
    validate_report_for_codec(
        report,
        Codec::H264,
        expect_width,
        expect_height,
        expect_fps,
        expect_duration_seconds,
        expect_audio,
    )
}

/// Like [`validate_report`], expecting the given video codec.
pub fn validate_report_for_codec(
    report: &ProbeReport,
    expect_codec: Codec,
    expect_width: u32,
    expect_height: u32,
    expect_fps: u32,
    expect_duration_seconds: f64,
    expect_audio: bool,
) -> Vec<String> {
    let mut failures = Vec::new();
    match report.video() {
        Some(video) => {
            if video.codec_name != expect_codec.as_str() {
                failures.push(format!(
                    "video codec is {}, expected {}",
                    video.codec_name,
                    expect_codec.as_str()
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
            ..Default::default()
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
    fn h264_command_is_byte_identical_to_original() {
        // The exact argument vector the pre-Wave-3 builder produced
        // for this request; H.264 behavior must not drift.
        let expected: Vec<&str> = vec![
            "-y",
            "-framerate",
            "30",
            "-start_number",
            "0",
            "-i",
            "output/frames/frame_%06d.png",
            "-i",
            "output/mix.wav",
            "-i",
            "output/subs.srt",
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
            "-map",
            "2:s:0",
            "-frames:v",
            "360",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "20",
            "-preset",
            "medium",
            "-r",
            "30",
            "-c:a",
            "aac",
            "-b:a",
            "160k",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-c:s",
            "mov_text",
            "-threads",
            "2",
            "-movflags",
            "+faststart",
            "output/final.mp4",
        ];
        assert_eq!(ffmpeg_args(&request()), expected);
    }

    #[test]
    fn quality_presets_parse() {
        assert_eq!(Quality::parse("draft").unwrap(), Quality::Draft);
        assert_eq!(Quality::parse("HIGH").unwrap(), Quality::High);
        assert!(Quality::parse("ultra").is_err());
        assert!(Quality::Draft.crf() > Quality::High.crf());
    }

    #[test]
    fn codec_parse_and_names() {
        assert_eq!(Codec::default(), Codec::H264);
        assert_eq!(Codec::parse("h264").unwrap(), Codec::H264);
        assert_eq!(Codec::parse("HEVC").unwrap(), Codec::Hevc);
        assert_eq!(Codec::parse(" av1 ").unwrap(), Codec::Av1);
        assert_eq!(Codec::parse("vp9").unwrap(), Codec::Vp9);
        assert_eq!(Codec::parse("prores").unwrap(), Codec::ProRes);
        assert!(Codec::parse("wmv").is_err());
        assert_eq!(Codec::H264.as_str(), "h264");
        assert_eq!(Codec::Hevc.as_str(), "hevc");
        assert_eq!(Codec::Av1.as_str(), "av1");
        assert_eq!(Codec::H264.preferred_encoder(), "libx264");
        assert_eq!(Codec::Hevc.preferred_encoder(), "libx265");
        assert_eq!(Codec::Av1.preferred_encoder(), "libsvtav1");
        assert_eq!(
            Codec::Av1.encoder_candidates(),
            &["libsvtav1", "libaom-av1"]
        );
    }

    #[test]
    fn quality_mapping_per_codec() {
        assert_eq!(Quality::Draft.crf_for(Codec::H264), 28);
        assert_eq!(Quality::Standard.crf_for(Codec::H264), 20);
        assert_eq!(Quality::High.crf_for(Codec::H264), 16);
        assert_eq!(Quality::Draft.crf_for(Codec::Hevc), 32);
        assert_eq!(Quality::Standard.crf_for(Codec::Hevc), 26);
        assert_eq!(Quality::High.crf_for(Codec::Hevc), 20);
        assert_eq!(Quality::Draft.crf_for(Codec::Av1), 45);
        assert_eq!(Quality::Standard.crf_for(Codec::Av1), 35);
        assert_eq!(Quality::High.crf_for(Codec::Av1), 28);
        assert_eq!(Quality::Draft.preset_for(Codec::Hevc), "veryfast");
        assert_eq!(Quality::High.preset_for(Codec::Hevc), "slow");
        assert_eq!(Quality::Draft.preset_for(Codec::Av1), "8");
        assert_eq!(Quality::Standard.preset_for(Codec::Av1), "6");
        assert_eq!(Quality::High.preset_for(Codec::Av1), "4");
        assert_eq!(Quality::Draft.aom_cpu_used(), 6);
        assert_eq!(Quality::Standard.aom_cpu_used(), 4);
        assert_eq!(Quality::High.aom_cpu_used(), 2);
    }

    #[test]
    fn encoders_output_parsing_and_resolution() {
        let fixture = "\
Encoders:
 V..... = Video
 A..... = Audio
 S..... = Subtitle
 V....D = Direct rendering method
 ------
 V....D libx264              libx264 H.264 / AVC (codec h264)
 V....D libx265              libx265 H.265 / HEVC (codec hevc)
 V....D libaom-av1           libaom AV1 (codec av1)
 A..... aac                  AAC (Advanced Audio Coding)
 S..... mov_text             3GPP Timed Text subtitle
";
        let available = parse_encoders_output(fixture);
        assert_eq!(
            available,
            vec!["libx264", "libx265", "libaom-av1", "aac", "mov_text"]
        );
        assert_eq!(
            resolve_encoder_from(Codec::H264, &available).unwrap(),
            "libx264"
        );
        assert_eq!(
            resolve_encoder_from(Codec::Hevc, &available).unwrap(),
            "libx265"
        );
        // SVT-AV1 absent: falls back to libaom-av1.
        assert_eq!(
            resolve_encoder_from(Codec::Av1, &available).unwrap(),
            "libaom-av1"
        );
        let with_svt: Vec<String> = ["libsvtav1", "libaom-av1"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            resolve_encoder_from(Codec::Av1, &with_svt).unwrap(),
            "libsvtav1"
        );

        let none: Vec<String> = vec!["aac".to_string()];
        match resolve_encoder_from(Codec::Av1, &none) {
            Err(EncodingError::EncoderMissing { codec, encoder }) => {
                assert_eq!(codec, Codec::Av1);
                assert_eq!(encoder, "libsvtav1 or libaom-av1");
            }
            other => panic!("expected EncoderMissing, got {other:?}"),
        }
        let message = resolve_encoder_from(Codec::Hevc, &none)
            .unwrap_err()
            .to_string();
        assert!(message.contains("libx265"), "{message}");
        assert!(message.contains("ffmpeg -encoders"), "{message}");
    }

    #[test]
    fn ffmpeg_args_per_codec() {
        let mut hevc = request();
        hevc.codec = Codec::Hevc;
        let joined = ffmpeg_args(&hevc).join(" ");
        assert!(joined.contains("-c:v libx265"), "{joined}");
        assert!(joined.contains("-crf 26"), "{joined}");
        assert!(joined.contains("-preset medium"), "{joined}");
        assert!(joined.contains("-tag:v hvc1"), "{joined}");

        let mut av1 = request();
        av1.codec = Codec::Av1;
        let joined = ffmpeg_args(&av1).join(" ");
        assert!(joined.contains("-c:v libsvtav1"), "{joined}");
        assert!(joined.contains("-crf 35"), "{joined}");
        assert!(joined.contains("-preset 6"), "{joined}");
        assert!(!joined.contains("-cpu-used"), "{joined}");

        // libaom fallback: -b:v 0 + -cpu-used, no -preset.
        let joined = build_ffmpeg_args(&av1, "libaom-av1", None, None).join(" ");
        assert!(joined.contains("-c:v libaom-av1"), "{joined}");
        assert!(joined.contains("-crf 35"), "{joined}");
        assert!(joined.contains("-b:v 0"), "{joined}");
        assert!(joined.contains("-cpu-used 4"), "{joined}");
        assert!(!joined.contains("-preset"), "{joined}");
    }

    #[test]
    fn loudnorm_measure_args_filter_and_parse() {
        let args = loudnorm_measure_args(Path::new("output/mix.wav")).join(" ");
        assert!(args.contains("-i output/mix.wav"), "{args}");
        assert!(
            args.contains("loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json"),
            "{args}"
        );
        assert!(args.contains("-f null -"), "{args}");

        // Shape of real ffmpeg stderr: log lines, then the JSON block.
        let stderr = "\
[Parsed_loudnorm_0 @ 0x55] 
{
\t\"input_i\" : \"-23.45\",
\t\"input_tp\" : \"-4.20\",
\t\"input_lra\" : \"6.10\",
\t\"input_thresh\" : \"-34.67\",
\t\"output_i\" : \"-14.02\",
\t\"output_tp\" : \"-1.50\",
\t\"output_lra\" : \"6.00\",
\t\"output_thresh\" : \"-24.10\",
\t\"normalization_type\" : \"dynamic\",
\t\"target_offset\" : \"0.02\"
}
";
        let measured = parse_loudnorm_json(stderr).expect("parse loudnorm fixture");
        assert_eq!(measured.input_i, -23.45);
        assert_eq!(measured.input_tp, -4.20);
        assert_eq!(measured.input_lra, 6.10);
        assert_eq!(measured.input_thresh, -34.67);
        assert_eq!(measured.target_offset, 0.02);
        assert_eq!(
            loudnorm_filter(&measured),
            "loudnorm=I=-14:TP=-1.5:LRA=11:measured_I=-23.45:measured_TP=-4.2\
             :measured_LRA=6.1:measured_thresh=-34.67:offset=0.02:linear=true"
        );

        let report = LoudnessReport::from(&measured);
        assert_eq!(report.input_i, -23.45);
        assert_eq!(report.target_i, -14.0);
        assert_eq!(report.target_tp, -1.5);
        assert_eq!(report.target_lra, 11.0);

        // The filter lands on the audio stream in the encode command.
        let mut req = request();
        req.loudnorm = true;
        let joined = build_ffmpeg_args(&req, "libx264", Some(&measured), None).join(" ");
        assert!(joined.contains("-af loudnorm=I=-14"), "{joined}");
        assert!(joined.contains("linear=true"), "{joined}");
    }

    #[test]
    fn loudnorm_parse_failures_are_typed() {
        assert!(matches!(
            parse_loudnorm_json("no json here"),
            Err(EncodingError::LoudnormParse(_))
        ));
        assert!(matches!(
            parse_loudnorm_json(r#"{"input_i" : "-23.45"}"#),
            Err(EncodingError::LoudnormParse(_))
        ));
        // Silent audio measures -inf; that must not reach the filter.
        let silent = r#"{
            "input_i" : "-inf", "input_tp" : "-inf",
            "input_lra" : "0.00", "input_thresh" : "-inf",
            "target_offset" : "inf"
        }"#;
        assert!(matches!(
            parse_loudnorm_json(silent),
            Err(EncodingError::LoudnormParse(_))
        ));
    }

    #[test]
    fn chapters_metadata_text_and_escaping() {
        let chapters = vec![
            Chapter {
                start_seconds: 0.0,
                title: "Intro = start; #1".into(),
            },
            Chapter {
                start_seconds: 5.25,
                title: "Back\\slash\nnewline".into(),
            },
        ];
        let text = chapters_ffmetadata(&chapters, 12.0).expect("metadata");
        let expected = "\
;FFMETADATA1
[CHAPTER]
TIMEBASE=1/1000
START=0
END=5250
title=Intro \\= start\\; \\#1
[CHAPTER]
TIMEBASE=1/1000
START=5250
END=12000
title=Back\\\\slash\\\nnewline
";
        assert_eq!(text, expected);
    }

    #[test]
    fn chapters_validation() {
        let chapter = |start_seconds: f64, title: &str| Chapter {
            start_seconds,
            title: title.into(),
        };
        assert!(validate_chapters(&[]).is_ok());
        assert!(validate_chapters(&[chapter(0.0, "A"), chapter(2.0, "B")]).is_ok());
        assert!(validate_chapters(&[chapter(-1.0, "A")]).is_err());
        assert!(validate_chapters(&[chapter(f64::NAN, "A")]).is_err());
        assert!(validate_chapters(&[chapter(2.0, "A"), chapter(1.0, "B")]).is_err());
        assert!(validate_chapters(&[chapter(1.0, "A"), chapter(1.0, "B")]).is_err());
        assert!(validate_chapters(&[chapter(0.0, "  ")]).is_err());
        // Beyond the duration, and sub-millisecond spacing.
        assert!(chapters_ffmetadata(&[chapter(12.0, "Late")], 12.0).is_err());
        assert!(chapters_ffmetadata(&[chapter(0.0, "A"), chapter(0.0004, "B")], 12.0).is_err());
    }

    #[test]
    fn ffmpeg_args_with_chapters_input() {
        let mut req = request();
        req.chapters = vec![Chapter {
            start_seconds: 0.0,
            title: "Intro".into(),
        }];
        let metadata = Path::new("output/.final.chapters.ffmetadata");
        let joined = build_ffmpeg_args(&req, "libx264", None, Some(metadata)).join(" ");
        // Chapters file is input 3 (after frames, audio, subtitles).
        assert!(
            joined.contains("-f ffmetadata -i output/.final.chapters.ffmetadata"),
            "{joined}"
        );
        assert!(joined.contains("-map_metadata 3"), "{joined}");
        assert!(joined.contains("-map_chapters 3"), "{joined}");
    }

    #[test]
    fn encode_request_defaults() {
        let req = EncodeRequest::default();
        assert_eq!(req.codec, Codec::H264);
        assert!(!req.loudnorm);
        assert!(req.chapters.is_empty());
        assert_eq!(req.quality, Quality::Standard);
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
        assert!(report.loudness.is_none());
        assert!(validate_report(&report, 640, 360, 30, 12.0, true).is_empty());
        assert!(!validate_report(&report, 1280, 720, 30, 12.0, true).is_empty());
        assert!(!validate_report(&report, 640, 360, 30, 9.0, true).is_empty());
        // Same report against a HEVC expectation fails on codec only.
        let failures = validate_report_for_codec(&report, Codec::Hevc, 640, 360, 30, 12.0, true);
        assert_eq!(failures.len(), 1);
        assert!(failures[0].contains("expected hevc"), "{failures:?}");
    }

    #[test]
    fn probe_validation_accepts_hevc_and_av1() {
        for (codec_name, codec) in [("hevc", Codec::Hevc), ("av1", Codec::Av1)] {
            let json = format!(
                r#"{{
                    "streams": [
                        {{"codec_type": "video", "codec_name": "{codec_name}",
                         "width": 640, "height": 360, "avg_frame_rate": "30/1"}},
                        {{"codec_type": "audio", "codec_name": "aac"}}
                    ],
                    "format": {{"duration": "12.000000"}}
                }}"#
            );
            let report = parse_probe_json(Path::new("final.mp4"), &json).expect("parse");
            assert!(
                validate_report_for_codec(&report, codec, 640, 360, 30, 12.0, true).is_empty(),
                "{codec_name}"
            );
            // The H.264-default validator still rejects it.
            assert!(!validate_report(&report, 640, 360, 30, 12.0, true).is_empty());
        }
    }
}
