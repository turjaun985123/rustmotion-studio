//! Small column-major 4x4 matrix math (right-handed, wgpu clip
//! space with z in [0, 1]). Kept dependency-free and unit-tested;
//! a glam-based layer can replace it when the scene graph grows.

use rm_core::Vec3;

/// Column-major matrix, ready to upload as `mat4x4<f32>` in WGSL.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub fn identity() -> Self {
        Mat4([
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Matrix product: `self.multiply(other)` applies `other`
    /// first, then `self`. Also available as `self * other`.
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

    pub fn translation(v: Vec3) -> Mat4 {
        let mut m = Mat4::identity();
        m.0[12] = v.x;
        m.0[13] = v.y;
        m.0[14] = v.z;
        m
    }

    pub fn scale(v: Vec3) -> Mat4 {
        let mut m = Mat4::identity();
        m.0[0] = v.x;
        m.0[5] = v.y;
        m.0[10] = v.z;
        m
    }

    pub fn rotation_x(degrees: f32) -> Mat4 {
        let (s, c) = degrees.to_radians().sin_cos();
        Mat4([
            1.0, 0.0, 0.0, 0.0, //
            0.0, c, s, 0.0, //
            0.0, -s, c, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    pub fn rotation_y(degrees: f32) -> Mat4 {
        let (s, c) = degrees.to_radians().sin_cos();
        Mat4([
            c, 0.0, -s, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            s, 0.0, c, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    pub fn rotation_z(degrees: f32) -> Mat4 {
        let (s, c) = degrees.to_radians().sin_cos();
        Mat4([
            c, s, 0.0, 0.0, //
            -s, c, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Model matrix: T * Rz * Ry * Rx * S (Euler X applied first).
    pub fn from_transform(position: Vec3, rotation_euler_deg: Vec3, scale: Vec3) -> Mat4 {
        Mat4::translation(position)
            * Mat4::rotation_z(rotation_euler_deg.z)
            * Mat4::rotation_y(rotation_euler_deg.y)
            * Mat4::rotation_x(rotation_euler_deg.x)
            * Mat4::scale(scale)
    }

    /// Right-handed look-at view matrix.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = normalize(sub(target, eye));
        let s = normalize(cross(f, up));
        let u = cross(s, f);
        Mat4([
            s.x,
            u.x,
            -f.x,
            0.0, //
            s.y,
            u.y,
            -f.y,
            0.0, //
            s.z,
            u.z,
            -f.z,
            0.0, //
            -dot(s, eye),
            -dot(u, eye),
            dot(f, eye),
            1.0,
        ])
    }

    /// Perspective projection for wgpu clip space (z in [0, 1]).
    pub fn perspective(fov_degrees: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_degrees.to_radians() / 2.0).tan();
        let mut m = Mat4([0.0; 16]);
        m.0[0] = f / aspect;
        m.0[5] = f;
        m.0[10] = far / (near - far);
        m.0[11] = -1.0;
        m.0[14] = (far * near) / (near - far);
        m
    }

    /// Orthographic projection for wgpu clip space (z in [0, 1]),
    /// used by the directional shadow camera.
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
        let mut m = Mat4([0.0; 16]);
        m.0[0] = 2.0 / (right - left);
        m.0[5] = 2.0 / (top - bottom);
        m.0[10] = -1.0 / (far - near);
        m.0[12] = -(right + left) / (right - left);
        m.0[13] = -(top + bottom) / (top - bottom);
        m.0[14] = -near / (far - near);
        m.0[15] = 1.0;
        m
    }

    /// Transform a point (w = 1), returning clip-space xyzw.
    /// Test-only for now; the renderer uploads matrices to the GPU.
    #[cfg(test)]
    pub fn transform_point(self, p: Vec3) -> [f32; 4] {
        let m = self.0;
        [
            m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
            m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
            m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14],
            m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15],
        ]
    }
}

impl std::ops::Mul for Mat4 {
    type Output = Mat4;

    fn mul(self, other: Mat4) -> Mat4 {
        self.multiply(other)
    }
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        return Vec3::ZERO;
    }
    Vec3::new(v.x / len, v.y / len, v.z / len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn identity_and_translation() {
        let p = Mat4::identity().transform_point(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(p, [1.0, 2.0, 3.0, 1.0]);
        let p =
            Mat4::translation(Vec3::new(10.0, 0.0, -1.0)).transform_point(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(p, [11.0, 2.0, 2.0, 1.0]);
    }

    #[test]
    fn rotation_y_90_maps_x_to_negative_z() {
        let p = Mat4::rotation_y(90.0).transform_point(Vec3::new(1.0, 0.0, 0.0));
        assert_close(p[0], 0.0);
        assert_close(p[2], -1.0);
    }

    #[test]
    fn perspective_maps_near_to_zero_far_to_one() {
        let proj = Mat4::perspective(45.0, 16.0 / 9.0, 0.1, 100.0);
        let near = proj.transform_point(Vec3::new(0.0, 0.0, -0.1));
        assert_close(near[2] / near[3], 0.0);
        let far = proj.transform_point(Vec3::new(0.0, 0.0, -100.0));
        assert_close(far[2] / far[3], 1.0);
    }

    #[test]
    fn look_at_puts_target_on_negative_z() {
        let view = Mat4::look_at(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
        );
        let p = view.transform_point(Vec3::ZERO);
        assert_close(p[0], 0.0);
        assert_close(p[1], 0.0);
        assert_close(p[2], -5.0);
    }

    #[test]
    fn multiply_applies_right_operand_first() {
        // Translate then rotate the result around origin:
        // (1,0,0) --T(+1x)--> (2,0,0) --Ry(90)--> (0,0,-2)
        let m = Mat4::rotation_y(90.0) * Mat4::translation(Vec3::new(1.0, 0.0, 0.0));
        let p = m.transform_point(Vec3::new(1.0, 0.0, 0.0));
        assert_close(p[0], 0.0);
        assert_close(p[2], -2.0);
    }
}
