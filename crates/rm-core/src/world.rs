//! Wave 9 — 3D scene graph & world model (RM-1151..1200).
//!
//! Explicit typed nodes (`SceneNode`) live alongside the legacy
//! object/character/group lists: projects without nodes serialize
//! and render exactly as before, and node scenes compose legacy
//! entities and nodes in one frame. Conventions (see
//! `docs/WORLD_MODEL.md`): right-handed, +Y up, metres-ish world
//! units, Euler rotation in degrees applied X then Y then Z
//! (matrix `T * Rz * Ry * Rx * S`, matching rm-render), column-
//! major matrices, camera forward is local -Z.
//!
//! Invariants every mutation must preserve (RM-1200), checked by
//! [`validate_nodes`] / [`validate_prefabs`] with stable error
//! codes: unique node names and UIDs per scene, parents resolve
//! and form a forest (no cycles, depth <= [`MAX_NODE_DEPTH`]),
//! transforms finite with non-zero bounded scale, prefab and
//! scene references resolve, component kinds are unique per
//! node, and kind payload ranges hold.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    rotate_euler_deg, stable_uid, validate_asset_path, CameraProjection, Color, Material,
    PrimitiveKind, Transform, Vec3,
};

/// Maximum authored hierarchy depth (stress fixtures use 64).
pub const MAX_NODE_DEPTH: usize = 512;
/// Maximum prefab nesting depth during expansion.
pub const MAX_PREFAB_DEPTH: usize = 16;

/// Stable world-model error codes (mirrored in rm-session's
/// registry and `docs/ERROR_CODES.md`).
pub const WORLD_ERROR_CODES: &[&str] = &[
    "world_broken_reference",
    "world_cycle",
    "world_duplicate_uid",
    "world_invalid_transform",
    "world_invalid_value",
    "world_orphan",
];

/// A world-model failure with a stable machine-readable code.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldError {
    pub code: &'static str,
    pub message: String,
}

impl WorldError {
    pub fn new(code: &'static str, message: impl Into<String>) -> WorldError {
        WorldError {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for WorldError {}

fn werr(code: &'static str, message: impl Into<String>) -> WorldError {
    WorldError::new(code, message)
}

pub type WorldResult<T> = Result<T, WorldError>;

// ---- vector helpers ---------------------------------------------------

pub fn vec_dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub fn vec_cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub fn vec_normalize(v: Vec3) -> Vec3 {
    let len = v.length();
    if len == 0.0 || !len.is_finite() {
        Vec3::ZERO
    } else {
        v.scale(1.0 / len)
    }
}

// ---- Mat4 (column-major, right-handed) --------------------------------

/// Column-major 4x4 matrix, same layout as rm-render's `Mat4`
/// and WGSL `mat4x4<f32>`. `a.multiply(b)` applies `b` first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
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

    /// `T * Rz * Ry * Rx * S` (Euler X applied first), matching
    /// rm-render's model matrix and `rotate_euler_deg`.
    pub fn from_transform(t: Transform) -> Mat4 {
        Mat4::translation(t.position)
            .multiply(Mat4::rotation_z(t.rotation_euler_deg.z))
            .multiply(Mat4::rotation_y(t.rotation_euler_deg.y))
            .multiply(Mat4::rotation_x(t.rotation_euler_deg.x))
            .multiply(Mat4::scale(t.scale))
    }

    /// Local matrix with pivot: `T(position) * R * S * T(-pivot)`,
    /// so the pivot point lands exactly on `position`.
    pub fn from_transform_pivot(t: Transform, pivot: Vec3) -> Mat4 {
        Mat4::from_transform(t).multiply(Mat4::translation(pivot.scale(-1.0)))
    }

    /// Right-handed look-at view matrix (camera forward -Z).
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = vec_normalize(target - eye);
        let s = vec_normalize(vec_cross(f, up));
        let u = vec_cross(s, f);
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
            -vec_dot(s, eye),
            -vec_dot(u, eye),
            vec_dot(f, eye),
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

    pub fn transform_point(self, p: Vec3) -> Vec3 {
        let m = self.0;
        let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        let inv_w = if w == 0.0 { 1.0 } else { 1.0 / w };
        Vec3::new(
            (m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12]) * inv_w,
            (m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13]) * inv_w,
            (m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14]) * inv_w,
        )
    }

    /// Upper-3x3 direction transform (no translation, no
    /// renormalization — callers normalize when they need unit).
    pub fn transform_direction(self, d: Vec3) -> Vec3 {
        let m = self.0;
        Vec3::new(
            m[0] * d.x + m[4] * d.y + m[8] * d.z,
            m[1] * d.x + m[5] * d.y + m[9] * d.z,
            m[2] * d.x + m[6] * d.y + m[10] * d.z,
        )
    }

    pub fn translation_part(self) -> Vec3 {
        Vec3::new(self.0[12], self.0[13], self.0[14])
    }

    pub fn approx_eq(self, other: Mat4, tolerance: f32) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .all(|(a, b)| (a - b).abs() <= tolerance)
    }

    /// General 4x4 inverse (adjugate). `None` when singular or
    /// non-finite.
    pub fn inverse(self) -> Option<Mat4> {
        let m = self.0;
        // Row-major view for the cofactor computation.
        let r = |row: usize, col: usize| m[col * 4 + row];
        let mut cof = [[0.0f32; 4]; 4];
        for (row, cof_row) in cof.iter_mut().enumerate() {
            for (col, cof_cell) in cof_row.iter_mut().enumerate() {
                let mut minor = [[0.0f32; 3]; 3];
                let mut mi = 0;
                for rr in 0..4 {
                    if rr == row {
                        continue;
                    }
                    let mut mj = 0;
                    for cc in 0..4 {
                        if cc == col {
                            continue;
                        }
                        minor[mi][mj] = r(rr, cc);
                        mj += 1;
                    }
                    mi += 1;
                }
                let det3 = minor[0][0] * (minor[1][1] * minor[2][2] - minor[1][2] * minor[2][1])
                    - minor[0][1] * (minor[1][0] * minor[2][2] - minor[1][2] * minor[2][0])
                    + minor[0][2] * (minor[1][0] * minor[2][1] - minor[1][1] * minor[2][0]);
                *cof_cell = if (row + col) % 2 == 0 { det3 } else { -det3 };
            }
        }
        let det = (0..4).map(|col| r(0, col) * cof[0][col]).sum::<f32>();
        if det == 0.0 || !det.is_finite() {
            return None;
        }
        let mut out = [0.0f32; 16];
        for row in 0..4 {
            for col in 0..4 {
                // Inverse = adjugate (transpose of cofactors) / det.
                out[col * 4 + row] = cof[col][row] / det;
            }
        }
        if out.iter().all(|v| v.is_finite()) {
            Some(Mat4(out))
        } else {
            None
        }
    }

    /// Decompose into translation / Euler-XYZ rotation / scale.
    /// The basis must be orthogonal within `tolerance` (shear is
    /// rejected, never silently approximated); a negative
    /// determinant folds into a negative X scale. Pivot is not
    /// recovered — decomposition is of the plain TRS matrix.
    pub fn decompose(self, tolerance: f32) -> WorldResult<Transform> {
        let m = self.0;
        if !m.iter().all(|v| v.is_finite()) {
            return Err(werr(
                "world_invalid_transform",
                "matrix contains non-finite values",
            ));
        }
        let col = |c: usize| Vec3::new(m[c * 4], m[c * 4 + 1], m[c * 4 + 2]);
        let (cx, cy, cz) = (col(0), col(1), col(2));
        let mut scale = Vec3::new(cx.length(), cy.length(), cz.length());
        if scale.x <= tolerance || scale.y <= tolerance || scale.z <= tolerance {
            return Err(werr(
                "world_invalid_transform",
                "matrix has a zero-length basis column (singular scale)",
            ));
        }
        let det = vec_dot(cx, vec_cross(cy, cz));
        if det < 0.0 {
            scale.x = -scale.x;
        }
        let bx = cx.scale(1.0 / scale.x);
        let by = cy.scale(1.0 / scale.y);
        let bz = cz.scale(1.0 / scale.z);
        for (a, b, what) in [(bx, by, "x/y"), (bx, bz, "x/z"), (by, bz, "y/z")] {
            if vec_dot(a, b).abs() > tolerance.max(1e-4) {
                return Err(werr(
                    "world_invalid_transform",
                    format!("matrix basis is not orthogonal ({what} shear beyond tolerance)"),
                ));
            }
        }
        // R = Rz * Ry * Rx, row-major r[row][col]:
        // r[2][0] = -sin(y), r[2][1] = cos(y)sin(x),
        // r[2][2] = cos(y)cos(x), r[1][0] = cos(y)sin(z),
        // r[0][0] = cos(y)cos(z).
        let r = |row: usize, c: usize| [bx, by, bz][c].to_array()[row];
        let sy = (-r(2, 0)).clamp(-1.0, 1.0);
        let y = sy.asin();
        let (x, z) = if y.cos().abs() > 1e-4 {
            (r(2, 1).atan2(r(2, 2)), r(1, 0).atan2(r(0, 0)))
        } else {
            // Gimbal lock: fold Z into X.
            ((-r(1, 2)).atan2(r(1, 1)), 0.0)
        };
        Ok(Transform {
            position: self.translation_part(),
            rotation_euler_deg: Vec3::new(x.to_degrees(), y.to_degrees(), z.to_degrees()),
            scale,
        })
    }
}

impl std::ops::Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, other: Mat4) -> Mat4 {
        self.multiply(other)
    }
}

// ---- bounds, rays, picking ---------------------------------------------

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Aabb {
        Aabb { min, max }
    }

    pub fn from_center_half(center: Vec3, half: Vec3) -> Aabb {
        Aabb {
            min: center - half,
            max: center + half,
        }
    }

    pub fn center(self) -> Vec3 {
        (self.min + self.max).scale(0.5)
    }

    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    pub fn union(self, other: Aabb) -> Aabb {
        Aabb {
            min: Vec3::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: Vec3::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }

    pub fn contains_point(self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    pub fn intersects(self, other: Aabb) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    pub fn corners(self) -> [Vec3; 8] {
        let (a, b) = (self.min, self.max);
        [
            Vec3::new(a.x, a.y, a.z),
            Vec3::new(b.x, a.y, a.z),
            Vec3::new(a.x, b.y, a.z),
            Vec3::new(b.x, b.y, a.z),
            Vec3::new(a.x, a.y, b.z),
            Vec3::new(b.x, a.y, b.z),
            Vec3::new(a.x, b.y, b.z),
            Vec3::new(b.x, b.y, b.z),
        ]
    }

    /// Tight AABB of the transformed box (8-corner method).
    pub fn transformed(self, matrix: Mat4) -> Aabb {
        let mut out: Option<Aabb> = None;
        for corner in self.corners() {
            let p = matrix.transform_point(corner);
            out = Some(match out {
                None => Aabb::new(p, p),
                Some(acc) => acc.union(Aabb::new(p, p)),
            });
        }
        out.unwrap_or(self)
    }

    pub fn sphere(self) -> BoundingSphere {
        BoundingSphere {
            center: self.center(),
            radius: self.size().scale(0.5).length(),
        }
    }

    /// Distance from a point to the box (0 inside).
    pub fn distance_to_point(self, p: Vec3) -> f32 {
        let dx = (self.min.x - p.x).max(p.x - self.max.x).max(0.0);
        let dy = (self.min.y - p.y).max(p.y - self.max.y).max(0.0);
        let dz = (self.min.z - p.z).max(p.z - self.max.z).max(0.0);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingSphere {
    pub center: Vec3,
    pub radius: f32,
}

/// A picking ray. `direction` is normalized by [`Ray::new`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> WorldResult<Ray> {
        if !origin.is_finite() || !direction.is_finite() || direction.length() == 0.0 {
            return Err(werr(
                "world_invalid_value",
                "ray origin/direction must be finite and direction non-zero",
            ));
        }
        Ok(Ray {
            origin,
            direction: vec_normalize(direction),
        })
    }

    pub fn at(self, distance: f32) -> Vec3 {
        self.origin + self.direction.scale(distance)
    }

    /// Slab intersection; returns (distance, point, face normal).
    /// An origin inside the box reports distance 0.
    pub fn intersect_aabb(self, bounds: Aabb) -> Option<(f32, Vec3, Vec3)> {
        let o = self.origin.to_array();
        let d = self.direction.to_array();
        let lo = bounds.min.to_array();
        let hi = bounds.max.to_array();
        let mut t_min = 0.0f32;
        let mut t_max = f32::INFINITY;
        let mut normal = Vec3::ZERO;
        for axis in 0..3 {
            if d[axis].abs() < 1e-9 {
                if o[axis] < lo[axis] || o[axis] > hi[axis] {
                    return None;
                }
                continue;
            }
            let inv = 1.0 / d[axis];
            let mut t0 = (lo[axis] - o[axis]) * inv;
            let mut t1 = (hi[axis] - o[axis]) * inv;
            let mut sign = -1.0f32;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
                sign = 1.0;
            }
            if t0 > t_min {
                t_min = t0;
                normal = match axis {
                    0 => Vec3::new(sign, 0.0, 0.0),
                    1 => Vec3::new(0.0, sign, 0.0),
                    _ => Vec3::new(0.0, 0.0, sign),
                };
            }
            t_max = t_max.min(t1);
            if t_min > t_max {
                return None;
            }
        }
        Some((t_min, self.at(t_min), normal))
    }

    pub fn intersect_sphere(self, sphere: BoundingSphere) -> Option<(f32, Vec3, Vec3)> {
        let oc = self.origin - sphere.center;
        let b = vec_dot(oc, self.direction);
        let c = vec_dot(oc, oc) - sphere.radius * sphere.radius;
        let disc = b * b - c;
        if disc < 0.0 {
            return None;
        }
        let t = (-b - disc.sqrt()).max(0.0);
        if -b + disc.sqrt() < 0.0 {
            return None;
        }
        let point = self.at(t);
        Some((t, point, vec_normalize(point - sphere.center)))
    }
}

/// One picking result: stable UID, distance, hit point, surface
/// metadata (kind, face normal, prefab provenance).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PickHit {
    pub uid: String,
    pub name: String,
    pub kind: String,
    pub distance: f32,
    pub point: Vec3,
    pub normal: Vec3,
    /// Authored node to select/edit: the prefab instance UID for
    /// expanded hits, else the node's own UID.
    pub source_uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_uid: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickOptions {
    pub selectable_only: bool,
    pub include_hidden: bool,
    pub max_distance: f32,
}

impl Default for PickOptions {
    fn default() -> Self {
        PickOptions {
            selectable_only: true,
            include_hidden: false,
            max_distance: f32::INFINITY,
        }
    }
}

// ---- node model --------------------------------------------------------

fn default_cube() -> PrimitiveKind {
    PrimitiveKind::Cube
}
fn one_f32() -> f32 {
    1.0
}
fn default_fov() -> f32 {
    45.0
}
fn default_near() -> f32 {
    0.1
}
fn default_far() -> f32 {
    100.0
}
fn default_true() -> bool {
    true
}
fn is_true(v: &bool) -> bool {
    *v
}
fn is_false(v: &bool) -> bool {
    !*v
}
fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}
fn is_zero_vec3(v: &Vec3) -> bool {
    *v == Vec3::ZERO
}
fn down() -> Vec3 {
    Vec3::new(0.0, -1.0, 0.0)
}
fn default_inner_cone() -> f32 {
    20.0
}
fn default_outer_cone() -> f32 {
    35.0
}
fn default_entry() -> String {
    "main".to_string()
}

/// Light flavour of a light node (RM-1169). `direction` on the
/// node payload is the direction light *travels* (spot cone axis;
/// directional travel), rotated by the node's world rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LightKind {
    #[default]
    Directional,
    Point,
    Spot,
    Area,
    Ambient,
}

impl LightKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LightKind::Directional => "directional",
            LightKind::Point => "point",
            LightKind::Spot => "spot",
            LightKind::Area => "area",
            LightKind::Ambient => "ambient",
        }
    }
    pub fn parse(text: &str) -> Option<LightKind> {
        match text.to_ascii_lowercase().as_str() {
            "directional" => Some(LightKind::Directional),
            "point" => Some(LightKind::Point),
            "spot" => Some(LightKind::Spot),
            "area" => Some(LightKind::Area),
            "ambient" => Some(LightKind::Ambient),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PhysicsBodyKind {
    #[default]
    Static,
    Dynamic,
    Kinematic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColliderKind {
    #[default]
    Box,
    Sphere,
    Capsule,
    None,
}

/// One prefab-instance override, addressed by template node name
/// (or UID). Only the fields present replace template values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrefabOverride {
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<Transform>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_enabled: Option<bool>,
    /// Replaces mesh/renderable base color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags_add: Vec<String>,
}

/// One instance of an instanced mesh (Wave 10, RM-1220):
/// per-instance transform + color, drawn in one draw call via
/// an instance vertex buffer (Three.js InstancedMesh parity).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InstanceData {
    #[serde(default)]
    pub position: Vec3,
    #[serde(default)]
    pub rotation_euler_deg: Vec3,
    #[serde(default = "default_instance_scale")]
    pub scale: Vec3,
    #[serde(default = "white_color")]
    pub color: Color,
}
fn default_instance_scale() -> Vec3 {
    Vec3::ONE
}
fn white_color() -> Color {
    Color::new(1.0, 1.0, 1.0, 1.0)
}
impl Default for InstanceData {
    fn default() -> Self {
        InstanceData {
            position: Vec3::ZERO,
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::ONE,
            color: white_color(),
        }
    }
}

/// One LOD level for a mesh node (Wave 10, RM-1221): use
/// `geometry` while camera distance <= `max_distance`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LodLevel {
    pub max_distance: f32,
    pub geometry: PrimitiveKind,
}

/// Explicit node kinds (RM-1152). Payload fields carry serde
/// defaults so RON/JSON authoring stays terse. Kinds whose
/// runtime is not built yet (text/sprite/particle/audio/rig/
/// physics/environment/overlay rendering) still validate, query,
/// bound, and diff — see docs/WORLD_MODEL.md limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeKind {
    Group,
    Mesh {
        #[serde(default = "default_cube")]
        geometry: PrimitiveKind,
        #[serde(default)]
        material: Material,
        /// Skin binding name (validated, not yet rendered).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        skin: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        morph_weights: Vec<f32>,
        /// Wave 10 LOD chain (empty = single geometry).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lod: Vec<LodLevel>,
    },
    /// Wave 10 instanced mesh: one geometry/material, many
    /// per-instance transforms+colors, one draw call.
    InstancedMesh {
        #[serde(default = "default_cube")]
        geometry: PrimitiveKind,
        #[serde(default)]
        material: Material,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        instances: Vec<InstanceData>,
    },
    /// Arbitrary indexed triangle mesh carried inline
    /// (Three.js BufferGeometry / Tube / Lathe / Extrude
    /// conversion, procedural authoring). Normals/uvs/colors
    /// are either empty (renderer computes flat normals /
    /// white) or per-vertex. Skin/morph are references, as on
    /// `Mesh`.
    CustomMesh {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        positions: Vec<Vec3>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        normals: Vec<Vec3>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        uvs: Vec<[f32; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        colors: Vec<Color>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        indices: Vec<u32>,
        #[serde(default)]
        material: Material,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        skin: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        morph_weights: Vec<f32>,
    },
    Camera {
        #[serde(default = "default_fov")]
        fov_degrees: f32,
        #[serde(default = "default_near")]
        near: f32,
        #[serde(default = "default_far")]
        far: f32,
        #[serde(default = "one_f32")]
        exposure: f32,
        /// The active camera drives rendering (world position +
        /// look_at / forward) unless a camera track overrides.
        #[serde(default, skip_serializing_if = "is_false")]
        active: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        look_at: Option<Vec3>,
        /// Shot metadata (RM-1151/1168): free-form shot label.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        shot: String,
        /// Wave 10 projection model.
        #[serde(default, skip_serializing_if = "crate::is_perspective")]
        projection: CameraProjection,
        #[serde(
            default = "crate::default_ortho_half_height",
            skip_serializing_if = "crate::is_default_ortho_half_height"
        )]
        ortho_half_height: f32,
    },
    Light {
        #[serde(default)]
        light: LightKind,
        #[serde(default)]
        color: Color,
        #[serde(default = "one_f32")]
        intensity: f32,
        #[serde(default)]
        range: f32,
        #[serde(default = "down")]
        direction: Vec3,
        #[serde(default = "default_inner_cone")]
        inner_cone_degrees: f32,
        #[serde(default = "default_outer_cone")]
        outer_cone_degrees: f32,
        #[serde(default, skip_serializing_if = "is_false")]
        cast_shadow: bool,
        /// Area-light extent (width, height); approximated as a
        /// point light by the current renderer.
        #[serde(default, skip_serializing_if = "is_zero_vec3")]
        area_size: Vec3,
    },
    Rig {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        skeleton_asset: Option<String>,
        /// Character id/UID this rig drives, when linked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        character: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ik_targets: Vec<String>,
    },
    Character {
        asset: String,
        /// Clip to pose with (looped from frame 0); None = rest.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clip: Option<String>,
    },
    Particle {
        #[serde(default)]
        seed: u64,
        #[serde(default)]
        count: u32,
        #[serde(default = "one_f32")]
        lifetime_seconds: f32,
        #[serde(default = "one_f32")]
        spread: f32,
    },
    Audio {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clip: Option<String>,
        #[serde(default)]
        gain_db: f32,
        #[serde(default, skip_serializing_if = "is_false")]
        spatial: bool,
        #[serde(default)]
        range: f32,
    },
    Overlay {
        /// Overlay layer id this node anchors, when linked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layer: Option<String>,
    },
    Text {
        text: String,
        #[serde(default = "default_fov")]
        font_size_px: f32,
        #[serde(default)]
        color: Color,
    },
    Sprite {
        asset: String,
        #[serde(default = "default_true", skip_serializing_if = "is_true")]
        billboard: bool,
    },
    Curve {
        points: Vec<Vec3>,
        #[serde(default, skip_serializing_if = "is_false")]
        closed: bool,
    },
    Environment {
        #[serde(default)]
        sky_color: Color,
        #[serde(default)]
        fog_density: f32,
        #[serde(default, skip_serializing_if = "is_zero_vec3")]
        wind: Vec3,
    },
    Terrain {
        /// Extent (x, height, z) in world units; renders as a
        /// material plane of that footprint.
        #[serde(default = "crate::world::default_terrain_size")]
        size: Vec3,
        #[serde(default)]
        material: Material,
    },
    Physics {
        #[serde(default)]
        body: PhysicsBodyKind,
        #[serde(default = "one_f32")]
        mass: f32,
        #[serde(default)]
        collider: ColliderKind,
    },
    SceneRef {
        /// Target scene id or UID (never flattened; the
        /// referenced scene keeps its own timeline).
        target_scene: String,
        /// Local frame offset applied when the reference is
        /// evaluated for queries/preview (RM-1197 rules in docs).
        #[serde(default, skip_serializing_if = "is_zero_i64")]
        time_offset_frames: i64,
    },
    PrefabInstance {
        /// Prefab id or UID.
        prefab: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overrides: Vec<PrefabOverride>,
    },
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

pub fn default_terrain_size() -> Vec3 {
    Vec3::new(10.0, 0.0, 10.0)
}

impl NodeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeKind::Group => "group",
            NodeKind::Mesh { .. } => "mesh",
            NodeKind::InstancedMesh { .. } => "instanced_mesh",
            NodeKind::CustomMesh { .. } => "custom_mesh",
            NodeKind::Camera { .. } => "camera",
            NodeKind::Light { .. } => "light",
            NodeKind::Rig { .. } => "rig",
            NodeKind::Character { .. } => "character",
            NodeKind::Particle { .. } => "particle",
            NodeKind::Audio { .. } => "audio",
            NodeKind::Overlay { .. } => "overlay",
            NodeKind::Text { .. } => "text",
            NodeKind::Sprite { .. } => "sprite",
            NodeKind::Curve { .. } => "curve",
            NodeKind::Environment { .. } => "environment",
            NodeKind::Terrain { .. } => "terrain",
            NodeKind::Physics { .. } => "physics",
            NodeKind::SceneRef { .. } => "scene_ref",
            NodeKind::PrefabInstance { .. } => "prefab_instance",
        }
    }

    /// Default payload for a kind name (agent/script creation).
    /// Kinds needing a required reference get an empty one that
    /// validation then rejects with a named error.
    pub fn parse(text: &str) -> Option<NodeKind> {
        Some(match text.to_ascii_lowercase().replace('-', "_").as_str() {
            "group" => NodeKind::Group,
            "mesh" => NodeKind::Mesh {
                geometry: PrimitiveKind::Cube,
                material: Material::default(),
                skin: None,
                morph_weights: Vec::new(),
                lod: Vec::new(),
            },
            "instanced_mesh" => NodeKind::InstancedMesh {
                geometry: PrimitiveKind::Cube,
                material: Material::default(),
                instances: Vec::new(),
            },
            "custom_mesh" => NodeKind::CustomMesh {
                positions: Vec::new(),
                normals: Vec::new(),
                uvs: Vec::new(),
                colors: Vec::new(),
                indices: Vec::new(),
                material: Material::default(),
                skin: None,
                morph_weights: Vec::new(),
            },
            "camera" => NodeKind::Camera {
                fov_degrees: default_fov(),
                near: default_near(),
                far: default_far(),
                exposure: 1.0,
                active: false,
                look_at: None,
                shot: String::new(),
                projection: CameraProjection::Perspective,
                ortho_half_height: crate::default_ortho_half_height(),
            },
            "light" => NodeKind::Light {
                light: LightKind::Directional,
                color: Color::default(),
                intensity: 1.0,
                range: 0.0,
                direction: down(),
                inner_cone_degrees: default_inner_cone(),
                outer_cone_degrees: default_outer_cone(),
                cast_shadow: false,
                area_size: Vec3::ZERO,
            },
            "rig" => NodeKind::Rig {
                skeleton_asset: None,
                character: None,
                ik_targets: Vec::new(),
            },
            "character" => NodeKind::Character {
                asset: String::new(),
                clip: None,
            },
            "particle" => NodeKind::Particle {
                seed: 0,
                count: 0,
                lifetime_seconds: 1.0,
                spread: 1.0,
            },
            "audio" => NodeKind::Audio {
                clip: None,
                gain_db: 0.0,
                spatial: false,
                range: 0.0,
            },
            "overlay" => NodeKind::Overlay { layer: None },
            "text" => NodeKind::Text {
                text: String::new(),
                font_size_px: default_fov(),
                color: Color::default(),
            },
            "sprite" => NodeKind::Sprite {
                asset: String::new(),
                billboard: true,
            },
            "curve" => NodeKind::Curve {
                points: vec![Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0)],
                closed: false,
            },
            "environment" => NodeKind::Environment {
                sky_color: Color::default(),
                fog_density: 0.0,
                wind: Vec3::ZERO,
            },
            "terrain" => NodeKind::Terrain {
                size: default_terrain_size(),
                material: Material::default(),
            },
            "physics" => NodeKind::Physics {
                body: PhysicsBodyKind::Static,
                mass: 1.0,
                collider: ColliderKind::Box,
            },
            "scene_ref" => NodeKind::SceneRef {
                target_scene: String::new(),
                time_offset_frames: 0,
            },
            "prefab_instance" => NodeKind::PrefabInstance {
                prefab: String::new(),
                overrides: Vec::new(),
            },
            _ => return None,
        })
    }

    /// Kinds the renderer draws directly (children of groups and
    /// prefab expansions draw through their own kinds).
    pub fn is_directly_renderable(&self) -> bool {
        matches!(
            self,
            NodeKind::Mesh { .. }
                | NodeKind::InstancedMesh { .. }
                | NodeKind::CustomMesh { .. }
                | NodeKind::Character { .. }
                | NodeKind::Terrain { .. }
        )
    }
}

/// Typed behavior components (RM-1160). One component per kind
/// per node; unknown component kinds are rejected at parse time
/// by serde, duplicates by validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeComponent {
    Renderable {
        #[serde(default = "default_cube")]
        geometry: PrimitiveKind,
        // Boxed: material schema v2 made Material large; serde
        // shape is unchanged.
        #[serde(default)]
        material: Box<Material>,
    },
    Animatable {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clip: Option<String>,
        #[serde(default = "one_f32")]
        speed: f32,
    },
    Physics {
        #[serde(default)]
        body: PhysicsBodyKind,
        #[serde(default = "one_f32")]
        mass: f32,
        #[serde(default)]
        collider: ColliderKind,
        #[serde(default)]
        friction: f32,
        #[serde(default)]
        restitution: f32,
    },
    Audio {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clip: Option<String>,
        #[serde(default)]
        gain_db: f32,
        #[serde(default, skip_serializing_if = "is_false")]
        spatial: bool,
        #[serde(default)]
        range: f32,
    },
    Script {
        /// RMScript source path (project-relative) or inline name.
        script: String,
        #[serde(default = "default_entry")]
        entry: String,
    },
}

impl NodeComponent {
    pub fn kind_str(&self) -> &'static str {
        match self {
            NodeComponent::Renderable { .. } => "renderable",
            NodeComponent::Animatable { .. } => "animatable",
            NodeComponent::Physics { .. } => "physics",
            NodeComponent::Audio { .. } => "audio",
            NodeComponent::Script { .. } => "script",
        }
    }
}

/// One scene-graph node. `parent` holds the parent node's UID;
/// a unique sibling-scene name is also accepted on load and
/// normalized to the UID by `Project::ensure_uids` / save.
/// Sibling order is (`order`, name, uid) — file order is not
/// semantic, and serialization emits canonical DFS order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneNode {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub uid: String,
    pub name: String,
    pub kind: NodeKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub order: i32,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default, skip_serializing_if = "is_zero_vec3")]
    pub pivot: Vec3,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub visible: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub selectable: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub render_enabled: bool,
    /// Scene layers (RM-1158): free-form strings; conventional
    /// prefixes `render:`, `select:`, `interact:`, `editor:`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<NodeComponent>,
    /// Authored local bounds; computed from kind when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_bounds: Option<Aabb>,
}

impl SceneNode {
    pub fn new(name: &str, kind: NodeKind) -> SceneNode {
        SceneNode {
            uid: String::new(),
            name: name.to_string(),
            kind,
            parent: None,
            order: 0,
            transform: Transform::default(),
            pivot: Vec3::ZERO,
            visible: true,
            selectable: true,
            locked: false,
            render_enabled: true,
            layers: Vec::new(),
            tags: Vec::new(),
            metadata: BTreeMap::new(),
            components: Vec::new(),
            local_bounds: None,
        }
    }

    /// Identity used for parent resolution before UIDs are
    /// assigned: the UID when present, else the unique name.
    pub fn identity(&self) -> &str {
        if self.uid.is_empty() {
            &self.name
        } else {
            &self.uid
        }
    }

    /// Deterministic UID for evaluation when none is authored.
    pub fn effective_uid(&self) -> String {
        if self.uid.is_empty() {
            stable_uid("node", &self.name)
        } else {
            self.uid.clone()
        }
    }

    pub fn kind_str(&self) -> &'static str {
        self.kind.as_str()
    }

    pub fn component(&self, kind: &str) -> Option<&NodeComponent> {
        self.components.iter().find(|c| c.kind_str() == kind)
    }

    /// Local bounds: authored override, else computed from kind.
    /// Group/prefab/scene-ref bounds come from children during
    /// evaluation; here they report a unit point box.
    pub fn computed_local_bounds(&self) -> Aabb {
        if let Some(bounds) = self.local_bounds {
            return bounds;
        }
        let unit = Aabb::from_center_half(Vec3::ZERO, Vec3::new(0.5, 0.5, 0.5));
        match &self.kind {
            NodeKind::Mesh { geometry, .. } => match geometry {
                PrimitiveKind::Plane => {
                    Aabb::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, 0.5))
                }
                _ => unit,
            },
            NodeKind::InstancedMesh { instances, .. } => {
                let mut bounds: Option<Aabb> = None;
                for instance in instances {
                    let half = Vec3::new(
                        instance.scale.x.abs() * 0.5,
                        instance.scale.y.abs() * 0.5,
                        instance.scale.z.abs() * 0.5,
                    );
                    let box_bounds = Aabb::from_center_half(instance.position, half);
                    bounds = Some(match bounds {
                        None => box_bounds,
                        Some(acc) => acc.union(box_bounds),
                    });
                }
                bounds.unwrap_or(unit)
            }
            NodeKind::CustomMesh { positions, .. } => {
                let mut bounds: Option<Aabb> = None;
                for point in positions {
                    bounds = Some(match bounds {
                        None => Aabb::new(*point, *point),
                        Some(acc) => acc.union(Aabb::new(*point, *point)),
                    });
                }
                bounds.unwrap_or(unit)
            }
            NodeKind::Character { .. } | NodeKind::Rig { .. } => {
                Aabb::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.8, 0.5))
            }
            NodeKind::Curve { points, .. } => {
                let mut bounds: Option<Aabb> = None;
                for point in points {
                    bounds = Some(match bounds {
                        None => Aabb::new(*point, *point),
                        Some(acc) => acc.union(Aabb::new(*point, *point)),
                    });
                }
                bounds.unwrap_or(unit)
            }
            NodeKind::Terrain { size, .. } => Aabb::from_center_half(
                Vec3::ZERO,
                Vec3::new(size.x * 0.5, size.y.max(0.0) * 0.5, size.z * 0.5),
            ),
            NodeKind::Particle { spread, .. } => {
                Aabb::from_center_half(Vec3::ZERO, Vec3::new(*spread, *spread, *spread))
            }
            NodeKind::Text { text, .. } => Aabb::from_center_half(
                Vec3::ZERO,
                Vec3::new((text.chars().count() as f32 * 0.08).max(0.1), 0.15, 0.01),
            ),
            NodeKind::Sprite { .. } => {
                Aabb::from_center_half(Vec3::ZERO, Vec3::new(0.5, 0.5, 0.01))
            }
            _ => {
                if let Some(NodeComponent::Renderable { geometry, .. }) =
                    self.component("renderable")
                {
                    match geometry {
                        PrimitiveKind::Plane => {
                            Aabb::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, 0.5))
                        }
                        _ => unit,
                    }
                } else {
                    Aabb::from_center_half(Vec3::ZERO, Vec3::new(0.1, 0.1, 0.1))
                }
            }
        }
    }
}

/// A reusable prefab definition (RM-1161): a template node
/// forest plus declared dependencies (prefab ids or asset
/// paths). Instances expand at evaluation; the definition is
/// never flattened into the scene file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrefabDef {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub uid: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default)]
    pub nodes: Vec<SceneNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

impl PrefabDef {
    pub fn find_template(&self, target: &str) -> Option<&SceneNode> {
        self.nodes
            .iter()
            .find(|n| n.name == target || (!n.uid.is_empty() && n.uid == target))
    }
}

/// Resolve a prefab reference (id or UID).
pub fn find_prefab<'a>(prefabs: &'a [PrefabDef], reference: &str) -> Option<&'a PrefabDef> {
    prefabs
        .iter()
        .find(|p| p.id == reference || (!p.uid.is_empty() && p.uid == reference))
}

// ---- validation --------------------------------------------------------

fn check_transform(t: &Transform, what: &str) -> WorldResult<()> {
    if !t.position.is_finite() || !t.rotation_euler_deg.is_finite() || !t.scale.is_finite() {
        return Err(werr(
            "world_invalid_transform",
            format!("{what} transform must be finite"),
        ));
    }
    for (axis, value) in [("x", t.scale.x), ("y", t.scale.y), ("z", t.scale.z)] {
        if value == 0.0 || value.abs() > 1.0e6 {
            return Err(werr(
                "world_invalid_transform",
                format!("{what} scale.{axis} {value} is invalid (non-zero, |scale| <= 1e6)"),
            ));
        }
    }
    Ok(())
}

fn check_color(color: Color, what: &str) -> WorldResult<()> {
    if color.is_valid() {
        Ok(())
    } else {
        Err(werr(
            "world_invalid_value",
            format!("{what} color components must be finite and in [0, 1]"),
        ))
    }
}

fn check_material(material: &Material, what: &str) -> WorldResult<()> {
    check_color(material.base_color, what)?;
    crate::materials::validate_material(material, what)
        .map_err(|e| werr("world_invalid_value", e.to_string()))
}

fn check_asset(path: &str, what: &str) -> WorldResult<()> {
    validate_asset_path(path).map_err(|e| werr("world_broken_reference", format!("{what}: {e}")))
}

fn check_string_list(list: &[String], what: &str) -> WorldResult<()> {
    let mut seen = HashSet::new();
    for item in list {
        if item.trim().is_empty() {
            return Err(werr(
                "world_invalid_value",
                format!("{what} entries must not be empty"),
            ));
        }
        if !seen.insert(item.as_str()) {
            return Err(werr(
                "world_invalid_value",
                format!("{what} contains duplicate entry '{item}'"),
            ));
        }
    }
    Ok(())
}

fn validate_node_payload(node: &SceneNode, prefabs: &[PrefabDef]) -> WorldResult<()> {
    let what = format!("node '{}'", node.name);
    match &node.kind {
        NodeKind::Group | NodeKind::Overlay { .. } => {}
        NodeKind::Mesh {
            material,
            morph_weights,
            lod,
            ..
        } => {
            check_material(material, &what)?;
            if morph_weights
                .iter()
                .any(|w| !w.is_finite() || *w < 0.0 || *w > 1.0)
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} morph weights must be finite and in [0, 1]"),
                ));
            }
            let mut previous = 0.0f32;
            for level in lod {
                if !level.max_distance.is_finite() || level.max_distance <= previous {
                    return Err(werr(
                        "world_invalid_value",
                        format!(
                            "{what} lod max_distance values must be finite and strictly increasing"
                        ),
                    ));
                }
                previous = level.max_distance;
            }
        }
        NodeKind::InstancedMesh {
            material,
            instances,
            ..
        } => {
            check_material(material, &what)?;
            if instances.len() > 100_000 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} has {} instances, bound is 100000", instances.len()),
                ));
            }
            for instance in instances {
                if !instance.position.is_finite()
                    || !instance.rotation_euler_deg.is_finite()
                    || !instance.scale.is_finite()
                    || instance.scale.x == 0.0
                    || instance.scale.y == 0.0
                    || instance.scale.z == 0.0
                    || !instance.color.is_valid()
                {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} instance transform/color invalid"),
                    ));
                }
            }
        }
        NodeKind::CustomMesh {
            positions,
            normals,
            uvs,
            colors,
            indices,
            material,
            morph_weights,
            ..
        } => {
            check_material(material, &what)?;
            if positions.is_empty() || positions.len() > 1_000_000 {
                return Err(werr(
                    "world_invalid_value",
                    format!(
                        "{what} custom mesh needs 1..=1000000 positions, has {}",
                        positions.len()
                    ),
                ));
            }
            if indices.is_empty() || indices.len() % 3 != 0 || indices.len() > 3_000_000 {
                return Err(werr(
                    "world_invalid_value",
                    format!(
                        "{what} custom mesh indices must be a non-empty multiple of 3 (<= 3000000), has {}",
                        indices.len()
                    ),
                ));
            }
            if indices.iter().any(|&i| i as usize >= positions.len()) {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} custom mesh index out of range"),
                ));
            }
            for (name, len) in [
                ("normals", normals.len()),
                ("uvs", uvs.len()),
                ("colors", colors.len()),
            ] {
                if len != 0 && len != positions.len() {
                    return Err(werr(
                        "world_invalid_value",
                        format!(
                            "{what} custom mesh {name} must be empty or per-vertex ({}), has {len}",
                            positions.len()
                        ),
                    ));
                }
            }
            if positions.iter().any(|p| !p.is_finite())
                || normals.iter().any(|n| !n.is_finite())
                || uvs.iter().flatten().any(|v| !v.is_finite())
                || colors.iter().any(|c| !c.is_valid())
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} custom mesh attributes must be finite/valid"),
                ));
            }
            if morph_weights
                .iter()
                .any(|w| !w.is_finite() || *w < 0.0 || *w > 1.0)
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} morph weights must be finite and in [0, 1]"),
                ));
            }
        }
        NodeKind::Camera {
            fov_degrees,
            near,
            far,
            exposure,
            look_at,
            ..
        } => {
            if !(1.0..179.0).contains(fov_degrees) {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} camera fov_degrees {fov_degrees} out of range (1..179)"),
                ));
            }
            if *near <= 0.0 || *far <= *near || !far.is_finite() {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} camera near/far invalid (need 0 < near < far)"),
                ));
            }
            if let NodeKind::Camera {
                ortho_half_height, ..
            } = &node.kind
            {
                if !ortho_half_height.is_finite() || *ortho_half_height <= 0.0 {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} camera ortho_half_height must be finite and > 0"),
                    ));
                }
            }
            if !exposure.is_finite() || *exposure <= 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} camera exposure must be finite and > 0"),
                ));
            }
            if let Some(target) = look_at {
                if !target.is_finite() {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} camera look_at must be finite"),
                    ));
                }
            }
        }
        NodeKind::Light {
            color,
            intensity,
            range,
            direction,
            inner_cone_degrees,
            outer_cone_degrees,
            area_size,
            ..
        } => {
            check_color(*color, &what)?;
            if !intensity.is_finite() || *intensity < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} light intensity must be finite and >= 0"),
                ));
            }
            if !range.is_finite() || *range < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} light range must be finite and >= 0"),
                ));
            }
            if !direction.is_finite() || direction.length() == 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} light direction must be finite and non-zero"),
                ));
            }
            if !(0.0..=90.0).contains(inner_cone_degrees)
                || !(0.0..=90.0).contains(outer_cone_degrees)
                || inner_cone_degrees > outer_cone_degrees
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} light cone angles need 0 <= inner <= outer <= 90"),
                ));
            }
            if !area_size.is_finite() || area_size.x < 0.0 || area_size.y < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} light area_size must be finite and >= 0"),
                ));
            }
        }
        NodeKind::Rig {
            skeleton_asset,
            ik_targets,
            ..
        } => {
            if let Some(asset) = skeleton_asset {
                check_asset(asset, &format!("{what} skeleton_asset"))?;
            }
            check_string_list(ik_targets, &format!("{what} ik_targets"))?;
        }
        NodeKind::Character { asset, .. } => {
            check_asset(asset, &format!("{what} character asset"))?;
        }
        NodeKind::Particle {
            count,
            lifetime_seconds,
            spread,
            ..
        } => {
            if *count > 100_000 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} particle count {count} exceeds 100000"),
                ));
            }
            if !lifetime_seconds.is_finite() || *lifetime_seconds <= 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} particle lifetime_seconds must be > 0"),
                ));
            }
            if !spread.is_finite() || *spread < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} particle spread must be finite and >= 0"),
                ));
            }
        }
        NodeKind::Audio {
            clip,
            gain_db,
            range,
            ..
        } => {
            if let Some(clip) = clip {
                check_asset(clip, &format!("{what} audio clip"))?;
            }
            if !gain_db.is_finite() || !(-60.0..=24.0).contains(gain_db) {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} audio gain_db {gain_db} out of range (-60..=24)"),
                ));
            }
            if !range.is_finite() || *range < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} audio range must be finite and >= 0"),
                ));
            }
        }
        NodeKind::Text {
            text,
            font_size_px,
            color,
        } => {
            if text.trim().is_empty() {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} text must not be empty"),
                ));
            }
            if !font_size_px.is_finite() || !(6.0..=400.0).contains(font_size_px) {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} font_size_px out of range (6..=400)"),
                ));
            }
            check_color(*color, &what)?;
        }
        NodeKind::Sprite { asset, .. } => {
            check_asset(asset, &format!("{what} sprite asset"))?;
        }
        NodeKind::Curve { points, .. } => {
            if points.len() < 2 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} curve needs at least 2 points"),
                ));
            }
            if points.iter().any(|p| !p.is_finite()) {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} curve points must be finite"),
                ));
            }
        }
        NodeKind::Environment {
            sky_color,
            fog_density,
            wind,
        } => {
            check_color(*sky_color, &what)?;
            if !fog_density.is_finite() || *fog_density < 0.0 || !wind.is_finite() {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} environment fog_density/wind invalid"),
                ));
            }
        }
        NodeKind::Terrain { size, material } => {
            if !size.is_finite() || size.x <= 0.0 || size.z <= 0.0 || size.y < 0.0 {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} terrain size needs x,z > 0 and y >= 0"),
                ));
            }
            check_material(material, &what)?;
        }
        NodeKind::Physics { body, mass, .. } => {
            if !mass.is_finite()
                || *mass < 0.0
                || (*body == PhysicsBodyKind::Dynamic && *mass == 0.0)
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("{what} physics mass invalid (dynamic bodies need mass > 0)"),
                ));
            }
        }
        NodeKind::SceneRef { target_scene, .. } => {
            if target_scene.trim().is_empty() {
                return Err(werr(
                    "world_broken_reference",
                    format!("{what} scene reference target_scene must not be empty"),
                ));
            }
        }
        NodeKind::PrefabInstance { prefab, overrides } => {
            let Some(def) = find_prefab(prefabs, prefab) else {
                return Err(werr(
                    "world_broken_reference",
                    format!("{what} references unknown prefab '{prefab}'"),
                ));
            };
            let mut targets = HashSet::new();
            for over in overrides {
                if def.find_template(&over.target).is_none() {
                    return Err(werr(
                        "world_broken_reference",
                        format!(
                            "{what} override targets unknown template node '{}' in prefab '{}'",
                            over.target, def.id
                        ),
                    ));
                }
                if !targets.insert(over.target.as_str()) {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} has duplicate overrides for '{}'", over.target),
                    ));
                }
                if let Some(transform) = &over.transform {
                    check_transform(transform, &format!("{what} override '{}'", over.target))?;
                }
                if let Some(color) = &over.color {
                    check_color(*color, &what)?;
                }
                check_string_list(&over.tags_add, &format!("{what} override tags_add"))?;
            }
        }
    }
    // Components: unique kinds, payload ranges.
    let mut kinds = HashSet::new();
    for component in &node.components {
        if !kinds.insert(component.kind_str()) {
            return Err(werr(
                "world_invalid_value",
                format!("{what} has duplicate '{}' components", component.kind_str()),
            ));
        }
        match component {
            NodeComponent::Renderable { material, .. } => check_material(material, &what)?,
            NodeComponent::Animatable { speed, .. } => {
                if !speed.is_finite() || *speed <= 0.0 {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} animatable speed must be finite and > 0"),
                    ));
                }
            }
            NodeComponent::Physics {
                body,
                mass,
                friction,
                restitution,
                ..
            } => {
                if !mass.is_finite()
                    || *mass < 0.0
                    || (*body == PhysicsBodyKind::Dynamic && *mass == 0.0)
                    || !friction.is_finite()
                    || *friction < 0.0
                    || !(0.0..=1.0).contains(restitution)
                {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} physics component mass/friction/restitution invalid"),
                    ));
                }
            }
            NodeComponent::Audio {
                clip,
                gain_db,
                range,
                ..
            } => {
                if let Some(clip) = clip {
                    check_asset(clip, &format!("{what} audio component clip"))?;
                }
                if !gain_db.is_finite() || !(-60.0..=24.0).contains(gain_db) || *range < 0.0 {
                    return Err(werr(
                        "world_invalid_value",
                        format!("{what} audio component gain_db/range invalid"),
                    ));
                }
            }
            NodeComponent::Script { script, entry } => {
                if script.trim().is_empty() || entry.trim().is_empty() {
                    return Err(werr(
                        "world_broken_reference",
                        format!("{what} script component needs a script and entry name"),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Parent resolution map: identity (UID or name) -> node index.
/// Names are unique per scene, so both keys are unambiguous.
fn parent_index(nodes: &[SceneNode]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for (index, node) in nodes.iter().enumerate() {
        map.insert(node.name.clone(), index);
        if !node.uid.is_empty() {
            map.insert(node.uid.clone(), index);
        }
    }
    map
}

/// Validate one scene's node forest against the project prefabs.
/// Scene-reference target membership is checked separately by
/// [`validate_scene_refs`] (a materialized scene cannot see its
/// siblings).
pub fn validate_nodes(nodes: &[SceneNode], prefabs: &[PrefabDef]) -> WorldResult<()> {
    let mut names = HashSet::new();
    let mut uids = HashSet::new();
    for node in nodes {
        if node.name.trim().is_empty() {
            return Err(werr("world_invalid_value", "node name must not be empty"));
        }
        if !names.insert(node.name.as_str()) {
            return Err(werr(
                "world_invalid_value",
                format!("duplicate node name '{}' in scene", node.name),
            ));
        }
        if !node.uid.is_empty() && !uids.insert(node.uid.as_str()) {
            return Err(werr(
                "world_duplicate_uid",
                format!("duplicate node uid '{}'", node.uid),
            ));
        }
        check_transform(&node.transform, &format!("node '{}'", node.name))?;
        if !node.pivot.is_finite() {
            return Err(werr(
                "world_invalid_transform",
                format!("node '{}' pivot must be finite", node.name),
            ));
        }
        check_string_list(&node.layers, &format!("node '{}' layers", node.name))?;
        check_string_list(&node.tags, &format!("node '{}' tags", node.name))?;
        for key in node.metadata.keys() {
            if key.trim().is_empty() {
                return Err(werr(
                    "world_invalid_value",
                    format!("node '{}' metadata keys must not be empty", node.name),
                ));
            }
        }
        if let Some(bounds) = &node.local_bounds {
            if !bounds.min.is_finite()
                || !bounds.max.is_finite()
                || bounds.min.x > bounds.max.x
                || bounds.min.y > bounds.max.y
                || bounds.min.z > bounds.max.z
            {
                return Err(werr(
                    "world_invalid_value",
                    format!("node '{}' local_bounds need finite min <= max", node.name),
                ));
            }
        }
        validate_node_payload(node, prefabs)?;
    }
    // Parents resolve, form a forest, depth bounded.
    let index = parent_index(nodes);
    for node in nodes {
        let mut current = node;
        let mut depth = 0usize;
        let mut seen: HashSet<usize> = HashSet::new();
        while let Some(parent) = &current.parent {
            let Some(&parent_idx) = index.get(parent.as_str()) else {
                return Err(werr(
                    "world_orphan",
                    format!(
                        "node '{}' parent '{parent}' does not resolve to a node in this scene",
                        node.name
                    ),
                ));
            };
            if !seen.insert(parent_idx) {
                return Err(werr(
                    "world_cycle",
                    format!("node '{}' parent chain contains a cycle", node.name),
                ));
            }
            depth += 1;
            if depth > MAX_NODE_DEPTH {
                return Err(werr(
                    "world_cycle",
                    format!(
                        "node '{}' hierarchy depth exceeds {MAX_NODE_DEPTH}",
                        node.name
                    ),
                ));
            }
            current = &nodes[parent_idx];
        }
    }
    Ok(())
}

/// Check scene-reference targets against known scene ids/UIDs.
pub fn validate_scene_refs(nodes: &[SceneNode], known_scenes: &[String]) -> WorldResult<()> {
    for node in nodes {
        if let NodeKind::SceneRef { target_scene, .. } = &node.kind {
            if !known_scenes.iter().any(|s| s == target_scene) {
                return Err(werr(
                    "world_broken_reference",
                    format!(
                        "node '{}' references unknown scene '{target_scene}'",
                        node.name
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Validate prefab definitions: unique ids, template forests,
/// dependency resolution, and no prefab dependency cycles
/// (declared dependencies plus nested instances).
pub fn validate_prefabs(prefabs: &[PrefabDef]) -> WorldResult<()> {
    let mut ids = HashSet::new();
    let mut uids = HashSet::new();
    for prefab in prefabs {
        if prefab.id.trim().is_empty() || !ids.insert(prefab.id.as_str()) {
            return Err(werr(
                "world_invalid_value",
                format!("duplicate or empty prefab id '{}'", prefab.id),
            ));
        }
        if !prefab.uid.is_empty() && !uids.insert(prefab.uid.as_str()) {
            return Err(werr(
                "world_duplicate_uid",
                format!("duplicate prefab uid '{}'", prefab.uid),
            ));
        }
        if prefab.nodes.is_empty() {
            return Err(werr(
                "world_invalid_value",
                format!(
                    "prefab '{}' must contain at least one template node",
                    prefab.id
                ),
            ));
        }
        validate_nodes(&prefab.nodes, prefabs)
            .map_err(|e| werr(e.code, format!("prefab '{}': {}", prefab.id, e.message)))?;
        for dependency in &prefab.dependencies {
            if find_prefab(prefabs, dependency).is_some() {
                continue;
            }
            // Otherwise it must be a legal asset path.
            validate_asset_path(dependency).map_err(|_| {
                werr(
                    "world_broken_reference",
                    format!(
                        "prefab '{}' dependency '{dependency}' is neither a prefab id nor a project-relative asset path",
                        prefab.id
                    ),
                )
            })?;
        }
    }
    // Dependency cycles (declared + nested instances).
    fn edges<'a>(prefab: &'a PrefabDef, prefabs: &'a [PrefabDef]) -> Vec<&'a str> {
        let mut out: Vec<&str> = Vec::new();
        for dependency in &prefab.dependencies {
            if let Some(target) = find_prefab(prefabs, dependency) {
                out.push(target.id.as_str());
            }
        }
        for node in &prefab.nodes {
            if let NodeKind::PrefabInstance { prefab: inner, .. } = &node.kind {
                if let Some(target) = find_prefab(prefabs, inner) {
                    out.push(target.id.as_str());
                }
            }
        }
        out
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Visiting,
        Done,
    }
    fn visit(
        id: &str,
        prefabs: &[PrefabDef],
        marks: &mut HashMap<String, Mark>,
    ) -> WorldResult<()> {
        match marks.get(id) {
            Some(Mark::Done) => return Ok(()),
            Some(Mark::Visiting) => {
                return Err(werr(
                    "world_cycle",
                    format!("prefab dependency cycle reaches '{id}' again"),
                ))
            }
            None => {}
        }
        marks.insert(id.to_string(), Mark::Visiting);
        if let Some(prefab) = prefabs.iter().find(|p| p.id == id) {
            for next in edges(prefab, prefabs) {
                visit(next, prefabs, marks)?;
            }
        }
        marks.insert(id.to_string(), Mark::Done);
        Ok(())
    }
    let mut marks = HashMap::new();
    for prefab in prefabs {
        visit(&prefab.id, prefabs, &mut marks)?;
    }
    Ok(())
}

/// Non-fatal prefab diagnostics (RM-1196): unused definitions,
/// implicit dependencies not declared, override coverage.
pub fn prefab_diagnostics(scenes_nodes: &[&[SceneNode]], prefabs: &[PrefabDef]) -> Vec<String> {
    let mut out = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    let mut instances = 0usize;
    let scan = |nodes: &[SceneNode], used: &mut HashSet<String>| {
        for node in nodes {
            if let NodeKind::PrefabInstance { prefab, .. } = &node.kind {
                if let Some(def) = find_prefab(prefabs, prefab) {
                    used.insert(def.id.clone());
                }
            }
        }
    };
    for nodes in scenes_nodes {
        instances += nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::PrefabInstance { .. }))
            .count();
        scan(nodes, &mut used);
    }
    for prefab in prefabs {
        scan(&prefab.nodes, &mut used);
    }
    for prefab in prefabs {
        if !used.contains(&prefab.id) {
            out.push(format!(
                "prefab '{}' is defined but never instantiated",
                prefab.id
            ));
        }
        for node in &prefab.nodes {
            if let NodeKind::PrefabInstance { prefab: inner, .. } = &node.kind {
                if let Some(def) = find_prefab(prefabs, inner) {
                    if !prefab.dependencies.iter().any(|d| d == &def.id) {
                        out.push(format!(
                            "prefab '{}' instantiates '{}' without declaring it in dependencies",
                            prefab.id, def.id
                        ));
                    }
                }
            }
            // Asset references inside templates should be declared.
            let asset = match &node.kind {
                NodeKind::Character { asset, .. } => Some(asset.as_str()),
                NodeKind::Sprite { asset, .. } => Some(asset.as_str()),
                _ => None,
            };
            if let Some(asset) = asset {
                if !prefab.dependencies.iter().any(|d| d == asset) {
                    out.push(format!(
                        "prefab '{}' template node '{}' uses asset '{asset}' not declared in dependencies",
                        prefab.id, node.name
                    ));
                }
            }
        }
    }
    out.push(format!(
        "{instances} prefab instance(s) across {} scene(s), {} definition(s)",
        scenes_nodes.len(),
        prefabs.len()
    ));
    out
}

// ---- evaluation --------------------------------------------------------

/// Where an evaluated node came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeSource {
    Authored,
    Prefab {
        instance_uid: String,
        template_uid: String,
        prefab_id: String,
    },
}

/// Performance counters for one evaluation (RM-1193).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldStats {
    pub authored_nodes: usize,
    pub expanded_nodes: usize,
    pub roots: usize,
    pub max_depth: usize,
    pub matrix_composes: usize,
    pub bounds_computed: usize,
    pub visible_nodes: usize,
    pub renderable_nodes: usize,
    pub draw_calls_estimate: usize,
    pub triangles_estimate: usize,
    pub by_kind: BTreeMap<String, usize>,
}

/// One evaluated node: world matrix/transform/bounds plus
/// effective (inherited) flags. Bounds are recomputed on every
/// evaluation — there is no cache to invalidate, so animation
/// tracks and edits are always reflected (RM-1165 rule).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluatedNode {
    pub uid: String,
    pub name: String,
    pub kind: NodeKind,
    pub parent_uid: Option<String>,
    pub depth: usize,
    pub sibling_index: usize,
    pub local_transform: Transform,
    pub pivot: Vec3,
    pub world_transform: Transform,
    pub world_matrix: Mat4,
    pub parent_world_matrix: Mat4,
    pub visible: bool,
    pub render_enabled: bool,
    pub selectable: bool,
    pub locked: bool,
    pub layers: Vec<String>,
    pub tags: Vec<String>,
    pub metadata: BTreeMap<String, String>,
    pub components: Vec<NodeComponent>,
    pub local_bounds: Aabb,
    pub world_bounds: Aabb,
    pub world_sphere: BoundingSphere,
    pub source: NodeSource,
}

impl EvaluatedNode {
    pub fn kind_str(&self) -> &'static str {
        self.kind.as_str()
    }
    pub fn world_position(&self) -> Vec3 {
        self.world_matrix.translation_part()
    }
    /// Authored node to select/edit for this evaluated node.
    pub fn source_uid(&self) -> &str {
        match &self.source {
            NodeSource::Authored => &self.uid,
            NodeSource::Prefab { instance_uid, .. } => instance_uid,
        }
    }
    pub fn is_renderable(&self) -> bool {
        self.kind.is_directly_renderable()
            || self.components.iter().any(|c| c.kind_str() == "renderable")
    }
}

/// Deterministic evaluation result: DFS pre-order, siblings
/// sorted by (`order`, name, uid) — the stable update order
/// (RM-1154). Prefab expansions appear as children of their
/// instance with namespaced UIDs (`instance/template`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldEvaluation {
    pub nodes: Vec<EvaluatedNode>,
    pub stats: WorldStats,
}

impl WorldEvaluation {
    pub fn get(&self, uid_or_name: &str) -> Option<&EvaluatedNode> {
        self.nodes
            .iter()
            .find(|n| n.uid == uid_or_name || n.name == uid_or_name)
    }

    pub fn children_of(&self, uid: &str) -> Vec<&EvaluatedNode> {
        self.nodes
            .iter()
            .filter(|n| n.parent_uid.as_deref() == Some(uid))
            .collect()
    }

    pub fn subtree(&self, uid: &str) -> Vec<&EvaluatedNode> {
        let mut out = Vec::new();
        let mut stack = vec![uid.to_string()];
        let mut seen = HashSet::new();
        while let Some(current) = stack.pop() {
            if !seen.insert(current.clone()) {
                continue;
            }
            if let Some(node) = self.nodes.iter().find(|n| n.uid == current) {
                out.push(node);
            }
            for child in self.children_of(&current) {
                stack.push(child.uid.clone());
            }
        }
        // Restore evaluation order.
        let order: HashMap<&str, usize> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.uid.as_str(), i))
            .collect();
        out.sort_by_key(|n| order.get(n.uid.as_str()).copied().unwrap_or(usize::MAX));
        out
    }

    /// Picking (RM-1167): ray vs world AABB, nearest first.
    /// Mesh-triangle picking is not implemented; bounds picking
    /// is the documented contract.
    pub fn pick_all(&self, ray: Ray, options: PickOptions) -> Vec<PickHit> {
        let mut hits: Vec<PickHit> = Vec::new();
        for node in &self.nodes {
            // Container bounds union their children; picking them
            // would shadow every child hit. Containers stay
            // selectable through the tree/query surfaces.
            if matches!(
                node.kind,
                NodeKind::Group | NodeKind::PrefabInstance { .. } | NodeKind::SceneRef { .. }
            ) {
                continue;
            }
            if !options.include_hidden && !node.visible {
                continue;
            }
            if options.selectable_only && !node.selectable {
                continue;
            }
            if let Some((distance, point, normal)) = ray.intersect_aabb(node.world_bounds) {
                if distance > options.max_distance {
                    continue;
                }
                hits.push(PickHit {
                    uid: node.uid.clone(),
                    name: node.name.clone(),
                    kind: node.kind_str().to_string(),
                    distance,
                    point,
                    normal,
                    source_uid: node.source_uid().to_string(),
                    template_uid: match &node.source {
                        NodeSource::Prefab { template_uid, .. } => Some(template_uid.clone()),
                        NodeSource::Authored => None,
                    },
                });
            }
        }
        hits.sort_by(|a, b| {
            a.distance
                .partial_cmp(&b.distance)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.uid.cmp(&b.uid))
        });
        hits
    }

    pub fn pick(&self, ray: Ray, options: PickOptions) -> Option<PickHit> {
        self.pick_all(ray, options).into_iter().next()
    }

    pub fn query(&self, query: &NodeQuery) -> Vec<&EvaluatedNode> {
        let subtree: Option<HashSet<String>> = query
            .subtree_of
            .as_ref()
            .map(|uid| self.subtree(uid).iter().map(|n| n.uid.clone()).collect());
        self.nodes
            .iter()
            .filter(|node| {
                if let Some(tag) = &query.tag {
                    if !node.tags.iter().any(|t| t == tag) {
                        return false;
                    }
                }
                if let Some(kind) = &query.kind {
                    if node.kind_str() != kind {
                        return false;
                    }
                }
                if let Some(name) = &query.name_contains {
                    if !node
                        .name
                        .to_ascii_lowercase()
                        .contains(&name.to_ascii_lowercase())
                    {
                        return false;
                    }
                }
                if let Some(layer) = &query.layer {
                    if !node.layers.iter().any(|l| l == layer) {
                        return false;
                    }
                }
                if let Some(parent) = &query.parent_uid {
                    if node.parent_uid.as_deref() != Some(parent.as_str()) {
                        return false;
                    }
                }
                if let Some(set) = &subtree {
                    if !set.contains(&node.uid) {
                        return false;
                    }
                }
                if let Some((center, radius)) = query.near {
                    if node.world_bounds.distance_to_point(center) > radius {
                        return false;
                    }
                }
                if query.visible_only && !node.visible {
                    return false;
                }
                if query.renderable_only && !node.is_renderable() {
                    return false;
                }
                true
            })
            .collect()
    }
}

/// Agent-friendly node query (RM-1187): all filters AND together.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeQuery {
    pub tag: Option<String>,
    pub kind: Option<String>,
    pub name_contains: Option<String>,
    pub layer: Option<String>,
    pub parent_uid: Option<String>,
    pub subtree_of: Option<String>,
    pub near: Option<(Vec3, f32)>,
    pub visible_only: bool,
    pub renderable_only: bool,
}

struct EvalEntry {
    node: SceneNode,
    uid: String,
    parent_uid: Option<String>,
    parent_matrix: Mat4,
    parent_visible: bool,
    parent_render: bool,
    parent_locked: bool,
    depth: usize,
    sibling_index: usize,
    source: NodeSource,
    prefab_depth: usize,
    /// Overrides of the enclosing prefab instance, applied to
    /// matching template descendants during expansion.
    overrides: Vec<PrefabOverride>,
}

fn sorted_children<'a>(
    nodes: &'a [SceneNode],
    parent_identity: Option<&str>,
    index: &HashMap<String, usize>,
) -> Vec<&'a SceneNode> {
    let mut children: Vec<&SceneNode> = nodes
        .iter()
        .filter(|node| match (&node.parent, parent_identity) {
            (None, None) => true,
            (Some(parent), Some(identity)) => {
                index.get(parent.as_str()).map(|&i| nodes[i].identity()) == Some(identity)
            }
            _ => false,
        })
        .collect();
    children.sort_by(|a, b| {
        a.order
            .cmp(&b.order)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.effective_uid().cmp(&b.effective_uid()))
    });
    children
}

fn apply_override(node: &mut SceneNode, over: &PrefabOverride) {
    if let Some(transform) = over.transform {
        node.transform = transform;
    }
    if let Some(visible) = over.visible {
        node.visible = visible;
    }
    if let Some(render_enabled) = over.render_enabled {
        node.render_enabled = render_enabled;
    }
    if let Some(color) = over.color {
        match &mut node.kind {
            NodeKind::Mesh { material, .. }
            | NodeKind::InstancedMesh { material, .. }
            | NodeKind::Terrain { material, .. } => {
                material.base_color = color;
            }
            _ => {}
        }
        for component in &mut node.components {
            if let NodeComponent::Renderable { material, .. } = component {
                material.base_color = color;
            }
        }
    }
    for tag in &over.tags_add {
        if !node.tags.contains(tag) {
            node.tags.push(tag.clone());
        }
    }
}

/// Evaluate a node forest. `local_overrides` maps node UID or
/// name to a replacement local transform (animation tracks).
/// Assumes validation passed; nodes whose parent cannot be
/// resolved are omitted rather than panicking (validation
/// reports them as orphans before evaluation).
pub fn evaluate_nodes(
    nodes: &[SceneNode],
    prefabs: &[PrefabDef],
    local_overrides: &HashMap<String, Transform>,
) -> WorldEvaluation {
    let index = parent_index(nodes);
    let mut stats = WorldStats {
        authored_nodes: nodes.len(),
        ..WorldStats::default()
    };
    let mut out: Vec<EvaluatedNode> = Vec::new();
    // Explicit stack (deep hierarchies must not overflow).
    // Children are pushed in reverse so pop order is DFS order.
    let mut stack: Vec<EvalEntry> = Vec::new();
    let roots = sorted_children(nodes, None, &index);
    stats.roots = roots.len();
    for (sibling_index, node) in roots.iter().enumerate().rev() {
        stack.push(EvalEntry {
            node: (*node).clone(),
            uid: node.effective_uid(),
            parent_uid: None,
            parent_matrix: Mat4::identity(),
            parent_visible: true,
            parent_render: true,
            parent_locked: false,
            depth: 0,
            sibling_index,
            source: NodeSource::Authored,
            prefab_depth: 0,
            overrides: Vec::new(),
        });
    }
    while let Some(entry) = stack.pop() {
        let node = &entry.node;
        let local = local_overrides
            .get(&entry.uid)
            .or_else(|| {
                // Name-keyed overrides (animation tracks) apply to
                // authored nodes only, never to every prefab
                // expansion sharing a template name.
                matches!(entry.source, NodeSource::Authored)
                    .then(|| local_overrides.get(&node.name))
                    .flatten()
            })
            .copied()
            .unwrap_or(node.transform);
        let local_matrix = Mat4::from_transform_pivot(local, node.pivot);
        let world_matrix = entry.parent_matrix.multiply(local_matrix);
        stats.matrix_composes += 1;
        let visible = entry.parent_visible && node.visible;
        let render_enabled = visible && entry.parent_render && node.render_enabled;
        let locked = entry.parent_locked || node.locked;
        let selectable = node.selectable && visible && !locked;
        let world_transform = world_matrix.decompose(1e-3).unwrap_or(Transform {
            position: world_matrix.translation_part(),
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::ONE,
        });
        let local_bounds = node.computed_local_bounds();
        let world_bounds = local_bounds.transformed(world_matrix);
        stats.bounds_computed += 1;
        stats.max_depth = stats.max_depth.max(entry.depth);
        *stats
            .by_kind
            .entry(node.kind_str().to_string())
            .or_insert(0) += 1;
        if visible {
            stats.visible_nodes += 1;
        }
        let evaluated = EvaluatedNode {
            uid: entry.uid.clone(),
            name: node.name.clone(),
            kind: node.kind.clone(),
            parent_uid: entry.parent_uid.clone(),
            depth: entry.depth,
            sibling_index: entry.sibling_index,
            local_transform: local,
            pivot: node.pivot,
            world_transform,
            world_matrix,
            parent_world_matrix: entry.parent_matrix,
            visible,
            render_enabled,
            selectable,
            locked,
            layers: node.layers.clone(),
            tags: node.tags.clone(),
            metadata: node.metadata.clone(),
            components: node.components.clone(),
            local_bounds,
            world_bounds,
            world_sphere: world_bounds.sphere(),
            source: entry.source.clone(),
        };
        if evaluated.is_renderable() && render_enabled {
            stats.renderable_nodes += 1;
            stats.draw_calls_estimate += 1;
            stats.triangles_estimate += triangle_estimate(&evaluated);
        }
        out.push(evaluated);

        // Gather children. A prefab instance expands its
        // template roots; authored children (scene nodes
        // parented to the instance, or template children of an
        // expanded node) follow after the expansion.
        let mut children: Vec<EvalEntry> = Vec::new();
        if let NodeKind::PrefabInstance { prefab, overrides } = &node.kind {
            if entry.prefab_depth < MAX_PREFAB_DEPTH {
                if let Some(def) = find_prefab(prefabs, prefab) {
                    children.extend(expand_prefab_roots(def, overrides, &entry, visible, locked));
                }
            }
        }
        let sibling_offset = children.len();
        if matches!(entry.source, NodeSource::Prefab { .. }) {
            let mut template_kids = prefab_children(prefabs, &entry, visible, locked);
            for kid in &mut template_kids {
                kid.sibling_index += sibling_offset;
            }
            children.extend(template_kids);
        } else {
            let kids = sorted_children(nodes, Some(node.identity()), &index);
            for (i, kid) in kids.iter().enumerate() {
                children.push(EvalEntry {
                    node: (*kid).clone(),
                    uid: kid.effective_uid(),
                    parent_uid: Some(entry.uid.clone()),
                    parent_matrix: world_matrix,
                    parent_visible: visible,
                    parent_render: entry.parent_render && node.render_enabled,
                    parent_locked: locked,
                    depth: entry.depth + 1,
                    sibling_index: sibling_offset + i,
                    source: NodeSource::Authored,
                    prefab_depth: entry.prefab_depth,
                    overrides: Vec::new(),
                });
            }
        }
        // Expansion entries carry a placeholder parent matrix;
        // their parent is this node, whose world matrix is now
        // known. Nested entries resolve the same way when their
        // own parent is popped.
        for child in children.iter_mut() {
            if child.parent_uid.as_deref() == Some(entry.uid.as_str()) {
                child.parent_matrix = world_matrix;
            }
        }
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    // World bounds: group/prefab/scene-ref nodes union their
    // children (reverse DFS order visits children first).
    let mut child_bounds: HashMap<String, Aabb> = HashMap::new();
    for node in out.iter_mut().rev() {
        if matches!(
            node.kind,
            NodeKind::Group | NodeKind::PrefabInstance { .. } | NodeKind::SceneRef { .. }
        ) {
            if let Some(union) = child_bounds.get(&node.uid) {
                node.world_bounds = *union;
                node.world_sphere = union.sphere();
                if let Some(inverse) = node.world_matrix.inverse() {
                    node.local_bounds = union.transformed(inverse);
                }
            }
        }
        if let Some(parent) = &node.parent_uid {
            let entry = child_bounds
                .entry(parent.clone())
                .or_insert(node.world_bounds);
            *entry = entry.union(node.world_bounds);
        }
    }
    stats.expanded_nodes = out.len();
    WorldEvaluation { nodes: out, stats }
}

fn triangle_estimate(node: &EvaluatedNode) -> usize {
    if let NodeKind::InstancedMesh {
        geometry,
        instances,
        ..
    } = &node.kind
    {
        let per_instance = crate::geometry::primitive_triangle_count(*geometry);
        return per_instance * instances.len();
    }
    let geometry = match &node.kind {
        NodeKind::Mesh { geometry, .. } => Some(*geometry),
        NodeKind::Terrain { .. } => Some(PrimitiveKind::Plane),
        _ => node.components.iter().find_map(|c| match c {
            NodeComponent::Renderable { geometry, .. } => Some(*geometry),
            _ => None,
        }),
    };
    if let NodeKind::CustomMesh { indices, .. } = &node.kind {
        return indices.len() / 3;
    }
    match geometry {
        Some(kind) => crate::geometry::primitive_triangle_count(kind),
        None => 0,
    }
}

/// Template roots of a prefab instance as evaluation entries.
/// Nested template children resolve when each expanded node is
/// popped ([`prefab_children`]), so parent matrices are always
/// the real evaluated ones. Overrides travel on the entry.
fn expand_prefab_roots(
    def: &PrefabDef,
    overrides: &[PrefabOverride],
    entry: &EvalEntry,
    visible: bool,
    locked: bool,
) -> Vec<EvalEntry> {
    let template_index = parent_index(&def.nodes);
    let roots = sorted_children(&def.nodes, None, &template_index);
    roots
        .iter()
        .enumerate()
        .map(|(sibling_index, template)| {
            let mut node = (*template).clone();
            if let Some(over) = overrides.iter().find(|o| {
                o.target == template.name || (!template.uid.is_empty() && o.target == template.uid)
            }) {
                apply_override(&mut node, over);
            }
            EvalEntry {
                uid: format!("{}/{}", entry.uid, template.effective_uid()),
                parent_uid: Some(entry.uid.clone()),
                parent_matrix: Mat4::identity(), // patched by caller
                parent_visible: visible,
                parent_render: entry.parent_render && entry.node.render_enabled,
                parent_locked: locked,
                depth: entry.depth + 1,
                sibling_index,
                source: NodeSource::Prefab {
                    instance_uid: entry.uid.clone(),
                    template_uid: template.effective_uid(),
                    prefab_id: def.id.clone(),
                },
                prefab_depth: entry.prefab_depth + 1,
                overrides: overrides.to_vec(),
                node,
            }
        })
        .collect()
}

/// Children of an expanded template node, resolved from its
/// prefab definition, with the enclosing instance's overrides.
fn prefab_children(
    prefabs: &[PrefabDef],
    entry: &EvalEntry,
    visible: bool,
    locked: bool,
) -> Vec<EvalEntry> {
    let NodeSource::Prefab {
        instance_uid,
        template_uid,
        prefab_id,
    } = &entry.source
    else {
        return Vec::new();
    };
    let Some(def) = find_prefab(prefabs, prefab_id) else {
        return Vec::new();
    };
    let Some(template) = def
        .nodes
        .iter()
        .find(|n| &n.effective_uid() == template_uid)
    else {
        return Vec::new();
    };
    let template_index = parent_index(&def.nodes);
    let kids = sorted_children(&def.nodes, Some(template.identity()), &template_index);
    kids.iter()
        .enumerate()
        .map(|(sibling_index, kid)| {
            let mut node = (*kid).clone();
            if let Some(over) = entry
                .overrides
                .iter()
                .find(|o| o.target == kid.name || (!kid.uid.is_empty() && o.target == kid.uid))
            {
                apply_override(&mut node, over);
            }
            EvalEntry {
                uid: format!("{}/{}", instance_uid, kid.effective_uid()),
                parent_uid: Some(entry.uid.clone()),
                parent_matrix: Mat4::identity(), // patched by caller
                parent_visible: visible,
                parent_render: entry.parent_render && entry.node.render_enabled,
                parent_locked: locked,
                depth: entry.depth + 1,
                sibling_index,
                source: NodeSource::Prefab {
                    instance_uid: instance_uid.clone(),
                    template_uid: kid.effective_uid(),
                    prefab_id: prefab_id.clone(),
                },
                prefab_depth: entry.prefab_depth,
                overrides: entry.overrides.clone(),
                node,
            }
        })
        .collect()
}

/// Canonical serialization order: DFS pre-order with sorted
/// siblings; unresolvable-parent nodes appended sorted (they
/// fail validation, but serialization stays deterministic).
pub fn canonical_node_order(nodes: &[SceneNode]) -> Vec<SceneNode> {
    let index = parent_index(nodes);
    let mut out: Vec<SceneNode> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack: Vec<&SceneNode> = sorted_children(nodes, None, &index)
        .into_iter()
        .rev()
        .collect();
    while let Some(node) = stack.pop() {
        if !seen.insert(node.identity().to_string()) {
            continue;
        }
        out.push(node.clone());
        for kid in sorted_children(nodes, Some(node.identity()), &index)
            .into_iter()
            .rev()
        {
            stack.push(kid);
        }
    }
    let mut rest: Vec<&SceneNode> = nodes
        .iter()
        .filter(|n| !seen.contains(n.identity()))
        .collect();
    rest.sort_by(|a, b| a.name.cmp(&b.name));
    out.extend(rest.into_iter().cloned());
    out
}

// ---- transform-space helpers (RM-1155) ----------------------------------

/// Local point -> world point.
pub fn local_to_world(node: &EvaluatedNode, point: Vec3) -> Vec3 {
    node.world_matrix.transform_point(point)
}

/// World point -> local point (inverse world matrix).
pub fn world_to_local(node: &EvaluatedNode, point: Vec3) -> WorldResult<Vec3> {
    node.world_matrix
        .inverse()
        .map(|inverse| inverse.transform_point(point))
        .ok_or_else(|| {
            werr(
                "world_invalid_transform",
                format!("node '{}' world matrix is singular", node.name),
            )
        })
}

/// Parent-relative transform of an evaluated node, recovered
/// from matrices (equals the local transform up to pivot).
pub fn parent_relative_transform(node: &EvaluatedNode) -> WorldResult<Transform> {
    let inverse = node.parent_world_matrix.inverse().ok_or_else(|| {
        werr(
            "world_invalid_transform",
            format!("node '{}' parent world matrix is singular", node.name),
        )
    })?;
    inverse.multiply(node.world_matrix).decompose(1e-3)
}

/// View matrix from a camera node (world position + look_at, or
/// forward -Z when no look_at is authored).
pub fn camera_view_matrix(node: &EvaluatedNode) -> Mat4 {
    let eye = node.world_position();
    let target = match &node.kind {
        NodeKind::Camera {
            look_at: Some(target),
            ..
        } => *target,
        _ => {
            eye + node
                .world_matrix
                .transform_direction(Vec3::new(0.0, 0.0, -1.0))
        }
    };
    let up = vec_normalize(
        node.world_matrix
            .transform_direction(Vec3::new(0.0, 1.0, 0.0)),
    );
    let up = if up.length() == 0.0 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        up
    };
    Mat4::look_at(eye, target, up)
}

/// World point -> view (camera) space point.
pub fn world_to_view(camera: &EvaluatedNode, point: Vec3) -> Vec3 {
    camera_view_matrix(camera).transform_point(point)
}

/// Curve polyline length (closed curves wrap to the first point).
pub fn curve_length(points: &[Vec3], closed: bool) -> f32 {
    let mut total = 0.0;
    for pair in points.windows(2) {
        total += (pair[1] - pair[0]).length();
    }
    if closed && points.len() > 2 {
        total += (points[0] - points[points.len() - 1]).length();
    }
    total
}

/// Point at normalized arc length `t` in [0, 1] along a curve
/// (camera-rail sampling, RM-1171 data path).
pub fn curve_sample(points: &[Vec3], closed: bool, t: f32) -> Vec3 {
    if points.is_empty() {
        return Vec3::ZERO;
    }
    if points.len() == 1 {
        return points[0];
    }
    let total = curve_length(points, closed);
    if total == 0.0 {
        return points[0];
    }
    let mut remaining = t.clamp(0.0, 1.0) * total;
    let segments = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    for i in 0..segments {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let len = (b - a).length();
        if remaining <= len {
            return if len == 0.0 {
                a
            } else {
                a.lerp(b, remaining / len)
            };
        }
        remaining -= len;
    }
    *points.last().unwrap()
}

/// Deterministic particle offsets (seeded, no ambient RNG):
/// `count` points in a sphere of radius `spread`.
pub fn particle_positions(seed: u64, count: u32, spread: f32) -> Vec<Vec3> {
    (0..count)
        .map(|i| {
            let unit = |salt: u64| {
                let mut z = seed
                    .wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                    .wrapping_add(salt.wrapping_mul(0xBF58_476D_1CE4_E5B9));
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^= z >> 31;
                ((z >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
            };
            Vec3::new(unit(1), unit(2), unit(3)).scale(spread)
        })
        .collect()
}

// ---- spatial index (RM-1166) -------------------------------------------

/// Uniform-grid spatial index over evaluated world bounds, for
/// raycasting candidates, AABB/frustum culling queries, and
/// proximity. Nodes spanning too many cells go to an always-
/// tested overflow list, so results are exact (verified against
/// brute force in tests), never approximate.
pub struct SpatialIndex<'a> {
    evaluation: &'a WorldEvaluation,
    cell_size: f32,
    cells: HashMap<(i32, i32, i32), Vec<usize>>,
    overflow: Vec<usize>,
}

impl<'a> SpatialIndex<'a> {
    pub fn build(evaluation: &'a WorldEvaluation) -> SpatialIndex<'a> {
        let mut extent: Option<Aabb> = None;
        for node in &evaluation.nodes {
            extent = Some(match extent {
                None => node.world_bounds,
                Some(acc) => acc.union(node.world_bounds),
            });
        }
        let cell_size = match extent {
            Some(bounds) => {
                let size = bounds.size();
                let volume = (size.x.max(0.001) * size.y.max(0.001) * size.z.max(0.001)).cbrt();
                let per_node = (evaluation.nodes.len().max(1) as f32).cbrt();
                (volume / per_node).clamp(0.05, 100.0)
            }
            None => 1.0,
        };
        SpatialIndex::with_cell_size(evaluation, cell_size)
    }

    pub fn with_cell_size(evaluation: &'a WorldEvaluation, cell_size: f32) -> SpatialIndex<'a> {
        let cell_size = if cell_size.is_finite() && cell_size > 0.0 {
            cell_size
        } else {
            1.0
        };
        let mut index = SpatialIndex {
            evaluation,
            cell_size,
            cells: HashMap::new(),
            overflow: Vec::new(),
        };
        for (i, node) in evaluation.nodes.iter().enumerate() {
            let (lo, hi) = index.cell_range(node.world_bounds);
            let count =
                (hi.0 - lo.0 + 1) as i64 * (hi.1 - lo.1 + 1) as i64 * (hi.2 - lo.2 + 1) as i64;
            if count > 64 {
                index.overflow.push(i);
                continue;
            }
            for x in lo.0..=hi.0 {
                for y in lo.1..=hi.1 {
                    for z in lo.2..=hi.2 {
                        index.cells.entry((x, y, z)).or_default().push(i);
                    }
                }
            }
        }
        index
    }

    fn cell_of(&self, p: Vec3) -> (i32, i32, i32) {
        (
            (p.x / self.cell_size).floor() as i32,
            (p.y / self.cell_size).floor() as i32,
            (p.z / self.cell_size).floor() as i32,
        )
    }

    fn cell_range(&self, bounds: Aabb) -> ((i32, i32, i32), (i32, i32, i32)) {
        (self.cell_of(bounds.min), self.cell_of(bounds.max))
    }

    fn collect(&self, indices: impl Iterator<Item = usize>) -> Vec<&'a EvaluatedNode> {
        let mut seen: Vec<usize> = indices.collect();
        seen.sort_unstable();
        seen.dedup();
        seen.into_iter()
            .map(|i| &self.evaluation.nodes[i])
            .collect()
    }

    /// Nodes whose world bounds intersect `bounds` (culling).
    pub fn query_aabb(&self, bounds: Aabb) -> Vec<&'a EvaluatedNode> {
        let (lo, hi) = self.cell_range(bounds);
        let mut candidates: Vec<usize> = self.overflow.clone();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(list) = self.cells.get(&(x, y, z)) {
                        candidates.extend(list.iter().copied());
                    }
                }
            }
        }
        self.collect(candidates.into_iter())
            .into_iter()
            .filter(|node| node.world_bounds.intersects(bounds))
            .collect()
    }

    /// Nodes within `radius` of `center` (bounds distance).
    pub fn query_radius(&self, center: Vec3, radius: f32) -> Vec<&'a EvaluatedNode> {
        let bounds = Aabb::from_center_half(center, Vec3::new(radius, radius, radius));
        self.query_aabb(bounds)
            .into_iter()
            .filter(|node| node.world_bounds.distance_to_point(center) <= radius)
            .collect()
    }

    /// Candidate nodes a ray may hit (grid DDA walk, bounded),
    /// exact-filtered by ray/AABB intersection.
    pub fn ray_candidates(&self, ray: Ray, max_distance: f32) -> Vec<&'a EvaluatedNode> {
        let mut candidates: Vec<usize> = self.overflow.clone();
        // Amanatides & Woo voxel traversal.
        let origin = ray.origin.to_array();
        let direction = ray.direction.to_array();
        let mut cell = [
            (origin[0] / self.cell_size).floor() as i32,
            (origin[1] / self.cell_size).floor() as i32,
            (origin[2] / self.cell_size).floor() as i32,
        ];
        let mut step = [0i32; 3];
        let mut t_max = [f32::INFINITY; 3];
        let mut t_delta = [f32::INFINITY; 3];
        for axis in 0..3 {
            if direction[axis] > 1e-9 {
                step[axis] = 1;
                let boundary = (cell[axis] + 1) as f32 * self.cell_size;
                t_max[axis] = (boundary - origin[axis]) / direction[axis];
                t_delta[axis] = self.cell_size / direction[axis];
            } else if direction[axis] < -1e-9 {
                step[axis] = -1;
                let boundary = cell[axis] as f32 * self.cell_size;
                t_max[axis] = (boundary - origin[axis]) / direction[axis];
                t_delta[axis] = -self.cell_size / direction[axis];
            }
        }
        let limit = if max_distance.is_finite() {
            max_distance
        } else {
            // Walk far enough to cross the indexed extent.
            self.cell_size * 4096.0
        };
        for _ in 0..8192 {
            if let Some(list) = self.cells.get(&(cell[0], cell[1], cell[2])) {
                candidates.extend(list.iter().copied());
            }
            let axis = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
                0
            } else if t_max[1] <= t_max[2] {
                1
            } else {
                2
            };
            let t = t_max[axis];
            if t > limit || !t.is_finite() {
                break;
            }
            cell[axis] += step[axis];
            t_max[axis] += t_delta[axis];
        }
        self.collect(candidates.into_iter())
            .into_iter()
            .filter(|node| {
                ray.intersect_aabb(node.world_bounds)
                    .is_some_and(|(distance, _, _)| distance <= max_distance)
            })
            .collect()
    }
}

// ---- debug visualization + snapshots (RM-1189, RM-1194) ----------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DebugBounds {
    pub uid: String,
    pub name: String,
    pub kind: String,
    pub bounds: Aabb,
    pub origin: Vec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DebugLight {
    pub uid: String,
    pub name: String,
    pub light: String,
    pub position: Vec3,
    pub direction: Vec3,
    pub range: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DebugCamera {
    pub uid: String,
    pub name: String,
    pub position: Vec3,
    pub frustum_corners: [Vec3; 8],
}

/// Debug-visualization data: bounds, origins, lights, camera
/// frustums. Data only — rendering it is the editor's job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DebugVisualization {
    pub bounds: Vec<DebugBounds>,
    pub lights: Vec<DebugLight>,
    pub cameras: Vec<DebugCamera>,
}

pub fn debug_visualization(evaluation: &WorldEvaluation, aspect: f32) -> DebugVisualization {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        16.0 / 9.0
    };
    let mut out = DebugVisualization {
        bounds: Vec::new(),
        lights: Vec::new(),
        cameras: Vec::new(),
    };
    for node in &evaluation.nodes {
        out.bounds.push(DebugBounds {
            uid: node.uid.clone(),
            name: node.name.clone(),
            kind: node.kind_str().to_string(),
            bounds: node.world_bounds,
            origin: node.world_position(),
        });
        match &node.kind {
            NodeKind::Light {
                light,
                range,
                direction,
                ..
            } => out.lights.push(DebugLight {
                uid: node.uid.clone(),
                name: node.name.clone(),
                light: light.as_str().to_string(),
                position: node.world_position(),
                direction: vec_normalize(node.world_matrix.transform_direction(*direction)),
                range: *range,
            }),
            NodeKind::Camera {
                fov_degrees,
                near,
                far,
                ..
            } => {
                let view = camera_view_matrix(node);
                let Some(inverse_view) = view.inverse() else {
                    continue;
                };
                let tan_half = (fov_degrees.to_radians() / 2.0).tan();
                let mut corners = [Vec3::ZERO; 8];
                for (i, depth) in [*near, *far].iter().enumerate() {
                    let half_h = tan_half * depth;
                    let half_w = half_h * aspect;
                    for (j, (x, y)) in [
                        (-half_w, -half_h),
                        (half_w, -half_h),
                        (half_w, half_h),
                        (-half_w, half_h),
                    ]
                    .iter()
                    .enumerate()
                    {
                        corners[i * 4 + j] =
                            inverse_view.transform_point(Vec3::new(*x, *y, -*depth));
                    }
                }
                out.cameras.push(DebugCamera {
                    uid: node.uid.clone(),
                    name: node.name.clone(),
                    position: node.world_position(),
                    frustum_corners: corners,
                });
            }
            _ => {}
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotNode {
    pub uid: String,
    pub name: String,
    pub kind: String,
    pub parent_uid: Option<String>,
    pub world_position: Vec3,
    pub world_bounds: Aabb,
    pub visible: bool,
    pub render_enabled: bool,
    pub tags: Vec<String>,
}

/// Deterministic scene snapshot for review/regression (RM-1194):
/// evaluated node summary plus a SHA-256 over its canonical text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSnapshot {
    pub nodes: Vec<SnapshotNode>,
    pub hash: String,
}

pub fn scene_snapshot(evaluation: &WorldEvaluation) -> SceneSnapshot {
    let nodes: Vec<SnapshotNode> = evaluation
        .nodes
        .iter()
        .map(|node| SnapshotNode {
            uid: node.uid.clone(),
            name: node.name.clone(),
            kind: node.kind_str().to_string(),
            parent_uid: node.parent_uid.clone(),
            world_position: node.world_position(),
            world_bounds: node.world_bounds,
            visible: node.visible,
            render_enabled: node.render_enabled,
            tags: node.tags.clone(),
        })
        .collect();
    let mut canonical = String::new();
    for node in &nodes {
        canonical.push_str(&format!(
            "{}|{}|{}|{}|{:.6},{:.6},{:.6}|{:.6},{:.6},{:.6}|{:.6},{:.6},{:.6}|{}|{}|{}\n",
            node.uid,
            node.name,
            node.kind,
            node.parent_uid.as_deref().unwrap_or(""),
            node.world_position.x,
            node.world_position.y,
            node.world_position.z,
            node.world_bounds.min.x,
            node.world_bounds.min.y,
            node.world_bounds.min.z,
            node.world_bounds.max.x,
            node.world_bounds.max.y,
            node.world_bounds.max.z,
            node.visible,
            node.render_enabled,
            node.tags.join(","),
        ));
    }
    SceneSnapshot {
        hash: crate::sha256_hex(canonical.as_bytes()),
        nodes,
    }
}

/// Rotate a direction by Euler degrees (light/camera helpers).
pub fn rotate_direction(direction: Vec3, euler_deg: Vec3) -> Vec3 {
    rotate_euler_deg(direction, euler_deg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, kind: NodeKind) -> SceneNode {
        let mut node = SceneNode::new(name, kind);
        node.uid = stable_uid("node", name);
        node
    }

    fn mesh(name: &str, parent: Option<&str>, pos: Vec3) -> SceneNode {
        let mut node = node(name, NodeKind::parse("mesh").unwrap());
        node.parent = parent.map(str::to_string);
        node.transform.position = pos;
        node
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn mat4_compose_decompose_roundtrip_and_shear_rejected() {
        let transform = Transform {
            position: Vec3::new(1.0, 2.0, 3.0),
            rotation_euler_deg: Vec3::new(10.0, 40.0, -25.0),
            scale: Vec3::new(2.0, 0.5, 1.5),
        };
        let matrix = Mat4::from_transform(transform);
        let back = matrix.decompose(1e-3).unwrap();
        close(back.position.x, 1.0);
        close(back.scale.x, 2.0);
        close(back.scale.y, 0.5);
        assert!(Mat4::from_transform(back).approx_eq(matrix, 1e-4));
        // Inverse roundtrip.
        let inverse = matrix.inverse().unwrap();
        assert!(matrix.multiply(inverse).approx_eq(Mat4::identity(), 1e-4));
        // Shear is rejected, not approximated.
        let mut sheared = Mat4::identity();
        sheared.0[4] = 0.5;
        assert_eq!(
            sheared.decompose(1e-3).unwrap_err().code,
            "world_invalid_transform"
        );
        // Pivot lands on position.
        let pivot_matrix = Mat4::from_transform_pivot(transform, Vec3::new(0.5, 0.0, 0.0));
        let landed = pivot_matrix.transform_point(Vec3::new(0.5, 0.0, 0.0));
        close(landed.x, 1.0);
        close(landed.y, 2.0);
    }

    #[test]
    fn hierarchy_world_transforms_and_deterministic_order() {
        let mut root = node("root", NodeKind::Group);
        root.transform.position = Vec3::new(1.0, 0.0, 0.0);
        root.transform.rotation_euler_deg = Vec3::new(0.0, 90.0, 0.0);
        let mut child_b = mesh("b", Some("root"), Vec3::new(0.0, 1.0, 0.0));
        child_b.order = 2;
        let mut child_a = mesh("a", Some("root"), Vec3::new(1.0, 0.0, 0.0));
        child_a.order = 1;
        // File order is shuffled; evaluation order is canonical.
        let nodes = vec![child_b, root, child_a];
        validate_nodes(&nodes, &[]).unwrap();
        let evaluation = evaluate_nodes(&nodes, &[], &HashMap::new());
        let names: Vec<&str> = evaluation.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["root", "a", "b"]);
        // Child a at local +X under a Y-90 root: world -Z from root.
        let a = evaluation.get("a").unwrap();
        close(a.world_position().x, 1.0);
        close(a.world_position().z, -1.0);
        // Parent-relative recovery and space helpers.
        let relative = parent_relative_transform(a).unwrap();
        close(relative.position.x, 1.0);
        let local = world_to_local(a, a.world_position()).unwrap();
        close(local.x, 0.0);
        close(local_to_world(a, Vec3::ZERO).z, -1.0);
        // Canonical serialization order matches evaluation order.
        let canonical = canonical_node_order(&nodes);
        assert_eq!(
            canonical
                .iter()
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>(),
            names
        );
    }

    #[test]
    fn validation_invariants_have_stable_codes() {
        // Duplicate UID.
        let mut a = mesh("a", None, Vec3::ZERO);
        let mut b = mesh("b", None, Vec3::ZERO);
        b.uid = a.uid.clone();
        assert_eq!(
            validate_nodes(&[a.clone(), b], &[]).unwrap_err().code,
            "world_duplicate_uid"
        );
        // Orphan parent.
        a.parent = Some("ghost".to_string());
        assert_eq!(
            validate_nodes(std::slice::from_ref(&a), &[])
                .unwrap_err()
                .code,
            "world_orphan"
        );
        // Cycle.
        let mut x = node("x", NodeKind::Group);
        let mut y = node("y", NodeKind::Group);
        x.parent = Some("y".to_string());
        y.parent = Some("x".to_string());
        assert_eq!(
            validate_nodes(&[x, y], &[]).unwrap_err().code,
            "world_cycle"
        );
        // Invalid scale.
        let mut bad = mesh("bad", None, Vec3::ZERO);
        bad.transform.scale = Vec3::new(0.0, 1.0, 1.0);
        assert_eq!(
            validate_nodes(&[bad], &[]).unwrap_err().code,
            "world_invalid_transform"
        );
        // Broken prefab + scene references.
        let instance = node(
            "inst",
            NodeKind::PrefabInstance {
                prefab: "nope".to_string(),
                overrides: Vec::new(),
            },
        );
        assert_eq!(
            validate_nodes(&[instance], &[]).unwrap_err().code,
            "world_broken_reference"
        );
        let reference = node(
            "ref",
            NodeKind::SceneRef {
                target_scene: "elsewhere".to_string(),
                time_offset_frames: 0,
            },
        );
        validate_nodes(std::slice::from_ref(&reference), &[]).unwrap();
        assert_eq!(
            validate_scene_refs(&[reference], &["stage".to_string()])
                .unwrap_err()
                .code,
            "world_broken_reference"
        );
        // Duplicate component kind.
        let mut dup = mesh("dup", None, Vec3::ZERO);
        dup.components = vec![
            NodeComponent::Animatable {
                clip: None,
                speed: 1.0,
            },
            NodeComponent::Animatable {
                clip: None,
                speed: 2.0,
            },
        ];
        assert_eq!(
            validate_nodes(&[dup], &[]).unwrap_err().code,
            "world_invalid_value"
        );
    }

    fn lamp_prefab() -> PrefabDef {
        let mut post = mesh("post", None, Vec3::new(0.0, 0.5, 0.0));
        post.uid = stable_uid("node", "lamp/post");
        let mut bulb = mesh("bulb", Some("post"), Vec3::new(0.0, 0.6, 0.0));
        bulb.uid = stable_uid("node", "lamp/bulb");
        bulb.tags = vec!["glow".to_string()];
        PrefabDef {
            uid: stable_uid("prefab", "lamp"),
            id: "lamp".to_string(),
            name: "Lamp".to_string(),
            nodes: vec![post, bulb],
            dependencies: Vec::new(),
            description: String::new(),
        }
    }

    #[test]
    fn prefab_expansion_overrides_and_nesting() {
        let lamp = lamp_prefab();
        let pair = PrefabDef {
            uid: stable_uid("prefab", "lamp-pair"),
            id: "lamp-pair".to_string(),
            name: String::new(),
            nodes: vec![
                node(
                    "left",
                    NodeKind::PrefabInstance {
                        prefab: "lamp".to_string(),
                        overrides: Vec::new(),
                    },
                ),
                {
                    let mut right = node(
                        "right",
                        NodeKind::PrefabInstance {
                            prefab: "lamp".to_string(),
                            overrides: Vec::new(),
                        },
                    );
                    right.transform.position = Vec3::new(2.0, 0.0, 0.0);
                    right
                },
            ],
            dependencies: vec!["lamp".to_string()],
            description: String::new(),
        };
        let prefabs = vec![lamp, pair];
        validate_prefabs(&prefabs).unwrap();
        let mut instance = node(
            "lamps",
            NodeKind::PrefabInstance {
                prefab: "lamp-pair".to_string(),
                overrides: vec![PrefabOverride {
                    target: "left".to_string(),
                    transform: Some(Transform {
                        position: Vec3::new(-2.0, 0.0, 0.0),
                        rotation_euler_deg: Vec3::ZERO,
                        scale: Vec3::ONE,
                    }),
                    visible: None,
                    render_enabled: None,
                    color: None,
                    tags_add: vec!["hero".to_string()],
                }],
            },
        );
        instance.transform.position = Vec3::new(0.0, 0.0, -1.0);
        validate_nodes(std::slice::from_ref(&instance), &prefabs).unwrap();
        let evaluation = evaluate_nodes(&[instance], &prefabs, &HashMap::new());
        // instance + 2 inner instances + 2x(post+bulb).
        assert_eq!(evaluation.nodes.len(), 7);
        let bulbs: Vec<&EvaluatedNode> = evaluation.query(&NodeQuery {
            tag: Some("glow".to_string()),
            ..NodeQuery::default()
        });
        assert_eq!(bulbs.len(), 2);
        let xs: Vec<f32> = bulbs.iter().map(|b| b.world_position().x).collect();
        assert!(xs.iter().any(|x| (*x + 2.0).abs() < 1e-4), "{xs:?}");
        assert!(xs.iter().any(|x| (*x - 2.0).abs() < 1e-4), "{xs:?}");
        assert!(bulbs
            .iter()
            .all(|b| (b.world_position().y - 1.1).abs() < 1e-4));
        // Override tag landed on the left inner instance.
        assert_eq!(
            evaluation
                .query(&NodeQuery {
                    tag: Some("hero".to_string()),
                    ..NodeQuery::default()
                })
                .len(),
            1
        );
        // Prefab cycle is rejected.
        let mut cyclic = lamp_prefab();
        cyclic.dependencies = vec!["lamp".to_string()];
        assert_eq!(validate_prefabs(&[cyclic]).unwrap_err().code, "world_cycle");
        // Diagnostics mention usage.
        let diagnostics = prefab_diagnostics(&[&[]], &prefabs);
        assert!(diagnostics.iter().any(|d| d.contains("never instantiated")));
    }

    #[test]
    fn flags_layers_tags_bounds_and_picking() {
        let mut root = node("set", NodeKind::Group);
        root.tags = vec!["set".to_string()];
        root.layers = vec!["render:main".to_string()];
        let mut hero = mesh("hero", Some("set"), Vec3::new(0.0, 0.5, 0.0));
        hero.tags = vec!["hero".to_string()];
        hero.layers = vec!["render:main".to_string(), "select:actors".to_string()];
        let mut hidden = mesh("secret", Some("set"), Vec3::new(0.0, 0.5, 2.0));
        hidden.visible = false;
        let mut locked = mesh("plinth", Some("set"), Vec3::new(2.0, 0.5, 0.0));
        locked.locked = true;
        let nodes = vec![root, hero, hidden, locked];
        validate_nodes(&nodes, &[]).unwrap();
        let evaluation = evaluate_nodes(&nodes, &[], &HashMap::new());
        // Group bounds union children.
        let set = evaluation.get("set").unwrap();
        assert!(set.world_bounds.max.x >= 2.5);
        assert!(set.world_sphere.radius > 1.0);
        // Queries.
        assert_eq!(
            evaluation
                .query(&NodeQuery {
                    layer: Some("select:actors".to_string()),
                    ..NodeQuery::default()
                })
                .len(),
            1
        );
        assert_eq!(
            evaluation
                .query(&NodeQuery {
                    near: Some((Vec3::new(0.0, 0.5, 0.0), 0.6)),
                    visible_only: true,
                    ..NodeQuery::default()
                })
                .iter()
                .filter(|n| n.name == "hero")
                .count(),
            1
        );
        // Picking: nearest visible selectable; hidden skipped,
        // locked not selectable.
        let ray = Ray::new(Vec3::new(0.0, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0)).unwrap();
        let hit = evaluation.pick(ray, PickOptions::default()).unwrap();
        assert_eq!(hit.name, "hero");
        close(hit.distance, 4.5);
        let with_hidden = evaluation.pick_all(
            ray,
            PickOptions {
                selectable_only: false,
                include_hidden: true,
                max_distance: f32::INFINITY,
            },
        );
        assert_eq!(with_hidden[0].name, "secret");
        // Spatial index agrees with brute force.
        let index = SpatialIndex::build(&evaluation);
        let bounds = Aabb::from_center_half(Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let indexed: Vec<&str> = index
            .query_aabb(bounds)
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        let brute: Vec<&str> = evaluation
            .nodes
            .iter()
            .filter(|n| n.world_bounds.intersects(bounds))
            .map(|n| n.name.as_str())
            .collect();
        assert_eq!(indexed, brute);
        let ray_hits: Vec<&str> = index
            .ray_candidates(ray, 100.0)
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert!(ray_hits.contains(&"hero") && ray_hits.contains(&"secret"));
        assert_eq!(index.query_radius(Vec3::new(2.0, 0.5, 0.0), 0.1).len(), 2);
    }

    #[test]
    fn camera_view_debug_and_snapshot() {
        let mut camera = node(
            "cam",
            NodeKind::Camera {
                fov_degrees: 45.0,
                near: 0.1,
                far: 50.0,
                exposure: 1.0,
                active: true,
                look_at: Some(Vec3::ZERO),
                shot: "wide".to_string(),
                projection: CameraProjection::Perspective,
                ortho_half_height: 3.0,
            },
        );
        camera.transform.position = Vec3::new(0.0, 0.0, 5.0);
        let evaluation = evaluate_nodes(&[camera], &[], &HashMap::new());
        let cam = evaluation.get("cam").unwrap();
        let view_point = world_to_view(cam, Vec3::ZERO);
        close(view_point.z, -5.0);
        let debug = debug_visualization(&evaluation, 16.0 / 9.0);
        assert_eq!(debug.cameras.len(), 1);
        assert_eq!(debug.bounds.len(), 1);
        let snapshot = scene_snapshot(&evaluation);
        assert_eq!(snapshot.hash.len(), 64);
        assert_eq!(snapshot, scene_snapshot(&evaluation));
    }

    #[test]
    fn curve_and_particle_helpers_are_deterministic() {
        let points = vec![
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ];
        close(curve_length(&points, false), 2.0);
        let mid = curve_sample(&points, false, 0.5);
        close(mid.x, 1.0);
        close(mid.y, 0.0);
        let a = particle_positions(42, 8, 1.0);
        assert_eq!(a, particle_positions(42, 8, 1.0));
        assert_ne!(a, particle_positions(43, 8, 1.0));
    }

    #[test]
    fn stress_deep_and_large_hierarchies() {
        // 64-deep chain.
        let mut nodes: Vec<SceneNode> = Vec::new();
        for i in 0..64 {
            let mut node = node(&format!("deep-{i}"), NodeKind::Group);
            if i > 0 {
                node.parent = Some(format!("deep-{}", i - 1));
            }
            node.transform.position = Vec3::new(0.0, 0.1, 0.0);
            nodes.push(node);
        }
        // 5000-node wide forest under 50 roots.
        for root in 0..50 {
            let root_name = format!("root-{root}");
            nodes.push(node(&root_name, NodeKind::Group));
            for child in 0..99 {
                let mut node = mesh(
                    &format!("n-{root}-{child}"),
                    Some(&root_name),
                    Vec3::new(child as f32 * 0.1, 0.0, root as f32),
                );
                node.order = child;
                nodes.push(node);
            }
        }
        validate_nodes(&nodes, &[]).unwrap();
        let started = std::time::Instant::now();
        let evaluation = evaluate_nodes(&nodes, &[], &HashMap::new());
        let elapsed = started.elapsed();
        println!(
            "stress: {} nodes evaluated in {:?} ({} composes)",
            evaluation.nodes.len(),
            elapsed,
            evaluation.stats.matrix_composes
        );
        assert_eq!(evaluation.nodes.len(), 64 + 50 + 50 * 99);
        assert_eq!(evaluation.stats.max_depth, 63);
        let deepest = evaluation.get("deep-63").unwrap();
        close(deepest.world_position().y, 6.4);
        // Deterministic: re-evaluation is identical.
        let again = evaluate_nodes(&nodes, &[], &HashMap::new());
        assert_eq!(
            scene_snapshot(&evaluation).hash,
            scene_snapshot(&again).hash
        );
        assert!(
            elapsed.as_secs() < 10,
            "stress evaluation too slow: {elapsed:?}"
        );
    }
}
