//! Plan 3 domain D06 (RM-5251..5300) — retargeting pack.
//!
//! Pure logic: move animation between proportionally different rigs
//! by semantic role. Rotation transfer uses bind-relative deltas
//! (no silent drift: unmapped roles and drift are reported), root
//! motion scales by leg/height ratio, foot-slide is measured.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub const QUAT_IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

/// Normalize a bone name for role detection: lowercase, strip
/// common prefixes (mixamorig:, Armature|), separators to '_'.
pub fn normalize_bone_name(name: &str) -> String {
    let mut s = name.to_lowercase();
    for prefix in ["mixamorig:", "mixamorig_", "armature|", "armature_"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
        }
    }
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// Detect a semantic role from a bone name. Returns (role,
/// confidence). Side suffixes: _l/_r, left/right words, .L/.R.
pub fn detect_role(name: &str) -> Option<(String, f32)> {
    let n = normalize_bone_name(name);
    let side = if n.ends_with("_l") || n.contains("left") {
        Some("l")
    } else if n.ends_with("_r") || n.contains("right") {
        Some("r")
    } else {
        None
    };
    let stem = n
        .trim_end_matches("_l")
        .trim_end_matches("_r")
        .replace("left", "")
        .replace("right", "")
        .trim_matches('_')
        .to_string();
    let base: (&str, f32) = match stem.as_str() {
        "hips" | "pelvis" | "root" => ("hips", 0.95),
        "spine" | "spine1" | "lower_spine" => ("spine", 0.9),
        "spine2" | "chest" | "upper_chest" | "torso" => ("chest", 0.9),
        "neck" => ("neck", 0.95),
        "head" => ("head", 0.95),
        "shoulder" | "clavicle" | "collar" => ("clavicle", 0.85),
        "upper_arm" | "upperarm" | "arm" => ("upper_arm", 0.85),
        "forearm" | "lower_arm" | "lowerarm" | "elbow" => ("forearm", 0.85),
        "hand" | "wrist" => ("hand", 0.9),
        "thigh" | "upper_leg" | "upperleg" | "up_leg" | "leg" => ("thigh", 0.85),
        "shin" | "lower_leg" | "lowerleg" | "calf" | "knee" => ("shin", 0.85),
        "foot" | "ankle" => ("foot", 0.9),
        "toe" | "toe_base" | "toes" => ("toe", 0.85),
        _ => return None,
    };
    let role = match side {
        Some(s) if !matches!(base.0, "hips" | "spine" | "chest" | "neck" | "head") => {
            format!("{}_{s}", base.0)
        }
        _ => base.0.to_string(),
    };
    Some((role, base.1))
}

/// Role mapping between source and target skeletons, by role name.
/// Built from (bone_id, role) lists; unmapped roles are reported,
/// never silently dropped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoleMap {
    /// role -> (source bone index, target bone index)
    pub mapped: BTreeMap<String, (usize, usize)>,
    pub source_only: Vec<String>,
    pub target_only: Vec<String>,
}

pub fn build_role_map(source: &[(String, String)], target: &[(String, String)]) -> RoleMap {
    let src: BTreeMap<&str, usize> = source
        .iter()
        .enumerate()
        .filter(|(_, (_, role))| !role.is_empty())
        .map(|(i, (_, role))| (role.as_str(), i))
        .collect();
    let tgt: BTreeMap<&str, usize> = target
        .iter()
        .enumerate()
        .filter(|(_, (_, role))| !role.is_empty())
        .map(|(i, (_, role))| (role.as_str(), i))
        .collect();
    let mut mapped = BTreeMap::new();
    let mut source_only = Vec::new();
    for (role, &si) in &src {
        match tgt.get(role) {
            Some(&ti) => {
                mapped.insert(role.to_string(), (si, ti));
            }
            None => source_only.push(role.to_string()),
        }
    }
    let target_only: Vec<String> = tgt
        .keys()
        .filter(|role| !src.contains_key(**role))
        .map(|r| r.to_string())
        .collect();
    RoleMap {
        mapped,
        source_only,
        target_only,
    }
}

/// Proportion profile used for scaling: heights and leg lengths.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProportionProfile {
    pub height: f32,
    pub leg_length: f32,
    pub arm_length: f32,
}

impl ProportionProfile {
    /// Root-motion scale: leg ratio (stride length follows legs,
    /// not total height — a long-torso rig must not glide).
    pub fn root_scale_to(&self, target: &ProportionProfile) -> f32 {
        if self.leg_length <= 1e-6 {
            1.0
        } else {
            target.leg_length / self.leg_length
        }
    }
    pub fn height_scale_to(&self, target: &ProportionProfile) -> f32 {
        if self.height <= 1e-6 {
            1.0
        } else {
            target.height / self.height
        }
    }
}

/// Transfer one bone rotation: target_local =
/// target_bind * (source_bind^-1 * source_local).
/// This preserves the animated delta from bind, so different bind
/// poses (T vs A) do not leak into the result.
pub fn transfer_rotation(source_bind: Quat, source_local: Quat, target_bind: Quat) -> Quat {
    let delta = quat_mul(
        quat_conj(quat_normalize(source_bind)),
        quat_normalize(source_local),
    );
    quat_normalize(quat_mul(quat_normalize(target_bind), delta))
}

/// Retarget a whole pose. Poses are per-bone local rotations;
/// bind poses likewise. Unmapped target bones keep target bind.
pub fn retarget_pose(
    map: &RoleMap,
    source_bind: &[Quat],
    source_pose: &[Quat],
    target_bind: &[Quat],
) -> Vec<Quat> {
    let mut out: Vec<Quat> = target_bind.to_vec();
    for &(si, ti) in map.mapped.values() {
        if let (Some(sb), Some(sp), Some(tb)) = (
            source_bind.get(si),
            source_pose.get(si),
            target_bind.get(ti),
        ) {
            out[ti] = transfer_rotation(*sb, *sp, *tb);
        }
    }
    out
}

/// Scale a root translation track by the leg-ratio; Y (height)
/// uses the height ratio so crouches/jumps stay proportional.
pub fn scale_root_motion(
    track: &[Vec3],
    source: &ProportionProfile,
    target: &ProportionProfile,
) -> Vec<Vec3> {
    let xz = source.root_scale_to(target);
    let y = source.height_scale_to(target);
    track
        .iter()
        .map(|p| [p[0] * xz, p[1] * y, p[2] * xz])
        .collect()
}

/// Foot-slide metric: during contact frames (foot height below
/// threshold), horizontal foot speed should be ~0 relative to the
/// ground. Returns mean slide speed in units/second.
pub fn foot_slide(foot_positions: &[Vec3], fps: f32, contact_height: f32) -> f32 {
    if foot_positions.len() < 2 || fps <= 0.0 {
        return 0.0;
    }
    let mut total = 0.0;
    let mut count = 0;
    for pair in foot_positions.windows(2) {
        if pair[0][1] <= contact_height && pair[1][1] <= contact_height {
            let dx = pair[1][0] - pair[0][0];
            let dz = pair[1][2] - pair[0][2];
            total += (dx * dx + dz * dz).sqrt() * fps;
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        total / count as f32
    }
}

/// Drift report: compare retargeted pose hash inputs — angular
/// difference per mapped role between expected delta and applied
/// delta. Zero when transfer is exact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DriftReport {
    pub max_angle_deg: f32,
    pub mean_angle_deg: f32,
    pub worst_role: String,
    pub mapped_roles: usize,
    pub unmapped_source_roles: Vec<String>,
}

pub fn drift_report(
    map: &RoleMap,
    source_bind: &[Quat],
    source_pose: &[Quat],
    target_bind: &[Quat],
    target_pose: &[Quat],
) -> DriftReport {
    let mut max_angle = 0.0f32;
    let mut sum = 0.0f32;
    let mut worst = String::new();
    let mut count = 0usize;
    for (role, &(si, ti)) in &map.mapped {
        let (Some(sb), Some(sp), Some(tb), Some(tp)) = (
            source_bind.get(si),
            source_pose.get(si),
            target_bind.get(ti),
            target_pose.get(ti),
        ) else {
            continue;
        };
        let expected = transfer_rotation(*sb, *sp, *tb);
        let angle = quat_angle_between(expected, *tp).to_degrees();
        sum += angle;
        count += 1;
        if angle > max_angle {
            max_angle = angle;
            worst = role.clone();
        }
    }
    DriftReport {
        max_angle_deg: max_angle,
        mean_angle_deg: if count == 0 { 0.0 } else { sum / count as f32 },
        worst_role: worst,
        mapped_roles: count,
        unmapped_source_roles: map.source_only.clone(),
    }
}

pub fn quat_angle_between(a: Quat, b: Quat) -> f32 {
    let a = quat_normalize(a);
    let b = quat_normalize(b);
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3])
        .abs()
        .clamp(0.0, 1.0);
    2.0 * dot.acos()
}

// --- math helpers ---

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn quat_conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len < 1e-8 {
        QUAT_IDENTITY
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}
pub fn quat_from_axis_angle(axis: Vec3, radians: f32) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-8 {
        return QUAT_IDENTITY;
    }
    let s = (radians / 2.0).sin() / len;
    [axis[0] * s, axis[1] * s, axis[2] * s, (radians / 2.0).cos()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_detection_common_naming() {
        assert_eq!(detect_role("mixamorig:LeftArm").unwrap().0, "upper_arm_l");
        assert_eq!(detect_role("RightForeArm").unwrap().0, "forearm_r");
        assert_eq!(detect_role("Hips").unwrap().0, "hips");
        assert_eq!(detect_role("thigh.L").unwrap().0, "thigh_l");
        assert!(detect_role("prop_sword").is_none());
    }

    #[test]
    fn role_map_reports_unmapped() {
        let source = vec![("a".into(), "hips".into()), ("b".into(), "tail".into())];
        let target = vec![("x".into(), "hips".into()), ("y".into(), "head".into())];
        let map = build_role_map(&source, &target);
        assert_eq!(map.mapped.len(), 1);
        assert_eq!(map.source_only, vec!["tail".to_string()]);
        assert_eq!(map.target_only, vec!["head".to_string()]);
    }

    #[test]
    fn transfer_preserves_delta_not_absolute() {
        // Source bind is 30° about Z, pose adds 40° -> 70° absolute.
        // Target bind is identity, so result must be 40°.
        let sb = quat_from_axis_angle([0.0, 0.0, 1.0], 30f32.to_radians());
        let sp = quat_from_axis_angle([0.0, 0.0, 1.0], 70f32.to_radians());
        let out = transfer_rotation(sb, sp, QUAT_IDENTITY);
        let expected = quat_from_axis_angle([0.0, 0.0, 1.0], 40f32.to_radians());
        assert!(quat_angle_between(out, expected) < 1e-4);
    }

    #[test]
    fn root_motion_scales_by_legs() {
        let src = ProportionProfile {
            height: 1.8,
            leg_length: 0.9,
            arm_length: 0.7,
        };
        let tgt = ProportionProfile {
            height: 1.2,
            leg_length: 0.45,
            arm_length: 0.6,
        };
        let scaled = scale_root_motion(&[[2.0, 1.0, 0.0]], &src, &tgt);
        assert!((scaled[0][0] - 1.0).abs() < 1e-6); // leg ratio 0.5
        assert!((scaled[0][1] - 1.0 * (1.2 / 1.8)).abs() < 1e-6);
    }

    #[test]
    fn foot_slide_detects_glide() {
        // Foot planted: no slide. Foot gliding at 0.3 m/s: slide.
        let planted = vec![[0.0, 0.02, 0.0]; 10];
        assert_eq!(foot_slide(&planted, 30.0, 0.05), 0.0);
        let gliding: Vec<Vec3> = (0..10).map(|i| [i as f32 * 0.01, 0.02, 0.0]).collect();
        assert!((foot_slide(&gliding, 30.0, 0.05) - 0.3).abs() < 1e-5);
        // Airborne movement is not slide.
        let airborne: Vec<Vec3> = (0..10).map(|i| [i as f32 * 0.01, 0.4, 0.0]).collect();
        assert_eq!(foot_slide(&airborne, 30.0, 0.05), 0.0);
    }

    #[test]
    fn drift_zero_for_exact_retarget() {
        let source = vec![("a".into(), "hips".into()), ("b".into(), "head".into())];
        let target = vec![("x".into(), "head".into()), ("y".into(), "hips".into())];
        let map = build_role_map(&source, &target);
        let sb = vec![QUAT_IDENTITY, QUAT_IDENTITY];
        let sp = vec![
            quat_from_axis_angle([1.0, 0.0, 0.0], 0.3),
            quat_from_axis_angle([0.0, 1.0, 0.0], -0.2),
        ];
        let tb = vec![QUAT_IDENTITY, QUAT_IDENTITY];
        let tp = retarget_pose(&map, &sb, &sp, &tb);
        let report = drift_report(&map, &sb, &sp, &tb, &tp);
        assert!(report.max_angle_deg < 0.01);
        assert_eq!(report.mapped_roles, 2);
    }
}
