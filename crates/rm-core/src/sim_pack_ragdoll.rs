//! Plan 3 domain D15/D16 bridge — ragdoll pack.
//!
//! Pure logic: ragdoll construction from a bone list (roles,
//! lengths, masses), joint limit enforcement on bone directions,
//! animated<->ragdoll blend weights with recovery (get-up), and
//! activation checks (impact threshold). Solver integration lives
//! with the rigid-body pack; this module owns the character side.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagdollBone {
    pub role: String,
    pub parent: Option<usize>,
    pub length: f32,
    pub radius: f32,
    pub mass: f32,
    /// Cone limit around rest direction, degrees.
    pub cone_limit_deg: f32,
    /// Hinge range for knees/elbows, degrees (min, max) of bend.
    pub hinge_range_deg: Option<(f32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackRagdoll {
    pub bones: Vec<RagdollBone>,
    pub total_mass: f32,
}

/// Mass distribution fractions for a humanoid (sum ~1).
fn mass_fraction(role: &str) -> f32 {
    match role {
        "hips" => 0.14,
        "spine" => 0.10,
        "chest" => 0.16,
        "neck" => 0.02,
        "head" => 0.07,
        r if r.starts_with("upper_arm") => 0.027,
        r if r.starts_with("forearm") => 0.016,
        r if r.starts_with("hand") => 0.006,
        r if r.starts_with("thigh") => 0.10,
        r if r.starts_with("shin") => 0.045,
        r if r.starts_with("foot") => 0.014,
        _ => 0.01,
    }
}

fn cone_limit(role: &str) -> f32 {
    match role {
        "head" | "neck" => 45.0,
        r if r.starts_with("thigh") => 70.0,
        r if r.starts_with("upper_arm") => 90.0,
        "spine" | "chest" => 35.0,
        _ => 60.0,
    }
}

fn hinge_range(role: &str) -> Option<(f32, f32)> {
    if role.starts_with("shin") {
        Some((0.0, 140.0)) // knee bends one way
    } else if role.starts_with("forearm") {
        Some((0.0, 150.0)) // elbow
    } else {
        None
    }
}

/// Build a ragdoll from (role, parent, length) bone data.
pub fn build_ragdoll(bones: &[(String, Option<usize>, f32)], total_mass_kg: f32) -> PackRagdoll {
    let fraction_sum: f32 = bones.iter().map(|(role, _, _)| mass_fraction(role)).sum();
    let ragdoll_bones: Vec<RagdollBone> = bones
        .iter()
        .map(|(role, parent, length)| RagdollBone {
            role: role.clone(),
            parent: *parent,
            length: length.max(0.01),
            radius: (length * 0.18).clamp(0.02, 0.16),
            mass: total_mass_kg * mass_fraction(role) / fraction_sum.max(1e-6),
            cone_limit_deg: cone_limit(role),
            hinge_range_deg: hinge_range(role),
        })
        .collect();
    PackRagdoll {
        total_mass: ragdoll_bones.iter().map(|b| b.mass).sum(),
        bones: ragdoll_bones,
    }
}

/// Enforce a cone limit: rotate `direction` toward `rest` until
/// within `limit_deg`. Returns corrected direction.
pub fn clamp_to_cone(direction: Vec3, rest: Vec3, limit_deg: f32) -> Vec3 {
    let d = normalize(direction);
    let r = normalize(rest);
    let angle = angle_between(d, r).to_degrees();
    if angle <= limit_deg {
        return d;
    }
    // Slerp between rest and direction at limit/angle.
    let t = if angle < 1e-6 { 0.0 } else { limit_deg / angle };
    normalize(lerp3(r, d, t))
}

/// Bend angle at a hinge from three joint positions, degrees
/// (0 = straight). Sign from hinge axis orientation.
pub fn hinge_angle(a: Vec3, joint: Vec3, b: Vec3, axis: Vec3) -> f32 {
    let v1 = normalize(sub(a, joint));
    let v2 = normalize(sub(b, joint));
    let angle = angle_between(v1, v2).to_degrees();
    let bend = 180.0 - angle;
    let cross = cross(v1, v2);
    let sign = if dot(cross, normalize(axis)) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    bend * sign
}

pub fn clamp_hinge(angle_deg: f32, range: (f32, f32)) -> f32 {
    angle_deg.clamp(range.0.min(range.1), range.1.max(range.0))
}

// ---------- blend / recovery ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RagdollState {
    Animated,
    Falling,
    Settled,
    Recovering,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagdollBlend {
    pub state: RagdollState,
    /// 0 = fully animated, 1 = fully ragdoll.
    pub weight: f32,
    pub state_time: f32,
    pub blend_in_s: f32,
    pub recover_s: f32,
}

impl Default for RagdollBlend {
    fn default() -> Self {
        Self {
            state: RagdollState::Animated,
            weight: 0.0,
            state_time: 0.0,
            blend_in_s: 0.15,
            recover_s: 0.8,
        }
    }
}

impl RagdollBlend {
    /// Activate on impact if impulse exceeds threshold (scaled by
    /// total mass). Returns true when activation happened.
    pub fn try_activate(&mut self, impulse: f32, total_mass: f32) -> bool {
        let threshold = total_mass.max(1.0) * 0.35;
        if impulse > threshold && self.state == RagdollState::Animated {
            self.state = RagdollState::Falling;
            self.state_time = 0.0;
            true
        } else {
            false
        }
    }

    pub fn start_recovery(&mut self) {
        if self.state == RagdollState::Settled || self.state == RagdollState::Falling {
            self.state = RagdollState::Recovering;
            self.state_time = 0.0;
        }
    }

    /// Advance blend. `mean_speed` is ragdoll body speed for the
    /// settled check.
    pub fn step(&mut self, dt: f32, mean_speed: f32) {
        self.state_time += dt.max(0.0);
        match self.state {
            RagdollState::Animated => {
                self.weight = 0.0;
            }
            RagdollState::Falling => {
                let t = (self.state_time / self.blend_in_s.max(1e-6)).clamp(0.0, 1.0);
                self.weight = t;
                if mean_speed < 0.08 && self.state_time > 0.5 {
                    self.state = RagdollState::Settled;
                    self.state_time = 0.0;
                }
            }
            RagdollState::Settled => {
                self.weight = 1.0;
            }
            RagdollState::Recovering => {
                let t = (self.state_time / self.recover_s.max(1e-6)).clamp(0.0, 1.0);
                // Smoothstep out so get-up has no pop at either end.
                self.weight = 1.0 - t * t * (3.0 - 2.0 * t);
                if t >= 1.0 {
                    self.state = RagdollState::Animated;
                    self.weight = 0.0;
                    self.state_time = 0.0;
                }
            }
        }
    }
}

/// Blend animated and ragdoll joint positions by weight, per role.
pub fn blend_positions(
    animated: &BTreeMap<String, Vec3>,
    ragdoll: &BTreeMap<String, Vec3>,
    weight: f32,
) -> BTreeMap<String, Vec3> {
    let w = weight.clamp(0.0, 1.0);
    animated
        .iter()
        .map(|(role, pos)| {
            let blended = match ragdoll.get(role) {
                Some(r) => lerp3(*pos, *r, w),
                None => *pos,
            };
            (role.clone(), blended)
        })
        .collect()
}

/// Get-up choice: face-up vs face-down from hips orientation
/// (forward vector Y component), naming the recovery clip.
pub fn getup_clip(hips_forward: Vec3) -> &'static str {
    if hips_forward[1] > 0.2 {
        "getup_back"
    } else if hips_forward[1] < -0.2 {
        "getup_front"
    } else {
        "getup_side"
    }
}

// --- math helpers ---

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-8 {
        [0.0, 1.0, 0.0]
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}
pub fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
pub fn angle_between(a: Vec3, b: Vec3) -> f32 {
    dot(normalize(a), normalize(b)).clamp(-1.0, 1.0).acos()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn humanoid_bones() -> Vec<(String, Option<usize>, f32)> {
        vec![
            ("hips".into(), None, 0.2),
            ("spine".into(), Some(0), 0.15),
            ("chest".into(), Some(1), 0.2),
            ("head".into(), Some(2), 0.25),
            ("thigh_l".into(), Some(0), 0.42),
            ("shin_l".into(), Some(4), 0.42),
            ("foot_l".into(), Some(5), 0.15),
            ("upper_arm_l".into(), Some(2), 0.28),
            ("forearm_l".into(), Some(7), 0.26),
            ("hand_l".into(), Some(8), 0.18),
        ]
    }

    #[test]
    fn build_masses_sum_and_limits() {
        let ragdoll = build_ragdoll(&humanoid_bones(), 70.0);
        assert!((ragdoll.total_mass - 70.0).abs() < 0.01);
        let shin = ragdoll.bones.iter().find(|b| b.role == "shin_l").unwrap();
        assert_eq!(shin.hinge_range_deg, Some((0.0, 140.0)));
        let head = ragdoll.bones.iter().find(|b| b.role == "head").unwrap();
        assert_eq!(head.cone_limit_deg, 45.0);
    }

    #[test]
    fn cone_and_hinge_clamps() {
        let clamped = clamp_to_cone([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 30.0);
        let angle = angle_between(clamped, [0.0, 1.0, 0.0]).to_degrees();
        assert!(angle <= 30.5, "{angle}");
        assert_eq!(clamp_hinge(-20.0, (0.0, 140.0)), 0.0);
        // Straight leg: bend 0. Bent 90: bend 90.
        let straight = hinge_angle(
            [0.0, 1.0, 0.0],
            [0.0, 0.5, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert!(straight.abs() < 0.01);
        let bent = hinge_angle(
            [0.0, 1.0, 0.0],
            [0.0, 0.5, 0.0],
            [0.5, 0.5, 0.0],
            [0.0, 0.0, 1.0],
        );
        assert!((bent.abs() - 90.0).abs() < 0.01);
    }

    #[test]
    fn activation_settle_recover_cycle() {
        let mut blend = RagdollBlend::default();
        assert!(!blend.try_activate(1.0, 70.0)); // too weak
        assert!(blend.try_activate(100.0, 70.0));
        for _ in 0..30 {
            blend.step(1.0 / 60.0, 2.0);
        }
        assert_eq!(blend.weight, 1.0);
        assert_eq!(blend.state, RagdollState::Falling);
        for _ in 0..60 {
            blend.step(1.0 / 60.0, 0.01);
        }
        assert_eq!(blend.state, RagdollState::Settled);
        blend.start_recovery();
        for _ in 0..120 {
            blend.step(1.0 / 60.0, 0.0);
        }
        assert_eq!(blend.state, RagdollState::Animated);
        assert_eq!(blend.weight, 0.0);
    }

    #[test]
    fn blend_positions_and_getup() {
        let mut animated = BTreeMap::new();
        animated.insert("head".to_string(), [0.0, 1.6, 0.0]);
        let mut ragdoll = BTreeMap::new();
        ragdoll.insert("head".to_string(), [0.0, 0.2, 0.0]);
        let mid = blend_positions(&animated, &ragdoll, 0.5);
        assert!((mid["head"][1] - 0.9).abs() < 1e-6);
        assert_eq!(getup_clip([0.0, 1.0, 0.0]), "getup_back");
        assert_eq!(getup_clip([0.0, -1.0, 0.0]), "getup_front");
        assert_eq!(getup_clip([1.0, 0.0, 0.0]), "getup_side");
    }
}
