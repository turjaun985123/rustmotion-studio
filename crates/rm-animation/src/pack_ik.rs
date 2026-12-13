//! Plan 3 domain D05 (RM-5201..5250) — IK and constraints pack.
//!
//! Pure logic: analytic two-bone IK with pole vector, FABRIK and
//! CCD chain solvers, joint-limit clamping, foot planting against
//! ground-height samples, and a constraint stack (parent / point /
//! orient / aim / scale) with deterministic evaluation order and
//! cycle detection. All solvers are bounded-iteration and report
//! residual error instead of pretending convergence.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];

// ---------- two-bone IK ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TwoBoneSolution {
    pub mid: Vec3,
    pub end: Vec3,
    /// Distance from solved end to target (0 when reachable).
    pub residual: f32,
    pub reachable: bool,
    /// Interior angle at the mid joint, degrees (180 = straight).
    pub mid_angle_deg: f32,
}

/// Analytic two-bone IK. `pole` biases the bend plane; when the
/// pole is degenerate (collinear) a deterministic fallback axis is
/// chosen so results never NaN.
pub fn solve_two_bone(
    root: Vec3,
    len_a: f32,
    len_b: f32,
    target: Vec3,
    pole: Vec3,
) -> TwoBoneSolution {
    let len_a = len_a.max(1e-6);
    let len_b = len_b.max(1e-6);
    let to_target = sub(target, root);
    let dist = len(to_target);
    let max_reach = len_a + len_b;
    let min_reach = (len_a - len_b).abs();
    let reachable = dist <= max_reach && dist >= min_reach;
    let clamped_dist = dist.clamp(min_reach.max(1e-6), max_reach);
    let dir = if dist < 1e-8 {
        [0.0, -1.0, 0.0]
    } else {
        scale(to_target, 1.0 / dist)
    };
    let end = add(root, scale(dir, clamped_dist));
    // Law of cosines: distance from root along dir to mid projection.
    let x = (len_a * len_a - len_b * len_b + clamped_dist * clamped_dist) / (2.0 * clamped_dist);
    let h = (len_a * len_a - x * x).max(0.0).sqrt();
    // Bend direction: component of (pole - root) orthogonal to dir.
    let pole_vec = sub(pole, root);
    let mut bend = sub(pole_vec, scale(dir, dot(pole_vec, dir)));
    if len(bend) < 1e-6 {
        // Deterministic fallback: any axis not parallel to dir.
        let seed = if dir[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        bend = sub(seed, scale(dir, dot(seed, dir)));
    }
    let bend = normalize(bend);
    let mid = add(add(root, scale(dir, x)), scale(bend, h));
    let cos_mid = ((len_a * len_a + len_b * len_b - clamped_dist * clamped_dist)
        / (2.0 * len_a * len_b))
        .clamp(-1.0, 1.0);
    TwoBoneSolution {
        mid,
        end,
        residual: (dist - clamped_dist).abs(),
        reachable,
        mid_angle_deg: cos_mid.acos().to_degrees(),
    }
}

/// Stretch factor when a chain must reach beyond its length
/// (cartoon stretch): 1.0 when reachable, capped by `max_stretch`.
pub fn stretch_factor(len_a: f32, len_b: f32, dist: f32, max_stretch: f32) -> f32 {
    let total = len_a + len_b;
    if total <= 1e-6 || dist <= total {
        1.0
    } else {
        (dist / total).min(max_stretch.max(1.0))
    }
}

// ---------- chain solvers ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChainSolution {
    pub positions: Vec<Vec3>,
    pub residual: f32,
    pub iterations: usize,
    pub converged: bool,
}

fn segment_lengths(positions: &[Vec3]) -> Vec<f32> {
    positions
        .windows(2)
        .map(|w| len(sub(w[1], w[0])).max(1e-6))
        .collect()
}

/// FABRIK: forward/backward reaching, segment lengths preserved.
/// Root stays fixed. Bounded iterations, residual reported.
pub fn solve_fabrik(
    positions: &[Vec3],
    target: Vec3,
    max_iterations: usize,
    tolerance: f32,
) -> ChainSolution {
    if positions.len() < 2 {
        return ChainSolution {
            positions: positions.to_vec(),
            residual: positions
                .first()
                .map(|p| len(sub(target, *p)))
                .unwrap_or(0.0),
            iterations: 0,
            converged: false,
        };
    }
    let lengths = segment_lengths(positions);
    let total: f32 = lengths.iter().sum();
    let root = positions[0];
    let mut pts = positions.to_vec();
    if len(sub(target, root)) > total {
        // Unreachable: stretch straight toward target.
        let dir = normalize(sub(target, root));
        let mut acc = root;
        for i in 1..pts.len() {
            acc = add(acc, scale(dir, lengths[i - 1]));
            pts[i] = acc;
        }
        return ChainSolution {
            residual: len(sub(target, *pts.last().unwrap())),
            positions: pts,
            iterations: 0,
            converged: false,
        };
    }
    let mut iterations = 0;
    let mut residual = len(sub(target, *pts.last().unwrap()));
    for it in 0..max_iterations.max(1) {
        iterations = it + 1;
        // Backward: end to target.
        let last = pts.len() - 1;
        pts[last] = target;
        for i in (0..last).rev() {
            let dir = normalize(sub(pts[i], pts[i + 1]));
            pts[i] = add(pts[i + 1], scale(dir, lengths[i]));
        }
        // Forward: root fixed.
        pts[0] = root;
        for i in 1..pts.len() {
            let dir = normalize(sub(pts[i], pts[i - 1]));
            pts[i] = add(pts[i - 1], scale(dir, lengths[i - 1]));
        }
        residual = len(sub(target, *pts.last().unwrap()));
        if residual <= tolerance {
            break;
        }
    }
    ChainSolution {
        positions: pts,
        residual,
        iterations,
        converged: residual <= tolerance,
    }
}

/// CCD: rotate each joint (tip to root) toward the target in the
/// plane spanned by joint->end and joint->target. Positions only;
/// callers derive rotations from segment directions.
pub fn solve_ccd(
    positions: &[Vec3],
    target: Vec3,
    max_iterations: usize,
    tolerance: f32,
) -> ChainSolution {
    if positions.len() < 2 {
        return ChainSolution {
            positions: positions.to_vec(),
            residual: positions
                .first()
                .map(|p| len(sub(target, *p)))
                .unwrap_or(0.0),
            iterations: 0,
            converged: false,
        };
    }
    let mut pts = positions.to_vec();
    let mut iterations = 0;
    let mut residual = len(sub(target, *pts.last().unwrap()));
    for it in 0..max_iterations.max(1) {
        iterations = it + 1;
        for joint in (0..pts.len() - 1).rev() {
            let end = *pts.last().unwrap();
            let to_end = sub(end, pts[joint]);
            let to_target = sub(target, pts[joint]);
            if len(to_end) < 1e-8 || len(to_target) < 1e-8 {
                continue;
            }
            let axis = cross(normalize(to_end), normalize(to_target));
            if len(axis) < 1e-8 {
                continue;
            }
            let angle = angle_between(to_end, to_target);
            let q = quat_from_axis_angle(normalize(axis), angle);
            let pivot = pts[joint];
            for p in pts.iter_mut().skip(joint + 1) {
                *p = add(pivot, quat_rotate(q, sub(*p, pivot)));
            }
        }
        residual = len(sub(target, *pts.last().unwrap()));
        if residual <= tolerance {
            break;
        }
    }
    ChainSolution {
        positions: pts,
        residual,
        iterations,
        converged: residual <= tolerance,
    }
}

// ---------- joint limits ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct JointLimit {
    pub min_deg: f32,
    pub max_deg: f32,
}

impl JointLimit {
    pub fn clamp_angle(&self, angle_deg: f32) -> f32 {
        angle_deg.clamp(
            self.min_deg.min(self.max_deg),
            self.max_deg.max(self.min_deg),
        )
    }
    pub fn violated_by(&self, angle_deg: f32) -> f32 {
        let clamped = self.clamp_angle(angle_deg);
        (angle_deg - clamped).abs()
    }
}

/// Knee/elbow hinge limits as a preset (interior angle).
pub fn hinge_limit(kind: &str) -> JointLimit {
    match kind {
        "knee" => JointLimit {
            min_deg: 5.0,
            max_deg: 175.0,
        },
        "elbow" => JointLimit {
            min_deg: 10.0,
            max_deg: 175.0,
        },
        "ankle" => JointLimit {
            min_deg: 60.0,
            max_deg: 140.0,
        },
        _ => JointLimit {
            min_deg: 0.0,
            max_deg: 180.0,
        },
    }
}

// ---------- foot planting ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FootPlant {
    pub position: Vec3,
    /// Ground normal tilt to align the foot, degrees about X/Z.
    pub pitch_deg: f32,
    pub roll_deg: f32,
    pub planted: bool,
}

/// Plant a foot: if the animated foot is within `plant_band` of the
/// ground height at (x,z), snap Y to ground and report alignment
/// from ground normal. `ground_height`/`ground_normal` are sampled
/// by the caller (terrain data stays outside this pack).
pub fn plant_foot(
    animated: Vec3,
    ground_height: f32,
    ground_normal: Vec3,
    plant_band: f32,
) -> FootPlant {
    let n = normalize(ground_normal);
    let pitch = n[2].atan2(n[1]).to_degrees();
    let roll = (-n[0]).atan2(n[1]).to_degrees();
    if animated[1] - ground_height <= plant_band {
        FootPlant {
            position: [animated[0], ground_height, animated[2]],
            pitch_deg: pitch,
            roll_deg: roll,
            planted: true,
        }
    } else {
        FootPlant {
            position: animated,
            pitch_deg: 0.0,
            roll_deg: 0.0,
            planted: false,
        }
    }
}

/// Pelvis height adjustment so both feet can plant: lower the hips
/// by the larger leg over-extension, capped.
pub fn pelvis_drop(
    hip_height: f32,
    leg_length: f32,
    ground_l: f32,
    ground_r: f32,
    max_drop: f32,
) -> f32 {
    let need_l = (hip_height - ground_l) - leg_length;
    let need_r = (hip_height - ground_r) - leg_length;
    need_l.max(need_r).clamp(0.0, max_drop.max(0.0))
}

// ---------- constraints ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstraintKind {
    Parent,
    Point,
    Orient,
    Aim,
    Scale,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackConstraint {
    pub id: String,
    pub kind: ConstraintKind,
    pub driven: String,
    pub driver: String,
    pub weight: f32,
    pub offset_pos: Vec3,
    pub offset_rot: Quat,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NodeTransform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for NodeTransform {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

/// Evaluation order: topological by driver->driven dependency.
/// Returns Err(cycle members) when constraints form a cycle —
/// reported, never silently broken.
pub fn constraint_order(constraints: &[PackConstraint]) -> Result<Vec<usize>, Vec<String>> {
    let n = constraints.len();
    let mut order = Vec::with_capacity(n);
    let mut state = vec![0u8; n]; // 0 unvisited, 1 in-stack, 2 done
    fn visit(
        i: usize,
        constraints: &[PackConstraint],
        state: &mut [u8],
        order: &mut Vec<usize>,
        cycle: &mut Vec<String>,
    ) -> bool {
        state[i] = 1;
        // Dependencies: constraints driving this constraint's driver.
        for (j, other) in constraints.iter().enumerate() {
            if other.driven == constraints[i].driver {
                if state[j] == 1 {
                    cycle.push(constraints[j].id.clone());
                    cycle.push(constraints[i].id.clone());
                    return false;
                }
                if state[j] == 0 && !visit(j, constraints, state, order, cycle) {
                    return false;
                }
            }
        }
        state[i] = 2;
        order.push(i);
        true
    }
    for i in 0..n {
        if state[i] == 0 {
            let mut cycle = Vec::new();
            if !visit(i, constraints, &mut state, &mut order, &mut cycle) {
                cycle.sort();
                cycle.dedup();
                return Err(cycle);
            }
        }
    }
    Ok(order)
}

/// Evaluate constraints over node transforms (world space).
/// Weighted blend toward the constrained value; multiple
/// constraints on one node apply in stack order.
pub fn evaluate_constraints(
    constraints: &[PackConstraint],
    nodes: &mut BTreeMap<String, NodeTransform>,
) -> Result<(), Vec<String>> {
    let order = constraint_order(constraints)?;
    for &i in &order {
        let c = &constraints[i];
        let Some(driver) = nodes.get(&c.driver).copied() else {
            continue;
        };
        let Some(driven) = nodes.get(&c.driven).copied() else {
            continue;
        };
        let w = c.weight.clamp(0.0, 1.0);
        let mut out = driven;
        match c.kind {
            ConstraintKind::Parent => {
                let target_pos = add(driver.position, quat_rotate(driver.rotation, c.offset_pos));
                out.position = lerp3(driven.position, target_pos, w);
                let target_rot = quat_mul(driver.rotation, c.offset_rot);
                out.rotation = slerp(driven.rotation, target_rot, w);
            }
            ConstraintKind::Point => {
                let target_pos = add(driver.position, c.offset_pos);
                out.position = lerp3(driven.position, target_pos, w);
            }
            ConstraintKind::Orient => {
                let target_rot = quat_mul(driver.rotation, c.offset_rot);
                out.rotation = slerp(driven.rotation, target_rot, w);
            }
            ConstraintKind::Aim => {
                let dir = sub(driver.position, driven.position);
                if len(dir) > 1e-8 {
                    // Aim +Z at driver, world Y up (documented axis).
                    let target_rot = quat_look_at(normalize(dir), [0.0, 1.0, 0.0]);
                    let target_rot = quat_mul(target_rot, c.offset_rot);
                    out.rotation = slerp(driven.rotation, target_rot, w);
                }
            }
            ConstraintKind::Scale => {
                out.scale = lerp3(driven.scale, driver.scale, w);
            }
        }
        nodes.insert(c.driven.clone(), out);
    }
    Ok(())
}

/// Quaternion rotating +Z to `forward` with `up` hint.
pub fn quat_look_at(forward: Vec3, up: Vec3) -> Quat {
    let z = normalize(forward);
    let mut x = cross(up, z);
    if len(x) < 1e-8 {
        x = cross([1.0, 0.0, 0.0], z);
    }
    let x = normalize(x);
    let y = cross(z, x);
    // Rotation matrix columns x,y,z -> quaternion (standard branch).
    let (m00, m01, m02) = (x[0], y[0], z[0]);
    let (m10, m11, m12) = (x[1], y[1], z[1]);
    let (m20, m21, m22) = (x[2], y[2], z[2]);
    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    }
}

// --- math helpers ---

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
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
        [0.0, 0.0, 0.0]
    } else {
        scale(a, 1.0 / l)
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
    let d = dot(normalize(a), normalize(b)).clamp(-1.0, 1.0);
    d.acos()
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn quat_normalize(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l < 1e-8 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    }
}
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let cx = y * v[2] - z * v[1] + w * v[0];
    let cy = z * v[0] - x * v[2] + w * v[1];
    let cz = x * v[1] - y * v[0] + w * v[2];
    [
        v[0] + 2.0 * (y * cz - z * cy),
        v[1] + 2.0 * (z * cx - x * cz),
        v[2] + 2.0 * (x * cy - y * cx),
    ]
}
pub fn quat_from_axis_angle(axis: Vec3, radians: f32) -> Quat {
    let s = (radians / 2.0).sin();
    [axis[0] * s, axis[1] * s, axis[2] * s, (radians / 2.0).cos()]
}
pub fn slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let a = quat_normalize(a);
    let mut b = quat_normalize(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
    }
    if dot > 0.9995 {
        return quat_normalize([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bone_reaches_and_bends_toward_pole() {
        let sol = solve_two_bone([0.0, 1.0, 0.0], 0.4, 0.4, [0.0, 0.4, 0.3], [0.0, 0.7, 1.0]);
        assert!(sol.reachable);
        assert!(sol.residual < 1e-6);
        assert!((len(sub(sol.mid, [0.0, 1.0, 0.0])) - 0.4).abs() < 1e-5);
        assert!((len(sub(sol.end, sol.mid)) - 0.4).abs() < 1e-5);
        // Knee pushed toward +Z pole.
        assert!(sol.mid[2] > 0.15);
    }

    #[test]
    fn two_bone_unreachable_reports_residual() {
        let sol = solve_two_bone([0.0; 3], 0.4, 0.4, [0.0, -2.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(!sol.reachable);
        assert!((sol.residual - 1.2).abs() < 1e-5);
        assert!((sol.end[1] + 0.8).abs() < 1e-5);
        assert_eq!(stretch_factor(0.4, 0.4, 2.0, 1.5), 1.5);
        assert_eq!(stretch_factor(0.4, 0.4, 0.5, 1.5), 1.0);
    }

    #[test]
    fn fabrik_and_ccd_converge() {
        let chain = vec![
            [0.0, 0.0, 0.0],
            [0.3, 0.0, 0.0],
            [0.6, 0.0, 0.0],
            [0.9, 0.0, 0.0],
        ];
        let fabrik = solve_fabrik(&chain, [0.4, 0.5, 0.0], 32, 1e-4);
        assert!(fabrik.converged, "residual {}", fabrik.residual);
        assert_eq!(fabrik.positions[0], [0.0, 0.0, 0.0]);
        let ccd = solve_ccd(&chain, [0.4, 0.5, 0.0], 64, 1e-3);
        assert!(ccd.converged, "residual {}", ccd.residual);
        // Segment lengths preserved by both.
        for sol in [&fabrik, &ccd] {
            for w in sol.positions.windows(2) {
                assert!((len(sub(w[1], w[0])) - 0.3).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn foot_plant_and_pelvis_drop() {
        let planted = plant_foot([0.1, 0.03, 0.0], 0.0, [0.0, 1.0, 0.0], 0.05);
        assert!(planted.planted);
        assert_eq!(planted.position[1], 0.0);
        let airborne = plant_foot([0.1, 0.4, 0.0], 0.0, [0.0, 1.0, 0.0], 0.05);
        assert!(!airborne.planted);
        // Hip at 0.95, leg 0.85, ground 0 -> drop 0.10.
        assert!((pelvis_drop(0.95, 0.85, 0.0, 0.0, 0.3) - 0.10).abs() < 1e-6);
        assert_eq!(pelvis_drop(0.8, 0.85, 0.0, 0.0, 0.3), 0.0);
    }

    #[test]
    fn constraints_order_cycle_and_evaluate() {
        let c1 = PackConstraint {
            id: "c1".into(),
            kind: ConstraintKind::Point,
            driven: "hand".into(),
            driver: "prop".into(),
            weight: 1.0,
            offset_pos: [0.0; 3],
            offset_rot: [0.0, 0.0, 0.0, 1.0],
        };
        let c2 = PackConstraint {
            id: "c2".into(),
            kind: ConstraintKind::Point,
            driven: "prop".into(),
            driver: "hand".into(),
            weight: 1.0,
            offset_pos: [0.0; 3],
            offset_rot: [0.0, 0.0, 0.0, 1.0],
        };
        assert!(constraint_order(&[c1.clone(), c2]).is_err());
        let mut nodes: BTreeMap<String, NodeTransform> = BTreeMap::new();
        nodes.insert(
            "prop".into(),
            NodeTransform {
                position: [1.0, 2.0, 3.0],
                ..Default::default()
            },
        );
        nodes.insert("hand".into(), NodeTransform::default());
        evaluate_constraints(&[c1], &mut nodes).unwrap();
        assert_eq!(nodes["hand"].position, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn aim_and_limits() {
        let q = quat_look_at([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let fwd = quat_rotate(q, [0.0, 0.0, 1.0]);
        assert!((fwd[0] - 1.0).abs() < 1e-5);
        let knee = hinge_limit("knee");
        assert_eq!(knee.clamp_angle(200.0), 175.0);
        assert_eq!(knee.violated_by(200.0), 25.0);
    }
}
