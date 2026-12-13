//! Plan 3 domain G15/G17 — encoding/finishing plans and delivery /
//! publishing packages (RM-8701..8850).
//!
//! Pure logic: rendition ladders, platform preset validation,
//! deterministic file naming, delivery manifests, publish gates
//! (approval + QA + compliance inputs supplied by callers),
//! archival package plans, and retention decisions. No encoding,
//! uploading, or file I/O happens here; existing `finishing.rs`
//! remains the executor. Not wired into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- errors

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryError {
    InvalidDimensions { width: u32, height: u32 },
    InvalidFrameRate(u32),
    UnknownPlatform(String),
    EmptyLadder,
    DuplicateRendition(String),
    UnsafeName(String),
    GateBlocked(Vec<String>),
}

impl DeliveryError {
    pub fn code(&self) -> &'static str {
        match self {
            DeliveryError::InvalidDimensions { .. } => "delivery.invalid_dimensions",
            DeliveryError::InvalidFrameRate(_) => "delivery.invalid_frame_rate",
            DeliveryError::UnknownPlatform(_) => "delivery.unknown_platform",
            DeliveryError::EmptyLadder => "delivery.empty_ladder",
            DeliveryError::DuplicateRendition(_) => "delivery.duplicate_rendition",
            DeliveryError::UnsafeName(_) => "delivery.unsafe_name",
            DeliveryError::GateBlocked(_) => "delivery.gate_blocked",
        }
    }
}

// ---------------------------------------------------------------- renditions

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum VideoCodec {
    H264,
    Hevc,
    Av1,
    Vp9,
    ProRes,
}

impl VideoCodec {
    pub fn name(&self) -> &'static str {
        match self {
            VideoCodec::H264 => "h264",
            VideoCodec::Hevc => "hevc",
            VideoCodec::Av1 => "av1",
            VideoCodec::Vp9 => "vp9",
            VideoCodec::ProRes => "prores",
        }
    }
    /// Planning efficiency relative to H.264 at equal quality.
    /// A heuristic for estimates, labelled as such (D12/D37).
    pub fn efficiency(&self) -> f64 {
        match self {
            VideoCodec::H264 => 1.0,
            VideoCodec::Hevc => 0.65,
            VideoCodec::Av1 => 0.55,
            VideoCodec::Vp9 => 0.70,
            VideoCodec::ProRes => 8.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityTier {
    Preview,
    Review,
    Final,
    Archival,
}

impl QualityTier {
    pub fn crf_hint(&self) -> u32 {
        match self {
            QualityTier::Preview => 28,
            QualityTier::Review => 23,
            QualityTier::Final => 18,
            QualityTier::Archival => 12,
        }
    }
    pub fn requires_approval(&self) -> bool {
        matches!(self, QualityTier::Final | QualityTier::Archival)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rendition {
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub codec: VideoCodec,
    pub tier: QualityTier,
    /// Target video bitrate, bits per second. 0 = derive by estimate.
    pub target_bitrate_bps: u64,
}

impl Rendition {
    pub fn validate(&self) -> Result<(), DeliveryError> {
        if self.width == 0
            || self.height == 0
            || !self.width.is_multiple_of(2)
            || !self.height.is_multiple_of(2)
        {
            return Err(DeliveryError::InvalidDimensions {
                width: self.width,
                height: self.height,
            });
        }
        if self.fps == 0 || self.fps > 240 {
            return Err(DeliveryError::InvalidFrameRate(self.fps));
        }
        Ok(())
    }
    pub fn pixels(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
    /// Estimated bitrate when none is targeted: ~0.10 bits per pixel
    /// per frame at Final/H.264, scaled by tier and codec efficiency.
    pub fn estimated_bitrate_bps(&self) -> u64 {
        if self.target_bitrate_bps > 0 {
            return self.target_bitrate_bps;
        }
        let tier_factor = match self.tier {
            QualityTier::Preview => 0.45,
            QualityTier::Review => 0.70,
            QualityTier::Final => 1.0,
            QualityTier::Archival => 2.5,
        };
        let bps =
            self.pixels() as f64 * self.fps as f64 * 0.10 * tier_factor * self.codec.efficiency();
        bps.max(50_000.0) as u64
    }
    pub fn estimated_bytes(&self, duration_secs: f64) -> u64 {
        if !duration_secs.is_finite() || duration_secs <= 0.0 {
            return 0;
        }
        (self.estimated_bitrate_bps() as f64 * duration_secs / 8.0) as u64
    }
}

/// Aspect-preserving rendition ladder from a master size. Rungs are
/// deduplicated, never upscale, and come back largest-first (D35).
pub fn rendition_ladder(
    master_w: u32,
    master_h: u32,
    fps: u32,
    codec: VideoCodec,
    tier: QualityTier,
) -> Result<Vec<Rendition>, DeliveryError> {
    if master_w == 0 || master_h == 0 {
        return Err(DeliveryError::InvalidDimensions {
            width: master_w,
            height: master_h,
        });
    }
    let heights = [2160u32, 1440, 1080, 720, 480, 360];
    let mut out: Vec<Rendition> = Vec::new();
    for h in heights {
        if h > master_h {
            continue;
        }
        let w = even((master_w as f64 * h as f64 / master_h as f64).round() as u32);
        let r = Rendition {
            label: format!("{h}p"),
            width: w.max(2),
            height: even(h),
            fps,
            codec,
            tier,
            target_bitrate_bps: 0,
        };
        if out
            .iter()
            .any(|x: &Rendition| x.width == r.width && x.height == r.height)
        {
            continue;
        }
        r.validate()?;
        out.push(r);
    }
    if out.is_empty() {
        // Master smaller than the smallest rung: deliver at master size.
        let r = Rendition {
            label: "master".to_string(),
            width: even(master_w).max(2),
            height: even(master_h).max(2),
            fps,
            codec,
            tier,
            target_bitrate_bps: 0,
        };
        r.validate()?;
        out.push(r);
    }
    Ok(out)
}

fn even(v: u32) -> u32 {
    v - (v % 2)
}

/// Vertical/square social renditions derived from a master, centre
/// crop assumed; the plan records the crop so finishing can apply it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SocialRendition {
    pub platform: String,
    pub rendition: Rendition,
    pub crop_aspect: (u32, u32),
    pub max_duration_secs: Option<u32>,
}

pub fn social_renditions(fps: u32) -> Vec<SocialRendition> {
    let mk = |platform: &str, w: u32, h: u32, aw: u32, ah: u32, max: Option<u32>| SocialRendition {
        platform: platform.to_string(),
        rendition: Rendition {
            label: format!("{platform}-{w}x{h}"),
            width: w,
            height: h,
            fps,
            codec: VideoCodec::H264,
            tier: QualityTier::Final,
            target_bitrate_bps: 0,
        },
        crop_aspect: (aw, ah),
        max_duration_secs: max,
    };
    vec![
        mk("youtube", 1920, 1080, 16, 9, None),
        mk("youtube-shorts", 1080, 1920, 9, 16, Some(180)),
        mk("reels", 1080, 1920, 9, 16, Some(90)),
        mk("tiktok", 1080, 1920, 9, 16, Some(600)),
        mk("square", 1080, 1080, 1, 1, None),
    ]
}

pub fn validate_for_platform(
    rendition: &Rendition,
    platform: &str,
    duration_secs: f64,
) -> Result<Vec<String>, DeliveryError> {
    let known = social_renditions(rendition.fps);
    let spec = known
        .iter()
        .find(|s| s.platform == platform)
        .ok_or_else(|| DeliveryError::UnknownPlatform(platform.to_string()))?;
    let mut warnings = Vec::new();
    if let Some(max) = spec.max_duration_secs {
        if duration_secs > max as f64 {
            warnings.push(format!(
                "duration {duration_secs:.1}s exceeds {platform} limit {max}s"
            ));
        }
    }
    let want = spec.crop_aspect.0 as f64 / spec.crop_aspect.1 as f64;
    let got = rendition.width as f64 / rendition.height as f64;
    if (want - got).abs() > 0.02 {
        warnings.push(format!(
            "aspect {got:.3} does not match {platform} aspect {want:.3}"
        ));
    }
    Ok(warnings)
}

// ---------------------------------------------------------------- naming

/// Deterministic, filesystem-safe delivery file name (D03/D11).
/// Rejects path separators and traversal instead of sanitizing
/// silently, so surprises surface in preflight.
pub fn delivery_file_name(
    project_slug: &str,
    rendition_label: &str,
    locale: Option<&str>,
    version: u32,
    extension: &str,
) -> Result<String, DeliveryError> {
    for part in [project_slug, rendition_label, extension] {
        if part.is_empty()
            || part.contains('/')
            || part.contains('\\')
            || part.contains("..")
            || !part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(DeliveryError::UnsafeName(part.to_string()));
        }
    }
    if let Some(loc) = locale {
        if loc.is_empty() || !loc.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(DeliveryError::UnsafeName(loc.to_string()));
        }
    }
    Ok(match locale {
        Some(loc) => format!("{project_slug}_{rendition_label}_{loc}_v{version}.{extension}"),
        None => format!("{project_slug}_{rendition_label}_v{version}.{extension}"),
    })
}

// ---------------------------------------------------------------- manifest

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManifestFile {
    pub name: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryManifest {
    pub project_id: String,
    pub version: u32,
    pub created_tick: u64,
    pub files: Vec<ManifestFile>,
    pub credits: Vec<String>,
}

impl DeliveryManifest {
    /// Files are sorted by name on construction: same inputs, same
    /// manifest bytes (D11/D49).
    pub fn new(
        project_id: &str,
        version: u32,
        created_tick: u64,
        mut files: Vec<ManifestFile>,
        credits: Vec<String>,
    ) -> Result<DeliveryManifest, DeliveryError> {
        if files.is_empty() {
            return Err(DeliveryError::EmptyLadder);
        }
        files.sort_by(|a, b| a.name.cmp(&b.name));
        for pair in files.windows(2) {
            if pair[0].name == pair[1].name {
                return Err(DeliveryError::DuplicateRendition(pair[0].name.clone()));
            }
        }
        Ok(DeliveryManifest {
            project_id: project_id.to_string(),
            version,
            created_tick,
            files,
            credits,
        })
    }
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size_bytes).sum()
    }
    pub fn files_by_role(&self, role: &str) -> Vec<&ManifestFile> {
        self.files.iter().filter(|f| f.role == role).collect()
    }
    /// Verify observed hashes against the manifest; returns the
    /// names that are missing or mismatched, sorted.
    pub fn verify(&self, observed: &BTreeMap<String, String>) -> Vec<String> {
        let mut bad = Vec::new();
        for f in &self.files {
            match observed.get(&f.name) {
                Some(h) if *h == f.sha256 => {}
                _ => bad.push(f.name.clone()),
            }
        }
        bad.sort();
        bad
    }
}

// ---------------------------------------------------------------- publish gate

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PublishGateInputs {
    pub approvals: u32,
    pub approvals_required: u32,
    pub qa_passed: bool,
    pub compliance_passed: bool,
    pub manifest_verified: bool,
    pub unresolved_blockers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublishDecision {
    pub allowed: bool,
    pub blockers: Vec<String>,
}

/// Approval gate for publishing (D38). Every unmet condition is
/// listed; nothing is waived implicitly.
pub fn publish_gate(inputs: &PublishGateInputs, tier: QualityTier) -> PublishDecision {
    let mut blockers: Vec<String> = Vec::new();
    if tier.requires_approval() && inputs.approvals < inputs.approvals_required.max(1) {
        blockers.push(format!(
            "approvals {}/{}",
            inputs.approvals,
            inputs.approvals_required.max(1)
        ));
    }
    if !inputs.qa_passed {
        blockers.push("QA has not passed".to_string());
    }
    if !inputs.compliance_passed {
        blockers.push("compliance audit has not passed".to_string());
    }
    if !inputs.manifest_verified {
        blockers.push("manifest hashes not verified".to_string());
    }
    for b in &inputs.unresolved_blockers {
        blockers.push(format!("unresolved: {b}"));
    }
    PublishDecision {
        allowed: blockers.is_empty(),
        blockers,
    }
}

// ---------------------------------------------------------------- archival

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetentionClass {
    /// Keep forever (masters, project source).
    Permanent,
    /// Keep for a fixed number of days, then review.
    Days(u32),
    /// Disposable once the delivery is verified.
    Ephemeral,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchiveItem {
    pub name: String,
    pub size_bytes: u64,
    pub retention: RetentionClass,
    pub created_day: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchivePlan {
    pub keep: Vec<String>,
    pub review_due: Vec<String>,
    pub deletable: Vec<String>,
    pub kept_bytes: u64,
}

/// Retention decision at `today_day` (injected clock, D39).
/// Ephemeral items are deletable only after delivery verification.
pub fn archive_plan(items: &[ArchiveItem], today_day: u64, delivery_verified: bool) -> ArchivePlan {
    let mut plan = ArchivePlan {
        keep: Vec::new(),
        review_due: Vec::new(),
        deletable: Vec::new(),
        kept_bytes: 0,
    };
    let mut sorted: Vec<&ArchiveItem> = items.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    for item in sorted {
        match item.retention {
            RetentionClass::Permanent => {
                plan.keep.push(item.name.clone());
                plan.kept_bytes = plan.kept_bytes.saturating_add(item.size_bytes);
            }
            RetentionClass::Days(days) => {
                if today_day >= item.created_day.saturating_add(days as u64) {
                    plan.review_due.push(item.name.clone());
                } else {
                    plan.keep.push(item.name.clone());
                }
                plan.kept_bytes = plan.kept_bytes.saturating_add(item.size_bytes);
            }
            RetentionClass::Ephemeral => {
                if delivery_verified {
                    plan.deletable.push(item.name.clone());
                } else {
                    plan.keep.push(item.name.clone());
                    plan.kept_bytes = plan.kept_bytes.saturating_add(item.size_bytes);
                }
            }
        }
    }
    plan
}

/// Standard archival bundle contents for a finished production.
pub fn archival_bundle_roles() -> Vec<&'static str> {
    vec![
        "project-source",
        "master-video",
        "stems",
        "subtitles",
        "manifest",
        "credits",
        "licenses",
        "render-log",
    ]
}

pub fn missing_bundle_roles(present_roles: &[&str]) -> Vec<&'static str> {
    archival_bundle_roles()
        .into_iter()
        .filter(|r| !present_roles.contains(r))
        .collect()
}

// ---------------------------------------------------------------- plan

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryPlan {
    pub project_slug: String,
    pub version: u32,
    pub renditions: Vec<Rendition>,
    pub locales: Vec<String>,
    pub duration_secs: f64,
}

impl DeliveryPlan {
    pub fn validate(&self) -> Result<(), DeliveryError> {
        if self.renditions.is_empty() {
            return Err(DeliveryError::EmptyLadder);
        }
        let mut labels: Vec<&str> = Vec::new();
        for r in &self.renditions {
            r.validate()?;
            if labels.contains(&r.label.as_str()) {
                return Err(DeliveryError::DuplicateRendition(r.label.clone()));
            }
            labels.push(r.label.as_str());
        }
        Ok(())
    }
    /// Every output file the plan will produce: rendition × locale
    /// (one locale-less file when no locales are listed), sorted.
    pub fn output_files(&self, extension: &str) -> Result<Vec<String>, DeliveryError> {
        self.validate()?;
        let mut out = Vec::new();
        for r in &self.renditions {
            if self.locales.is_empty() {
                out.push(delivery_file_name(
                    &self.project_slug,
                    &r.label,
                    None,
                    self.version,
                    extension,
                )?);
            } else {
                for loc in &self.locales {
                    out.push(delivery_file_name(
                        &self.project_slug,
                        &r.label,
                        Some(loc),
                        self.version,
                        extension,
                    )?);
                }
            }
        }
        out.sort();
        Ok(out)
    }
    pub fn total_estimated_bytes(&self) -> u64 {
        let per_locale: u64 = self
            .renditions
            .iter()
            .map(|r| r.estimated_bytes(self.duration_secs))
            .sum();
        per_locale.saturating_mul(self.locales.len().max(1) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladder_never_upscales_and_dedupes() {
        let ladder =
            rendition_ladder(1920, 1080, 30, VideoCodec::H264, QualityTier::Final).unwrap();
        let labels: Vec<&str> = ladder.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["1080p", "720p", "480p", "360p"]);
        assert_eq!(ladder[1].width, 1280);
        let small = rendition_ladder(320, 240, 30, VideoCodec::H264, QualityTier::Preview).unwrap();
        assert_eq!(small.len(), 1);
        assert_eq!(small[0].label, "master");
        assert!(rendition_ladder(0, 1080, 30, VideoCodec::H264, QualityTier::Final).is_err());
        let vertical =
            rendition_ladder(1080, 1920, 30, VideoCodec::H264, QualityTier::Final).unwrap();
        assert!(vertical
            .iter()
            .all(|r| r.height <= 1920 && r.width.is_multiple_of(2)));
    }

    #[test]
    fn bitrate_estimates_scale_with_codec_and_tier() {
        let base = Rendition {
            label: "1080p".into(),
            width: 1920,
            height: 1080,
            fps: 30,
            codec: VideoCodec::H264,
            tier: QualityTier::Final,
            target_bitrate_bps: 0,
        };
        let av1 = Rendition {
            codec: VideoCodec::Av1,
            ..base.clone()
        };
        assert!(av1.estimated_bitrate_bps() < base.estimated_bitrate_bps());
        let preview = Rendition {
            tier: QualityTier::Preview,
            ..base.clone()
        };
        assert!(preview.estimated_bitrate_bps() < base.estimated_bitrate_bps());
        let targeted = Rendition {
            target_bitrate_bps: 5_000_000,
            ..base.clone()
        };
        assert_eq!(targeted.estimated_bitrate_bps(), 5_000_000);
        assert_eq!(base.estimated_bytes(0.0), 0);
        assert!(base.estimated_bytes(60.0) > 0);
        assert!(Rendition {
            width: 1919,
            ..base.clone()
        }
        .validate()
        .is_err());
        assert!(Rendition { fps: 0, ..base }.validate().is_err());
    }

    #[test]
    fn platform_validation_warns() {
        let shorts = &social_renditions(30)[1];
        assert_eq!(shorts.platform, "youtube-shorts");
        let warnings = validate_for_platform(&shorts.rendition, "youtube-shorts", 200.0).unwrap();
        assert_eq!(warnings.len(), 1);
        assert!(
            validate_for_platform(&shorts.rendition, "youtube-shorts", 60.0)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            validate_for_platform(&shorts.rendition, "myspace", 60.0)
                .unwrap_err()
                .code(),
            "delivery.unknown_platform"
        );
    }

    #[test]
    fn file_naming_is_safe_and_deterministic() {
        assert_eq!(
            delivery_file_name("fox-story", "1080p", Some("bn-BD"), 3, "mp4").unwrap(),
            "fox-story_1080p_bn-BD_v3.mp4"
        );
        assert_eq!(
            delivery_file_name("fox-story", "1080p", None, 1, "mp4").unwrap(),
            "fox-story_1080p_v1.mp4"
        );
        assert!(delivery_file_name("../evil", "1080p", None, 1, "mp4").is_err());
        assert!(delivery_file_name("ok", "a/b", None, 1, "mp4").is_err());
    }

    #[test]
    fn manifest_sort_verify_and_duplicates() {
        let files = vec![
            ManifestFile {
                name: "b.mp4".into(),
                sha256: "bb".into(),
                size_bytes: 20,
                role: "video".into(),
            },
            ManifestFile {
                name: "a.mp4".into(),
                sha256: "aa".into(),
                size_bytes: 10,
                role: "video".into(),
            },
        ];
        let m = DeliveryManifest::new("p1", 1, 7, files.clone(), vec!["Fox — CC0".into()]).unwrap();
        assert_eq!(m.files[0].name, "a.mp4");
        assert_eq!(m.total_bytes(), 30);
        let observed: BTreeMap<String, String> =
            [("a.mp4".into(), "aa".into()), ("b.mp4".into(), "zz".into())]
                .into_iter()
                .collect();
        assert_eq!(m.verify(&observed), vec!["b.mp4"]);
        let dup = vec![files[0].clone(), files[0].clone()];
        assert!(DeliveryManifest::new("p1", 1, 7, dup, vec![]).is_err());
        assert!(DeliveryManifest::new("p1", 1, 7, vec![], vec![]).is_err());
    }

    #[test]
    fn publish_gate_lists_every_blocker() {
        let inputs = PublishGateInputs {
            approvals: 1,
            approvals_required: 2,
            qa_passed: false,
            compliance_passed: true,
            manifest_verified: false,
            unresolved_blockers: vec!["missing credits".into()],
        };
        let d = publish_gate(&inputs, QualityTier::Final);
        assert!(!d.allowed);
        assert_eq!(d.blockers.len(), 4);
        // Preview tier needs no approval, but QA still gates.
        let d2 = publish_gate(&inputs, QualityTier::Preview);
        assert_eq!(d2.blockers.len(), 3);
        let ok = PublishGateInputs {
            approvals: 2,
            approvals_required: 2,
            qa_passed: true,
            compliance_passed: true,
            manifest_verified: true,
            unresolved_blockers: vec![],
        };
        assert!(publish_gate(&ok, QualityTier::Archival).allowed);
    }

    #[test]
    fn archive_retention_decisions() {
        let items = vec![
            ArchiveItem {
                name: "master.mov".into(),
                size_bytes: 1000,
                retention: RetentionClass::Permanent,
                created_day: 0,
            },
            ArchiveItem {
                name: "frames/".into(),
                size_bytes: 500,
                retention: RetentionClass::Ephemeral,
                created_day: 0,
            },
            ArchiveItem {
                name: "cache.bin".into(),
                size_bytes: 100,
                retention: RetentionClass::Days(30),
                created_day: 0,
            },
        ];
        let before = archive_plan(&items, 10, false);
        assert_eq!(before.keep.len(), 3);
        assert!(before.deletable.is_empty());
        let after = archive_plan(&items, 40, true);
        assert_eq!(after.deletable, vec!["frames/"]);
        assert_eq!(after.review_due, vec!["cache.bin"]);
        assert_eq!(after.keep, vec!["master.mov"]);
        assert_eq!(
            missing_bundle_roles(&["manifest", "credits"]),
            vec![
                "project-source",
                "master-video",
                "stems",
                "subtitles",
                "licenses",
                "render-log"
            ]
        );
    }

    #[test]
    fn delivery_plan_outputs_and_totals() {
        let plan = DeliveryPlan {
            project_slug: "fox-story".into(),
            version: 2,
            renditions: rendition_ladder(1920, 1080, 30, VideoCodec::H264, QualityTier::Final)
                .unwrap(),
            locales: vec!["en".into(), "bn".into()],
            duration_secs: 60.0,
        };
        let files = plan.output_files("mp4").unwrap();
        assert_eq!(files.len(), 8);
        assert!(files.contains(&"fox-story_1080p_bn_v2.mp4".to_string()));
        let mut sorted = files.clone();
        sorted.sort();
        assert_eq!(files, sorted);
        assert!(plan.total_estimated_bytes() > 0);
        let empty = DeliveryPlan {
            renditions: vec![],
            ..plan
        };
        assert_eq!(
            empty.validate().unwrap_err().code(),
            "delivery.empty_ladder"
        );
    }
}
