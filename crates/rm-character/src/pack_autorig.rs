//! Plan 3 domain D04 (RM-5151..5200) — auto-rigging pack.
//!
//! Pure logic: fit a humanoid skeleton to mesh bounds / landmarks,
//! score confidence per joint, emit repair guidance instead of
//! silently guessing, check symmetry, and seed skin weights by
//! distance falloff. Deterministic; no mesh I/O here (callers pass
//! bounds and vertex positions as data).

use serde::{Deserialize, Serialize};

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeshBounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl MeshBounds {
    pub fn size(&self) -> Vec3 {
        [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ]
    }
    pub fn height(&self) -> f32 {
        self.size()[1]
    }
    pub fn centre(&self) -> Vec3 {
        [
            (self.min[0] + self.max[0]) / 2.0,
            (self.min[1] + self.max[1]) / 2.0,
            (self.min[2] + self.max[2]) / 2.0,
        ]
    }
    pub fn is_valid(&self) -> bool {
        self.min
            .iter()
            .chain(self.max.iter())
            .all(|c| c.is_finite())
            && self.size().iter().all(|s| *s > 0.0)
    }
}

/// Optional author-supplied landmarks (world positions). Any subset
/// may be present; missing ones fall back to proportion estimates
/// with lower confidence.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Landmarks {
    pub head_top: Option<Vec3>,
    pub chin: Option<Vec3>,
    pub shoulder_l: Option<Vec3>,
    pub shoulder_r: Option<Vec3>,
    pub wrist_l: Option<Vec3>,
    pub wrist_r: Option<Vec3>,
    pub hip_l: Option<Vec3>,
    pub hip_r: Option<Vec3>,
    pub ankle_l: Option<Vec3>,
    pub ankle_r: Option<Vec3>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FittedJoint {
    pub role: String,
    pub position: Vec3,
    /// 0..1. Landmark-backed joints score high; proportion guesses
    /// on unusual bounds score low and produce repair guidance.
    pub confidence: f32,
    pub source: JointSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JointSource {
    Landmark,
    Proportion,
    Interpolated,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoRigReport {
    pub joints: Vec<FittedJoint>,
    pub overall_confidence: f32,
    /// Human-readable repair guidance, deterministic order.
    pub guidance: Vec<String>,
    pub symmetry_error: f32,
    pub accepted: bool,
}

/// Classic 7.5-head proportions as fractions of total height,
/// measured from the ground (min Y).
fn proportion_y(role: &str) -> Option<f32> {
    Some(match role {
        "ankle" => 0.04,
        "knee" => 0.28,
        "hip" => 0.53,
        "waist" => 0.60,
        "chest" => 0.72,
        "shoulder" => 0.82,
        "neck" => 0.87,
        "chin" => 0.93,
        "head_top" => 1.0,
        "wrist_tpose" => 0.82,
        "elbow_tpose" => 0.82,
        _ => return None,
    })
}

/// Fit humanoid joints. Assumes Y-up, character roughly centred on
/// X, arms in T-pose or A-pose (detected from width/height ratio).
pub fn fit_humanoid(bounds: &MeshBounds, landmarks: &Landmarks) -> AutoRigReport {
    let mut guidance = Vec::new();
    if !bounds.is_valid() {
        return AutoRigReport {
            joints: Vec::new(),
            overall_confidence: 0.0,
            guidance: vec!["mesh bounds are empty or non-finite; fix the mesh first".into()],
            symmetry_error: 0.0,
            accepted: false,
        };
    }
    let size = bounds.size();
    let height = size[1];
    let ground = bounds.min[1];
    let cx = bounds.centre()[0];
    let cz = bounds.centre()[2];
    let width_ratio = size[0] / height;
    // T-pose arms span ~ height; A-pose/arms-down is much narrower.
    let t_pose = width_ratio > 0.75;
    if !t_pose {
        guidance.push(
            "arms do not look T-posed (width/height < 0.75); wrist/elbow estimates are low-confidence — supply wrist landmarks".into(),
        );
    }
    if size[2] / height > 0.45 {
        guidance.push(
            "mesh is deep relative to height; check the character faces +Z and is not lying down"
                .into(),
        );
    }

    let y = |role: &str| ground + proportion_y(role).unwrap_or(0.5) * height;
    let mut joints: Vec<FittedJoint> = Vec::new();
    let mut push = |role: &str, position: Vec3, confidence: f32, source: JointSource| {
        joints.push(FittedJoint {
            role: role.to_string(),
            position,
            confidence: confidence.clamp(0.0, 1.0),
            source,
        });
    };

    // Centre chain.
    push("hips", [cx, y("hip"), cz], 0.85, JointSource::Proportion);
    push("spine", [cx, y("waist"), cz], 0.8, JointSource::Proportion);
    push("chest", [cx, y("chest"), cz], 0.8, JointSource::Proportion);
    push("neck", [cx, y("neck"), cz], 0.75, JointSource::Proportion);
    match landmarks.chin {
        Some(p) => push("head", p, 0.98, JointSource::Landmark),
        None => push(
            "head",
            [cx, y("chin"), cz],
            if landmarks.head_top.is_some() {
                0.9
            } else {
                0.7
            },
            JointSource::Proportion,
        ),
    }

    // Sides. Shoulder width ~0.23*height total, hips ~0.11*height.
    let shoulder_half = 0.115 * height;
    let hip_half = 0.055 * height;
    for (side, sign) in [("l", 1.0f32), ("r", -1.0f32)] {
        let shoulder_lm = if side == "l" {
            landmarks.shoulder_l
        } else {
            landmarks.shoulder_r
        };
        let wrist_lm = if side == "l" {
            landmarks.wrist_l
        } else {
            landmarks.wrist_r
        };
        let hip_lm = if side == "l" {
            landmarks.hip_l
        } else {
            landmarks.hip_r
        };
        let ankle_lm = if side == "l" {
            landmarks.ankle_l
        } else {
            landmarks.ankle_r
        };

        let shoulder = shoulder_lm.unwrap_or([cx + sign * shoulder_half, y("shoulder"), cz]);
        push(
            &format!("upper_arm_{side}"),
            shoulder,
            if shoulder_lm.is_some() { 0.98 } else { 0.75 },
            if shoulder_lm.is_some() {
                JointSource::Landmark
            } else {
                JointSource::Proportion
            },
        );
        let wrist = wrist_lm.unwrap_or(if t_pose {
            [
                bounds.centre()[0] + sign * size[0] / 2.0 * 0.92,
                y("wrist_tpose"),
                cz,
            ]
        } else {
            [cx + sign * shoulder_half * 1.6, y("hip"), cz]
        });
        push(
            &format!("hand_{side}"),
            wrist,
            if wrist_lm.is_some() {
                0.98
            } else if t_pose {
                0.8
            } else {
                0.4
            },
            if wrist_lm.is_some() {
                JointSource::Landmark
            } else {
                JointSource::Proportion
            },
        );
        let elbow = midpoint(shoulder, wrist);
        push(
            &format!("forearm_{side}"),
            elbow,
            0.7,
            JointSource::Interpolated,
        );

        let hip = hip_lm.unwrap_or([cx + sign * hip_half, y("hip"), cz]);
        push(
            &format!("thigh_{side}"),
            hip,
            if hip_lm.is_some() { 0.98 } else { 0.8 },
            if hip_lm.is_some() {
                JointSource::Landmark
            } else {
                JointSource::Proportion
            },
        );
        let ankle = ankle_lm.unwrap_or([cx + sign * hip_half, y("ankle"), cz]);
        push(
            &format!("foot_{side}"),
            ankle,
            if ankle_lm.is_some() { 0.98 } else { 0.75 },
            if ankle_lm.is_some() {
                JointSource::Landmark
            } else {
                JointSource::Proportion
            },
        );
        push(
            &format!("shin_{side}"),
            midpoint(hip, ankle),
            0.75,
            JointSource::Interpolated,
        );
    }

    let symmetry_error = symmetry_error(&joints, cx);
    if symmetry_error > 0.03 * height {
        guidance.push(format!(
            "left/right joints are asymmetric by {symmetry_error:.3} units; check landmarks or mesh pose"
        ));
    }
    let low: Vec<&str> = joints
        .iter()
        .filter(|j| j.confidence < 0.6)
        .map(|j| j.role.as_str())
        .collect();
    if !low.is_empty() {
        guidance.push(format!(
            "low-confidence joints need manual placement or landmarks: {}",
            low.join(", ")
        ));
    }
    let overall = if joints.is_empty() {
        0.0
    } else {
        joints.iter().map(|j| j.confidence).sum::<f32>() / joints.len() as f32
    };
    AutoRigReport {
        accepted: overall >= 0.7 && symmetry_error <= 0.05 * height,
        joints,
        overall_confidence: overall,
        guidance,
        symmetry_error,
    }
}

fn midpoint(a: Vec3, b: Vec3) -> Vec3 {
    [
        (a[0] + b[0]) / 2.0,
        (a[1] + b[1]) / 2.0,
        (a[2] + b[2]) / 2.0,
    ]
}

/// Mean |mirror distance| between _l/_r joint pairs about x = cx.
pub fn symmetry_error(joints: &[FittedJoint], cx: f32) -> f32 {
    let mut total = 0.0;
    let mut pairs = 0;
    for j in joints {
        if let Some(stem) = j.role.strip_suffix("_l") {
            let mirror_role = format!("{stem}_r");
            if let Some(m) = joints.iter().find(|k| k.role == mirror_role) {
                let dx = (2.0 * cx - j.position[0]) - m.position[0];
                let dy = j.position[1] - m.position[1];
                let dz = j.position[2] - m.position[2];
                total += (dx * dx + dy * dy + dz * dz).sqrt();
                pairs += 1;
            }
        }
    }
    if pairs == 0 {
        0.0
    } else {
        total / pairs as f32
    }
}

/// Seed skin weights: for each vertex, weight per joint segment
/// (joint -> child joint) by inverse distance with falloff power,
/// keeping the top `max_influences`, normalized. Segments are
/// (bone_index, start, end). Returns (bone, weight) lists.
pub fn seed_weights(
    vertices: &[Vec3],
    segments: &[(u32, Vec3, Vec3)],
    falloff_power: f32,
    max_influences: usize,
) -> Vec<Vec<(u32, f32)>> {
    vertices
        .iter()
        .map(|v| {
            let mut scored: Vec<(u32, f32)> = segments
                .iter()
                .map(|(bone, a, b)| {
                    let d = point_segment_distance(*v, *a, *b).max(1e-4);
                    (*bone, 1.0 / d.powf(falloff_power.max(0.5)))
                })
                .collect();
            scored.sort_by(|a, b| {
                b.1.partial_cmp(&a.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.0.cmp(&b.0))
            });
            scored.truncate(max_influences.max(1));
            let total: f32 = scored.iter().map(|s| s.1).sum();
            if total > 0.0 {
                for s in &mut scored {
                    s.1 /= total;
                }
            }
            scored
        })
        .collect()
}

pub fn point_segment_distance(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if len2 < 1e-12 {
        0.0
    } else {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / len2).clamp(0.0, 1.0)
    };
    let closest = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    let d = [p[0] - closest[0], p[1] - closest[1], p[2] - closest[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tpose_bounds() -> MeshBounds {
        MeshBounds {
            min: [-0.85, 0.0, -0.15],
            max: [0.85, 1.75, 0.15],
        }
    }

    #[test]
    fn tpose_fit_accepted_and_symmetric() {
        let report = fit_humanoid(&tpose_bounds(), &Landmarks::default());
        assert!(report.accepted, "guidance: {:?}", report.guidance);
        assert!(report.symmetry_error < 1e-5);
        assert!(report.joints.iter().any(|j| j.role == "head"));
        let head = report.joints.iter().find(|j| j.role == "head").unwrap();
        assert!((head.position[1] - 0.93 * 1.75).abs() < 1e-4);
    }

    #[test]
    fn narrow_bounds_lower_wrist_confidence_with_guidance() {
        let bounds = MeshBounds {
            min: [-0.25, 0.0, -0.15],
            max: [0.25, 1.75, 0.15],
        };
        let report = fit_humanoid(&bounds, &Landmarks::default());
        let hand = report.joints.iter().find(|j| j.role == "hand_l").unwrap();
        assert!(hand.confidence < 0.6);
        assert!(report.guidance.iter().any(|g| g.contains("T-posed")));
    }

    #[test]
    fn landmarks_raise_confidence() {
        let landmarks = Landmarks {
            wrist_l: Some([0.8, 1.4, 0.0]),
            wrist_r: Some([-0.8, 1.4, 0.0]),
            ..Default::default()
        };
        let report = fit_humanoid(&tpose_bounds(), &landmarks);
        let hand = report.joints.iter().find(|j| j.role == "hand_l").unwrap();
        assert_eq!(hand.source, JointSource::Landmark);
        assert!(hand.confidence > 0.95);
    }

    #[test]
    fn invalid_bounds_rejected_not_guessed() {
        let bounds = MeshBounds {
            min: [0.0, 0.0, 0.0],
            max: [0.0, 0.0, 0.0],
        };
        let report = fit_humanoid(&bounds, &Landmarks::default());
        assert!(!report.accepted);
        assert!(report.joints.is_empty());
    }

    #[test]
    fn seed_weights_nearest_segment_wins() {
        let segments = vec![
            (0u32, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            (1u32, [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        ];
        let weights = seed_weights(&[[0.05, 0.5, 0.0], [0.95, 0.5, 0.0]], &segments, 2.0, 2);
        assert_eq!(weights[0][0].0, 0);
        assert!(weights[0][0].1 > 0.9);
        assert_eq!(weights[1][0].0, 1);
        let sum: f32 = weights[0].iter().map(|w| w.1).sum();
        assert!((sum - 1.0).abs() < 1e-6);
    }
}
