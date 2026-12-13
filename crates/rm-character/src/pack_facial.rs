//! Plan 3 domain D07 (RM-5301..5350) — facial rig pack.
//!
//! Pure logic: blendshape channels with ranges, jaw/eye/brow/lid
//! controls as data, joint-driven correctives, expression presets,
//! symmetry enforcement, and deterministic blink/saccade
//! procedural motion (seeded, frame-exact).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FacialChannel {
    pub id: String,
    /// -1..1 bipolar (e.g. brow up/down) or 0..1 unipolar.
    pub bipolar: bool,
    pub default: f32,
}

impl FacialChannel {
    pub fn clamp_value(&self, v: f32) -> f32 {
        if !v.is_finite() {
            return self.default;
        }
        if self.bipolar {
            v.clamp(-1.0, 1.0)
        } else {
            v.clamp(0.0, 1.0)
        }
    }
}

/// Standard channel set (ARKit-flavoured names, reduced): jaw,
/// mouth, brows, lids, eyes, cheeks, nose.
pub fn standard_channels() -> Vec<FacialChannel> {
    let unipolar = [
        "jaw_open",
        "mouth_smile_l",
        "mouth_smile_r",
        "mouth_frown_l",
        "mouth_frown_r",
        "mouth_pucker",
        "mouth_stretch_l",
        "mouth_stretch_r",
        "brow_inner_up",
        "brow_down_l",
        "brow_down_r",
        "eye_blink_l",
        "eye_blink_r",
        "eye_wide_l",
        "eye_wide_r",
        "eye_squint_l",
        "eye_squint_r",
        "cheek_puff",
        "cheek_squint_l",
        "cheek_squint_r",
        "nose_sneer_l",
        "nose_sneer_r",
        "mouth_close",
        "jaw_left",
        "jaw_right",
        "tongue_out",
    ];
    let bipolar = ["brow_outer_up_l", "brow_outer_up_r", "mouth_left", "mouth_right"];
    let mut channels: Vec<FacialChannel> = unipolar
        .iter()
        .map(|id| FacialChannel {
            id: id.to_string(),
            bipolar: false,
            default: 0.0,
        })
        .collect();
    channels.extend(bipolar.iter().map(|id| FacialChannel {
        id: id.to_string(),
        bipolar: true,
        default: 0.0,
    }));
    channels
}

/// A facial pose: channel id -> value. Missing = default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FacialPose {
    pub values: BTreeMap<String, f32>,
}

impl FacialPose {
    pub fn get(&self, channel: &FacialChannel) -> f32 {
        channel.clamp_value(
            self.values
                .get(&channel.id)
                .copied()
                .unwrap_or(channel.default),
        )
    }
    pub fn set(&mut self, id: &str, value: f32) {
        self.values.insert(id.to_string(), value);
    }
    /// Blend two poses; result clamped per channel definition.
    pub fn blend(&self, other: &FacialPose, t: f32, channels: &[FacialChannel]) -> FacialPose {
        let t = t.clamp(0.0, 1.0);
        let mut out = FacialPose::default();
        for ch in channels {
            let a = self.get(ch);
            let b = other.get(ch);
            out.set(&ch.id, ch.clamp_value(a + (b - a) * t));
        }
        out
    }
    /// Enforce left/right symmetry by averaging _l/_r pairs.
    pub fn symmetrize(&mut self) {
        let keys: Vec<String> = self.values.keys().cloned().collect();
        for key in keys {
            if let Some(stem) = key.strip_suffix("_l") {
                let mirror = format!("{stem}_r");
                if let (Some(&a), Some(&b)) =
                    (self.values.get(&key), self.values.get(&mirror))
                {
                    let avg = (a + b) / 2.0;
                    self.values.insert(key.clone(), avg);
                    self.values.insert(mirror, avg);
                }
            }
        }
    }
    /// Asymmetry measure: max |l - r| over pairs present.
    pub fn asymmetry(&self) -> f32 {
        let mut worst = 0.0f32;
        for (key, &a) in &self.values {
            if let Some(stem) = key.strip_suffix("_l") {
                if let Some(&b) = self.values.get(&format!("{stem}_r")) {
                    worst = worst.max((a - b).abs());
                }
            }
        }
        worst
    }
}

/// Expression presets as channel weights.
pub fn expression_preset(name: &str) -> Option<FacialPose> {
    let mut pose = FacialPose::default();
    let pairs: &[(&str, f32)] = match name {
        "neutral" => &[],
        "happy" => &[
            ("mouth_smile_l", 0.8),
            ("mouth_smile_r", 0.8),
            ("cheek_squint_l", 0.5),
            ("cheek_squint_r", 0.5),
            ("eye_squint_l", 0.3),
            ("eye_squint_r", 0.3),
        ],
        "sad" => &[
            ("mouth_frown_l", 0.7),
            ("mouth_frown_r", 0.7),
            ("brow_inner_up", 0.8),
            ("eye_blink_l", 0.2),
            ("eye_blink_r", 0.2),
        ],
        "angry" => &[
            ("brow_down_l", 0.9),
            ("brow_down_r", 0.9),
            ("nose_sneer_l", 0.4),
            ("nose_sneer_r", 0.4),
            ("mouth_close", 0.6),
            ("eye_squint_l", 0.5),
            ("eye_squint_r", 0.5),
        ],
        "surprised" => &[
            ("jaw_open", 0.6),
            ("brow_inner_up", 0.9),
            ("eye_wide_l", 0.8),
            ("eye_wide_r", 0.8),
        ],
        "fear" => &[
            ("brow_inner_up", 0.7),
            ("brow_down_l", 0.4),
            ("brow_down_r", 0.4),
            ("eye_wide_l", 0.7),
            ("eye_wide_r", 0.7),
            ("mouth_stretch_l", 0.6),
            ("mouth_stretch_r", 0.6),
        ],
        _ => return None,
    };
    for (id, v) in pairs {
        pose.set(id, *v);
    }
    Some(pose)
}

/// Joint-driven corrective: when a joint angle passes a threshold,
/// drive a channel (e.g. elbow bend -> sleeve bulge, jaw open ->
/// chin corrective). Smooth ramp between start and full angle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Corrective {
    pub channel: String,
    pub driver_role: String,
    pub start_deg: f32,
    pub full_deg: f32,
    pub max_weight: f32,
}

impl Corrective {
    pub fn weight_at(&self, angle_deg: f32) -> f32 {
        if (self.full_deg - self.start_deg).abs() < 1e-6 {
            return if angle_deg >= self.full_deg {
                self.max_weight
            } else {
                0.0
            };
        }
        let t = ((angle_deg - self.start_deg) / (self.full_deg - self.start_deg))
            .clamp(0.0, 1.0);
        // Smoothstep ramp: no velocity pop at either end.
        let smooth = t * t * (3.0 - 2.0 * t);
        smooth * self.max_weight
    }
}

/// Apply correctives on top of a pose (max-combined, clamped).
pub fn apply_correctives(
    pose: &mut FacialPose,
    correctives: &[Corrective],
    joint_angles_deg: &BTreeMap<String, f32>,
    channels: &[FacialChannel],
) {
    for corrective in correctives {
        let angle = joint_angles_deg
            .get(&corrective.driver_role)
            .copied()
            .unwrap_or(0.0);
        let w = corrective.weight_at(angle);
        let current = pose.values.get(&corrective.channel).copied().unwrap_or(0.0);
        let combined = current.max(w);
        let clamped = channels
            .iter()
            .find(|c| c.id == corrective.channel)
            .map(|c| c.clamp_value(combined))
            .unwrap_or(combined.clamp(0.0, 1.0));
        pose.set(&corrective.channel, clamped);
    }
}

/// Eye look-at: convert a target direction (character space) to
/// yaw/pitch degrees, clamped to anatomical-ish limits, plus the
/// lid-follow amount (lids track vertical gaze).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub lid_follow: f32,
}

pub fn gaze_from_direction(dir: [f32; 3]) -> Gaze {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if len < 1e-8 {
        return Gaze {
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            lid_follow: 0.0,
        };
    }
    let d = [dir[0] / len, dir[1] / len, dir[2] / len];
    // Character faces +Z.
    let yaw = d[0].atan2(d[2]).to_degrees().clamp(-35.0, 35.0);
    let pitch = (-d[1]).asin().to_degrees().clamp(-30.0, 25.0);
    Gaze {
        yaw_deg: yaw,
        pitch_deg: pitch,
        lid_follow: (pitch / 30.0).clamp(-1.0, 1.0),
    }
}

/// Deterministic blink: seeded interval 2.4–5.2 s, blink duration
/// 0.22 s with fast close / slower open. Pure function of time.
pub fn blink_weight(seed: u64, time_s: f64) -> f32 {
    if time_s < 0.0 {
        return 0.0;
    }
    // Walk blink schedule from t=0; bounded iterations for safety.
    let mut t = 0.0f64;
    let mut i = 0u64;
    loop {
        let interval = 2.4 + hash01(seed, i) * 2.8;
        let start = t + interval;
        let duration = 0.22;
        if time_s < start {
            return 0.0;
        }
        if time_s <= start + duration {
            let phase = ((time_s - start) / duration) as f32;
            // Close in first 40%, open over remaining 60%.
            return if phase < 0.4 {
                phase / 0.4
            } else {
                1.0 - (phase - 0.4) / 0.6
            };
        }
        t = start + duration;
        i += 1;
        if i > 1_000_000 {
            return 0.0;
        }
    }
}

/// Deterministic saccade target offsets (yaw, pitch degrees):
/// jumps every 0.6–1.8 s within a small cone, holds between jumps.
pub fn saccade_offset(seed: u64, time_s: f64) -> (f32, f32) {
    if time_s < 0.0 {
        return (0.0, 0.0);
    }
    let mut t = 0.0f64;
    let mut i = 0u64;
    loop {
        let hold = 0.6 + hash01(seed ^ 0x5acc_ade5, i) * 1.2;
        if time_s < t + hold {
            let yaw = (hash01(seed, i * 2 + 100) - 0.5) * 16.0;
            let pitch = (hash01(seed, i * 2 + 101) - 0.5) * 10.0;
            return (yaw as f32, pitch as f32);
        }
        t += hold;
        i += 1;
        if i > 1_000_000 {
            return (0.0, 0.0);
        }
    }
}

fn hash01(seed: u64, index: u64) -> f64 {
    // SplitMix64 finalizer; deterministic across platforms.
    let mut z = seed.wrapping_add(index.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FacialIssue {
    UnknownChannel { id: String },
    DuplicateChannel { id: String },
    MissingCoreChannel { id: String },
}

impl FacialIssue {
    pub fn code(&self) -> &'static str {
        match self {
            FacialIssue::UnknownChannel { .. } => "FACE_UNKNOWN_CHANNEL",
            FacialIssue::DuplicateChannel { .. } => "FACE_DUPLICATE_CHANNEL",
            FacialIssue::MissingCoreChannel { .. } => "FACE_MISSING_CORE",
        }
    }
}

pub const CORE_CHANNELS: &[&str] = &[
    "jaw_open",
    "eye_blink_l",
    "eye_blink_r",
    "mouth_smile_l",
    "mouth_smile_r",
];

pub fn validate_facial(
    channels: &[FacialChannel],
    pose: &FacialPose,
) -> Vec<FacialIssue> {
    let mut issues = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for ch in channels {
        if seen.contains(&ch.id.as_str()) {
            issues.push(FacialIssue::DuplicateChannel { id: ch.id.clone() });
        }
        seen.push(ch.id.as_str());
    }
    for core in CORE_CHANNELS {
        if !seen.contains(core) {
            issues.push(FacialIssue::MissingCoreChannel {
                id: core.to_string(),
            });
        }
    }
    for id in pose.values.keys() {
        if !seen.contains(&id.as_str()) {
            issues.push(FacialIssue::UnknownChannel { id: id.clone() });
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_clamp_and_presets_exist() {
        let channels = standard_channels();
        assert!(channels.len() >= 25);
        let jaw = channels.iter().find(|c| c.id == "jaw_open").unwrap();
        assert_eq!(jaw.clamp_value(2.0), 1.0);
        assert_eq!(jaw.clamp_value(f32::NAN), 0.0);
        for name in ["neutral", "happy", "sad", "angry", "surprised", "fear"] {
            assert!(expression_preset(name).is_some(), "{name}");
        }
        assert!(expression_preset("meh").is_none());
    }

    #[test]
    fn blend_symmetrize_asymmetry() {
        let channels = standard_channels();
        let a = expression_preset("happy").unwrap();
        let b = expression_preset("neutral").unwrap();
        let mid = a.blend(&b, 0.5, &channels);
        let smile = channels.iter().find(|c| c.id == "mouth_smile_l").unwrap();
        assert!((mid.get(smile) - 0.4).abs() < 1e-6);
        let mut pose = FacialPose::default();
        pose.set("mouth_smile_l", 1.0);
        pose.set("mouth_smile_r", 0.0);
        assert_eq!(pose.asymmetry(), 1.0);
        pose.symmetrize();
        assert_eq!(pose.asymmetry(), 0.0);
    }

    #[test]
    fn corrective_ramps_smoothly() {
        let c = Corrective {
            channel: "cheek_puff".into(),
            driver_role: "jaw".into(),
            start_deg: 10.0,
            full_deg: 40.0,
            max_weight: 0.8,
        };
        assert_eq!(c.weight_at(0.0), 0.0);
        assert!((c.weight_at(40.0) - 0.8).abs() < 1e-6);
        let mid = c.weight_at(25.0);
        assert!(mid > 0.3 && mid < 0.5);
        let mut pose = FacialPose::default();
        let mut angles = BTreeMap::new();
        angles.insert("jaw".to_string(), 40.0);
        apply_correctives(&mut pose, &[c], &angles, &standard_channels());
        assert!((pose.values["cheek_puff"] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn gaze_clamps_and_lid_follow() {
        let g = gaze_from_direction([10.0, 0.0, 1.0]);
        assert_eq!(g.yaw_deg, 35.0);
        let down = gaze_from_direction([0.0, -1.0, 1.0]);
        assert!(down.pitch_deg > 20.0);
        assert!(down.lid_follow > 0.5);
        assert_eq!(gaze_from_direction([0.0, 0.0, 0.0]).yaw_deg, 0.0);
    }

    #[test]
    fn blink_and_saccade_deterministic() {
        // Same inputs, same outputs; blinks actually occur.
        let mut saw_blink = false;
        for i in 0..2000 {
            let t = i as f64 * 0.01;
            let w = blink_weight(42, t);
            assert_eq!(w, blink_weight(42, t));
            assert!((0.0..=1.0).contains(&w));
            if w > 0.9 {
                saw_blink = true;
            }
        }
        assert!(saw_blink);
        assert_eq!(saccade_offset(7, 1.0), saccade_offset(7, 1.0));
        let (yaw, pitch) = saccade_offset(7, 3.0);
        assert!(yaw.abs() <= 8.0 && pitch.abs() <= 5.0);
    }

    #[test]
    fn validation_flags_unknown_and_missing() {
        let channels = standard_channels();
        let mut pose = FacialPose::default();
        pose.set("not_a_channel", 0.5);
        let codes: Vec<&str> = validate_facial(&channels, &pose)
            .iter()
            .map(|i| i.code())
            .collect();
        assert!(codes.contains(&"FACE_UNKNOWN_CHANNEL"));
        assert!(!codes.contains(&"FACE_MISSING_CORE"));
    }
}
