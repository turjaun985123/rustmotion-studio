//! Wave 13 rigging engine & skinning (RM-1351..1400).
//!
//! A versioned, inspectable rig model that lives in the project
//! document (additive `rigs` field; empty in older files, which
//! serialize exactly as before). Bones carry stable IDs, rest and
//! bind transforms, roles, joint limits, and rotation orders.
//! Sockets, constraints, IK chains, pose libraries, facial
//! channels, corrective blend shapes, and spring-bone hooks are
//! authored data evaluated deterministically as a pure function
//! of frame (see `rm-character` for pose application and CPU
//! skinning, and `docs/RIGGING.md` for the full contract).
//!
//! Coordinate convention: right-handed, Y-up, model units of the
//! source asset (glTF import keeps source units; the character
//! placement transform scales to world units). Quaternions are
//! `[x, y, z, w]`. Skin weights are normalized to sum to 1.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// Current rig schema version written by this build.
pub const RIG_SCHEMA_VERSION: u32 = 1;

/// Oldest rig schema version this build migrates from.
pub const RIG_MIN_SCHEMA_VERSION: u32 = 0;

/// Invariants every rig mutation must preserve (RM-1400).
pub const RIG_INVARIANTS: &[&str] = &[
    "bone ids are stable, non-empty, and unique within a rig",
    "the bone hierarchy is acyclic; every parent id resolves",
    "rest and bind transforms are finite; scales are non-zero",
    "skin weights are finite, non-negative, and normalized to sum 1",
    "joint limits satisfy min <= max on every axis",
    "IK chains reference ancestor-ordered bones that exist",
    "constraint graph is acyclic; evaluation order is explicit",
    "pose, socket, facial, corrective, and spring references resolve",
    "evaluation is a pure function of frame: same frame, same pose",
    "rejected rig edits leave project state untouched",
];

fn default_schema_version() -> u32 {
    RIG_SCHEMA_VERSION
}

fn default_one_f32() -> f32 {
    1.0
}

fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

fn default_quat() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}

fn default_up() -> [f32; 3] {
    [0.0, 1.0, 0.0]
}

fn default_max_influences() -> u32 {
    4
}

fn default_iterations() -> u32 {
    16
}

// ---------------------------------------------------------------------
// Small deterministic math (arrays; no renderer dependency).
// ---------------------------------------------------------------------

pub fn v_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn v_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn v_scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn v_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn v_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn v_len(a: [f32; 3]) -> f32 {
    v_dot(a, a).sqrt()
}

pub fn v_norm(a: [f32; 3]) -> [f32; 3] {
    let len = v_len(a);
    if len <= 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        v_scale(a, 1.0 / len)
    }
}

pub fn v_lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub fn quat_norm(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len <= 1e-9 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}

/// `a * b`: applies `b` first, then `a`.
pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    quat_norm(quat_mul_raw(a, b))
}

/// Hamilton product without normalization. Dual-quaternion
/// parts carry translation magnitude and must not be
/// normalized.
pub fn quat_mul_raw(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

pub fn quat_conj(q: [f32; 4]) -> [f32; 4] {
    let q = quat_norm(q);
    [-q[0], -q[1], -q[2], q[3]]
}

pub fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let u = [q[0], q[1], q[2]];
    let t = v_scale(v_cross(u, v), 2.0);
    v_add(v, v_add(v_scale(t, q[3]), v_cross(u, t)))
}

pub fn quat_axis_angle(axis: [f32; 3], radians: f32) -> [f32; 4] {
    let axis = v_norm(axis);
    let half = radians / 2.0;
    let s = half.sin();
    quat_norm([axis[0] * s, axis[1] * s, axis[2] * s, half.cos()])
}

/// Shortest-arc rotation taking unit vector `from` to `to`.
pub fn quat_from_unit_vectors(from: [f32; 3], to: [f32; 3]) -> [f32; 4] {
    let from = v_norm(from);
    let to = v_norm(to);
    let dot = v_dot(from, to).clamp(-1.0, 1.0);
    if dot > 0.999_999 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    if dot < -0.999_999 {
        // Opposite vectors: rotate 180 degrees about any
        // perpendicular axis (deterministic choice).
        let axis = if from[0].abs() < 0.9 {
            v_norm(v_cross(from, [1.0, 0.0, 0.0]))
        } else {
            v_norm(v_cross(from, [0.0, 1.0, 0.0]))
        };
        return quat_axis_angle(axis, std::f32::consts::PI);
    }
    let axis = v_cross(from, to);
    quat_norm([axis[0], axis[1], axis[2], 1.0 + dot])
}

pub fn quat_slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let a = quat_norm(a);
    let mut b = quat_norm(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        return quat_norm([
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

/// Signed angle (radians) of `q` projected onto `axis`.
pub fn quat_angle_around(q: [f32; 4], axis: [f32; 3]) -> f32 {
    let q = quat_norm(q);
    let axis = v_norm(axis);
    let projected = q[0] * axis[0] + q[1] * axis[1] + q[2] * axis[2];
    2.0 * projected.atan2(q[3])
}

/// Column-major 4x4 matrix helpers (glTF layout).
pub fn mat_identity() -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ]
}

pub fn mat_mul(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

pub fn mat_from_trs(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> [f32; 16] {
    let [x, y, z, w] = quat_norm(q);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);
    let r = [
        [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
        [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
        [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
    ];
    let mut m = [0.0f32; 16];
    for col in 0..3 {
        for row in 0..3 {
            m[col * 4 + row] = r[row][col] * s[col];
        }
    }
    m[12] = t[0];
    m[13] = t[1];
    m[14] = t[2];
    m[15] = 1.0;
    m
}

/// Inverse of an affine matrix; `None` when singular.
pub fn mat_inverse(m: [f32; 16]) -> Option<[f32; 16]> {
    // 3x3 adjugate inverse + translation fold.
    let (a, b, c) = (m[0], m[4], m[8]);
    let (d, e, f) = (m[1], m[5], m[9]);
    let (g, h, i) = (m[2], m[6], m[10]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() <= 1e-12 || !det.is_finite() {
        return None;
    }
    let inv_det = 1.0 / det;
    let r = [
        [
            (e * i - f * h) * inv_det,
            (c * h - b * i) * inv_det,
            (b * f - c * e) * inv_det,
        ],
        [
            (f * g - d * i) * inv_det,
            (a * i - c * g) * inv_det,
            (c * d - a * f) * inv_det,
        ],
        [
            (d * h - e * g) * inv_det,
            (b * g - a * h) * inv_det,
            (a * e - b * d) * inv_det,
        ],
    ];
    let t = [m[12], m[13], m[14]];
    let mut out = mat_identity();
    for col in 0..3 {
        for row in 0..3 {
            out[col * 4 + row] = r[row][col];
        }
    }
    for row in 0..3 {
        out[12 + row] = -(r[row][0] * t[0] + r[row][1] * t[1] + r[row][2] * t[2]);
    }
    Some(out)
}

pub fn mat_transform_point(m: [f32; 16], p: [f32; 3]) -> [f32; 3] {
    let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
    let inv_w = if w != 0.0 { 1.0 / w } else { 1.0 };
    [
        (m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]) * inv_w,
        (m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]) * inv_w,
        (m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14]) * inv_w,
    ]
}

pub fn mat_transform_vector(m: [f32; 16], v: [f32; 3]) -> [f32; 3] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2],
    ]
}

/// Decompose an affine matrix into translation, rotation, scale.
/// Negative determinant folds into the X scale (glTF practice).
pub fn mat_decompose(m: [f32; 16]) -> ([f32; 3], [f32; 4], [f32; 3]) {
    let t = [m[12], m[13], m[14]];
    let mut scale = [
        v_len([m[0], m[1], m[2]]),
        v_len([m[4], m[5], m[6]]),
        v_len([m[8], m[9], m[10]]),
    ];
    let det = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9])
        + m[8] * (m[1] * m[6] - m[2] * m[5]);
    if det < 0.0 {
        scale[0] = -scale[0];
    }
    let inv = [
        if scale[0] != 0.0 { 1.0 / scale[0] } else { 0.0 },
        if scale[1] != 0.0 { 1.0 / scale[1] } else { 0.0 },
        if scale[2] != 0.0 { 1.0 / scale[2] } else { 0.0 },
    ];
    let r = [
        [m[0] * inv[0], m[4] * inv[1], m[8] * inv[2]],
        [m[1] * inv[0], m[5] * inv[1], m[9] * inv[2]],
        [m[2] * inv[0], m[6] * inv[1], m[10] * inv[2]],
    ];
    let trace = r[0][0] + r[1][1] + r[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            (r[2][1] - r[1][2]) / s,
            (r[0][2] - r[2][0]) / s,
            (r[1][0] - r[0][1]) / s,
            0.25 * s,
        ]
    } else if r[0][0] > r[1][1] && r[0][0] > r[2][2] {
        let s = (1.0 + r[0][0] - r[1][1] - r[2][2]).sqrt() * 2.0;
        [
            0.25 * s,
            (r[0][1] + r[1][0]) / s,
            (r[0][2] + r[2][0]) / s,
            (r[2][1] - r[1][2]) / s,
        ]
    } else if r[1][1] > r[2][2] {
        let s = (1.0 + r[1][1] - r[0][0] - r[2][2]).sqrt() * 2.0;
        [
            (r[0][1] + r[1][0]) / s,
            0.25 * s,
            (r[1][2] + r[2][1]) / s,
            (r[0][2] - r[2][0]) / s,
        ]
    } else {
        let s = (1.0 + r[2][2] - r[0][0] - r[1][1]).sqrt() * 2.0;
        [
            (r[0][2] + r[2][0]) / s,
            (r[1][2] + r[2][1]) / s,
            0.25 * s,
            (r[1][0] - r[0][1]) / s,
        ]
    };
    (t, quat_norm(q), scale)
}

// ---------------------------------------------------------------------
// Model types (RM-1351).
// ---------------------------------------------------------------------

/// Deformation mode for CPU skinning (RM-1358/RM-1359).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SkinningMode {
    #[default]
    LinearBlend,
    DualQuaternion,
}

/// Euler composition order for authored rotations and joint
/// limits (RM-1361). `Xyz` matches the Wave 12 unified model:
/// intrinsic X, then Y, then Z (`q = qz * qy * qx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RotationOrder {
    #[default]
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}

impl RotationOrder {
    fn axes(self) -> [usize; 3] {
        match self {
            RotationOrder::Xyz => [0, 1, 2],
            RotationOrder::Xzy => [0, 2, 1],
            RotationOrder::Yxz => [1, 0, 2],
            RotationOrder::Yzx => [1, 2, 0],
            RotationOrder::Zxy => [2, 0, 1],
            RotationOrder::Zyx => [2, 1, 0],
        }
    }
}

/// Compose euler degrees `[x, y, z]` in the given order.
pub fn euler_deg_to_quat_order(euler: [f32; 3], order: RotationOrder) -> [f32; 4] {
    let axes = order.axes();
    let mut q = [0.0, 0.0, 0.0, 1.0];
    // Intrinsic application a, then b, then c == q_c * q_b * q_a.
    for &axis in &axes {
        let mut unit = [0.0f32; 3];
        unit[axis] = 1.0;
        let qa = quat_axis_angle(unit, euler[axis].to_radians());
        q = quat_mul(qa, q);
    }
    q
}

/// Decompose a quaternion into euler degrees for the order.
/// Exact closed form for `Xyz`; deterministic Gauss-Newton
/// refinement seeded from it for the other orders (converges
/// for non-gimbal configurations, which joint limits enforce
/// in practice).
pub fn quat_to_euler_deg_order(q: [f32; 4], order: RotationOrder) -> [f32; 3] {
    let seed = rm_animation::quat_to_euler_deg(q);
    if order == RotationOrder::Xyz {
        return seed;
    }
    let mut euler = seed;
    for _ in 0..24 {
        let current = euler_deg_to_quat_order(euler, order);
        // Residual rotation in world space.
        let residual = quat_mul(q, quat_conj(current));
        let angle = 2.0 * residual[3].clamp(-1.0, 1.0).acos();
        if angle < 1e-6 {
            break;
        }
        let axis = v_norm([residual[0], residual[1], residual[2]]);
        let step = v_scale(axis, angle.to_degrees());
        // Distribute the residual over the three euler axes by
        // their current world directions (damped least squares
        // via normal equations on a 3x3 system).
        let axes = order.axes();
        let mut dirs = [[0.0f32; 3]; 3];
        let mut partial = [0.0, 0.0, 0.0, 1.0];
        // World direction of intrinsic axis i is the rotation
        // applied before it in intrinsic order.
        let mut prefix = [0.0, 0.0, 0.0, 1.0];
        for &axis in axes.iter() {
            let mut unit = [0.0f32; 3];
            unit[axis] = 1.0;
            dirs[axis] = quat_rotate(prefix, unit);
            let qa = quat_axis_angle(unit, euler[axis].to_radians());
            prefix = quat_mul(qa, prefix);
            partial = prefix;
        }
        let _ = partial;
        // Solve (J^T J + eps I) delta = J^T step.
        let mut ata = [[0.0f32; 3]; 3];
        let mut atb = [0.0f32; 3];
        for row in 0..3 {
            for col in 0..3 {
                ata[row][col] = v_dot(dirs[row], dirs[col]);
            }
            ata[row][row] += 1e-6;
            atb[row] = v_dot(dirs[row], step);
        }
        if let Some(delta) = solve3(ata, atb) {
            for axis in 0..3 {
                euler[axis] += delta[axis].clamp(-30.0, 30.0);
            }
        } else {
            break;
        }
    }
    euler
}

fn solve3(a: [[f32; 3]; 3], b: [f32; 3]) -> Option<[f32; 3]> {
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det.abs() <= 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let replace = |col: usize| {
        let mut m = a;
        for row in 0..3 {
            m[row][col] = b[row];
        }
        (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
            * inv
    };
    Some([replace(0), replace(1), replace(2)])
}

/// Per-axis joint limits in euler degrees (RM-1361).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct JointLimit {
    #[serde(default = "default_limit_min")]
    pub min_deg: [f32; 3],
    #[serde(default = "default_limit_max")]
    pub max_deg: [f32; 3],
    /// 0 = free, 1 = locked to rest. Applied as a slerp pull
    /// toward rest after clamping.
    #[serde(default)]
    pub stiffness: f32,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_limit_min() -> [f32; 3] {
    [-180.0, -180.0, -180.0]
}

fn default_limit_max() -> [f32; 3] {
    [180.0, 180.0, 180.0]
}

fn default_true() -> bool {
    true
}

impl Default for JointLimit {
    fn default() -> Self {
        JointLimit {
            min_deg: default_limit_min(),
            max_deg: default_limit_max(),
            stiffness: 0.0,
            enabled: true,
        }
    }
}

impl JointLimit {
    pub fn hinge(axis: usize, min_deg: f32, max_deg: f32) -> JointLimit {
        let mut limit = JointLimit::default();
        for i in 0..3 {
            if i != axis {
                limit.min_deg[i] = -5.0;
                limit.max_deg[i] = 5.0;
            }
        }
        limit.min_deg[axis] = min_deg;
        limit.max_deg[axis] = max_deg;
        limit
    }

    /// Clamp a local rotation (relative to rest) into limits.
    /// Returns the clamped rotation and whether it changed.
    pub fn clamp_rotation(
        &self,
        rest: [f32; 4],
        rotation: [f32; 4],
        order: RotationOrder,
    ) -> ([f32; 4], bool) {
        if !self.enabled {
            return (rotation, false);
        }
        let delta = quat_mul(rotation, quat_conj(rest));
        let euler = quat_to_euler_deg_order(delta, order);
        let mut clamped = euler;
        let mut changed = false;
        for axis in 0..3 {
            let value = euler[axis].clamp(self.min_deg[axis], self.max_deg[axis]);
            if (value - euler[axis]).abs() > 1e-4 {
                changed = true;
            }
            clamped[axis] = value;
        }
        let mut out = quat_mul(euler_deg_to_quat_order(clamped, order), rest);
        if self.stiffness > 0.0 {
            out = quat_slerp(out, rest, self.stiffness.clamp(0.0, 1.0));
            changed = true;
        }
        (out, changed)
    }
}

/// One bone/joint of a rig (RM-1351/RM-1352).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    /// Stable ID (unique in the rig; defaults to the name).
    #[serde(default)]
    pub id: String,
    pub name: String,
    /// Parent bone ID; `None` for roots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Local rest transform (parent space).
    #[serde(default)]
    pub rest_translation: [f32; 3],
    #[serde(default = "default_quat")]
    pub rest_rotation: [f32; 4],
    #[serde(default = "default_scale")]
    pub rest_scale: [f32; 3],
    /// World-space bind transform captured at import/authoring.
    #[serde(default)]
    pub bind_translation: [f32; 3],
    #[serde(default = "default_quat")]
    pub bind_rotation: [f32; 4],
    /// Inverse bind matrix (column-major), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inverse_bind: Option<[f32; 16]>,
    /// Distance to the first child in bind pose (0 for leaves,
    /// computed on import/build when left 0).
    #[serde(default)]
    pub length: f32,
    /// Semantic role ("hips", "head", "left_upper_leg", ...);
    /// empty when unmapped. See `detect_role`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<JointLimit>,
    #[serde(default)]
    pub rotation_order: RotationOrder,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl Bone {
    pub fn new(name: &str, parent: Option<&str>, translation: [f32; 3]) -> Bone {
        Bone {
            id: name.to_string(),
            name: name.to_string(),
            parent: parent.map(str::to_string),
            rest_translation: translation,
            rest_rotation: default_quat(),
            rest_scale: default_scale(),
            bind_translation: [0.0; 3],
            bind_rotation: default_quat(),
            inverse_bind: None,
            length: 0.0,
            role: String::new(),
            limits: None,
            rotation_order: RotationOrder::Xyz,
            tags: Vec::new(),
        }
    }

    pub fn rest_matrix(&self) -> [f32; 16] {
        mat_from_trs(self.rest_translation, self.rest_rotation, self.rest_scale)
    }
}

/// Skin binding: which bones deform a mesh (RM-1351).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinBinding {
    pub mesh: String,
    #[serde(default)]
    pub joints: Vec<String>,
    #[serde(default = "default_max_influences")]
    pub max_influences: u32,
}

/// Attachment point on a bone (RM-1373): props, text, UI,
/// effects. `target` names the scene entity attached, if any.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Socket {
    pub id: String,
    pub bone: String,
    #[serde(default)]
    pub translation: [f32; 3],
    #[serde(default)]
    pub rotation_euler_deg: [f32; 3],
    #[serde(default = "default_scale")]
    pub scale: [f32; 3],
    /// "prop" | "text" | "ui" | "effect" | custom.
    #[serde(default)]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// Bone constraint kinds (RM-1362).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RigConstraintKind {
    Parent,
    Point,
    Orient,
    Aim,
    Scale,
}

/// One bone constraint, evaluated in `order` sequence after
/// animation/pose/IK (see evaluation order in docs/RIGGING.md).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigConstraint {
    pub id: String,
    pub kind: RigConstraintKind,
    pub bone: String,
    /// Source bone for parent/point/orient/scale constraints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_bone: Option<String>,
    /// Model-space aim target (aim constraints).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_position: Option<[f32; 3]>,
    /// Aim axis in bone space (default +Z).
    #[serde(default = "default_aim_axis")]
    pub aim_axis: [f32; 3],
    #[serde(default = "default_one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub order: i32,
}

fn default_aim_axis() -> [f32; 3] {
    [0.0, 0.0, 1.0]
}

/// IK solver kinds (RM-1363..1366).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IkKind {
    TwoBone,
    Fabrik,
    Ccd,
    FootPlant,
    HandTarget,
}

/// One keyed IK target position.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TargetKey {
    pub frame: u64,
    pub position: [f32; 3],
}

/// One keyed scalar (IK weight, facial channel, ...).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScalarKey {
    pub frame: u64,
    pub value: f32,
}

pub fn scalar_at(keys: &[ScalarKey], frame: u64, fallback: f32) -> f32 {
    if keys.is_empty() {
        return fallback;
    }
    let mut sorted: Vec<&ScalarKey> = keys.iter().collect();
    sorted.sort_by_key(|k| k.frame);
    if frame <= sorted[0].frame {
        return sorted[0].value;
    }
    if frame >= sorted[sorted.len() - 1].frame {
        return sorted[sorted.len() - 1].value;
    }
    for pair in sorted.windows(2) {
        if frame >= pair[0].frame && frame <= pair[1].frame {
            let span = (pair[1].frame - pair[0].frame).max(1) as f32;
            let t = (frame - pair[0].frame) as f32 / span;
            let t = t * t * (3.0 - 2.0 * t);
            return pair[0].value + (pair[1].value - pair[0].value) * t;
        }
    }
    fallback
}

/// An IK chain over ancestor-ordered bones, root first, end
/// effector last (RM-1363..1366). Targets are model-space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IkChain {
    pub id: String,
    pub kind: IkKind,
    pub bones: Vec<String>,
    #[serde(default)]
    pub target: [f32; 3],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_keys: Vec<TargetKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pole: Option<[f32; 3]>,
    /// IK/FK blend weight (0 = pure FK, 1 = pure IK).
    #[serde(default = "default_one_f32")]
    pub weight: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weight_keys: Vec<ScalarKey>,
    /// Maximum stretch factor over rest chain length (>= 1;
    /// 1 = rigid). Two-bone chains only.
    #[serde(default = "default_one_f32")]
    pub stretch_limit: f32,
    /// Iteration budget for FABRIK/CCD (RM-1364).
    #[serde(default = "default_iterations")]
    pub iterations: u32,
    /// Foot planting: ground height in model space; the target
    /// Y is clamped to `ground_height + foot_offset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground_height: Option<f32>,
    #[serde(default = "default_up")]
    pub ground_normal: [f32; 3],
    #[serde(default)]
    pub foot_offset: f32,
    /// Hand targets: named grip pose from the pose library.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grip_pose: Option<String>,
}

impl IkChain {
    pub fn target_at(&self, frame: u64) -> [f32; 3] {
        if self.target_keys.is_empty() {
            return self.target;
        }
        let mut sorted: Vec<&TargetKey> = self.target_keys.iter().collect();
        sorted.sort_by_key(|k| k.frame);
        if frame <= sorted[0].frame {
            return sorted[0].position;
        }
        if frame >= sorted[sorted.len() - 1].frame {
            return sorted[sorted.len() - 1].position;
        }
        for pair in sorted.windows(2) {
            if frame >= pair[0].frame && frame <= pair[1].frame {
                let span = (pair[1].frame - pair[0].frame).max(1) as f32;
                let t = (frame - pair[0].frame) as f32 / span;
                let t = t * t * (3.0 - 2.0 * t);
                return v_lerp(pair[0].position, pair[1].position, t);
            }
        }
        self.target
    }

    pub fn weight_at(&self, frame: u64) -> f32 {
        scalar_at(&self.weight_keys, frame, self.weight).clamp(0.0, 1.0)
    }
}

/// One bone entry of a library pose. Rotations are euler
/// degrees relative to rest, in the bone's rotation order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoseBone {
    pub bone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_euler_deg: Option<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<[f32; 3]>,
}

/// A named facial/morph channel value inside a pose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelValue {
    pub name: String,
    pub value: f32,
}

/// A named library pose (RM-1372).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigPose {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub bones: Vec<PoseBone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facial: Vec<ChannelValue>,
    /// SVG thumbnail generated from bone segments (data, not a
    /// rendered frame); filled by `pose_thumbnail_svg`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_svg: Option<String>,
}

/// How a pose blend combines with the animated pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PoseBlendMode {
    #[default]
    Replace,
    Add,
}

/// Timed pose-library blend (RM-1372): smoothstep envelope
/// over the first/last 20% of the window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoseBlend {
    pub id: String,
    pub pose: String,
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default = "default_one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub mode: PoseBlendMode,
}

impl PoseBlend {
    pub fn weight_at(&self, frame: u64) -> f32 {
        if self.duration_frames == 0
            || frame < self.start_frame
            || frame >= self.start_frame + self.duration_frames
        {
            return 0.0;
        }
        let local = (frame - self.start_frame) as f32 / self.duration_frames as f32;
        let ramp = 0.2;
        let envelope = if local < ramp {
            let t = local / ramp;
            t * t * (3.0 - 2.0 * t)
        } else if local > 1.0 - ramp {
            let t = (1.0 - local) / ramp;
            t * t * (3.0 - 2.0 * t)
        } else {
            1.0
        };
        (self.weight * envelope).clamp(0.0, 1.0)
    }
}

/// Facial channel (RM-1374): jaw/eyes/brows/lids/visemes as
/// animatable scalar tracks driving a morph target and/or a
/// bone rotation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FacialChannel {
    pub name: String,
    /// "jaw" | "eye" | "brow" | "lid" | "viseme" | "custom".
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "default_one_f32")]
    pub max: f32,
    #[serde(default)]
    pub default_value: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<ScalarKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub morph_target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
    #[serde(default = "default_aim_axis")]
    pub bone_axis: [f32; 3],
    #[serde(default)]
    pub bone_range_deg: f32,
}

impl FacialChannel {
    pub fn value_at(&self, frame: u64) -> f32 {
        scalar_at(&self.keys, frame, self.default_value).clamp(self.min, self.max)
    }
}

/// Pose-driven corrective blend shape (RM-1375): morph weight
/// ramps as the bone rotates around `axis` through the range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Corrective {
    pub id: String,
    pub bone: String,
    #[serde(default = "default_aim_axis")]
    pub axis: [f32; 3],
    /// Angle range in degrees (relative to rest) mapping to
    /// weight 0..max_weight.
    pub angle_range_deg: [f32; 2],
    pub morph_target: String,
    #[serde(default = "default_one_f32")]
    pub max_weight: f32,
}

impl Corrective {
    pub fn weight_for(&self, rest: [f32; 4], rotation: [f32; 4]) -> f32 {
        let delta = quat_mul(rotation, quat_conj(rest));
        let angle = quat_angle_around(delta, self.axis).to_degrees();
        let (lo, hi) = (self.angle_range_deg[0], self.angle_range_deg[1]);
        if (hi - lo).abs() <= 1e-6 {
            return 0.0;
        }
        (((angle - lo) / (hi - lo)).clamp(0.0, 1.0)) * self.max_weight
    }
}

/// Secondary-motion spring bone hook (RM-1376): deterministic
/// verlet tip simulation, re-simulated from frame 0 so the
/// result is a pure function of frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpringBone {
    pub bone: String,
    /// Pull toward the animated rest tip (0..1 per step).
    #[serde(default = "default_spring_stiffness")]
    pub stiffness: f32,
    /// Velocity retention per step (0..1).
    #[serde(default = "default_spring_damping")]
    pub damping: f32,
    #[serde(default)]
    pub gravity: [f32; 3],
}

fn default_spring_stiffness() -> f32 {
    0.35
}

fn default_spring_damping() -> f32 {
    0.82
}

/// Rig LOD definition (RM-1377).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigLod {
    pub name: String,
    /// Bones to keep (empty = keep by role importance).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep_bones: Vec<String>,
    #[serde(default)]
    pub max_bones: u32,
}

/// The versioned rig model (RM-1351). One rig per character
/// (or standalone prop rig) inside a project scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Character id this rig drives, when bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    /// "humanoid" | "quadruped" | "generic" | custom.
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub bones: Vec<Bone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skins: Vec<SkinBinding>,
    #[serde(default)]
    pub skinning_mode: SkinningMode,
    /// Debug weight visualization: bone whose weights color
    /// the mesh (RM-1371). `None` = normal shading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_view_bone: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sockets: Vec<Socket>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<RigConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ik_chains: Vec<IkChain>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poses: Vec<RigPose>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pose_blends: Vec<PoseBlend>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facial_channels: Vec<FacialChannel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub correctives: Vec<Corrective>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spring_bones: Vec<SpringBone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lods: Vec<RigLod>,
}

impl Rig {
    pub fn new(id: &str) -> Rig {
        Rig {
            schema_version: RIG_SCHEMA_VERSION,
            id: id.to_string(),
            name: id.to_string(),
            character: None,
            profile: "generic".to_string(),
            bones: Vec::new(),
            skins: Vec::new(),
            skinning_mode: SkinningMode::LinearBlend,
            weight_view_bone: None,
            sockets: Vec::new(),
            constraints: Vec::new(),
            ik_chains: Vec::new(),
            poses: Vec::new(),
            pose_blends: Vec::new(),
            facial_channels: Vec::new(),
            correctives: Vec::new(),
            spring_bones: Vec::new(),
            lods: Vec::new(),
        }
    }

    pub fn bone(&self, id_or_name: &str) -> Option<&Bone> {
        self.bones
            .iter()
            .find(|b| b.id == id_or_name || b.name == id_or_name)
    }

    pub fn bone_index(&self, id_or_name: &str) -> Option<usize> {
        self.bones
            .iter()
            .position(|b| b.id == id_or_name || b.name == id_or_name)
    }

    pub fn children_of(&self, id: &str) -> Vec<&Bone> {
        self.bones
            .iter()
            .filter(|b| b.parent.as_deref() == Some(id))
            .collect()
    }

    pub fn roots(&self) -> Vec<&Bone> {
        self.bones.iter().filter(|b| b.parent.is_none()).collect()
    }

    /// Fill empty bone IDs from names, compute lengths and
    /// bind transforms from rest FK when missing. Idempotent.
    pub fn normalize(&mut self) {
        for bone in &mut self.bones {
            if bone.id.is_empty() {
                bone.id = bone.name.clone();
            }
        }
        let worlds = self.rest_world();
        // First child index per bone id, computed before the
        // mutable pass.
        let mut first_child: HashMap<String, usize> = HashMap::new();
        for (index, bone) in self.bones.iter().enumerate() {
            if let Some(parent) = &bone.parent {
                first_child.entry(parent.clone()).or_insert(index);
            }
        }
        for (index, bone) in self.bones.iter_mut().enumerate() {
            if bone.length <= 0.0 {
                if let Some(&child) = first_child.get(&bone.id) {
                    bone.length = v_len(v_sub(worlds[child].position, worlds[index].position));
                }
            }
            // Fill bind from rest world when unauthored (identity
            // bind at a non-origin rest position, or identity
            // bind rotation with a rotated rest pose).
            if bone.bind_translation == [0.0; 3]
                && (worlds[index].position != [0.0; 3]
                    || worlds[index].rotation != [0.0, 0.0, 0.0, 1.0])
            {
                bone.bind_translation = worlds[index].position;
                bone.bind_rotation = worlds[index].rotation;
            }
            if bone.inverse_bind.is_none() {
                bone.inverse_bind = mat_inverse(worlds[index].matrix);
            }
        }
    }
}

/// World-space bone transform from FK evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoneWorld {
    pub id: String,
    pub name: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
    pub matrix: [f32; 16],
    pub depth: usize,
}

// ---------------------------------------------------------------------
// Forward kinematics + transform spaces (RM-1353).
// ---------------------------------------------------------------------

/// Local pose override for FK: bone id -> (translation,
/// rotation, scale); missing bones use rest.
pub type LocalPose = HashMap<String, ([f32; 3], [f32; 4], [f32; 3])>;

impl Rig {
    /// Rest-pose world transforms, in bone order.
    pub fn rest_world(&self) -> Vec<BoneWorld> {
        self.world_transforms(&LocalPose::new())
    }

    /// FK world transforms for a local pose. Deterministic;
    /// bones whose parent chain is broken evaluate as roots
    /// (validation reports the break separately).
    pub fn world_transforms(&self, pose: &LocalPose) -> Vec<BoneWorld> {
        let index: HashMap<&str, usize> = self
            .bones
            .iter()
            .enumerate()
            .map(|(i, b)| (b.id.as_str(), i))
            .collect();
        let mut out: Vec<Option<BoneWorld>> = vec![None; self.bones.len()];
        fn evaluate(
            rig: &Rig,
            index: &HashMap<&str, usize>,
            pose: &LocalPose,
            bone_index: usize,
            out: &mut [Option<BoneWorld>],
            depth: usize,
        ) -> BoneWorld {
            if let Some(done) = &out[bone_index] {
                return done.clone();
            }
            let bone = &rig.bones[bone_index];
            let (t, q, s) = pose.get(&bone.id).copied().unwrap_or((
                bone.rest_translation,
                bone.rest_rotation,
                bone.rest_scale,
            ));
            let local = mat_from_trs(t, q, s);
            let (matrix, depth) = match bone
                .parent
                .as_deref()
                .and_then(|parent| index.get(parent).copied())
            {
                Some(parent_index) if depth <= rig.bones.len() => {
                    let parent = evaluate(rig, index, pose, parent_index, out, depth + 1);
                    (mat_mul(parent.matrix, local), parent.depth + 1)
                }
                _ => (local, 0),
            };
            let (position, rotation, scale) = mat_decompose(matrix);
            let world = BoneWorld {
                id: bone.id.clone(),
                name: bone.name.clone(),
                position,
                rotation,
                scale,
                matrix,
                depth,
            };
            out[bone_index] = Some(world.clone());
            world
        }
        for i in 0..self.bones.len() {
            evaluate(self, &index, pose, i, &mut out, 0);
        }
        out.into_iter()
            .map(|w| w.expect("every bone evaluated"))
            .collect()
    }

    /// Ancestor chain of a bone, root first, bone last.
    pub fn ancestor_chain(&self, id: &str) -> Vec<String> {
        let mut chain = Vec::new();
        let mut current = self.bone(id).map(|b| b.id.clone());
        let mut guard = 0;
        while let Some(bone_id) = current {
            chain.push(bone_id.clone());
            guard += 1;
            if guard > self.bones.len() + 1 {
                break;
            }
            current = self.bone(&bone_id).and_then(|b| b.parent.clone());
        }
        chain.reverse();
        chain
    }

    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> bool {
        self.ancestor_chain(descendant)
            .iter()
            .any(|id| id == ancestor)
    }

    /// Height estimate: bind Y span (root-motion/proportion
    /// scaling reference).
    pub fn bind_height(&self) -> f32 {
        let worlds = self.rest_world();
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        for world in &worlds {
            min = min.min(world.position[1]);
            max = max.max(world.position[1]);
        }
        if worlds.is_empty() {
            0.0
        } else {
            (max - min).abs().max(1e-6)
        }
    }
}

/// Transform spaces a bone transform can be expressed in
/// (RM-1353).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoneSpace {
    Local,
    Parent,
    World,
    Bind,
}

/// Convert a bone's local TRS between spaces. `pose` is the
/// current local pose for every bone.
pub fn bone_transform_in_space(
    rig: &Rig,
    pose: &LocalPose,
    bone_id: &str,
    space: BoneSpace,
) -> Option<([f32; 3], [f32; 4], [f32; 3])> {
    let bone = rig.bone(bone_id)?;
    let worlds = rig.world_transforms(pose);
    let world = worlds.iter().find(|w| w.id == bone.id)?;
    Some(match space {
        BoneSpace::Local => pose.get(&bone.id).copied().unwrap_or((
            bone.rest_translation,
            bone.rest_rotation,
            bone.rest_scale,
        )),
        BoneSpace::Parent => {
            // Parent space == local space expressed through the
            // parent's rest orientation delta; for authored
            // rigs this equals local, and the distinction is
            // the reference frame documented in RIGGING.md.
            pose.get(&bone.id).copied().unwrap_or((
                bone.rest_translation,
                bone.rest_rotation,
                bone.rest_scale,
            ))
        }
        BoneSpace::World => (world.position, world.rotation, world.scale),
        BoneSpace::Bind => {
            // Current world relative to bind world.
            let bind = mat_from_trs(bone.bind_translation, bone.bind_rotation, [1.0; 3]);
            let relative = mat_inverse(bind).map(|inv| mat_mul(inv, world.matrix))?;
            mat_decompose(relative)
        }
    })
}

// ---------------------------------------------------------------------
// Bind-pose tools (RM-1354).
// ---------------------------------------------------------------------

/// Capture the current local pose as the new bind pose:
/// rest transforms become the pose, bind world transforms and
/// inverse binds are recomputed. Returns the previous bind
/// snapshot for undo/comparison.
pub fn capture_bind_pose(rig: &mut Rig, pose: &LocalPose) -> Vec<Bone> {
    let previous = rig.bones.clone();
    for bone in &mut rig.bones {
        if let Some((t, q, s)) = pose.get(&bone.id) {
            bone.rest_translation = *t;
            bone.rest_rotation = *q;
            bone.rest_scale = *s;
        }
        bone.bind_translation = [0.0; 3];
        bone.bind_rotation = default_quat();
        bone.inverse_bind = None;
        bone.length = 0.0;
    }
    rig.normalize();
    previous
}

/// Reset every bone's local pose to rest (bind) values.
pub fn reset_to_bind(rig: &Rig) -> LocalPose {
    rig.bones
        .iter()
        .map(|b| {
            (
                b.id.clone(),
                (b.rest_translation, b.rest_rotation, b.rest_scale),
            )
        })
        .collect()
}

/// Per-bone delta between a pose and bind (translation
/// distance + rotation angle degrees).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BindDelta {
    pub bone: String,
    pub translation_distance: f32,
    pub rotation_degrees: f32,
}

pub fn bind_pose_delta(rig: &Rig, pose: &LocalPose) -> Vec<BindDelta> {
    rig.bones
        .iter()
        .map(|bone| {
            let (t, q, _) = pose.get(&bone.id).copied().unwrap_or((
                bone.rest_translation,
                bone.rest_rotation,
                bone.rest_scale,
            ));
            let delta = quat_mul(q, quat_conj(bone.rest_rotation));
            BindDelta {
                bone: bone.id.clone(),
                translation_distance: v_len(v_sub(t, bone.rest_translation)),
                rotation_degrees: (2.0 * delta[3].clamp(-1.0, 1.0).acos()).to_degrees(),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------
// Validation + diagnostics (RM-1352, RM-1360, RM-1388, RM-1400).
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigDiagnostic {
    pub code: String,
    /// "error" | "warning".
    pub severity: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
}

impl RigDiagnostic {
    fn error(code: &str, message: impl Into<String>, bone: Option<&str>) -> RigDiagnostic {
        RigDiagnostic {
            code: code.to_string(),
            severity: "error".to_string(),
            message: message.into(),
            bone: bone.map(str::to_string),
        }
    }

    fn warning(code: &str, message: impl Into<String>, bone: Option<&str>) -> RigDiagnostic {
        RigDiagnostic {
            code: code.to_string(),
            severity: "warning".to_string(),
            message: message.into(),
            bone: bone.map(str::to_string),
        }
    }

    pub fn is_error(&self) -> bool {
        self.severity == "error"
    }
}

fn finite3(v: [f32; 3]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// Structural validation of one rig. Errors block commit;
/// warnings are health-report material.
pub fn validate_rig(rig: &Rig) -> Vec<RigDiagnostic> {
    let mut out = Vec::new();
    if rig.schema_version > RIG_SCHEMA_VERSION {
        out.push(RigDiagnostic::error(
            "rig_schema_newer",
            format!(
                "rig '{}' schema {} is newer than supported {}",
                rig.id, rig.schema_version, RIG_SCHEMA_VERSION
            ),
            None,
        ));
    }
    if rig.id.is_empty() {
        out.push(RigDiagnostic::error(
            "rig_missing_id",
            "rig id is empty",
            None,
        ));
    }
    // Untrusted-input bounds (RM-1388).
    if rig.bones.len() > 4096 {
        out.push(RigDiagnostic::error(
            "rig_too_many_bones",
            format!(
                "rig '{}' has {} bones (limit 4096)",
                rig.id,
                rig.bones.len()
            ),
            None,
        ));
    }
    let mut ids: HashSet<&str> = HashSet::new();
    let mut names: HashSet<&str> = HashSet::new();
    for bone in &rig.bones {
        if bone.id.is_empty() {
            out.push(RigDiagnostic::error(
                "rig_bone_missing_id",
                format!("bone '{}' has an empty id", bone.name),
                Some(&bone.name),
            ));
        } else if !ids.insert(bone.id.as_str()) {
            out.push(RigDiagnostic::error(
                "rig_duplicate_bone_id",
                format!("duplicate bone id '{}'", bone.id),
                Some(&bone.id),
            ));
        }
        if !names.insert(bone.name.as_str()) {
            out.push(RigDiagnostic::warning(
                "rig_duplicate_bone_name",
                format!("duplicate bone name '{}' (ids still resolve)", bone.name),
                Some(&bone.id),
            ));
        }
        if !finite3(bone.rest_translation)
            || !bone.rest_rotation.iter().all(|x| x.is_finite())
            || !finite3(bone.rest_scale)
            || !finite3(bone.bind_translation)
        {
            out.push(RigDiagnostic::error(
                "rig_non_finite_transform",
                format!("bone '{}' has a non-finite transform", bone.id),
                Some(&bone.id),
            ));
        }
        if bone.rest_scale.iter().any(|s| s.abs() <= 1e-9) {
            out.push(RigDiagnostic::error(
                "rig_zero_scale",
                format!("bone '{}' has a zero rest scale axis", bone.id),
                Some(&bone.id),
            ));
        }
        if let Some(inverse) = &bone.inverse_bind {
            if !inverse.iter().all(|x| x.is_finite()) {
                out.push(RigDiagnostic::error(
                    "rig_broken_inverse_bind",
                    format!("bone '{}' inverse bind matrix is non-finite", bone.id),
                    Some(&bone.id),
                ));
            } else if mat_inverse(*inverse).is_none() {
                out.push(RigDiagnostic::error(
                    "rig_broken_inverse_bind",
                    format!("bone '{}' inverse bind matrix is singular", bone.id),
                    Some(&bone.id),
                ));
            }
        }
        if let Some(limit) = &bone.limits {
            for axis in 0..3 {
                if limit.min_deg[axis] > limit.max_deg[axis] {
                    out.push(RigDiagnostic::error(
                        "rig_limit_inverted",
                        format!(
                            "bone '{}' limit axis {axis} min {} > max {}",
                            bone.id, limit.min_deg[axis], limit.max_deg[axis]
                        ),
                        Some(&bone.id),
                    ));
                }
            }
            if !(0.0..=1.0).contains(&limit.stiffness) {
                out.push(RigDiagnostic::error(
                    "rig_limit_stiffness_range",
                    format!(
                        "bone '{}' stiffness {} outside 0..1",
                        bone.id, limit.stiffness
                    ),
                    Some(&bone.id),
                ));
            }
        }
    }
    // Parents, orphans, cycles.
    for bone in &rig.bones {
        if let Some(parent) = &bone.parent {
            if !ids.contains(parent.as_str()) {
                out.push(RigDiagnostic::error(
                    "rig_orphan_bone",
                    format!("bone '{}' parent '{}' does not exist", bone.id, parent),
                    Some(&bone.id),
                ));
            }
            if parent == &bone.id {
                out.push(RigDiagnostic::error(
                    "rig_bone_cycle",
                    format!("bone '{}' is its own parent", bone.id),
                    Some(&bone.id),
                ));
            }
        }
    }
    for bone in &rig.bones {
        let mut seen: HashSet<&str> = HashSet::new();
        let mut current = Some(bone.id.as_str());
        while let Some(id) = current {
            if !seen.insert(id) {
                out.push(RigDiagnostic::error(
                    "rig_bone_cycle",
                    format!("bone hierarchy cycle through '{}'", bone.id),
                    Some(&bone.id),
                ));
                break;
            }
            current = rig
                .bone(id)
                .and_then(|b| b.parent.as_deref())
                .filter(|parent| ids.contains(parent));
        }
    }
    if !rig.bones.is_empty() && rig.roots().is_empty() {
        out.push(RigDiagnostic::error(
            "rig_no_root",
            format!("rig '{}' has bones but no root", rig.id),
            None,
        ));
    }
    // Skins.
    for skin in &rig.skins {
        if skin.max_influences == 0 || skin.max_influences > 8 {
            out.push(RigDiagnostic::error(
                "rig_max_influences_range",
                format!(
                    "skin '{}' max_influences {} outside 1..=8",
                    skin.mesh, skin.max_influences
                ),
                None,
            ));
        }
        for joint in &skin.joints {
            if rig.bone(joint).is_none() {
                out.push(RigDiagnostic::error(
                    "rig_skin_unknown_joint",
                    format!("skin '{}' joint '{}' is not a bone", skin.mesh, joint),
                    None,
                ));
            }
        }
    }
    // Sockets / constraints / IK / poses / facial / correctives
    // / springs reference checks.
    for socket in &rig.sockets {
        if rig.bone(&socket.bone).is_none() {
            out.push(RigDiagnostic::error(
                "rig_socket_unknown_bone",
                format!(
                    "socket '{}' bone '{}' does not exist",
                    socket.id, socket.bone
                ),
                None,
            ));
        }
    }
    for constraint in &rig.constraints {
        if rig.bone(&constraint.bone).is_none() {
            out.push(RigDiagnostic::error(
                "rig_constraint_unknown_bone",
                format!(
                    "constraint '{}' bone '{}' does not exist",
                    constraint.id, constraint.bone
                ),
                None,
            ));
        }
        if let Some(source) = &constraint.source_bone {
            if rig.bone(source).is_none() {
                out.push(RigDiagnostic::error(
                    "rig_constraint_unknown_source",
                    format!(
                        "constraint '{}' source '{}' does not exist",
                        constraint.id, source
                    ),
                    None,
                ));
            }
            if source == &constraint.bone {
                out.push(RigDiagnostic::error(
                    "rig_constraint_self",
                    format!("constraint '{}' sources itself", constraint.id),
                    Some(&constraint.bone),
                ));
            }
        }
        if constraint.kind == RigConstraintKind::Aim && constraint.target_position.is_none() {
            out.push(RigDiagnostic::error(
                "rig_aim_missing_target",
                format!("aim constraint '{}' has no target_position", constraint.id),
                Some(&constraint.bone),
            ));
        }
        if !(0.0..=1.0).contains(&constraint.weight) {
            out.push(RigDiagnostic::error(
                "rig_constraint_weight_range",
                format!("constraint '{}' weight outside 0..1", constraint.id),
                Some(&constraint.bone),
            ));
        }
    }
    out.extend(constraint_order_diagnostics(rig));
    for chain in &rig.ik_chains {
        if chain.bones.len() < 2 {
            out.push(RigDiagnostic::error(
                "rig_ik_chain_short",
                format!("IK chain '{}' needs at least 2 bones", chain.id),
                None,
            ));
            continue;
        }
        if chain.kind == IkKind::TwoBone && chain.bones.len() != 3 {
            out.push(RigDiagnostic::error(
                "rig_ik_two_bone_length",
                format!(
                    "two-bone IK chain '{}' has {} bones (root, joint, end)",
                    chain.id,
                    chain.bones.len()
                ),
                None,
            ));
        }
        for pair in chain.bones.windows(2) {
            match (rig.bone(&pair[0]), rig.bone(&pair[1])) {
                (Some(_), Some(child)) => {
                    if child.parent.as_deref() != Some(pair[0].as_str())
                        && !rig.is_ancestor(&pair[0], &pair[1])
                    {
                        out.push(RigDiagnostic::warning(
                            "rig_ik_chain_not_ancestor",
                            format!(
                                "IK chain '{}': '{}' is not an ancestor of '{}'",
                                chain.id, pair[0], pair[1]
                            ),
                            Some(&pair[1]),
                        ));
                    }
                }
                _ => out.push(RigDiagnostic::error(
                    "rig_ik_unknown_bone",
                    format!(
                        "IK chain '{}' references unknown bone '{}' or '{}'",
                        chain.id, pair[0], pair[1]
                    ),
                    None,
                )),
            }
        }
        if chain.stretch_limit < 1.0 {
            out.push(RigDiagnostic::error(
                "rig_ik_stretch_range",
                format!("IK chain '{}' stretch_limit below 1", chain.id),
                None,
            ));
        }
        if chain.iterations == 0 || chain.iterations > 256 {
            out.push(RigDiagnostic::error(
                "rig_ik_iterations_range",
                format!("IK chain '{}' iterations outside 1..=256", chain.id),
                None,
            ));
        }
        if let Some(grip) = &chain.grip_pose {
            if !rig.poses.iter().any(|p| &p.id == grip) {
                out.push(RigDiagnostic::warning(
                    "rig_grip_pose_missing",
                    format!(
                        "IK chain '{}' grip pose '{grip}' not in pose library",
                        chain.id
                    ),
                    None,
                ));
            }
        }
    }
    for pose in &rig.poses {
        for pose_bone in &pose.bones {
            if rig.bone(&pose_bone.bone).is_none() {
                out.push(RigDiagnostic::error(
                    "rig_pose_unknown_bone",
                    format!(
                        "pose '{}' bone '{}' does not exist",
                        pose.id, pose_bone.bone
                    ),
                    None,
                ));
            }
        }
    }
    for blend in &rig.pose_blends {
        if !rig.poses.iter().any(|p| p.id == blend.pose) {
            out.push(RigDiagnostic::error(
                "rig_pose_blend_unknown_pose",
                format!(
                    "pose blend '{}' pose '{}' does not exist",
                    blend.id, blend.pose
                ),
                None,
            ));
        }
    }
    for channel in &rig.facial_channels {
        if channel.min > channel.max {
            out.push(RigDiagnostic::error(
                "rig_facial_range_inverted",
                format!("facial channel '{}' min > max", channel.name),
                None,
            ));
        }
        if let Some(bone) = &channel.bone {
            if rig.bone(bone).is_none() {
                out.push(RigDiagnostic::error(
                    "rig_facial_unknown_bone",
                    format!(
                        "facial channel '{}' bone '{bone}' does not exist",
                        channel.name
                    ),
                    None,
                ));
            }
        }
    }
    for corrective in &rig.correctives {
        if rig.bone(&corrective.bone).is_none() {
            out.push(RigDiagnostic::error(
                "rig_corrective_unknown_bone",
                format!(
                    "corrective '{}' bone '{}' does not exist",
                    corrective.id, corrective.bone
                ),
                None,
            ));
        }
    }
    for spring in &rig.spring_bones {
        if rig.bone(&spring.bone).is_none() {
            out.push(RigDiagnostic::error(
                "rig_spring_unknown_bone",
                format!("spring bone '{}' does not exist", spring.bone),
                None,
            ));
        }
        if !(0.0..=1.0).contains(&spring.stiffness) || !(0.0..=1.0).contains(&spring.damping) {
            out.push(RigDiagnostic::error(
                "rig_spring_range",
                format!(
                    "spring bone '{}' stiffness/damping outside 0..1",
                    spring.bone
                ),
                Some(&spring.bone),
            ));
        }
    }
    if let Some(view) = &rig.weight_view_bone {
        if rig.bone(view).is_none() {
            out.push(RigDiagnostic::warning(
                "rig_weight_view_unknown_bone",
                format!("weight view bone '{view}' does not exist"),
                None,
            ));
        }
    }
    out
}

/// Constraint evaluation-order diagnostics (RM-1396): cycles
/// in the bone dependency graph and order collisions.
pub fn constraint_order_diagnostics(rig: &Rig) -> Vec<RigDiagnostic> {
    let mut out = Vec::new();
    // Dependency edges: constrained bone depends on source.
    let mut edges: HashMap<&str, Vec<&str>> = HashMap::new();
    for constraint in &rig.constraints {
        if let Some(source) = &constraint.source_bone {
            edges
                .entry(constraint.bone.as_str())
                .or_default()
                .push(source.as_str());
        }
    }
    fn visit<'a>(
        node: &'a str,
        edges: &HashMap<&'a str, Vec<&'a str>>,
        state: &mut HashMap<&'a str, u8>,
        out: &mut Vec<RigDiagnostic>,
    ) {
        match state.get(node).copied().unwrap_or(0) {
            1 => {
                out.push(RigDiagnostic::error(
                    "rig_constraint_cycle",
                    format!("constraint dependency cycle through '{node}'"),
                    Some(node),
                ));
            }
            2 => {}
            _ => {
                state.insert(node, 1);
                if let Some(deps) = edges.get(node) {
                    for dep in deps.clone() {
                        visit(dep, edges, state, out);
                    }
                }
                state.insert(node, 2);
            }
        }
    }
    let mut state: HashMap<&str, u8> = HashMap::new();
    for node in edges.keys().copied().collect::<Vec<_>>() {
        visit(node, &edges, &mut state, &mut out);
    }
    // Same bone + same order from two constraints is ambiguous.
    let mut seen: HashSet<(&str, i32)> = HashSet::new();
    for constraint in &rig.constraints {
        if !seen.insert((constraint.bone.as_str(), constraint.order)) {
            out.push(RigDiagnostic::warning(
                "rig_constraint_order_collision",
                format!(
                    "bone '{}' has multiple constraints at order {}",
                    constraint.bone, constraint.order
                ),
                Some(&constraint.bone),
            ));
        }
    }
    out
}

/// Constraints in evaluation order (order, then id for
/// determinism).
pub fn constraints_in_order(rig: &Rig) -> Vec<&RigConstraint> {
    let mut sorted: Vec<&RigConstraint> = rig.constraints.iter().collect();
    sorted.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    sorted
}

// ---------------------------------------------------------------------
// Naming profiles + role detection (RM-1355..1357).
// ---------------------------------------------------------------------

/// Required humanoid roles (RM-1356).
pub const HUMANOID_REQUIRED_ROLES: &[&str] = &[
    "root",
    "hips",
    "spine",
    "chest",
    "neck",
    "head",
    "left_upper_arm",
    "left_forearm",
    "left_hand",
    "right_upper_arm",
    "right_forearm",
    "right_hand",
    "left_upper_leg",
    "left_lower_leg",
    "left_foot",
    "right_upper_leg",
    "right_lower_leg",
    "right_foot",
];

/// Optional roles (RM-1357): fingers, toes, tail, wings, hair,
/// accessories, jaw, eyes.
pub const OPTIONAL_ROLES: &[&str] = &[
    "jaw",
    "left_eye",
    "right_eye",
    "left_toe",
    "right_toe",
    "tail",
    "left_wing",
    "right_wing",
    "hair",
    "accessory",
];

/// Normalize a DCC bone name for matching: strips common
/// prefixes (`mixamorig:`, `b_`, `DEF-`, `bone_`), numeric
/// suffixes (`_05`, `.001`), and lowercases.
pub fn normalize_bone_name(name: &str) -> String {
    let mut text = name.trim().to_lowercase();
    for prefix in [
        "mixamorig:",
        "mixamorig_",
        "b_",
        "def-",
        "def_",
        "bone_",
        "joint_",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.to_string();
            break;
        }
    }
    // Strip one trailing _NN / .NNN index suffix (keeping
    // meaningful digits like leg01 / spine02 intact).
    if let Some(pos) = text.rfind(['_', '.']) {
        let suffix = &text[pos + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            text.truncate(pos);
        }
    }
    text.replace([' ', '-'], "_")
}

/// Detect the semantic role of a bone name with a confidence
/// in 0..1 (RM-1355). Handles Mixamo, Blender (.L/.R), Maya,
/// Unreal, and the Fox `b_*_NN` convention (quadruped front
/// legs arrive as arms, hind legs as legs).
pub fn detect_role(name: &str) -> Option<(String, f32)> {
    let raw = name.to_lowercase();
    let normalized = normalize_bone_name(name);
    // Side detection across conventions.
    let side = if normalized.contains("left")
        || raw.ends_with(".l")
        || normalized.starts_with("l_")
        || normalized.contains("_l_")
        || normalized.ends_with("_l")
    {
        Some("left")
    } else if normalized.contains("right")
        || raw.ends_with(".r")
        || normalized.starts_with("r_")
        || normalized.contains("_r_")
        || normalized.ends_with("_r")
    {
        Some("right")
    } else {
        None
    };
    let has = |needle: &str| normalized.contains(needle);
    let sided = |base: &str| -> String {
        match side {
            Some(side) => format!("{side}_{base}"),
            None => base.to_string(),
        }
    };
    let exact = |candidates: &[&str]| candidates.iter().any(|c| normalized == *c);
    // Ordered most-specific first.
    let rules: Vec<(bool, String, f32)> = vec![
        (
            exact(&["root", "rootjoint", "_rootjoint"]),
            "root".into(),
            0.95,
        ),
        (
            has("hips") || exact(&["hip", "pelvis"]),
            "hips".into(),
            0.95,
        ),
        (
            has("spine02") || has("chest") || has("upperchest"),
            "chest".into(),
            0.9,
        ),
        (has("spine01") || exact(&["spine"]), "spine".into(), 0.9),
        (has("spine"), "spine".into(), 0.75),
        (has("neck"), "neck".into(), 0.95),
        (has("head") && !has("headtop"), "head".into(), 0.95),
        (has("jaw"), "jaw".into(), 0.9),
        (has("eye"), sided("eye"), 0.85),
        (
            has("upperarm") || has("uparm") || exact(&["arm", "leftarm", "rightarm"]),
            sided("upper_arm"),
            0.9,
        ),
        (
            has("forearm") || has("lowerarm") || has("elbow"),
            sided("forearm"),
            0.9,
        ),
        (has("hand") || has("wrist"), sided("hand"), 0.9),
        (
            has("finger") || has("thumb") || has("index") && has("proximal"),
            sided("finger"),
            0.7,
        ),
        (
            has("upleg") || has("upperleg") || has("thigh") || has("leg01"),
            sided("upper_leg"),
            0.88,
        ),
        (
            has("lowerleg")
                || has("shin")
                || has("calf")
                || has("leg02")
                || exact(&["leg", "leftleg", "rightleg"]),
            sided("lower_leg"),
            0.88,
        ),
        (has("foot01"), sided("foot"), 0.85),
        (has("foot02") || has("toe"), sided("toe"), 0.85),
        (has("foot") || has("ankle"), sided("foot"), 0.9),
        (has("tail"), "tail".into(), 0.9),
        (has("wing"), sided("wing"), 0.85),
        (has("hair"), "hair".into(), 0.8),
        (has("shoulder") || has("clavicle"), sided("shoulder"), 0.9),
    ];
    for (matched, role, confidence) in rules {
        if matched {
            // Sided roles without a side are less certain.
            let confidence = if role.starts_with("left_") || role.starts_with("right_") {
                confidence
            } else if [
                "upper_arm",
                "forearm",
                "hand",
                "upper_leg",
                "lower_leg",
                "foot",
                "toe",
                "eye",
                "wing",
                "shoulder",
            ]
            .contains(&role.as_str())
            {
                confidence * 0.6
            } else {
                confidence
            };
            return Some((role, confidence));
        }
    }
    None
}

/// One role assignment with confidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoleMapping {
    pub bone: String,
    pub role: String,
    pub confidence: f32,
}

/// Humanoid/quadruped profile analysis (RM-1356).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileReport {
    pub profile: String,
    pub mappings: Vec<RoleMapping>,
    pub missing_required: Vec<String>,
    pub optional_present: Vec<String>,
    /// Mean confidence over required roles found, weighted by
    /// coverage (missing roles score 0).
    pub score: f32,
}

pub fn profile_report(rig: &Rig, profile: &str) -> ProfileReport {
    let required: &[&str] = if profile == "quadruped" {
        &[
            "root",
            "hips",
            "spine",
            "neck",
            "head",
            "tail",
            "left_upper_arm",
            "left_forearm",
            "left_hand",
            "right_upper_arm",
            "right_forearm",
            "right_hand",
            "left_upper_leg",
            "left_lower_leg",
            "left_foot",
            "right_upper_leg",
            "right_lower_leg",
            "right_foot",
        ]
    } else {
        HUMANOID_REQUIRED_ROLES
    };
    let mut mappings = Vec::new();
    let mut best: HashMap<String, (String, f32)> = HashMap::new();
    for bone in &rig.bones {
        let detected = if !bone.role.is_empty() {
            Some((bone.role.clone(), 1.0))
        } else {
            detect_role(&bone.name)
        };
        if let Some((role, confidence)) = detected {
            mappings.push(RoleMapping {
                bone: bone.id.clone(),
                role: role.clone(),
                confidence,
            });
            let entry = best
                .entry(role)
                .or_insert_with(|| (bone.id.clone(), confidence));
            if confidence > entry.1 {
                *entry = (bone.id.clone(), confidence);
            }
        }
    }
    let missing_required: Vec<String> = required
        .iter()
        .filter(|role| !best.contains_key(**role))
        .map(|role| role.to_string())
        .collect();
    let optional_present: Vec<String> = OPTIONAL_ROLES
        .iter()
        .filter(|role| best.contains_key(**role))
        .map(|role| role.to_string())
        .collect();
    let score = if required.is_empty() {
        1.0
    } else {
        required
            .iter()
            .map(|role| best.get(*role).map(|(_, c)| *c).unwrap_or(0.0))
            .sum::<f32>()
            / required.len() as f32
    };
    ProfileReport {
        profile: profile.to_string(),
        mappings,
        missing_required,
        optional_present,
        score,
    }
}

/// Apply detected roles onto bones that have none. Returns
/// how many bones were tagged.
pub fn apply_detected_roles(rig: &mut Rig) -> usize {
    let mut tagged = 0;
    for bone in &mut rig.bones {
        if bone.role.is_empty() {
            if let Some((role, _)) = detect_role(&bone.name) {
                bone.role = role;
                tagged += 1;
            }
        }
    }
    tagged
}

// ---------------------------------------------------------------------
// Skinning math + weight tools (RM-1358..1360, RM-1371).
// ---------------------------------------------------------------------

/// One vertex's skin influences: (joint index, weight) pairs.
pub type Influences = Vec<(usize, f32)>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeightReport {
    pub vertices: usize,
    pub unweighted: usize,
    pub zero_weight_influences: usize,
    pub excessive_influences: usize,
    pub non_normalized: usize,
    pub negative_weights: usize,
    pub max_influences_seen: usize,
    pub min_weight_sum: f32,
    pub max_weight_sum: f32,
    pub diagnostics: Vec<RigDiagnostic>,
}

/// Validate skin weights (RM-1360): unweighted vertices,
/// excessive influences, zero/negative weights, sums.
pub fn validate_weights(vertices: &[Influences], max_influences: u32) -> WeightReport {
    let mut report = WeightReport {
        vertices: vertices.len(),
        unweighted: 0,
        zero_weight_influences: 0,
        excessive_influences: 0,
        non_normalized: 0,
        negative_weights: 0,
        max_influences_seen: 0,
        min_weight_sum: f32::INFINITY,
        max_weight_sum: 0.0,
        diagnostics: Vec::new(),
    };
    for influences in vertices {
        let sum: f32 = influences.iter().map(|(_, w)| *w).sum();
        report.min_weight_sum = report.min_weight_sum.min(sum);
        report.max_weight_sum = report.max_weight_sum.max(sum);
        report.max_influences_seen = report.max_influences_seen.max(influences.len());
        if sum <= 1e-9 {
            report.unweighted += 1;
        } else if (sum - 1.0).abs() > 1e-3 {
            report.non_normalized += 1;
        }
        if influences.len() > max_influences as usize {
            report.excessive_influences += 1;
        }
        for (_, weight) in influences {
            if *weight == 0.0 {
                report.zero_weight_influences += 1;
            }
            if *weight < 0.0 || !weight.is_finite() {
                report.negative_weights += 1;
            }
        }
    }
    if vertices.is_empty() {
        report.min_weight_sum = 0.0;
    }
    if report.unweighted > 0 {
        report.diagnostics.push(RigDiagnostic::warning(
            "rig_unweighted_vertices",
            format!("{} vertices have zero total weight", report.unweighted),
            None,
        ));
    }
    if report.excessive_influences > 0 {
        report.diagnostics.push(RigDiagnostic::warning(
            "rig_excessive_influences",
            format!(
                "{} vertices exceed {max_influences} influences",
                report.excessive_influences
            ),
            None,
        ));
    }
    if report.non_normalized > 0 {
        report.diagnostics.push(RigDiagnostic::warning(
            "rig_weights_not_normalized",
            format!("{} vertices have weight sums != 1", report.non_normalized),
            None,
        ));
    }
    if report.negative_weights > 0 {
        report.diagnostics.push(RigDiagnostic::error(
            "rig_negative_weights",
            format!("{} negative/non-finite weights", report.negative_weights),
            None,
        ));
    }
    report
}

/// Prune influences below `threshold`, keep at most
/// `max_influences` strongest, renormalize to sum 1
/// (deterministic tie-break by joint index).
pub fn prune_weights(influences: &Influences, max_influences: usize, threshold: f32) -> Influences {
    let mut kept: Vec<(usize, f32)> = influences
        .iter()
        .copied()
        .filter(|(_, w)| *w > threshold && w.is_finite())
        .collect();
    kept.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    kept.truncate(max_influences.max(1));
    let sum: f32 = kept.iter().map(|(_, w)| *w).sum();
    if sum > 1e-9 {
        for entry in &mut kept {
            entry.1 /= sum;
        }
    }
    kept.sort_by_key(|(joint, _)| *joint);
    kept
}

/// Normalize influences to sum 1 (zero-sum stays empty).
pub fn normalize_weights(influences: &Influences) -> Influences {
    prune_weights(influences, usize::MAX, 0.0)
}

/// Weight visualization color (RM-1371): blue -> cyan ->
/// green -> yellow -> red heat ramp, linear RGB.
pub fn weight_color(weight: f32) -> [f32; 4] {
    let w = weight.clamp(0.0, 1.0);
    let stops: [[f32; 3]; 5] = [
        [0.05, 0.10, 0.55],
        [0.0, 0.75, 0.95],
        [0.10, 0.85, 0.25],
        [0.98, 0.85, 0.10],
        [0.95, 0.15, 0.10],
    ];
    let scaled = w * 4.0;
    let index = (scaled.floor() as usize).min(3);
    let t = scaled - index as f32;
    let a = stops[index];
    let b = stops[index + 1];
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        1.0,
    ]
}

/// Weight-painting exchange format (RM-1371): per-bone dense
/// weights for one mesh, JSON-serializable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeightSet {
    pub format: String,
    pub version: u32,
    pub mesh: String,
    pub bone: String,
    pub weights: Vec<f32>,
}

pub fn export_weight_set(
    mesh: &str,
    bone: &str,
    vertices: &[Influences],
    joint: usize,
) -> WeightSet {
    WeightSet {
        format: "rustmotion-weights".to_string(),
        version: 1,
        mesh: mesh.to_string(),
        bone: bone.to_string(),
        weights: vertices
            .iter()
            .map(|influences| {
                influences
                    .iter()
                    .filter(|(j, _)| *j == joint)
                    .map(|(_, w)| *w)
                    .sum()
            })
            .collect(),
    }
}

/// Apply an imported weight set onto vertex influences for
/// `joint`, then renormalize every touched vertex.
pub fn import_weight_set(
    vertices: &mut [Influences],
    joint: usize,
    set: &WeightSet,
) -> Result<usize, String> {
    if set.format != "rustmotion-weights" || set.version != 1 {
        return Err(format!(
            "unsupported weight set format '{}' v{}",
            set.format, set.version
        ));
    }
    if set.weights.len() != vertices.len() {
        return Err(format!(
            "weight set has {} weights for {} vertices",
            set.weights.len(),
            vertices.len()
        ));
    }
    let mut touched = 0;
    for (influences, weight) in vertices.iter_mut().zip(set.weights.iter()) {
        if !weight.is_finite() || *weight < 0.0 {
            return Err("weight set contains negative/non-finite weight".to_string());
        }
        influences.retain(|(j, _)| *j != joint);
        if *weight > 0.0 {
            influences.push((joint, *weight));
        }
        *influences = normalize_weights(influences);
        touched += 1;
    }
    Ok(touched)
}

/// Linear-blend skinning of one point (RM-1358).
pub fn lbs_transform(
    point: [f32; 3],
    joint_matrices: &[[f32; 16]],
    influences: &Influences,
) -> [f32; 3] {
    let total: f32 = influences.iter().map(|(_, w)| *w).sum();
    if total <= 1e-9 {
        return point;
    }
    let mut out = [0.0f32; 3];
    for (joint, weight) in influences {
        if *weight <= 0.0 {
            continue;
        }
        let matrix = joint_matrices
            .get(*joint)
            .copied()
            .unwrap_or_else(mat_identity);
        let transformed = mat_transform_point(matrix, point);
        let w = weight / total;
        out[0] += transformed[0] * w;
        out[1] += transformed[1] * w;
        out[2] += transformed[2] * w;
    }
    out
}

/// Dual quaternion (real + dual parts), rigid transforms only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualQuat {
    pub real: [f32; 4],
    pub dual: [f32; 4],
}

impl DualQuat {
    pub fn identity() -> DualQuat {
        DualQuat {
            real: [0.0, 0.0, 0.0, 1.0],
            dual: [0.0; 4],
        }
    }

    pub fn from_rotation_translation(rotation: [f32; 4], translation: [f32; 3]) -> DualQuat {
        let real = quat_norm(rotation);
        let t_quat = [translation[0], translation[1], translation[2], 0.0];
        let dual = quat_mul_raw(t_quat, real);
        DualQuat {
            real,
            dual: [dual[0] * 0.5, dual[1] * 0.5, dual[2] * 0.5, dual[3] * 0.5],
        }
    }

    /// From an affine matrix; scale is dropped (DQ skinning is
    /// rigid — documented approximation for scaled bones).
    pub fn from_matrix(matrix: [f32; 16]) -> DualQuat {
        let (t, q, _) = mat_decompose(matrix);
        DualQuat::from_rotation_translation(q, t)
    }

    pub fn normalized(self) -> DualQuat {
        let len = (self.real[0] * self.real[0]
            + self.real[1] * self.real[1]
            + self.real[2] * self.real[2]
            + self.real[3] * self.real[3])
            .sqrt();
        if len <= 1e-9 {
            return DualQuat::identity();
        }
        let real = [
            self.real[0] / len,
            self.real[1] / len,
            self.real[2] / len,
            self.real[3] / len,
        ];
        let mut dual = [
            self.dual[0] / len,
            self.dual[1] / len,
            self.dual[2] / len,
            self.dual[3] / len,
        ];
        // Orthogonalize dual against real.
        let dot = real[0] * dual[0] + real[1] * dual[1] + real[2] * dual[2] + real[3] * dual[3];
        for i in 0..4 {
            dual[i] -= dot * real[i];
        }
        DualQuat { real, dual }
    }

    pub fn transform_point(self, point: [f32; 3]) -> [f32; 3] {
        let dq = self.normalized();
        let rotated = quat_rotate(dq.real, point);
        // translation = 2 * dual * conj(real), vector part.
        let t = quat_mul_raw(dq.dual, quat_conj(dq.real));
        [
            rotated[0] + 2.0 * t[0],
            rotated[1] + 2.0 * t[1],
            rotated[2] + 2.0 * t[2],
        ]
    }

    pub fn transform_vector(self, vector: [f32; 3]) -> [f32; 3] {
        quat_rotate(self.normalized().real, vector)
    }
}

/// Dual-quaternion skinning of one point (RM-1359): preserves
/// volume at twisting joints where LBS collapses.
pub fn dq_transform(
    point: [f32; 3],
    joint_matrices: &[[f32; 16]],
    influences: &Influences,
) -> [f32; 3] {
    let total: f32 = influences.iter().map(|(_, w)| *w).sum();
    if total <= 1e-9 {
        return point;
    }
    // Antipodality: flip DQs whose real part opposes the
    // strongest influence.
    let reference = influences
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .and_then(|(joint, _)| joint_matrices.get(*joint))
        .map(|m| DualQuat::from_matrix(*m).real)
        .unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let mut real = [0.0f32; 4];
    let mut dual = [0.0f32; 4];
    for (joint, weight) in influences {
        if *weight <= 0.0 {
            continue;
        }
        let matrix = joint_matrices
            .get(*joint)
            .copied()
            .unwrap_or_else(mat_identity);
        let mut dq = DualQuat::from_matrix(matrix);
        let dot = dq.real[0] * reference[0]
            + dq.real[1] * reference[1]
            + dq.real[2] * reference[2]
            + dq.real[3] * reference[3];
        if dot < 0.0 {
            dq.real = [-dq.real[0], -dq.real[1], -dq.real[2], -dq.real[3]];
            dq.dual = [-dq.dual[0], -dq.dual[1], -dq.dual[2], -dq.dual[3]];
        }
        let w = weight / total;
        for i in 0..4 {
            real[i] += dq.real[i] * w;
            dual[i] += dq.dual[i] * w;
        }
    }
    DualQuat { real, dual }.transform_point(point)
}

// ---------------------------------------------------------------------
// IK solvers in position space (RM-1363..1366). Pure and
// deterministic; `rm-character` converts solved positions to
// bone rotations.
// ---------------------------------------------------------------------

/// Analytic two-bone IK. Returns solved (joint, end)
/// positions. `stretch_limit` >= 1 allows the chain to extend
/// toward unreachable targets by scaling segment lengths.
pub fn two_bone_ik(
    root: [f32; 3],
    joint: [f32; 3],
    end: [f32; 3],
    target: [f32; 3],
    pole: Option<[f32; 3]>,
    stretch_limit: f32,
) -> ([f32; 3], [f32; 3]) {
    let mut l1 = v_len(v_sub(joint, root)).max(1e-6);
    let mut l2 = v_len(v_sub(end, joint)).max(1e-6);
    let to_target = v_sub(target, root);
    let distance = v_len(to_target);
    let max_reach = (l1 + l2) * stretch_limit.max(1.0);
    let clamped_distance = distance.clamp((l1 - l2).abs() + 1e-6, max_reach);
    if distance > l1 + l2 && stretch_limit > 1.0 {
        let scale = (clamped_distance / (l1 + l2)).min(stretch_limit);
        l1 *= scale;
        l2 *= scale;
    }
    let direction = if distance > 1e-9 {
        v_scale(to_target, 1.0 / distance)
    } else {
        v_norm(v_sub(end, root))
    };
    let solved_end = v_add(root, v_scale(direction, clamped_distance.min(l1 + l2)));
    // Law of cosines: distance from root to joint projection.
    let a = (l1 * l1 - l2 * l2 + clamped_distance * clamped_distance)
        / (2.0 * clamped_distance.max(1e-6));
    let h = (l1 * l1 - a * a).max(0.0).sqrt();
    // Bend direction: toward the pole, else keep current bend.
    let bend_reference = pole.unwrap_or(joint);
    let mut bend = v_sub(bend_reference, root);
    bend = v_sub(bend, v_scale(direction, v_dot(bend, direction)));
    if v_len(bend) <= 1e-6 {
        bend = v_sub(joint, root);
        bend = v_sub(bend, v_scale(direction, v_dot(bend, direction)));
    }
    if v_len(bend) <= 1e-6 {
        bend = v_cross(direction, [0.0, 1.0, 0.0]);
        if v_len(bend) <= 1e-6 {
            bend = v_cross(direction, [1.0, 0.0, 0.0]);
        }
    }
    let bend = v_norm(bend);
    let solved_joint = v_add(v_add(root, v_scale(direction, a)), v_scale(bend, h));
    (solved_joint, solved_end)
}

/// FABRIK multi-joint IK with an iteration budget (RM-1364).
/// Root stays fixed; segment lengths are preserved.
pub fn fabrik_ik(
    positions: &[[f32; 3]],
    target: [f32; 3],
    iterations: u32,
    tolerance: f32,
) -> Vec<[f32; 3]> {
    if positions.len() < 2 {
        return positions.to_vec();
    }
    let lengths: Vec<f32> = positions
        .windows(2)
        .map(|pair| v_len(v_sub(pair[1], pair[0])).max(1e-6))
        .collect();
    let total: f32 = lengths.iter().sum();
    let root = positions[0];
    let mut solved = positions.to_vec();
    if v_len(v_sub(target, root)) >= total {
        // Unreachable: stretch straight toward the target.
        let direction = v_norm(v_sub(target, root));
        let mut cursor = root;
        for (i, length) in lengths.iter().enumerate() {
            cursor = v_add(cursor, v_scale(direction, *length));
            solved[i + 1] = cursor;
        }
        return solved;
    }
    for _ in 0..iterations.max(1) {
        if v_len(v_sub(solved[solved.len() - 1], target)) <= tolerance {
            break;
        }
        // Backward pass: end at target.
        let last = solved.len() - 1;
        solved[last] = target;
        for i in (0..last).rev() {
            let direction = v_norm(v_sub(solved[i], solved[i + 1]));
            solved[i] = v_add(solved[i + 1], v_scale(direction, lengths[i]));
        }
        // Forward pass: root fixed.
        solved[0] = root;
        for i in 0..last {
            let direction = v_norm(v_sub(solved[i + 1], solved[i]));
            solved[i + 1] = v_add(solved[i], v_scale(direction, lengths[i]));
        }
    }
    solved
}

/// CCD multi-joint IK with an iteration budget (RM-1364).
pub fn ccd_ik(
    positions: &[[f32; 3]],
    target: [f32; 3],
    iterations: u32,
    tolerance: f32,
) -> Vec<[f32; 3]> {
    if positions.len() < 2 {
        return positions.to_vec();
    }
    let mut solved = positions.to_vec();
    let last = solved.len() - 1;
    for _ in 0..iterations.max(1) {
        if v_len(v_sub(solved[last], target)) <= tolerance {
            break;
        }
        for i in (0..last).rev() {
            let pivot = solved[i];
            let to_end = v_sub(solved[last], pivot);
            let to_target = v_sub(target, pivot);
            if v_len(to_end) <= 1e-9 || v_len(to_target) <= 1e-9 {
                continue;
            }
            let rotation = quat_from_unit_vectors(to_end, to_target);
            for point in solved.iter_mut().skip(i + 1) {
                *point = v_add(pivot, quat_rotate(rotation, v_sub(*point, pivot)));
            }
        }
    }
    solved
}

/// Foot-planting target (RM-1365): authored XZ kept, Y set
/// from ground height + offset. Ground may be a height
/// function sampled by the caller.
pub fn foot_plant_target(authored: [f32; 3], ground_height: f32, foot_offset: f32) -> [f32; 3] {
    [authored[0], ground_height + foot_offset, authored[2]]
}

/// Ground-alignment rotation: rotates bone-space up toward
/// the ground normal by `weight`.
pub fn ground_alignment(
    bone_world_rotation: [f32; 4],
    ground_normal: [f32; 3],
    weight: f32,
) -> [f32; 4] {
    let current_up = quat_rotate(bone_world_rotation, [0.0, 1.0, 0.0]);
    let delta = quat_from_unit_vectors(current_up, v_norm(ground_normal));
    let partial = quat_slerp([0.0, 0.0, 0.0, 1.0], delta, weight.clamp(0.0, 1.0));
    quat_mul(partial, bone_world_rotation)
}

/// Multi-chain ("full-body") solve approximation (RM-1364):
/// each chain FABRIK-solved, plus a root shift toward the
/// weighted centroid of unreachable targets. Returns solved
/// positions per chain and the root shift. Labeled an
/// approximation in docs — no global optimizer.
pub fn full_body_ik(
    chains: &[Vec<[f32; 3]>],
    targets: &[[f32; 3]],
    weights: &[f32],
    iterations: u32,
) -> (Vec<Vec<[f32; 3]>>, [f32; 3]) {
    let mut shift = [0.0f32; 3];
    let mut total_weight = 0.0;
    for (index, (chain, target)) in chains.iter().zip(targets.iter()).enumerate() {
        if chain.len() < 2 {
            continue;
        }
        let reach: f32 = chain
            .windows(2)
            .map(|pair| v_len(v_sub(pair[1], pair[0])))
            .sum();
        let distance = v_len(v_sub(*target, chain[0]));
        if distance > reach {
            let weight = weights.get(index).copied().unwrap_or(1.0);
            let excess = v_scale(v_norm(v_sub(*target, chain[0])), distance - reach);
            shift = v_add(shift, v_scale(excess, weight));
            total_weight += weight;
        }
    }
    if total_weight > 0.0 {
        shift = v_scale(shift, 1.0 / total_weight);
    }
    let solved = chains
        .iter()
        .zip(targets.iter())
        .map(|(chain, target)| {
            let shifted: Vec<[f32; 3]> = chain.iter().map(|p| v_add(*p, shift)).collect();
            fabrik_ik(&shifted, *target, iterations, 1e-4)
        })
        .collect();
    (solved, shift)
}

// ---------------------------------------------------------------------
// Pose library (RM-1372) + sockets (RM-1373).
// ---------------------------------------------------------------------

/// Blend two library poses (bone euler/translation lerp).
pub fn blend_poses(a: &RigPose, b: &RigPose, t: f32) -> RigPose {
    let mut bones: Vec<PoseBone> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for pose_bone in a.bones.iter().chain(b.bones.iter()) {
        if !ids.contains(&pose_bone.bone) {
            ids.push(pose_bone.bone.clone());
        }
    }
    for id in ids {
        let pa = a.bones.iter().find(|p| p.bone == id);
        let pb = b.bones.iter().find(|p| p.bone == id);
        let lerp_opt = |x: Option<[f32; 3]>, y: Option<[f32; 3]>| match (x, y) {
            (Some(x), Some(y)) => Some(v_lerp(x, y, t)),
            (Some(x), None) => Some(v_lerp(x, [0.0; 3], t)),
            (None, Some(y)) => Some(v_lerp([0.0; 3], y, t)),
            (None, None) => None,
        };
        bones.push(PoseBone {
            bone: id,
            translation: match (
                pa.and_then(|p| p.translation),
                pb.and_then(|p| p.translation),
            ) {
                (Some(x), Some(y)) => Some(v_lerp(x, y, t)),
                (x, y) => x.or(y),
            },
            rotation_euler_deg: lerp_opt(
                pa.and_then(|p| p.rotation_euler_deg),
                pb.and_then(|p| p.rotation_euler_deg),
            ),
            scale: match (pa.and_then(|p| p.scale), pb.and_then(|p| p.scale)) {
                (Some(x), Some(y)) => Some(v_lerp(x, y, t)),
                (x, y) => x.or(y),
            },
        });
    }
    RigPose {
        id: format!("{}+{}", a.id, b.id),
        name: format!("{} / {}", a.name, b.name),
        bones,
        facial: Vec::new(),
        thumbnail_svg: None,
    }
}

/// Capture a local pose as a library pose (euler relative to
/// rest).
pub fn capture_pose(rig: &Rig, pose: &LocalPose, id: &str, name: &str) -> RigPose {
    let bones = rig
        .bones
        .iter()
        .filter_map(|bone| {
            let (t, q, s) = pose.get(&bone.id)?;
            let delta = quat_mul(*q, quat_conj(bone.rest_rotation));
            Some(PoseBone {
                bone: bone.id.clone(),
                translation: if *t != bone.rest_translation {
                    Some(*t)
                } else {
                    None
                },
                rotation_euler_deg: Some(quat_to_euler_deg_order(delta, bone.rotation_order)),
                scale: if *s != bone.rest_scale {
                    Some(*s)
                } else {
                    None
                },
            })
        })
        .collect();
    RigPose {
        id: id.to_string(),
        name: name.to_string(),
        bones,
        facial: Vec::new(),
        thumbnail_svg: None,
    }
}

/// SVG thumbnail of a pose: bone segments projected to XY,
/// normalized into a 120x120 viewBox. Deterministic data,
/// not a rendered frame.
pub fn pose_thumbnail_svg(rig: &Rig, pose: &RigPose) -> String {
    let mut local = reset_to_bind(rig);
    for pose_bone in &pose.bones {
        if let Some(bone) = rig.bone(&pose_bone.bone) {
            let entry = local.entry(bone.id.clone()).or_insert((
                bone.rest_translation,
                bone.rest_rotation,
                bone.rest_scale,
            ));
            if let Some(euler) = pose_bone.rotation_euler_deg {
                entry.1 = quat_mul(
                    euler_deg_to_quat_order(euler, bone.rotation_order),
                    bone.rest_rotation,
                );
            }
            if let Some(t) = pose_bone.translation {
                entry.0 = t;
            }
        }
    }
    let worlds = rig.world_transforms(&local);
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for world in &worlds {
        for axis in 0..2 {
            min[axis] = min[axis].min(world.position[axis]);
            max[axis] = max[axis].max(world.position[axis]);
        }
    }
    let span = [(max[0] - min[0]).max(1e-6), (max[1] - min[1]).max(1e-6)];
    let scale = 104.0 / span[0].max(span[1]);
    let project = |p: [f32; 3]| {
        (
            8.0 + (p[0] - min[0]) * scale,
            112.0 - (p[1] - min[1]) * scale,
        )
    };
    let mut svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 120 120\">\
         <rect width=\"120\" height=\"120\" fill=\"#101820\"/>",
    );
    for bone in &rig.bones {
        if let Some(parent) = &bone.parent {
            if let (Some(a), Some(b)) = (
                worlds.iter().find(|w| &w.id == parent),
                worlds.iter().find(|w| w.id == bone.id),
            ) {
                let (x1, y1) = project(a.position);
                let (x2, y2) = project(b.position);
                svg.push_str(&format!(
                    "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" \
                     stroke=\"#7fd4ff\" stroke-width=\"2\" stroke-linecap=\"round\"/>"
                ));
            }
        }
    }
    for world in &worlds {
        let (x, y) = project(world.position);
        svg.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2.2\" fill=\"#ffd479\"/>"
        ));
    }
    svg.push_str("</svg>");
    svg
}

/// World transform of a socket given bone world transforms.
pub fn socket_world(
    rig: &Rig,
    worlds: &[BoneWorld],
    socket: &Socket,
) -> Option<([f32; 3], [f32; 4], [f32; 3])> {
    let bone = rig.bone(&socket.bone)?;
    let world = worlds.iter().find(|w| w.id == bone.id)?;
    let local = mat_from_trs(
        socket.translation,
        euler_deg_to_quat_order(socket.rotation_euler_deg, RotationOrder::Xyz),
        socket.scale,
    );
    Some(mat_decompose(mat_mul(world.matrix, local)))
}

// ---------------------------------------------------------------------
// Retargeting (RM-1367).
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RetargetOptions {
    /// Scale root translation by target/source bind height.
    pub proportion_scaling: bool,
    /// Transfer root (hips/root bone) translation.
    pub root_motion: bool,
    /// Keep target root XZ at rest (in-place).
    pub in_place: bool,
}

impl Default for RetargetOptions {
    fn default() -> Self {
        RetargetOptions {
            proportion_scaling: true,
            root_motion: true,
            in_place: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetargetReport {
    pub mapped: Vec<RoleMapping>,
    pub unmapped_source: Vec<String>,
    pub unmapped_target: Vec<String>,
    pub height_ratio: f32,
}

/// Build a role-based bone mapping between two rigs.
pub fn retarget_mapping(source: &Rig, target: &Rig) -> RetargetReport {
    let role_of = |bone: &Bone| -> Option<String> {
        if !bone.role.is_empty() {
            Some(bone.role.clone())
        } else {
            detect_role(&bone.name).map(|(role, _)| role)
        }
    };
    let mut target_by_role: HashMap<String, String> = HashMap::new();
    for bone in &target.bones {
        if let Some(role) = role_of(bone) {
            target_by_role
                .entry(role)
                .or_insert_with(|| bone.id.clone());
        }
    }
    let mut mapped = Vec::new();
    let mut unmapped_source = Vec::new();
    let mut used_target: HashSet<String> = HashSet::new();
    for bone in &source.bones {
        match role_of(bone).and_then(|role| {
            target_by_role
                .get(&role)
                .map(|target_id| (role, target_id.clone()))
        }) {
            Some((role, target_id)) => {
                used_target.insert(target_id.clone());
                mapped.push(RoleMapping {
                    bone: format!("{}->{}", bone.id, target_id),
                    role,
                    confidence: 1.0,
                });
            }
            None => unmapped_source.push(bone.id.clone()),
        }
    }
    let unmapped_target: Vec<String> = target
        .bones
        .iter()
        .filter(|bone| !used_target.contains(&bone.id))
        .map(|bone| bone.id.clone())
        .collect();
    RetargetReport {
        mapped,
        unmapped_source,
        unmapped_target,
        height_ratio: target.bind_height() / source.bind_height().max(1e-6),
    }
}

/// Transfer a local pose between rigs via role mapping:
/// rotation deltas relative to each rig's rest, root
/// translation scaled by proportion (RM-1367).
pub fn retarget_pose(
    source: &Rig,
    target: &Rig,
    source_pose: &LocalPose,
    options: RetargetOptions,
) -> (LocalPose, RetargetReport) {
    let report = retarget_mapping(source, target);
    let mut out = reset_to_bind(target);
    for mapping in &report.mapped {
        let Some((source_id, target_id)) = mapping.bone.split_once("->") else {
            continue;
        };
        let (Some(source_bone), Some(target_bone)) =
            (source.bone(source_id), target.bone(target_id))
        else {
            continue;
        };
        let (source_t, source_q, _) = source_pose.get(source_id).copied().unwrap_or((
            source_bone.rest_translation,
            source_bone.rest_rotation,
            source_bone.rest_scale,
        ));
        let delta = quat_mul(source_q, quat_conj(source_bone.rest_rotation));
        let target_q = quat_mul(delta, target_bone.rest_rotation);
        let is_root =
            target_bone.parent.is_none() || mapping.role == "hips" || mapping.role == "root";
        let target_t = if is_root && options.root_motion {
            let offset = v_sub(source_t, source_bone.rest_translation);
            let scaled = if options.proportion_scaling {
                v_scale(offset, report.height_ratio)
            } else {
                offset
            };
            let mut t = v_add(target_bone.rest_translation, scaled);
            if options.in_place {
                t[0] = target_bone.rest_translation[0];
                t[2] = target_bone.rest_translation[2];
            }
            t
        } else {
            target_bone.rest_translation
        };
        out.insert(
            target_id.to_string(),
            (target_t, target_q, target_bone.rest_scale),
        );
    }
    (out, report)
}

/// A retargeted clip: per-frame local poses on the target.
pub fn retarget_clip(
    source: &Rig,
    target: &Rig,
    frames: &[LocalPose],
    options: RetargetOptions,
) -> (Vec<LocalPose>, RetargetReport) {
    let mut report = None;
    let poses = frames
        .iter()
        .map(|frame| {
            let (pose, frame_report) = retarget_pose(source, target, frame, options);
            report = Some(frame_report);
            pose
        })
        .collect();
    (
        poses,
        report.unwrap_or_else(|| retarget_mapping(source, target)),
    )
}

// ---------------------------------------------------------------------
// Rig-builder graph + templates (RM-1368, RM-1386, RM-1399).
// ---------------------------------------------------------------------

/// One node of a rig-builder graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuilderNode {
    pub id: String,
    /// "biped" | "quadruped" | "chain" | "bone" | "socket" |
    /// "ik" | "constraint" | "spring" | "pose".
    pub kind: String,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub params: HashMap<String, String>,
}

/// Procedural rig construction graph (RM-1368): template
/// nodes expand to bones; socket/ik/constraint/spring nodes
/// attach to named bones. Deterministic node order.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RigBuilderGraph {
    pub nodes: Vec<BuilderNode>,
    /// (from, to) dependency edges; cycles are errors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<(String, String)>,
}

fn param_f32(node: &BuilderNode, key: &str, fallback: f32) -> f32 {
    node.params
        .get(key)
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(fallback)
}

fn param_str<'a>(node: &'a BuilderNode, key: &str, fallback: &'a str) -> &'a str {
    node.params.get(key).map(String::as_str).unwrap_or(fallback)
}

pub fn build_rig(graph: &RigBuilderGraph, rig_id: &str) -> Result<Rig, String> {
    // Cycle check over dependency edges.
    let mut state: HashMap<&str, u8> = HashMap::new();
    fn visit<'a>(
        node: &'a str,
        edges: &[(&'a str, &'a str)],
        state: &mut HashMap<&'a str, u8>,
    ) -> Result<(), String> {
        match state.get(node).copied().unwrap_or(0) {
            1 => Err(format!("rig builder graph cycle through '{node}'")),
            2 => Ok(()),
            _ => {
                state.insert(node, 1);
                for (from, to) in edges {
                    if *from == node {
                        visit(to, edges, state)?;
                    }
                }
                state.insert(node, 2);
                Ok(())
            }
        }
    }
    let edges: Vec<(&str, &str)> = graph
        .edges
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    for node in &graph.nodes {
        visit(&node.id, &edges, &mut state)?;
    }
    let mut rig = Rig::new(rig_id);
    for node in &graph.nodes {
        match node.kind.as_str() {
            "biped" | "humanoid" => {
                let height = param_f32(node, "height", 1.7);
                let template = humanoid_template(height);
                merge_template(&mut rig, template);
                rig.profile = "humanoid".to_string();
            }
            "quadruped" => {
                let length = param_f32(node, "length", 1.2);
                let template = quadruped_template(length);
                merge_template(&mut rig, template);
                rig.profile = "quadruped".to_string();
            }
            "chain" => {
                let count = param_f32(node, "count", 4.0) as usize;
                let segment = param_f32(node, "segment", 0.25);
                let prefix = param_str(node, "prefix", "chain").to_string();
                let parent = node.params.get("parent").cloned();
                let mut previous = parent;
                for i in 0..count.max(1) {
                    let name = format!("{prefix}_{i:02}");
                    let translation = if i == 0 && previous.is_none() {
                        [0.0, param_f32(node, "base_height", 0.0), 0.0]
                    } else {
                        [0.0, segment, 0.0]
                    };
                    let mut bone = Bone::new(&name, previous.as_deref(), translation);
                    bone.role = param_str(node, "role", "").to_string();
                    rig.bones.push(bone);
                    previous = Some(name);
                }
            }
            "bone" => {
                let name = param_str(node, "name", &node.id).to_string();
                let mut bone = Bone::new(
                    &name,
                    node.params.get("parent").map(String::as_str),
                    [
                        param_f32(node, "x", 0.0),
                        param_f32(node, "y", 0.0),
                        param_f32(node, "z", 0.0),
                    ],
                );
                bone.role = param_str(node, "role", "").to_string();
                rig.bones.push(bone);
            }
            "socket" => {
                rig.sockets.push(Socket {
                    id: node.id.clone(),
                    bone: param_str(node, "bone", "").to_string(),
                    translation: [
                        param_f32(node, "x", 0.0),
                        param_f32(node, "y", 0.0),
                        param_f32(node, "z", 0.0),
                    ],
                    rotation_euler_deg: [0.0; 3],
                    scale: [1.0; 3],
                    kind: param_str(node, "socket_kind", "prop").to_string(),
                    target: node.params.get("target").cloned(),
                });
            }
            "ik" => {
                let bones: Vec<String> = param_str(node, "bones", "")
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let kind = match param_str(node, "ik_kind", "two_bone") {
                    "fabrik" => IkKind::Fabrik,
                    "ccd" => IkKind::Ccd,
                    "foot_plant" => IkKind::FootPlant,
                    "hand_target" => IkKind::HandTarget,
                    _ => IkKind::TwoBone,
                };
                rig.ik_chains.push(IkChain {
                    id: node.id.clone(),
                    kind,
                    bones,
                    target: [
                        param_f32(node, "target_x", 0.0),
                        param_f32(node, "target_y", 0.0),
                        param_f32(node, "target_z", 0.0),
                    ],
                    target_keys: Vec::new(),
                    pole: None,
                    weight: param_f32(node, "weight", 1.0),
                    weight_keys: Vec::new(),
                    stretch_limit: param_f32(node, "stretch_limit", 1.0),
                    iterations: 16,
                    ground_height: node
                        .params
                        .get("ground_height")
                        .and_then(|v| v.parse::<f32>().ok()),
                    ground_normal: [0.0, 1.0, 0.0],
                    foot_offset: param_f32(node, "foot_offset", 0.0),
                    grip_pose: node.params.get("grip_pose").cloned(),
                });
            }
            "spring" => {
                rig.spring_bones.push(SpringBone {
                    bone: param_str(node, "bone", "").to_string(),
                    stiffness: param_f32(node, "stiffness", 0.35),
                    damping: param_f32(node, "damping", 0.82),
                    gravity: [0.0, param_f32(node, "gravity_y", 0.0), 0.0],
                });
            }
            other => return Err(format!("unknown rig builder node kind '{other}'")),
        }
    }
    rig.normalize();
    apply_detected_roles(&mut rig);
    let errors: Vec<String> = validate_rig(&rig)
        .into_iter()
        .filter(|d| d.is_error())
        .map(|d| d.message)
        .collect();
    if errors.is_empty() {
        Ok(rig)
    } else {
        Err(errors.join("; "))
    }
}

fn merge_template(rig: &mut Rig, template: Rig) {
    for bone in template.bones {
        if rig.bone(&bone.id).is_none() {
            rig.bones.push(bone);
        }
    }
    rig.sockets.extend(template.sockets);
    rig.ik_chains.extend(template.ik_chains);
    rig.poses.extend(template.poses);
    rig.facial_channels.extend(template.facial_channels);
}

fn template_bone(
    rig: &mut Rig,
    name: &str,
    parent: Option<&str>,
    translation: [f32; 3],
    role: &str,
) {
    let mut bone = Bone::new(name, parent, translation);
    bone.role = role.to_string();
    rig.bones.push(bone);
}

/// Reusable humanoid rig template for dialogue/explainer
/// characters (RM-1399), T-pose-ish proportions at `height`
/// meters, with IK chains, sockets, facial channels, and a
/// starter pose library.
pub fn humanoid_template(height: f32) -> Rig {
    let h = height.max(0.1);
    let mut rig = Rig::new("humanoid");
    rig.profile = "humanoid".to_string();
    template_bone(&mut rig, "root", None, [0.0, 0.0, 0.0], "root");
    template_bone(&mut rig, "hips", Some("root"), [0.0, 0.52 * h, 0.0], "hips");
    template_bone(
        &mut rig,
        "spine",
        Some("hips"),
        [0.0, 0.12 * h, 0.0],
        "spine",
    );
    template_bone(
        &mut rig,
        "chest",
        Some("spine"),
        [0.0, 0.13 * h, 0.0],
        "chest",
    );
    template_bone(
        &mut rig,
        "neck",
        Some("chest"),
        [0.0, 0.10 * h, 0.0],
        "neck",
    );
    template_bone(&mut rig, "head", Some("neck"), [0.0, 0.07 * h, 0.0], "head");
    template_bone(
        &mut rig,
        "jaw",
        Some("head"),
        [0.0, -0.02 * h, 0.03 * h],
        "jaw",
    );
    for (side, sign) in [("left", 1.0f32), ("right", -1.0)] {
        template_bone(
            &mut rig,
            &format!("{side}_shoulder"),
            Some("chest"),
            [sign * 0.06 * h, 0.06 * h, 0.0],
            &format!("{side}_shoulder"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_upper_arm"),
            Some(&format!("{side}_shoulder")),
            [sign * 0.10 * h, 0.0, 0.0],
            &format!("{side}_upper_arm"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_forearm"),
            Some(&format!("{side}_upper_arm")),
            [sign * 0.16 * h, 0.0, 0.0],
            &format!("{side}_forearm"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_hand"),
            Some(&format!("{side}_forearm")),
            [sign * 0.15 * h, 0.0, 0.0],
            &format!("{side}_hand"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_upper_leg"),
            Some("hips"),
            [sign * 0.055 * h, -0.03 * h, 0.0],
            &format!("{side}_upper_leg"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_lower_leg"),
            Some(&format!("{side}_upper_leg")),
            [0.0, -0.24 * h, 0.0],
            &format!("{side}_lower_leg"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_foot"),
            Some(&format!("{side}_lower_leg")),
            [0.0, -0.24 * h, 0.0],
            &format!("{side}_foot"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_toe"),
            Some(&format!("{side}_foot")),
            [0.0, -0.015 * h, 0.08 * h],
            &format!("{side}_toe"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_eye"),
            Some("head"),
            [sign * 0.035 * h, 0.045 * h, 0.055 * h],
            &format!("{side}_eye"),
        );
    }
    // Joint limits: knees/elbows hinge, head bounded.
    for bone in &mut rig.bones {
        match bone.role.as_str() {
            "left_lower_leg" | "right_lower_leg" => {
                bone.limits = Some(JointLimit::hinge(0, 0.0, 145.0));
            }
            "left_forearm" | "right_forearm" => {
                bone.limits = Some(JointLimit::hinge(1, -145.0, 0.0));
            }
            "head" => {
                bone.limits = Some(JointLimit {
                    min_deg: [-45.0, -70.0, -35.0],
                    max_deg: [45.0, 70.0, 35.0],
                    stiffness: 0.0,
                    enabled: true,
                });
            }
            "jaw" => {
                bone.limits = Some(JointLimit::hinge(0, 0.0, 35.0));
            }
            _ => {}
        }
    }
    for side in ["left", "right"] {
        rig.ik_chains.push(IkChain {
            id: format!("{side}_arm_ik"),
            kind: IkKind::HandTarget,
            bones: vec![
                format!("{side}_upper_arm"),
                format!("{side}_forearm"),
                format!("{side}_hand"),
            ],
            target: [0.0; 3],
            target_keys: Vec::new(),
            pole: None,
            weight: 0.0,
            weight_keys: Vec::new(),
            stretch_limit: 1.05,
            iterations: 16,
            ground_height: None,
            ground_normal: [0.0, 1.0, 0.0],
            foot_offset: 0.0,
            grip_pose: Some("grip".to_string()),
        });
        rig.ik_chains.push(IkChain {
            id: format!("{side}_leg_ik"),
            kind: IkKind::FootPlant,
            bones: vec![
                format!("{side}_upper_leg"),
                format!("{side}_lower_leg"),
                format!("{side}_foot"),
            ],
            target: [0.0; 3],
            target_keys: Vec::new(),
            pole: None,
            weight: 0.0,
            weight_keys: Vec::new(),
            stretch_limit: 1.0,
            iterations: 16,
            ground_height: Some(0.0),
            ground_normal: [0.0, 1.0, 0.0],
            foot_offset: 0.0,
            grip_pose: None,
        });
        rig.sockets.push(Socket {
            id: format!("{side}_hand_socket"),
            bone: format!("{side}_hand"),
            translation: [0.0; 3],
            rotation_euler_deg: [0.0; 3],
            scale: [1.0; 3],
            kind: "prop".to_string(),
            target: None,
        });
    }
    rig.sockets.push(Socket {
        id: "head_socket".to_string(),
        bone: "head".to_string(),
        translation: [0.0, 0.10 * h, 0.0],
        rotation_euler_deg: [0.0; 3],
        scale: [1.0; 3],
        kind: "text".to_string(),
        target: None,
    });
    for (name, kind, bone, range) in [
        ("jaw_open", "jaw", Some("jaw"), 30.0),
        ("eye_blink_left", "lid", None, 0.0),
        ("eye_blink_right", "lid", None, 0.0),
        ("brow_raise", "brow", None, 0.0),
        ("viseme_aa", "viseme", Some("jaw"), 18.0),
        ("viseme_ee", "viseme", None, 0.0),
        ("viseme_oo", "viseme", Some("jaw"), 10.0),
    ] {
        rig.facial_channels.push(FacialChannel {
            name: name.to_string(),
            kind: kind.to_string(),
            min: 0.0,
            max: 1.0,
            default_value: 0.0,
            keys: Vec::new(),
            morph_target: Some(name.to_string()),
            bone: bone.map(str::to_string),
            bone_axis: [1.0, 0.0, 0.0],
            bone_range_deg: range,
        });
    }
    rig.poses.push(RigPose {
        id: "grip".to_string(),
        name: "Grip".to_string(),
        bones: vec![],
        facial: vec![],
        thumbnail_svg: None,
    });
    rig.poses.push(RigPose {
        id: "wave".to_string(),
        name: "Wave".to_string(),
        bones: vec![
            PoseBone {
                bone: "right_upper_arm".to_string(),
                translation: None,
                rotation_euler_deg: Some([0.0, 0.0, -150.0]),
                scale: None,
            },
            PoseBone {
                bone: "right_forearm".to_string(),
                translation: None,
                rotation_euler_deg: Some([0.0, -25.0, 0.0]),
                scale: None,
            },
        ],
        facial: vec![ChannelValue {
            name: "brow_raise".to_string(),
            value: 0.6,
        }],
        thumbnail_svg: None,
    });
    rig.normalize();
    rig
}

/// Quadruped template (fox-like proportions): front legs as
/// arm chains, hind legs, tail chain with spring hook.
pub fn quadruped_template(length: f32) -> Rig {
    let l = length.max(0.1);
    let mut rig = Rig::new("quadruped");
    rig.profile = "quadruped".to_string();
    template_bone(&mut rig, "root", None, [0.0, 0.0, 0.0], "root");
    template_bone(
        &mut rig,
        "hips",
        Some("root"),
        [0.0, 0.45 * l, -0.35 * l],
        "hips",
    );
    template_bone(
        &mut rig,
        "spine",
        Some("hips"),
        [0.0, 0.04 * l, 0.30 * l],
        "spine",
    );
    template_bone(
        &mut rig,
        "chest",
        Some("spine"),
        [0.0, 0.0, 0.28 * l],
        "chest",
    );
    template_bone(
        &mut rig,
        "neck",
        Some("chest"),
        [0.0, 0.10 * l, 0.18 * l],
        "neck",
    );
    template_bone(
        &mut rig,
        "head",
        Some("neck"),
        [0.0, 0.08 * l, 0.14 * l],
        "head",
    );
    template_bone(
        &mut rig,
        "tail_01",
        Some("hips"),
        [0.0, 0.06 * l, -0.12 * l],
        "tail",
    );
    template_bone(
        &mut rig,
        "tail_02",
        Some("tail_01"),
        [0.0, 0.02 * l, -0.22 * l],
        "tail",
    );
    template_bone(
        &mut rig,
        "tail_03",
        Some("tail_02"),
        [0.0, -0.04 * l, -0.22 * l],
        "tail",
    );
    for (side, sign) in [("left", 1.0f32), ("right", -1.0)] {
        template_bone(
            &mut rig,
            &format!("{side}_upper_arm"),
            Some("chest"),
            [sign * 0.10 * l, -0.05 * l, 0.05 * l],
            &format!("{side}_upper_arm"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_forearm"),
            Some(&format!("{side}_upper_arm")),
            [0.0, -0.24 * l, 0.0],
            &format!("{side}_forearm"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_hand"),
            Some(&format!("{side}_forearm")),
            [0.0, -0.20 * l, 0.02 * l],
            &format!("{side}_hand"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_upper_leg"),
            Some("hips"),
            [sign * 0.10 * l, -0.02 * l, 0.0],
            &format!("{side}_upper_leg"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_lower_leg"),
            Some(&format!("{side}_upper_leg")),
            [0.0, -0.22 * l, 0.04 * l],
            &format!("{side}_lower_leg"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_foot"),
            Some(&format!("{side}_lower_leg")),
            [0.0, -0.20 * l, -0.02 * l],
            &format!("{side}_foot"),
        );
        template_bone(
            &mut rig,
            &format!("{side}_toe"),
            Some(&format!("{side}_foot")),
            [0.0, -0.03 * l, 0.08 * l],
            &format!("{side}_toe"),
        );
    }
    rig.spring_bones.push(SpringBone {
        bone: "tail_02".to_string(),
        stiffness: 0.30,
        damping: 0.85,
        gravity: [0.0, -0.5, 0.0],
    });
    rig.normalize();
    rig
}

/// Prop rig golden case (RM-1386): hinged door/lantern chain.
pub fn prop_template() -> Rig {
    let mut rig = Rig::new("prop");
    rig.profile = "generic".to_string();
    template_bone(&mut rig, "prop_root", None, [0.0, 0.0, 0.0], "root");
    template_bone(
        &mut rig,
        "hinge",
        Some("prop_root"),
        [0.0, 1.0, 0.0],
        "accessory",
    );
    template_bone(
        &mut rig,
        "swing",
        Some("hinge"),
        [0.0, -0.5, 0.0],
        "accessory",
    );
    if let Some(hinge) = rig.bones.iter_mut().find(|b| b.id == "hinge") {
        hinge.limits = Some(JointLimit::hinge(1, -120.0, 120.0));
    }
    rig.sockets.push(Socket {
        id: "prop_socket".to_string(),
        bone: "swing".to_string(),
        translation: [0.0, -0.25, 0.0],
        rotation_euler_deg: [0.0; 3],
        scale: [1.0; 3],
        kind: "effect".to_string(),
        target: None,
    });
    rig.spring_bones.push(SpringBone {
        bone: "swing".to_string(),
        stiffness: 0.20,
        damping: 0.90,
        gravity: [0.0, -1.0, 0.0],
    });
    rig.normalize();
    rig
}

// ---------------------------------------------------------------------
// Guided auto-rigging (RM-1369): heuristic, confidence-labeled.
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoRigReport {
    pub rig: Rig,
    pub mappings: Vec<RoleMapping>,
    /// Overall confidence 0..1 (landmark-guided > bounds-only).
    pub confidence: f32,
    pub notes: Vec<String>,
}

/// Generate a humanoid rig from mesh bounds plus optional
/// named landmarks (role -> position). Bounds-only placement
/// uses standard proportions and reports low confidence;
/// landmarks raise it. This is a guided heuristic, not
/// mesh-analysis auto-rigging — labeled as such.
pub fn auto_rig_humanoid(
    bounds_min: [f32; 3],
    bounds_max: [f32; 3],
    landmarks: &HashMap<String, [f32; 3]>,
) -> AutoRigReport {
    let height = (bounds_max[1] - bounds_min[1]).abs().max(0.01);
    let mut rig = humanoid_template(height);
    rig.id = "auto-rig".to_string();
    rig.name = "auto-rig".to_string();
    // Shift root to bounds center-bottom.
    let center_x = (bounds_min[0] + bounds_max[0]) / 2.0;
    let center_z = (bounds_min[2] + bounds_max[2]) / 2.0;
    if let Some(root) = rig.bones.iter_mut().find(|b| b.id == "root") {
        root.rest_translation = [center_x, bounds_min[1], center_z];
    }
    // Landmarks override bone world positions by adjusting
    // local translations root-down.
    let mut mappings = Vec::new();
    let mut by_depth: Vec<(String, usize)> = rig
        .bones
        .iter()
        .map(|b| (b.id.clone(), rig.ancestor_chain(&b.id).len()))
        .collect();
    by_depth.sort_by_key(|(_, depth)| *depth);
    let order: Vec<String> = by_depth.into_iter().map(|(id, _)| id).collect();
    for bone_id in order {
        let role = rig
            .bone(&bone_id)
            .map(|b| b.role.clone())
            .unwrap_or_default();
        if let Some(target) = landmarks.get(&role) {
            let worlds = rig.rest_world();
            let current = worlds
                .iter()
                .find(|w| w.id == bone_id)
                .map(|w| w.position)
                .unwrap_or([0.0; 3]);
            let parent_rotation = rig
                .bone(&bone_id)
                .and_then(|b| b.parent.clone())
                .and_then(|parent| worlds.iter().find(|w| w.id == parent).map(|w| w.rotation))
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let delta_world = v_sub(*target, current);
            let delta_local = quat_rotate(quat_conj(parent_rotation), delta_world);
            if let Some(bone) = rig.bones.iter_mut().find(|b| b.id == bone_id) {
                bone.rest_translation = v_add(bone.rest_translation, delta_local);
            }
            mappings.push(RoleMapping {
                bone: bone_id,
                role,
                confidence: 0.95,
            });
        } else if !role.is_empty() {
            mappings.push(RoleMapping {
                bone: bone_id,
                role,
                confidence: 0.45,
            });
        }
    }
    for bone in &mut rig.bones {
        bone.bind_translation = [0.0; 3];
        bone.inverse_bind = None;
        bone.length = 0.0;
    }
    rig.normalize();
    let landmark_ratio = if mappings.is_empty() {
        0.0
    } else {
        mappings.iter().filter(|m| m.confidence > 0.9).count() as f32 / mappings.len() as f32
    };
    let confidence = 0.45 + 0.5 * landmark_ratio;
    AutoRigReport {
        rig,
        mappings,
        confidence,
        notes: vec![
            "heuristic placement from bounds + landmarks; review joint positions before skinning"
                .to_string(),
            format!("landmark coverage {:.0}%", landmark_ratio * 100.0),
        ],
    }
}

// ---------------------------------------------------------------------
// Health report (RM-1370), clip validation (RM-1379),
// debug overlay (RM-1384), diff/export/migration
// (RM-1381, RM-1393, RM-1394, RM-1398).
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigHealthReport {
    pub rig: String,
    pub bones: usize,
    pub roots: usize,
    pub max_depth: usize,
    pub skins: usize,
    pub ik_chains: usize,
    pub constraints: usize,
    pub sockets: usize,
    pub poses: usize,
    pub profile: ProfileReport,
    pub weight_report: Option<WeightReport>,
    pub diagnostics: Vec<RigDiagnostic>,
    /// 0..1 health score (errors and warnings deduct).
    pub score: f32,
    pub healthy: bool,
}

pub fn rig_health(rig: &Rig, weights: Option<&[Influences]>, profile: &str) -> RigHealthReport {
    let mut diagnostics = validate_rig(rig);
    let weight_report = weights.map(|vertices| {
        let max_influences = rig
            .skins
            .iter()
            .map(|s| s.max_influences)
            .max()
            .unwrap_or(4);
        let report = validate_weights(vertices, max_influences);
        diagnostics.extend(report.diagnostics.iter().cloned());
        report
    });
    let worlds = rig.rest_world();
    let errors = diagnostics.iter().filter(|d| d.is_error()).count();
    let warnings = diagnostics.len() - errors;
    let score = (1.0 - 0.25 * errors as f32 - 0.05 * warnings as f32).clamp(0.0, 1.0);
    RigHealthReport {
        rig: rig.id.clone(),
        bones: rig.bones.len(),
        roots: rig.roots().len(),
        max_depth: worlds.iter().map(|w| w.depth).max().unwrap_or(0),
        skins: rig.skins.len(),
        ik_chains: rig.ik_chains.len(),
        constraints: rig.constraints.len(),
        sockets: rig.sockets.len(),
        poses: rig.poses.len(),
        profile: profile_report(rig, profile),
        weight_report,
        diagnostics,
        score,
        healthy: errors == 0,
    }
}

/// Validate an animation clip's bone references and rotation
/// ranges against a rig (RM-1379).
pub fn validate_clip_against_rig(
    rig: &Rig,
    clip_name: &str,
    channels: &[(String, Vec<[f32; 4]>)],
) -> Vec<RigDiagnostic> {
    let mut out = Vec::new();
    for (bone_name, rotations) in channels {
        match rig.bone(bone_name) {
            None => out.push(RigDiagnostic::error(
                "rig_clip_unknown_bone",
                format!("clip '{clip_name}' drives unknown bone '{bone_name}'"),
                None,
            )),
            Some(bone) => {
                if let Some(limit) = &bone.limits {
                    if limit.enabled {
                        for rotation in rotations {
                            let (_, changed) = limit.clamp_rotation(
                                bone.rest_rotation,
                                *rotation,
                                bone.rotation_order,
                            );
                            if changed {
                                out.push(RigDiagnostic::warning(
                                    "rig_clip_exceeds_limits",
                                    format!(
                                        "clip '{clip_name}' bone '{bone_name}' exceeds joint limits"
                                    ),
                                    Some(&bone.id),
                                ));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Debug overlay data (RM-1384): bone segments, axes, limit
/// info, sockets, IK targets — renderer/editor draw this.
/// (bone id, x axis, y axis, z axis) in model space.
pub type BoneAxes = (String, [f32; 3], [f32; 3], [f32; 3]);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigDebugOverlay {
    pub segments: Vec<([f32; 3], [f32; 3], String)>,
    pub joints: Vec<([f32; 3], String)>,
    pub axes: Vec<BoneAxes>,
    pub limits: Vec<(String, [f32; 3], [f32; 3])>,
    pub sockets: Vec<(String, [f32; 3])>,
    pub ik_targets: Vec<(String, [f32; 3], f32)>,
    pub constraint_lines: Vec<(String, [f32; 3], [f32; 3])>,
}

pub fn rig_debug_overlay(rig: &Rig, pose: &LocalPose, frame: u64) -> RigDebugOverlay {
    let worlds = rig.world_transforms(pose);
    let position_of = |id: &str| {
        worlds
            .iter()
            .find(|w| w.id == id || w.name == id)
            .map(|w| w.position)
    };
    let mut overlay = RigDebugOverlay {
        segments: Vec::new(),
        joints: Vec::new(),
        axes: Vec::new(),
        limits: Vec::new(),
        sockets: Vec::new(),
        ik_targets: Vec::new(),
        constraint_lines: Vec::new(),
    };
    for bone in &rig.bones {
        if let Some(position) = position_of(&bone.id) {
            overlay.joints.push((position, bone.id.clone()));
            if let Some(parent) = &bone.parent {
                if let Some(parent_position) = position_of(parent) {
                    overlay
                        .segments
                        .push((parent_position, position, bone.id.clone()));
                }
            }
            if let Some(world) = worlds.iter().find(|w| w.id == bone.id) {
                overlay.axes.push((
                    bone.id.clone(),
                    quat_rotate(world.rotation, [1.0, 0.0, 0.0]),
                    quat_rotate(world.rotation, [0.0, 1.0, 0.0]),
                    quat_rotate(world.rotation, [0.0, 0.0, 1.0]),
                ));
            }
            if let Some(limit) = &bone.limits {
                overlay
                    .limits
                    .push((bone.id.clone(), limit.min_deg, limit.max_deg));
            }
        }
    }
    for socket in &rig.sockets {
        if let Some((position, _, _)) = socket_world(rig, &worlds, socket) {
            overlay.sockets.push((socket.id.clone(), position));
        }
    }
    for chain in &rig.ik_chains {
        overlay.ik_targets.push((
            chain.id.clone(),
            chain.target_at(frame),
            chain.weight_at(frame),
        ));
    }
    for constraint in &rig.constraints {
        if let (Some(bone_position), Some(source)) = (
            position_of(&constraint.bone),
            constraint
                .source_bone
                .as_deref()
                .and_then(position_of)
                .or(constraint.target_position),
        ) {
            overlay
                .constraint_lines
                .push((constraint.id.clone(), bone_position, source));
        }
    }
    overlay
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RigDiff {
    pub added_bones: Vec<String>,
    pub removed_bones: Vec<String>,
    pub reparented: Vec<String>,
    pub bind_changed: Vec<String>,
    pub role_changed: Vec<String>,
    pub weight_total_before: f32,
    pub weight_total_after: f32,
}

/// Semantic rig diff (RM-1393).
pub fn rig_diff(
    before: &Rig,
    after: &Rig,
    weights_before: Option<&[Influences]>,
    weights_after: Option<&[Influences]>,
) -> RigDiff {
    let mut diff = RigDiff::default();
    for bone in &after.bones {
        match before.bone(&bone.id) {
            None => diff.added_bones.push(bone.id.clone()),
            Some(old) => {
                if old.parent != bone.parent {
                    diff.reparented.push(bone.id.clone());
                }
                if v_len(v_sub(old.bind_translation, bone.bind_translation)) > 1e-5
                    || old.rest_translation != bone.rest_translation
                {
                    diff.bind_changed.push(bone.id.clone());
                }
                if old.role != bone.role {
                    diff.role_changed.push(bone.id.clone());
                }
            }
        }
    }
    for bone in &before.bones {
        if after.bone(&bone.id).is_none() {
            diff.removed_bones.push(bone.id.clone());
        }
    }
    let total = |weights: Option<&[Influences]>| {
        weights
            .map(|vertices| {
                vertices
                    .iter()
                    .flat_map(|influences| influences.iter().map(|(_, w)| *w))
                    .sum()
            })
            .unwrap_or(0.0)
    };
    diff.weight_total_before = total(weights_before);
    diff.weight_total_after = total(weights_after);
    diff
}

/// Normalized rig export (RM-1381) with documented
/// conventions.
pub fn export_rig_json(rig: &Rig) -> serde_json::Value {
    serde_json::json!({
        "format": "rustmotion-rig",
        "version": RIG_SCHEMA_VERSION,
        "coordinate_system": "right-handed, Y-up, model units of source asset",
        "quaternion_order": "xyzw",
        "weight_convention": "normalized, sum to 1, max influences per skin binding",
        "bone_count": rig.bones.len(),
        "rig": rig,
    })
}

pub fn import_rig_json(value: &serde_json::Value) -> Result<Rig, String> {
    let format = value.get("format").and_then(|v| v.as_str()).unwrap_or("");
    if format != "rustmotion-rig" {
        return Err(format!("unsupported rig format '{format}'"));
    }
    let version = value.get("version").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if version > RIG_SCHEMA_VERSION {
        return Err(format!(
            "rig export version {version} newer than supported {RIG_SCHEMA_VERSION}"
        ));
    }
    let rig_value = value.get("rig").ok_or("rig export missing 'rig'")?;
    let mut rig: Rig =
        serde_json::from_value(rig_value.clone()).map_err(|e| format!("invalid rig: {e}"))?;
    if version < RIG_SCHEMA_VERSION {
        rig = migrate_rig(rig);
    }
    rig.normalize();
    let errors: Vec<String> = validate_rig(&rig)
        .into_iter()
        .filter(|d| d.is_error())
        .map(|d| d.message)
        .collect();
    if errors.is_empty() {
        Ok(rig)
    } else {
        Err(errors.join("; "))
    }
}

/// Migrate an older rig to the current schema (RM-1394):
/// v0 bones may lack IDs/roles/bind data.
pub fn migrate_rig(mut rig: Rig) -> Rig {
    if rig.schema_version < 1 {
        for bone in &mut rig.bones {
            if bone.id.is_empty() {
                bone.id = bone.name.clone();
            }
            if bone.role.is_empty() {
                if let Some((role, _)) = detect_role(&bone.name) {
                    bone.role = role;
                }
            }
        }
        rig.schema_version = RIG_SCHEMA_VERSION;
    }
    rig.normalize();
    rig
}

/// Verify an exported rig against its source (RM-1398):
/// bone counts, names, and weight totals.
pub fn verify_rig_export(
    source: &Rig,
    exported: &serde_json::Value,
    weights: Option<&[Influences]>,
) -> Result<serde_json::Value, String> {
    let imported = import_rig_json(exported)?;
    let weight_total: f32 = weights
        .map(|vertices| {
            vertices
                .iter()
                .flat_map(|influences| influences.iter().map(|(_, w)| *w))
                .sum()
        })
        .unwrap_or(0.0);
    let ok = imported.bones.len() == source.bones.len()
        && imported
            .bones
            .iter()
            .zip(source.bones.iter())
            .all(|(a, b)| a.id == b.id && a.name == b.name);
    Ok(serde_json::json!({
        "ok": ok,
        "source_bones": source.bones.len(),
        "exported_bones": imported.bones.len(),
        "weight_total": weight_total,
        "vertices": weights.map(|w| w.len()).unwrap_or(0),
    }))
}

// ---------------------------------------------------------------------
// LOD simplification (RM-1377), ragdoll generation (RM-1378),
// visemes (RM-1374), spring step (RM-1376), skinning cache
// (RM-1397), deformation cost (RM-1387).
// ---------------------------------------------------------------------

/// Simplify a rig to an LOD: keep listed bones (or the most
/// important roles up to `max_bones`), reparent kept bones to
/// their nearest kept ancestor, and return a joint remap for
/// weight transfer (removed joint -> kept ancestor index).
pub fn simplify_rig(rig: &Rig, lod: &RigLod) -> (Rig, HashMap<usize, usize>) {
    let importance = |bone: &Bone| -> i32 {
        let role = if bone.role.is_empty() {
            detect_role(&bone.name).map(|(r, _)| r).unwrap_or_default()
        } else {
            bone.role.clone()
        };
        match role.as_str() {
            "root" | "hips" | "spine" | "chest" | "neck" | "head" => 100,
            "left_upper_arm" | "right_upper_arm" | "left_upper_leg" | "right_upper_leg" => 80,
            "left_forearm" | "right_forearm" | "left_lower_leg" | "right_lower_leg" => 70,
            "left_hand" | "right_hand" | "left_foot" | "right_foot" => 60,
            "tail" => 40,
            _ => 10,
        }
    };
    let mut keep: HashSet<String> = if lod.keep_bones.is_empty() {
        let mut ranked: Vec<&Bone> = rig.bones.iter().collect();
        ranked.sort_by_key(|bone| -importance(bone));
        let limit = if lod.max_bones == 0 {
            ranked.len()
        } else {
            (lod.max_bones as usize).min(ranked.len())
        };
        ranked[..limit].iter().map(|b| b.id.clone()).collect()
    } else {
        lod.keep_bones.iter().cloned().collect()
    };
    // Roots always survive so the hierarchy stays connected.
    for root in rig.roots() {
        keep.insert(root.id.clone());
    }
    let worlds = rig.rest_world();
    let world_of = |id: &str| worlds.iter().find(|w| w.id == id);
    let mut simplified = Rig::new(&format!("{}-{}", rig.id, lod.name));
    simplified.profile = rig.profile.clone();
    simplified.character = rig.character.clone();
    simplified.skinning_mode = rig.skinning_mode;
    // Kept bones in original order, rest transforms recomputed
    // against the nearest kept ancestor's world transform.
    let mut new_index: HashMap<String, usize> = HashMap::new();
    for bone in &rig.bones {
        if !keep.contains(&bone.id) {
            continue;
        }
        let chain = rig.ancestor_chain(&bone.id);
        let kept_ancestor = chain[..chain.len().saturating_sub(1)]
            .iter()
            .rev()
            .find(|id| keep.contains(*id))
            .cloned();
        let world = world_of(&bone.id).expect("world for bone");
        let (rest_translation, rest_rotation) = match &kept_ancestor {
            Some(ancestor) => {
                let parent_world = world_of(ancestor).expect("ancestor world");
                let relative = mat_inverse(parent_world.matrix)
                    .map(|inv| mat_mul(inv, world.matrix))
                    .unwrap_or(world.matrix);
                let (t, q, _) = mat_decompose(relative);
                (t, q)
            }
            None => (world.position, world.rotation),
        };
        let mut kept = bone.clone();
        kept.parent = kept_ancestor;
        kept.rest_translation = rest_translation;
        kept.rest_rotation = rest_rotation;
        kept.length = 0.0;
        new_index.insert(bone.id.clone(), simplified.bones.len());
        simplified.bones.push(kept);
    }
    // Joint remap: every original joint maps to itself when
    // kept, else its nearest kept ancestor.
    let mut remap: HashMap<usize, usize> = HashMap::new();
    for (index, bone) in rig.bones.iter().enumerate() {
        let chain = rig.ancestor_chain(&bone.id);
        let target = chain
            .iter()
            .rev()
            .find(|id| keep.contains(*id))
            .and_then(|id| new_index.get(id).copied())
            .unwrap_or(0);
        remap.insert(index, target);
    }
    simplified.normalize();
    (simplified, remap)
}

/// Remap vertex influences through an LOD joint remap,
/// merging weights that land on the same joint.
pub fn remap_weights(vertices: &[Influences], remap: &HashMap<usize, usize>) -> Vec<Influences> {
    vertices
        .iter()
        .map(|influences| {
            let mut merged: HashMap<usize, f32> = HashMap::new();
            for (joint, weight) in influences {
                let target = remap.get(joint).copied().unwrap_or(*joint);
                *merged.entry(target).or_insert(0.0) += weight;
            }
            let mut out: Influences = merged.into_iter().collect();
            out.sort_by_key(|(joint, _)| *joint);
            normalize_weights(&out)
        })
        .collect()
}

/// One generated ragdoll body (capsule along the bone).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagdollBody {
    pub bone: String,
    pub parent: Option<String>,
    pub radius: f32,
    pub length: f32,
    pub mass: f32,
    pub limit_min_deg: [f32; 3],
    pub limit_max_deg: [f32; 3],
}

/// Generate ragdoll bodies from a rig (RM-1378 generation
/// half; physics simulation is workstream 10). Blend-to-
/// animation recovery uses `ragdoll_recovery_weight`.
pub fn generate_ragdoll(rig: &Rig, density: f32) -> Vec<RagdollBody> {
    rig.bones
        .iter()
        .filter(|bone| bone.parent.is_some())
        .map(|bone| {
            let length = bone.length.max(0.05);
            let radius = (length * 0.18).clamp(0.02, 0.25);
            let volume = std::f32::consts::PI * radius * radius * length;
            let (min, max) = match &bone.limits {
                Some(limit) => (limit.min_deg, limit.max_deg),
                None => ([-60.0, -60.0, -60.0], [60.0, 60.0, 60.0]),
            };
            RagdollBody {
                bone: bone.id.clone(),
                parent: bone.parent.clone(),
                radius,
                length,
                mass: (volume * density).max(0.01),
                limit_min_deg: min,
                limit_max_deg: max,
            }
        })
        .collect()
}

/// Blend-to-animation recovery envelope: 0 = full ragdoll,
/// 1 = full animation, smoothstep over the recovery window.
pub fn ragdoll_recovery_weight(frame: u64, start_frame: u64, duration_frames: u64) -> f32 {
    if duration_frames == 0 || frame < start_frame {
        return 0.0;
    }
    let t = ((frame - start_frame) as f32 / duration_frames as f32).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Viseme channel weights for a phoneme label (RM-1374).
pub fn viseme_weights(phoneme: &str) -> Vec<ChannelValue> {
    let table: &[(&str, f32)] = match phoneme.to_lowercase().as_str() {
        "aa" | "a" | "ah" => &[("viseme_aa", 1.0), ("jaw_open", 0.8)],
        "ee" | "e" | "i" => &[("viseme_ee", 1.0), ("jaw_open", 0.25)],
        "oo" | "o" | "u" => &[("viseme_oo", 1.0), ("jaw_open", 0.45)],
        "m" | "b" | "p" => &[("viseme_ee", 0.3), ("jaw_open", 0.0)],
        "f" | "v" => &[("viseme_ee", 0.5), ("jaw_open", 0.15)],
        "s" | "z" | "sh" => &[("viseme_ee", 0.7), ("jaw_open", 0.2)],
        _ => &[("jaw_open", 0.1)],
    };
    table
        .iter()
        .map(|(name, value)| ChannelValue {
            name: name.to_string(),
            value: *value,
        })
        .collect()
}

/// One deterministic spring-bone integration step (verlet).
/// State is (position, previous position) of the bone tip.
pub fn spring_step(
    position: [f32; 3],
    previous: [f32; 3],
    anchor_tip: [f32; 3],
    spring: &SpringBone,
    dt: f32,
) -> ([f32; 3], [f32; 3]) {
    let velocity = v_scale(v_sub(position, previous), spring.damping.clamp(0.0, 1.0));
    let pull = v_scale(
        v_sub(anchor_tip, position),
        spring.stiffness.clamp(0.0, 1.0),
    );
    let gravity = v_scale(spring.gravity, dt * dt);
    let next = v_add(v_add(position, velocity), v_add(pull, gravity));
    (next, position)
}

/// Skinning cache key (RM-1397): digests of mesh, bone pose,
/// and weights; a hit requires all three to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkinningCacheKey {
    pub mesh_digest: u64,
    pub bone_digest: u64,
    pub weight_digest: u64,
}

fn fnv1a(bytes: impl Iterator<Item = u8>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn skinning_cache_key(
    positions: &[[f32; 3]],
    joint_matrices: &[[f32; 16]],
    weights: &[Influences],
) -> SkinningCacheKey {
    SkinningCacheKey {
        mesh_digest: fnv1a(
            positions
                .iter()
                .flat_map(|p| p.iter().flat_map(|v| v.to_bits().to_le_bytes())),
        ),
        bone_digest: fnv1a(
            joint_matrices
                .iter()
                .flat_map(|m| m.iter().flat_map(|v| v.to_bits().to_le_bytes())),
        ),
        weight_digest: fnv1a(weights.iter().flat_map(|influences| {
            influences.iter().flat_map(|(joint, weight)| {
                joint
                    .to_le_bytes()
                    .into_iter()
                    .chain(weight.to_bits().to_le_bytes())
            })
        })),
    }
}

/// Deformation cost estimate (RM-1387): operations model for
/// bone/influence scaling reports.
pub fn deformation_cost(bones: usize, vertices: usize, influences_per_vertex: f32) -> u64 {
    let joint_matrices = bones as u64 * 64;
    let skinning = (vertices as f32 * influences_per_vertex.max(1.0) * 28.0) as u64;
    joint_matrices + skinning
}

// ---------------------------------------------------------------------
// Project integration.
// ---------------------------------------------------------------------

impl crate::Project {
    /// Structural rig problems (errors only) for the
    /// single-scene form; multi-scene projects validate per
    /// materialized scene.
    pub fn validate_rigs(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut rig_ids: HashSet<&str> = HashSet::new();
        for rig in &self.rigs {
            if !rig_ids.insert(rig.id.as_str()) {
                problems.push(format!("duplicate rig id '{}'", rig.id));
            }
            if let Some(character) = &rig.character {
                if !self.characters.iter().any(|c| &c.id == character) {
                    problems.push(format!(
                        "rig '{}' bound to unknown character '{character}'",
                        rig.id
                    ));
                }
            }
            for diagnostic in validate_rig(rig) {
                if diagnostic.is_error() {
                    problems.push(format!(
                        "rig '{}': [{}] {}",
                        rig.id, diagnostic.code, diagnostic.message
                    ));
                }
            }
        }
        problems
    }

    /// Rig bound to a character id, if any.
    pub fn rig_for_character(&self, character: &str) -> Option<&Rig> {
        self.rigs
            .iter()
            .find(|rig| rig.character.as_deref() == Some(character))
    }

    pub fn rig(&self, id: &str) -> Option<&Rig> {
        self.rigs.iter().find(|rig| rig.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() < eps, "{a} != {b}");
    }

    fn chain_rig() -> Rig {
        let mut rig = Rig::new("chain");
        template_bone(&mut rig, "root", None, [0.0, 0.0, 0.0], "root");
        template_bone(
            &mut rig,
            "upper",
            Some("root"),
            [0.0, 1.0, 0.0],
            "left_upper_leg",
        );
        template_bone(
            &mut rig,
            "lower",
            Some("upper"),
            [0.0, 1.0, 0.0],
            "left_lower_leg",
        );
        template_bone(
            &mut rig,
            "foot",
            Some("lower"),
            [0.0, 1.0, 0.0],
            "left_foot",
        );
        rig.normalize();
        rig
    }

    #[test]
    fn hierarchy_validation_catches_cycles_orphans_duplicates() {
        let mut rig = chain_rig();
        assert!(validate_rig(&rig).iter().all(|d| !d.is_error()));
        rig.bones[1].parent = Some("foot".to_string());
        let codes: Vec<String> = validate_rig(&rig).into_iter().map(|d| d.code).collect();
        assert!(codes.iter().any(|c| c == "rig_bone_cycle"), "{codes:?}");
        let mut rig = chain_rig();
        rig.bones[1].parent = Some("ghost".to_string());
        let codes: Vec<String> = validate_rig(&rig).into_iter().map(|d| d.code).collect();
        assert!(codes.iter().any(|c| c == "rig_orphan_bone"), "{codes:?}");
        let mut rig = chain_rig();
        rig.bones.push(rig.bones[1].clone());
        let codes: Vec<String> = validate_rig(&rig).into_iter().map(|d| d.code).collect();
        assert!(
            codes.iter().any(|c| c == "rig_duplicate_bone_id"),
            "{codes:?}"
        );
    }

    #[test]
    fn fk_spaces_and_bind_tools() {
        let mut rig = chain_rig();
        let worlds = rig.rest_world();
        close(worlds[3].position[1], 3.0, 1e-5);
        let mut pose = reset_to_bind(&rig);
        pose.insert(
            "upper".to_string(),
            (
                [0.0, 1.0, 0.0],
                euler_deg_to_quat_order([0.0, 0.0, 90.0], RotationOrder::Xyz),
                [1.0; 3],
            ),
        );
        let (world_t, _, _) =
            bone_transform_in_space(&rig, &pose, "foot", BoneSpace::World).expect("world");
        // Rotating upper +90 about Z swings the leg to -X.
        close(world_t[0], -2.0, 1e-4);
        close(world_t[1], 1.0, 1e-4);
        let deltas = bind_pose_delta(&rig, &pose);
        let upper = deltas.iter().find(|d| d.bone == "upper").expect("delta");
        close(upper.rotation_degrees, 90.0, 0.1);
        let previous = capture_bind_pose(&mut rig, &pose);
        assert_eq!(previous.len(), 4);
        let worlds = rig.rest_world();
        close(worlds[3].position[0], -2.0, 1e-4);
        assert!(rig.bones[3].inverse_bind.is_some());
    }

    #[test]
    fn role_detection_across_conventions() {
        assert_eq!(detect_role("b_LeftForeArm_010").unwrap().0, "left_forearm");
        assert_eq!(detect_role("b_LeftLeg01_015").unwrap().0, "left_upper_leg");
        assert_eq!(detect_role("b_LeftLeg02_016").unwrap().0, "left_lower_leg");
        assert_eq!(detect_role("b_LeftFoot01_017").unwrap().0, "left_foot");
        assert_eq!(detect_role("b_LeftFoot02_018").unwrap().0, "left_toe");
        assert_eq!(detect_role("b_Head_05").unwrap().0, "head");
        assert_eq!(detect_role("b_Hip_01").unwrap().0, "hips");
        assert_eq!(detect_role("b_Tail02_013").unwrap().0, "tail");
        assert_eq!(
            detect_role("mixamorig:LeftArm").unwrap().0,
            "left_upper_arm"
        );
        assert_eq!(
            detect_role("mixamorig:LeftForeArm").unwrap().0,
            "left_forearm"
        );
        assert_eq!(detect_role("DEF-thigh.L").unwrap().0, "left_upper_leg");
        assert_eq!(detect_role("hand.R").unwrap().0, "right_hand");
        assert!(detect_role("b_Root_00").unwrap().1 > 0.9);
    }

    #[test]
    fn humanoid_template_profile_complete() {
        let rig = humanoid_template(1.7);
        let report = profile_report(&rig, "humanoid");
        assert!(
            report.missing_required.is_empty(),
            "{:?}",
            report.missing_required
        );
        assert!(report.score > 0.95);
        assert!(validate_rig(&rig).iter().all(|d| !d.is_error()));
        let quad = quadruped_template(1.2);
        let report = profile_report(&quad, "quadruped");
        assert!(
            report.missing_required.is_empty(),
            "{:?}",
            report.missing_required
        );
        assert!(validate_rig(&prop_template()).iter().all(|d| !d.is_error()));
    }

    #[test]
    fn joint_limits_clamp_and_stiffness() {
        let limit = JointLimit::hinge(0, 0.0, 90.0);
        let rest = [0.0, 0.0, 0.0, 1.0];
        let bent = euler_deg_to_quat_order([140.0, 0.0, 0.0], RotationOrder::Xyz);
        let (clamped, changed) = limit.clamp_rotation(rest, bent, RotationOrder::Xyz);
        assert!(changed);
        let euler = quat_to_euler_deg_order(clamped, RotationOrder::Xyz);
        close(euler[0], 90.0, 0.5);
        let negative = euler_deg_to_quat_order([-30.0, 0.0, 0.0], RotationOrder::Xyz);
        let (clamped, _) = limit.clamp_rotation(rest, negative, RotationOrder::Xyz);
        close(
            quat_to_euler_deg_order(clamped, RotationOrder::Xyz)[0],
            0.0,
            0.5,
        );
    }

    #[test]
    fn rotation_orders_roundtrip() {
        for order in [
            RotationOrder::Xyz,
            RotationOrder::Xzy,
            RotationOrder::Yxz,
            RotationOrder::Yzx,
            RotationOrder::Zxy,
            RotationOrder::Zyx,
        ] {
            let euler = [20.0, -35.0, 50.0];
            let q = euler_deg_to_quat_order(euler, order);
            let back = quat_to_euler_deg_order(q, order);
            let rebuilt = euler_deg_to_quat_order(back, order);
            let dot =
                (q[0] * rebuilt[0] + q[1] * rebuilt[1] + q[2] * rebuilt[2] + q[3] * rebuilt[3])
                    .abs();
            assert!(dot > 0.9999, "{order:?} euler {euler:?} back {back:?}");
        }
    }

    #[test]
    fn weight_validation_prune_exchange() {
        let vertices: Vec<Influences> = vec![
            vec![(0, 0.5), (1, 0.5)],
            vec![],
            vec![(0, 0.2), (1, 0.2), (2, 0.2), (3, 0.2), (4, 0.2)],
            vec![(0, 2.0)],
            vec![(0, 0.0), (1, 1.0)],
        ];
        let report = validate_weights(&vertices, 4);
        assert_eq!(report.unweighted, 1);
        assert_eq!(report.excessive_influences, 1);
        assert_eq!(report.non_normalized, 1);
        assert_eq!(report.zero_weight_influences, 1);
        let pruned = prune_weights(&vertices[2], 2, 0.0);
        assert_eq!(pruned.len(), 2);
        close(pruned.iter().map(|(_, w)| w).sum::<f32>(), 1.0, 1e-6);
        let set = export_weight_set("mesh", "upper", &vertices, 0);
        let mut copy = vertices.clone();
        import_weight_set(&mut copy, 0, &set).expect("import");
        close(copy[0].iter().map(|(_, w)| w).sum::<f32>(), 1.0, 1e-6);
        let color = weight_color(1.0);
        assert!(color[0] > 0.9 && color[1] < 0.2);
        assert!(weight_color(0.0)[2] > 0.5);
    }

    #[test]
    fn lbs_and_dq_skinning() {
        let identity = mat_identity();
        let rotated = mat_from_trs(
            [0.0; 3],
            euler_deg_to_quat_order([0.0, 0.0, 180.0], RotationOrder::Xyz),
            [1.0; 3],
        );
        let matrices = vec![identity, rotated];
        let influences = vec![(0, 0.5), (1, 0.5)];
        let point = [1.0, 0.0, 0.0];
        // LBS collapses the 180-degree twist to the origin.
        let lbs = lbs_transform(point, &matrices, &influences);
        assert!(v_len(lbs) < 0.05, "lbs {lbs:?}");
        // DQ preserves radius: midpoint of the twist arc.
        let dq = dq_transform(point, &matrices, &influences);
        close(v_len(dq), 1.0, 1e-4);
        close(dq[1].abs(), 1.0, 1e-3);
        // Single influence: both agree.
        let single = vec![(1, 1.0)];
        let lbs = lbs_transform(point, &matrices, &single);
        let dq = dq_transform(point, &matrices, &single);
        close(lbs[0], dq[0], 1e-5);
        close(lbs[0], -1.0, 1e-5);
    }

    #[test]
    fn two_bone_ik_reaches_and_respects_pole() {
        let root = [0.0, 0.0, 0.0];
        let joint = [0.0, 1.0, 0.0];
        let end = [0.0, 2.0, 0.0];
        let (solved_joint, solved_end) = two_bone_ik(
            root,
            joint,
            end,
            [1.0, 1.0, 0.0],
            Some([0.0, 1.0, 5.0]),
            1.0,
        );
        close(v_len(v_sub(solved_end, [1.0, 1.0, 0.0])), 0.0, 1e-5);
        close(v_len(v_sub(solved_joint, root)), 1.0, 1e-5);
        close(v_len(v_sub(solved_end, solved_joint)), 1.0, 1e-5);
        assert!(
            solved_joint[2] > 0.1,
            "pole bends toward +Z: {solved_joint:?}"
        );
        // Unreachable without stretch: end at max reach.
        let (_, solved_end) = two_bone_ik(root, joint, end, [10.0, 0.0, 0.0], None, 1.0);
        close(v_len(solved_end), 2.0, 1e-5);
        // Stretch extends.
        let (_, solved_end) = two_bone_ik(root, joint, end, [3.0, 0.0, 0.0], None, 1.6);
        close(v_len(solved_end), 3.0, 1e-4);
    }

    #[test]
    fn fabrik_and_ccd_converge() {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 3.0, 0.0],
        ];
        let target = [1.5, 1.5, 0.5];
        let solved = fabrik_ik(&positions, target, 32, 1e-4);
        assert!(v_len(v_sub(solved[3], target)) < 1e-3, "{solved:?}");
        assert_eq!(solved[0], positions[0]);
        for pair in solved.windows(2) {
            close(v_len(v_sub(pair[1], pair[0])), 1.0, 1e-4);
        }
        let solved = ccd_ik(&positions, target, 64, 1e-4);
        assert!(v_len(v_sub(solved[3], target)) < 0.05, "{solved:?}");
        // Deterministic: same input, same output.
        assert_eq!(
            fabrik_ik(&positions, target, 32, 1e-4),
            fabrik_ik(&positions, target, 32, 1e-4)
        );
    }

    #[test]
    fn foot_plant_and_ground_alignment() {
        let target = foot_plant_target([2.0, 9.0, 3.0], 0.4, 0.05);
        assert_eq!(target, [2.0, 0.45, 3.0]);
        let aligned = ground_alignment([0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 1.0);
        close(aligned[3], 1.0, 1e-6);
        let tilted = ground_alignment([0.0, 0.0, 0.0, 1.0], v_norm([0.5, 1.0, 0.0]), 1.0);
        let up = quat_rotate(tilted, [0.0, 1.0, 0.0]);
        close(v_dot(up, v_norm([0.5, 1.0, 0.0])), 1.0, 1e-5);
    }

    #[test]
    fn retarget_between_proportions() {
        let source = humanoid_template(1.7);
        let target = humanoid_template(1.1);
        let mut pose = reset_to_bind(&source);
        // Raise right arm, move hips up.
        pose.insert(
            "right_upper_arm".to_string(),
            (
                source.bone("right_upper_arm").unwrap().rest_translation,
                euler_deg_to_quat_order([0.0, 0.0, 60.0], RotationOrder::Xyz),
                [1.0; 3],
            ),
        );
        let hips = source.bone("hips").unwrap().rest_translation;
        pose.insert(
            "hips".to_string(),
            (
                [hips[0] + 0.2, hips[1] + 0.1, hips[2]],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 3],
            ),
        );
        let (retargeted, report) =
            retarget_pose(&source, &target, &pose, RetargetOptions::default());
        assert!(report.mapped.len() >= 18, "{}", report.mapped.len());
        close(report.height_ratio, 1.1 / 1.7, 0.02);
        let arm = retargeted["right_upper_arm"].1;
        let euler = quat_to_euler_deg_order(arm, RotationOrder::Xyz);
        close(euler[2], 60.0, 0.5);
        let target_hips = target.bone("hips").unwrap().rest_translation;
        close(
            retargeted["hips"].0[0] - target_hips[0],
            0.2 * report.height_ratio,
            1e-4,
        );
        // In-place keeps XZ at rest.
        let (in_place, _) = retarget_pose(
            &source,
            &target,
            &pose,
            RetargetOptions {
                in_place: true,
                ..RetargetOptions::default()
            },
        );
        close(in_place["hips"].0[0], target_hips[0], 1e-6);
    }

    #[test]
    fn builder_graph_and_auto_rig() {
        let graph = RigBuilderGraph {
            nodes: vec![
                BuilderNode {
                    id: "body".to_string(),
                    kind: "biped".to_string(),
                    params: HashMap::from([("height".to_string(), "1.8".to_string())]),
                },
                BuilderNode {
                    id: "hat".to_string(),
                    kind: "socket".to_string(),
                    params: HashMap::from([
                        ("bone".to_string(), "head".to_string()),
                        ("y".to_string(), "0.2".to_string()),
                    ]),
                },
                BuilderNode {
                    id: "tail".to_string(),
                    kind: "chain".to_string(),
                    params: HashMap::from([
                        ("prefix".to_string(), "tail".to_string()),
                        ("count".to_string(), "3".to_string()),
                        ("parent".to_string(), "hips".to_string()),
                        ("role".to_string(), "tail".to_string()),
                    ]),
                },
            ],
            edges: vec![("hat".to_string(), "body".to_string())],
        };
        let rig = build_rig(&graph, "built").expect("build");
        assert!(rig.bone("head").is_some());
        assert_eq!(rig.sockets.len(), 4); // 2 hand + head template sockets + hat
        assert!(rig.bone("tail_02").is_some());
        let cyclic = RigBuilderGraph {
            nodes: graph.nodes.clone(),
            edges: vec![
                ("body".to_string(), "hat".to_string()),
                ("hat".to_string(), "body".to_string()),
            ],
        };
        assert!(build_rig(&cyclic, "bad").is_err());

        let bounds_only = auto_rig_humanoid([0.0, 0.0, 0.0], [0.6, 1.7, 0.4], &HashMap::new());
        assert!(bounds_only.confidence < 0.6);
        let mut landmarks = HashMap::new();
        landmarks.insert("head".to_string(), [0.3, 1.55, 0.2]);
        landmarks.insert("hips".to_string(), [0.3, 0.9, 0.2]);
        let guided = auto_rig_humanoid([0.0, 0.0, 0.0], [0.6, 1.7, 0.4], &landmarks);
        assert!(guided.confidence > bounds_only.confidence);
        let worlds = guided.rig.rest_world();
        let head = worlds.iter().find(|w| w.id == "head").unwrap();
        close(head.position[1], 1.55, 1e-4);
    }

    #[test]
    fn pose_library_blend_capture_thumbnail() {
        let rig = humanoid_template(1.7);
        let wave = rig.poses.iter().find(|p| p.id == "wave").unwrap().clone();
        let grip = rig.poses.iter().find(|p| p.id == "grip").unwrap().clone();
        let blended = blend_poses(&grip, &wave, 0.5);
        let arm = blended
            .bones
            .iter()
            .find(|b| b.bone == "right_upper_arm")
            .unwrap();
        close(arm.rotation_euler_deg.unwrap()[2], -75.0, 1e-4);
        let blend = PoseBlend {
            id: "b".to_string(),
            pose: "wave".to_string(),
            start_frame: 10,
            duration_frames: 100,
            weight: 1.0,
            mode: PoseBlendMode::Replace,
        };
        assert_eq!(blend.weight_at(5), 0.0);
        close(blend.weight_at(60), 1.0, 1e-6);
        assert!(blend.weight_at(15) < 1.0 && blend.weight_at(15) > 0.0);
        let svg = pose_thumbnail_svg(&rig, &wave);
        assert!(svg.starts_with("<svg") && svg.contains("<line"));
        let captured = capture_pose(&rig, &reset_to_bind(&rig), "rest", "Rest");
        assert_eq!(captured.bones.len(), rig.bones.len());
    }

    #[test]
    fn health_diff_export_migration() {
        let rig = humanoid_template(1.7);
        let health = rig_health(&rig, None, "humanoid");
        assert!(health.healthy, "{:?}", health.diagnostics);
        assert!(health.score > 0.9);
        let exported = export_rig_json(&rig);
        let imported = import_rig_json(&exported).expect("import");
        assert_eq!(imported.bones.len(), rig.bones.len());
        let verified = verify_rig_export(&rig, &exported, None).expect("verify");
        assert_eq!(verified["ok"], true);
        let mut changed = rig.clone();
        changed.bones.retain(|b| b.id != "jaw");
        let diff = rig_diff(&rig, &changed, None, None);
        assert_eq!(diff.removed_bones, vec!["jaw".to_string()]);
        // v0 migration assigns ids/roles.
        let mut old = Rig::new("old");
        old.schema_version = 0;
        let mut bone = Bone::new("b_Head_05", None, [0.0, 1.0, 0.0]);
        bone.id = String::new();
        old.bones.push(bone);
        let migrated = migrate_rig(old);
        assert_eq!(migrated.schema_version, RIG_SCHEMA_VERSION);
        assert_eq!(migrated.bones[0].role, "head");
    }

    #[test]
    fn lod_simplify_and_weight_remap() {
        let rig = humanoid_template(1.7);
        let lod = RigLod {
            name: "lod1".to_string(),
            keep_bones: vec![],
            max_bones: 12,
        };
        let (simplified, remap) = simplify_rig(&rig, &lod);
        assert!(simplified.bones.len() <= 13, "{}", simplified.bones.len());
        assert!(validate_rig(&simplified).iter().all(|d| !d.is_error()));
        let vertices: Vec<Influences> = vec![vec![(0, 0.5), (5, 0.5)], vec![(3, 1.0)]];
        let remapped = remap_weights(&vertices, &remap);
        for influences in &remapped {
            close(influences.iter().map(|(_, w)| w).sum::<f32>(), 1.0, 1e-6);
        }
        // Simplified rest world positions match kept bones.
        let full = rig.rest_world();
        let simple = simplified.rest_world();
        for world in &simple {
            let original = full.iter().find(|w| w.id == world.id).unwrap();
            assert!(
                v_len(v_sub(world.position, original.position)) < 1e-4,
                "{} moved",
                world.id
            );
        }
    }

    #[test]
    fn ragdoll_viseme_spring_cache_perf() {
        let rig = humanoid_template(1.7);
        let bodies = generate_ragdoll(&rig, 1000.0);
        assert!(bodies.len() > 15);
        assert!(bodies.iter().all(|b| b.mass > 0.0 && b.radius > 0.0));
        close(ragdoll_recovery_weight(0, 10, 30), 0.0, 1e-6);
        close(ragdoll_recovery_weight(40, 10, 30), 1.0, 1e-6);
        let viseme = viseme_weights("aa");
        assert!(viseme.iter().any(|c| c.name == "jaw_open" && c.value > 0.5));
        let spring = SpringBone {
            bone: "tail".to_string(),
            stiffness: 0.3,
            damping: 0.8,
            gravity: [0.0, -1.0, 0.0],
        };
        let mut position = [0.0, 1.0, 0.0];
        let mut previous = position;
        for _ in 0..120 {
            let (next, prev) =
                spring_step(position, previous, [0.0, 1.0, 0.0], &spring, 1.0 / 30.0);
            position = next;
            previous = prev;
            assert!(position.iter().all(|v| v.is_finite()));
        }
        assert!(v_len(v_sub(position, [0.0, 1.0, 0.0])) < 0.5);
        let key_a = skinning_cache_key(&[[0.0; 3]], &[mat_identity()], &[vec![(0, 1.0)]]);
        let key_b = skinning_cache_key(&[[0.0; 3]], &[mat_identity()], &[vec![(0, 1.0)]]);
        assert_eq!(key_a, key_b);
        assert!(deformation_cost(24, 1728, 2.5) > deformation_cost(12, 864, 2.5));
    }

    #[test]
    fn clip_validation_and_debug_overlay() {
        let rig = humanoid_template(1.7);
        let diagnostics = validate_clip_against_rig(
            &rig,
            "Walk",
            &[
                ("head".to_string(), vec![[0.0, 0.0, 0.0, 1.0]]),
                ("ghost".to_string(), vec![]),
            ],
        );
        assert!(diagnostics
            .iter()
            .any(|d| d.code == "rig_clip_unknown_bone"));
        let overlay = rig_debug_overlay(&rig, &reset_to_bind(&rig), 0);
        assert!(overlay.segments.len() > 15);
        assert_eq!(overlay.ik_targets.len(), 4);
        assert!(!overlay.sockets.is_empty());
        assert!(!overlay.limits.is_empty());
    }

    #[test]
    fn facial_and_corrective_channels() {
        let channel = FacialChannel {
            name: "jaw_open".to_string(),
            kind: "jaw".to_string(),
            min: 0.0,
            max: 1.0,
            default_value: 0.1,
            keys: vec![
                ScalarKey {
                    frame: 0,
                    value: 0.0,
                },
                ScalarKey {
                    frame: 30,
                    value: 1.0,
                },
            ],
            morph_target: Some("jaw_open".to_string()),
            bone: Some("jaw".to_string()),
            bone_axis: [1.0, 0.0, 0.0],
            bone_range_deg: 30.0,
        };
        close(channel.value_at(15), 0.5, 1e-5);
        close(channel.value_at(90), 1.0, 1e-6);
        let corrective = Corrective {
            id: "elbow".to_string(),
            bone: "left_forearm".to_string(),
            axis: [0.0, 1.0, 0.0],
            angle_range_deg: [-90.0, 0.0],
            morph_target: "elbow_bulge".to_string(),
            max_weight: 1.0,
        };
        let rest = [0.0, 0.0, 0.0, 1.0];
        let bent = euler_deg_to_quat_order([0.0, -90.0, 0.0], RotationOrder::Xyz);
        close(corrective.weight_for(rest, bent), 0.0, 1e-4);
        close(corrective.weight_for(rest, rest), 1.0, 1e-4);
    }

    #[test]
    fn constraint_order_cycle_diagnostic() {
        let mut rig = chain_rig();
        rig.constraints = vec![
            RigConstraint {
                id: "a".to_string(),
                kind: RigConstraintKind::Orient,
                bone: "upper".to_string(),
                source_bone: Some("lower".to_string()),
                target_position: None,
                aim_axis: [0.0, 0.0, 1.0],
                weight: 1.0,
                order: 0,
            },
            RigConstraint {
                id: "b".to_string(),
                kind: RigConstraintKind::Orient,
                bone: "lower".to_string(),
                source_bone: Some("upper".to_string()),
                target_position: None,
                aim_axis: [0.0, 0.0, 1.0],
                weight: 1.0,
                order: 1,
            },
        ];
        let diagnostics = validate_rig(&rig);
        assert!(
            diagnostics.iter().any(|d| d.code == "rig_constraint_cycle"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn deformation_perf_smoke() {
        // RM-1387: timing printed for CI logs; correctness is
        // the assertion (no wall-clock gate).
        let matrices: Vec<[f32; 16]> = (0..64).map(|_| mat_identity()).collect();
        let influences = vec![(0, 0.4), (1, 0.3), (2, 0.2), (3, 0.1)];
        let start = std::time::Instant::now();
        let mut sum = 0.0f32;
        for i in 0..50_000 {
            let point = [i as f32 * 0.001, 1.0, 0.0];
            sum += lbs_transform(point, &matrices, &influences)[0];
            sum += dq_transform(point, &matrices, &influences)[0];
        }
        println!(
            "rig deformation smoke: 100k skins in {:?} (sum {sum:.1})",
            start.elapsed()
        );
        assert!(sum.is_finite());
    }
}
