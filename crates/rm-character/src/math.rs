//! Minimal quaternion / matrix math for skeletal animation.
//! Column-major matrices, right-handed, glTF conventions
//! (quaternions are xyzw).

/// Quaternion in glTF order: [x, y, z, w].
pub type Quat = [f32; 4];

pub const QUAT_IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        return QUAT_IDENTITY;
    }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// Spherical linear interpolation, shortest path. Inputs are
/// normalized defensively; glTF rotation values should already be
/// unit quaternions.
pub fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let a = quat_normalize(a);
    let mut b = quat_normalize(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        // Nearly parallel: normalized lerp is accurate and stable.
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

pub fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Column-major 4x4 matrix (glTF / WGSL layout).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub fn identity() -> Mat4 {
        Mat4([
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// `self * other`: applies `other` first, then `self`.
    pub fn multiply(self, other: Mat4) -> Mat4 {
        let a = self.0;
        let b = other.0;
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
        Mat4(out)
    }

    /// Compose T * R * S from translation, quaternion, scale.
    pub fn from_trs(translation: [f32; 3], rotation: Quat, scale: [f32; 3]) -> Mat4 {
        let [x, y, z, w] = quat_normalize(rotation);
        let (xx, yy, zz) = (x * x, y * y, z * z);
        let (xy, xz, yz) = (x * y, x * z, y * z);
        let (wx, wy, wz) = (w * x, w * y, w * z);
        // Rotation rows, then scale columns.
        let r = [
            [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
            [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
            [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
        ];
        let mut m = [0.0f32; 16];
        for col in 0..3 {
            for row in 0..3 {
                m[col * 4 + row] = r[row][col] * scale[col];
            }
        }
        m[12] = translation[0];
        m[13] = translation[1];
        m[14] = translation[2];
        m[15] = 1.0;
        Mat4(m)
    }

    /// Decompose a glTF node matrix into TRS. Assumes no shear
    /// (glTF node matrices in practice); a negative determinant is
    /// folded into the X scale.
    pub fn decompose(self) -> ([f32; 3], Quat, [f32; 3]) {
        let m = self.0;
        let translation = [m[12], m[13], m[14]];
        let mut scale = [
            (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt(),
            (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt(),
            (m[8] * m[8] + m[9] * m[9] + m[10] * m[10]).sqrt(),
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
        // Rotation matrix elements r[row][col].
        let r = [
            [m[0] * inv[0], m[4] * inv[1], m[8] * inv[2]],
            [m[1] * inv[0], m[5] * inv[1], m[9] * inv[2]],
            [m[2] * inv[0], m[6] * inv[1], m[10] * inv[2]],
        ];
        let trace = r[0][0] + r[1][1] + r[2][2];
        let quat = if trace > 0.0 {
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
        (translation, quat_normalize(quat), scale)
    }

    pub fn transform_point(self, p: [f32; 3]) -> [f32; 3] {
        let m = self.0;
        let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
        let inv_w = if w != 0.0 { 1.0 / w } else { 1.0 };
        [
            (m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]) * inv_w,
            (m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]) * inv_w,
            (m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14]) * inv_w,
        ]
    }

    /// Transform a direction (no translation). Caller renormalizes.
    pub fn transform_vector(self, v: [f32; 3]) -> [f32; 3] {
        let m = self.0;
        [
            m[0] * v[0] + m[4] * v[1] + m[8] * v[2],
            m[1] * v[0] + m[5] * v[1] + m[9] * v[2],
            m[2] * v[0] + m[6] * v[1] + m[10] * v[2],
        ]
    }

    /// Weighted sum of matrices (linear blend skinning). Weights are
    /// expected to sum to 1; callers normalize first.
    pub fn blend(matrices: &[(Mat4, f32)]) -> Mat4 {
        let mut out = [0.0f32; 16];
        for (matrix, weight) in matrices {
            for i in 0..16 {
                out[i] += matrix.0[i] * weight;
            }
        }
        Mat4(out)
    }
}

pub fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        return [0.0, 1.0, 0.0];
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn slerp_midpoint_is_half_rotation() {
        // 90 degrees around Y.
        let s = (std::f32::consts::FRAC_PI_4).sin();
        let c = (std::f32::consts::FRAC_PI_4).cos();
        let q = quat_slerp(QUAT_IDENTITY, [0.0, s, 0.0, c], 0.5);
        let p = Mat4::from_trs([0.0; 3], q, [1.0; 3]).transform_point([1.0, 0.0, 0.0]);
        // 45 degrees: x = cos45, z = -sin45.
        close(p[0], std::f32::consts::FRAC_1_SQRT_2);
        close(p[2], -std::f32::consts::FRAC_1_SQRT_2);
    }

    #[test]
    fn trs_round_trip_through_decompose() {
        let s = (0.3f32).sin();
        let c = (0.3f32).cos();
        let m = Mat4::from_trs([1.0, 2.0, 3.0], [0.0, s, 0.0, c], [2.0, 3.0, 4.0]);
        let (t, q, scale) = m.decompose();
        assert_eq!(t, [1.0, 2.0, 3.0]);
        close(scale[0], 2.0);
        close(scale[1], 3.0);
        close(scale[2], 4.0);
        let rebuilt = Mat4::from_trs(t, q, scale);
        for i in 0..16 {
            close(rebuilt.0[i], m.0[i]);
        }
    }

    #[test]
    fn blend_of_identity_and_translation() {
        let moved = Mat4::from_trs([10.0, 0.0, 0.0], QUAT_IDENTITY, [1.0; 3]);
        let half = Mat4::blend(&[(Mat4::identity(), 0.5), (moved, 0.5)]);
        let p = half.transform_point([0.0, 0.0, 0.0]);
        close(p[0], 5.0);
    }
}
