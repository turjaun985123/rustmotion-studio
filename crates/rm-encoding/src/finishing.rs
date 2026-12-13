//! Production finishing (Wave 20, RM-1701..1750): delivery
//! profiles/presets, frame/shot/scene ranges, generalized
//! encoding (H.264/HEVC/AV1/VP9/ProRes, CRF/bitrate/keyframe/
//! pixel-format/color/HDR/alpha/two-pass), soft-subtitle tracks
//! with language/default/forced metadata, container metadata,
//! output verification (probe + full decode + loudness readback),
//! proof manifests, deterministic review packages, batch export
//! queues with resume, preflight, and the production-output
//! invariants.
//!
//! Honesty rules: a codec/container/color combination this
//! pipeline cannot actually produce is a typed validation error
//! with a plain-language explanation — never a silent fallback.
//! HDR here means BT.2020 + PQ/HLG metadata and 10-bit encoding
//! of the (SDR-rendered) frames with mastering-display metadata;
//! the renderer does not yet produce HDR scene luminance, and
//! the docs say so.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    loudnorm_filter_target, measure_loudnorm_target, probe, resolve_encoder, run_tool,
    validate_chapters, Chapter, Codec, EncodingError, LoudnessReport, LoudnessTarget,
    LoudnormMeasured, ProbeReport, Quality,
};

/// Production-output invariants (RM-1750). Every finishing
/// export is checked against these before it is declared done.
pub const PRODUCTION_INVARIANTS: &[&str] = &[
    "an output is complete only after probe + full-decode verification passes",
    "frame count and duration match the requested range to within one frame",
    "audio sample rate, channel layout and loudness are measured, never assumed",
    "subtitle tracks carry language metadata; default/forced flags are explicit",
    "unsupported codec/container/color/alpha combinations fail with a plain-language reason",
    "proof manifests hash project, assets, frames and outputs with SHA-256",
    "partial or cancelled jobs are marked partial; completed artifacts are preserved",
    "resumed renders reuse only frames whose hashes still verify",
    "deterministic: same project + same settings = same frames (encoder bits may vary by FFmpeg build)",
    "no format support is claimed beyond what ffprobe read back from the actual file",
];

// ---- delivery profiles & presets (RM-1701/1719/1725/1734/1743/1746) ----

/// A named delivery profile: measurable settings, not vibes.
/// `width`/`height` of None keep the project size.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeliveryProfile {
    pub name: &'static str,
    pub kind: &'static str,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub codec: Codec,
    pub quality: Quality,
    pub container: &'static str,
    pub loudness: Option<&'static str>,
    pub alpha: bool,
    pub two_pass: bool,
    pub description: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn profile(
    name: &'static str,
    kind: &'static str,
    width: Option<u32>,
    height: Option<u32>,
    codec: Codec,
    quality: Quality,
    container: &'static str,
    loudness: Option<&'static str>,
    alpha: bool,
    two_pass: bool,
    description: &'static str,
) -> DeliveryProfile {
    DeliveryProfile {
        name,
        kind,
        width,
        height,
        codec,
        quality,
        container,
        loudness,
        alpha,
        two_pass,
        description,
    }
}

/// All built-in delivery profiles.
pub fn delivery_profiles() -> Vec<DeliveryProfile> {
    use Codec::*;
    use Quality::*;
    vec![
        profile(
            "preview",
            "preview",
            Some(640),
            Some(360),
            H264,
            Draft,
            "mp4",
            None,
            false,
            false,
            "Fast low-res preview",
        ),
        profile(
            "draft",
            "draft",
            Some(960),
            Some(540),
            H264,
            Draft,
            "mp4",
            None,
            false,
            false,
            "Draft review encode",
        ),
        profile(
            "review",
            "review",
            Some(1280),
            Some(720),
            H264,
            Standard,
            "mp4",
            Some("youtube"),
            false,
            false,
            "Review proxy with soft subtitles",
        ),
        profile(
            "final",
            "final",
            None,
            None,
            H264,
            High,
            "mp4",
            Some("youtube"),
            false,
            true,
            "Final delivery at project size, two-pass",
        ),
        profile(
            "archival",
            "archival",
            None,
            None,
            ProRes,
            High,
            "mov",
            None,
            false,
            false,
            "ProRes 4444 archival master (MOV)",
        ),
        profile(
            "alpha-overlay",
            "archival",
            None,
            None,
            ProRes,
            High,
            "mov",
            None,
            true,
            false,
            "ProRes 4444 with alpha for overlays",
        ),
        profile(
            "alpha-webm",
            "web",
            None,
            None,
            Vp9,
            Standard,
            "webm",
            None,
            true,
            false,
            "VP9 WebM with alpha (yuva420p)",
        ),
        profile(
            "youtube-1080p",
            "social",
            Some(1920),
            Some(1080),
            H264,
            High,
            "mp4",
            Some("youtube"),
            false,
            true,
            "YouTube 16:9 1080p, -14 LUFS",
        ),
        profile(
            "youtube-4k",
            "social",
            Some(3840),
            Some(2160),
            Hevc,
            High,
            "mp4",
            Some("youtube"),
            false,
            false,
            "YouTube 16:9 4K HEVC",
        ),
        profile(
            "reels-9x16",
            "social",
            Some(1080),
            Some(1920),
            H264,
            High,
            "mp4",
            Some("youtube"),
            false,
            false,
            "Instagram Reels vertical 9:16",
        ),
        profile(
            "tiktok-9x16",
            "social",
            Some(1080),
            Some(1920),
            H264,
            Standard,
            "mp4",
            Some("youtube"),
            false,
            false,
            "TikTok vertical 9:16",
        ),
        profile(
            "shorts-9x16",
            "social",
            Some(1080),
            Some(1920),
            H264,
            High,
            "mp4",
            Some("youtube"),
            false,
            false,
            "YouTube Shorts vertical 9:16",
        ),
        profile(
            "square-1x1",
            "social",
            Some(1080),
            Some(1080),
            H264,
            Standard,
            "mp4",
            Some("youtube"),
            false,
            false,
            "Square 1:1 feed video",
        ),
        profile(
            "horizontal-16x9",
            "social",
            Some(1920),
            Some(1080),
            H264,
            Standard,
            "mp4",
            Some("youtube"),
            false,
            false,
            "Horizontal 16:9",
        ),
        profile(
            "podcast-video",
            "social",
            Some(1920),
            Some(1080),
            H264,
            Standard,
            "mp4",
            Some("podcast"),
            false,
            false,
            "Podcast video, -16 LUFS",
        ),
        profile(
            "broadcast",
            "broadcast",
            Some(1920),
            Some(1080),
            Hevc,
            High,
            "mp4",
            Some("broadcast-ebu"),
            false,
            true,
            "Broadcast HEVC, EBU R128 -23 LUFS",
        ),
        profile(
            "web",
            "web",
            Some(1280),
            Some(720),
            Vp9,
            Standard,
            "webm",
            Some("youtube"),
            false,
            true,
            "Web VP9/WebM",
        ),
        profile(
            "mobile",
            "mobile",
            Some(1280),
            Some(720),
            H264,
            Draft,
            "mp4",
            Some("youtube"),
            false,
            false,
            "Mobile 720p, small file",
        ),
        profile(
            "low-resource",
            "draft",
            Some(640),
            Some(360),
            H264,
            Draft,
            "mp4",
            None,
            false,
            false,
            "Software-rendering friendly export",
        ),
    ]
}

pub fn delivery_profile(name: &str) -> Result<DeliveryProfile, EncodingError> {
    delivery_profiles()
        .into_iter()
        .find(|p| p.name == name.trim().to_ascii_lowercase())
        .ok_or_else(|| {
            EncodingError::Validation(format!(
                "unknown delivery profile '{name}' (known: {})",
                delivery_profiles()
                    .iter()
                    .map(|p| p.name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })
}

// ---- ranges (RM-1702/1703) ----

/// Inclusive frame range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameRange {
    pub start: u64,
    pub end_inclusive: u64,
}

impl FrameRange {
    pub fn count(&self) -> u64 {
        self.end_inclusive - self.start + 1
    }
    pub fn validate(&self, duration_frames: u64) -> Result<(), EncodingError> {
        if self.end_inclusive < self.start {
            return Err(EncodingError::Validation(format!(
                "frame range {}-{} is empty (end before start)",
                self.start, self.end_inclusive
            )));
        }
        if duration_frames == 0 || self.end_inclusive >= duration_frames {
            return Err(EncodingError::Validation(format!(
                "frame range {}-{} exceeds project duration {duration_frames} frames",
                self.start, self.end_inclusive
            )));
        }
        Ok(())
    }
}

/// One scene's placement on the global timeline, for shot/scene
/// range resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSpan {
    pub id: String,
    pub name: String,
    pub start_frame: u64,
    pub duration_frames: u64,
}

/// Resolve an export-range spec: `0-89`, `frames:0-89`,
/// `scene:1` (index), `scene:<id-or-name>`, `shot:<id-or-name>`
/// (shots are scenes in this model; stated in docs), or `all`.
pub fn resolve_range(
    spec: &str,
    duration_frames: u64,
    scenes: &[SceneSpan],
) -> Result<FrameRange, EncodingError> {
    let spec = spec.trim();
    if spec.eq_ignore_ascii_case("all") || spec.is_empty() {
        if duration_frames == 0 {
            return Err(EncodingError::Validation("project has zero frames".into()));
        }
        return Ok(FrameRange {
            start: 0,
            end_inclusive: duration_frames - 1,
        });
    }
    if let Some(rest) = spec
        .strip_prefix("scene:")
        .or_else(|| spec.strip_prefix("shot:"))
    {
        let scene = rest
            .parse::<usize>()
            .ok()
            .and_then(|index| scenes.get(index))
            .or_else(|| {
                scenes
                    .iter()
                    .find(|s| s.id == rest || s.name.eq_ignore_ascii_case(rest))
            })
            .ok_or_else(|| {
                EncodingError::Validation(format!(
                    "unknown scene/shot '{rest}' (known: {})",
                    scenes
                        .iter()
                        .enumerate()
                        .map(|(i, s)| format!("{i}:{}", s.id))
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            })?;
        if scene.duration_frames == 0 {
            return Err(EncodingError::Validation(format!(
                "scene '{}' has zero frames",
                scene.id
            )));
        }
        let range = FrameRange {
            start: scene.start_frame,
            end_inclusive: scene.start_frame + scene.duration_frames - 1,
        };
        range.validate(duration_frames)?;
        return Ok(range);
    }
    let text = spec.strip_prefix("frames:").unwrap_or(spec);
    let range =
        match text.split_once('-') {
            Some((start, end)) => FrameRange {
                start: start.trim().parse().map_err(|_| {
                    EncodingError::Validation(format!("invalid frame range '{spec}'"))
                })?,
                end_inclusive: end.trim().parse().map_err(|_| {
                    EncodingError::Validation(format!("invalid frame range '{spec}'"))
                })?,
            },
            None => {
                let frame: u64 = text.trim().parse().map_err(|_| {
                    EncodingError::Validation(format!("invalid frame range '{spec}'"))
                })?;
                FrameRange {
                    start: frame,
                    end_inclusive: frame,
                }
            }
        };
    range.validate(duration_frames)?;
    Ok(range)
}

/// Validate a per-output camera selection against the cameras a
/// project actually has ("main" plus named camera nodes).
pub fn validate_camera_selection(
    requested: Option<&str>,
    available: &[String],
) -> Result<String, EncodingError> {
    match requested {
        None => Ok("main".to_string()),
        Some(name) if name == "main" || available.iter().any(|c| c == name) => Ok(name.to_string()),
        Some(name) => Err(EncodingError::Validation(format!(
            "unknown camera '{name}' for this output (available: main{})",
            if available.is_empty() {
                String::new()
            } else {
                format!(", {}", available.join(", "))
            }
        ))),
    }
}

// ---- color / HDR (RM-1708/1709/1748) ----

/// Output color description. Validated as a combination; the
/// values are written as stream metadata (and encoder params
/// where the encoder needs them).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorSpec {
    pub primaries: String,
    pub transfer: String,
    pub space: String,
    pub range: String,
    pub bit_depth: u32,
}

impl Default for ColorSpec {
    fn default() -> ColorSpec {
        ColorSpec::sdr_bt709()
    }
}

impl ColorSpec {
    pub fn sdr_bt709() -> ColorSpec {
        ColorSpec {
            primaries: "bt709".into(),
            transfer: "bt709".into(),
            space: "bt709".into(),
            range: "tv".into(),
            bit_depth: 8,
        }
    }
    pub fn srgb() -> ColorSpec {
        ColorSpec {
            primaries: "bt709".into(),
            transfer: "iec61966-2-1".into(),
            space: "bt709".into(),
            range: "pc".into(),
            bit_depth: 8,
        }
    }
    /// HDR10-style metadata preset (BT.2020 + PQ, 10-bit).
    pub fn hdr10() -> ColorSpec {
        ColorSpec {
            primaries: "bt2020".into(),
            transfer: "smpte2084".into(),
            space: "bt2020nc".into(),
            range: "tv".into(),
            bit_depth: 10,
        }
    }
    pub fn hlg() -> ColorSpec {
        ColorSpec {
            primaries: "bt2020".into(),
            transfer: "arib-std-b67".into(),
            space: "bt2020nc".into(),
            range: "tv".into(),
            bit_depth: 10,
        }
    }
    pub fn parse(name: &str) -> Result<ColorSpec, EncodingError> {
        match name.trim().to_ascii_lowercase().as_str() {
            "bt709" | "sdr" => Ok(ColorSpec::sdr_bt709()),
            "srgb" => Ok(ColorSpec::srgb()),
            "hdr10" | "pq" => Ok(ColorSpec::hdr10()),
            "hlg" => Ok(ColorSpec::hlg()),
            other => Err(EncodingError::Validation(format!(
                "unknown color preset '{other}' (expected bt709|srgb|hdr10|hlg)"
            ))),
        }
    }
    pub fn is_hdr(&self) -> bool {
        self.transfer == "smpte2084" || self.transfer == "arib-std-b67"
    }
    pub fn validate(&self) -> Result<(), EncodingError> {
        const PRIMARIES: &[&str] = &["bt709", "bt2020", "smpte431", "smpte432"];
        const TRANSFERS: &[&str] = &[
            "bt709",
            "iec61966-2-1",
            "smpte2084",
            "arib-std-b67",
            "linear",
            "gamma22",
        ];
        const SPACES: &[&str] = &["bt709", "bt2020nc", "bt2020c", "rgb"];
        if !PRIMARIES.contains(&self.primaries.as_str()) {
            return Err(EncodingError::Validation(format!(
                "unsupported color primaries '{}' (supported: {})",
                self.primaries,
                PRIMARIES.join(", ")
            )));
        }
        if !TRANSFERS.contains(&self.transfer.as_str()) {
            return Err(EncodingError::Validation(format!(
                "unsupported transfer function '{}' (supported: {})",
                self.transfer,
                TRANSFERS.join(", ")
            )));
        }
        if !SPACES.contains(&self.space.as_str()) {
            return Err(EncodingError::Validation(format!(
                "unsupported color space '{}' (supported: {})",
                self.space,
                SPACES.join(", ")
            )));
        }
        if self.range != "tv" && self.range != "pc" {
            return Err(EncodingError::Validation(format!(
                "color range must be tv or pc, got '{}'",
                self.range
            )));
        }
        if ![8, 10, 12].contains(&self.bit_depth) {
            return Err(EncodingError::Validation(format!(
                "bit depth must be 8, 10 or 12, got {}",
                self.bit_depth
            )));
        }
        if self.is_hdr() && self.bit_depth < 10 {
            return Err(EncodingError::Validation(
                "HDR (PQ/HLG) requires at least 10-bit output; 8-bit HDR bands visibly and players reject it".into(),
            ));
        }
        if self.is_hdr() && self.primaries != "bt2020" {
            return Err(EncodingError::Validation(
                "HDR (PQ/HLG) requires BT.2020 primaries in this pipeline".into(),
            ));
        }
        Ok(())
    }
    /// Pixel format implied by bit depth + alpha for a codec.
    pub fn pix_fmt(&self, codec: Codec, alpha: bool) -> Result<&'static str, EncodingError> {
        Ok(match (codec, alpha, self.bit_depth) {
            (Codec::ProRes, true, _) => "yuva444p10le",
            (Codec::ProRes, false, _) => "yuv422p10le",
            (Codec::Vp9, true, 8) => "yuva420p",
            (Codec::Vp9, false, 8) => "yuv420p",
            (Codec::Vp9, false, 10) => "yuv420p10le",
            (Codec::Vp9, false, 12) => "yuv420p12le",
            (Codec::H264, false, 8) => "yuv420p",
            (Codec::H264, false, 10) => "yuv420p10le",
            (Codec::Hevc, false, 8) => "yuv420p",
            (Codec::Hevc, false, 10) => "yuv420p10le",
            (Codec::Hevc, false, 12) => "yuv420p12le",
            (Codec::Av1, false, 8) => "yuv420p",
            (Codec::Av1, false, 10) => "yuv420p10le",
            (Codec::Av1, false, 12) => "yuv420p12le",
            _ => {
                return Err(EncodingError::Validation(format!(
                    "no pixel format for {} at {}-bit{}",
                    codec,
                    self.bit_depth,
                    if alpha { " with alpha" } else { "" }
                )))
            }
        })
    }
}

/// Plain-language reasons a combination cannot be produced
/// (RM-1748). Empty = supported.
pub fn explain_unsupported(
    codec: Codec,
    container: &str,
    color: &ColorSpec,
    alpha: bool,
) -> Vec<String> {
    let mut reasons = Vec::new();
    let container = container
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    let supported_containers: &[&str] = match codec {
        Codec::H264 => &["mp4", "mov", "mkv"],
        Codec::Hevc => &["mp4", "mov", "mkv"],
        Codec::Av1 => &["mp4", "mkv", "webm"],
        Codec::Vp9 => &["webm", "mkv", "mp4"],
        Codec::ProRes => &["mov", "mkv"],
    };
    if !supported_containers.contains(&container.as_str()) {
        reasons.push(format!(
            "{} cannot be stored in a .{} container here (supported: {}); pick another container or codec",
            codec,
            container,
            supported_containers.join(", ")
        ));
    }
    if alpha && !matches!(codec, Codec::ProRes | Codec::Vp9) {
        reasons.push(format!(
            "{} has no alpha channel in this pipeline; use ProRes 4444 (MOV) or VP9 (WebM) for transparent video",
            codec
        ));
    }
    if alpha && codec == Codec::Vp9 && container != "webm" {
        reasons.push(
            "VP9 alpha is only written to WebM here (yuva420p); use .webm or ProRes 4444 MOV"
                .into(),
        );
    }
    if color.is_hdr() && !matches!(codec, Codec::Hevc | Codec::Av1) {
        reasons.push(format!(
            "HDR (PQ/HLG) metadata needs HEVC or AV1 here; {} would be tagged HDR but players would ignore or misrender it",
            codec
        ));
    }
    if color.bit_depth > 8 && codec == Codec::H264 && color.bit_depth > 10 {
        reasons.push("H.264 here supports at most 10-bit (High 10 profile)".into());
    }
    if let Err(error) = color.validate() {
        reasons.push(error.to_string());
    }
    if let Err(error) = color.pix_fmt(codec, alpha) {
        reasons.push(error.to_string());
    }
    reasons
}

// ---- generalized encode (RM-1705..1710/1714/1726/1727/1730..1733) ----

/// One soft-subtitle track to mux (RM-1714).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub path: PathBuf,
    pub language: String,
    pub title: String,
    pub default: bool,
    pub forced: bool,
}

impl SubtitleTrack {
    pub fn new(path: PathBuf, language: &str) -> SubtitleTrack {
        SubtitleTrack {
            path,
            language: language.to_string(),
            title: String::new(),
            default: false,
            forced: false,
        }
    }
    fn validate(&self) -> Result<(), EncodingError> {
        if self.language.trim().is_empty() {
            return Err(EncodingError::Validation(
                "subtitle track language must not be empty (use a BCP-47 tag like bn or en)".into(),
            ));
        }
        if !self.path.exists() {
            return Err(EncodingError::Validation(format!(
                "subtitle track file {} does not exist",
                self.path.display()
            )));
        }
        Ok(())
    }
}

/// Everything for one finishing encode from a PNG frame sequence.
#[derive(Debug, Clone)]
pub struct FinishRequest {
    pub frames_dir: PathBuf,
    pub start_frame: u64,
    pub frame_count: u64,
    pub fps: u32,
    pub audio_wav: Option<PathBuf>,
    pub subtitle_tracks: Vec<SubtitleTrack>,
    pub output: PathBuf,
    pub codec: Codec,
    pub quality: Quality,
    /// Explicit CRF (overrides quality preset).
    pub crf: Option<u32>,
    /// Target video bitrate kbps (overrides CRF mode).
    pub bitrate_kbps: Option<u32>,
    /// Keyframe interval (GOP) in frames.
    pub keyframe_interval: Option<u32>,
    /// Explicit pixel format (validated against codec/alpha).
    pub pix_fmt: Option<String>,
    pub color: ColorSpec,
    pub alpha: bool,
    pub two_pass: bool,
    pub loudness: Option<LoudnessTarget>,
    pub chapters: Vec<Chapter>,
    /// Container metadata: title/artist/copyright/description...
    pub metadata: BTreeMap<String, String>,
    pub audio_bitrate_kbps: u32,
    pub audio_sample_rate: u32,
    pub audio_channels: u32,
    /// Scale video to this size during encode (proxy generation).
    pub scale: Option<(u32, u32)>,
    pub threads: usize,
}

impl Default for FinishRequest {
    fn default() -> FinishRequest {
        FinishRequest {
            frames_dir: PathBuf::new(),
            start_frame: 0,
            frame_count: 0,
            fps: 30,
            audio_wav: None,
            subtitle_tracks: Vec::new(),
            output: PathBuf::new(),
            codec: Codec::H264,
            quality: Quality::Standard,
            crf: None,
            bitrate_kbps: None,
            keyframe_interval: None,
            pix_fmt: None,
            color: ColorSpec::default(),
            alpha: false,
            two_pass: false,
            loudness: None,
            chapters: Vec::new(),
            metadata: BTreeMap::new(),
            audio_bitrate_kbps: 160,
            audio_sample_rate: 48_000,
            audio_channels: 2,
            scale: None,
            threads: 0,
        }
    }
}

impl FinishRequest {
    pub fn container(&self) -> String {
        self.output
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    }
    pub fn validate(&self) -> Result<(), EncodingError> {
        if self.frame_count == 0 {
            return Err(EncodingError::Validation(
                "frame_count must be at least 1".into(),
            ));
        }
        if self.fps == 0 || self.fps > 240 {
            return Err(EncodingError::Validation(format!(
                "fps {} out of range 1..=240",
                self.fps
            )));
        }
        if self.output.as_os_str().is_empty() || self.container().is_empty() {
            return Err(EncodingError::Validation(
                "output must have a container extension (.mp4/.mov/.webm/.mkv)".into(),
            ));
        }
        let reasons = explain_unsupported(self.codec, &self.container(), &self.color, self.alpha);
        if !reasons.is_empty() {
            return Err(EncodingError::Validation(reasons.join("; ")));
        }
        if let Some(crf) = self.crf {
            let max = match self.codec {
                Codec::Av1 | Codec::Vp9 => 63,
                Codec::ProRes => 0,
                _ => 51,
            };
            if crf > max {
                return Err(EncodingError::Validation(format!(
                    "CRF {crf} out of range for {} (0..={max})",
                    self.codec
                )));
            }
        }
        if let Some(bitrate) = self.bitrate_kbps {
            if !(50..=200_000).contains(&bitrate) {
                return Err(EncodingError::Validation(format!(
                    "bitrate {bitrate} kbps out of range 50..=200000"
                )));
            }
        }
        if let Some(gop) = self.keyframe_interval {
            if gop == 0 || gop > 3600 {
                return Err(EncodingError::Validation(format!(
                    "keyframe interval {gop} out of range 1..=3600 frames"
                )));
            }
        }
        if self.two_pass && !matches!(self.codec, Codec::H264 | Codec::Vp9) {
            return Err(EncodingError::Validation(format!(
                "two-pass encoding is supported for h264/vp9 here, not {} (the libx265 wrapper path is not proven in this pipeline)",
                self.codec
            )));
        }
        if ![44_100, 48_000, 96_000].contains(&self.audio_sample_rate) {
            return Err(EncodingError::Validation(format!(
                "audio sample rate {} unsupported (44100|48000|96000)",
                self.audio_sample_rate
            )));
        }
        if ![1, 2].contains(&self.audio_channels) {
            return Err(EncodingError::Validation(
                "audio channels must be 1 (mono) or 2 (stereo)".into(),
            ));
        }
        if let Some((w, h)) = self.scale {
            if w == 0 || h == 0 || w % 2 != 0 || h % 2 != 0 {
                return Err(EncodingError::Validation(format!(
                    "scale {w}x{h} must be positive and even (chroma subsampling)"
                )));
            }
        }
        validate_chapters(&self.chapters)?;
        for track in &self.subtitle_tracks {
            track.validate()?;
        }
        let defaults = self.subtitle_tracks.iter().filter(|t| t.default).count();
        if defaults > 1 {
            return Err(EncodingError::Validation(
                "at most one subtitle track may be marked default".into(),
            ));
        }
        Ok(())
    }
    fn pix_fmt(&self) -> Result<String, EncodingError> {
        match &self.pix_fmt {
            Some(fmt) => {
                let expected = self.color.pix_fmt(self.codec, self.alpha)?;
                let alpha_fmt =
                    fmt.starts_with("yuva") || fmt.starts_with("rgba") || fmt.starts_with("bgra");
                if self.alpha && !alpha_fmt {
                    return Err(EncodingError::Validation(format!(
                        "pixel format {fmt} has no alpha channel but alpha output was requested (use {expected})"
                    )));
                }
                Ok(fmt.clone())
            }
            None => Ok(self.color.pix_fmt(self.codec, self.alpha)?.to_string()),
        }
    }
}

/// Stage timing for one encode (RM-1732/1733).
#[derive(Debug, Clone, Serialize)]
pub struct StageMetric {
    pub stage: String,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FinishReport {
    pub probe: ProbeReport,
    pub stages: Vec<StageMetric>,
    pub encoder: String,
    pub pix_fmt: String,
    pub two_pass: bool,
    pub partial: bool,
}

/// Build ffmpeg args for one pass. Pure; unit-tested.
/// `pass` is None (single), Some(1) or Some(2) for two-pass.
#[allow(clippy::too_many_arguments)]
/// MP4/MOV language metadata is ISO 639-2; map common 639-1
/// codes, pass through anything else unchanged.
fn iso639_2(code: &str) -> &str {
    match code {
        "bn" => "ben",
        "en" => "eng",
        "hi" => "hin",
        "ur" => "urd",
        "ar" => "ara",
        "es" => "spa",
        "fr" => "fra",
        "de" => "deu",
        "pt" => "por",
        "ja" => "jpn",
        "ko" => "kor",
        "zh" => "zho",
        _ => code,
    }
}

pub fn build_finish_args(
    request: &FinishRequest,
    encoder: &str,
    loudnorm: Option<&LoudnormMeasured>,
    chapters_metadata: Option<&Path>,
    output_override: Option<&Path>,
    pass: Option<u8>,
    passlog_prefix: Option<&Path>,
) -> Result<Vec<String>, EncodingError> {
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
    let mut subtitle_inputs = Vec::new();
    for track in &request.subtitle_tracks {
        args.push("-i".into());
        args.push(track.path.display().to_string());
        subtitle_inputs.push(next_input);
        next_input += 1;
    }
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

    args.extend(["-map".into(), "0:v:0".into()]);
    // Two-pass analysis pass maps video only.
    let audio_input = if pass == Some(1) { None } else { audio_input };
    if let Some(index) = audio_input {
        args.extend(["-map".into(), format!("{index}:a:0")]);
    }
    if pass != Some(1) {
        for index in &subtitle_inputs {
            args.extend(["-map".into(), format!("{index}:s:0")]);
        }
    }
    if let Some(index) = chapters_input {
        args.extend(["-map_metadata".into(), index.to_string()]);
        args.extend(["-map_chapters".into(), index.to_string()]);
    }
    args.extend(["-frames:v".into(), request.frame_count.to_string()]);

    if let Some((w, h)) = request.scale {
        args.extend(["-vf".into(), format!("scale={w}:{h}:flags=lanczos")]);
    }

    // Two-pass encoding is bitrate-based; without an explicit
    // bitrate it uses a measurable per-quality target instead of
    // CRF (x264/vpx two-pass + CRF is not a real mode).
    let effective_bitrate = request.bitrate_kbps.or(if request.two_pass {
        Some(match request.quality {
            Quality::Draft => 2_500,
            Quality::Standard => 6_000,
            Quality::High => 12_000,
        })
    } else {
        None
    });
    // Video encoder block.
    args.extend(["-c:v".into(), encoder.to_string()]);
    args.extend(["-pix_fmt".into(), request.pix_fmt()?]);
    match request.codec {
        Codec::ProRes => {
            args.extend([
                "-profile:v".into(),
                if request.alpha {
                    "4".into()
                } else {
                    "3".into()
                },
            ]);
            if request.alpha {
                args.extend(["-bits_per_mb".into(), "8000".into()]);
            }
        }
        Codec::Vp9 => {
            if let Some(bitrate) = effective_bitrate {
                args.extend(["-b:v".into(), format!("{bitrate}k")]);
            } else {
                args.extend([
                    "-b:v".into(),
                    "0".into(),
                    "-crf".into(),
                    request
                        .crf
                        .unwrap_or_else(|| request.quality.crf_for(request.codec))
                        .to_string(),
                ]);
            }
            args.extend([
                "-deadline".into(),
                "good".into(),
                "-cpu-used".into(),
                request.quality.preset_for(request.codec).into(),
                "-row-mt".into(),
                "1".into(),
            ]);
            if request.alpha {
                args.extend(["-auto-alt-ref".into(), "0".into()]);
            }
        }
        _ => {
            if let Some(bitrate) = effective_bitrate {
                args.extend(["-b:v".into(), format!("{bitrate}k")]);
                args.extend(["-maxrate".into(), format!("{}k", bitrate * 3 / 2)]);
                args.extend(["-bufsize".into(), format!("{}k", bitrate * 2)]);
            } else {
                args.extend([
                    "-crf".into(),
                    request
                        .crf
                        .unwrap_or_else(|| request.quality.crf_for(request.codec))
                        .to_string(),
                ]);
            }
            match encoder {
                "libaom-av1" => {
                    if request.bitrate_kbps.is_none() {
                        args.extend(["-b:v".into(), "0".into()]);
                    }
                    args.extend([
                        "-cpu-used".into(),
                        request.quality.aom_cpu_used().to_string(),
                    ]);
                }
                _ => {
                    args.extend([
                        "-preset".into(),
                        request.quality.preset_for(request.codec).into(),
                    ]);
                }
            }
            if request.codec == Codec::Hevc && request.container() == "mp4" {
                args.extend(["-tag:v".into(), "hvc1".into()]);
            }
        }
    }
    if let Some(gop) = request.keyframe_interval {
        args.extend(["-g".into(), gop.to_string()]);
        args.extend(["-keyint_min".into(), gop.to_string()]);
    }
    // Color metadata (stream tags players read).
    args.extend([
        "-color_primaries".into(),
        request.color.primaries.clone(),
        "-color_trc".into(),
        request.color.transfer.clone(),
        "-colorspace".into(),
        request.color.space.clone(),
        "-color_range".into(),
        request.color.range.clone(),
    ]);
    if request.color.is_hdr() && encoder == "libx265" {
        // HDR10 mastering display (BT.2020 primaries, D65,
        // 1000/0.0001 nits) + content light level.
        args.extend([
            "-x265-params".into(),
            "hdr10=1:repeat-headers=1:master-display=G(13250,34500)B(7500,3000)R(34000,16000)WP(15635,16450)L(10000000,1):max-cll=1000,400".into(),
        ]);
    }
    args.extend(["-r".into(), request.fps.to_string()]);

    if pass == Some(1) {
        // Analysis pass: no audio/subtitles/metadata.
        if let Some(prefix) = passlog_prefix {
            args.extend(["-passlogfile".into(), prefix.display().to_string()]);
        }
        args.extend(["-pass".into(), "1".into(), "-an".into(), "-sn".into()]);
        args.extend(["-f".into(), "null".into(), "-".into()]);
        return Ok(args);
    }
    if pass == Some(2) {
        if let Some(prefix) = passlog_prefix {
            args.extend(["-passlogfile".into(), prefix.display().to_string()]);
        }
        args.extend(["-pass".into(), "2".into()]);
    }

    if audio_input.is_some() {
        if let (Some(measured), Some(target)) = (loudnorm, &request.loudness) {
            args.extend(["-af".into(), loudnorm_filter_target(measured, target)]);
        }
        let (audio_codec, ext) = if request.container() == "webm" {
            ("libopus", "webm")
        } else {
            ("aac", "")
        };
        let _ = ext;
        args.extend([
            "-c:a".into(),
            audio_codec.into(),
            "-b:a".into(),
            format!("{}k", request.audio_bitrate_kbps),
            "-ar".into(),
            request.audio_sample_rate.to_string(),
            "-ac".into(),
            request.audio_channels.to_string(),
        ]);
    }
    // Soft subtitles: mov_text in MP4/MOV, webvtt in WebM, srt in MKV.
    let subtitle_codec = match request.container().as_str() {
        "webm" => "webvtt",
        "mkv" => "srt",
        _ => "mov_text",
    };
    for (index, track) in request.subtitle_tracks.iter().enumerate() {
        args.extend([
            format!("-c:s:{index}"),
            subtitle_codec.into(),
            format!("-metadata:s:s:{index}"),
            format!("language={}", iso639_2(&track.language)),
        ]);
        if !track.title.is_empty() {
            args.extend([
                format!("-metadata:s:s:{index}"),
                format!("title={}", track.title),
            ]);
        }
        let mut disposition = Vec::new();
        if track.default {
            disposition.push("default");
        }
        if track.forced {
            disposition.push("forced");
        }
        if !disposition.is_empty() {
            args.extend([format!("-disposition:s:{index}"), disposition.join("+")]);
        }
    }
    for (key, value) in &request.metadata {
        args.extend(["-metadata".into(), format!("{key}={value}")]);
    }
    if request.threads > 0 {
        args.extend(["-threads".into(), request.threads.to_string()]);
    }
    if request.container() == "mp4" {
        args.extend(["-movflags".into(), "+faststart".into()]);
    }
    let output = output_override.unwrap_or(&request.output);
    args.push(output.display().to_string());
    Ok(args)
}

fn temp_sibling(output: &Path, tag: &str) -> PathBuf {
    let stem = output
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let ext = output
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    output.with_file_name(format!(".{stem}.{}.{tag}.{ext}", std::process::id()))
}

/// Encode a finishing request atomically: encode to a temp
/// sibling, probe it, then rename over the destination. A crash
/// or encoder failure never leaves a truncated file at the
/// destination (RM-1730); the temp file is removed on failure.
pub fn encode_finish(request: &FinishRequest) -> Result<FinishReport, EncodingError> {
    request.validate()?;
    let mut stages = Vec::new();
    let started = Instant::now();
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
            std::fs::create_dir_all(parent).map_err(|source| EncodingError::Io {
                action: "create output directory".into(),
                path: parent.display().to_string(),
                source,
            })?;
        }
    }
    crate::ffmpeg_version()?;
    let encoder = resolve_encoder(request.codec)?;
    stages.push(StageMetric {
        stage: "preflight".into(),
        elapsed_ms: started.elapsed().as_millis() as u64,
    });

    // Loudness measurement pass.
    let mut measured = None;
    let mut loudness = None;
    let mut loudness_note = None;
    if let Some(target) = &request.loudness {
        let stage_start = Instant::now();
        match &request.audio_wav {
            Some(wav) => {
                let m = measure_loudnorm_target(wav, target)?;
                loudness = Some(LoudnessReport {
                    input_i: m.input_i,
                    input_tp: m.input_tp,
                    input_lra: m.input_lra,
                    target_i: target.integrated_lufs,
                    target_tp: target.true_peak_dbtp,
                    target_lra: target.loudness_range_lu,
                });
                measured = Some(m);
            }
            None => {
                loudness_note = Some(
                    "loudness target requested but the encode has no audio track; skipped".into(),
                );
            }
        }
        stages.push(StageMetric {
            stage: "loudness-measure".into(),
            elapsed_ms: stage_start.elapsed().as_millis() as u64,
        });
    }

    let duration_seconds = request.frame_count as f64 / request.fps as f64;
    let chapters_path = if request.chapters.is_empty() {
        None
    } else {
        let text = crate::chapters_ffmetadata(&request.chapters, duration_seconds)?;
        let path = temp_sibling(&request.output, "chapters.ffmetadata");
        std::fs::write(&path, text).map_err(|source| EncodingError::Io {
            action: "write chapters metadata to".into(),
            path: path.display().to_string(),
            source,
        })?;
        Some(path)
    };

    let temp_output = temp_sibling(&request.output, "partial");
    let passlog = temp_sibling(&request.output, "passlog");
    let encode_stage = Instant::now();
    let result = (|| -> Result<(), EncodingError> {
        if request.two_pass {
            let args =
                build_finish_args(request, encoder, None, None, None, Some(1), Some(&passlog))?;
            run_tool("ffmpeg", &args)?;
            let args = build_finish_args(
                request,
                encoder,
                measured.as_ref(),
                chapters_path.as_deref(),
                Some(&temp_output),
                Some(2),
                Some(&passlog),
            )?;
            run_tool("ffmpeg", &args)?;
        } else {
            let args = build_finish_args(
                request,
                encoder,
                measured.as_ref(),
                chapters_path.as_deref(),
                Some(&temp_output),
                None,
                None,
            )?;
            run_tool("ffmpeg", &args)?;
        }
        Ok(())
    })();
    stages.push(StageMetric {
        stage: if request.two_pass {
            "encode-two-pass".into()
        } else {
            "encode".into()
        },
        elapsed_ms: encode_stage.elapsed().as_millis() as u64,
    });
    if let Some(path) = &chapters_path {
        let _ = std::fs::remove_file(path);
    }
    for suffix in ["-0.log", "-0.log.mbtree"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", passlog.display()));
    }
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temp_output);
        return Err(error);
    }

    let verify_stage = Instant::now();
    let mut report = probe(&temp_output)?;
    report.path = request.output.display().to_string();
    report.loudness = loudness;
    report.loudness_note = loudness_note;
    stages.push(StageMetric {
        stage: "probe".into(),
        elapsed_ms: verify_stage.elapsed().as_millis() as u64,
    });

    std::fs::rename(&temp_output, &request.output).map_err(|source| EncodingError::Io {
        action: "move finished encode to".into(),
        path: request.output.display().to_string(),
        source,
    })?;

    Ok(FinishReport {
        probe: report,
        stages,
        encoder: encoder.to_string(),
        pix_fmt: request.pix_fmt()?,
        two_pass: request.two_pass,
        partial: false,
    })
}

// ---- output verification (RM-1722) ----

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutputExpectations {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<u32>,
    pub duration_seconds: Option<f64>,
    pub video_codec: Option<String>,
    pub expect_audio: bool,
    pub expect_subtitle_tracks: Option<usize>,
    pub expect_chapters: Option<usize>,
    pub alpha: bool,
    pub loudness_target_lufs: Option<f64>,
    pub loudness_tolerance_lu: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct VerificationReport {
    pub path: String,
    pub ok: bool,
    pub failures: Vec<String>,
    pub warnings: Vec<String>,
    pub decode_ok: bool,
    pub probe: ProbeReport,
    /// Loudness read back from the finished file (integrated).
    pub measured_loudness_lufs: Option<f64>,
    pub measured_true_peak_dbtp: Option<f64>,
}

/// Fully decode a media file to null; any decoder error fails.
pub fn decode_check(path: &Path) -> Result<(), EncodingError> {
    run_tool(
        "ffmpeg",
        &[
            "-v".into(),
            "error".into(),
            "-i".into(),
            path.display().to_string(),
            "-f".into(),
            "null".into(),
            "-".into(),
        ],
    )?;
    Ok(())
}

/// Verify a finished output: probe expectations + full decode +
/// loudness readback (RM-1722). Never declares completion on
/// container metadata alone.
pub fn verify_output(
    path: &Path,
    expectations: &OutputExpectations,
) -> Result<VerificationReport, EncodingError> {
    let report = probe(path)?;
    let mut failures = Vec::new();
    let mut warnings = Vec::new();
    match report.video() {
        Some(video) => {
            if let Some(codec) = &expectations.video_codec {
                if &video.codec_name != codec {
                    failures.push(format!(
                        "video codec is {}, expected {codec}",
                        video.codec_name
                    ));
                }
            }
            if let (Some(w), Some(h)) = (expectations.width, expectations.height) {
                if video.width != Some(w) || video.height != Some(h) {
                    failures.push(format!(
                        "video is {:?}x{:?}, expected {w}x{h}",
                        video.width, video.height
                    ));
                }
            }
            if let (Some(fps), Some(actual)) = (expectations.fps, video.fps) {
                if (actual - fps as f64).abs() > 0.6 {
                    failures.push(format!("video fps is {actual:.2}, expected {fps}"));
                }
            }
            if expectations.alpha {
                let pix = video.pix_fmt.clone().unwrap_or_default();
                // WebM VP9 alpha is a side channel: ffprobe
                // reports yuv420p plus an alpha_mode=1 tag.
                let webm_alpha = video
                    .tags
                    .get("alpha_mode")
                    .map(|value| value == "1")
                    .unwrap_or(false);
                if !(pix.starts_with("yuva")
                    || pix.starts_with("rgba")
                    || pix.starts_with("bgra")
                    || webm_alpha)
                {
                    failures.push(format!(
                        "alpha output expected but pixel format is '{pix}' (no alpha channel)"
                    ));
                }
            }
        }
        None => failures.push("no video stream".into()),
    }
    let has_audio = report.streams.iter().any(|s| s.codec_type == "audio");
    if expectations.expect_audio && !has_audio {
        failures.push("expected an audio stream, none found".into());
    }
    if let Some(expected) = expectations.expect_subtitle_tracks {
        let actual = report
            .streams
            .iter()
            .filter(|s| s.codec_type == "subtitle")
            .count();
        if actual != expected {
            failures.push(format!(
                "subtitle tracks: {actual} found, expected {expected}"
            ));
        }
    }
    if let Some(expected) = expectations.expect_chapters {
        if report.chapters.len() != expected {
            failures.push(format!(
                "chapters: {} found, expected {expected}",
                report.chapters.len()
            ));
        }
    }
    if let Some(duration) = expectations.duration_seconds {
        let fps = expectations.fps.unwrap_or(30).max(1) as f64;
        let tolerance = 1.5 / fps + 0.05;
        if (report.duration_seconds - duration).abs() > tolerance {
            failures.push(format!(
                "duration is {:.3}s, expected {:.3}s",
                report.duration_seconds, duration
            ));
        }
    }
    let decode_ok = match decode_check(path) {
        Ok(()) => true,
        Err(error) => {
            failures.push(format!("full decode failed: {error}"));
            false
        }
    };
    let mut measured_loudness = None;
    let mut measured_peak = None;
    if has_audio {
        match measure_loudnorm_target(path, &LoudnessTarget::youtube()) {
            Ok(measured) => {
                measured_loudness = Some(measured.input_i);
                measured_peak = Some(measured.input_tp);
                if let Some(target) = expectations.loudness_target_lufs {
                    let tolerance = if expectations.loudness_tolerance_lu > 0.0 {
                        expectations.loudness_tolerance_lu
                    } else {
                        1.0
                    };
                    if (measured.input_i - target).abs() > tolerance {
                        failures.push(format!(
                            "loudness readback {:.2} LUFS, target {target} ± {tolerance}",
                            measured.input_i
                        ));
                    }
                }
            }
            Err(error) => warnings.push(format!("loudness readback unavailable: {error}")),
        }
    }
    Ok(VerificationReport {
        path: path.display().to_string(),
        ok: failures.is_empty(),
        failures,
        warnings,
        decode_ok,
        probe: report,
        measured_loudness_lufs: measured_loudness,
        measured_true_peak_dbtp: measured_peak,
    })
}

// ---- proof manifest / report / package (RM-1715/1717/1728/1729/1747/1749) ----

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn sha256_file(path: &Path) -> Result<String, EncodingError> {
    let bytes = std::fs::read(path).map_err(|source| EncodingError::Io {
        action: "read for hashing".into(),
        path: path.display().to_string(),
        source,
    })?;
    Ok(sha256_hex(&bytes))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryApproval {
    pub approver: String,
    pub verdict: String,
    pub note: String,
}

/// Proof manifest for a delivery (RM-1715): project, scene,
/// asset, frame and output hashes plus settings and tool
/// versions. Deterministic: no wall-clock fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofManifest {
    pub manifest_version: u32,
    pub project_name: String,
    pub project_sha256: String,
    pub scenes: Vec<SceneSpan>,
    pub assets: Vec<ManifestEntry>,
    pub frames: Vec<ManifestEntry>,
    pub outputs: Vec<ManifestEntry>,
    pub settings: serde_json::Value,
    pub tool_versions: BTreeMap<String, String>,
    pub verification: Vec<String>,
    pub approval: Option<DeliveryApproval>,
}

impl ProofManifest {
    pub fn new(project_name: &str, project_sha256: &str) -> ProofManifest {
        ProofManifest {
            manifest_version: 1,
            project_name: project_name.to_string(),
            project_sha256: project_sha256.to_string(),
            scenes: Vec::new(),
            assets: Vec::new(),
            frames: Vec::new(),
            outputs: Vec::new(),
            settings: serde_json::json!({}),
            tool_versions: BTreeMap::new(),
            verification: Vec::new(),
            approval: None,
        }
    }
    /// Verify every entry hash against files under `base`.
    /// Returns mismatches (empty = verified).
    pub fn verify(&self, base: &Path) -> Vec<String> {
        let mut failures = Vec::new();
        for entry in self.assets.iter().chain(&self.frames).chain(&self.outputs) {
            let path = base.join(&entry.path);
            match sha256_file(&path) {
                Ok(actual) if actual == entry.sha256 => {}
                Ok(actual) => failures.push(format!(
                    "{} hash mismatch: manifest {} actual {actual}",
                    entry.path, entry.sha256
                )),
                Err(error) => failures.push(format!("{} cannot verify: {error}", entry.path)),
            }
        }
        failures
    }
    pub fn to_json(&self) -> Result<String, EncodingError> {
        serde_json::to_string_pretty(self).map_err(|e| EncodingError::Validation(e.to_string()))
    }
    pub fn from_json(text: &str) -> Result<ProofManifest, EncodingError> {
        serde_json::from_str(text).map_err(|e| EncodingError::Validation(e.to_string()))
    }
    /// Human-readable render report (RM-1729).
    pub fn report_markdown(&self, warnings: &[String]) -> String {
        let mut out = format!("# Render report — {}\n\n", self.project_name);
        out.push_str(&format!("- Project SHA-256: `{}`\n", self.project_sha256));
        out.push_str(&format!("- Scenes: {}\n", self.scenes.len()));
        out.push_str(&format!("- Assets hashed: {}\n", self.assets.len()));
        out.push_str(&format!("- Frames hashed: {}\n", self.frames.len()));
        out.push_str("\n## Settings\n\n```json\n");
        out.push_str(&serde_json::to_string_pretty(&self.settings).unwrap_or_default());
        out.push_str("\n```\n\n## Outputs\n\n");
        for entry in &self.outputs {
            out.push_str(&format!(
                "- `{}` ({} bytes, sha256 `{}`)\n",
                entry.path, entry.bytes, entry.sha256
            ));
        }
        out.push_str("\n## Verification\n\n");
        if self.verification.is_empty() {
            out.push_str("- (none recorded)\n");
        }
        for line in &self.verification {
            out.push_str(&format!("- {line}\n"));
        }
        if !warnings.is_empty() {
            out.push_str("\n## Warnings\n\n");
            for warning in warnings {
                out.push_str(&format!("- {warning}\n"));
            }
        }
        if let Some(approval) = &self.approval {
            out.push_str(&format!(
                "\n## Delivery approval\n\n- {}: {} — {}\n",
                approval.approver, approval.verdict, approval.note
            ));
        }
        out
    }
}

pub fn manifest_entry(base: &Path, path: &Path) -> Result<ManifestEntry, EncodingError> {
    let relative = path
        .strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string();
    Ok(ManifestEntry {
        path: relative,
        sha256: sha256_file(path)?,
        bytes: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
    })
}

/// Deterministic ustar archive (sorted names, zero mtime/uid/gid)
/// for review/publishing packages (RM-1717/1747).
pub fn write_tar(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, EncodingError> {
    let mut sorted: Vec<&(String, Vec<u8>)> = entries.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::new();
    for (name, bytes) in sorted {
        if name.len() > 100 {
            return Err(EncodingError::Validation(format!(
                "package entry name too long for ustar (>100 chars): {name}"
            )));
        }
        if name.contains("..") || name.starts_with('/') {
            return Err(EncodingError::Validation(format!(
                "unsafe package entry name: {name}"
            )));
        }
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        let put_octal = |header: &mut [u8; 512], offset: usize, len: usize, value: u64| {
            let text = format!("{:0width$o}\0", value, width = len - 1);
            header[offset..offset + len].copy_from_slice(text.as_bytes());
        };
        put_octal(&mut header, 100, 8, 0o644);
        put_octal(&mut header, 108, 8, 0);
        put_octal(&mut header, 116, 8, 0);
        put_octal(&mut header, 124, 12, bytes.len() as u64);
        put_octal(&mut header, 136, 12, 0);
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        // Checksum: sum with checksum field as spaces.
        for byte in &mut header[148..156] {
            *byte = b' ';
        }
        let checksum: u32 = header.iter().map(|b| *b as u32).sum();
        let text = format!("{checksum:06o}\0 ");
        header[148..156].copy_from_slice(text.as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(bytes);
        let padding = (512 - bytes.len() % 512) % 512;
        out.extend(std::iter::repeat_n(0u8, padding));
    }
    out.extend(std::iter::repeat_n(0u8, 1024));
    Ok(out)
}

/// List (name, size) entries of a ustar archive; validates
/// checksums and rejects traversal names.
pub fn list_tar(archive: &[u8]) -> Result<Vec<(String, usize)>, EncodingError> {
    let mut entries = Vec::new();
    let mut offset = 0usize;
    while offset + 512 <= archive.len() {
        let header = &archive[offset..offset + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let name_end = header[..100].iter().position(|b| *b == 0).unwrap_or(100);
        let name = String::from_utf8_lossy(&header[..name_end]).into_owned();
        if name.contains("..") || name.starts_with('/') {
            return Err(EncodingError::Validation(format!(
                "unsafe package entry name: {name}"
            )));
        }
        let size_text = String::from_utf8_lossy(&header[124..136])
            .trim_matches(|c| c == '\0' || c == ' ')
            .to_string();
        let size = usize::from_str_radix(&size_text, 8)
            .map_err(|_| EncodingError::Validation(format!("bad tar size for {name}")))?;
        entries.push((name, size));
        offset += 512 + size.div_ceil(512) * 512;
    }
    Ok(entries)
}

// ---- batch export queue (RM-1718/1724/1731) ----

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchJob {
    pub preset: String,
    pub output: String,
    pub range: String,
    pub language: Option<String>,
    pub status: String, // pending | done | failed | partial | skipped-verified
    pub sha256: Option<String>,
    pub note: String,
}

/// Expand presets x languages into a batch plan.
pub fn batch_plan(
    presets: &[String],
    languages: &[String],
    range: &str,
    output_dir: &str,
    project_name: &str,
) -> Result<Vec<BatchJob>, EncodingError> {
    if presets.is_empty() {
        return Err(EncodingError::Validation(
            "batch needs at least one preset".into(),
        ));
    }
    let languages: Vec<Option<String>> = if languages.is_empty() {
        vec![None]
    } else {
        languages.iter().cloned().map(Some).collect()
    };
    let mut jobs = Vec::new();
    for preset_name in presets {
        let preset = delivery_profile(preset_name)?;
        for language in &languages {
            let suffix = language
                .as_ref()
                .map(|l| format!("-{l}"))
                .unwrap_or_default();
            jobs.push(BatchJob {
                preset: preset.name.to_string(),
                output: format!(
                    "{}/{project_name}-{}{suffix}.{}",
                    output_dir.trim_end_matches('/'),
                    preset.name,
                    preset.container
                ),
                range: range.to_string(),
                language: language.clone(),
                status: "pending".into(),
                sha256: None,
                note: String::new(),
            });
        }
    }
    Ok(jobs)
}

/// Resume check: a job is skippable only when its output exists
/// and its recorded hash still verifies (RM-1724).
pub fn batch_resume_state(jobs: &mut [BatchJob], base: &Path) {
    for job in jobs.iter_mut() {
        if job.status == "done" {
            if let Some(recorded) = &job.sha256 {
                let path = base.join(&job.output);
                if sha256_file(&path).ok().as_ref() == Some(recorded) {
                    job.status = "skipped-verified".into();
                    continue;
                }
            }
            job.status = "pending".into();
            job.note = "previous output missing or hash mismatch; re-exporting".into();
        }
    }
}

// ---- preflight (RM-1745) ----

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreflightInput {
    pub has_camera: bool,
    pub rig_issues: Vec<String>,
    pub material_issues: Vec<String>,
    pub font_issues: Vec<String>,
    pub missing_audio_assets: Vec<String>,
    pub caption_issues: Vec<String>,
    pub audio_issues: Vec<String>,
    pub output_issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreflightReport {
    pub pass: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn preflight(input: &PreflightInput) -> PreflightReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if !input.has_camera {
        errors.push("no camera: project has no camera and no camera nodes".into());
    }
    for (label, issues) in [
        ("rig", &input.rig_issues),
        ("material", &input.material_issues),
        ("font", &input.font_issues),
        ("caption", &input.caption_issues),
        ("audio", &input.audio_issues),
        ("output", &input.output_issues),
    ] {
        for issue in issues {
            errors.push(format!("{label}: {issue}"));
        }
    }
    for asset in &input.missing_audio_assets {
        errors.push(format!("audio: missing asset {asset}"));
    }
    if input.caption_issues.is_empty() && input.audio_issues.is_empty() {
        warnings.push("caption/audio QA clean at preflight time".into());
    }
    PreflightReport {
        pass: errors.is_empty(),
        errors,
        warnings,
    }
}

// ---- image sequences (RM-1704) ----

/// Stable sequence file name: `<prefix>_<frame:06>.<ext>`.
pub fn sequence_file_name(prefix: &str, frame: u64, extension: &str) -> String {
    format!("{prefix}_{frame:06}.{extension}")
}

/// Metadata sidecar for an image sequence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceSidecar {
    pub format: String,
    pub prefix: String,
    pub start_frame: u64,
    pub end_frame: u64,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub alpha: bool,
    pub color: ColorSpec,
    pub frames: Vec<ManifestEntry>,
}

fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32;
    let mantissa = bits & 0x7f_ffff;
    if exponent == 255 {
        return sign | 0x7c00 | if mantissa != 0 { 0x200 } else { 0 };
    }
    let half_exp = exponent - 112;
    if half_exp >= 31 {
        return sign | 0x7c00;
    }
    if half_exp <= 0 {
        if half_exp < -10 {
            return sign;
        }
        let mantissa = mantissa | 0x80_0000;
        let shift = (14 - half_exp) as u32;
        return sign | ((mantissa >> shift) as u16);
    }
    sign | ((half_exp as u16) << 10) | ((mantissa >> 13) as u16)
}

/// Write an uncompressed scanline OpenEXR (half-float RGBA,
/// ZIP-less subset: NO_COMPRESSION). Honest subset: single part,
/// display= data window, no tiles/deep data. FFmpeg and standard
/// EXR readers decode it; verified in CI via ffprobe.
pub fn write_exr_rgba(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), EncodingError> {
    if rgba.len() != (width as usize) * (height as usize) * 4 {
        return Err(EncodingError::Validation(format!(
            "EXR pixel buffer {} bytes does not match {width}x{height} RGBA",
            rgba.len()
        )));
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&[0x76, 0x2f, 0x31, 0x01]); // magic
    out.extend_from_slice(&2u32.to_le_bytes()); // version
    let attr = |out: &mut Vec<u8>, name: &str, kind: &str, value: &[u8]| {
        out.extend_from_slice(name.as_bytes());
        out.push(0);
        out.extend_from_slice(kind.as_bytes());
        out.push(0);
        out.extend_from_slice(&(value.len() as u32).to_le_bytes());
        out.extend_from_slice(value);
    };
    // channels: A,B,G,R half (alphabetical per spec)
    let mut channels = Vec::new();
    for name in ["A", "B", "G", "R"] {
        channels.extend_from_slice(name.as_bytes());
        channels.push(0);
        channels.extend_from_slice(&1u32.to_le_bytes()); // HALF
        channels.push(0); // pLinear
        channels.extend_from_slice(&[0, 0, 0]); // reserved
        channels.extend_from_slice(&1u32.to_le_bytes()); // xSampling
        channels.extend_from_slice(&1u32.to_le_bytes()); // ySampling
    }
    channels.push(0);
    attr(&mut out, "channels", "chlist", &channels);
    attr(&mut out, "compression", "compression", &[0]); // none
    let mut window = Vec::new();
    for value in [0u32, 0, width - 1, height - 1] {
        window.extend_from_slice(&value.to_le_bytes());
    }
    attr(&mut out, "dataWindow", "box2i", &window);
    attr(&mut out, "displayWindow", "box2i", &window);
    attr(&mut out, "lineOrder", "lineOrder", &[0]);
    attr(&mut out, "pixelAspectRatio", "float", &1.0f32.to_le_bytes());
    let mut center = Vec::new();
    center.extend_from_slice(&0.0f32.to_le_bytes());
    center.extend_from_slice(&0.0f32.to_le_bytes());
    attr(&mut out, "screenWindowCenter", "v2f", &center);
    attr(
        &mut out,
        "screenWindowWidth",
        "float",
        &1.0f32.to_le_bytes(),
    );
    out.push(0); // end of header

    let header_len = out.len();
    let bytes_per_line = (width as usize) * 4 * 2;
    let chunk_size = 8 + bytes_per_line;
    let mut offset = (header_len + (height as usize) * 8) as u64;
    for _ in 0..height {
        out.extend_from_slice(&offset.to_le_bytes());
        offset += chunk_size as u64;
    }
    // Channel order in data: A,B,G,R planes per scanline.
    for y in 0..height as usize {
        out.extend_from_slice(&(y as u32).to_le_bytes());
        out.extend_from_slice(&(bytes_per_line as u32).to_le_bytes());
        for channel in [3usize, 2, 1, 0] {
            for x in 0..width as usize {
                let value = rgba[(y * width as usize + x) * 4 + channel] as f32 / 255.0;
                out.extend_from_slice(&f32_to_f16(value).to_le_bytes());
            }
        }
    }
    std::fs::write(path, out).map_err(|source| EncodingError::Io {
        action: "write EXR to".into(),
        path: path.display().to_string(),
        source,
    })
}

// ---- production templates (RM-1741) ----

#[derive(Debug, Clone, Serialize)]
pub struct ProductionTemplate {
    pub name: &'static str,
    pub description: &'static str,
    pub presets: &'static [&'static str],
    pub loudness: &'static str,
    pub subtitles: &'static str,
    pub checklist: &'static [&'static str],
}

pub fn production_templates() -> Vec<ProductionTemplate> {
    vec![
        ProductionTemplate {
            name: "product-demo",
            description: "Product demo: hero render, captions, social cuts",
            presets: &["youtube-1080p", "square-1x1", "reels-9x16"],
            loudness: "youtube",
            subtitles: "burn-in + soft mov_text (en)",
            checklist: &[
                "caption QA pass",
                "loudness -14 LUFS readback",
                "contact sheet approved",
            ],
        },
        ProductionTemplate {
            name: "character-dialogue",
            description: "Character dialogue short with Bangla + English captions",
            presets: &["final", "shorts-9x16"],
            loudness: "youtube",
            subtitles: "burn-in (karaoke) + soft tracks bn/en, bn default",
            checklist: &[
                "Bangla conjunct shaping check",
                "ducking under dialogue",
                "stems exported",
            ],
        },
        ProductionTemplate {
            name: "social-explainer",
            description: "Social explainer: vertical-first, loudness-normalized",
            presets: &["reels-9x16", "tiktok-9x16", "square-1x1"],
            loudness: "youtube",
            subtitles: "burn-in large text + soft track",
            checklist: &[
                "safe-area caption check",
                "reading speed <= 20 CPS",
                "thumbnail exported",
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_cover_delivery_kinds() {
        let profiles = delivery_profiles();
        for kind in [
            "preview",
            "draft",
            "review",
            "final",
            "archival",
            "social",
            "broadcast",
            "web",
            "mobile",
        ] {
            assert!(profiles.iter().any(|p| p.kind == kind), "kind {kind}");
        }
        assert_eq!(delivery_profile("reels-9x16").unwrap().width, Some(1080));
        assert_eq!(delivery_profile("youtube-4k").unwrap().height, Some(2160));
        assert!(delivery_profile("nope").is_err());
    }

    #[test]
    fn ranges_resolve_and_validate() {
        let scenes = vec![
            SceneSpan {
                id: "morning".into(),
                name: "Morning".into(),
                start_frame: 0,
                duration_frames: 90,
            },
            SceneSpan {
                id: "forest".into(),
                name: "Forest".into(),
                start_frame: 75,
                duration_frames: 90,
            },
        ];
        assert_eq!(resolve_range("0-89", 360, &scenes).unwrap().count(), 90);
        assert_eq!(resolve_range("scene:1", 360, &scenes).unwrap().start, 75);
        assert_eq!(
            resolve_range("shot:forest", 360, &scenes)
                .unwrap()
                .end_inclusive,
            164
        );
        assert_eq!(resolve_range("all", 360, &scenes).unwrap().count(), 360);
        assert!(resolve_range("300-400", 360, &scenes).is_err());
        assert!(resolve_range("scene:nope", 360, &scenes).is_err());
        assert!(resolve_range("90-10", 360, &scenes).is_err());
        assert_eq!(validate_camera_selection(None, &[]).unwrap(), "main");
        assert!(validate_camera_selection(Some("orbit"), &["orbit".into()]).is_ok());
        assert!(validate_camera_selection(Some("nope"), &[]).is_err());
    }

    #[test]
    fn color_and_unsupported_explanations() {
        assert!(ColorSpec::hdr10().is_hdr());
        assert!(ColorSpec::parse("hdr10").is_ok());
        let mut bad = ColorSpec::hdr10();
        bad.bit_depth = 8;
        assert!(bad.validate().is_err());
        let reasons = explain_unsupported(Codec::H264, "mp4", &ColorSpec::sdr_bt709(), true);
        assert!(reasons.iter().any(|r| r.contains("alpha")), "{reasons:?}");
        let reasons = explain_unsupported(Codec::ProRes, "mp4", &ColorSpec::sdr_bt709(), false);
        assert!(
            reasons.iter().any(|r| r.contains("container")),
            "{reasons:?}"
        );
        assert!(
            explain_unsupported(Codec::ProRes, "mov", &ColorSpec::sdr_bt709(), true).is_empty()
        );
        assert!(explain_unsupported(Codec::Hevc, "mp4", &ColorSpec::hdr10(), false).is_empty());
        let reasons = explain_unsupported(Codec::H264, "mp4", &ColorSpec::hdr10(), false);
        assert!(reasons.iter().any(|r| r.contains("HDR")), "{reasons:?}");
    }

    #[test]
    fn finish_args_alpha_subtitles_metadata() {
        let dir = std::env::temp_dir();
        let srt = dir.join("rm-finish-test.srt");
        std::fs::write(&srt, "1\n00:00:00,000 --> 00:00:01,000\nHello\n").unwrap();
        let mut track = SubtitleTrack::new(srt.clone(), "bn");
        track.title = "Bangla".into();
        track.default = true;
        track.forced = true;
        let mut metadata = BTreeMap::new();
        metadata.insert("title".to_string(), "Fox".to_string());
        let request = FinishRequest {
            frames_dir: PathBuf::from("frames"),
            frame_count: 90,
            fps: 30,
            audio_wav: Some(PathBuf::from("mix.wav")),
            subtitle_tracks: vec![track],
            output: PathBuf::from("out.mov"),
            codec: Codec::ProRes,
            alpha: true,
            metadata,
            ..Default::default()
        };
        let args = build_finish_args(&request, "prores_ks", None, None, None, None, None)
            .unwrap()
            .join(" ");
        assert!(args.contains("-c:v prores_ks"), "{args}");
        assert!(args.contains("-pix_fmt yuva444p10le"), "{args}");
        assert!(args.contains("-profile:v 4"), "{args}");
        assert!(args.contains("-c:s:0 mov_text"), "{args}");
        assert!(args.contains("language=ben"), "{args}");
        assert!(args.contains("-disposition:s:0 default+forced"), "{args}");
        assert!(args.contains("-metadata title=Fox"), "{args}");
        let _ = std::fs::remove_file(&srt);
    }

    #[test]
    fn finish_validation_rejects_bad_combos() {
        let mut request = FinishRequest {
            frames_dir: PathBuf::from("frames"),
            frame_count: 10,
            output: PathBuf::from("out.mp4"),
            alpha: true,
            ..Default::default()
        };
        assert!(request.validate().is_err());
        request.alpha = false;
        request.crf = Some(99);
        assert!(request.validate().is_err());
        request.crf = None;
        request.two_pass = true;
        request.codec = Codec::Av1;
        assert!(request.validate().is_err());
    }

    #[test]
    fn manifest_package_batch_preflight() {
        let mut manifest = ProofManifest::new("fox", "abc");
        manifest.outputs.push(ManifestEntry {
            path: "out.mp4".into(),
            sha256: sha256_hex(b"video"),
            bytes: 5,
        });
        let json = manifest.to_json().unwrap();
        assert_eq!(ProofManifest::from_json(&json).unwrap().project_name, "fox");
        assert!(manifest.report_markdown(&[]).contains("Render report"));
        let tar = write_tar(&[
            ("b.txt".into(), b"two".to_vec()),
            ("a.txt".into(), b"one".to_vec()),
        ])
        .unwrap();
        let entries = list_tar(&tar).unwrap();
        assert_eq!(entries[0].0, "a.txt");
        assert_eq!(
            write_tar(&[("a.txt".into(), b"one".to_vec())])
                .unwrap()
                .len()
                % 512,
            0
        );
        assert!(write_tar(&[("../evil".into(), vec![])]).is_err());
        let jobs = batch_plan(
            &["reels-9x16".into(), "square-1x1".into()],
            &["bn".into(), "en".into()],
            "0-89",
            "output",
            "fox",
        )
        .unwrap();
        assert_eq!(jobs.len(), 4);
        assert!(jobs[0].output.ends_with("fox-reels-9x16-bn.mp4"));
        let report = preflight(&PreflightInput::default());
        assert!(!report.pass);
        assert!(report.errors.iter().any(|e| e.contains("camera")));
    }

    #[test]
    fn exr_writer_header_and_half() {
        assert_eq!(f32_to_f16(1.0), 0x3c00);
        assert_eq!(f32_to_f16(0.5), 0x3800);
        assert_eq!(f32_to_f16(0.0), 0);
        let path = std::env::temp_dir().join(format!("rm-exr-test-{}.exr", std::process::id()));
        let rgba = vec![255u8, 0, 0, 128, 0, 255, 0, 255];
        write_exr_rgba(&path, 2, 1, &rgba).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes[..4], &[0x76, 0x2f, 0x31, 0x01]);
        assert!(bytes.windows(8).any(|w| w == b"channels"));
        assert!(write_exr_rgba(&path, 4, 4, &rgba).is_err());
    }
}
