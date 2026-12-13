//! Wave 15 deterministic simulation: rigid bodies, joints,
//! ragdoll, cloth, hair, soft bodies, particles, destruction,
//! force fields, terrain and triggers (RM-1451..1500).
//!
//! Determinism is the contract, not a hope:
//! * fixed-timestep integration (settings.timestep, substeps),
//! * seeded SplitMix64 randomness only (no wall clock, no
//!   HashMap iteration order in any result path),
//! * contacts/pairs/islands processed in sorted id order,
//! * evaluation is a pure function of (system, frame, fps):
//!   simulating from frame 0 every time, or replaying a cache
//!   whose key hash matches, yields byte-identical state.
//!
//! The solver is position-based (XPBD-style): predict, generate
//! contacts, iterate positional constraints (contacts, joints,
//! cloth/hair distance constraints), then derive velocities.
//! That choice trades exact impulse physics for stability in
//! stacks and cloth at production-bounded iteration counts,
//! which is the right trade for an animation studio.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::{sha256_hex, Color, Vec3};

pub const SIM_SCHEMA_VERSION: u32 = 1;

pub const SIM_INVARIANTS: &[&str] = &[
    "fixed timestep: state at a frame depends only on the system definition, seed and frame",
    "seeded randomness only; no wall clock or hash-map ordering in result paths",
    "contacts, pairs and islands are processed in sorted body-id order",
    "cache replay is byte-identical to fresh simulation when the cache key matches",
    "parallel island solving merges in island order and equals sequential results",
    "hard limits reject oversized simulations with typed errors, never silent clamps",
    "sleeping bodies wake on new contacts, forces, triggers or edits",
    "simulation never mutates the authored project; bake writes explicit keyframes",
];

// ----------------------------------------------------------------
// Small deterministic math helpers (Vec3 has Add/Sub/scale/length).
// ----------------------------------------------------------------

pub fn vadd(a: Vec3, b: Vec3) -> Vec3 {
    a + b
}
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 {
    a - b
}
pub fn vscale(a: Vec3, s: f32) -> Vec3 {
    a.scale(s)
}
pub fn vdot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub fn vlen(a: Vec3) -> f32 {
    a.length()
}
pub fn vnorm(a: Vec3) -> Vec3 {
    let l = a.length();
    if l > 1e-9 {
        a.scale(1.0 / l)
    } else {
        Vec3::ZERO
    }
}
pub fn vmin(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}
pub fn vmax(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}
fn vabs(a: Vec3) -> Vec3 {
    Vec3::new(a.x.abs(), a.y.abs(), a.z.abs())
}
fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// Quaternion [x, y, z, w].
pub type Quat = [f32; 4];
pub const QUAT_IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn quat_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-9 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        QUAT_IDENTITY
    }
}
pub fn quat_conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = Vec3::new(q[0], q[1], q[2]);
    let t = vscale(vcross(u, v), 2.0);
    v + vscale(t, q[3]) + vcross(u, t)
}
pub fn quat_from_euler_deg(e: Vec3) -> Quat {
    // Renderer convention: R = Rz * Ry * Rx.
    let (sx, cx) = (e.x.to_radians() * 0.5).sin_cos();
    let (sy, cy) = (e.y.to_radians() * 0.5).sin_cos();
    let (sz, cz) = (e.z.to_radians() * 0.5).sin_cos();
    let qx = [sx, 0.0, 0.0, cx];
    let qy = [0.0, sy, 0.0, cy];
    let qz = [0.0, 0.0, sz, cz];
    quat_norm(quat_mul(qz, quat_mul(qy, qx)))
}
pub fn quat_to_euler_deg(q: Quat) -> Vec3 {
    // Extract ZYX euler (R = Rz*Ry*Rx) from the rotation matrix.
    let [x, y, z, w] = quat_norm(q);
    let r00 = 1.0 - 2.0 * (y * y + z * z);
    let r10 = 2.0 * (x * y + z * w);
    let r20 = 2.0 * (x * z - y * w);
    let r21 = 2.0 * (y * z + x * w);
    let r22 = 1.0 - 2.0 * (x * x + y * y);
    let ey = (-r20).clamp(-1.0, 1.0).asin();
    let (ex, ez) = if ey.cos().abs() > 1e-6 {
        (r21.atan2(r22), r10.atan2(r00))
    } else {
        let r01 = 2.0 * (x * y - z * w);
        let r11 = 1.0 - 2.0 * (x * x + z * z);
        ((-r01).atan2(r11), 0.0)
    };
    Vec3::new(ex.to_degrees(), ey.to_degrees(), ez.to_degrees())
}
pub fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut b = b;
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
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

/// Deterministic SplitMix64 stream.
#[derive(Debug, Clone)]
pub struct SimRng {
    state: u64,
}
impl SimRng {
    pub fn new(seed: u64) -> Self {
        SimRng { state: seed }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
    pub fn unit_vec(&mut self) -> Vec3 {
        // Deterministic direction via rejection on a cube.
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let l2 = vdot(v, v);
            if l2 > 0.01 && l2 <= 1.0 {
                return vnorm(v);
            }
        }
    }
}

fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

// ----------------------------------------------------------------
// Model
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SimQuality {
    Preview,
    #[default]
    Review,
    Final,
    LowResource,
}

impl SimQuality {
    /// (substeps multiplier, solver iterations, particle cap scale)
    pub fn budget(self) -> (u32, u32, f32) {
        match self {
            SimQuality::Preview => (1, 8, 0.5),
            SimQuality::Review => (2, 16, 1.0),
            SimQuality::Final => (4, 32, 1.0),
            SimQuality::LowResource => (1, 6, 0.25),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            SimQuality::Preview => "preview",
            SimQuality::Review => "review",
            SimQuality::Final => "final",
            SimQuality::LowResource => "low-resource",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimLimits {
    #[serde(default = "default_max_bodies")]
    pub max_bodies: u32,
    #[serde(default = "default_max_particles")]
    pub max_particles: u32,
    #[serde(default = "default_max_pairs")]
    pub max_pairs: u32,
    #[serde(default = "default_max_steps")]
    pub max_steps: u32,
    #[serde(default = "default_max_memory")]
    pub max_memory_bytes: u64,
}
fn default_max_bodies() -> u32 {
    512
}
fn default_max_particles() -> u32 {
    20_000
}
fn default_max_pairs() -> u32 {
    50_000
}
fn default_max_steps() -> u32 {
    200_000
}
fn default_max_memory() -> u64 {
    256 * 1024 * 1024
}
impl Default for SimLimits {
    fn default() -> Self {
        SimLimits {
            max_bodies: default_max_bodies(),
            max_particles: default_max_particles(),
            max_pairs: default_max_pairs(),
            max_steps: default_max_steps(),
            max_memory_bytes: default_max_memory(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimSettings {
    #[serde(default = "default_gravity")]
    pub gravity: Vec3,
    /// Fixed timestep in seconds (RM-1457).
    #[serde(default = "default_timestep")]
    pub timestep: f32,
    #[serde(default = "default_substeps")]
    pub substeps: u32,
    #[serde(default = "default_iterations")]
    pub solver_iterations: u32,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub quality: SimQuality,
    #[serde(default)]
    pub limits: SimLimits,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Debug overlay: draw colliders/contacts/velocities.
    #[serde(default)]
    pub debug_overlay: bool,
    #[serde(default = "default_sleep_speed")]
    pub sleep_speed: f32,
    #[serde(default = "default_sleep_time")]
    pub sleep_time: f32,
}
fn default_gravity() -> Vec3 {
    Vec3::new(0.0, -9.81, 0.0)
}
fn default_timestep() -> f32 {
    1.0 / 60.0
}
fn default_substeps() -> u32 {
    2
}
fn default_iterations() -> u32 {
    16
}
fn default_true() -> bool {
    true
}
fn default_sleep_speed() -> f32 {
    0.08
}
fn default_sleep_time() -> f32 {
    0.5
}
impl Default for SimSettings {
    fn default() -> Self {
        SimSettings {
            gravity: default_gravity(),
            timestep: default_timestep(),
            substeps: default_substeps(),
            solver_iterations: default_iterations(),
            seed: 0,
            quality: SimQuality::default(),
            limits: SimLimits::default(),
            enabled: true,
            debug_overlay: false,
            sleep_speed: default_sleep_speed(),
            sleep_time: default_sleep_time(),
        }
    }
}
impl SimSettings {
    pub fn effective_substeps(&self) -> u32 {
        // Quality presets (RM-1489/1490): Final doubles the
        // authored substeps; Preview/LowResource keep them.
        let mult = match self.quality {
            SimQuality::Final => 2,
            _ => 1,
        };
        self.substeps.max(1) * mult
    }
    pub fn effective_iterations(&self) -> u32 {
        match self.quality {
            SimQuality::Preview | SimQuality::LowResource => (self.solver_iterations / 2).max(4),
            SimQuality::Final => self.solver_iterations * 2,
            SimQuality::Review => self.solver_iterations.max(1),
        }
    }
    pub fn effective_particle_cap(&self) -> u32 {
        ((self.limits.max_particles as f32) * self.quality.budget().2) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BodyKind {
    #[default]
    Dynamic,
    Kinematic,
    Static,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Collider {
    Sphere {
        radius: f32,
    },
    Box {
        half_extents: Vec3,
    },
    Capsule {
        radius: f32,
        half_height: f32,
    },
    /// Infinite plane: normal . x = offset.
    Plane {
        normal: Vec3,
        offset: f32,
    },
    /// Convex point cloud, approximated by its oriented bounds
    /// box; see `approximation_report`.
    Convex {
        points: Vec<Vec3>,
    },
    /// Triangle soup points, approximated like Convex with a
    /// coarser report (exact mesh-mesh is unsupported).
    Mesh {
        points: Vec<Vec3>,
    },
}

impl Default for Collider {
    fn default() -> Self {
        Collider::Sphere { radius: 0.5 }
    }
}

impl Collider {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Collider::Sphere { .. } => "sphere",
            Collider::Box { .. } => "box",
            Collider::Capsule { .. } => "capsule",
            Collider::Plane { .. } => "plane",
            Collider::Convex { .. } => "convex",
            Collider::Mesh { .. } => "mesh",
        }
    }
    /// Local half extents of the bounding box.
    pub fn half_extents(&self) -> Vec3 {
        match self {
            Collider::Sphere { radius } => Vec3::new(*radius, *radius, *radius),
            Collider::Box { half_extents } => *half_extents,
            Collider::Capsule {
                radius,
                half_height,
            } => Vec3::new(*radius, half_height + radius, *radius),
            Collider::Plane { .. } => Vec3::new(1e6, 1e6, 1e6),
            Collider::Convex { points } | Collider::Mesh { points } => {
                let (lo, hi) = points_bounds(points);
                vscale(vsub(hi, lo), 0.5)
            }
        }
    }
    pub fn center_offset(&self) -> Vec3 {
        match self {
            Collider::Convex { points } | Collider::Mesh { points } => {
                let (lo, hi) = points_bounds(points);
                vscale(vadd(lo, hi), 0.5)
            }
            _ => Vec3::ZERO,
        }
    }
    pub fn bounding_radius(&self) -> f32 {
        self.half_extents().length()
    }
    /// Approximation quality report (RM-1453): exact for
    /// primitives, bounds-box ratio for convex/mesh.
    pub fn approximation_report(&self) -> ColliderReport {
        match self {
            Collider::Convex { points } | Collider::Mesh { points } => {
                let he = self.half_extents();
                let box_volume = 8.0 * he.x * he.y * he.z;
                // Crude hull volume estimate: bounding ellipsoid.
                let hull_volume = 4.18879 * he.x * he.y * he.z;
                ColliderReport {
                    kind: self.kind_name().to_string(),
                    exact: false,
                    points: points.len() as u32,
                    bounds_volume: box_volume,
                    estimated_hull_volume: hull_volume,
                    overestimate_ratio: if hull_volume > 0.0 {
                        box_volume / hull_volume
                    } else {
                        1.0
                    },
                    note: "approximated by oriented bounds box".to_string(),
                }
            }
            other => ColliderReport {
                kind: other.kind_name().to_string(),
                exact: true,
                points: 0,
                bounds_volume: {
                    let he = other.half_extents();
                    8.0 * he.x * he.y * he.z
                },
                estimated_hull_volume: 0.0,
                overestimate_ratio: 1.0,
                note: "exact analytic collider".to_string(),
            },
        }
    }
    /// Diagonal inertia for a solid of the given mass.
    pub fn inertia(&self, mass: f32) -> Vec3 {
        match self {
            Collider::Sphere { radius } => {
                let i = 0.4 * mass * radius * radius;
                Vec3::new(i, i, i)
            }
            Collider::Box { half_extents: h } => Vec3::new(
                mass * (h.y * h.y + h.z * h.z) / 3.0,
                mass * (h.x * h.x + h.z * h.z) / 3.0,
                mass * (h.x * h.x + h.y * h.y) / 3.0,
            ),
            Collider::Capsule {
                radius,
                half_height,
            } => {
                let iy = 0.5 * mass * radius * radius;
                let ix = mass * (radius * radius / 4.0 + half_height * half_height / 3.0);
                Vec3::new(ix, iy, ix)
            }
            _ => {
                let h = self.half_extents();
                Vec3::new(
                    mass * (h.y * h.y + h.z * h.z) / 3.0,
                    mass * (h.x * h.x + h.z * h.z) / 3.0,
                    mass * (h.x * h.x + h.y * h.y) / 3.0,
                )
            }
        }
    }
}

fn points_bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    let mut lo = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let mut hi = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
    for p in points {
        lo = vmin(lo, *p);
        hi = vmax(hi, *p);
    }
    if points.is_empty() {
        (Vec3::ZERO, Vec3::ZERO)
    } else {
        (lo, hi)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColliderReport {
    pub kind: String,
    pub exact: bool,
    pub points: u32,
    pub bounds_volume: f32,
    pub estimated_hull_volume: f32,
    pub overestimate_ratio: f32,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigidBody {
    pub id: String,
    #[serde(default)]
    pub kind: BodyKind,
    /// Scene object id whose transform this body drives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default)]
    pub position: Vec3,
    #[serde(default)]
    pub rotation_euler_deg: Vec3,
    #[serde(default)]
    pub velocity: Vec3,
    #[serde(default)]
    pub angular_velocity: Vec3,
    #[serde(default = "one_f32")]
    pub mass: f32,
    #[serde(default = "default_friction")]
    pub friction: f32,
    #[serde(default)]
    pub restitution: f32,
    #[serde(default)]
    pub linear_damping: f32,
    #[serde(default)]
    pub angular_damping: f32,
    #[serde(default = "one_f32")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub collider: Collider,
    /// Collision layer bitmask (RM-1473).
    #[serde(default = "default_layer")]
    pub layer: u32,
    #[serde(default = "default_mask")]
    pub mask: u32,
    #[serde(default)]
    pub ccd: bool,
    #[serde(default = "default_true")]
    pub allow_sleep: bool,
    /// Kinematic bodies follow this authored velocity; dynamic
    /// bodies ignore it after frame 0.
    #[serde(default)]
    pub start_frame: u64,
    /// Initial impulse applied once at start_frame.
    #[serde(default)]
    pub impulse: Vec3,
    #[serde(default)]
    pub angular_impulse: Vec3,
}
fn one_f32() -> f32 {
    1.0
}
fn default_friction() -> f32 {
    0.5
}
fn default_layer() -> u32 {
    1
}
fn default_mask() -> u32 {
    u32::MAX
}
impl Default for RigidBody {
    fn default() -> Self {
        RigidBody {
            id: String::new(),
            kind: BodyKind::Dynamic,
            target: None,
            position: Vec3::ZERO,
            rotation_euler_deg: Vec3::ZERO,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            mass: 1.0,
            friction: default_friction(),
            restitution: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            collider: Collider::default(),
            layer: 1,
            mask: u32::MAX,
            ccd: false,
            allow_sleep: true,
            start_frame: 0,
            impulse: Vec3::ZERO,
            angular_impulse: Vec3::ZERO,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JointKind {
    Fixed,
    Hinge,
    Ball,
    Spring,
    Distance,
    Angular,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Joint {
    pub id: String,
    pub kind: JointKind,
    pub body_a: String,
    pub body_b: String,
    /// Anchor in body A local space.
    #[serde(default)]
    pub anchor_a: Vec3,
    #[serde(default)]
    pub anchor_b: Vec3,
    /// Hinge/angular axis in body A local space.
    #[serde(default = "default_axis")]
    pub axis: Vec3,
    #[serde(default)]
    pub min_angle_deg: f32,
    #[serde(default)]
    pub max_angle_deg: f32,
    /// Distance/spring rest length; 0 = initial distance.
    #[serde(default)]
    pub rest_length: f32,
    #[serde(default = "default_stiffness")]
    pub stiffness: f32,
    #[serde(default)]
    pub damping: f32,
    /// Breakable joint (RM-1461): breaks when constraint
    /// correction force estimate exceeds this; 0 = unbreakable.
    #[serde(default)]
    pub break_force: f32,
}
fn default_axis() -> Vec3 {
    Vec3::new(0.0, 0.0, 1.0)
}
fn default_stiffness() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForceFieldKind {
    Wind,
    Turbulence,
    Attractor,
    Vortex,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForceField {
    pub id: String,
    pub kind: ForceFieldKind,
    #[serde(default)]
    pub center: Vec3,
    #[serde(default = "default_axis")]
    pub direction: Vec3,
    #[serde(default = "one_f32")]
    pub strength: f32,
    /// 0 = global.
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub seed: u64,
    /// Affects particles/cloth/hair too when true.
    #[serde(default = "default_true")]
    pub affects_soft: bool,
}

impl ForceField {
    pub fn force_at(&self, pos: Vec3, time: f32) -> Vec3 {
        let to_center = vsub(self.center, pos);
        let dist = vlen(to_center);
        let falloff = if self.radius > 0.0 {
            clampf(1.0 - dist / self.radius, 0.0, 1.0)
        } else {
            1.0
        };
        if falloff <= 0.0 {
            return Vec3::ZERO;
        }
        match self.kind {
            ForceFieldKind::Wind => vscale(vnorm(self.direction), self.strength * falloff),
            ForceFieldKind::Attractor => vscale(vnorm(to_center), self.strength * falloff),
            ForceFieldKind::Vortex => {
                let tangent = vnorm(vcross(vnorm(self.direction), vnorm(vsub(pos, self.center))));
                vscale(tangent, self.strength * falloff)
            }
            ForceFieldKind::Turbulence => {
                // Deterministic value noise from position+time+seed.
                let s = self.seed as f32 * 0.001;
                let n = Vec3::new(
                    (pos.x * 1.7 + time * 2.1 + s).sin(),
                    (pos.y * 1.3 + time * 1.7 + s * 2.0).sin(),
                    (pos.z * 1.9 + time * 2.3 + s * 3.0).cos(),
                );
                vscale(n, self.strength * falloff)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TriggerVolume {
    pub id: String,
    #[serde(default)]
    pub center: Vec3,
    #[serde(default = "default_trigger_extents")]
    pub half_extents: Vec3,
    #[serde(default)]
    pub event: String,
}
fn default_trigger_extents() -> Vec3 {
    Vec3::new(0.5, 0.5, 0.5)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cloth {
    pub id: String,
    #[serde(default = "default_cloth_cols")]
    pub cols: u32,
    #[serde(default = "default_cloth_rows")]
    pub rows: u32,
    #[serde(default = "default_spacing")]
    pub spacing: f32,
    #[serde(default)]
    pub origin: Vec3,
    /// Grid axes: u = right, v = down the cloth.
    #[serde(default = "default_u_axis")]
    pub u_axis: Vec3,
    #[serde(default = "default_v_axis")]
    pub v_axis: Vec3,
    /// Pinned (col,row) vertices.
    #[serde(default)]
    pub pins: Vec<[u32; 2]>,
    #[serde(default = "default_cloth_iterations")]
    pub iterations: u32,
    #[serde(default = "default_cloth_damping")]
    pub damping: f32,
    #[serde(default = "one_f32")]
    pub wind_scale: f32,
    #[serde(default)]
    pub self_collision: bool,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub start_frame: u64,
}
fn default_cloth_cols() -> u32 {
    10
}
fn default_cloth_rows() -> u32 {
    8
}
fn default_spacing() -> f32 {
    0.12
}
fn default_u_axis() -> Vec3 {
    Vec3::new(1.0, 0.0, 0.0)
}
fn default_v_axis() -> Vec3 {
    Vec3::new(0.0, -1.0, 0.0)
}
fn default_cloth_iterations() -> u32 {
    12
}
fn default_cloth_damping() -> f32 {
    0.02
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HairSystem {
    pub id: String,
    /// Strand roots (guide curve anchors).
    #[serde(default)]
    pub roots: Vec<Vec3>,
    #[serde(default = "default_hair_segments")]
    pub segments: u32,
    #[serde(default = "default_hair_length")]
    pub segment_length: f32,
    #[serde(default = "default_hair_dir")]
    pub direction: Vec3,
    #[serde(default = "default_cloth_damping")]
    pub damping: f32,
    #[serde(default = "one_f32")]
    pub stiffness: f32,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub start_frame: u64,
}
fn default_hair_segments() -> u32 {
    6
}
fn default_hair_length() -> f32 {
    0.09
}
fn default_hair_dir() -> Vec3 {
    Vec3::new(0.0, -1.0, 0.0)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftBody {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default)]
    pub position: Vec3,
    #[serde(default)]
    pub velocity: Vec3,
    #[serde(default = "default_soft_radius")]
    pub radius: f32,
    #[serde(default = "default_soft_stiffness")]
    pub stiffness: f32,
    #[serde(default = "default_soft_damping")]
    pub damping: f32,
    /// Squash-and-stretch amount from velocity (RM-1466).
    #[serde(default = "one_f32")]
    pub squash: f32,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub start_frame: u64,
}
fn default_soft_radius() -> f32 {
    0.35
}
fn default_soft_stiffness() -> f32 {
    0.6
}
fn default_soft_damping() -> f32 {
    0.08
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParticleEmitter {
    pub id: String,
    #[serde(default)]
    pub position: Vec3,
    #[serde(default = "default_emit_dir")]
    pub direction: Vec3,
    /// Cone spread in degrees.
    #[serde(default = "default_spread")]
    pub spread_deg: f32,
    #[serde(default = "default_rate")]
    pub rate: f32,
    #[serde(default)]
    pub burst: u32,
    #[serde(default = "default_lifetime")]
    pub lifetime: f32,
    #[serde(default = "default_particle_speed")]
    pub speed: f32,
    #[serde(default = "default_particle_size")]
    pub size: f32,
    #[serde(default = "default_end_size")]
    pub end_size: f32,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub end_color: Color,
    #[serde(default = "one_f32")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub drag: f32,
    #[serde(default = "default_bounce")]
    pub bounce: f32,
    #[serde(default = "default_true")]
    pub collide: bool,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub start_frame: u64,
    /// 0 = emit forever.
    #[serde(default)]
    pub duration_frames: u64,
    #[serde(default)]
    pub emissive: f32,
}
fn default_emit_dir() -> Vec3 {
    Vec3::new(0.0, 1.0, 0.0)
}
fn default_spread() -> f32 {
    25.0
}
fn default_rate() -> f32 {
    60.0
}
fn default_lifetime() -> f32 {
    1.6
}
fn default_particle_speed() -> f32 {
    2.2
}
fn default_particle_size() -> f32 {
    0.045
}
fn default_end_size() -> f32 {
    0.01
}
fn default_bounce() -> f32 {
    0.45
}

impl Default for Cloth {
    fn default() -> Self {
        Cloth {
            id: String::new(),
            cols: default_cloth_cols(),
            rows: default_cloth_rows(),
            spacing: default_spacing(),
            origin: Vec3::ZERO,
            u_axis: default_u_axis(),
            v_axis: default_v_axis(),
            pins: Vec::new(),
            iterations: default_cloth_iterations(),
            damping: default_cloth_damping(),
            wind_scale: 1.0,
            self_collision: false,
            color: Color::default(),
            start_frame: 0,
        }
    }
}
impl Default for HairSystem {
    fn default() -> Self {
        HairSystem {
            id: String::new(),
            roots: Vec::new(),
            segments: default_hair_segments(),
            segment_length: default_hair_length(),
            direction: default_hair_dir(),
            damping: default_cloth_damping(),
            stiffness: 1.0,
            color: Color::default(),
            start_frame: 0,
        }
    }
}
impl Default for SoftBody {
    fn default() -> Self {
        SoftBody {
            id: String::new(),
            target: None,
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            radius: default_soft_radius(),
            stiffness: default_soft_stiffness(),
            damping: default_soft_damping(),
            squash: 1.0,
            color: Color::default(),
            start_frame: 0,
        }
    }
}
impl Default for ParticleEmitter {
    fn default() -> Self {
        ParticleEmitter {
            id: String::new(),
            position: Vec3::ZERO,
            direction: default_emit_dir(),
            spread_deg: default_spread(),
            rate: default_rate(),
            burst: 0,
            lifetime: default_lifetime(),
            speed: default_particle_speed(),
            size: default_particle_size(),
            end_size: default_end_size(),
            color: Color::default(),
            end_color: Color::default(),
            gravity_scale: 1.0,
            drag: 0.0,
            bounce: default_bounce(),
            collide: true,
            seed: 0,
            start_frame: 0,
            duration_frames: 0,
            emissive: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DestructionGroup {
    pub id: String,
    /// Body ids that start fixed/sleeping and fracture apart.
    #[serde(default)]
    pub chunks: Vec<String>,
    #[serde(default)]
    pub trigger_frame: u64,
    #[serde(default)]
    pub center: Vec3,
    #[serde(default = "default_fracture_impulse")]
    pub impulse: f32,
    #[serde(default)]
    pub seed: u64,
}
fn default_fracture_impulse() -> f32 {
    2.5
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Terrain {
    pub id: String,
    #[serde(default)]
    pub origin: Vec3,
    #[serde(default = "default_terrain_cell")]
    pub cell_size: f32,
    #[serde(default)]
    pub cols: u32,
    #[serde(default)]
    pub rows: u32,
    /// Row-major heights, cols*rows entries.
    #[serde(default)]
    pub heights: Vec<f32>,
}
fn default_terrain_cell() -> f32 {
    0.5
}
impl Terrain {
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        if self.cols == 0 || self.rows == 0 || self.heights.is_empty() {
            return self.origin.y;
        }
        let fx = ((x - self.origin.x) / self.cell_size).clamp(0.0, (self.cols - 1) as f32);
        let fz = ((z - self.origin.z) / self.cell_size).clamp(0.0, (self.rows - 1) as f32);
        let x0 = fx.floor() as u32;
        let z0 = fz.floor() as u32;
        let x1 = (x0 + 1).min(self.cols - 1);
        let z1 = (z0 + 1).min(self.rows - 1);
        let tx = fx - x0 as f32;
        let tz = fz - z0 as f32;
        let h = |cx: u32, cz: u32| -> f32 {
            self.heights
                .get((cz * self.cols + cx) as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let top = h(x0, z0) * (1.0 - tx) + h(x1, z0) * tx;
        let bottom = h(x0, z1) * (1.0 - tx) + h(x1, z1) * tx;
        self.origin.y + top * (1.0 - tz) + bottom * tz
    }
    pub fn normal_at(&self, x: f32, z: f32) -> Vec3 {
        let e = self.cell_size.max(0.01);
        let hx = self.height_at(x + e, z) - self.height_at(x - e, z);
        let hz = self.height_at(x, z + e) - self.height_at(x, z - e);
        vnorm(Vec3::new(-hx / (2.0 * e), 1.0, -hz / (2.0 * e)))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagdollBone {
    pub body: String,
    pub bone: String,
    /// Animated (recovery target) position/rotation.
    #[serde(default)]
    pub animated_position: Vec3,
    #[serde(default)]
    pub animated_rotation_euler_deg: Vec3,
    #[serde(default = "default_bone_size")]
    pub size: Vec3,
    #[serde(default)]
    pub color: Color,
}
fn default_bone_size() -> Vec3 {
    Vec3::new(0.12, 0.3, 0.12)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ragdoll {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(default)]
    pub bones: Vec<RagdollBone>,
    #[serde(default)]
    pub start_frame: u64,
    #[serde(default)]
    pub recover_frame: u64,
    #[serde(default = "default_recover_duration")]
    pub recover_duration_frames: u64,
}
fn default_recover_duration() -> u64 {
    30
}
impl Ragdoll {
    /// 0 = fully animated, 1 = fully simulated.
    pub fn weight_at(&self, frame: u64) -> f32 {
        if frame < self.start_frame {
            0.0
        } else if frame < self.recover_frame {
            1.0
        } else if self.recover_duration_frames == 0 {
            0.0
        } else {
            let t = (frame - self.recover_frame) as f32 / self.recover_duration_frames as f32;
            (1.0 - t).clamp(0.0, 1.0)
        }
    }
}

/// Cache ownership record (RM-1451/1476): key hash of the
/// system definition that produced a cache file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimCacheRef {
    pub key: String,
    pub frames: u64,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationSystem {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub settings: SimSettings,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bodies: Vec<RigidBody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<Joint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub force_fields: Vec<ForceField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triggers: Vec<TriggerVolume>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cloths: Vec<Cloth>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hairs: Vec<HairSystem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soft_bodies: Vec<SoftBody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emitters: Vec<ParticleEmitter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub destruction: Vec<DestructionGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terrains: Vec<Terrain>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ragdolls: Vec<Ragdoll>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache: Option<SimCacheRef>,
}
fn default_schema() -> u32 {
    SIM_SCHEMA_VERSION
}
impl Default for SimulationSystem {
    fn default() -> Self {
        SimulationSystem {
            schema_version: SIM_SCHEMA_VERSION,
            settings: SimSettings::default(),
            bodies: Vec::new(),
            joints: Vec::new(),
            force_fields: Vec::new(),
            triggers: Vec::new(),
            cloths: Vec::new(),
            hairs: Vec::new(),
            soft_bodies: Vec::new(),
            emitters: Vec::new(),
            destruction: Vec::new(),
            terrains: Vec::new(),
            ragdolls: Vec::new(),
            cache: None,
        }
    }
}
impl SimulationSystem {
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
            && self.joints.is_empty()
            && self.force_fields.is_empty()
            && self.triggers.is_empty()
            && self.cloths.is_empty()
            && self.hairs.is_empty()
            && self.soft_bodies.is_empty()
            && self.emitters.is_empty()
            && self.destruction.is_empty()
            && self.terrains.is_empty()
            && self.ragdolls.is_empty()
    }
    /// Cache key: hash of the canonical definition (settings,
    /// bodies, joints, forces, seeds — everything that can
    /// change a result). Editing any of it invalidates caches.
    pub fn cache_key(&self) -> String {
        let mut copy = self.clone();
        copy.cache = None;
        let text = serde_json::to_string(&copy).unwrap_or_default();
        sha256_hex(text.as_bytes())
    }
    pub fn body(&self, id: &str) -> Option<&RigidBody> {
        self.bodies.iter().find(|b| b.id == id)
    }
    pub fn estimated_particles(&self) -> u32 {
        self.emitters
            .iter()
            .map(|e| (e.rate * e.lifetime).ceil() as u32 + e.burst)
            .sum()
    }
    pub fn estimated_memory_bytes(&self) -> u64 {
        let bodies = self.bodies.len() as u64 * 512;
        let particles = self.estimated_particles() as u64 * 96;
        let cloth: u64 = self
            .cloths
            .iter()
            .map(|c| (c.cols * c.rows) as u64 * 128)
            .sum();
        let hair: u64 = self
            .hairs
            .iter()
            .map(|h| (h.roots.len() as u64) * (h.segments as u64 + 1) * 96)
            .sum();
        bodies + particles + cloth + hair + 65_536
    }
}

// ----------------------------------------------------------------
// Evaluation output
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BodyState {
    pub id: String,
    pub target: Option<String>,
    pub position: Vec3,
    pub rotation_euler_deg: Vec3,
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub sleeping: bool,
    pub island: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimPrimitiveKind {
    Cube,
    Sphere,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimPrimitive {
    pub name: String,
    pub kind: SimPrimitiveKind,
    pub position: Vec3,
    pub rotation_euler_deg: Vec3,
    pub scale: Vec3,
    pub color: Color,
    pub emissive: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimEvent {
    pub frame: u64,
    pub kind: String,
    pub id: String,
    pub body: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SimMetrics {
    pub bodies: u32,
    pub dynamic_bodies: u32,
    pub sleeping_bodies: u32,
    pub pairs: u32,
    pub contacts: u32,
    pub islands: u32,
    pub joints: u32,
    pub broken_joints: u32,
    pub particles: u32,
    pub cloth_vertices: u32,
    pub hair_points: u32,
    pub steps: u64,
    pub estimated_memory_bytes: u64,
    pub max_penetration: f32,
    pub kinetic_energy: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimEvaluation {
    pub frame: u64,
    pub time: f32,
    pub bodies: Vec<BodyState>,
    /// Dynamic render primitives: particles, cloth, hair,
    /// soft bodies, ragdoll bones, debug overlay.
    pub primitives: Vec<SimPrimitive>,
    pub events: Vec<SimEvent>,
    pub metrics: SimMetrics,
    /// Hash of the full deterministic state at this frame.
    pub hash: String,
    pub cache_key: String,
}

impl SimEvaluation {
    pub fn body_state(&self, id: &str) -> Option<&BodyState> {
        self.bodies.iter().find(|b| b.id == id)
    }
    pub fn target_transform(&self, target: &str) -> Option<(Vec3, Vec3)> {
        self.bodies
            .iter()
            .find(|b| b.target.as_deref() == Some(target))
            .map(|b| (b.position, b.rotation_euler_deg))
    }
}

/// One cached frame of body/particle state for replay/seek.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimCacheFrame {
    pub frame: u64,
    pub bodies: Vec<BodyState>,
    pub primitives: Vec<SimPrimitive>,
    pub events: Vec<SimEvent>,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimCache {
    pub schema_version: u32,
    pub key: String,
    pub fps: u32,
    pub frames: Vec<SimCacheFrame>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BakedTrack {
    pub body: String,
    pub target: Option<String>,
    /// (frame, position, rotation_euler_deg)
    pub keys: Vec<(u64, Vec3, Vec3)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SimError {
    Limit(String),
    Validation(String),
    CacheMismatch { expected: String, found: String },
}
impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SimError::Limit(m) => write!(f, "simulation limit exceeded: {m}"),
            SimError::Validation(m) => write!(f, "invalid simulation: {m}"),
            SimError::CacheMismatch { expected, found } => {
                write!(f, "simulation cache key mismatch: expected {expected}, found {found}; re-bake the cache")
            }
        }
    }
}
impl std::error::Error for SimError {}
pub type SimResult<T> = Result<T, SimError>;

// ----------------------------------------------------------------
// Validation, preflight, invariants (RM-1491/1492/1498/1500)
// ----------------------------------------------------------------

impl SimulationSystem {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version > SIM_SCHEMA_VERSION {
            problems.push(format!(
                "simulation schema {} is newer than supported {}",
                self.schema_version, SIM_SCHEMA_VERSION
            ));
        }
        let s = &self.settings;
        if !s.timestep.is_finite() || s.timestep <= 0.0 || s.timestep > 0.1 {
            problems.push(format!(
                "simulation timestep {} out of range (0, 0.1]",
                s.timestep
            ));
        }
        if !s.gravity.is_finite() {
            problems.push("simulation gravity is not finite".into());
        }
        let mut ids = BTreeSet::new();
        for body in &self.bodies {
            if body.id.is_empty() || !ids.insert(format!("body:{}", body.id)) {
                problems.push(format!("duplicate or empty body id '{}'", body.id));
            }
            if body.kind == BodyKind::Dynamic && (!body.mass.is_finite() || body.mass <= 0.0) {
                problems.push(format!("dynamic body '{}' mass must be > 0", body.id));
            }
            if !body.position.is_finite() || !body.velocity.is_finite() {
                problems.push(format!(
                    "body '{}' has non-finite transform/velocity",
                    body.id
                ));
            }
            match &body.collider {
                Collider::Sphere { radius } if *radius <= 0.0 => {
                    problems.push(format!("body '{}' sphere radius must be > 0", body.id))
                }
                Collider::Box { half_extents }
                    if half_extents.x <= 0.0 || half_extents.y <= 0.0 || half_extents.z <= 0.0 =>
                {
                    problems.push(format!("body '{}' box half extents must be > 0", body.id))
                }
                Collider::Capsule {
                    radius,
                    half_height,
                } if *radius <= 0.0 || *half_height < 0.0 => {
                    problems.push(format!("body '{}' capsule dimensions invalid", body.id))
                }
                Collider::Plane { normal, .. } if vlen(*normal) < 1e-6 => {
                    problems.push(format!("body '{}' plane normal is zero", body.id))
                }
                Collider::Convex { points } | Collider::Mesh { points } if points.len() < 4 => {
                    problems.push(format!(
                        "body '{}' convex/mesh collider needs >= 4 points",
                        body.id
                    ))
                }
                _ => {}
            }
            if body.kind != BodyKind::Static && matches!(body.collider, Collider::Plane { .. }) {
                problems.push(format!(
                    "body '{}': plane colliders must be static (unsupported combination)",
                    body.id
                ));
            }
        }
        for joint in &self.joints {
            for end in [&joint.body_a, &joint.body_b] {
                if self.body(end).is_none() {
                    problems.push(format!(
                        "joint '{}' references unknown body '{end}'",
                        joint.id
                    ));
                }
            }
            if joint.body_a == joint.body_b {
                problems.push(format!("joint '{}' connects a body to itself", joint.id));
            }
        }
        for cloth in &self.cloths {
            if cloth.cols < 2 || cloth.rows < 2 || cloth.spacing <= 0.0 {
                problems.push(format!("cloth '{}' grid/spacing invalid", cloth.id));
            }
            for pin in &cloth.pins {
                if pin[0] >= cloth.cols || pin[1] >= cloth.rows {
                    problems.push(format!("cloth '{}' pin {pin:?} out of grid", cloth.id));
                }
            }
        }
        for emitter in &self.emitters {
            if emitter.lifetime <= 0.0 || emitter.rate < 0.0 {
                problems.push(format!("emitter '{}' lifetime/rate invalid", emitter.id));
            }
        }
        for terrain in &self.terrains {
            if terrain.heights.len() != (terrain.cols * terrain.rows) as usize {
                problems.push(format!(
                    "terrain '{}' heights {} != cols*rows {}",
                    terrain.id,
                    terrain.heights.len(),
                    terrain.cols * terrain.rows
                ));
            }
        }
        for ragdoll in &self.ragdolls {
            for bone in &ragdoll.bones {
                if self.body(&bone.body).is_none() {
                    problems.push(format!(
                        "ragdoll '{}' bone references unknown body '{}'",
                        ragdoll.id, bone.body
                    ));
                }
            }
            if ragdoll.recover_frame < ragdoll.start_frame {
                problems.push(format!(
                    "ragdoll '{}' recovers before it starts",
                    ragdoll.id
                ));
            }
        }
        for group in &self.destruction {
            for chunk in &group.chunks {
                if self.body(chunk).is_none() {
                    problems.push(format!(
                        "destruction '{}' references unknown chunk body '{chunk}'",
                        group.id
                    ));
                }
            }
        }
        problems
    }

    /// Hard-limit preflight (RM-1491/1498): typed errors, no
    /// silent clamping. `profile` is the governance profile name.
    pub fn preflight(&self, frames: u64, fps: u32, profile: &str) -> SimResult<SimMetrics> {
        let problems = self.validate();
        if let Some(first) = problems.first() {
            return Err(SimError::Validation(first.clone()));
        }
        let limits = &self.settings.limits;
        if self.bodies.len() as u32 > limits.max_bodies {
            return Err(SimError::Limit(format!(
                "{} bodies > max_bodies {}",
                self.bodies.len(),
                limits.max_bodies
            )));
        }
        let particles = self.estimated_particles();
        let cap = self.settings.effective_particle_cap();
        if particles > cap {
            return Err(SimError::Limit(format!(
                "estimated {particles} live particles > cap {cap} (quality {})",
                self.settings.quality.as_str()
            )));
        }
        let steps = self.steps_for_frame(frames, fps);
        if steps > limits.max_steps as u64 {
            return Err(SimError::Limit(format!(
                "{steps} steps > max_steps {}",
                limits.max_steps
            )));
        }
        let memory = self.estimated_memory_bytes();
        if memory > limits.max_memory_bytes {
            return Err(SimError::Limit(format!(
                "estimated {memory} bytes > max_memory_bytes {}",
                limits.max_memory_bytes
            )));
        }
        if profile == "low-resource" {
            if self.bodies.len() > 128 {
                return Err(SimError::Limit(format!(
                    "low-resource profile: {} bodies > 128",
                    self.bodies.len()
                )));
            }
            if particles > 4_000 {
                return Err(SimError::Limit(format!(
                    "low-resource profile: {particles} particles > 4000"
                )));
            }
        }
        Ok(SimMetrics {
            bodies: self.bodies.len() as u32,
            dynamic_bodies: self
                .bodies
                .iter()
                .filter(|b| b.kind == BodyKind::Dynamic)
                .count() as u32,
            particles,
            cloth_vertices: self.cloths.iter().map(|c| c.cols * c.rows).sum(),
            hair_points: self
                .hairs
                .iter()
                .map(|h| h.roots.len() as u32 * (h.segments + 1))
                .sum(),
            joints: self.joints.len() as u32,
            steps,
            estimated_memory_bytes: memory,
            ..SimMetrics::default()
        })
    }

    pub fn steps_for_frame(&self, frame: u64, fps: u32) -> u64 {
        if fps == 0 || self.settings.timestep <= 0.0 {
            return 0;
        }
        let time = frame as f32 / fps as f32;
        ((time / self.settings.timestep).ceil() as u64)
            .saturating_mul(self.settings.effective_substeps() as u64)
    }

    /// Native/web backend compatibility report (RM-1493). The
    /// same rm-core code compiles to wasm32 (rm-web); the report
    /// is honest about what is proven where.
    pub fn compatibility_report(&self) -> serde_json::Value {
        serde_json::json!({
            "native": {"backend": "rm-core sim (CPU, fixed timestep)", "deterministic": true},
            "web": {
                "backend": "same rm-core code compiled to wasm32 via rm-web",
                "compile_proven_in_ci": true,
                "browser_runtime_proven": false,
                "note": "f32 arithmetic is IEEE-deterministic per operation; cross-machine bit-identity is asserted for cache replay on the same build, and hash fixtures pin the native result",
            },
            "features": {
                "rigid_bodies": true, "joints": true, "ragdoll": true,
                "cloth": true, "hair": true, "particles": true,
                "destruction": true, "terrain": true, "triggers": true,
                "exact_mesh_mesh": false,
            },
            "colliders": self.bodies.iter().map(|b| serde_json::json!({
                "body": b.id,
                "report": b.collider.approximation_report(),
            })).collect::<Vec<_>>(),
        })
    }

    /// Settings/cache migration (RM-1499): older schema versions
    /// gain defaults; newer are rejected by validation.
    pub fn migrate(mut self) -> SimResult<Self> {
        if self.schema_version > SIM_SCHEMA_VERSION {
            return Err(SimError::Validation(format!(
                "simulation schema {} newer than supported {}",
                self.schema_version, SIM_SCHEMA_VERSION
            )));
        }
        self.schema_version = SIM_SCHEMA_VERSION;
        // A cache from an older schema can never match the key.
        self.cache = None;
        Ok(self)
    }

    /// Explain active forces on a body at a position (RM-1484).
    pub fn explain_forces(&self, body_id: &str, frame: u64, fps: u32) -> serde_json::Value {
        let time = if fps == 0 {
            0.0
        } else {
            frame as f32 / fps as f32
        };
        let body = self.body(body_id);
        let pos = body.map(|b| b.position).unwrap_or(Vec3::ZERO);
        let gravity = vscale(
            self.settings.gravity,
            body.map(|b| b.gravity_scale).unwrap_or(1.0),
        );
        serde_json::json!({
            "body": body_id,
            "frame": frame,
            "gravity": [gravity.x, gravity.y, gravity.z],
            "fields": self.force_fields.iter().map(|f| {
                let force = f.force_at(pos, time);
                serde_json::json!({
                    "id": f.id, "kind": format!("{:?}", f.kind),
                    "force": [force.x, force.y, force.z],
                })
            }).collect::<Vec<_>>(),
            "joints": self.joints.iter()
                .filter(|j| j.body_a == body_id || j.body_b == body_id)
                .map(|j| j.id.clone()).collect::<Vec<_>>(),
        })
    }

    /// Terrain/ground query for foot contact (RM-1471).
    pub fn ground_query(&self, x: f32, z: f32) -> serde_json::Value {
        let mut best: Option<(String, f32, Vec3)> = None;
        for terrain in &self.terrains {
            let h = terrain.height_at(x, z);
            if best.as_ref().map(|(_, bh, _)| h > *bh).unwrap_or(true) {
                best = Some((terrain.id.clone(), h, terrain.normal_at(x, z)));
            }
        }
        for body in &self.bodies {
            if let Collider::Plane { normal, offset } = body.collider {
                let n = vnorm(normal);
                if n.y.abs() > 1e-6 {
                    let h = (offset - n.x * x - n.z * z) / n.y;
                    if best.as_ref().map(|(_, bh, _)| h > *bh).unwrap_or(true) {
                        best = Some((body.id.clone(), h, n));
                    }
                }
            }
        }
        match best {
            Some((id, height, normal)) => serde_json::json!({
                "source": id, "height": height,
                "normal": [normal.x, normal.y, normal.z],
            }),
            None => serde_json::json!({"source": null, "height": 0.0, "normal": [0.0, 1.0, 0.0]}),
        }
    }
}

// ----------------------------------------------------------------
// Engine (position-based, fixed timestep, deterministic order)
// ----------------------------------------------------------------

#[derive(Debug, Clone)]
struct BodyRt {
    pos: Vec3,
    quat: Quat,
    vel: Vec3,
    ang_vel: Vec3,
    prev_pos: Vec3,
    prev_quat: Quat,
    sleeping: bool,
    sleep_timer: f32,
    island: u32,
    impulse_done: bool,
}

#[derive(Debug, Clone)]
struct Contact {
    a: usize,
    b: Option<usize>,
    local_a: Vec3,
    local_b: Vec3,
    normal: Vec3,
    friction: f32,
    restitution: f32,
    vn_pre: f32,
}

#[derive(Debug, Clone)]
struct ParticleRt {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    emitter: usize,
}

#[derive(Debug, Clone)]
struct ClothRt {
    points: Vec<Vec3>,
    prev: Vec<Vec3>,
}

#[derive(Debug, Clone)]
struct HairRt {
    chains: Vec<Vec<Vec3>>,
    prev: Vec<Vec<Vec3>>,
}

#[derive(Debug, Clone)]
struct SoftRt {
    pos: Vec3,
    prev: Vec3,
    vel: Vec3,
    squash_amount: f32,
}

pub struct Simulator {
    sys: SimulationSystem,
    fps: u32,
    workers: usize,
    time: f32,
    substeps_done: u64,
    bodies: Vec<BodyRt>,
    particles: Vec<ParticleRt>,
    emitter_acc: Vec<f32>,
    emitter_rng: Vec<SimRng>,
    emitter_burst_done: Vec<bool>,
    cloths: Vec<ClothRt>,
    hairs: Vec<HairRt>,
    softs: Vec<SoftRt>,
    broken_joints: BTreeSet<String>,
    joint_rest: Vec<f32>,
    joint_rel_quat: Vec<Quat>,
    events: Vec<SimEvent>,
    trigger_inside: BTreeSet<(String, String)>,
    destruction_done: BTreeSet<String>,
    last_metrics: SimMetrics,
    last_contacts: Vec<(Vec3, Vec3)>, // (point, normal) for debug
}

fn body_inv_mass(def: &RigidBody, rt: &BodyRt, active: bool) -> f32 {
    if !active || rt.sleeping || def.kind != BodyKind::Dynamic {
        0.0
    } else {
        1.0 / def.mass.max(1e-6)
    }
}

fn inv_inertia_world(def: &RigidBody, quat: Quat, v: Vec3) -> Vec3 {
    if def.kind != BodyKind::Dynamic {
        return Vec3::ZERO;
    }
    let inertia = def.collider.inertia(def.mass);
    let local = quat_rotate(quat_conj(quat), v);
    let scaled = Vec3::new(
        local.x / inertia.x.max(1e-9),
        local.y / inertia.y.max(1e-9),
        local.z / inertia.z.max(1e-9),
    );
    quat_rotate(quat, scaled)
}

fn generalized_w(def: &RigidBody, rt: &BodyRt, point: Vec3, dir: Vec3, active: bool) -> f32 {
    let inv_mass = body_inv_mass(def, rt, active);
    if inv_mass == 0.0 {
        return 0.0;
    }
    let r = vsub(point, rt.pos);
    let torque = vcross(r, dir);
    inv_mass + vdot(torque, inv_inertia_world(def, rt.quat, torque))
}

/// Apply positional correction impulse P at a world point.
fn apply_correction(def: &RigidBody, rt: &mut BodyRt, point: Vec3, p: Vec3, active: bool) {
    let inv_mass = body_inv_mass(def, rt, active);
    if inv_mass == 0.0 {
        return;
    }
    rt.pos = vadd(rt.pos, vscale(p, inv_mass));
    let r = vsub(point, rt.pos);
    let dq_vec = inv_inertia_world(def, rt.quat, vcross(r, p));
    let dq: Quat = [dq_vec.x * 0.5, dq_vec.y * 0.5, dq_vec.z * 0.5, 0.0];
    rt.quat = quat_norm(quat_add(rt.quat, quat_mul(dq, rt.quat)));
}

fn quat_add(a: Quat, b: Quat) -> Quat {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ShapeKind {
    Sphere,
    Box,
    Capsule,
    Plane,
}

fn shape_kind(collider: &Collider) -> ShapeKind {
    match collider {
        Collider::Sphere { .. } => ShapeKind::Sphere,
        Collider::Box { .. } | Collider::Convex { .. } | Collider::Mesh { .. } => ShapeKind::Box,
        Collider::Capsule { .. } => ShapeKind::Capsule,
        Collider::Plane { .. } => ShapeKind::Plane,
    }
}

fn collider_center(def: &RigidBody, rt: &BodyRt) -> Vec3 {
    vadd(rt.pos, quat_rotate(rt.quat, def.collider.center_offset()))
}

fn world_half_extents(def: &RigidBody, rt: &BodyRt) -> Vec3 {
    let he = def.collider.half_extents();
    let ax = vabs(quat_rotate(rt.quat, Vec3::new(1.0, 0.0, 0.0)));
    let ay = vabs(quat_rotate(rt.quat, Vec3::new(0.0, 1.0, 0.0)));
    let az = vabs(quat_rotate(rt.quat, Vec3::new(0.0, 0.0, 1.0)));
    Vec3::new(
        ax.x * he.x + ay.x * he.y + az.x * he.z,
        ax.y * he.x + ay.y * he.y + az.y * he.z,
        ax.z * he.x + ay.z * he.y + az.z * he.z,
    )
}

fn box_corners(center: Vec3, quat: Quat, he: Vec3) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(8);
    for sx in [-1.0f32, 1.0] {
        for sy in [-1.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                out.push(vadd(
                    center,
                    quat_rotate(quat, Vec3::new(sx * he.x, sy * he.y, sz * he.z)),
                ));
            }
        }
    }
    out
}

fn closest_point_on_segment(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let ab = vsub(b, a);
    let denom = vdot(ab, ab);
    if denom < 1e-12 {
        return a;
    }
    let t = clampf(vdot(vsub(p, a), ab) / denom, 0.0, 1.0);
    vadd(a, vscale(ab, t))
}

fn segment_segment_closest(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (Vec3, Vec3) {
    // Deterministic iterative refinement (bounded).
    let mut a = closest_point_on_segment(p2, p1, q1);
    let mut b = closest_point_on_segment(a, p2, q2);
    for _ in 0..4 {
        a = closest_point_on_segment(b, p1, q1);
        b = closest_point_on_segment(a, p2, q2);
    }
    (a, b)
}

fn capsule_segment(def: &RigidBody, rt: &BodyRt) -> (Vec3, Vec3, f32) {
    match def.collider {
        Collider::Capsule {
            radius,
            half_height,
        } => {
            let axis = quat_rotate(rt.quat, Vec3::new(0.0, 1.0, 0.0));
            (
                vsub(rt.pos, vscale(axis, half_height)),
                vadd(rt.pos, vscale(axis, half_height)),
                radius,
            )
        }
        _ => (rt.pos, rt.pos, def.collider.bounding_radius()),
    }
}

fn plane_world(def: &RigidBody, rt: &BodyRt) -> (Vec3, f32) {
    match def.collider {
        Collider::Plane { normal, offset } => {
            let n = vnorm(quat_rotate(rt.quat, normal));
            (n, offset + vdot(n, rt.pos))
        }
        _ => (Vec3::new(0.0, 1.0, 0.0), 0.0),
    }
}

impl Simulator {
    pub fn new(sys: SimulationSystem, fps: u32) -> SimResult<Self> {
        let problems = sys.validate();
        if let Some(first) = problems.first() {
            return Err(SimError::Validation(first.clone()));
        }
        if sys.bodies.len() as u32 > sys.settings.limits.max_bodies {
            return Err(SimError::Limit(format!(
                "{} bodies > max_bodies {}",
                sys.bodies.len(),
                sys.settings.limits.max_bodies
            )));
        }
        let bodies = sys
            .bodies
            .iter()
            .map(|def| BodyRt {
                pos: def.position,
                quat: quat_from_euler_deg(def.rotation_euler_deg),
                vel: def.velocity,
                ang_vel: def.angular_velocity,
                prev_pos: def.position,
                prev_quat: quat_from_euler_deg(def.rotation_euler_deg),
                sleeping: false,
                sleep_timer: 0.0,
                island: 0,
                impulse_done: false,
            })
            .collect();
        let joint_rest = sys
            .joints
            .iter()
            .map(|joint| {
                if joint.rest_length > 0.0 {
                    joint.rest_length
                } else {
                    let a = sys
                        .body(&joint.body_a)
                        .map(|b| b.position)
                        .unwrap_or(Vec3::ZERO);
                    let b = sys
                        .body(&joint.body_b)
                        .map(|b| b.position)
                        .unwrap_or(Vec3::ZERO);
                    vlen(vsub(vadd(b, joint.anchor_b), vadd(a, joint.anchor_a)))
                }
            })
            .collect();
        let joint_rel_quat = sys
            .joints
            .iter()
            .map(|joint| {
                let qa = sys
                    .body(&joint.body_a)
                    .map(|b| quat_from_euler_deg(b.rotation_euler_deg))
                    .unwrap_or(QUAT_IDENTITY);
                let qb = sys
                    .body(&joint.body_b)
                    .map(|b| quat_from_euler_deg(b.rotation_euler_deg))
                    .unwrap_or(QUAT_IDENTITY);
                quat_mul(quat_conj(qa), qb)
            })
            .collect();
        let emitter_rng = sys
            .emitters
            .iter()
            .map(|e| SimRng::new(sys.settings.seed ^ e.seed ^ hash_str(&e.id)))
            .collect();
        let cloths = sys
            .cloths
            .iter()
            .map(|cloth| {
                let mut points = Vec::new();
                for row in 0..cloth.rows {
                    for col in 0..cloth.cols {
                        points.push(
                            cloth.origin
                                + vscale(cloth.u_axis, col as f32 * cloth.spacing)
                                + vscale(cloth.v_axis, row as f32 * cloth.spacing),
                        );
                    }
                }
                ClothRt {
                    prev: points.clone(),
                    points,
                }
            })
            .collect();
        let hairs = sys
            .hairs
            .iter()
            .map(|hair| {
                let chains: Vec<Vec<Vec3>> = hair
                    .roots
                    .iter()
                    .map(|root| {
                        (0..=hair.segments)
                            .map(|i| {
                                *root
                                    + vscale(vnorm(hair.direction), i as f32 * hair.segment_length)
                            })
                            .collect()
                    })
                    .collect();
                HairRt {
                    prev: chains.clone(),
                    chains,
                }
            })
            .collect();
        let softs = sys
            .soft_bodies
            .iter()
            .map(|soft| SoftRt {
                pos: soft.position,
                prev: soft.position,
                vel: soft.velocity,
                squash_amount: 0.0,
            })
            .collect();
        Ok(Simulator {
            emitter_acc: vec![0.0; sys.emitters.len()],
            emitter_burst_done: vec![false; sys.emitters.len()],
            sys,
            fps: fps.max(1),
            workers: 1,
            time: 0.0,
            substeps_done: 0,
            bodies,
            particles: Vec::new(),
            emitter_rng,
            cloths,
            hairs,
            softs,
            broken_joints: BTreeSet::new(),
            joint_rest,
            joint_rel_quat,
            events: Vec::new(),
            trigger_inside: BTreeSet::new(),
            destruction_done: BTreeSet::new(),
            last_metrics: SimMetrics::default(),
            last_contacts: Vec::new(),
        })
    }

    pub fn set_workers(&mut self, workers: usize) {
        self.workers = workers.max(1);
    }

    fn frame_time(&self, frame: u64) -> f32 {
        frame as f32 / self.fps as f32
    }

    fn body_active(&self, index: usize) -> bool {
        let def = &self.sys.bodies[index];
        if self.time < self.frame_time(def.start_frame) - 1e-6 {
            return false;
        }
        // Destruction chunks stay fixed until fractured.
        for group in &self.sys.destruction {
            if group.chunks.iter().any(|c| c == &def.id)
                && !self.destruction_done.contains(&group.id)
            {
                return false;
            }
        }
        // Ragdoll bones held at animated pose outside the
        // simulated window.
        for ragdoll in &self.sys.ragdolls {
            if ragdoll.bones.iter().any(|b| b.body == def.id) {
                let frame = (self.time * self.fps as f32).round() as u64;
                if frame < ragdoll.start_frame {
                    return false;
                }
                if ragdoll.recover_duration_frames > 0
                    && frame >= ragdoll.recover_frame + ragdoll.recover_duration_frames
                {
                    return false;
                }
            }
        }
        true
    }

    fn sorted_body_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..self.sys.bodies.len()).collect();
        indices.sort_by(|&a, &b| self.sys.bodies[a].id.cmp(&self.sys.bodies[b].id));
        indices
    }

    /// Broadphase: spatial hash + AABB, deterministic pair order.
    fn broadphase_pairs(&self) -> Vec<(usize, usize)> {
        let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        let indices = self.sorted_body_indices();
        let cell = 1.0f32;
        let mut grid: BTreeMap<(i32, i32, i32), Vec<usize>> = BTreeMap::new();
        for &i in &indices {
            let def = &self.sys.bodies[i];
            if shape_kind(&def.collider) == ShapeKind::Plane {
                for &j in &indices {
                    if j != i && self.sys.bodies[j].kind == BodyKind::Dynamic {
                        pairs.insert((i.min(j), i.max(j)));
                    }
                }
                continue;
            }
            let center = collider_center(def, &self.bodies[i]);
            let he = world_half_extents(def, &self.bodies[i]);
            let lo = vsub(center, he);
            let hi = vadd(center, he);
            let x0 = (lo.x / cell).floor() as i32;
            let x1 = (hi.x / cell).floor() as i32;
            let y0 = (lo.y / cell).floor() as i32;
            let y1 = (hi.y / cell).floor() as i32;
            let z0 = (lo.z / cell).floor() as i32;
            let z1 = (hi.z / cell).floor() as i32;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    for z in z0..=z1 {
                        grid.entry((x, y, z)).or_default().push(i);
                    }
                }
            }
        }
        for members in grid.values() {
            for a in 0..members.len() {
                for b in (a + 1)..members.len() {
                    let (i, j) = (members[a], members[b]);
                    if i != j {
                        pairs.insert((i.min(j), i.max(j)));
                    }
                }
            }
        }
        pairs
            .into_iter()
            .filter(|&(i, j)| {
                let a = &self.sys.bodies[i];
                let b = &self.sys.bodies[j];
                if a.kind != BodyKind::Dynamic && b.kind != BodyKind::Dynamic {
                    return false;
                }
                if (a.layer & b.mask) == 0 || (b.layer & a.mask) == 0 {
                    return false;
                }
                if shape_kind(&a.collider) == ShapeKind::Plane
                    || shape_kind(&b.collider) == ShapeKind::Plane
                {
                    return true;
                }
                let ca = collider_center(a, &self.bodies[i]);
                let cb = collider_center(b, &self.bodies[j]);
                let ha = world_half_extents(a, &self.bodies[i]);
                let hb = world_half_extents(b, &self.bodies[j]);
                let d = vabs(vsub(ca, cb));
                d.x <= ha.x + hb.x && d.y <= ha.y + hb.y && d.z <= ha.z + hb.z
            })
            .collect()
    }

    fn make_contact(
        &self,
        a: usize,
        b: Option<usize>,
        point_a: Vec3,
        point_b: Vec3,
        normal: Vec3,
    ) -> Contact {
        let def_a = &self.sys.bodies[a];
        let (friction, restitution) = match b {
            Some(j) => {
                let def_b = &self.sys.bodies[j];
                (
                    (def_a.friction * def_b.friction).sqrt(),
                    def_a.restitution.max(def_b.restitution),
                )
            }
            None => (def_a.friction, def_a.restitution),
        };
        let vel_a = self.bodies[a].vel;
        let vel_b = b.map(|j| self.bodies[j].vel).unwrap_or(Vec3::ZERO);
        Contact {
            a,
            b,
            local_a: quat_rotate(
                quat_conj(self.bodies[a].quat),
                vsub(point_a, self.bodies[a].pos),
            ),
            local_b: match b {
                Some(j) => quat_rotate(
                    quat_conj(self.bodies[j].quat),
                    vsub(point_b, self.bodies[j].pos),
                ),
                None => point_b,
            },
            normal: vnorm(normal),
            friction,
            restitution,
            vn_pre: vdot(vsub(vel_a, vel_b), vnorm(normal)),
        }
    }

    /// Narrowphase for one pair; contacts push A out of B.
    fn narrowphase(&self, i: usize, j: usize) -> Vec<Contact> {
        // Ensure A is the dynamic one when only one is dynamic,
        // for stable normal conventions.
        let (a, b) = if self.sys.bodies[i].kind != BodyKind::Dynamic
            && self.sys.bodies[j].kind == BodyKind::Dynamic
        {
            (j, i)
        } else {
            (i, j)
        };
        let def_a = &self.sys.bodies[a];
        let def_b = &self.sys.bodies[b];
        let rt_a = &self.bodies[a];
        let rt_b = &self.bodies[b];
        let kind_a = shape_kind(&def_a.collider);
        let kind_b = shape_kind(&def_b.collider);
        let mut out = Vec::new();
        // Plane as B.
        if kind_b == ShapeKind::Plane {
            let (n, offset) = plane_world(def_b, rt_b);
            let points: Vec<(Vec3, f32)> = match kind_a {
                ShapeKind::Sphere => {
                    let r = match def_a.collider {
                        Collider::Sphere { radius } => radius,
                        _ => 0.0,
                    };
                    vec![(collider_center(def_a, rt_a), r)]
                }
                ShapeKind::Capsule => {
                    let (p0, p1, r) = capsule_segment(def_a, rt_a);
                    vec![(p0, r), (p1, r)]
                }
                _ => box_corners(
                    collider_center(def_a, rt_a),
                    rt_a.quat,
                    def_a.collider.half_extents(),
                )
                .into_iter()
                .map(|p| (p, 0.0))
                .collect(),
            };
            for (point, radius) in points {
                let dist = vdot(n, point) - offset - radius;
                if dist < 0.0 {
                    let surface_a = vsub(point, vscale(n, radius));
                    let surface_b = vsub(surface_a, vscale(n, dist));
                    out.push(self.make_contact(a, Some(b), surface_a, surface_b, n));
                }
            }
            return out;
        }
        if kind_a == ShapeKind::Plane {
            // Both static handled by broadphase filter; dynamic
            // plane is a validation error. Nothing to do.
            return out;
        }
        match (kind_a, kind_b) {
            (ShapeKind::Sphere, ShapeKind::Sphere) => {
                let ca = collider_center(def_a, rt_a);
                let cb = collider_center(def_b, rt_b);
                let ra = def_a.collider.bounding_radius();
                let rb = def_b.collider.bounding_radius();
                let delta = vsub(ca, cb);
                let dist = vlen(delta);
                if dist < ra + rb {
                    let n = if dist > 1e-9 {
                        vscale(delta, 1.0 / dist)
                    } else {
                        Vec3::new(0.0, 1.0, 0.0)
                    };
                    out.push(self.make_contact(
                        a,
                        Some(b),
                        vsub(ca, vscale(n, ra)),
                        vadd(cb, vscale(n, rb)),
                        n,
                    ));
                }
            }
            (ShapeKind::Sphere, ShapeKind::Box) | (ShapeKind::Box, ShapeKind::Sphere) => {
                let (sphere, s_def, s_rt, box_i, b_def, b_rt, flip) = if kind_a == ShapeKind::Sphere
                {
                    (a, def_a, rt_a, b, def_b, rt_b, false)
                } else {
                    (b, def_b, rt_b, a, def_a, rt_a, true)
                };
                let center = collider_center(s_def, s_rt);
                let radius = s_def.collider.bounding_radius();
                let box_center = collider_center(b_def, b_rt);
                let he = b_def.collider.half_extents();
                let local = quat_rotate(quat_conj(b_rt.quat), vsub(center, box_center));
                let clamped = Vec3::new(
                    clampf(local.x, -he.x, he.x),
                    clampf(local.y, -he.y, he.y),
                    clampf(local.z, -he.z, he.z),
                );
                let closest = vadd(box_center, quat_rotate(b_rt.quat, clamped));
                let delta = vsub(center, closest);
                let dist = vlen(delta);
                if dist < radius {
                    let n_sphere = if dist > 1e-9 {
                        vscale(delta, 1.0 / dist)
                    } else {
                        // Center inside box: push along smallest
                        // penetration axis.
                        let pen = Vec3::new(
                            he.x - local.x.abs(),
                            he.y - local.y.abs(),
                            he.z - local.z.abs(),
                        );
                        let axis = if pen.x <= pen.y && pen.x <= pen.z {
                            Vec3::new(local.x.signum(), 0.0, 0.0)
                        } else if pen.y <= pen.z {
                            Vec3::new(0.0, local.y.signum(), 0.0)
                        } else {
                            Vec3::new(0.0, 0.0, local.z.signum())
                        };
                        quat_rotate(b_rt.quat, axis)
                    };
                    let surface_sphere = vsub(center, vscale(n_sphere, radius));
                    if flip {
                        out.push(self.make_contact(
                            a,
                            Some(b),
                            closest,
                            surface_sphere,
                            vscale(n_sphere, -1.0),
                        ));
                    } else {
                        out.push(self.make_contact(
                            sphere,
                            Some(box_i),
                            surface_sphere,
                            closest,
                            n_sphere,
                        ));
                    }
                }
            }
            (ShapeKind::Capsule, ShapeKind::Sphere)
            | (ShapeKind::Sphere, ShapeKind::Capsule)
            | (ShapeKind::Capsule, ShapeKind::Capsule) => {
                let (p0, p1, ra) = capsule_segment(def_a, rt_a);
                let (q0, q1, rb) = capsule_segment(def_b, rt_b);
                let (ca, cb) = segment_segment_closest(p0, p1, q0, q1);
                let delta = vsub(ca, cb);
                let dist = vlen(delta);
                if dist < ra + rb {
                    let n = if dist > 1e-9 {
                        vscale(delta, 1.0 / dist)
                    } else {
                        Vec3::new(0.0, 1.0, 0.0)
                    };
                    out.push(self.make_contact(
                        a,
                        Some(b),
                        vsub(ca, vscale(n, ra)),
                        vadd(cb, vscale(n, rb)),
                        n,
                    ));
                }
            }
            (ShapeKind::Capsule, ShapeKind::Box) | (ShapeKind::Box, ShapeKind::Capsule) => {
                // Sample capsule endpoints + midpoint as spheres
                // against the box (documented approximation).
                let (capsule, c_def, c_rt, box_i, b_def, b_rt, flip) =
                    if kind_a == ShapeKind::Capsule {
                        (a, def_a, rt_a, b, def_b, rt_b, false)
                    } else {
                        (b, def_b, rt_b, a, def_a, rt_a, true)
                    };
                let (p0, p1, radius) = capsule_segment(c_def, c_rt);
                let box_center = collider_center(b_def, b_rt);
                let he = b_def.collider.half_extents();
                for sample in [p0, vscale(vadd(p0, p1), 0.5), p1] {
                    let local = quat_rotate(quat_conj(b_rt.quat), vsub(sample, box_center));
                    let clamped = Vec3::new(
                        clampf(local.x, -he.x, he.x),
                        clampf(local.y, -he.y, he.y),
                        clampf(local.z, -he.z, he.z),
                    );
                    let closest = vadd(box_center, quat_rotate(b_rt.quat, clamped));
                    let delta = vsub(sample, closest);
                    let dist = vlen(delta);
                    if dist < radius && dist > 1e-9 {
                        let n = vscale(delta, 1.0 / dist);
                        let surface = vsub(sample, vscale(n, radius));
                        if flip {
                            out.push(self.make_contact(
                                a,
                                Some(b),
                                closest,
                                surface,
                                vscale(n, -1.0),
                            ));
                        } else {
                            out.push(self.make_contact(capsule, Some(box_i), surface, closest, n));
                        }
                    }
                }
            }
            (ShapeKind::Box, ShapeKind::Box) => {
                out.extend(self.box_box_contacts(a, b));
            }
            _ => {}
        }
        out
    }

    fn box_box_contacts(&self, a: usize, b: usize) -> Vec<Contact> {
        let def_a = &self.sys.bodies[a];
        let def_b = &self.sys.bodies[b];
        let rt_a = &self.bodies[a];
        let rt_b = &self.bodies[b];
        let ca = collider_center(def_a, rt_a);
        let cb = collider_center(def_b, rt_b);
        let ha = def_a.collider.half_extents();
        let hb = def_b.collider.half_extents();
        let axes_a = [
            quat_rotate(rt_a.quat, Vec3::new(1.0, 0.0, 0.0)),
            quat_rotate(rt_a.quat, Vec3::new(0.0, 1.0, 0.0)),
            quat_rotate(rt_a.quat, Vec3::new(0.0, 0.0, 1.0)),
        ];
        let axes_b = [
            quat_rotate(rt_b.quat, Vec3::new(1.0, 0.0, 0.0)),
            quat_rotate(rt_b.quat, Vec3::new(0.0, 1.0, 0.0)),
            quat_rotate(rt_b.quat, Vec3::new(0.0, 0.0, 1.0)),
        ];
        let mut test_axes: Vec<Vec3> = Vec::new();
        test_axes.extend(axes_a);
        test_axes.extend(axes_b);
        for xa in axes_a {
            for xb in axes_b {
                let cross = vcross(xa, xb);
                if vlen(cross) > 1e-6 {
                    test_axes.push(vnorm(cross));
                }
            }
        }
        let delta = vsub(ca, cb);
        let mut min_overlap = f32::MAX;
        let mut best_axis = Vec3::new(0.0, 1.0, 0.0);
        for axis in test_axes {
            let axis = vnorm(axis);
            let ra = ha.x * vdot(axis, axes_a[0]).abs()
                + ha.y * vdot(axis, axes_a[1]).abs()
                + ha.z * vdot(axis, axes_a[2]).abs();
            let rb = hb.x * vdot(axis, axes_b[0]).abs()
                + hb.y * vdot(axis, axes_b[1]).abs()
                + hb.z * vdot(axis, axes_b[2]).abs();
            let dist = vdot(delta, axis).abs();
            let overlap = ra + rb - dist;
            if overlap < 0.0 {
                return Vec::new();
            }
            if overlap < min_overlap {
                min_overlap = overlap;
                best_axis = if vdot(delta, axis) < 0.0 {
                    vscale(axis, -1.0)
                } else {
                    axis
                };
            }
        }
        // Contact manifold: support-face corners of each box
        // (corners nearest the other box along the contact
        // axis). Corner-inside tests alone give 1-2 contacts
        // for a resting face, which torques stacks apart;
        // face manifolds give the stable 4+4.
        let mut out = Vec::new();
        let a_corners = box_corners(ca, rt_a.quat, ha);
        let b_corners = box_corners(cb, rt_b.quat, hb);
        let a_min = a_corners
            .iter()
            .map(|c| vdot(*c, best_axis))
            .fold(f32::MAX, f32::min);
        for corner in a_corners {
            if vdot(corner, best_axis) <= a_min + 0.01 {
                out.push(self.make_contact(
                    a,
                    Some(b),
                    corner,
                    vadd(corner, vscale(best_axis, min_overlap)),
                    best_axis,
                ));
            }
        }
        let b_max = b_corners
            .iter()
            .map(|c| vdot(*c, best_axis))
            .fold(f32::MIN, f32::max);
        for corner in b_corners {
            if vdot(corner, best_axis) >= b_max - 0.01 {
                out.push(self.make_contact(
                    a,
                    Some(b),
                    vsub(corner, vscale(best_axis, min_overlap)),
                    corner,
                    best_axis,
                ));
            }
        }
        out
    }

    fn terrain_contacts(&self, i: usize) -> Vec<Contact> {
        let mut out = Vec::new();
        let def = &self.sys.bodies[i];
        if def.kind != BodyKind::Dynamic {
            return out;
        }
        let rt = &self.bodies[i];
        for terrain in &self.sys.terrains {
            let points: Vec<(Vec3, f32)> = match shape_kind(&def.collider) {
                ShapeKind::Sphere => {
                    vec![(collider_center(def, rt), def.collider.bounding_radius())]
                }
                ShapeKind::Capsule => {
                    let (p0, p1, r) = capsule_segment(def, rt);
                    vec![(p0, r), (p1, r)]
                }
                ShapeKind::Box => box_corners(
                    collider_center(def, rt),
                    rt.quat,
                    def.collider.half_extents(),
                )
                .into_iter()
                .map(|p| (p, 0.0))
                .collect(),
                ShapeKind::Plane => Vec::new(),
            };
            for (point, radius) in points {
                let height = terrain.height_at(point.x, point.z);
                let dist = point.y - radius - height;
                if dist < 0.0 {
                    let normal = terrain.normal_at(point.x, point.z);
                    let surface_a = Vec3::new(point.x, point.y - radius, point.z);
                    let surface_b = Vec3::new(point.x, height, point.z);
                    out.push(self.make_contact(i, None, surface_a, surface_b, normal));
                }
            }
        }
        out
    }
}

impl Simulator {
    fn solve_contact(
        bodies: &mut [BodyRt],
        defs: &[RigidBody],
        active: &[bool],
        contact: &Contact,
        index_map: &dyn Fn(usize) -> Option<usize>,
    ) -> f32 {
        let Some(ai) = index_map(contact.a) else {
            return 0.0;
        };
        let bi = contact.b.and_then(index_map);
        let pa = vadd(
            bodies[ai].pos,
            quat_rotate(bodies[ai].quat, contact.local_a),
        );
        let pb = match bi {
            Some(bi) => vadd(
                bodies[bi].pos,
                quat_rotate(bodies[bi].quat, contact.local_b),
            ),
            None => contact.local_b,
        };
        let separation = vdot(vsub(pa, pb), contact.normal);
        let penetration = -separation;
        if penetration <= 0.0 {
            return 0.0;
        }
        let wa = generalized_w(
            &defs[contact.a],
            &bodies[ai],
            pa,
            contact.normal,
            active[contact.a],
        );
        let wb = match (contact.b, bi) {
            (Some(b), Some(bi)) => {
                generalized_w(&defs[b], &bodies[bi], pb, contact.normal, active[b])
            }
            _ => 0.0,
        };
        if wa + wb <= 0.0 {
            return penetration;
        }
        // Positional correction with a small slop so stacks can
        // rest without jitter.
        let slop = 0.0005;
        let lambda = (penetration - slop).max(0.0) / (wa + wb);
        let p = vscale(contact.normal, lambda);
        apply_correction(&defs[contact.a], &mut bodies[ai], pa, p, active[contact.a]);
        if let (Some(b), Some(bi)) = (contact.b, bi) {
            apply_correction(&defs[b], &mut bodies[bi], pb, vscale(p, -1.0), active[b]);
        }
        // Friction: cancel tangential relative displacement this
        // step, clamped by mu * normal correction.
        let pa_prev = vadd(
            bodies[ai].prev_pos,
            quat_rotate(bodies[ai].prev_quat, contact.local_a),
        );
        let pb_prev = match bi {
            Some(bi) => vadd(
                bodies[bi].prev_pos,
                quat_rotate(bodies[bi].prev_quat, contact.local_b),
            ),
            None => contact.local_b,
        };
        let disp = vsub(vsub(pa, pa_prev), vsub(pb, pb_prev));
        let tangential = vsub(disp, vscale(contact.normal, vdot(disp, contact.normal)));
        let t_len = vlen(tangential);
        if t_len > 1e-9 && contact.friction > 0.0 {
            let t_dir = vscale(tangential, 1.0 / t_len);
            let wa_t = generalized_w(&defs[contact.a], &bodies[ai], pa, t_dir, active[contact.a]);
            let wb_t = match (contact.b, bi) {
                (Some(b), Some(bi)) => generalized_w(&defs[b], &bodies[bi], pb, t_dir, active[b]),
                _ => 0.0,
            };
            if wa_t + wb_t > 0.0 {
                let max_lambda = contact.friction * lambda;
                let lambda_t = (t_len / (wa_t + wb_t)).min(max_lambda);
                let pt = vscale(t_dir, -lambda_t);
                apply_correction(&defs[contact.a], &mut bodies[ai], pa, pt, active[contact.a]);
                if let (Some(b), Some(bi)) = (contact.b, bi) {
                    apply_correction(&defs[b], &mut bodies[bi], pb, vscale(pt, -1.0), active[b]);
                }
            }
        }
        penetration
    }

    fn solve_joint(
        &self,
        bodies: &mut [BodyRt],
        active: &[bool],
        joint_index: usize,
        index_map: &dyn Fn(usize) -> Option<usize>,
        dt: f32,
    ) -> f32 {
        let joint = &self.sys.joints[joint_index];
        if self.broken_joints.contains(&joint.id) {
            return 0.0;
        }
        let Some(a) = self.sys.bodies.iter().position(|b| b.id == joint.body_a) else {
            return 0.0;
        };
        let Some(b) = self.sys.bodies.iter().position(|b| b.id == joint.body_b) else {
            return 0.0;
        };
        let (Some(ai), Some(bi)) = (index_map(a), index_map(b)) else {
            return 0.0;
        };
        let defs = &self.sys.bodies;
        let pa = vadd(bodies[ai].pos, quat_rotate(bodies[ai].quat, joint.anchor_a));
        let pb = vadd(bodies[bi].pos, quat_rotate(bodies[bi].quat, joint.anchor_b));
        let mut correction_mag = 0.0f32;
        match joint.kind {
            JointKind::Ball | JointKind::Fixed | JointKind::Hinge => {
                let delta = vsub(pb, pa);
                let dist = vlen(delta);
                if dist > 1e-9 {
                    let dir = vscale(delta, 1.0 / dist);
                    let wa = generalized_w(&defs[a], &bodies[ai], pa, dir, active[a]);
                    let wb = generalized_w(&defs[b], &bodies[bi], pb, dir, active[b]);
                    if wa + wb > 0.0 {
                        let lambda = dist * joint.stiffness.clamp(0.0, 1.0) / (wa + wb);
                        correction_mag = lambda;
                        let p = vscale(dir, lambda);
                        apply_correction(&defs[a], &mut bodies[ai], pa, p, active[a]);
                        apply_correction(&defs[b], &mut bodies[bi], pb, vscale(p, -1.0), active[b]);
                    }
                }
                if joint.kind == JointKind::Fixed {
                    // Orientation lock toward initial relative quat.
                    let rel = quat_mul(quat_conj(bodies[ai].quat), bodies[bi].quat);
                    let err = quat_mul(rel, quat_conj(self.joint_rel_quat[joint_index]));
                    let err = if err[3] < 0.0 {
                        [-err[0], -err[1], -err[2], -err[3]]
                    } else {
                        err
                    };
                    let angle = 2.0 * err[3].clamp(-1.0, 1.0).acos();
                    if angle > 1e-6 {
                        let axis_local = vnorm(Vec3::new(err[0], err[1], err[2]));
                        let axis_world = quat_rotate(bodies[ai].quat, axis_local);
                        let wa = body_inv_mass(&defs[a], &bodies[ai], active[a]);
                        let wb = body_inv_mass(&defs[b], &bodies[bi], active[b]);
                        if wa + wb > 0.0 {
                            let frac = joint.stiffness.clamp(0.0, 1.0);
                            let rot_b =
                                quat_from_axis_angle(axis_world, -angle * frac * wb / (wa + wb));
                            bodies[bi].quat = quat_norm(quat_mul(rot_b, bodies[bi].quat));
                            let rot_a =
                                quat_from_axis_angle(axis_world, angle * frac * wa / (wa + wb));
                            bodies[ai].quat = quat_norm(quat_mul(rot_a, bodies[ai].quat));
                        }
                    }
                }
                if joint.kind == JointKind::Hinge {
                    // Axis alignment + angle limits.
                    let axis_a = vnorm(quat_rotate(bodies[ai].quat, joint.axis));
                    let axis_b = vnorm(quat_rotate(bodies[bi].quat, joint.axis));
                    let align_axis = vcross(axis_b, axis_a);
                    let sin = vlen(align_axis);
                    if sin > 1e-6 {
                        let angle = sin.asin() * 0.5 * joint.stiffness.clamp(0.0, 1.0);
                        let rot = quat_from_axis_angle(vnorm(align_axis), angle);
                        if body_inv_mass(&defs[b], &bodies[bi], active[b]) > 0.0 {
                            bodies[bi].quat = quat_norm(quat_mul(rot, bodies[bi].quat));
                        }
                    }
                    if joint.max_angle_deg > joint.min_angle_deg {
                        let rel = quat_mul(quat_conj(bodies[ai].quat), bodies[bi].quat);
                        let rel0 = self.joint_rel_quat[joint_index];
                        let err = quat_mul(rel, quat_conj(rel0));
                        let axis_local = vnorm(joint.axis);
                        let signed = 2.0
                            * (err[0] * axis_local.x
                                + err[1] * axis_local.y
                                + err[2] * axis_local.z)
                                .atan2(err[3]);
                        let signed_deg = signed.to_degrees();
                        let clamped = clampf(signed_deg, joint.min_angle_deg, joint.max_angle_deg);
                        if (clamped - signed_deg).abs() > 1e-4
                            && body_inv_mass(&defs[b], &bodies[bi], active[b]) > 0.0
                        {
                            let rot =
                                quat_from_axis_angle(axis_a, (clamped - signed_deg).to_radians());
                            bodies[bi].quat = quat_norm(quat_mul(rot, bodies[bi].quat));
                        }
                    }
                }
            }
            JointKind::Distance | JointKind::Spring => {
                let delta = vsub(pb, pa);
                let dist = vlen(delta).max(1e-9);
                let dir = vscale(delta, 1.0 / dist);
                let rest = self.joint_rest[joint_index];
                let wa = generalized_w(&defs[a], &bodies[ai], pa, dir, active[a]);
                let wb = generalized_w(&defs[b], &bodies[bi], pb, dir, active[b]);
                if wa + wb > 0.0 {
                    let stiffness = if joint.kind == JointKind::Spring {
                        // Compliance: softer springs correct less
                        // per iteration; damping bleeds relative
                        // velocity along the spring.
                        (joint.stiffness * dt * 60.0).clamp(0.0, 1.0)
                    } else {
                        joint.stiffness.clamp(0.0, 1.0)
                    };
                    let lambda = (dist - rest) * stiffness / (wa + wb);
                    correction_mag = lambda.abs();
                    let p = vscale(dir, lambda);
                    apply_correction(&defs[a], &mut bodies[ai], pa, p, active[a]);
                    apply_correction(&defs[b], &mut bodies[bi], pb, vscale(p, -1.0), active[b]);
                }
            }
            JointKind::Angular => {
                let axis_a = vnorm(quat_rotate(bodies[ai].quat, joint.axis));
                let axis_b = vnorm(quat_rotate(bodies[bi].quat, joint.axis));
                let angle = vdot(axis_a, axis_b).clamp(-1.0, 1.0).acos().to_degrees();
                let clamped = clampf(angle, joint.min_angle_deg, joint.max_angle_deg.max(angle));
                if angle > clamped + 1e-4 && body_inv_mass(&defs[b], &bodies[bi], active[b]) > 0.0 {
                    let rot_axis = vnorm(vcross(axis_b, axis_a));
                    let rot = quat_from_axis_angle(rot_axis, (angle - clamped).to_radians());
                    bodies[bi].quat = quat_norm(quat_mul(rot, bodies[bi].quat));
                }
            }
        }
        correction_mag
    }

    /// One fixed substep. `dt` is the substep duration.
    pub fn step(&mut self, dt: f32) -> SimResult<()> {
        let frame = (self.time * self.fps as f32).round() as u64;
        // Destruction triggers.
        for group in self.sys.destruction.clone() {
            if frame >= group.trigger_frame && !self.destruction_done.contains(&group.id) {
                self.destruction_done.insert(group.id.clone());
                let mut rng =
                    SimRng::new(self.sys.settings.seed ^ group.seed ^ hash_str(&group.id));
                for chunk in &group.chunks {
                    if let Some(index) = self.sys.bodies.iter().position(|b| &b.id == chunk) {
                        let dir = vnorm(vadd(
                            vsub(self.bodies[index].pos, group.center),
                            vscale(rng.unit_vec(), 0.35),
                        ));
                        let mass = self.sys.bodies[index].mass.max(0.01);
                        self.bodies[index].vel = vadd(
                            self.bodies[index].vel,
                            vscale(dir, group.impulse / mass.sqrt()),
                        );
                        self.bodies[index].ang_vel = vadd(
                            self.bodies[index].ang_vel,
                            vscale(rng.unit_vec(), group.impulse * 0.8),
                        );
                        self.bodies[index].sleeping = false;
                    }
                }
                self.events.push(SimEvent {
                    frame,
                    kind: "destruction".into(),
                    id: group.id.clone(),
                    body: String::new(),
                    detail: format!("{} chunks fractured", group.chunks.len()),
                });
            }
        }
        let active: Vec<bool> = (0..self.sys.bodies.len())
            .map(|i| self.body_active(i))
            .collect();
        // Forces + prediction. State is copied to locals so
        // force/CCD queries can borrow `self` immutably.
        let gravity = self.sys.settings.gravity;
        let force_fields = self.sys.force_fields.clone();
        let time = self.time;
        for i in 0..self.sys.bodies.len() {
            let def = self.sys.bodies[i].clone();
            let start_time = self.frame_time(def.start_frame);
            let mut pos = self.bodies[i].pos;
            let mut quat = self.bodies[i].quat;
            let mut vel = self.bodies[i].vel;
            let mut ang_vel = self.bodies[i].ang_vel;
            let sleeping = self.bodies[i].sleeping;
            let mut impulse_done = self.bodies[i].impulse_done;
            self.bodies[i].prev_pos = pos;
            self.bodies[i].prev_quat = quat;
            if !active[i] {
                vel = Vec3::ZERO;
                ang_vel = Vec3::ZERO;
            } else {
                if !impulse_done && time >= start_time - 1e-6 {
                    impulse_done = true;
                    if def.kind == BodyKind::Dynamic {
                        vel = vadd(vel, vscale(def.impulse, 1.0 / def.mass.max(0.01)));
                        ang_vel = vadd(ang_vel, def.angular_impulse);
                    }
                }
                match def.kind {
                    BodyKind::Static => {}
                    BodyKind::Kinematic => {
                        pos = vadd(pos, vscale(def.velocity, dt));
                        if vlen(def.angular_velocity) > 1e-9 {
                            let dq = quat_from_axis_angle(
                                vnorm(def.angular_velocity),
                                vlen(def.angular_velocity) * dt,
                            );
                            quat = quat_norm(quat_mul(dq, quat));
                        }
                        vel = def.velocity;
                        ang_vel = def.angular_velocity;
                    }
                    BodyKind::Dynamic => {
                        if !sleeping {
                            let mut accel = vscale(gravity, def.gravity_scale);
                            for field in &force_fields {
                                accel = vadd(accel, field.force_at(pos, time));
                            }
                            vel = vadd(vel, vscale(accel, dt));
                            let damp = (1.0 - def.linear_damping * dt).clamp(0.0, 1.0);
                            vel = vscale(vel, damp);
                            let adamp = (1.0 - def.angular_damping * dt).clamp(0.0, 1.0);
                            ang_vel = vscale(ang_vel, adamp);
                            // CCD: clamp the predicted step at the
                            // earliest swept-sphere hit (RM-1460).
                            let mut step_vec = vscale(vel, dt);
                            if def.ccd {
                                if let Some(toi) = self.ccd_toi(i, step_vec) {
                                    step_vec = vscale(step_vec, toi);
                                }
                            }
                            pos = vadd(pos, step_vec);
                            let ang_speed = vlen(ang_vel);
                            if ang_speed > 1e-9 {
                                let dq = quat_from_axis_angle(vnorm(ang_vel), ang_speed * dt);
                                quat = quat_norm(quat_mul(dq, quat));
                            }
                        }
                    }
                }
            }
            let rt = &mut self.bodies[i];
            rt.pos = pos;
            rt.quat = quat;
            rt.vel = vel;
            rt.ang_vel = ang_vel;
            rt.impulse_done = impulse_done;
        }
        // Broadphase + narrowphase.
        let pairs = self.broadphase_pairs();
        if pairs.len() as u32 > self.sys.settings.limits.max_pairs {
            return Err(SimError::Limit(format!(
                "{} collision pairs > max_pairs {}",
                pairs.len(),
                self.sys.settings.limits.max_pairs
            )));
        }
        let mut contacts: Vec<Contact> = Vec::new();
        for (i, j) in &pairs {
            contacts.extend(self.narrowphase(*i, *j));
        }
        for (i, is_active) in active.iter().enumerate() {
            if *is_active {
                contacts.extend(self.terrain_contacts(i));
            }
        }
        contacts.sort_by(|x, y| {
            self.sys.bodies[x.a]
                .id
                .cmp(&self.sys.bodies[y.a].id)
                .then_with(|| {
                    let bx = x.b.map(|b| self.sys.bodies[b].id.as_str()).unwrap_or("");
                    let by = y.b.map(|b| self.sys.bodies[b].id.as_str()).unwrap_or("");
                    bx.cmp(by)
                })
        });
        // Wake sleeping bodies hit by moving ones.
        for contact in &contacts {
            for (me, other) in [
                (contact.a, contact.b),
                (contact.b.unwrap_or(usize::MAX), Some(contact.a)),
            ] {
                if me == usize::MAX {
                    continue;
                }
                if self.bodies[me].sleeping {
                    let other_speed = other.map(|o| vlen(self.bodies[o].vel)).unwrap_or(0.0);
                    if other_speed > 0.4 {
                        self.bodies[me].sleeping = false;
                        self.bodies[me].sleep_timer = 0.0;
                    }
                }
            }
        }
        // Islands (union-find over dynamic bodies).
        let islands = self.compute_islands(&contacts);
        let iterations = self.sys.settings.effective_iterations();
        let mut max_penetration = 0.0f32;
        let mut joint_corrections = vec![0.0f32; self.sys.joints.len()];
        if self.workers > 1 && islands.len() > 1 {
            // Deterministic multithreading (RM-1475): islands
            // solve independently, merge in island order.
            let this = &*self;
            type IslandResult = (Vec<usize>, Vec<BodyRt>, f32, Vec<f32>);
            let results: Vec<IslandResult> = std::thread::scope(|scope| {
                let handles: Vec<_> = islands
                    .iter()
                    .map(|island| {
                        let contacts = &contacts;
                        let active = &active;
                        let island = island.clone();
                        scope.spawn(move || {
                            this.solve_island(&island, contacts, active, iterations, dt)
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|h| h.join().expect("island solver thread"))
                    .collect()
            });
            for (indices, states, pen, corrections) in results {
                max_penetration = max_penetration.max(pen);
                for (slot, state) in indices.iter().zip(states) {
                    let island_id = self.bodies[*slot].island;
                    self.bodies[*slot] = state;
                    self.bodies[*slot].island = island_id;
                }
                for (j, c) in corrections.iter().enumerate() {
                    joint_corrections[j] += c;
                }
            }
        } else {
            for island in &islands {
                let (indices, states, pen, corrections) =
                    self.solve_island(island, &contacts, &active, iterations, dt);
                max_penetration = max_penetration.max(pen);
                for (slot, state) in indices.iter().zip(states) {
                    let island_id = self.bodies[*slot].island;
                    self.bodies[*slot] = state;
                    self.bodies[*slot].island = island_id;
                }
                for (j, c) in corrections.iter().enumerate() {
                    joint_corrections[j] += c;
                }
            }
        }
        // Breakable joints.
        for (j, joint) in self.sys.joints.clone().iter().enumerate() {
            if joint.break_force > 0.0
                && !self.broken_joints.contains(&joint.id)
                && joint_corrections[j] / (dt * dt) > joint.break_force
            {
                self.broken_joints.insert(joint.id.clone());
                self.events.push(SimEvent {
                    frame,
                    kind: "joint_break".into(),
                    id: joint.id.clone(),
                    body: joint.body_a.clone(),
                    detail: format!("force estimate exceeded {}", joint.break_force),
                });
            }
        }
        // Ragdoll recovery pull toward animated pose.
        for ragdoll in self.sys.ragdolls.clone() {
            let weight = ragdoll.weight_at(frame);
            if weight < 1.0 && frame >= ragdoll.start_frame {
                let pull = (1.0 - weight).clamp(0.0, 1.0);
                for bone in &ragdoll.bones {
                    if let Some(index) = self.sys.bodies.iter().position(|b| b.id == bone.body) {
                        let rt = &mut self.bodies[index];
                        rt.pos = rt.pos.lerp(bone.animated_position, pull * 0.35);
                        rt.quat = quat_slerp(
                            rt.quat,
                            quat_from_euler_deg(bone.animated_rotation_euler_deg),
                            pull * 0.35,
                        );
                        if weight == 0.0 {
                            rt.pos = bone.animated_position;
                            rt.quat = quat_from_euler_deg(bone.animated_rotation_euler_deg);
                            rt.vel = Vec3::ZERO;
                            rt.ang_vel = Vec3::ZERO;
                        }
                    }
                }
            }
        }
        // Velocity update + restitution.
        for i in 0..self.sys.bodies.len() {
            let def = &self.sys.bodies[i];
            if def.kind != BodyKind::Dynamic || !active[i] || self.bodies[i].sleeping {
                continue;
            }
            let rt = &mut self.bodies[i];
            rt.vel = vscale(vsub(rt.pos, rt.prev_pos), 1.0 / dt);
            let dq = quat_mul(rt.quat, quat_conj(rt.prev_quat));
            let dq = if dq[3] < 0.0 {
                [-dq[0], -dq[1], -dq[2], -dq[3]]
            } else {
                dq
            };
            let angle = 2.0 * dq[3].clamp(-1.0, 1.0).acos();
            if angle > 1e-9 {
                let axis = vnorm(Vec3::new(dq[0], dq[1], dq[2]));
                rt.ang_vel = vscale(axis, angle / dt);
            } else {
                rt.ang_vel = Vec3::ZERO;
            }
        }
        for contact in &contacts {
            if contact.restitution <= 0.0 || contact.vn_pre > -0.8 {
                continue;
            }
            let target_vn = -contact.restitution * contact.vn_pre;
            let vel_b = contact.b.map(|b| self.bodies[b].vel).unwrap_or(Vec3::ZERO);
            let vn = vdot(vsub(self.bodies[contact.a].vel, vel_b), contact.normal);
            if vn < target_vn {
                let delta = target_vn - vn;
                if self.sys.bodies[contact.a].kind == BodyKind::Dynamic && active[contact.a] {
                    self.bodies[contact.a].vel = vadd(
                        self.bodies[contact.a].vel,
                        vscale(contact.normal, delta * 0.5),
                    );
                }
                if let Some(b) = contact.b {
                    if self.sys.bodies[b].kind == BodyKind::Dynamic && active[b] {
                        self.bodies[b].vel =
                            vsub(self.bodies[b].vel, vscale(contact.normal, delta * 0.5));
                    }
                }
            }
        }
        // Sleeping + islands sleep.
        for i in 0..self.sys.bodies.len() {
            let def = &self.sys.bodies[i];
            if def.kind != BodyKind::Dynamic || !def.allow_sleep || !active[i] {
                continue;
            }
            let speed = vlen(self.bodies[i].vel) + vlen(self.bodies[i].ang_vel) * 0.1;
            if speed < self.sys.settings.sleep_speed {
                self.bodies[i].sleep_timer += dt;
                if self.bodies[i].sleep_timer >= self.sys.settings.sleep_time {
                    self.bodies[i].sleeping = true;
                    self.bodies[i].vel = Vec3::ZERO;
                    self.bodies[i].ang_vel = Vec3::ZERO;
                }
            } else {
                self.bodies[i].sleep_timer = 0.0;
                self.bodies[i].sleeping = false;
            }
        }
        // Soft systems.
        self.step_cloth(dt);
        self.step_hair(dt);
        self.step_soft(dt);
        self.step_particles(dt)?;
        // Triggers.
        self.check_triggers(frame);
        self.last_contacts = contacts
            .iter()
            .map(|c| {
                let pa = vadd(
                    self.bodies[c.a].pos,
                    quat_rotate(self.bodies[c.a].quat, c.local_a),
                );
                (pa, c.normal)
            })
            .collect();
        let kinetic: f32 = self
            .sys
            .bodies
            .iter()
            .zip(self.bodies.iter())
            .filter(|(def, _)| def.kind == BodyKind::Dynamic)
            .map(|(def, rt)| 0.5 * def.mass * vdot(rt.vel, rt.vel))
            .sum();
        self.last_metrics = SimMetrics {
            bodies: self.sys.bodies.len() as u32,
            dynamic_bodies: self
                .sys
                .bodies
                .iter()
                .filter(|b| b.kind == BodyKind::Dynamic)
                .count() as u32,
            sleeping_bodies: self.bodies.iter().filter(|b| b.sleeping).count() as u32,
            pairs: pairs.len() as u32,
            contacts: contacts.len() as u32,
            islands: islands.len() as u32,
            joints: self.sys.joints.len() as u32,
            broken_joints: self.broken_joints.len() as u32,
            particles: self.particles.len() as u32,
            cloth_vertices: self.cloths.iter().map(|c| c.points.len() as u32).sum(),
            hair_points: self
                .hairs
                .iter()
                .flat_map(|h| h.chains.iter().map(|c| c.len() as u32))
                .sum(),
            steps: self.substeps_done + 1,
            estimated_memory_bytes: self.sys.estimated_memory_bytes(),
            max_penetration,
            kinetic_energy: kinetic,
        };
        self.time += dt;
        self.substeps_done += 1;
        Ok(())
    }

    fn compute_islands(&mut self, contacts: &[Contact]) -> Vec<Vec<usize>> {
        let n = self.sys.bodies.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        let union = |parent: &mut Vec<usize>, a: usize, b: usize| {
            let ra = find(parent, a);
            let rb = find(parent, b);
            if ra != rb {
                parent[ra.max(rb)] = ra.min(rb);
            }
        };
        for contact in contacts {
            if let Some(b) = contact.b {
                union(&mut parent, contact.a, b);
            }
        }
        for joint in &self.sys.joints {
            if self.broken_joints.contains(&joint.id) {
                continue;
            }
            if let (Some(a), Some(b)) = (
                self.sys.bodies.iter().position(|x| x.id == joint.body_a),
                self.sys.bodies.iter().position(|x| x.id == joint.body_b),
            ) {
                union(&mut parent, a, b);
            }
        }
        let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, def) in self.sys.bodies.iter().enumerate().take(n) {
            if def.kind == BodyKind::Dynamic {
                let root = find(&mut parent, i);
                groups.entry(root).or_default().push(i);
            }
        }
        // Include connected static/kinematic bodies as read-only
        // members so island solving sees them.
        let mut islands: Vec<Vec<usize>> = Vec::new();
        for (root, members) in groups {
            let mut island = members.clone();
            for contact in contacts {
                for end in [Some(contact.a), contact.b].into_iter().flatten() {
                    if find(&mut parent, end) == root && !island.contains(&end) {
                        island.push(end);
                    }
                }
            }
            for joint in &self.sys.joints {
                for name in [&joint.body_a, &joint.body_b] {
                    if let Some(index) = self.sys.bodies.iter().position(|x| &x.id == name) {
                        if find(&mut parent, index) == root && !island.contains(&index) {
                            island.push(index);
                        }
                    }
                }
            }
            island.sort_by(|&a, &b| self.sys.bodies[a].id.cmp(&self.sys.bodies[b].id));
            islands.push(island);
        }
        islands.sort_by(|a, b| {
            let ka = a
                .first()
                .map(|&i| self.sys.bodies[i].id.as_str())
                .unwrap_or("");
            let kb = b
                .first()
                .map(|&i| self.sys.bodies[i].id.as_str())
                .unwrap_or("");
            ka.cmp(kb)
        });
        for (island_id, island) in islands.iter().enumerate() {
            for &i in island {
                self.bodies[i].island = island_id as u32;
            }
        }
        islands
    }

    fn solve_island(
        &self,
        island: &[usize],
        contacts: &[Contact],
        active: &[bool],
        iterations: u32,
        dt: f32,
    ) -> (Vec<usize>, Vec<BodyRt>, f32, Vec<f32>) {
        let mut states: Vec<BodyRt> = island.iter().map(|&i| self.bodies[i].clone()).collect();
        let index_map = |global: usize| island.iter().position(|&i| i == global);
        let island_contacts: Vec<&Contact> =
            contacts.iter().filter(|c| island.contains(&c.a)).collect();
        let mut max_pen = 0.0f32;
        let mut joint_corrections = vec![0.0f32; self.sys.joints.len()];
        for _ in 0..iterations {
            for contact in &island_contacts {
                let pen =
                    Self::solve_contact(&mut states, &self.sys.bodies, active, contact, &index_map);
                max_pen = max_pen.max(pen);
            }
            for j in 0..self.sys.joints.len() {
                let joint = &self.sys.joints[j];
                let in_island = self
                    .sys
                    .bodies
                    .iter()
                    .position(|b| b.id == joint.body_a)
                    .map(|a| island.contains(&a))
                    .unwrap_or(false);
                if in_island {
                    let c = self.solve_joint(&mut states, active, j, &index_map, dt);
                    joint_corrections[j] = joint_corrections[j].max(c);
                }
            }
        }
        (island.to_vec(), states, max_pen, joint_corrections)
    }

    /// Swept-sphere CCD against static planes/spheres/boxes.
    fn ccd_toi(&self, index: usize, step_vec: Vec3) -> Option<f32> {
        let def = &self.sys.bodies[index];
        let start = self.bodies[index].pos;
        let radius = def.collider.bounding_radius();
        if vlen(step_vec) < radius * 0.5 {
            return None;
        }
        let mut best: Option<f32> = None;
        for (j, other) in self.sys.bodies.iter().enumerate() {
            if j == index || other.kind == BodyKind::Dynamic {
                continue;
            }
            let toi = match shape_kind(&other.collider) {
                ShapeKind::Plane => {
                    let (n, offset) = plane_world(other, &self.bodies[j]);
                    let dist0 = vdot(n, start) - offset - radius;
                    let denom = vdot(n, step_vec);
                    if denom < -1e-9 && dist0 > 0.0 {
                        let t = dist0 / -denom;
                        if (0.0..=1.0).contains(&t) {
                            Some(t)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                ShapeKind::Sphere => {
                    let center = collider_center(other, &self.bodies[j]);
                    let r = radius + other.collider.bounding_radius();
                    swept_sphere_toi(start, step_vec, center, r)
                }
                ShapeKind::Box | ShapeKind::Capsule => {
                    let center = collider_center(other, &self.bodies[j]);
                    let he = vadd(
                        world_half_extents(other, &self.bodies[j]),
                        Vec3::new(radius, radius, radius),
                    );
                    swept_aabb_toi(start, step_vec, vsub(center, he), vadd(center, he))
                }
            };
            if let Some(t) = toi {
                best = Some(best.map(|b: f32| b.min(t)).unwrap_or(t));
            }
        }
        best.map(|t| (t - 0.001).clamp(0.0, 1.0))
    }

    fn check_triggers(&mut self, frame: u64) {
        for trigger in self.sys.triggers.clone() {
            for (i, def) in self.sys.bodies.iter().enumerate() {
                if def.kind != BodyKind::Dynamic {
                    continue;
                }
                let pos = self.bodies[i].pos;
                let inside = (pos.x - trigger.center.x).abs() <= trigger.half_extents.x
                    && (pos.y - trigger.center.y).abs() <= trigger.half_extents.y
                    && (pos.z - trigger.center.z).abs() <= trigger.half_extents.z;
                let key = (trigger.id.clone(), def.id.clone());
                let was = self.trigger_inside.contains(&key);
                if inside && !was {
                    self.trigger_inside.insert(key);
                    self.events.push(SimEvent {
                        frame,
                        kind: "trigger_enter".into(),
                        id: trigger.id.clone(),
                        body: def.id.clone(),
                        detail: if trigger.event.is_empty() {
                            format!("{} entered {}", def.id, trigger.id)
                        } else {
                            trigger.event.clone()
                        },
                    });
                    // Triggers wake sleeping bodies inside them.
                    self.bodies[i].sleeping = false;
                } else if !inside && was {
                    self.trigger_inside.remove(&key);
                    self.events.push(SimEvent {
                        frame,
                        kind: "trigger_exit".into(),
                        id: trigger.id.clone(),
                        body: def.id.clone(),
                        detail: format!("{} exited {}", def.id, trigger.id),
                    });
                }
            }
        }
    }
}

pub fn quat_from_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let half = angle * 0.5;
    let s = half.sin();
    quat_norm([axis.x * s, axis.y * s, axis.z * s, half.cos()])
}

fn swept_sphere_toi(start: Vec3, step: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let m = vsub(start, center);
    let a = vdot(step, step);
    if a < 1e-12 {
        return None;
    }
    let b = 2.0 * vdot(m, step);
    let c = vdot(m, m) - radius * radius;
    if c <= 0.0 {
        return None;
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / (2.0 * a);
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}

fn swept_aabb_toi(start: Vec3, step: Vec3, lo: Vec3, hi: Vec3) -> Option<f32> {
    let mut t_min = 0.0f32;
    let mut t_max = 1.0f32;
    for (s, d, l, h) in [
        (start.x, step.x, lo.x, hi.x),
        (start.y, step.y, lo.y, hi.y),
        (start.z, step.z, lo.z, hi.z),
    ] {
        if d.abs() < 1e-12 {
            if s < l || s > h {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (l - s) * inv;
            let mut t1 = (h - s) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return None;
            }
        }
    }
    Some(t_min)
}

impl Simulator {
    fn collide_point(&self, pos: Vec3, radius: f32) -> Vec3 {
        let mut p = pos;
        for (i, def) in self.sys.bodies.iter().enumerate() {
            if def.kind == BodyKind::Dynamic {
                continue;
            }
            match shape_kind(&def.collider) {
                ShapeKind::Plane => {
                    let (n, offset) = plane_world(def, &self.bodies[i]);
                    let dist = vdot(n, p) - offset - radius;
                    if dist < 0.0 {
                        p = vsub(p, vscale(n, dist));
                    }
                }
                ShapeKind::Sphere => {
                    let center = collider_center(def, &self.bodies[i]);
                    let r = radius + def.collider.bounding_radius();
                    let delta = vsub(p, center);
                    let dist = vlen(delta);
                    if dist < r && dist > 1e-9 {
                        p = vadd(center, vscale(delta, r / dist));
                    }
                }
                ShapeKind::Box | ShapeKind::Capsule => {
                    let center = collider_center(def, &self.bodies[i]);
                    let he = vadd(
                        world_half_extents(def, &self.bodies[i]),
                        Vec3::new(radius, radius, radius),
                    );
                    let d = vsub(p, center);
                    if d.x.abs() < he.x && d.y.abs() < he.y && d.z.abs() < he.z {
                        let pen = Vec3::new(he.x - d.x.abs(), he.y - d.y.abs(), he.z - d.z.abs());
                        if pen.x <= pen.y && pen.x <= pen.z {
                            p.x = center.x + he.x * d.x.signum();
                        } else if pen.y <= pen.z {
                            p.y = center.y + he.y * d.y.signum();
                        } else {
                            p.z = center.z + he.z * d.z.signum();
                        }
                    }
                }
            }
        }
        for terrain in &self.sys.terrains {
            let height = terrain.height_at(p.x, p.z) + radius;
            if p.y < height {
                p.y = height;
            }
        }
        p
    }

    fn step_cloth(&mut self, dt: f32) {
        for index in 0..self.sys.cloths.len() {
            let cloth = self.sys.cloths[index].clone();
            if self.time < self.frame_time(cloth.start_frame) - 1e-6 {
                continue;
            }
            let cols = cloth.cols as usize;
            let rows = cloth.rows as usize;
            let pins: BTreeSet<usize> = cloth
                .pins
                .iter()
                .map(|p| p[1] as usize * cols + p[0] as usize)
                .collect();
            let rt = &mut self.cloths[index];
            for i in 0..rt.points.len() {
                if pins.contains(&i) {
                    rt.prev[i] = rt.points[i];
                    continue;
                }
                let pos = rt.points[i];
                let vel = vscale(vsub(pos, rt.prev[i]), 1.0 - cloth.damping);
                let mut accel = self.sys.settings.gravity;
                for field in &self.sys.force_fields {
                    if field.affects_soft {
                        accel = vadd(
                            accel,
                            vscale(field.force_at(pos, self.time), cloth.wind_scale),
                        );
                    }
                }
                rt.prev[i] = pos;
                rt.points[i] = vadd(vadd(pos, vel), vscale(accel, dt * dt));
            }
            // Distance constraints (structural + shear).
            let mut constraints: Vec<(usize, usize, f32)> = Vec::new();
            for row in 0..rows {
                for col in 0..cols {
                    let i = row * cols + col;
                    if col + 1 < cols {
                        constraints.push((i, i + 1, cloth.spacing));
                    }
                    if row + 1 < rows {
                        constraints.push((i, i + cols, cloth.spacing));
                    }
                    if col + 1 < cols && row + 1 < rows {
                        let diag = cloth.spacing * std::f32::consts::SQRT_2;
                        constraints.push((i, i + cols + 1, diag));
                        constraints.push((i + 1, i + cols, diag));
                    }
                }
            }
            for _ in 0..cloth.iterations {
                for (a, b, rest) in &constraints {
                    let (a, b, rest) = (*a, *b, *rest);
                    let delta = vsub(self.cloths[index].points[b], self.cloths[index].points[a]);
                    let dist = vlen(delta).max(1e-9);
                    let diff = (dist - rest) / dist;
                    let wa = if pins.contains(&a) { 0.0 } else { 1.0 };
                    let wb = if pins.contains(&b) { 0.0 } else { 1.0 };
                    if wa + wb == 0.0 {
                        continue;
                    }
                    let correction = vscale(delta, diff / (wa + wb));
                    self.cloths[index].points[a] =
                        vadd(self.cloths[index].points[a], vscale(correction, wa));
                    self.cloths[index].points[b] =
                        vsub(self.cloths[index].points[b], vscale(correction, wb));
                }
                for i in 0..self.cloths[index].points.len() {
                    if !pins.contains(&i) {
                        let p = self.cloths[index].points[i];
                        self.cloths[index].points[i] = self.collide_point(p, 0.01);
                    }
                }
                if cloth.self_collision {
                    // Bounded min-distance pass via sorted pairs.
                    let min_dist = cloth.spacing * 0.6;
                    let points = self.cloths[index].points.clone();
                    for a in 0..points.len() {
                        for b in (a + 2)..points.len() {
                            let delta = vsub(points[b], points[a]);
                            let dist = vlen(delta);
                            if dist < min_dist && dist > 1e-9 {
                                let push = vscale(delta, (min_dist - dist) / dist * 0.5);
                                if !pins.contains(&a) {
                                    self.cloths[index].points[a] =
                                        vsub(self.cloths[index].points[a], push);
                                }
                                if !pins.contains(&b) {
                                    self.cloths[index].points[b] =
                                        vadd(self.cloths[index].points[b], push);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn step_hair(&mut self, dt: f32) {
        for index in 0..self.sys.hairs.len() {
            let hair = self.sys.hairs[index].clone();
            if self.time < self.frame_time(hair.start_frame) - 1e-6 {
                continue;
            }
            for chain_index in 0..self.hairs[index].chains.len() {
                let segments = hair.segments as usize;
                for i in 1..=segments {
                    let pos = self.hairs[index].chains[chain_index][i];
                    let vel = vscale(
                        vsub(pos, self.hairs[index].prev[chain_index][i]),
                        1.0 - hair.damping,
                    );
                    let mut accel = self.sys.settings.gravity;
                    for field in &self.sys.force_fields {
                        if field.affects_soft {
                            accel = vadd(accel, field.force_at(pos, self.time));
                        }
                    }
                    self.hairs[index].prev[chain_index][i] = pos;
                    self.hairs[index].chains[chain_index][i] =
                        vadd(vadd(pos, vel), vscale(accel, dt * dt));
                }
                for _ in 0..8 {
                    for i in 1..=segments {
                        let a = self.hairs[index].chains[chain_index][i - 1];
                        let b = self.hairs[index].chains[chain_index][i];
                        let delta = vsub(b, a);
                        let dist = vlen(delta).max(1e-9);
                        let target = vadd(a, vscale(delta, hair.segment_length / dist));
                        let blended = b.lerp(target, hair.stiffness.clamp(0.0, 1.0));
                        self.hairs[index].chains[chain_index][i] =
                            self.collide_point(blended, 0.01);
                    }
                }
            }
        }
    }

    fn step_soft(&mut self, dt: f32) {
        for index in 0..self.sys.soft_bodies.len() {
            let soft = self.sys.soft_bodies[index].clone();
            if self.time < self.frame_time(soft.start_frame) - 1e-6 {
                continue;
            }
            let rt = &mut self.softs[index];
            rt.vel = vadd(rt.vel, vscale(self.sys.settings.gravity, dt));
            rt.vel = vscale(rt.vel, (1.0 - soft.damping * dt).clamp(0.0, 1.0));
            rt.prev = rt.pos;
            rt.pos = vadd(rt.pos, vscale(rt.vel, dt));
            // Volume-preserving squash against ground contact:
            // penetration becomes squash, spring restores shape.
            let ground = self
                .sys
                .terrains
                .iter()
                .map(|t| t.height_at(rt.pos.x, rt.pos.z))
                .fold(0.0f32, f32::max);
            let floor = ground + soft.radius * (1.0 - rt.squash_amount * 0.55);
            if rt.pos.y < floor {
                let penetration = floor - rt.pos.y;
                rt.squash_amount =
                    (rt.squash_amount + penetration / soft.radius * soft.stiffness).clamp(0.0, 0.8);
                rt.pos.y = floor;
                if rt.vel.y < 0.0 {
                    rt.vel.y = -rt.vel.y * (1.0 - soft.stiffness) * 0.6;
                }
                rt.vel.x *= 0.92;
                rt.vel.z *= 0.92;
            } else {
                rt.squash_amount *= (1.0 - soft.stiffness * dt * 6.0).clamp(0.0, 1.0);
            }
            let pos = rt.pos;
            let collided = self.collide_point(pos, soft.radius * 0.7);
            self.softs[index].pos = collided;
        }
    }

    fn step_particles(&mut self, dt: f32) -> SimResult<()> {
        // Spawn (deterministic order: emitter order, then age).
        for index in 0..self.sys.emitters.len() {
            let emitter = self.sys.emitters[index].clone();
            if self.time < self.frame_time(emitter.start_frame) - 1e-6 {
                continue;
            }
            if emitter.duration_frames > 0 {
                let frame = (self.time * self.fps as f32).round() as u64;
                if frame >= emitter.start_frame + emitter.duration_frames {
                    continue;
                }
            }
            let mut spawn = 0u32;
            if emitter.burst > 0 && !self.emitter_burst_done[index] {
                self.emitter_burst_done[index] = true;
                spawn += emitter.burst;
            }
            self.emitter_acc[index] += emitter.rate * dt;
            let whole = self.emitter_acc[index].floor() as u32;
            self.emitter_acc[index] -= whole as f32;
            spawn += whole;
            for _ in 0..spawn {
                if self.particles.len() as u32 >= self.sys.settings.effective_particle_cap() {
                    return Err(SimError::Limit(format!(
                        "particle cap {} exceeded",
                        self.sys.settings.effective_particle_cap()
                    )));
                }
                let rng = &mut self.emitter_rng[index];
                let spread = emitter.spread_deg.to_radians();
                let dir = vnorm(vadd(
                    vnorm(emitter.direction),
                    vscale(rng.unit_vec(), spread.tan().max(0.0)),
                ));
                let speed = emitter.speed * rng.range(0.75, 1.25);
                let life = emitter.lifetime * rng.range(0.8, 1.2);
                self.particles.push(ParticleRt {
                    pos: emitter.position,
                    vel: vscale(dir, speed),
                    age: 0.0,
                    life,
                    emitter: index,
                });
            }
        }
        // Integrate + collide + age. Stable order preserved.
        let mut kept: Vec<ParticleRt> = Vec::with_capacity(self.particles.len());
        let drained = std::mem::take(&mut self.particles);
        for mut particle in drained {
            let emitter = self.sys.emitters[particle.emitter].clone();
            let emitter = &emitter;
            particle.age += dt;
            if particle.age >= particle.life {
                continue;
            }
            let mut accel = vscale(self.sys.settings.gravity, emitter.gravity_scale);
            for field in &self.sys.force_fields {
                if field.affects_soft {
                    accel = vadd(accel, field.force_at(particle.pos, self.time));
                }
            }
            particle.vel = vadd(particle.vel, vscale(accel, dt));
            particle.vel = vscale(particle.vel, (1.0 - emitter.drag * dt).clamp(0.0, 1.0));
            let prev = particle.pos;
            particle.pos = vadd(particle.pos, vscale(particle.vel, dt));
            if emitter.collide {
                let collided = self.collide_point(particle.pos, emitter.size);
                if collided != particle.pos {
                    // Reflect velocity about the correction axis.
                    let correction = vsub(collided, particle.pos);
                    let n = vnorm(correction);
                    if vlen(n) > 0.0 {
                        let vn = vdot(particle.vel, n);
                        if vn < 0.0 {
                            particle.vel =
                                vsub(particle.vel, vscale(n, vn * (1.0 + emitter.bounce)));
                            // Tangential friction.
                            let tangent = vsub(particle.vel, vscale(n, vdot(particle.vel, n)));
                            particle.vel = vsub(particle.vel, vscale(tangent, 0.25));
                        }
                    }
                    particle.pos = collided;
                }
                let _ = prev;
            }
            kept.push(particle);
        }
        self.particles = kept;
        Ok(())
    }

    fn snapshot_primitives(&self, frame: u64) -> Vec<SimPrimitive> {
        let mut out: Vec<SimPrimitive> = Vec::new();
        // Bodies without a target object draw as their collider.
        let ragdoll_bodies: BTreeSet<&str> = self
            .sys
            .ragdolls
            .iter()
            .flat_map(|r| r.bones.iter().map(|b| b.body.as_str()))
            .collect();
        for (i, def) in self.sys.bodies.iter().enumerate() {
            if def.target.is_some() || ragdoll_bodies.contains(def.id.as_str()) {
                continue;
            }
            if shape_kind(&def.collider) == ShapeKind::Plane {
                continue;
            }
            let rt = &self.bodies[i];
            let he = def.collider.half_extents();
            out.push(SimPrimitive {
                name: format!("sim-body:{}", def.id),
                kind: match shape_kind(&def.collider) {
                    ShapeKind::Sphere => SimPrimitiveKind::Sphere,
                    _ => SimPrimitiveKind::Cube,
                },
                position: collider_center(def, rt),
                rotation_euler_deg: quat_to_euler_deg(rt.quat),
                scale: vscale(he, 2.0),
                color: Color {
                    r: 0.55,
                    g: 0.6,
                    b: 0.7,
                    a: 1.0,
                },
                emissive: 0.0,
            });
        }
        // Ragdoll bone boxes, blended with animated pose.
        for ragdoll in &self.sys.ragdolls {
            let weight = ragdoll.weight_at(frame);
            // Bones draw at the animated pose outside the
            // simulated window (weight 0) unless a character
            // mesh carries the visual.
            if weight <= 0.01 && ragdoll.character.is_some() {
                continue;
            }
            for bone in &ragdoll.bones {
                if let Some(index) = self.sys.bodies.iter().position(|b| b.id == bone.body) {
                    let rt = &self.bodies[index];
                    let pos = bone.animated_position.lerp(rt.pos, weight);
                    let quat = quat_slerp(
                        quat_from_euler_deg(bone.animated_rotation_euler_deg),
                        rt.quat,
                        weight,
                    );
                    out.push(SimPrimitive {
                        name: format!("sim-ragdoll:{}:{}", ragdoll.id, bone.bone),
                        kind: SimPrimitiveKind::Cube,
                        position: pos,
                        rotation_euler_deg: quat_to_euler_deg(quat),
                        scale: bone.size,
                        color: bone.color,
                        emissive: 0.0,
                    });
                }
            }
        }
        // Cloth cells as oriented thin boxes.
        for (index, cloth) in self.sys.cloths.iter().enumerate() {
            let cols = cloth.cols as usize;
            let rows = cloth.rows as usize;
            let points = &self.cloths[index].points;
            for row in 0..rows.saturating_sub(1) {
                for col in 0..cols.saturating_sub(1) {
                    let a = points[row * cols + col];
                    let b = points[row * cols + col + 1];
                    let c = points[(row + 1) * cols + col];
                    let d = points[(row + 1) * cols + col + 1];
                    let center = vscale(vadd(vadd(a, b), vadd(c, d)), 0.25);
                    let u = vsub(b, a);
                    let v = vsub(c, a);
                    let normal = vnorm(vcross(u, v));
                    if vlen(normal) == 0.0 {
                        continue;
                    }
                    let x_axis = vnorm(u);
                    let y_axis = vnorm(vcross(normal, x_axis));
                    let quat = quat_from_basis(x_axis, y_axis, normal);
                    out.push(SimPrimitive {
                        name: format!("sim-cloth:{}:{col}:{row}", cloth.id),
                        kind: SimPrimitiveKind::Cube,
                        position: center,
                        rotation_euler_deg: quat_to_euler_deg(quat),
                        scale: Vec3::new(vlen(u) * 1.02, vlen(v) * 1.02, 0.012),
                        color: cloth.color,
                        emissive: 0.0,
                    });
                }
            }
        }
        // Hair segments.
        for (index, hair) in self.sys.hairs.iter().enumerate() {
            for (chain_index, chain) in self.hairs[index].chains.iter().enumerate() {
                for seg in 0..chain.len().saturating_sub(1) {
                    out.push(segment_primitive(
                        format!("sim-hair:{}:{chain_index}:{seg}", hair.id),
                        chain[seg],
                        chain[seg + 1],
                        0.016,
                        hair.color,
                    ));
                }
            }
        }
        // Soft bodies with squash-and-stretch.
        for (index, soft) in self.sys.soft_bodies.iter().enumerate() {
            if soft.target.is_some() {
                continue;
            }
            let rt = &self.softs[index];
            let squash = rt.squash_amount * soft.squash;
            let stretch = 1.0 + (1.0 - squash).recip().min(1.6) - 1.0;
            out.push(SimPrimitive {
                name: format!("sim-soft:{}", soft.id),
                kind: SimPrimitiveKind::Sphere,
                position: rt.pos,
                rotation_euler_deg: Vec3::ZERO,
                scale: Vec3::new(
                    soft.radius * 2.0 * stretch.sqrt(),
                    soft.radius * 2.0 * (1.0 - squash * 0.55),
                    soft.radius * 2.0 * stretch.sqrt(),
                ),
                color: soft.color,
                emissive: 0.0,
            });
        }
        // Particles (deterministic spawn order).
        for (n, particle) in self.particles.iter().enumerate() {
            let emitter = &self.sys.emitters[particle.emitter];
            let t = clampf(particle.age / particle.life.max(1e-6), 0.0, 1.0);
            let size = emitter.size + (emitter.end_size - emitter.size) * t;
            let color = Color {
                r: emitter.color.r + (emitter.end_color.r - emitter.color.r) * t,
                g: emitter.color.g + (emitter.end_color.g - emitter.color.g) * t,
                b: emitter.color.b + (emitter.end_color.b - emitter.color.b) * t,
                a: emitter.color.a + (emitter.end_color.a - emitter.color.a) * t,
            };
            out.push(SimPrimitive {
                name: format!("sim-particle:{}:{n}", emitter.id),
                kind: SimPrimitiveKind::Sphere,
                position: particle.pos,
                rotation_euler_deg: Vec3::ZERO,
                scale: Vec3::new(size * 2.0, size * 2.0, size * 2.0),
                color,
                emissive: emitter.emissive,
            });
        }
        // Debug overlay (RM-1479).
        if self.sys.settings.debug_overlay {
            for (i, def) in self.sys.bodies.iter().enumerate() {
                if shape_kind(&def.collider) == ShapeKind::Plane {
                    continue;
                }
                let rt = &self.bodies[i];
                let center = collider_center(def, rt);
                let he = def.collider.half_extents();
                let corners = box_corners(center, rt.quat, he);
                let edges = [
                    (0, 1),
                    (0, 2),
                    (0, 4),
                    (1, 3),
                    (1, 5),
                    (2, 3),
                    (2, 6),
                    (3, 7),
                    (4, 5),
                    (4, 6),
                    (5, 7),
                    (6, 7),
                ];
                for (e, (a, b)) in edges.iter().enumerate() {
                    out.push(segment_primitive(
                        format!("sim-debug-collider:{}:{e}", def.id),
                        corners[*a],
                        corners[*b],
                        0.008,
                        Color {
                            r: 0.1,
                            g: 0.9,
                            b: 0.9,
                            a: 1.0,
                        },
                    ));
                }
                if vlen(rt.vel) > 0.05 {
                    out.push(segment_primitive(
                        format!("sim-debug-velocity:{}", def.id),
                        rt.pos,
                        vadd(rt.pos, vscale(rt.vel, 0.25)),
                        0.012,
                        Color {
                            r: 0.2,
                            g: 1.0,
                            b: 0.2,
                            a: 1.0,
                        },
                    ));
                }
            }
            for (n, (point, _normal)) in self.last_contacts.iter().enumerate() {
                out.push(SimPrimitive {
                    name: format!("sim-debug-contact:{n}"),
                    kind: SimPrimitiveKind::Sphere,
                    position: *point,
                    rotation_euler_deg: Vec3::ZERO,
                    scale: Vec3::new(0.05, 0.05, 0.05),
                    color: Color {
                        r: 1.0,
                        g: 0.15,
                        b: 0.1,
                        a: 1.0,
                    },
                    emissive: 0.6,
                });
            }
            for field in &self.sys.force_fields {
                out.push(SimPrimitive {
                    name: format!("sim-debug-field:{}", field.id),
                    kind: SimPrimitiveKind::Sphere,
                    position: field.center,
                    rotation_euler_deg: Vec3::ZERO,
                    scale: Vec3::new(0.12, 0.12, 0.12),
                    color: Color {
                        r: 1.0,
                        g: 0.8,
                        b: 0.1,
                        a: 1.0,
                    },
                    emissive: 0.5,
                });
            }
        }
        out
    }

    fn snapshot(&self, frame: u64) -> SimEvaluation {
        let bodies: Vec<BodyState> = self
            .sys
            .bodies
            .iter()
            .zip(self.bodies.iter())
            .map(|(def, rt)| BodyState {
                id: def.id.clone(),
                target: def.target.clone(),
                position: rt.pos,
                rotation_euler_deg: quat_to_euler_deg(rt.quat),
                velocity: rt.vel,
                angular_velocity: rt.ang_vel,
                sleeping: rt.sleeping,
                island: rt.island,
            })
            .collect();
        let mut bodies = bodies;
        for (index, soft) in self.sys.soft_bodies.iter().enumerate() {
            bodies.push(BodyState {
                id: soft.id.clone(),
                target: soft.target.clone(),
                position: self.softs[index].pos,
                rotation_euler_deg: Vec3::ZERO,
                velocity: self.softs[index].vel,
                angular_velocity: Vec3::ZERO,
                sleeping: false,
                island: 0,
            });
        }
        let primitives = self.snapshot_primitives(frame);
        let hash = state_hash(&bodies, &primitives);
        SimEvaluation {
            frame,
            time: frame as f32 / self.fps as f32,
            bodies,
            primitives,
            events: self.events.clone(),
            metrics: self.last_metrics.clone(),
            hash,
            cache_key: self.sys.cache_key(),
        }
    }

    /// Advance to a project frame and snapshot, interpolating
    /// between fixed steps (RM-1457).
    pub fn evaluate_frame(&mut self, frame: u64) -> SimResult<SimEvaluation> {
        if !self.sys.settings.enabled || self.sys.is_empty() {
            return Ok(SimEvaluation {
                frame,
                time: frame as f32 / self.fps as f32,
                bodies: Vec::new(),
                primitives: Vec::new(),
                events: Vec::new(),
                metrics: SimMetrics::default(),
                hash: state_hash(&[], &[]),
                cache_key: self.sys.cache_key(),
            });
        }
        let target_time = frame as f32 / self.fps as f32;
        let timestep = self.sys.settings.timestep;
        let substeps = self.sys.settings.effective_substeps().max(1);
        let dt = timestep / substeps as f32;
        // Whole fixed steps covering the target time.
        let total_substeps = ((target_time / timestep).ceil() as u64) * substeps as u64;
        if total_substeps > self.sys.settings.limits.max_steps as u64 {
            return Err(SimError::Limit(format!(
                "{total_substeps} steps > max_steps {}",
                self.sys.settings.limits.max_steps
            )));
        }
        let mut previous: Option<SimEvaluation> = None;
        while self.substeps_done < total_substeps {
            if self.time + dt > target_time + 1e-6 && previous.is_none() {
                previous = Some(self.snapshot(frame));
            }
            self.step(dt)?;
        }
        let current = self.snapshot(frame);
        let alpha = if timestep > 0.0 {
            clampf((target_time - (self.time - timestep)) / timestep, 0.0, 1.0)
        } else {
            1.0
        };
        match previous {
            Some(prev) if alpha < 0.999 && prev.bodies.len() == current.bodies.len() => {
                Ok(interpolate_evaluations(prev, current, alpha, frame))
            }
            _ => Ok(current),
        }
    }
}

fn quat_from_basis(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    // Rotation matrix columns are the basis axes.
    let (m00, m10, m20) = (x.x, x.y, x.z);
    let (m01, m11, m21) = (y.x, y.y, y.z);
    let (m02, m12, m22) = (z.x, z.y, z.z);
    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        quat_norm([(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s])
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        quat_norm([0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s])
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        quat_norm([(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s])
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        quat_norm([(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s])
    }
}

fn segment_primitive(name: String, a: Vec3, b: Vec3, thickness: f32, color: Color) -> SimPrimitive {
    let dir = vsub(b, a);
    let length = vlen(dir).max(1e-6);
    let y_axis = vscale(dir, 1.0 / length);
    let helper = if y_axis.y.abs() < 0.9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let x_axis = vnorm(vcross(helper, y_axis));
    let z_axis = vnorm(vcross(x_axis, y_axis));
    let quat = quat_from_basis(x_axis, y_axis, z_axis);
    SimPrimitive {
        name,
        kind: SimPrimitiveKind::Cube,
        position: vscale(vadd(a, b), 0.5),
        rotation_euler_deg: quat_to_euler_deg(quat),
        scale: Vec3::new(thickness, length, thickness),
        color,
        emissive: 0.0,
    }
}

pub fn state_hash(bodies: &[BodyState], primitives: &[SimPrimitive]) -> String {
    let mut text = String::new();
    let mut sorted: Vec<&BodyState> = bodies.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    for body in sorted {
        text.push_str(&format!(
            "{}:{:x},{:x},{:x}:{:x},{:x},{:x}:{:x},{:x},{:x};",
            body.id,
            body.position.x.to_bits(),
            body.position.y.to_bits(),
            body.position.z.to_bits(),
            body.rotation_euler_deg.x.to_bits(),
            body.rotation_euler_deg.y.to_bits(),
            body.rotation_euler_deg.z.to_bits(),
            body.velocity.x.to_bits(),
            body.velocity.y.to_bits(),
            body.velocity.z.to_bits(),
        ));
    }
    for prim in primitives {
        text.push_str(&format!(
            "{}:{:x},{:x},{:x};",
            prim.name,
            prim.position.x.to_bits(),
            prim.position.y.to_bits(),
            prim.position.z.to_bits(),
        ));
    }
    sha256_hex(text.as_bytes())
}

fn interpolate_evaluations(
    prev: SimEvaluation,
    current: SimEvaluation,
    alpha: f32,
    frame: u64,
) -> SimEvaluation {
    let bodies = prev
        .bodies
        .iter()
        .zip(current.bodies.iter())
        .map(|(p, c)| BodyState {
            id: c.id.clone(),
            target: c.target.clone(),
            position: p.position.lerp(c.position, alpha),
            rotation_euler_deg: quat_to_euler_deg(quat_slerp(
                quat_from_euler_deg(p.rotation_euler_deg),
                quat_from_euler_deg(c.rotation_euler_deg),
                alpha,
            )),
            velocity: c.velocity,
            angular_velocity: c.angular_velocity,
            sleeping: c.sleeping,
            island: c.island,
        })
        .collect::<Vec<_>>();
    let primitives = if prev.primitives.len() == current.primitives.len() {
        prev.primitives
            .iter()
            .zip(current.primitives.iter())
            .map(|(p, c)| {
                let mut prim = c.clone();
                prim.position = p.position.lerp(c.position, alpha);
                prim
            })
            .collect::<Vec<_>>()
    } else {
        current.primitives.clone()
    };
    let hash = state_hash(&bodies, &primitives);
    SimEvaluation {
        frame,
        time: current.time,
        bodies,
        primitives,
        events: current.events,
        metrics: current.metrics,
        hash,
        cache_key: current.cache_key,
    }
}

// ----------------------------------------------------------------
// Public evaluation / cache / bake (RM-1476..1478, 1486/1487)
// ----------------------------------------------------------------

impl SimulationSystem {
    pub fn evaluate(&self, frame: u64, fps: u32) -> SimResult<SimEvaluation> {
        self.evaluate_workers(frame, fps, 1)
    }

    pub fn evaluate_workers(
        &self,
        frame: u64,
        fps: u32,
        workers: usize,
    ) -> SimResult<SimEvaluation> {
        let mut sim = Simulator::new(self.clone(), fps)?;
        sim.set_workers(workers);
        sim.evaluate_frame(frame)
    }

    /// Bake a cache by simulating incrementally frame by frame.
    pub fn bake_cache(&self, fps: u32, frames: u64) -> SimResult<SimCache> {
        self.preflight(frames, fps, "standard")?;
        let mut sim = Simulator::new(self.clone(), fps)?;
        let mut out = Vec::new();
        for frame in 0..=frames {
            let evaluation = sim.evaluate_frame(frame)?;
            out.push(SimCacheFrame {
                frame,
                bodies: evaluation.bodies,
                primitives: evaluation.primitives,
                events: evaluation.events,
                hash: evaluation.hash,
            });
        }
        Ok(SimCache {
            schema_version: SIM_SCHEMA_VERSION,
            key: self.cache_key(),
            fps,
            frames: out,
        })
    }

    /// Deterministic replay from cache (RM-1478): key must
    /// match the current definition or the cache is stale.
    pub fn replay_cache(&self, cache: &SimCache, frame: u64) -> SimResult<SimEvaluation> {
        let expected = self.cache_key();
        if cache.key != expected {
            return Err(SimError::CacheMismatch {
                expected,
                found: cache.key.clone(),
            });
        }
        let entry = cache
            .frames
            .iter()
            .find(|f| f.frame == frame)
            .ok_or_else(|| SimError::Validation(format!("cache has no frame {frame}")))?;
        Ok(SimEvaluation {
            frame,
            time: frame as f32 / cache.fps.max(1) as f32,
            bodies: entry.bodies.clone(),
            primitives: entry.primitives.clone(),
            events: entry.events.clone(),
            metrics: SimMetrics {
                bodies: entry.bodies.len() as u32,
                particles: entry
                    .primitives
                    .iter()
                    .filter(|p| p.name.starts_with("sim-particle:"))
                    .count() as u32,
                ..SimMetrics::default()
            },
            hash: entry.hash.clone(),
            cache_key: cache.key.clone(),
        })
    }

    /// Bake body motion to keyframe tracks (RM-1477).
    pub fn bake_keyframes(&self, fps: u32, frames: u64, stride: u64) -> SimResult<Vec<BakedTrack>> {
        let cache = self.bake_cache(fps, frames)?;
        let stride = stride.max(1);
        let mut tracks: Vec<BakedTrack> = self
            .bodies
            .iter()
            .map(|body| BakedTrack {
                body: body.id.clone(),
                target: body.target.clone(),
                keys: Vec::new(),
            })
            .collect();
        for entry in &cache.frames {
            if entry.frame % stride != 0 && entry.frame != frames {
                continue;
            }
            for state in &entry.bodies {
                if let Some(track) = tracks.iter_mut().find(|t| t.body == state.id) {
                    track
                        .keys
                        .push((entry.frame, state.position, state.rotation_euler_deg));
                }
            }
        }
        Ok(tracks)
    }

    /// Generate ragdoll bodies+joints from bone definitions
    /// (RM-1463): capsule per bone, ball joints between
    /// consecutive bones, authored animated pose for recovery.
    pub fn ragdoll_from_bones(
        id: &str,
        character: Option<String>,
        bones: Vec<RagdollBone>,
        start_frame: u64,
        recover_frame: u64,
    ) -> (Vec<RigidBody>, Vec<Joint>, Ragdoll) {
        let mut bodies = Vec::new();
        let mut joints = Vec::new();
        for (index, bone) in bones.iter().enumerate() {
            bodies.push(RigidBody {
                id: bone.body.clone(),
                kind: BodyKind::Dynamic,
                target: None,
                position: bone.animated_position,
                rotation_euler_deg: bone.animated_rotation_euler_deg,
                mass: 1.0,
                friction: 0.7,
                restitution: 0.05,
                collider: Collider::Capsule {
                    radius: bone.size.x.max(bone.size.z) * 0.5,
                    half_height: (bone.size.y * 0.5 - bone.size.x * 0.5).max(0.01),
                },
                start_frame,
                ..RigidBody::default()
            });
            if index > 0 {
                joints.push(Joint {
                    id: format!("{id}-joint-{index}"),
                    kind: JointKind::Ball,
                    body_a: bones[index - 1].body.clone(),
                    body_b: bone.body.clone(),
                    anchor_a: Vec3::new(0.0, -bones[index - 1].size.y * 0.5, 0.0),
                    anchor_b: Vec3::new(0.0, bone.size.y * 0.5, 0.0),
                    axis: default_axis(),
                    min_angle_deg: -60.0,
                    max_angle_deg: 60.0,
                    rest_length: 0.0,
                    stiffness: 0.9,
                    damping: 0.1,
                    break_force: 0.0,
                });
            }
        }
        (
            bodies,
            joints,
            Ragdoll {
                id: id.to_string(),
                character,
                bones,
                start_frame,
                recover_frame,
                recover_duration_frames: default_recover_duration(),
            },
        )
    }
}

impl crate::Project {
    /// Wave 15: deterministic simulation state at a frame.
    /// `None` when the project has no simulation system, so
    /// legacy projects render exactly as before.
    pub fn simulation_evaluation(&self, frame: u64) -> SimResult<Option<SimEvaluation>> {
        if self.simulation.is_empty() || !self.simulation.settings.enabled {
            return Ok(None);
        }
        Ok(Some(self.simulation.evaluate(frame, self.fps)?))
    }

    pub fn simulation_hash(&self) -> Option<String> {
        if self.simulation.is_empty() {
            None
        } else {
            Some(self.simulation.cache_key())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground() -> RigidBody {
        RigidBody {
            id: "ground".into(),
            kind: BodyKind::Static,
            friction: 0.8,
            collider: Collider::Plane {
                normal: Vec3::new(0.0, 1.0, 0.0),
                offset: 0.0,
            },
            ..RigidBody::default()
        }
    }
    fn ball(id: &str, pos: Vec3) -> RigidBody {
        RigidBody {
            id: id.into(),
            position: pos,
            restitution: 0.4,
            friction: 0.6,
            collider: Collider::Sphere { radius: 0.25 },
            ..RigidBody::default()
        }
    }
    fn crate_body(id: &str, pos: Vec3) -> RigidBody {
        RigidBody {
            id: id.into(),
            position: pos,
            friction: 0.8,
            collider: Collider::Box {
                half_extents: Vec3::new(0.25, 0.25, 0.25),
            },
            ..RigidBody::default()
        }
    }
    fn system(bodies: Vec<RigidBody>) -> SimulationSystem {
        SimulationSystem {
            bodies,
            ..SimulationSystem::default()
        }
    }

    #[test]
    fn ball_falls_and_rests_on_plane() {
        let sys = system(vec![ground(), ball("ball", Vec3::new(0.0, 1.5, 0.0))]);
        let eval = sys.evaluate(150, 30).unwrap();
        let state = eval.body_state("ball").unwrap();
        assert!(
            (state.position.y - 0.25).abs() < 0.03,
            "y={}",
            state.position.y
        );
        assert!(vlen(state.velocity) < 0.2, "vel={:?}", state.velocity);
    }

    #[test]
    fn crate_stack_is_stable() {
        let sys = system(vec![
            ground(),
            crate_body("c1", Vec3::new(0.0, 0.26, 0.0)),
            crate_body("c2", Vec3::new(0.02, 0.78, 0.0)),
            crate_body("c3", Vec3::new(-0.02, 1.3, 0.01)),
        ]);
        let eval = sys.evaluate(180, 30).unwrap();
        let trace: Vec<String> = [15u64, 30, 60, 120]
            .iter()
            .map(|frame| {
                let at = sys.evaluate(*frame, 30).unwrap();
                let pos: Vec<String> = ["c1", "c2", "c3"]
                    .iter()
                    .map(|id| {
                        let st = at.body_state(id).unwrap();
                        format!(
                            "{id}=({:.3},{:.3},{:.3})v{:.2}",
                            st.position.x,
                            st.position.y,
                            st.position.z,
                            vlen(st.velocity)
                        )
                    })
                    .collect();
                format!(
                    "f{frame} contacts={} pen={:.4} {}",
                    at.metrics.contacts,
                    at.metrics.max_penetration,
                    pos.join(" ")
                )
            })
            .collect();
        for (id, expected_y) in [("c1", 0.25), ("c2", 0.75), ("c3", 1.25)] {
            let state = eval.body_state(id).unwrap();
            assert!(
                (state.position.y - expected_y).abs() < 0.06,
                "{id} y={} expected {expected_y}; trace: {}",
                state.position.y,
                trace.join(" | ")
            );
            assert!(
                state.position.x.abs() < 0.25,
                "{id} drifted x={}",
                state.position.x
            );
        }
    }

    #[test]
    fn determinism_and_parallel_equality() {
        let mut sys = system(vec![
            ground(),
            crate_body("a1", Vec3::new(-1.0, 0.3, 0.0)),
            crate_body("a2", Vec3::new(-1.0, 0.85, 0.0)),
            ball("b1", Vec3::new(1.0, 1.2, 0.0)),
            ball("b2", Vec3::new(1.3, 1.8, 0.1)),
        ]);
        sys.emitters.push(ParticleEmitter {
            id: "sparks".into(),
            position: Vec3::new(0.0, 1.0, 0.0),
            burst: 40,
            rate: 30.0,
            seed: 7,
            ..ParticleEmitter::default()
        });
        let one = sys.evaluate(90, 30).unwrap();
        let two = sys.evaluate(90, 30).unwrap();
        assert_eq!(one.hash, two.hash);
        let parallel = sys.evaluate_workers(90, 30, 4).unwrap();
        assert_eq!(
            one.hash, parallel.hash,
            "parallel islands must equal sequential"
        );
        assert!(one.metrics.particles > 0);
    }

    #[test]
    fn cache_replay_byte_identical_and_stale_rejected() {
        let sys = system(vec![ground(), ball("ball", Vec3::new(0.0, 1.0, 0.0))]);
        let cache = sys.bake_cache(30, 60).unwrap();
        let replay = sys.replay_cache(&cache, 45).unwrap();
        let fresh = sys.evaluate(45, 30).unwrap();
        assert_eq!(replay.hash, fresh.hash);
        let mut changed = sys.clone();
        changed.settings.seed = 99;
        assert!(changed.replay_cache(&cache, 45).is_err());
    }

    #[test]
    fn joints_hold_and_break() {
        let mut sys = system(vec![
            ground(),
            ball("anchor", Vec3::new(0.0, 2.0, 0.0)),
            ball("weight", Vec3::new(0.8, 2.0, 0.0)),
        ]);
        sys.bodies[1].kind = BodyKind::Static;
        sys.joints.push(Joint {
            id: "rope".into(),
            kind: JointKind::Distance,
            body_a: "anchor".into(),
            body_b: "weight".into(),
            anchor_a: Vec3::ZERO,
            anchor_b: Vec3::ZERO,
            axis: default_axis(),
            min_angle_deg: 0.0,
            max_angle_deg: 0.0,
            rest_length: 0.8,
            stiffness: 1.0,
            damping: 0.0,
            break_force: 0.0,
        });
        let eval = sys.evaluate(120, 30).unwrap();
        let weight = eval.body_state("weight").unwrap();
        let dist = vlen(vsub(weight.position, Vec3::new(0.0, 2.0, 0.0)));
        assert!((dist - 0.8).abs() < 0.08, "pendulum dist {dist}");
        // Breakable joint with tiny threshold breaks + events.
        sys.joints[0].break_force = 0.001;
        let eval = sys.evaluate(60, 30).unwrap();
        assert!(eval.events.iter().any(|e| e.kind == "joint_break"));
    }

    #[test]
    fn cloth_drapes_and_particles_seeded() {
        let mut sys = system(vec![ground()]);
        sys.cloths.push(Cloth {
            id: "flag".into(),
            cols: 8,
            rows: 6,
            spacing: 0.12,
            origin: Vec3::new(0.0, 1.6, 0.0),
            pins: vec![[0, 0], [0, 5]],
            color: Color {
                r: 0.9,
                g: 0.3,
                b: 0.2,
                a: 1.0,
            },
            ..Cloth::default()
        });
        sys.force_fields.push(ForceField {
            id: "wind".into(),
            kind: ForceFieldKind::Wind,
            center: Vec3::ZERO,
            direction: Vec3::new(1.0, 0.0, 0.3),
            strength: 3.0,
            radius: 0.0,
            seed: 0,
            affects_soft: true,
        });
        let eval = sys.evaluate(90, 30).unwrap();
        let cloth_prims: Vec<_> = eval
            .primitives
            .iter()
            .filter(|p| p.name.starts_with("sim-cloth:"))
            .collect();
        assert_eq!(cloth_prims.len(), 7 * 5);
        let max_x = cloth_prims
            .iter()
            .map(|p| p.position.x)
            .fold(0.0f32, f32::max);
        assert!(max_x > 0.3, "wind should billow cloth, max_x={max_x}");
        let again = sys.evaluate(90, 30).unwrap();
        assert_eq!(eval.hash, again.hash);
    }

    #[test]
    fn ragdoll_falls_and_recovers() {
        let bones = vec![
            RagdollBone {
                body: "pelvis".into(),
                bone: "pelvis".into(),
                animated_position: Vec3::new(0.0, 0.95, 0.0),
                animated_rotation_euler_deg: Vec3::ZERO,
                size: Vec3::new(0.3, 0.25, 0.2),
                color: Color {
                    r: 0.3,
                    g: 0.4,
                    b: 0.9,
                    a: 1.0,
                },
            },
            RagdollBone {
                body: "torso".into(),
                bone: "torso".into(),
                animated_position: Vec3::new(0.0, 1.3, 0.0),
                animated_rotation_euler_deg: Vec3::ZERO,
                size: Vec3::new(0.34, 0.4, 0.22),
                color: Color {
                    r: 0.9,
                    g: 0.5,
                    b: 0.2,
                    a: 1.0,
                },
            },
            RagdollBone {
                body: "head".into(),
                bone: "head".into(),
                animated_position: Vec3::new(0.0, 1.68, 0.0),
                animated_rotation_euler_deg: Vec3::ZERO,
                size: Vec3::new(0.24, 0.28, 0.24),
                color: Color {
                    r: 0.95,
                    g: 0.8,
                    b: 0.6,
                    a: 1.0,
                },
            },
        ];
        let (bodies, joints, ragdoll) =
            SimulationSystem::ragdoll_from_bones("hero", None, bones, 10, 100);
        let mut all = vec![ground()];
        all.extend(bodies);
        // Push the ragdoll over at start.
        all[2].impulse = Vec3::new(1.6, 0.4, 0.0);
        let mut sys = system(all);
        sys.joints = joints;
        sys.ragdolls.push(ragdoll);
        let fallen = sys.evaluate(80, 30).unwrap();
        let head = fallen.body_state("head").unwrap();
        assert!(
            head.position.y < 1.2,
            "head should fall, y={}",
            head.position.y
        );
        let recovered = sys.evaluate(160, 30).unwrap();
        let head = recovered.body_state("head").unwrap();
        assert!(
            (head.position.y - 1.68).abs() < 0.05,
            "head should recover, y={}",
            head.position.y
        );
    }

    #[test]
    fn triggers_terrain_destruction_and_limits() {
        let mut sys = system(vec![
            ground(),
            ball("ball", Vec3::new(0.0, 2.0, 0.0)),
            crate_body("chunk1", Vec3::new(1.0, 0.26, 0.0)),
            crate_body("chunk2", Vec3::new(1.0, 0.78, 0.0)),
        ]);
        sys.triggers.push(TriggerVolume {
            id: "zone".into(),
            center: Vec3::new(0.0, 0.5, 0.0),
            half_extents: Vec3::new(0.6, 0.6, 0.6),
            event: "ball landed".into(),
        });
        sys.destruction.push(DestructionGroup {
            id: "wall".into(),
            chunks: vec!["chunk1".into(), "chunk2".into()],
            trigger_frame: 30,
            center: Vec3::new(1.0, 0.4, 0.0),
            impulse: 2.0,
            seed: 3,
        });
        sys.terrains.push(Terrain {
            id: "hill".into(),
            origin: Vec3::new(-2.0, 0.0, -2.0),
            cell_size: 0.5,
            cols: 3,
            rows: 3,
            heights: vec![0.0, 0.1, 0.0, 0.1, 0.4, 0.1, 0.0, 0.1, 0.0],
        });
        let eval = sys.evaluate(120, 30).unwrap();
        assert!(eval.events.iter().any(|e| e.kind == "trigger_enter"));
        assert!(eval.events.iter().any(|e| e.kind == "destruction"));
        let chunk = eval.body_state("chunk2").unwrap();
        assert!(
            (chunk.position.x - 1.0).abs() > 0.05 || chunk.position.y < 0.7,
            "chunk should move after fracture: {:?}",
            chunk.position
        );
        let query = sys.ground_query(-1.5, -1.5);
        assert!(query["height"].as_f64().unwrap() > 0.2);
        // Limits are typed errors.
        let mut limited = sys.clone();
        limited.settings.limits.max_bodies = 2;
        assert!(limited.preflight(60, 30, "standard").is_err());
        assert!(limited.preflight(60, 30, "low-resource").is_err());
    }

    #[test]
    fn ccd_stops_fast_ball_and_validation() {
        let mut fast = ball("fast", Vec3::new(0.0, 1.0, 0.0));
        fast.velocity = Vec3::new(0.0, -30.0, 0.0);
        fast.ccd = true;
        fast.restitution = 0.0;
        let sys = system(vec![ground(), fast]);
        let eval = sys.evaluate(30, 30).unwrap();
        let state = eval.body_state("fast").unwrap();
        assert!(
            state.position.y > 0.1,
            "CCD ball tunneled: y={}",
            state.position.y
        );
        let mut bad = system(vec![RigidBody {
            id: "x".into(),
            mass: -1.0,
            ..RigidBody::default()
        }]);
        assert!(!bad.validate().is_empty());
        bad.bodies[0].mass = 1.0;
        bad.joints.push(Joint {
            id: "j".into(),
            kind: JointKind::Ball,
            body_a: "x".into(),
            body_b: "ghost".into(),
            anchor_a: Vec3::ZERO,
            anchor_b: Vec3::ZERO,
            axis: default_axis(),
            min_angle_deg: 0.0,
            max_angle_deg: 0.0,
            rest_length: 0.0,
            stiffness: 1.0,
            damping: 0.0,
            break_force: 0.0,
        });
        assert!(bad.validate().iter().any(|p| p.contains("ghost")));
    }

    #[test]
    fn hair_soft_and_bake_keyframes() {
        let mut sys = system(vec![ground()]);
        sys.hairs.push(HairSystem {
            id: "mane".into(),
            roots: vec![Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.1, 1.5, 0.0)],
            color: Color {
                r: 0.2,
                g: 0.1,
                b: 0.05,
                a: 1.0,
            },
            ..HairSystem::default()
        });
        sys.soft_bodies.push(SoftBody {
            id: "jelly".into(),
            position: Vec3::new(0.8, 1.2, 0.0),
            color: Color {
                r: 0.3,
                g: 0.9,
                b: 0.5,
                a: 1.0,
            },
            ..SoftBody::default()
        });
        sys.bodies.push(ball("ball", Vec3::new(-0.8, 1.0, 0.0)));
        let eval = sys.evaluate(90, 30).unwrap();
        assert!(eval
            .primitives
            .iter()
            .any(|p| p.name.starts_with("sim-hair:")));
        let soft = eval
            .primitives
            .iter()
            .find(|p| p.name.starts_with("sim-soft:"))
            .unwrap();
        assert!(
            soft.position.y > 0.15 && soft.position.y < 0.6,
            "soft y={}",
            soft.position.y
        );
        let tracks = sys.bake_keyframes(30, 60, 10).unwrap();
        assert!(tracks.iter().any(|t| t.body == "ball" && t.keys.len() >= 6));
    }

    #[test]
    fn stress_dense_bodies_and_particles_stay_bounded() {
        // RM-1483: 120 dense bodies + 4000-particle burst stay
        // finite, deterministic and inside hard limits.
        let mut bodies = vec![ground()];
        for i in 0..120 {
            let x = (i % 12) as f32 * 0.55 - 3.0;
            let z = ((i / 12) % 5) as f32 * 0.55 - 1.1;
            let y = 0.3 + (i / 60) as f32 * 0.55;
            bodies.push(crate_body(&format!("stress-{i}"), Vec3::new(x, y, z)));
        }
        let mut sys = system(bodies);
        sys.settings.seed = 42;
        sys.emitters.push(ParticleEmitter {
            id: "stress-burst".into(),
            position: Vec3::new(0.0, 2.5, 0.0),
            burst: 4000,
            rate: 0.0,
            lifetime: 3.0,
            ..ParticleEmitter::default()
        });
        let eval = sys.evaluate(90, 30).unwrap();
        assert_eq!(eval.metrics.bodies, 121);
        assert!(eval.metrics.particles > 1000, "{:?}", eval.metrics);
        assert!(eval.metrics.kinetic_energy.is_finite());
        assert!(eval.metrics.max_penetration < 0.5, "{:?}", eval.metrics);
        for state in &eval.bodies {
            assert!(state.position.x.is_finite() && state.position.y.is_finite());
            assert!(state.position.y > -0.5, "{} tunneled", state.id);
        }
        let again = sys.evaluate_workers(90, 30, 4).unwrap();
        assert_eq!(eval.hash, again.hash);
    }

    #[test]
    fn quat_euler_roundtrip() {
        for euler in [
            Vec3::new(10.0, 20.0, 30.0),
            Vec3::new(-45.0, 0.0, 90.0),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(80.0, -30.0, 15.0),
        ] {
            let q = quat_from_euler_deg(euler);
            let back = quat_to_euler_deg(q);
            let q2 = quat_from_euler_deg(back);
            let dot = (q[0] * q2[0] + q[1] * q2[1] + q[2] * q2[2] + q[3] * q2[3]).abs();
            assert!(dot > 0.9999, "euler {euler:?} -> {back:?}");
        }
    }
}
