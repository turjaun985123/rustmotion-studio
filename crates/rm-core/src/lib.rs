//! Versioned project/scene model for RustMotion Studio.
//!
//! A project is a human-readable RON document (`project.ron`) that an
//! AI coding agent can author directly. This crate owns the schema,
//! loading, and validation; it has no rendering or GUI dependency, so
//! the same model drives the CLI today and the editor later.
#![forbid(unsafe_code)]

pub mod acting;
pub mod animation;
pub mod assets;
pub mod geometry;
pub mod governance;
pub mod materials;
pub mod render_graph;
pub mod rig;
pub mod sim;
pub mod three;
pub mod three_source;
pub mod video_import;
pub mod world;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod partial_finish;
pub mod partial_render;
pub mod partial_world;
pub mod perf_budgets;
pub mod perf_cache;
pub mod perf_kernels;
pub mod perf_schedule;
pub mod perf_stats;
pub mod proof_acceptance;
pub mod proof_ci;
pub mod proof_fuzz;
pub mod proof_golden;
pub mod proof_manifest;
pub mod proof_runbook;
pub mod proof_tests;
pub mod render_pack_camera;
pub mod render_pack_color;
pub mod render_pack_lighting;
pub mod render_pack_material;
pub mod render_pack_scene;
pub mod sim_pack_cache;
pub mod sim_pack_cloth;
pub mod sim_pack_particles;
pub mod sim_pack_ragdoll;
pub mod sim_pack_rigid;
pub mod sim_pack_validate;
pub mod trust_audit;
pub mod trust_governance;
pub mod trust_license;
pub mod trust_metrics;
pub mod trust_privacy;
pub mod trust_release;
pub mod trust_support;
pub mod verify_determinism;
pub mod verify_fuzz;
pub mod verify_preflight;
pub mod verify_provenance;
pub mod verify_taxonomy;

// Phase C wiring: execution models (docs/mega/c-exec-cells.md).
pub mod exec_perf;
pub mod exec_product;

// Phase D wiring: perf/golden hosts + deep dimension engines
// (docs/mega/d-perf-cells.md, docs/mega/d-deep-cells.md).
pub mod deep_catalog;
pub mod deep_conformance;
pub mod deep_extend;
pub mod deep_harden;
pub mod deep_runtime;
pub mod deep_schema;
pub mod host_bench;
pub mod host_golden;
pub mod host_perf_hooks;

// Fix phase Domain C wiring: write-all remaining-cell pack
// (docs/mega/w-c-cells.md, audit docs/mega/fix-c-audit.md).
pub mod write_c_catalog;
pub mod write_c_govern;
pub mod write_c_surfaces;

// Domain D fix wiring: write-all remaining-cell pack
// (docs/mega/w-d-cells.md, audit docs/mega/fix-d-audit.md).
pub mod write_d_d15_rigid;
pub mod write_d_d16_cloth;
pub mod write_d_d17_particles;
pub mod write_d_d18_sim_cache;
pub mod write_d_d20_validation;

// Domain H fix wiring: Trust/Ecosystem write-all pack
// (docs/mega/w-h-cells.md, audit docs/mega/fix-h-audit.md).
pub mod write_h_access;
pub mod write_h_business;
pub mod write_h_catalog;
pub mod write_h_docs;
pub mod write_h_ecosystem;
pub mod write_h_release;
pub mod write_h_security;
pub mod write_h_support;

pub use materials::{
    AlphaSemantics, AreaLight, AutoExposureSettings, BloomQuality, CompiledGraph, CubeLut,
    DebugView, DofSettings, EnvironmentPreset, EnvironmentSettings, FilterMode, FrameComparison,
    Grading, GraphNode, GraphNodeKind, IrInstruction, LensSettings, LightMixerEntry, LightProbe,
    LightUnitKind, LightUnits, LightingPreset, LutSettings, MaterialError, MaterialGraph,
    MaterialInstance, MaterialOverrides, MaterialPreset, MaterialResult, MaterialTextures,
    MotionBlurSettings, NamedMaterial, PostEffectKind, PostStackEntry, SamplerSettings,
    ShaderDiagnostic, ShaderVariantCache, ShaderVariantKey, ShadowSettings, SsaoSettings,
    SsrFallback, SsrSettings, TextureAsset, TextureColorSpace, TextureSlotKind, UvTransform,
    WrapMode, MATERIAL_SCHEMA_VERSION,
};
pub use world::{
    Aabb, BoundingSphere, ColliderKind, DebugVisualization, EvaluatedNode, InstanceData, LightKind,
    LodLevel, Mat4, NodeComponent, NodeKind, NodeQuery, NodeSource, PhysicsBodyKind, PickHit,
    PickOptions, PrefabDef, PrefabOverride, Ray, SceneNode, SceneSnapshot, SpatialIndex,
    WorldError, WorldEvaluation, WorldStats,
};

use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub use rm_animation::{AnimationSystem, LoopMode};
use rm_animation::{Easing, Keyframe, Track};
use serde::{Deserialize, Serialize};

/// Newest project format version this build writes/reads.
/// Version 2 adds characters, action clips, and camera tracks;
/// version 3 adds audio clips, dialogue, subtitles, overlay layers,
/// and transitions; version 4 adds multi-scene sequences, stable
/// entity UIDs, groups, and hashed asset references. Older projects
/// still load and render unchanged.
pub const CURRENT_FORMAT_VERSION: u32 = 4;

/// Oldest project format version this build reads.
pub const MIN_FORMAT_VERSION: u32 = 1;

/// File name expected inside a project directory.
pub const PROJECT_FILE_NAME: &str = "project.ron";

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const ONE: Vec3 = Vec3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn from_array(a: [f32; 3]) -> Self {
        Self::new(a[0], a[1], a[2])
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn scale(self, factor: f32) -> Vec3 {
        Vec3::new(self.x * factor, self.y * factor, self.z * factor)
    }

    pub fn lerp(self, other: Vec3, t: f32) -> Vec3 {
        self + (other - self).scale(t)
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;

    fn add(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

/// Linear-space RGBA color. The renderer stores into an sRGB target,
/// so values here are linear; see docs/ARCHITECTURE.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    #[serde(default = "one")]
    pub a: f32,
}

fn one() -> f32 {
    1.0
}

fn default_true() -> bool {
    true
}

fn uid_is_empty(uid: &str) -> bool {
    uid.is_empty()
}

/// Deterministic stable UID for an entity: same kind+seed always
/// yields the same UID, so migration is reproducible and references
/// survive renames/reorders once assigned and saved.
pub fn stable_uid(kind: &str, seed: &str) -> String {
    // FNV-1a 64 over kind + seed, then a SplitMix64 finalizer.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in kind.bytes().chain([0u8]).chain(seed.bytes()) {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut z = hash.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    format!("rm-{kind}-{z:016x}")
}

/// Lowercase hex SHA-256 of `bytes` (asset inventory hashes).
/// Shared so the editor bridge needs no hashing dependency of
/// its own.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    fn is_valid(self) -> bool {
        [self.r, self.g, self.b, self.a]
            .iter()
            .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::new(0.8, 0.8, 0.8, 1.0)
    }
}

/// Camera projection model (Wave 10, RM-1239): perspective is
/// the legacy default; orthographic matches Three.js
/// OrthographicCamera semantics (half-height + aspect).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CameraProjection {
    #[default]
    Perspective,
    Orthographic,
}

impl CameraProjection {
    pub fn parse(text: &str) -> Result<CameraProjection, String> {
        match text.to_ascii_lowercase().as_str() {
            "perspective" => Ok(CameraProjection::Perspective),
            "orthographic" | "ortho" => Ok(CameraProjection::Orthographic),
            other => Err(format!(
                "unknown camera projection '{other}' (expected perspective|orthographic)"
            )),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            CameraProjection::Perspective => "perspective",
            CameraProjection::Orthographic => "orthographic",
        }
    }
}

pub(crate) fn is_perspective(p: &CameraProjection) -> bool {
    *p == CameraProjection::Perspective
}
pub(crate) fn default_ortho_half_height() -> f32 {
    3.0
}
pub(crate) fn is_default_ortho_half_height(v: &f32) -> bool {
    *v == default_ortho_half_height()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub position: Vec3,
    pub look_at: Vec3,
    /// Vertical field of view in degrees.
    #[serde(default = "default_fov")]
    pub fov_degrees: f32,
    #[serde(default = "default_near")]
    pub near: f32,
    #[serde(default = "default_far")]
    pub far: f32,
    /// Wave 10: projection model (default perspective, legacy).
    #[serde(default, skip_serializing_if = "is_perspective")]
    pub projection: CameraProjection,
    /// Wave 10: orthographic half-height in world units.
    #[serde(
        default = "default_ortho_half_height",
        skip_serializing_if = "is_default_ortho_half_height"
    )]
    pub ortho_half_height: f32,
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

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(3.0, 2.0, 5.0),
            look_at: Vec3::ZERO,
            fov_degrees: default_fov(),
            near: default_near(),
            far: default_far(),
            projection: CameraProjection::Perspective,
            ortho_half_height: default_ortho_half_height(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectionalLight {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Light-mixer label/group/solo/mute (Wave 11, RM-1279).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solo: bool,
    /// Direction *toward* the light from the scene.
    pub direction: Vec3,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "one")]
    pub intensity: f32,
    /// Wave 3: directional shadow mapping (off by default so
    /// pre-Wave-3 projects render byte-identically).
    #[serde(default, skip_serializing_if = "is_false")]
    pub cast_shadow: bool,
    #[serde(
        default = "default_shadow_bias",
        skip_serializing_if = "is_default_shadow_bias"
    )]
    pub shadow_bias: f32,
    /// Half-extent (world units) of the orthographic shadow camera.
    #[serde(
        default = "default_shadow_extent",
        skip_serializing_if = "is_default_shadow_extent"
    )]
    pub shadow_extent: f32,
    /// Color temperature (Wave 11, RM-1273): when set, the
    /// renderer multiplies `color` by the Kelvin RGB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_temperature_kelvin: Option<f32>,
}
impl Default for DirectionalLight {
    fn default() -> Self {
        DirectionalLight {
            uid: String::new(),
            id: String::new(),
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            direction: Vec3::new(0.5, 1.0, 0.3),
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            intensity: 1.0,
            cast_shadow: false,
            shadow_bias: default_shadow_bias(),
            shadow_extent: default_shadow_extent(),
            color_temperature_kelvin: None,
        }
    }
}
fn is_false(v: &bool) -> bool {
    !*v
}
fn default_shadow_bias() -> f32 {
    0.0005
}
fn is_default_shadow_bias(v: &f32) -> bool {
    *v == default_shadow_bias()
}
fn default_shadow_extent() -> f32 {
    8.0
}
fn is_default_shadow_extent(v: &f32) -> bool {
    *v == default_shadow_extent()
}

/// Wave 3 point light: position, color, intensity, range
/// (distance at which contribution reaches zero; 0 = infinite
/// with inverse-square falloff only).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointLight {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    #[serde(default)]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solo: bool,
    pub position: Vec3,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "one")]
    pub intensity: f32,
    #[serde(default)]
    pub range: f32,
    /// Shadow flag (Wave 11): point shadow maps are not
    /// supported; setting this is a typed validation error.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cast_shadow: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_temperature_kelvin: Option<f32>,
}
impl Default for PointLight {
    fn default() -> Self {
        PointLight {
            uid: String::new(),
            id: String::new(),
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            position: Vec3::ZERO,
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            intensity: 1.0,
            range: 0.0,
            cast_shadow: false,
            color_temperature_kelvin: None,
        }
    }
}

/// Wave 3 spot light: cone around `direction` (direction the
/// light shines toward), angles in degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotLight {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    #[serde(default)]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solo: bool,
    pub position: Vec3,
    pub direction: Vec3,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "one")]
    pub intensity: f32,
    #[serde(default)]
    pub range: f32,
    #[serde(default = "default_inner_cone")]
    pub inner_cone_degrees: f32,
    #[serde(default = "default_outer_cone")]
    pub outer_cone_degrees: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub cast_shadow: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_temperature_kelvin: Option<f32>,
}
impl Default for SpotLight {
    fn default() -> Self {
        SpotLight {
            uid: String::new(),
            id: String::new(),
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            position: Vec3::ZERO,
            direction: Vec3::new(0.0, -1.0, 0.0),
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            intensity: 1.0,
            range: 0.0,
            inner_cone_degrees: default_inner_cone(),
            outer_cone_degrees: default_outer_cone(),
            cast_shadow: false,
            color_temperature_kelvin: None,
        }
    }
}
fn default_inner_cone() -> f32 {
    20.0
}
fn default_outer_cone() -> f32 {
    35.0
}

/// Wave 3 hemisphere ambient: sky color from above, ground
/// color from below, blended by the surface normal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HemisphereLight {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solo: bool,
    #[serde(default)]
    pub sky_color: Color,
    #[serde(default)]
    pub ground_color: Color,
    #[serde(default = "default_ambient_intensity")]
    pub intensity: f32,
}
impl Default for HemisphereLight {
    fn default() -> Self {
        HemisphereLight {
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            sky_color: Color::default(),
            ground_color: Color::default(),
            intensity: default_ambient_intensity(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmbientLight {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solo: bool,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "default_ambient_intensity")]
    pub intensity: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_temperature_kelvin: Option<f32>,
}

fn default_ambient_intensity() -> f32 {
    0.25
}

impl Default for AmbientLight {
    fn default() -> Self {
        Self {
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            color: Color::default(),
            intensity: default_ambient_intensity(),
            color_temperature_kelvin: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Lights {
    #[serde(default)]
    pub directional: Option<DirectionalLight>,
    #[serde(default)]
    pub ambient: AmbientLight,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point: Vec<PointLight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spot: Vec<SpotLight>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hemisphere: Option<HemisphereLight>,
    /// Rectangular area lights (Wave 11, RM-1272).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub area: Vec<AreaLight>,
    /// Intensity units (Wave 11, RM-1271): legacy default keeps
    /// existing projects byte-identical.
    #[serde(default, skip_serializing_if = "is_legacy_units")]
    pub units: LightUnits,
}
fn is_legacy_units(u: &LightUnits) -> bool {
    *u == LightUnits::Legacy
}

/// Primitive geometry kinds in the data model. Cube, plane, and
/// sphere are the legacy kinds; cylinder/cone/torus/capsule/
/// circle/ring arrived with the Three.js converter upgrade and
/// tessellate in `geometry::primitive_mesh_data` (unit bounds,
/// node scale carries real dimensions). Arbitrary geometry is
/// `NodeKind::CustomMesh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveKind {
    Cube,
    Plane,
    Sphere,
    Cylinder,
    Cone,
    Torus,
    Capsule,
    Circle,
    Ring,
}

impl PrimitiveKind {
    /// Lowercase script/authoring name (`add_node` geometry).
    pub fn as_str(&self) -> &'static str {
        match self {
            PrimitiveKind::Cube => "cube",
            PrimitiveKind::Plane => "plane",
            PrimitiveKind::Sphere => "sphere",
            PrimitiveKind::Cylinder => "cylinder",
            PrimitiveKind::Cone => "cone",
            PrimitiveKind::Torus => "torus",
            PrimitiveKind::Capsule => "capsule",
            PrimitiveKind::Circle => "circle",
            PrimitiveKind::Ring => "ring",
        }
    }

    pub fn parse(text: &str) -> Option<PrimitiveKind> {
        Some(match text.to_ascii_lowercase().as_str() {
            "cube" | "box" => PrimitiveKind::Cube,
            "plane" => PrimitiveKind::Plane,
            "sphere" => PrimitiveKind::Sphere,
            "cylinder" => PrimitiveKind::Cylinder,
            "cone" => PrimitiveKind::Cone,
            "torus" => PrimitiveKind::Torus,
            "capsule" => PrimitiveKind::Capsule,
            "circle" => PrimitiveKind::Circle,
            "ring" => PrimitiveKind::Ring,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    #[serde(default)]
    pub position: Vec3,
    /// Euler angles in degrees, applied X then Y then Z.
    #[serde(default)]
    pub rotation_euler_deg: Vec3,
    #[serde(default = "default_scale")]
    pub scale: Vec3,
}

fn default_scale() -> Vec3 {
    Vec3::ONE
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

/// Material alpha behavior (Wave 3). `Blend` draws in the
/// transparent pass, sorted back-to-front, depth-write off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MaterialAlphaMode {
    #[default]
    Opaque,
    Mask,
    Blend,
}

/// Versioned material schema (RM-0201, Wave 11 RM-1251):
/// schema v1 = Wave 3 metallic-roughness; v2 adds
/// clearcoat/sheen/anisotropy/transmission/subsurface/
/// iridescence, texture slots and the material graph. Every
/// v2 field defaults to the v1 behavior, so older files parse
/// and render unchanged. Shared by native, web, editor and
/// RMScript (same serde shape everywhere).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    /// Material schema version (1 = legacy, 2 = Wave 11).
    #[serde(default = "one_u32_schema", skip_serializing_if = "is_one_u32_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub base_color: Color,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub metallic: f32,
    #[serde(
        default = "default_roughness",
        skip_serializing_if = "is_default_roughness"
    )]
    pub roughness: f32,
    #[serde(default = "black_color", skip_serializing_if = "is_black")]
    pub emissive: Color,
    #[serde(default = "one", skip_serializing_if = "is_one_f32")]
    pub emissive_intensity: f32,
    #[serde(default, skip_serializing_if = "is_opaque")]
    pub alpha_mode: MaterialAlphaMode,
    #[serde(
        default = "default_alpha_cutoff",
        skip_serializing_if = "is_default_alpha_cutoff"
    )]
    pub alpha_cutoff: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub double_sided: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub cast_shadow: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub receive_shadow: bool,
    /// Wave 10 (RM-1224): premultiplied-alpha blending for
    /// `Blend` materials (src=One, dst=1-srcAlpha). The author
    /// supplies color already multiplied by alpha; see
    /// docs/RENDERING.md transparency rules.
    #[serde(default, skip_serializing_if = "is_false")]
    pub premultiplied: bool,
    /// Clearcoat layer (Wave 11, RM-1260): strength + roughness
    /// of a second GGX lobe over the base.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub clearcoat: f32,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub clearcoat_roughness: f32,
    /// Sheen (RM-1261): retroreflective fabric lobe.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub sheen: f32,
    #[serde(default = "white_color", skip_serializing_if = "is_white")]
    pub sheen_color: Color,
    /// Anisotropy (RM-1262): directional highlight stretch,
    /// rotation in degrees in tangent space.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub anisotropy: f32,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub anisotropy_rotation: f32,
    /// Transmission/refraction (RM-1263): glass. Requires PBR;
    /// metallic must be 0 (typed validation).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub transmission: f32,
    #[serde(default = "default_ior", skip_serializing_if = "is_default_ior")]
    pub ior: f32,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub thickness: f32,
    #[serde(default = "white_color", skip_serializing_if = "is_white")]
    pub attenuation_color: Color,
    /// Subsurface/translucency approximation (RM-1264):
    /// wrap lighting + back-scatter tint.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub subsurface: f32,
    #[serde(default = "white_color", skip_serializing_if = "is_white")]
    pub subsurface_color: Color,
    /// Iridescence/thin-film (RM-1265): view-angle hue shift,
    /// deterministic (no sampling noise).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub iridescence: f32,
    /// Normal-map strength (RM-1258).
    #[serde(default = "one", skip_serializing_if = "is_one_f32")]
    pub normal_scale: f32,
    /// Occlusion-map strength (RM-1259).
    #[serde(default = "one", skip_serializing_if = "is_one_f32")]
    pub ao_strength: f32,
    /// Texture slot references into the project texture
    /// registry (RM-1254).
    #[serde(default, skip_serializing_if = "MaterialTextures::is_empty")]
    pub textures: MaterialTextures,
    /// Node material graph (RM-1268); constant graphs evaluate
    /// to parameters, texture graphs compile to IR/WGSL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph: Option<Box<MaterialGraph>>,
}
fn one_u32_schema() -> u32 {
    1
}
fn is_one_u32_schema(v: &u32) -> bool {
    *v == 1
}
fn is_one_f32(v: &f32) -> bool {
    *v == 1.0
}
fn white_color() -> Color {
    Color::new(1.0, 1.0, 1.0, 1.0)
}
fn is_white(c: &Color) -> bool {
    c.r == 1.0 && c.g == 1.0 && c.b == 1.0
}
fn default_ior() -> f32 {
    1.5
}
fn is_default_ior(v: &f32) -> bool {
    *v == default_ior()
}
fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}
fn default_roughness() -> f32 {
    0.85
}
fn is_default_roughness(v: &f32) -> bool {
    *v == default_roughness()
}
fn black_color() -> Color {
    Color::new(0.0, 0.0, 0.0, 1.0)
}
fn is_black(c: &Color) -> bool {
    c.r == 0.0 && c.g == 0.0 && c.b == 0.0
}
fn is_opaque(m: &MaterialAlphaMode) -> bool {
    *m == MaterialAlphaMode::Opaque
}
fn default_alpha_cutoff() -> f32 {
    0.5
}
fn is_default_alpha_cutoff(v: &f32) -> bool {
    *v == default_alpha_cutoff()
}
fn is_true(v: &bool) -> bool {
    *v
}
impl Default for Material {
    fn default() -> Self {
        Material {
            schema_version: 1,
            base_color: Color::default(),
            metallic: 0.0,
            roughness: default_roughness(),
            emissive: black_color(),
            emissive_intensity: 1.0,
            alpha_mode: MaterialAlphaMode::Opaque,
            alpha_cutoff: default_alpha_cutoff(),
            double_sided: false,
            cast_shadow: true,
            receive_shadow: true,
            premultiplied: false,
            clearcoat: 0.0,
            clearcoat_roughness: 0.0,
            sheen: 0.0,
            sheen_color: white_color(),
            anisotropy: 0.0,
            anisotropy_rotation: 0.0,
            transmission: 0.0,
            ior: default_ior(),
            thickness: 0.0,
            attenuation_color: white_color(),
            subsurface: 0.0,
            subsurface_color: white_color(),
            iridescence: 0.0,
            normal_scale: 1.0,
            ao_strength: 1.0,
            textures: MaterialTextures::default(),
            graph: None,
        }
    }
}
impl Material {
    /// True when any Wave 11 shading feature is active (forces
    /// the advanced/PBR path; legacy materials stay legacy).
    pub fn advanced_features(&self) -> bool {
        self.clearcoat > 0.0
            || self.sheen > 0.0
            || self.anisotropy > 0.0
            || self.transmission > 0.0
            || self.subsurface > 0.0
            || self.iridescence > 0.0
            || !self.textures.is_empty()
            || self.graph.is_some()
    }
}

/// Fog model (Wave 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FogMode {
    #[default]
    Linear,
    Exponential,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fog {
    #[serde(default)]
    pub mode: FogMode,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "default_fog_near")]
    pub near: f32,
    #[serde(default = "default_fog_far")]
    pub far: f32,
    #[serde(default = "default_fog_density")]
    pub density: f32,
}
fn default_fog_near() -> f32 {
    8.0
}
fn default_fog_far() -> f32 {
    40.0
}
fn default_fog_density() -> f32 {
    0.03
}
impl Default for Fog {
    fn default() -> Self {
        Fog {
            mode: FogMode::Linear,
            color: Color::new(0.5, 0.6, 0.7, 1.0),
            near: default_fog_near(),
            far: default_fog_far(),
            density: default_fog_density(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ToneMapping {
    #[default]
    None,
    Aces,
    Reinhard,
}
impl ToneMapping {
    pub fn parse(text: &str) -> Result<ToneMapping, String> {
        match text.to_ascii_lowercase().as_str() {
            "none" => Ok(ToneMapping::None),
            "aces" => Ok(ToneMapping::Aces),
            "reinhard" => Ok(ToneMapping::Reinhard),
            other => Err(format!(
                "unknown tone mapping '{other}' (expected none|aces|reinhard)"
            )),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            ToneMapping::None => "none",
            ToneMapping::Aces => "aces",
            ToneMapping::Reinhard => "reinhard",
        }
    }
}

/// Render quality profile (Wave 3): preview/standard/film map
/// to resolution scale, shadow-map size, MSAA samples, and
/// whether post-processing runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RenderProfile {
    Preview,
    #[default]
    Standard,
    Film,
}
impl RenderProfile {
    pub fn parse(text: &str) -> Result<RenderProfile, String> {
        match text.to_ascii_lowercase().as_str() {
            "preview" => Ok(RenderProfile::Preview),
            "standard" => Ok(RenderProfile::Standard),
            "film" => Ok(RenderProfile::Film),
            other => Err(format!(
                "unknown render profile '{other}' (expected preview|standard|film)"
            )),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            RenderProfile::Preview => "preview",
            RenderProfile::Standard => "standard",
            RenderProfile::Film => "film",
        }
    }
    pub fn resolution_scale(&self) -> f32 {
        match self {
            RenderProfile::Preview => 0.5,
            _ => 1.0,
        }
    }
    pub fn shadow_map_size(&self) -> u32 {
        match self {
            RenderProfile::Preview => 512,
            RenderProfile::Standard => 1024,
            RenderProfile::Film => 2048,
        }
    }
    pub fn msaa_samples(&self) -> u32 {
        match self {
            RenderProfile::Film => 4,
            _ => 1,
        }
    }
    pub fn post_enabled(&self) -> bool {
        !matches!(self, RenderProfile::Preview)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BloomSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    #[serde(default = "default_bloom_threshold")]
    pub threshold: f32,
    #[serde(default = "default_bloom_intensity")]
    pub intensity: f32,
    /// Blur radius in half-resolution texels (1..=8).
    #[serde(default = "default_bloom_radius")]
    pub radius: f32,
    /// Quality tier (Wave 11, RM-1284): blur iterations and
    /// downsample divisor. Medium = Wave 3 chain.
    #[serde(default, skip_serializing_if = "is_medium_bloom")]
    pub quality: BloomQuality,
}
fn is_medium_bloom(q: &BloomQuality) -> bool {
    *q == BloomQuality::Medium
}
fn default_bloom_threshold() -> f32 {
    0.8
}
fn default_bloom_intensity() -> f32 {
    0.6
}
fn default_bloom_radius() -> f32 {
    3.0
}
impl Default for BloomSettings {
    fn default() -> Self {
        BloomSettings {
            enabled: false,
            threshold: default_bloom_threshold(),
            intensity: default_bloom_intensity(),
            radius: default_bloom_radius(),
            quality: BloomQuality::Medium,
        }
    }
}

/// Project/scene look (Wave 3): PBR toggle, tone mapping,
/// exposure, lift/gamma/gain + saturation/contrast grading,
/// bloom, vignette, fog, render profile. Defaults reproduce
/// the pre-Wave-3 legacy image exactly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub pbr_enabled: bool,
    #[serde(default)]
    pub tone_mapping: ToneMapping,
    #[serde(default = "one")]
    pub exposure: f32,
    #[serde(default = "one")]
    pub saturation: f32,
    #[serde(default = "one")]
    pub contrast: f32,
    #[serde(default)]
    pub lift: Vec3,
    #[serde(default = "default_gamma")]
    pub gamma: Vec3,
    #[serde(default = "default_gamma")]
    pub gain: Vec3,
    #[serde(default)]
    pub bloom: BloomSettings,
    #[serde(default)]
    pub vignette: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fog: Option<Fog>,
    #[serde(default)]
    pub render_profile: RenderProfile,
    /// Wave 10: explicit MSAA samples (0 = render profile's,
    /// else 1/2/4/8 with limit-aware fallback to the tier max).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub msaa_samples: u32,
    /// Wave 10: directional shadow cascades (1..=4, default 1 =
    /// legacy single shadow map).
    #[serde(default = "one_u32", skip_serializing_if = "is_one_u32")]
    pub shadow_cascades: u32,
    /// Wave 10: distance culling radius in world units
    /// (0 = disabled).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub culling_distance: f32,
    /// Wave 10: depth-of-field blur amount 0..=1 (post graph
    /// node; blur-mix approximation, see docs).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub depth_of_field: f32,
    /// Wave 10: motion-blur smear amount 0..=1 (post graph
    /// node; directional approximation, see docs).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub motion_blur: f32,
    /// Wave 11 image-based lighting (RM-1274): procedural
    /// preset or equirect map, rotation/intensity controls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<EnvironmentSettings>,
    /// Wave 11 grading temperature -1..=1 (RM-1282).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub temperature: f32,
    /// Wave 11 grading tint -1..=1 (RM-1282).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub tint: f32,
    /// Wave 11 tone-mapping white point (RM-1281);
    /// 0 = operator default (legacy curves).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub white_point: f32,
    /// Wave 11 highlight rolloff 0..=2 (RM-1281).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub highlight_rolloff: f32,
    /// Wave 11 auto-exposure with lock (RM-1280).
    #[serde(default)]
    pub auto_exposure: AutoExposureSettings,
    /// Wave 11 LUT import (RM-1283).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lut: Option<LutSettings>,
    /// Wave 11 depth-based depth of field (RM-1285). When
    /// enabled it supersedes the legacy `depth_of_field` mix.
    #[serde(default)]
    pub dof: DofSettings,
    /// Wave 11 velocity motion blur (RM-1286). When enabled it
    /// supersedes the legacy `motion_blur` smear.
    #[serde(default)]
    pub motion_blur_settings: MotionBlurSettings,
    /// Wave 11 SSAO (RM-1287).
    #[serde(default)]
    pub ssao: SsaoSettings,
    /// Wave 11 SSR (RM-1288).
    #[serde(default)]
    pub ssr: SsrSettings,
    /// Wave 11 lens effects (RM-1289).
    #[serde(default)]
    pub lens: LensSettings,
    /// Wave 11 shadow quality controls (RM-1276/RM-1278).
    #[serde(default)]
    pub shadow: ShadowSettings,
    /// Wave 11 compositor stack (RM-1290); empty = canonical.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub post_stack: Vec<PostStackEntry>,
    /// Wave 11 debug view (RM-1295).
    #[serde(default, skip_serializing_if = "is_no_debug_view")]
    pub debug_view: DebugView,
    /// Wave 11 baked light probes (RM-1275); first probe's SH
    /// is used when no environment is set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub light_probes: Vec<LightProbe>,
}
fn is_no_debug_view(v: &DebugView) -> bool {
    *v == DebugView::None
}
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}
fn one_u32() -> u32 {
    1
}
fn is_one_u32(v: &u32) -> bool {
    *v == 1
}
fn default_gamma() -> Vec3 {
    Vec3::ONE
}
impl Default for LookSettings {
    fn default() -> Self {
        LookSettings {
            pbr_enabled: false,
            tone_mapping: ToneMapping::None,
            exposure: 1.0,
            saturation: 1.0,
            contrast: 1.0,
            lift: Vec3::ZERO,
            gamma: Vec3::ONE,
            gain: Vec3::ONE,
            bloom: BloomSettings::default(),
            vignette: 0.0,
            fog: None,
            render_profile: RenderProfile::Standard,
            msaa_samples: 0,
            shadow_cascades: 1,
            culling_distance: 0.0,
            depth_of_field: 0.0,
            motion_blur: 0.0,
            environment: None,
            temperature: 0.0,
            tint: 0.0,
            white_point: 0.0,
            highlight_rolloff: 0.0,
            auto_exposure: AutoExposureSettings::default(),
            lut: None,
            dof: DofSettings::default(),
            motion_blur_settings: MotionBlurSettings::default(),
            ssao: SsaoSettings::default(),
            ssr: SsrSettings::default(),
            lens: LensSettings::default(),
            shadow: ShadowSettings::default(),
            post_stack: Vec::new(),
            debug_view: DebugView::None,
            light_probes: Vec::new(),
        }
    }
}
impl LookSettings {
    /// True when any Wave 3 advanced path is requested; false
    /// keeps the exact legacy pipeline (golden-stable).
    pub fn advanced(&self, lights: &Lights) -> bool {
        self.pbr_enabled
            || self.tone_mapping != ToneMapping::None
            || self.exposure != 1.0
            || self.saturation != 1.0
            || self.contrast != 1.0
            || self.lift != Vec3::ZERO
            || self.gamma != Vec3::ONE
            || self.gain != Vec3::ONE
            || self.bloom.enabled
            || self.vignette != 0.0
            || self.fog.is_some()
            || !lights.point.is_empty()
            || !lights.spot.is_empty()
            || lights.hemisphere.is_some()
            || lights.directional.as_ref().is_some_and(|d| d.cast_shadow)
            || self.msaa_samples > 1
            || self.shadow_cascades > 1
            || self.culling_distance > 0.0
            || self.depth_of_field > 0.0
            || self.motion_blur > 0.0
            || self.environment.is_some()
            || self.temperature != 0.0
            || self.tint != 0.0
            || self.white_point != 0.0
            || self.highlight_rolloff != 0.0
            || self.auto_exposure.enabled
            || self.lut.is_some()
            || self.dof.enabled
            || self.motion_blur_settings.enabled
            || self.ssao.enabled
            || self.ssr.enabled
            || !self.lens.is_identity()
            || self.shadow.contact_strength > 0.0
            || self.debug_view != DebugView::None
            || !self.light_probes.is_empty()
            || !lights.area.is_empty()
            || lights.units != LightUnits::Legacy
    }

    /// Effective MSAA samples before limit-aware fallback:
    /// explicit look value wins over the render profile.
    pub fn effective_msaa_samples(&self) -> u32 {
        if self.msaa_samples > 0 {
            self.msaa_samples
        } else {
            self.render_profile.msaa_samples()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneObject {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    /// Scene-graph parent group id (format v4+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub locked: bool,
    pub kind: PrimitiveKind,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default)]
    pub material: Material,
    /// Material instance reference (Wave 11, RM-1253): when
    /// set, the resolved instance material replaces `material`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material_instance: Option<String>,
}

/// Object property an animation track drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimatedProperty {
    Position,
    RotationEulerDeg,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3Keyframe {
    /// Time in seconds.
    pub time: f64,
    pub value: Vec3,
    #[serde(default)]
    pub easing: Easing,
}

/// A keyframed track bound to one object's property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimationTrack {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    /// Id of the target object.
    pub target: String,
    pub property: AnimatedProperty,
    #[serde(default)]
    pub loop_mode: LoopMode,
    pub keys: Vec<Vec3Keyframe>,
}

impl AnimationTrack {
    /// Convert to the evaluator's track type.
    pub fn to_track(&self) -> Track<[f32; 3]> {
        Track::new(
            self.keys
                .iter()
                .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
                .collect(),
            self.loop_mode,
        )
    }
}

/// One scalar keyframe (used for camera fov tracks).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScalarKeyframe {
    /// Time in seconds.
    pub time: f64,
    pub value: f32,
    #[serde(default)]
    pub easing: Easing,
}

/// An imported character (glTF/GLB asset) placed in the scene.
/// Format version 2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub locked: bool,
    /// Asset path relative to the project directory, e.g.
    /// `assets/Fox.glb`. Absolute paths and `..` traversal are
    /// rejected so projects stay portable.
    pub asset: String,
    #[serde(default)]
    pub transform: Transform,
    /// When true, animation root translation is applied as-is.
    /// When false (default), horizontal (XZ) root motion is stripped
    /// so the character animates in place at its placement; vertical
    /// bob is kept either way.
    #[serde(default)]
    pub root_motion: bool,
}

fn default_action_loop() -> LoopMode {
    LoopMode::Loop
}

/// One character action on the timeline: a named animation clip from
/// the character's asset, placed at an exact frame. Format v2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionClip {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    /// Id of the character this action drives.
    pub character: String,
    /// Animation clip name inside the character's GLB asset.
    pub clip: String,
    pub start_frame: u64,
    pub duration_frames: u64,
    /// Playback speed multiplier (1.0 = authored speed).
    #[serde(default = "one")]
    pub speed: f32,
    /// Crossfade length in frames at the start of this action,
    /// blending from the previous action's pose (or the rest pose
    /// for the first action). Overlapping the previous action is
    /// allowed only when the blend covers the overlap.
    #[serde(default)]
    pub blend_in_frames: u64,
    #[serde(default = "default_action_loop")]
    pub loop_mode: LoopMode,
}

impl ActionClip {
    /// First frame after this action ends.
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
}

/// Deterministic seeded camera shake. The offset is a pure function
/// of frame + seed (value noise), so chunked rendering matches.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraShake {
    /// Peak offset in world units.
    pub amplitude: f32,
    /// Noise cells per second.
    pub frequency_hz: f32,
    #[serde(default)]
    pub seed: u64,
}

/// How the camera moves. Presets are data, evaluated by exact frame.
/// Angles are degrees; orbit angle 0 places the camera on +Z from
/// the center, increasing angle moves it toward +X.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CameraMotion {
    /// Keyframed position / look-at / fov tracks. Empty key lists
    /// keep the project's static camera values.
    Keyframed {
        #[serde(default)]
        position_keys: Vec<Vec3Keyframe>,
        #[serde(default)]
        look_at_keys: Vec<Vec3Keyframe>,
        #[serde(default)]
        fov_keys: Vec<ScalarKeyframe>,
    },
    /// Orbit around a center (or a named target), optionally
    /// pushing in / pulling back via radius and height change.
    Orbit {
        center: Vec3,
        /// Object/character id to orbit and look at; overrides center.
        #[serde(default)]
        look_target: Option<String>,
        radius_start: f32,
        #[serde(default)]
        radius_end: Option<f32>,
        /// Camera height above the center.
        height_start: f32,
        #[serde(default)]
        height_end: Option<f32>,
        angle_start_deg: f32,
        angle_end_deg: f32,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Move from one position to another looking at a fixed point
    /// or target: push-in when `to` is closer, pull-back when
    /// farther, establishing shot when both are wide.
    Dolly {
        from: Vec3,
        to: Vec3,
        look_at: Vec3,
        #[serde(default)]
        look_target: Option<String>,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Follow a target object/character at a fixed offset.
    /// `smoothing` is responsiveness per second: 0 = rigid lock;
    /// higher = tighter. Smoothing is integrated frame-by-frame
    /// from frame 0, so any frame evaluates identically regardless
    /// of render order (cost is O(frame), documented).
    Follow {
        target: String,
        offset: Vec3,
        #[serde(default)]
        smoothing: f32,
        #[serde(default)]
        look_offset: Vec3,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Tracking shot: camera travels from `from` to `to` while
    /// looking at a moving target.
    Tracking {
        from: Vec3,
        to: Vec3,
        target: String,
        #[serde(default)]
        look_offset: Vec3,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
}

/// The camera track: one motion over a frame range, plus shake.
/// Progress is clamped outside the range, so frames before
/// `start_frame` hold the opening framing and frames after the end
/// hold the closing framing. Format v2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraTrack {
    #[serde(default)]
    pub start_frame: u64,
    /// Defaults to the project duration.
    #[serde(default)]
    pub duration_frames: Option<u64>,
    pub motion: CameraMotion,
    #[serde(default)]
    pub shake: Option<CameraShake>,
}

/// sRGB color for 2D overlay work (subtitles, layers, transitions).
/// Unlike [`Color`] (linear, for the 3D renderer), overlay drawing
/// happens on the final sRGB frame, so values are display bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SrgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    #[serde(default = "alpha_opaque")]
    pub a: u8,
}

fn alpha_opaque() -> u8 {
    255
}

impl SrgbColor {
    pub const WHITE: SrgbColor = SrgbColor {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    pub const BLACK: SrgbColor = SrgbColor {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

impl Default for SrgbColor {
    fn default() -> Self {
        SrgbColor::WHITE
    }
}

/// 2D point/size in normalized frame coordinates (0..=1 across the
/// frame), so overlay layout is resolution-independent.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// One audio clip on the timeline. Format v3+.
///
/// The clip's source audio is trimmed, gained, faded, optionally
/// looped, resampled to 48 kHz stereo, and mixed deterministically
/// (see rm-audio). `duration_frames` defaults to the remaining
/// source length after trimming.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioClip {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    /// Audio file (WAV/MP3/OGG/FLAC) relative to the project dir.
    pub file: String,
    #[serde(default)]
    pub start_frame: u64,
    /// Seconds skipped at the start of the source file.
    #[serde(default)]
    pub trim_start_seconds: f64,
    #[serde(default)]
    pub duration_frames: Option<u64>,
    /// Gain in decibels (0 = unity, -6 ≈ half amplitude).
    #[serde(default)]
    pub gain_db: f32,
    #[serde(default)]
    pub fade_in_frames: u64,
    #[serde(default)]
    pub fade_out_frames: u64,
    /// Loop the (trimmed) source to fill `duration_frames`.
    #[serde(default, rename = "loop")]
    pub loop_clip: bool,
    /// Mix bus role (Wave 20): "dialogue" | "music" | "effects".
    /// Absent = inferred from the clip id at mix time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// Word-level timing inside a dialogue line / subtitle cue, in
/// absolute project frames. Drives karaoke highlighting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordTiming {
    pub text: String,
    pub start_frame: u64,
    pub end_frame: u64,
}

/// One dialogue line: who speaks, what, when, with optional audio
/// and subtitle text. Format v3+. The subtitle shown is
/// `subtitle_text` when present, else `text`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogueLine {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    /// Character id, when the line belongs to a scene character.
    #[serde(default)]
    pub character: Option<String>,
    pub text: String,
    #[serde(default)]
    pub subtitle_text: Option<String>,
    /// Voice audio file relative to the project dir, mixed at
    /// `start_frame`. Placeholder/generated audio must be labeled
    /// as such by the project author; the engine never fakes voice.
    #[serde(default)]
    pub audio: Option<String>,
    /// Gain for the dialogue audio in decibels.
    #[serde(default)]
    pub gain_db: f32,
    pub start_frame: u64,
    pub duration_frames: u64,
    /// BCP-47-ish language tag, e.g. "bn" or "en".
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub emotion: Option<String>,
    #[serde(default)]
    pub words: Vec<WordTiming>,
}

fn default_language() -> String {
    "en".to_string()
}

impl DialogueLine {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    pub fn subtitle(&self) -> &str {
        self.subtitle_text.as_deref().unwrap_or(&self.text)
    }
}

/// An explicit subtitle cue not tied to a dialogue line. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleCue {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub start_frame: u64,
    pub end_frame: u64,
    pub text: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub words: Vec<WordTiming>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SubtitlePosition {
    #[default]
    Bottom,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

/// Subtitle burn-in style. Font sizes/margins are pixels at the
/// project's authored resolution and scale with render height.
/// Fonts are bundled (Noto Sans + Noto Sans Bengali, OFL) so CI and
/// local renders shape Bangla identically; `font_file` may point at
/// a project-relative custom font instead. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleStyle {
    #[serde(default = "default_subtitle_font_size")]
    pub font_size_px: f32,
    #[serde(default)]
    pub color: SrgbColor,
    #[serde(default)]
    pub bold: bool,
    #[serde(default = "default_outline_color")]
    pub outline_color: SrgbColor,
    /// Outline width in pixels (0 disables).
    #[serde(default = "default_outline_width")]
    pub outline_width_px: f32,
    #[serde(default = "default_shadow_color")]
    pub shadow_color: SrgbColor,
    /// Shadow offset in pixels (x, y); (0, 0) disables.
    #[serde(default = "default_shadow_offset")]
    pub shadow_offset_px: Vec2,
    /// Background box color; alpha 0 disables the box.
    #[serde(default = "default_subtitle_background")]
    pub background: SrgbColor,
    #[serde(default = "default_subtitle_padding")]
    pub padding_px: f32,
    #[serde(default)]
    pub position: SubtitlePosition,
    #[serde(default = "default_subtitle_margin")]
    pub margin_px: f32,
    #[serde(default)]
    pub align: TextAlign,
    /// Widest the text block may grow, as a frame-width fraction.
    #[serde(default = "default_max_width_fraction")]
    pub max_width_fraction: f32,
    /// Karaoke highlight color for the currently spoken word.
    #[serde(default = "default_highlight_color")]
    pub highlight_color: SrgbColor,
    /// Optional custom font file, project-relative.
    #[serde(default)]
    pub font_file: Option<String>,
}

fn default_subtitle_font_size() -> f32 {
    28.0
}
fn default_outline_color() -> SrgbColor {
    SrgbColor::BLACK
}
fn default_outline_width() -> f32 {
    2.0
}
fn default_shadow_color() -> SrgbColor {
    SrgbColor::new(0, 0, 0, 160)
}
fn default_shadow_offset() -> Vec2 {
    Vec2::new(2.0, 2.0)
}
fn default_subtitle_background() -> SrgbColor {
    SrgbColor::new(0, 0, 0, 140)
}
fn default_subtitle_padding() -> f32 {
    10.0
}
fn default_subtitle_margin() -> f32 {
    24.0
}
fn default_max_width_fraction() -> f32 {
    0.92
}
fn default_highlight_color() -> SrgbColor {
    SrgbColor::new(255, 210, 64, 255)
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self {
            font_size_px: default_subtitle_font_size(),
            color: SrgbColor::WHITE,
            bold: false,
            outline_color: default_outline_color(),
            outline_width_px: default_outline_width(),
            shadow_color: default_shadow_color(),
            shadow_offset_px: default_shadow_offset(),
            background: default_subtitle_background(),
            padding_px: default_subtitle_padding(),
            position: SubtitlePosition::Bottom,
            margin_px: default_subtitle_margin(),
            align: TextAlign::Center,
            max_width_fraction: default_max_width_fraction(),
            highlight_color: default_highlight_color(),
            font_file: None,
        }
    }
}

/// What an overlay layer draws. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayerKind {
    /// Text block (title, caption). Shaped with the bundled fonts;
    /// Bangla text selects the Bengali face automatically.
    Text {
        text: String,
        #[serde(default = "default_title_font_size")]
        font_size_px: f32,
        #[serde(default)]
        color: SrgbColor,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        align: TextAlign,
    },
    /// Filled rectangle (accent bars, panels). Uses layer size.
    Rect {
        #[serde(default)]
        color: SrgbColor,
    },
    /// PNG/JPEG image layer. Uses layer size (aspect not preserved
    /// unless the author sizes it so).
    Image { asset: String },
    /// Lower-third: accent bar + title + optional subtitle on a
    /// translucent panel. Uses layer size for the panel.
    LowerThird {
        title: String,
        #[serde(default)]
        subtitle: Option<String>,
        #[serde(default = "default_highlight_color")]
        accent: SrgbColor,
        #[serde(default = "default_subtitle_background")]
        background: SrgbColor,
        #[serde(default)]
        text_color: SrgbColor,
        #[serde(default = "default_lower_third_font_size")]
        font_size_px: f32,
    },
}

fn default_title_font_size() -> f32 {
    44.0
}
fn default_lower_third_font_size() -> f32 {
    26.0
}

/// One 2D overlay layer over the rendered 3D frame. Position/size
/// are normalized frame coordinates; `offset_keys` animate an
/// additional normalized offset (x, y in the Vec3 key, z ignored)
/// and `scale_keys` a size multiplier, both reusing rm-animation
/// tracks sampled by exact frame. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    #[serde(default)]
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default)]
    pub position: Vec2,
    #[serde(default)]
    pub size: Option<Vec2>,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub fade_in_frames: u64,
    #[serde(default)]
    pub fade_out_frames: u64,
    #[serde(default)]
    pub offset_keys: Vec<Vec3Keyframe>,
    #[serde(default)]
    pub scale_keys: Vec<ScalarKeyframe>,
    pub kind: LayerKind,
}

impl Layer {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    pub fn is_active(&self, frame: u64) -> bool {
        frame >= self.start_frame && frame < self.end_frame()
    }
    /// Opacity at a frame including fades (0 outside the layer).
    pub fn opacity_at(&self, frame: u64) -> f32 {
        if !self.is_active(frame) {
            return 0.0;
        }
        let mut factor = 1.0f32;
        if self.fade_in_frames > 0 && frame < self.start_frame + self.fade_in_frames {
            factor *= (frame - self.start_frame) as f32 / self.fade_in_frames as f32;
        }
        if self.fade_out_frames > 0 && frame >= self.end_frame() - self.fade_out_frames {
            factor *= (self.end_frame() - frame) as f32 / self.fade_out_frames as f32;
        }
        (self.opacity * factor).clamp(0.0, 1.0)
    }
    /// Animated normalized offset at a frame.
    pub fn offset_at(&self, frame: u64, fps: u32) -> Vec2 {
        if self.offset_keys.is_empty() {
            return Vec2::default();
        }
        let value = Vec3::from_array(vec3_track(&self.offset_keys).sample_frame(frame, fps));
        Vec2::new(value.x, value.y)
    }
    /// Animated size multiplier at a frame.
    pub fn scale_at(&self, frame: u64, fps: u32) -> f32 {
        if self.scale_keys.is_empty() {
            return 1.0;
        }
        let track = Track::new(
            self.scale_keys
                .iter()
                .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                .collect(),
            LoopMode::Once,
        );
        track.sample_frame(frame, fps)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SlideDirection {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

/// Scene-boundary transition effects, applied over the composited
/// frame. `*In` effects reveal the scene from `color`; `*Out`
/// effects cover it. Multi-scene projects are a later phase; these
/// operate at a single scene's boundaries today. Format v3+.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransitionKind {
    FadeIn,
    FadeOut,
    DissolveIn,
    DissolveOut,
    SlideIn,
    SlideOut,
    WipeIn,
    WipeOut,
    ZoomIn,
    ZoomOut,
}

impl TransitionKind {
    pub fn is_in(self) -> bool {
        matches!(
            self,
            TransitionKind::FadeIn
                | TransitionKind::DissolveIn
                | TransitionKind::SlideIn
                | TransitionKind::WipeIn
                | TransitionKind::ZoomIn
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    /// Stable entity UID (format v4+; empty in older files until
    /// migration assigns one deterministically).
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub kind: TransitionKind,
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default = "default_outline_color")]
    pub color: SrgbColor,
    /// Edge for slide/wipe effects.
    #[serde(default)]
    pub direction: SlideDirection,
}

impl Transition {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    /// Reveal progress in [0, 1]: 0 = fully covered by `color`,
    /// 1 = scene fully visible. Before an `*In` transition the
    /// scene is covered; after an `*Out` transition it stays
    /// covered. Pure function of frame.
    pub fn reveal_at(&self, frame: u64) -> f32 {
        let raw = if frame <= self.start_frame {
            0.0
        } else if frame >= self.end_frame() {
            1.0
        } else {
            (frame - self.start_frame) as f32 / self.duration_frames.max(1) as f32
        };
        let eased = Easing::Smoothstep.apply(raw);
        if self.kind.is_in() {
            eased
        } else {
            1.0 - eased
        }
    }
}

fn default_background() -> Color {
    Color::new(0.015, 0.025, 0.06, 1.0)
}

/// A scene-graph group (format v4+): nested via `parent`, carries a
/// transform applied to member objects/characters, visibility and
/// lock state. Members reference the group by id in their `parent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub locked: bool,
}

/// An explicit asset reference (format v4+): stable id + canonical
/// project-relative path + optional content SHA-256 verified on
/// load. Entities still carry their path fields for compatibility;
/// the asset table is the authoritative inventory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetRef {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Free-form kind tag: "model", "audio", "image", "font", ...
    #[serde(default)]
    pub kind: String,
    /// Wave 18 asset metadata (license/author/provenance/
    /// variants/dependencies). Additive: absent in older
    /// files, which serialize exactly as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<assets::AssetMetadata>>,
}

/// Timeline marker (Wave 4): a named point on the project-global
/// timeline (frame is in sequence frames for multi-scene
/// projects). Markers become MP4 chapters on export (see
/// [`Project::chapters`]). Additive field: projects without
/// markers serialize exactly as before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marker {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub name: String,
    pub frame: u64,
    #[serde(default)]
    pub color: Color,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// Timeline region (Wave 4): a named frame range on the
/// project-global timeline, `start_frame < end_frame <= duration`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Region {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub name: String,
    pub start_frame: u64,
    pub end_frame: u64,
    #[serde(default)]
    pub color: Color,
}

/// Cross-scene transition effect (format v4+). The transition
/// overlaps the end of the outgoing scene with the start of the
/// incoming scene: total duration = sum of scene durations minus
/// transition overlaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrossTransitionKind {
    Fade,
    Dissolve,
    Slide,
    Wipe,
    Zoom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SequenceTransition {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    /// Index of the outgoing scene; the transition blends into the
    /// next scene.
    pub after_scene: usize,
    pub kind: CrossTransitionKind,
    pub duration_frames: u64,
    #[serde(default)]
    pub direction: SlideDirection,
}

/// One scene of a multi-scene project (format v4+). Holds the same
/// content fields a v3 project held at top level; evaluation
/// materializes a scene into a single-scene project so every
/// existing renderer/compositor/audio path works unchanged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default, skip_serializing_if = "uid_is_empty")]
    pub uid: String,
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub duration_frames: u64,
    #[serde(default = "default_background")]
    pub background: Color,
    #[serde(default)]
    pub camera: Camera,
    #[serde(default)]
    pub lights: Lights,
    #[serde(default)]
    pub objects: Vec<SceneObject>,
    #[serde(default)]
    pub tracks: Vec<AnimationTrack>,
    #[serde(default)]
    pub characters: Vec<Character>,
    #[serde(default)]
    pub actions: Vec<ActionClip>,
    #[serde(default)]
    pub camera_track: Option<CameraTrack>,
    #[serde(default)]
    pub audio_clips: Vec<AudioClip>,
    #[serde(default)]
    pub dialogue: Vec<DialogueLine>,
    #[serde(default)]
    pub subtitle_cues: Vec<SubtitleCue>,
    #[serde(default)]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub transitions: Vec<Transition>,
    #[serde(default)]
    pub groups: Vec<Group>,
    /// Wave 9 scene-graph nodes (additive; empty in older files).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<SceneNode>,
    /// Wave 9 active render layers; empty means all layers render.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_layers: Vec<String>,
    /// Wave 3 look (PBR/post/fog/profile).
    #[serde(default)]
    pub look: LookSettings,
    /// Wave 12 unified animation system (additive; empty in
    /// older files, which serialize exactly as before).
    #[serde(default, skip_serializing_if = "AnimationSystem::is_empty")]
    pub animation: AnimationSystem,
    /// Wave 13 rigs for this scene (additive; empty in older
    /// files, which serialize exactly as before).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rigs: Vec<rig::Rig>,
    /// Wave 14 character acting system (additive).
    #[serde(
        default,
        skip_serializing_if = "acting::CharacterActingSystem::is_empty"
    )]
    pub acting: acting::CharacterActingSystem,
    /// Wave 15 deterministic simulation (additive).
    #[serde(default, skip_serializing_if = "sim::SimulationSystem::is_empty")]
    pub simulation: sim::SimulationSystem,
}

impl Scene {
    pub fn new(id: &str, duration_frames: u64) -> Scene {
        Scene {
            uid: stable_uid("scene", id),
            id: id.to_string(),
            name: id.to_string(),
            duration_frames,
            background: default_background(),
            camera: Camera::default(),
            lights: Lights::default(),
            objects: Vec::new(),
            tracks: Vec::new(),
            characters: Vec::new(),
            actions: Vec::new(),
            camera_track: None,
            audio_clips: Vec::new(),
            dialogue: Vec::new(),
            subtitle_cues: Vec::new(),
            layers: Vec::new(),
            transitions: Vec::new(),
            groups: Vec::new(),
            nodes: Vec::new(),
            active_layers: Vec::new(),
            look: LookSettings::default(),
            animation: AnimationSystem::default(),
            rigs: Vec::new(),
            acting: acting::CharacterActingSystem::default(),
            simulation: sim::SimulationSystem::default(),
        }
    }
}

/// Where a global frame lands in a multi-scene timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameLocation {
    pub scene_index: usize,
    pub local_frame: u64,
    /// Present during a cross-scene transition overlap: blend from
    /// `scene_index` (at `local_frame`) to `next_scene` (at
    /// `next_local_frame`) with `progress` in [0, 1].
    pub transition: Option<TransitionLocation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransitionLocation {
    pub next_scene: usize,
    pub next_local_frame: u64,
    pub progress: f32,
    pub kind: CrossTransitionKind,
    pub direction: SlideDirection,
}

/// A complete RustMotion project (format versions 1 to 4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format_version: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_frames: u64,
    #[serde(default = "default_background")]
    pub background: Color,
    #[serde(default)]
    pub camera: Camera,
    #[serde(default)]
    pub lights: Lights,
    #[serde(default)]
    pub objects: Vec<SceneObject>,
    #[serde(default)]
    pub tracks: Vec<AnimationTrack>,
    /// Imported characters (format v2+; empty in v1 projects).
    #[serde(default)]
    pub characters: Vec<Character>,
    /// Character action timeline (format v2+).
    #[serde(default)]
    pub actions: Vec<ActionClip>,
    /// Camera motion track (format v2+; None = static camera).
    #[serde(default)]
    pub camera_track: Option<CameraTrack>,
    /// Audio timeline clips (format v3+).
    #[serde(default)]
    pub audio_clips: Vec<AudioClip>,
    /// Dialogue lines with optional voice audio + subtitles (v3+).
    #[serde(default)]
    pub dialogue: Vec<DialogueLine>,
    /// Explicit subtitle cues (format v3+).
    #[serde(default)]
    pub subtitle_cues: Vec<SubtitleCue>,
    /// Subtitle burn-in style (format v3+; None = default style
    /// when cues exist).
    #[serde(default)]
    pub subtitle_style: Option<SubtitleStyle>,
    /// 2D overlay layers, drawn in list order (format v3+).
    #[serde(default)]
    pub layers: Vec<Layer>,
    /// Scene-boundary transitions (format v3+).
    #[serde(default)]
    pub transitions: Vec<Transition>,
    /// Scene-graph groups for the single-scene form (format v4+;
    /// multi-scene projects carry groups per scene).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    /// Wave 9 scene-graph nodes for the single-scene form
    /// (multi-scene projects carry nodes per scene).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<SceneNode>,
    /// Wave 9 prefab definitions, project-global: instances in
    /// any scene reference these by id/UID.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prefabs: Vec<PrefabDef>,
    /// Wave 9 active render layers (single-scene form).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_layers: Vec<String>,
    /// Multi-scene sequence (format v4+). When non-empty, the
    /// top-level per-scene fields above must be empty and each
    /// scene carries its own content; `duration_frames` is the
    /// computed sequence total (sum minus transition overlaps).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenes: Vec<Scene>,
    /// Cross-scene transitions (format v4+).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequence_transitions: Vec<SequenceTransition>,
    /// Explicit asset inventory with content hashes (format v4+).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<AssetRef>,
    /// Wave 3 look for the single-scene form (multi-scene
    /// projects carry look per scene).
    #[serde(default)]
    pub look: LookSettings,
    /// Timeline markers (Wave 4), project-global: frames are
    /// sequence frames in multi-scene projects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
    /// Timeline regions (Wave 4), project-global like markers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<Region>,
    /// Texture asset registry (Wave 11, RM-1254),
    /// project-global; materials reference entries by id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub textures: Vec<TextureAsset>,
    /// Named material library (Wave 11, RM-1253).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<NamedMaterial>,
    /// Material instances (Wave 11, RM-1253).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub material_instances: Vec<MaterialInstance>,
    /// Wave 12 unified animation system for the single-scene
    /// form (multi-scene projects carry it per scene).
    #[serde(default, skip_serializing_if = "AnimationSystem::is_empty")]
    pub animation: AnimationSystem,
    /// Wave 13 rigs for the single-scene form (multi-scene
    /// projects carry rigs per scene).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rigs: Vec<rig::Rig>,
    /// Wave 14 character acting system for the single-scene
    /// form (multi-scene projects carry it per scene).
    #[serde(
        default,
        skip_serializing_if = "acting::CharacterActingSystem::is_empty"
    )]
    pub acting: acting::CharacterActingSystem,
    /// Wave 15 deterministic simulation for the single-scene
    /// form (multi-scene projects carry it per scene).
    #[serde(default, skip_serializing_if = "sim::SimulationSystem::is_empty")]
    pub simulation: sim::SimulationSystem,
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("cannot read project file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse project file {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: Box<ron::error::SpannedError>,
    },
    #[error("invalid project: {0}")]
    Validation(String),
}

impl Project {
    /// Parse and validate a project from RON text.
    pub fn from_ron(text: &str) -> Result<Project, ProjectError> {
        let project: Project = ron::from_str(text).map_err(|source| ProjectError::Parse {
            path: PathBuf::from("<memory>"),
            source: Box::new(source),
        })?;
        project.validate()?;
        Ok(project)
    }

    /// Load from a project directory (containing `project.ron`) or
    /// directly from a `.ron` file path.
    pub fn load(path: &Path) -> Result<(Project, PathBuf), ProjectError> {
        let file = if path.is_dir() {
            path.join(PROJECT_FILE_NAME)
        } else {
            path.to_path_buf()
        };
        let text = std::fs::read_to_string(&file).map_err(|source| ProjectError::Io {
            path: file.clone(),
            source,
        })?;
        let project: Project = ron::from_str(&text).map_err(|source| ProjectError::Parse {
            path: file.clone(),
            source: Box::new(source),
        })?;
        project.validate()?;
        Ok((project, file))
    }

    /// Canonical form for serialization/comparison (RM-1183):
    /// nodes in DFS order with parents normalized to UIDs,
    /// prefabs sorted by id.
    pub fn canonicalized(&self) -> Project {
        let mut canonical = self.clone();
        canonical.normalize_node_parents();
        canonical.nodes = world::canonical_node_order(&canonical.nodes);
        for scene in &mut canonical.scenes {
            scene.nodes = world::canonical_node_order(&scene.nodes);
        }
        for prefab in &mut canonical.prefabs {
            prefab.nodes = world::canonical_node_order(&prefab.nodes);
        }
        canonical.prefabs.sort_by(|a, b| a.id.cmp(&b.id));
        canonical
    }

    /// Serialize to pretty RON (used by `rustmotion new`).
    pub fn to_ron(&self) -> Result<String, ProjectError> {
        // Deterministic serialization (RM-1183). Projects
        // without nodes/prefabs serialize exactly as before.
        let canonical;
        let project = if self.nodes.is_empty()
            && self.prefabs.is_empty()
            && self.scenes.iter().all(|scene| scene.nodes.is_empty())
        {
            self
        } else {
            canonical = self.canonicalized();
            &canonical
        };
        ron::ser::to_string_pretty(project, ron::ser::PrettyConfig::new())
            .map_err(|e| ProjectError::Validation(format!("cannot serialize project to RON: {e}")))
    }

    pub fn validate(&self) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));

        if !(MIN_FORMAT_VERSION..=CURRENT_FORMAT_VERSION).contains(&self.format_version) {
            return bad(format!(
                "unsupported format_version {} (this build reads versions {}..={});                  upgrade RustMotion to open newer projects",
                self.format_version, MIN_FORMAT_VERSION, CURRENT_FORMAT_VERSION
            ));
        }
        if self.format_version < 4
            && (!self.scenes.is_empty()
                || !self.sequence_transitions.is_empty()
                || !self.assets.is_empty()
                || !self.groups.is_empty()
                || !self.nodes.is_empty()
                || !self.prefabs.is_empty()
                || !self.active_layers.is_empty())
        {
            return bad(
                "scenes, sequence_transitions, assets, groups, nodes, prefabs, and active_layers require format_version 4".into(),
            );
        }
        // Markers/regions are project-global and checked here, at
        // the top level only: `duration_frames` is the sequence
        // total for multi-scene projects, while a materialized
        // scene view carries the same markers against the scene's
        // shorter duration and must not re-check them.
        self.validate_markers_regions()?;
        world::validate_prefabs(&self.prefabs)
            .map_err(|e| ProjectError::Validation(e.to_string()))?;
        if self.format_version >= 4 && !self.scenes.is_empty() {
            return self.validate_v4();
        }
        self.validate_single_scene()?;
        // Single-scene form: the implicit scene is "scene-1"
        // (the id migration assigns), so scene references must
        // target it; multi-scene targets check in validate_v4.
        world::validate_scene_refs(&self.nodes, &["scene-1".to_string()])
            .map_err(|e| ProjectError::Validation(e.to_string()))?;
        Ok(())
    }

    fn validate_markers_regions(&self) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        for marker in &self.markers {
            if marker.name.trim().is_empty() {
                return bad("marker name must not be empty".into());
            }
            if marker.frame >= self.duration_frames {
                return bad(format!(
                    "marker '{}' frame {} is outside the {}-frame project",
                    marker.name, marker.frame, self.duration_frames
                ));
            }
            if !marker.color.is_valid() {
                return bad(format!(
                    "marker '{}' color components must be in [0, 1]",
                    marker.name
                ));
            }
        }
        for region in &self.regions {
            if region.name.trim().is_empty() {
                return bad("region name must not be empty".into());
            }
            if region.start_frame >= region.end_frame || region.end_frame > self.duration_frames {
                return bad(format!(
                    "region '{}' range {}..{} is invalid for a {}-frame project (need start < end <= duration)",
                    region.name, region.start_frame, region.end_frame, self.duration_frames
                ));
            }
            if !region.color.is_valid() {
                return bad(format!(
                    "region '{}' color components must be in [0, 1]",
                    region.name
                ));
            }
        }
        Ok(())
    }

    fn validate_v4(&self) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        if self.name.trim().is_empty() {
            return bad("project name must not be empty".into());
        }
        if !(16..=7680).contains(&self.width) || !(16..=4320).contains(&self.height) {
            return bad(format!(
                "resolution {}x{} out of range (width 16..=7680, height 16..=4320)",
                self.width, self.height
            ));
        }
        if !(1..=240).contains(&self.fps) {
            return bad(format!("fps {} out of range (1..=240)", self.fps));
        }
        // Top-level per-scene content must move into scenes.
        if !self.objects.is_empty()
            || !self.tracks.is_empty()
            || !self.characters.is_empty()
            || !self.actions.is_empty()
            || self.camera_track.is_some()
            || !self.audio_clips.is_empty()
            || !self.dialogue.is_empty()
            || !self.subtitle_cues.is_empty()
            || !self.layers.is_empty()
            || !self.transitions.is_empty()
            || !self.groups.is_empty()
            || !self.nodes.is_empty()
            || !self.active_layers.is_empty()
            || !self.rigs.is_empty()
            || !self.acting.is_empty()
            || !self.simulation.is_empty()
        {
            return bad(
                "format_version 4 multi-scene projects must put content inside scenes,                  not at top level"
                    .into(),
            );
        }
        let mut scene_ids = HashSet::new();
        for scene in &self.scenes {
            if scene.id.trim().is_empty() || !scene_ids.insert(scene.id.as_str()) {
                return bad(format!("duplicate or empty scene id '{}'", scene.id));
            }
            if scene.duration_frames == 0 {
                return bad(format!(
                    "scene '{}' duration_frames must be at least 1",
                    scene.id
                ));
            }
        }
        let mut seen_after = HashSet::new();
        for transition in &self.sequence_transitions {
            if transition.after_scene + 1 >= self.scenes.len() {
                return bad(format!(
                    "sequence transition after_scene {} has no following scene ({} scenes)",
                    transition.after_scene,
                    self.scenes.len()
                ));
            }
            if !seen_after.insert(transition.after_scene) {
                return bad(format!(
                    "duplicate sequence transition after scene {}",
                    transition.after_scene
                ));
            }
            let limit = self.scenes[transition.after_scene]
                .duration_frames
                .min(self.scenes[transition.after_scene + 1].duration_frames);
            if transition.duration_frames == 0 || transition.duration_frames >= limit {
                return bad(format!(
                    "sequence transition after scene {} duration {} must be in 1..{}",
                    transition.after_scene, transition.duration_frames, limit
                ));
            }
        }
        let total = self.computed_duration_frames();
        if self.duration_frames != total {
            return bad(format!(
                "duration_frames {} does not match the sequence total {total}                  (sum of scene durations minus transition overlaps)",
                self.duration_frames
            ));
        }
        // Asset inventory.
        let mut asset_ids = HashSet::new();
        for asset in &self.assets {
            if asset.id.trim().is_empty() || !asset_ids.insert(asset.id.as_str()) {
                return bad(format!("duplicate or empty asset id '{}'", asset.id));
            }
            validate_asset_path(&asset.path).map_err(ProjectError::Validation)?;
            if asset.path != canonical_asset_path(&asset.path) {
                return bad(format!(
                    "asset '{}' path '{}' is not canonical (expected '{}')",
                    asset.id,
                    asset.path,
                    canonical_asset_path(&asset.path)
                ));
            }
            if let Some(hash) = &asset.sha256 {
                if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                    return bad(format!(
                        "asset '{}' sha256 must be 64 hex characters",
                        asset.id
                    ));
                }
            }
        }
        // UID uniqueness across every entity that carries one.
        let mut uids = HashSet::new();
        for uid in self.all_uids() {
            if !uid.is_empty() && !uids.insert(uid) {
                return bad(format!("duplicate entity uid '{uid}'"));
            }
        }
        // Scene-reference targets resolve against scene ids/UIDs.
        let known_scenes: Vec<String> = self
            .scenes
            .iter()
            .flat_map(|scene| [scene.id.clone(), scene.uid.clone()])
            .filter(|s| !s.is_empty())
            .collect();
        for scene in &self.scenes {
            world::validate_scene_refs(&scene.nodes, &known_scenes)
                .map_err(|e| ProjectError::Validation(format!("scene '{}': {e}", scene.id)))?;
        }
        // Each scene validates as a single-scene project.
        for index in 0..self.scenes.len() {
            let scene = self.materialize_scene(index);
            scene.validate_single_scene().map_err(|e| match e {
                ProjectError::Validation(msg) => {
                    ProjectError::Validation(format!("scene '{}': {msg}", self.scenes[index].id))
                }
                other => other,
            })?;
        }
        Ok(())
    }

    fn validate_single_scene(&self) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        if self.format_version < 2
            && (!self.characters.is_empty()
                || !self.actions.is_empty()
                || self.camera_track.is_some())
        {
            return bad("characters, actions, and camera_track require format_version 2".into());
        }
        if self.format_version < 3
            && (!self.audio_clips.is_empty()
                || !self.dialogue.is_empty()
                || !self.subtitle_cues.is_empty()
                || self.subtitle_style.is_some()
                || !self.layers.is_empty()
                || !self.transitions.is_empty())
        {
            return bad(
                "audio_clips, dialogue, subtitle_cues, subtitle_style, layers, and transitions require format_version 3"
                    .into(),
            );
        }
        if self.name.trim().is_empty() {
            return bad("project name must not be empty".into());
        }
        if !(16..=7680).contains(&self.width) || !(16..=4320).contains(&self.height) {
            return bad(format!(
                "resolution {}x{} out of range (width 16..=7680, height 16..=4320)",
                self.width, self.height
            ));
        }
        if !(1..=240).contains(&self.fps) {
            return bad(format!("fps {} out of range (1..=240)", self.fps));
        }
        if self.duration_frames == 0 {
            return bad("duration_frames must be at least 1".into());
        }
        if !self.background.is_valid() {
            return bad("background color components must be finite and in [0, 1]".into());
        }

        let cam = &self.camera;
        if !cam.position.is_finite() || !cam.look_at.is_finite() {
            return bad("camera position/look_at must be finite".into());
        }
        if cam.position == cam.look_at {
            return bad("camera position and look_at must differ".into());
        }
        if !(1.0..179.0).contains(&cam.fov_degrees) {
            return bad(format!(
                "camera fov_degrees {} out of range (1..179)",
                cam.fov_degrees
            ));
        }
        if !cam.ortho_half_height.is_finite() || cam.ortho_half_height <= 0.0 {
            return bad("camera ortho_half_height must be finite and > 0".into());
        }
        if cam.near <= 0.0 || cam.far <= cam.near || !cam.far.is_finite() {
            return bad(format!(
                "camera near/far invalid (near {}, far {}); need 0 < near < far",
                cam.near, cam.far
            ));
        }

        if let Some(light) = &self.lights.directional {
            let d = light.direction;
            if !d.is_finite() || (d.x == 0.0 && d.y == 0.0 && d.z == 0.0) {
                return bad("directional light direction must be finite and non-zero".into());
            }
            if !light.color.is_valid() || !light.intensity.is_finite() || light.intensity < 0.0 {
                return bad("directional light color/intensity invalid".into());
            }
        }
        let ambient = &self.lights.ambient;
        if !ambient.color.is_valid() || !ambient.intensity.is_finite() || ambient.intensity < 0.0 {
            return bad("ambient light color/intensity invalid".into());
        }
        for light in &self.lights.point {
            if !light.position.is_finite()
                || !light.color.is_valid()
                || !light.intensity.is_finite()
                || light.intensity < 0.0
                || !light.range.is_finite()
                || light.range < 0.0
            {
                return bad(format!(
                    "point light '{}' invalid (position/color/intensity/range)",
                    light.id
                ));
            }
        }
        for light in &self.lights.spot {
            if !light.position.is_finite()
                || !light.direction.is_finite()
                || (light.direction.x == 0.0
                    && light.direction.y == 0.0
                    && light.direction.z == 0.0)
                || !light.color.is_valid()
                || !light.intensity.is_finite()
                || light.intensity < 0.0
                || !light.range.is_finite()
                || light.range < 0.0
                || !(0.0..=90.0).contains(&light.inner_cone_degrees)
                || !(0.0..=90.0).contains(&light.outer_cone_degrees)
                || light.inner_cone_degrees > light.outer_cone_degrees
            {
                return bad(format!(
                    "spot light '{}' invalid (direction/cone/range)",
                    light.id
                ));
            }
        }
        if let Some(dir) = &self.lights.directional {
            if !dir.shadow_bias.is_finite()
                || dir.shadow_bias < 0.0
                || !dir.shadow_extent.is_finite()
                || dir.shadow_extent <= 0.0
            {
                return bad("directional shadow_bias/shadow_extent invalid".into());
            }
        }
        let look = &self.look;
        if !look.exposure.is_finite()
            || look.exposure <= 0.0
            || !look.saturation.is_finite()
            || look.saturation < 0.0
            || !look.contrast.is_finite()
            || look.contrast < 0.0
            || !look.lift.is_finite()
            || !look.gain.is_finite()
            || !look.gamma.is_finite()
            || look.gamma.x <= 0.0
            || look.gamma.y <= 0.0
            || look.gamma.z <= 0.0
            || !(0.0..=1.0).contains(&look.vignette)
            || !look.bloom.threshold.is_finite()
            || look.bloom.threshold < 0.0
            || !look.bloom.intensity.is_finite()
            || look.bloom.intensity < 0.0
            || !(0.5..=8.0).contains(&look.bloom.radius)
            || !matches!(look.msaa_samples, 0 | 1 | 2 | 4 | 8)
            || !(1..=4).contains(&look.shadow_cascades)
            || !look.culling_distance.is_finite()
            || look.culling_distance < 0.0
            || !(0.0..=1.0).contains(&look.depth_of_field)
            || !(0.0..=1.0).contains(&look.motion_blur)
        {
            return bad(
                "look settings out of range (exposure/saturation/contrast/gamma/vignette/bloom)"
                    .into(),
            );
        }
        if let Some(fog) = &look.fog {
            if !fog.color.is_valid()
                || !fog.near.is_finite()
                || !fog.far.is_finite()
                || fog.near < 0.0
                || fog.far <= fog.near
                || !fog.density.is_finite()
                || fog.density < 0.0
            {
                return bad("fog settings invalid (need 0 <= near < far, density >= 0)".into());
            }
        }

        // Wave 11: texture registry, material library/instances,
        // look+lights combination validation (typed errors).
        {
            let mut texture_ids = HashSet::new();
            for texture in &self.textures {
                if !texture_ids.insert(texture.id.as_str()) {
                    return bad(format!("duplicate texture id '{}'", texture.id));
                }
                texture
                    .validate()
                    .map_err(|e| ProjectError::Validation(e.to_string()))?;
            }
            let mut material_ids = HashSet::new();
            for named in &self.materials {
                if named.id.trim().is_empty() || !material_ids.insert(named.id.as_str()) {
                    return bad(format!("duplicate or empty material id '{}'", named.id));
                }
                materials::validate_material(&named.material, &format!("material '{}'", named.id))
                    .map_err(|e| ProjectError::Validation(e.to_string()))?;
                materials::validate_material_textures(
                    &named.material,
                    &self.textures,
                    &format!("material '{}'", named.id),
                )
                .map_err(|e| ProjectError::Validation(e.to_string()))?;
            }
            let mut instance_ids = HashSet::new();
            for instance in &self.material_instances {
                if instance.id.trim().is_empty() || !instance_ids.insert(instance.id.as_str()) {
                    return bad(format!(
                        "duplicate or empty material instance id '{}'",
                        instance.id
                    ));
                }
                let resolved = instance
                    .resolve(&self.materials)
                    .map_err(|e| ProjectError::Validation(e.to_string()))?;
                materials::validate_material_textures(
                    &resolved,
                    &self.textures,
                    &format!("material instance '{}'", instance.id),
                )
                .map_err(|e| ProjectError::Validation(e.to_string()))?;
            }
            for light in &self.lights.area {
                if !light.position.is_finite()
                    || !light.direction.is_finite()
                    || (light.direction.x == 0.0
                        && light.direction.y == 0.0
                        && light.direction.z == 0.0)
                    || !light.color.is_valid()
                    || !light.intensity.is_finite()
                    || light.intensity < 0.0
                    || !light.range.is_finite()
                    || light.range < 0.0
                {
                    return bad(format!(
                        "area light '{}' invalid (position/direction/color/intensity/range)",
                        light.id
                    ));
                }
            }
            let any_transmission = self.objects.iter().any(|o| o.material.transmission > 0.0)
                || self.materials.iter().any(|m| m.material.transmission > 0.0);
            let any_iridescence = self.objects.iter().any(|o| o.material.iridescence > 0.0)
                || self.materials.iter().any(|m| m.material.iridescence > 0.0);
            materials::validate_look_and_lights(
                look,
                &self.lights,
                any_transmission,
                any_iridescence,
            )
            .map_err(|e| ProjectError::Validation(e.to_string()))?;
        }

        let mut ids = HashSet::new();
        for object in &self.objects {
            if object.id.trim().is_empty() {
                return bad("object id must not be empty".into());
            }
            if !ids.insert(object.id.as_str()) {
                return bad(format!("duplicate object id '{}'", object.id));
            }
            let t = &object.transform;
            if !t.position.is_finite() || !t.rotation_euler_deg.is_finite() || !t.scale.is_finite()
            {
                return bad(format!("object '{}' transform must be finite", object.id));
            }
            if t.scale.x == 0.0 || t.scale.y == 0.0 || t.scale.z == 0.0 {
                return bad(format!(
                    "object '{}' scale components must be non-zero",
                    object.id
                ));
            }
            if !object.material.base_color.is_valid() {
                return bad(format!(
                    "object '{}' base_color components must be in [0, 1]",
                    object.id
                ));
            }
            materials::validate_material(&object.material, &format!("object '{}'", object.id))
                .map_err(|e| ProjectError::Validation(e.to_string()))?;
            materials::validate_material_textures(
                &object.material,
                &self.textures,
                &format!("object '{}'", object.id),
            )
            .map_err(|e| ProjectError::Validation(e.to_string()))?;
            if let Some(instance_id) = &object.material_instance {
                materials::resolve_material(
                    &object.material,
                    Some(instance_id),
                    &self.materials,
                    &self.material_instances,
                    &format!("object '{}'", object.id),
                )
                .map_err(|e| ProjectError::Validation(e.to_string()))?;
            }
        }

        for track in &self.tracks {
            if !ids.contains(track.target.as_str())
                && !self.nodes.iter().any(|n| n.name == track.target)
            {
                return bad(format!(
                    "animation track targets unknown object or node '{}'",
                    track.target
                ));
            }
            for key in &track.keys {
                if !key.value.is_finite() {
                    return bad(format!(
                        "animation track for '{}' has a non-finite key value",
                        track.target
                    ));
                }
            }
            track.to_track().validate().map_err(|e| {
                ProjectError::Validation(format!(
                    "animation track for '{}' ({:?}): {e}",
                    track.target, track.property
                ))
            })?;
        }

        // Characters share the id namespace with objects so camera
        // targets are unambiguous.
        let mut character_ids = HashSet::new();
        for character in &self.characters {
            if character.id.trim().is_empty() {
                return bad("character id must not be empty".into());
            }
            if ids.contains(character.id.as_str()) || !character_ids.insert(character.id.as_str()) {
                return bad(format!("duplicate id '{}'", character.id));
            }
            validate_asset_path(&character.asset).map_err(ProjectError::Validation)?;
            let t = &character.transform;
            if !t.position.is_finite() || !t.rotation_euler_deg.is_finite() || !t.scale.is_finite()
            {
                return bad(format!(
                    "character '{}' transform must be finite",
                    character.id
                ));
            }
            if t.scale.x == 0.0 || t.scale.y == 0.0 || t.scale.z == 0.0 {
                return bad(format!(
                    "character '{}' scale components must be non-zero",
                    character.id
                ));
            }
        }

        for action in &self.actions {
            if !character_ids.contains(action.character.as_str()) {
                return bad(format!(
                    "action targets unknown character '{}'",
                    action.character
                ));
            }
            if action.clip.trim().is_empty() {
                return bad(format!(
                    "action for character '{}' has an empty clip name",
                    action.character
                ));
            }
            if action.duration_frames == 0 {
                return bad(format!(
                    "action '{}' for character '{}' has duration_frames 0",
                    action.clip, action.character
                ));
            }
            if action.start_frame >= self.duration_frames {
                return bad(format!(
                    "action '{}' for character '{}' starts at frame {} but the project is {} frames",
                    action.clip, action.character, action.start_frame, self.duration_frames
                ));
            }
            if !action.speed.is_finite() || action.speed <= 0.0 {
                return bad(format!(
                    "action '{}' for character '{}' speed must be finite and > 0",
                    action.clip, action.character
                ));
            }
            if action.blend_in_frames > action.duration_frames {
                return bad(format!(
                    "action '{}' for character '{}' blend_in_frames {} exceeds its duration {}",
                    action.clip, action.character, action.blend_in_frames, action.duration_frames
                ));
            }
        }
        // Overlap rule: an action may overlap the previous action of
        // the same character only when its crossfade covers the
        // overlap; otherwise two clips would fight over the pose.
        for character in &self.characters {
            let mut mine: Vec<&ActionClip> = self
                .actions
                .iter()
                .filter(|a| a.character == character.id)
                .collect();
            mine.sort_by_key(|a| a.start_frame);
            for pair in mine.windows(2) {
                let (prev, next) = (pair[0], pair[1]);
                if next.start_frame < prev.end_frame() {
                    let overlap = prev.end_frame() - next.start_frame;
                    if next.blend_in_frames < overlap {
                        return bad(format!(
                            "actions '{}' and '{}' for character '{}' overlap by {overlap} frames but blend_in_frames is {}; set blend_in_frames >= {overlap} or move the action",
                            prev.clip, next.clip, character.id, next.blend_in_frames
                        ));
                    }
                }
            }
        }

        if let Some(track) = &self.camera_track {
            self.validate_camera_track(track, &ids, &character_ids)?;
        }
        self.validate_v3(&character_ids)?;
        // Wave 12 unified animation invariants (RM-1350).
        let animation_problems = self.validate_animation();
        if let Some(problem) = animation_problems.first() {
            return bad(problem.clone());
        }
        // Wave 13 rig invariants (RM-1400) + render preflight
        // health (RM-1392): structural rig errors block load.
        let acting_problems = self.validate_acting();
        if let Some(problem) = acting_problems.first() {
            return bad(problem.clone());
        }
        let rig_problems = self.validate_rigs();
        if let Some(problem) = rig_problems.first() {
            return bad(problem.clone());
        }
        // Wave 15 simulation invariants (RM-1500).
        let sim_problems = self.simulation.validate();
        if let Some(problem) = sim_problems.first() {
            return bad(problem.clone());
        }
        Ok(())
    }

    fn validate_v3(&self, character_ids: &HashSet<&str>) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        let check_words =
            |words: &[WordTiming], start: u64, end: u64, owner: &str| -> Result<(), ProjectError> {
                let mut prev_end = start;
                for word in words {
                    if word.text.trim().is_empty() {
                        return bad(format!("{owner} has a word timing with empty text"));
                    }
                    if word.end_frame <= word.start_frame {
                        return bad(format!(
                            "{owner} word '{}' ends at {} but starts at {}",
                            word.text, word.end_frame, word.start_frame
                        ));
                    }
                    if word.start_frame < start || word.end_frame > end {
                        return bad(format!(
                            "{owner} word '{}' timing {}..{} lies outside the cue {start}..{end}",
                            word.text, word.start_frame, word.end_frame
                        ));
                    }
                    if word.start_frame < prev_end && word.start_frame != start {
                        return bad(format!(
                            "{owner} word timings must be sorted and non-overlapping ('{}')",
                            word.text
                        ));
                    }
                    prev_end = word.end_frame;
                }
                Ok(())
            };

        let mut audio_ids = HashSet::new();
        for clip in &self.audio_clips {
            if clip.id.trim().is_empty() || !audio_ids.insert(clip.id.as_str()) {
                return bad(format!("duplicate or empty audio clip id '{}'", clip.id));
            }
            validate_asset_path(&clip.file).map_err(ProjectError::Validation)?;
            if clip.start_frame >= self.duration_frames {
                return bad(format!(
                    "audio clip '{}' starts at frame {} but the project is {} frames",
                    clip.id, clip.start_frame, self.duration_frames
                ));
            }
            if !clip.trim_start_seconds.is_finite() || clip.trim_start_seconds < 0.0 {
                return bad(format!(
                    "audio clip '{}' trim_start_seconds must be finite and >= 0",
                    clip.id
                ));
            }
            if clip.duration_frames == Some(0) {
                return bad(format!("audio clip '{}' duration_frames is 0", clip.id));
            }
            if let Some(role) = &clip.role {
                if !matches!(role.as_str(), "dialogue" | "music" | "effects") {
                    return bad(format!(
                        "audio clip '{}' role '{role}' must be dialogue|music|effects",
                        clip.id
                    ));
                }
            }
            if !clip.gain_db.is_finite() || !(-60.0..=24.0).contains(&clip.gain_db) {
                return bad(format!(
                    "audio clip '{}' gain_db {} out of range (-60..=24)",
                    clip.id, clip.gain_db
                ));
            }
            if let Some(duration) = clip.duration_frames {
                if clip.fade_in_frames + clip.fade_out_frames > duration {
                    return bad(format!(
                        "audio clip '{}' fades exceed its duration",
                        clip.id
                    ));
                }
            }
        }

        for (index, line) in self.dialogue.iter().enumerate() {
            let owner = format!("dialogue line {index}");
            if let Some(character) = &line.character {
                if !character_ids.contains(character.as_str()) {
                    return bad(format!(
                        "{owner} references unknown character '{character}'"
                    ));
                }
            }
            if line.text.trim().is_empty() {
                return bad(format!("{owner} text must not be empty"));
            }
            if line.duration_frames == 0 || line.start_frame >= self.duration_frames {
                return bad(format!(
                    "{owner} timing {}..{} is outside the {}-frame project",
                    line.start_frame,
                    line.end_frame(),
                    self.duration_frames
                ));
            }
            if let Some(audio) = &line.audio {
                validate_asset_path(audio).map_err(ProjectError::Validation)?;
            }
            if !line.gain_db.is_finite() || !(-60.0..=24.0).contains(&line.gain_db) {
                return bad(format!("{owner} gain_db out of range (-60..=24)"));
            }
            check_words(&line.words, line.start_frame, line.end_frame(), &owner)?;
        }

        for (index, cue) in self.subtitle_cues.iter().enumerate() {
            let owner = format!("subtitle cue {index}");
            if cue.text.trim().is_empty() {
                return bad(format!("{owner} text must not be empty"));
            }
            if cue.end_frame <= cue.start_frame || cue.start_frame >= self.duration_frames {
                return bad(format!(
                    "{owner} timing {}..{} is invalid for a {}-frame project",
                    cue.start_frame, cue.end_frame, self.duration_frames
                ));
            }
            check_words(&cue.words, cue.start_frame, cue.end_frame, &owner)?;
        }

        if let Some(style) = &self.subtitle_style {
            if !style.font_size_px.is_finite() || !(6.0..=400.0).contains(&style.font_size_px) {
                return bad("subtitle_style font_size_px out of range (6..=400)".into());
            }
            if !style.outline_width_px.is_finite() || style.outline_width_px < 0.0 {
                return bad("subtitle_style outline_width_px must be >= 0".into());
            }
            if !style.padding_px.is_finite() || style.padding_px < 0.0 {
                return bad("subtitle_style padding_px must be >= 0".into());
            }
            if !style.margin_px.is_finite() || style.margin_px < 0.0 {
                return bad("subtitle_style margin_px must be >= 0".into());
            }
            if !style.max_width_fraction.is_finite()
                || !(0.1..=1.0).contains(&style.max_width_fraction)
            {
                return bad("subtitle_style max_width_fraction out of range (0.1..=1.0)".into());
            }
            if !style.shadow_offset_px.is_finite() {
                return bad("subtitle_style shadow_offset_px must be finite".into());
            }
            if let Some(font_file) = &style.font_file {
                validate_asset_path(font_file).map_err(ProjectError::Validation)?;
            }
        }

        let mut layer_ids = HashSet::new();
        for layer in &self.layers {
            if layer.id.trim().is_empty() || !layer_ids.insert(layer.id.as_str()) {
                return bad(format!("duplicate or empty layer id '{}'", layer.id));
            }
            if layer.duration_frames == 0 || layer.start_frame >= self.duration_frames {
                return bad(format!(
                    "layer '{}' timing {}..{} is outside the {}-frame project",
                    layer.id,
                    layer.start_frame,
                    layer.end_frame(),
                    self.duration_frames
                ));
            }
            if !layer.position.is_finite() || layer.size.map(|s| !s.is_finite()).unwrap_or(false) {
                return bad(format!("layer '{}' position/size must be finite", layer.id));
            }
            if let Some(size) = layer.size {
                if size.x <= 0.0 || size.y <= 0.0 {
                    return bad(format!("layer '{}' size must be positive", layer.id));
                }
            }
            if !layer.opacity.is_finite() || !(0.0..=1.0).contains(&layer.opacity) {
                return bad(format!("layer '{}' opacity out of range (0..=1)", layer.id));
            }
            if layer.fade_in_frames + layer.fade_out_frames > layer.duration_frames {
                return bad(format!("layer '{}' fades exceed its duration", layer.id));
            }
            if !layer.offset_keys.is_empty() {
                vec3_track(&layer.offset_keys).validate().map_err(|e| {
                    ProjectError::Validation(format!("layer '{}' offset_keys: {e}", layer.id))
                })?;
            }
            if !layer.scale_keys.is_empty() {
                let track = Track::new(
                    layer
                        .scale_keys
                        .iter()
                        .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                        .collect(),
                    LoopMode::Once,
                );
                track.validate().map_err(|e| {
                    ProjectError::Validation(format!("layer '{}' scale_keys: {e}", layer.id))
                })?;
                if layer.scale_keys.iter().any(|k| k.value <= 0.0) {
                    return bad(format!("layer '{}' scale keys must be > 0", layer.id));
                }
            }
            match &layer.kind {
                LayerKind::Text {
                    text, font_size_px, ..
                } => {
                    if text.trim().is_empty() {
                        return bad(format!("text layer '{}' text must not be empty", layer.id));
                    }
                    if !font_size_px.is_finite() || !(6.0..=600.0).contains(font_size_px) {
                        return bad(format!(
                            "text layer '{}' font_size_px out of range (6..=600)",
                            layer.id
                        ));
                    }
                }
                LayerKind::Rect { .. } => {
                    if layer.size.is_none() {
                        return bad(format!("rect layer '{}' requires size", layer.id));
                    }
                }
                LayerKind::Image { asset } => {
                    validate_asset_path(asset).map_err(ProjectError::Validation)?;
                    if layer.size.is_none() {
                        return bad(format!("image layer '{}' requires size", layer.id));
                    }
                }
                LayerKind::LowerThird {
                    title,
                    font_size_px,
                    ..
                } => {
                    if title.trim().is_empty() {
                        return bad(format!(
                            "lower-third layer '{}' title must not be empty",
                            layer.id
                        ));
                    }
                    if !font_size_px.is_finite() || !(6.0..=400.0).contains(font_size_px) {
                        return bad(format!(
                            "lower-third layer '{}' font_size_px out of range (6..=400)",
                            layer.id
                        ));
                    }
                }
            }
        }

        // Scene-graph groups (v4): unique ids, known parents, no cycles.
        {
            let mut group_ids = HashSet::new();
            for group in &self.groups {
                if group.id.trim().is_empty() || !group_ids.insert(group.id.as_str()) {
                    return bad(format!("duplicate or empty group id '{}'", group.id));
                }
                let t = &group.transform;
                if !t.position.is_finite()
                    || !t.rotation_euler_deg.is_finite()
                    || !t.scale.is_finite()
                    || t.scale.x == 0.0
                    || t.scale.y == 0.0
                    || t.scale.z == 0.0
                {
                    return bad(format!("group '{}' transform invalid", group.id));
                }
            }
            for group in &self.groups {
                let mut current = group.parent.as_deref();
                let mut hops = 0;
                while let Some(parent) = current {
                    if !group_ids.contains(parent) {
                        return bad(format!(
                            "group '{}' parent '{parent}' is not a known group",
                            group.id
                        ));
                    }
                    hops += 1;
                    if hops > self.groups.len() {
                        return bad(format!("group '{}' parent chain has a cycle", group.id));
                    }
                    current = self
                        .groups
                        .iter()
                        .find(|g| g.id == parent)
                        .and_then(|g| g.parent.as_deref());
                }
            }
            for object in &self.objects {
                if let Some(parent) = &object.parent {
                    if !group_ids.contains(parent.as_str()) {
                        return bad(format!(
                            "object '{}' parent '{parent}' is not a known group",
                            object.id
                        ));
                    }
                }
            }
            for character in &self.characters {
                if let Some(parent) = &character.parent {
                    if !group_ids.contains(parent.as_str()) {
                        return bad(format!(
                            "character '{}' parent '{parent}' is not a known group",
                            character.id
                        ));
                    }
                }
            }
            // UID uniqueness within the scene.
            let mut uids = HashSet::new();
            for uid in self.all_uids() {
                if !uids.insert(uid) {
                    return bad(format!("duplicate entity uid '{uid}'"));
                }
            }
        }

        // Wave 9 scene-graph nodes + active layers.
        world::validate_nodes(&self.nodes, &self.prefabs)
            .map_err(|e| ProjectError::Validation(e.to_string()))?;
        {
            let mut layers = HashSet::new();
            for layer in &self.active_layers {
                if layer.trim().is_empty() || !layers.insert(layer.as_str()) {
                    return bad(format!(
                        "active_layers contains an empty or duplicate entry '{layer}'"
                    ));
                }
            }
        }

        let mut transitions: Vec<&Transition> = self.transitions.iter().collect();
        transitions.sort_by_key(|t| t.start_frame);
        for transition in &transitions {
            if transition.duration_frames == 0 || transition.start_frame >= self.duration_frames {
                return bad(format!(
                    "transition {:?} timing {}..{} is outside the {}-frame project",
                    transition.kind,
                    transition.start_frame,
                    transition.end_frame(),
                    self.duration_frames
                ));
            }
        }
        for pair in transitions.windows(2) {
            if pair[1].start_frame < pair[0].end_frame() {
                return bad("transitions must not overlap".into());
            }
        }
        Ok(())
    }

    fn validate_camera_track(
        &self,
        track: &CameraTrack,
        object_ids: &HashSet<&str>,
        character_ids: &HashSet<&str>,
    ) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        if track.duration_frames == Some(0) {
            return bad("camera_track duration_frames must be at least 1".into());
        }
        let known_target = |id: &str| object_ids.contains(id) || character_ids.contains(id);
        let check_fov = |fov: Option<f32>| -> Result<(), ProjectError> {
            if let Some(fov) = fov {
                if !(1.0..179.0).contains(&fov) {
                    return bad(format!("camera fov_degrees {fov} out of range (1..179)"));
                }
            }
            Ok(())
        };
        match &track.motion {
            CameraMotion::Keyframed {
                position_keys,
                look_at_keys,
                fov_keys,
            } => {
                for (name, keys) in [
                    ("position_keys", position_keys),
                    ("look_at_keys", look_at_keys),
                ] {
                    if keys.is_empty() {
                        continue;
                    }
                    let track = Track::new(
                        keys.iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    track
                        .validate()
                        .map_err(|e| ProjectError::Validation(format!("camera {name}: {e}")))?;
                    if keys.iter().any(|k| !k.value.is_finite()) {
                        return bad(format!("camera {name} has a non-finite key value"));
                    }
                }
                if !fov_keys.is_empty() {
                    let track = Track::new(
                        fov_keys
                            .iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    track
                        .validate()
                        .map_err(|e| ProjectError::Validation(format!("camera fov_keys: {e}")))?;
                    for key in fov_keys {
                        check_fov(Some(key.value))?;
                    }
                }
            }
            CameraMotion::Orbit {
                center,
                look_target,
                radius_start,
                radius_end,
                height_start,
                height_end,
                angle_start_deg,
                angle_end_deg,
                fov_degrees,
            } => {
                if !center.is_finite() || !angle_start_deg.is_finite() || !angle_end_deg.is_finite()
                {
                    return bad("orbit center/angles must be finite".into());
                }
                for radius in [Some(*radius_start), *radius_end].into_iter().flatten() {
                    if !radius.is_finite() || radius <= 0.0 {
                        return bad("orbit radius must be finite and > 0".into());
                    }
                }
                for height in [Some(*height_start), *height_end].into_iter().flatten() {
                    if !height.is_finite() {
                        return bad("orbit height must be finite".into());
                    }
                }
                if let Some(target) = look_target {
                    if !known_target(target) {
                        return bad(format!(
                            "orbit look_target '{target}' is not an object or character"
                        ));
                    }
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Dolly {
                from,
                to,
                look_at,
                look_target,
                fov_degrees,
            } => {
                if !from.is_finite() || !to.is_finite() || !look_at.is_finite() {
                    return bad("dolly from/to/look_at must be finite".into());
                }
                if let Some(target) = look_target {
                    if !known_target(target) {
                        return bad(format!(
                            "dolly look_target '{target}' is not an object or character"
                        ));
                    }
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Follow {
                target,
                offset,
                smoothing,
                look_offset,
                fov_degrees,
            } => {
                if !known_target(target) {
                    return bad(format!(
                        "follow target '{target}' is not an object or character"
                    ));
                }
                if !offset.is_finite() || !look_offset.is_finite() {
                    return bad("follow offset/look_offset must be finite".into());
                }
                if !smoothing.is_finite() || !(0.0..=20.0).contains(smoothing) {
                    return bad(format!(
                        "follow smoothing {smoothing} out of range (0..=20 per second)"
                    ));
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Tracking {
                from,
                to,
                target,
                look_offset,
                fov_degrees,
            } => {
                if !known_target(target) {
                    return bad(format!(
                        "tracking target '{target}' is not an object or character"
                    ));
                }
                if !from.is_finite() || !to.is_finite() || !look_offset.is_finite() {
                    return bad("tracking from/to/look_offset must be finite".into());
                }
                check_fov(*fov_degrees)?;
            }
        }
        if let Some(shake) = &track.shake {
            if !shake.amplitude.is_finite() || shake.amplitude < 0.0 {
                return bad("camera shake amplitude must be finite and >= 0".into());
            }
            if !shake.frequency_hz.is_finite() || shake.frequency_hz <= 0.0 {
                return bad("camera shake frequency_hz must be finite and > 0".into());
            }
        }
        Ok(())
    }

    /// True for format v4 projects carrying a scene sequence.
    pub fn is_multi_scene(&self) -> bool {
        !self.scenes.is_empty()
    }

    /// Sequence total: sum of scene durations minus transition
    /// overlaps. Single-scene projects return `duration_frames`.
    pub fn computed_duration_frames(&self) -> u64 {
        if self.scenes.is_empty() {
            return self.duration_frames;
        }
        let sum: u64 = self.scenes.iter().map(|s| s.duration_frames).sum();
        let overlap: u64 = self
            .sequence_transitions
            .iter()
            .map(|t| t.duration_frames)
            .sum();
        sum.saturating_sub(overlap)
    }

    /// Global start frame of each scene (overlap-aware).
    pub fn scene_starts(&self) -> Vec<u64> {
        let mut starts = Vec::with_capacity(self.scenes.len());
        let mut cursor = 0u64;
        for (index, scene) in self.scenes.iter().enumerate() {
            starts.push(cursor);
            cursor += scene.duration_frames;
            if let Some(t) = self
                .sequence_transitions
                .iter()
                .find(|t| t.after_scene == index)
            {
                cursor = cursor.saturating_sub(t.duration_frames);
            }
        }
        starts
    }

    /// Map a global frame to scene + local frame, including
    /// cross-scene transition overlap. Pure function of frame.
    pub fn locate_frame(&self, frame: u64) -> FrameLocation {
        if self.scenes.is_empty() {
            return FrameLocation {
                scene_index: 0,
                local_frame: frame,
                transition: None,
            };
        }
        let starts = self.scene_starts();
        // Transition overlap first: frame inside [next_start,
        // outgoing_end) blends outgoing -> incoming.
        for t in &self.sequence_transitions {
            let next = t.after_scene + 1;
            if next >= self.scenes.len() {
                continue;
            }
            let overlap_start = starts[next];
            let overlap_end = starts[t.after_scene] + self.scenes[t.after_scene].duration_frames;
            if frame >= overlap_start && frame < overlap_end {
                let progress = (frame - overlap_start) as f32 / t.duration_frames.max(1) as f32;
                return FrameLocation {
                    scene_index: t.after_scene,
                    local_frame: frame - starts[t.after_scene],
                    transition: Some(TransitionLocation {
                        next_scene: next,
                        next_local_frame: frame - overlap_start,
                        progress: progress.clamp(0.0, 1.0),
                        kind: t.kind,
                        direction: t.direction,
                    }),
                };
            }
        }
        let mut index = 0usize;
        for (i, start) in starts.iter().enumerate() {
            if frame >= *start {
                index = i;
            }
        }
        FrameLocation {
            scene_index: index,
            local_frame: frame.saturating_sub(starts[index]),
            transition: None,
        }
    }

    /// Materialize one scene as a single-scene project (format v3
    /// surface) so existing render/composite/audio paths evaluate
    /// it unchanged. For single-scene projects, returns a clone.
    pub fn materialize_scene(&self, index: usize) -> Project {
        if self.scenes.is_empty() {
            return self.clone();
        }
        let scene = &self.scenes[index.min(self.scenes.len() - 1)];
        Project {
            format_version: 3,
            name: format!("{} / {}", self.name, scene.id),
            width: self.width,
            height: self.height,
            fps: self.fps,
            duration_frames: scene.duration_frames,
            background: scene.background,
            camera: scene.camera.clone(),
            lights: scene.lights.clone(),
            objects: scene.objects.clone(),
            tracks: scene.tracks.clone(),
            characters: scene.characters.clone(),
            actions: scene.actions.clone(),
            camera_track: scene.camera_track.clone(),
            audio_clips: scene.audio_clips.clone(),
            dialogue: scene.dialogue.clone(),
            subtitle_cues: scene.subtitle_cues.clone(),
            subtitle_style: self.subtitle_style.clone(),
            layers: scene.layers.clone(),
            transitions: scene.transitions.clone(),
            groups: scene.groups.clone(),
            nodes: scene.nodes.clone(),
            prefabs: self.prefabs.clone(),
            active_layers: scene.active_layers.clone(),
            scenes: Vec::new(),
            sequence_transitions: Vec::new(),
            assets: self.assets.clone(),
            look: scene.look.clone(),
            // Markers/regions are project-global (sequence
            // frames); the materialized view carries them so
            // preview/chapter code sees them. They are validated
            // only at the top level (see validate()).
            markers: self.markers.clone(),
            regions: self.regions.clone(),
            textures: self.textures.clone(),
            materials: self.materials.clone(),
            material_instances: self.material_instances.clone(),
            animation: scene.animation.clone(),
            rigs: scene.rigs.clone(),
            acting: scene.acting.clone(),
            simulation: scene.simulation.clone(),
        }
    }

    /// Chapter markers for export: scene boundaries (Wave 3)
    /// merged with timeline markers (Wave 4). Markers win ties at
    /// the same frame (an authored marker replaces the automatic
    /// scene/project chapter there), and the result is sorted by
    /// frame with strictly increasing starts, as the encoder
    /// requires. Projects without markers behave exactly as in
    /// Wave 3: one chapter per scene, or one at 0 with the
    /// project name for single-scene projects.
    pub fn chapters(&self) -> Vec<(f64, String)> {
        // Markers first so the stable sort + dedupe keeps them on
        // frame ties against automatic chapters.
        let mut by_frame: Vec<(u64, String)> = self
            .markers
            .iter()
            .map(|marker| (marker.frame, marker.name.clone()))
            .collect();
        if self.scenes.is_empty() {
            by_frame.push((0, self.name.clone()));
        } else {
            let starts = self.scene_starts();
            for (i, scene) in self.scenes.iter().enumerate() {
                let title = if scene.name.trim().is_empty() {
                    scene.id.clone()
                } else {
                    scene.name.clone()
                };
                by_frame.push((starts[i], title));
            }
        }
        by_frame.sort_by_key(|(frame, _)| *frame);
        by_frame.dedup_by(|later, earlier| later.0 == earlier.0);
        by_frame
            .into_iter()
            .map(|(frame, title)| (frame as f64 / self.fps.max(1) as f64, title))
            .collect()
    }

    /// Every non-empty entity UID in the project.
    pub fn all_uids(&self) -> Vec<&str> {
        fn collect<'a>(out: &mut Vec<&'a str>, uid: &'a str) {
            if !uid.is_empty() {
                out.push(uid);
            }
        }
        #[allow(clippy::too_many_arguments)]
        fn scene_uids<'a>(
            out: &mut Vec<&'a str>,
            objects: &'a [SceneObject],
            tracks: &'a [AnimationTrack],
            characters: &'a [Character],
            actions: &'a [ActionClip],
            audio: &'a [AudioClip],
            dialogue: &'a [DialogueLine],
            cues: &'a [SubtitleCue],
            layers: &'a [Layer],
            transitions: &'a [Transition],
            groups: &'a [Group],
            nodes: &'a [SceneNode],
        ) {
            for e in objects {
                collect(out, &e.uid);
            }
            for e in tracks {
                collect(out, &e.uid);
            }
            for e in characters {
                collect(out, &e.uid);
            }
            for e in actions {
                collect(out, &e.uid);
            }
            for e in audio {
                collect(out, &e.uid);
            }
            for e in dialogue {
                collect(out, &e.uid);
            }
            for e in cues {
                collect(out, &e.uid);
            }
            for e in layers {
                collect(out, &e.uid);
            }
            for e in transitions {
                collect(out, &e.uid);
            }
            for e in groups {
                collect(out, &e.uid);
            }
            for e in nodes {
                collect(out, &e.uid);
            }
        }
        let mut out = Vec::new();
        scene_uids(
            &mut out,
            &self.objects,
            &self.tracks,
            &self.characters,
            &self.actions,
            &self.audio_clips,
            &self.dialogue,
            &self.subtitle_cues,
            &self.layers,
            &self.transitions,
            &self.groups,
            &self.nodes,
        );
        for scene in &self.scenes {
            collect(&mut out, &scene.uid);
            scene_uids(
                &mut out,
                &scene.objects,
                &scene.tracks,
                &scene.characters,
                &scene.actions,
                &scene.audio_clips,
                &scene.dialogue,
                &scene.subtitle_cues,
                &scene.layers,
                &scene.transitions,
                &scene.groups,
                &scene.nodes,
            );
        }
        for t in &self.sequence_transitions {
            collect(&mut out, &t.uid);
        }
        for a in &self.assets {
            collect(&mut out, &a.uid);
        }
        for marker in &self.markers {
            collect(&mut out, &marker.uid);
        }
        for region in &self.regions {
            collect(&mut out, &region.uid);
        }
        for prefab in &self.prefabs {
            collect(&mut out, &prefab.uid);
            for node in &prefab.nodes {
                collect(&mut out, &node.uid);
            }
        }
        fn light_uids<'a>(out: &mut Vec<&'a str>, lights: &'a Lights) {
            for light in &lights.point {
                if !light.uid.is_empty() {
                    out.push(&light.uid);
                }
            }
            for light in &lights.spot {
                if !light.uid.is_empty() {
                    out.push(&light.uid);
                }
            }
        }
        light_uids(&mut out, &self.lights);
        for scene in &self.scenes {
            light_uids(&mut out, &scene.lights);
        }
        out
    }

    /// Assign deterministic UIDs to every entity missing one.
    /// Existing UIDs are preserved. Returns how many were assigned.
    pub fn ensure_uids(&mut self) -> usize {
        fn assign(uid: &mut String, kind: &str, seed: String, count: &mut usize) {
            if uid.is_empty() {
                *uid = stable_uid(kind, &seed);
                *count += 1;
            }
        }
        #[allow(clippy::too_many_arguments)]
        fn scene_assign(
            prefix: &str,
            objects: &mut [SceneObject],
            tracks: &mut [AnimationTrack],
            characters: &mut [Character],
            actions: &mut [ActionClip],
            audio: &mut [AudioClip],
            dialogue: &mut [DialogueLine],
            cues: &mut [SubtitleCue],
            layers: &mut [Layer],
            transitions: &mut [Transition],
            groups: &mut [Group],
            nodes: &mut [SceneNode],
            count: &mut usize,
        ) {
            for e in objects {
                assign(&mut e.uid, "object", format!("{prefix}/{}", e.id), count);
            }
            for (i, e) in tracks.iter_mut().enumerate() {
                assign(
                    &mut e.uid,
                    "track",
                    format!("{prefix}/{}/{}", e.target, i),
                    count,
                );
            }
            for e in characters {
                assign(&mut e.uid, "character", format!("{prefix}/{}", e.id), count);
            }
            for (i, e) in actions.iter_mut().enumerate() {
                assign(
                    &mut e.uid,
                    "action",
                    format!("{prefix}/{}/{}@{}", e.character, e.clip, i),
                    count,
                );
            }
            for e in audio {
                assign(&mut e.uid, "audio", format!("{prefix}/{}", e.id), count);
            }
            for (i, e) in dialogue.iter_mut().enumerate() {
                assign(
                    &mut e.uid,
                    "dialogue",
                    format!("{prefix}/{}@{}", e.start_frame, i),
                    count,
                );
            }
            for (i, e) in cues.iter_mut().enumerate() {
                assign(
                    &mut e.uid,
                    "cue",
                    format!("{prefix}/{}@{}", e.start_frame, i),
                    count,
                );
            }
            for e in layers {
                assign(&mut e.uid, "layer", format!("{prefix}/{}", e.id), count);
            }
            for (i, e) in transitions.iter_mut().enumerate() {
                assign(
                    &mut e.uid,
                    "transition",
                    format!("{prefix}/{}@{}", e.start_frame, i),
                    count,
                );
            }
            for e in groups {
                assign(&mut e.uid, "group", format!("{prefix}/{}", e.id), count);
            }
            for e in nodes {
                assign(
                    &mut e.uid,
                    "node",
                    format!("{prefix}/{}:{}", e.kind.as_str(), e.name),
                    count,
                );
            }
        }
        let mut count = 0usize;
        scene_assign(
            "main",
            &mut self.objects,
            &mut self.tracks,
            &mut self.characters,
            &mut self.actions,
            &mut self.audio_clips,
            &mut self.dialogue,
            &mut self.subtitle_cues,
            &mut self.layers,
            &mut self.transitions,
            &mut self.groups,
            &mut self.nodes,
            &mut count,
        );
        for scene in &mut self.scenes {
            assign(&mut scene.uid, "scene", scene.id.clone(), &mut count);
            let prefix = scene.id.clone();
            scene_assign(
                &prefix,
                &mut scene.objects,
                &mut scene.tracks,
                &mut scene.characters,
                &mut scene.actions,
                &mut scene.audio_clips,
                &mut scene.dialogue,
                &mut scene.subtitle_cues,
                &mut scene.layers,
                &mut scene.transitions,
                &mut scene.groups,
                &mut scene.nodes,
                &mut count,
            );
        }
        for t in &mut self.sequence_transitions {
            assign(
                &mut t.uid,
                "seqtransition",
                format!("after-{}", t.after_scene),
                &mut count,
            );
        }
        for a in &mut self.assets {
            assign(&mut a.uid, "asset", a.path.clone(), &mut count);
        }
        for (i, marker) in self.markers.iter_mut().enumerate() {
            assign(
                &mut marker.uid,
                "marker",
                format!("{}@{}#{}", marker.name, marker.frame, i),
                &mut count,
            );
        }
        for (i, region) in self.regions.iter_mut().enumerate() {
            assign(
                &mut region.uid,
                "region",
                format!(
                    "{}@{}..{}#{}",
                    region.name, region.start_frame, region.end_frame, i
                ),
                &mut count,
            );
        }
        fn light_assign(prefix: &str, lights: &mut Lights, count: &mut usize) {
            for (i, light) in lights.point.iter_mut().enumerate() {
                if light.uid.is_empty() {
                    light.uid = stable_uid("pointlight", &format!("{prefix}/{}#{i}", light.id));
                    *count += 1;
                }
            }
            for (i, light) in lights.spot.iter_mut().enumerate() {
                if light.uid.is_empty() {
                    light.uid = stable_uid("spotlight", &format!("{prefix}/{}#{i}", light.id));
                    *count += 1;
                }
            }
        }
        light_assign("main", &mut self.lights, &mut count);
        for scene in &mut self.scenes {
            let prefix = scene.id.clone();
            light_assign(&prefix, &mut scene.lights, &mut count);
        }
        for prefab in &mut self.prefabs {
            assign(&mut prefab.uid, "prefab", prefab.id.clone(), &mut count);
            for node in &mut prefab.nodes {
                assign(
                    &mut node.uid,
                    "node",
                    format!("prefab:{}/{}:{}", prefab.id, node.kind.as_str(), node.name),
                    &mut count,
                );
            }
        }
        self.normalize_node_parents();
        count
    }

    /// Rewrite node parent references given as names to UIDs
    /// (authoring convenience; saved form is always UIDs).
    /// Unknown references are left untouched for validation.
    pub fn normalize_node_parents(&mut self) {
        fn normalize(nodes: &mut [SceneNode]) {
            let by_name: std::collections::HashMap<String, String> = nodes
                .iter()
                .filter(|n| !n.uid.is_empty())
                .map(|n| (n.name.clone(), n.uid.clone()))
                .collect();
            for node in nodes {
                if let Some(parent) = &node.parent {
                    if let Some(uid) = by_name.get(parent) {
                        node.parent = Some(uid.clone());
                    }
                }
            }
        }
        normalize(&mut self.nodes);
        for scene in &mut self.scenes {
            normalize(&mut scene.nodes);
        }
        for prefab in &mut self.prefabs {
            normalize(&mut prefab.nodes);
        }
    }

    /// All asset paths referenced by entities (characters, audio,
    /// dialogue, image layers, subtitle font), canonicalized,
    /// deduplicated, sorted.
    pub fn referenced_asset_paths(&self) -> Vec<String> {
        fn collect(
            out: &mut Vec<String>,
            characters: &[Character],
            audio: &[AudioClip],
            dialogue: &[DialogueLine],
            layers: &[Layer],
        ) {
            for c in characters {
                out.push(canonical_asset_path(&c.asset));
            }
            for a in audio {
                out.push(canonical_asset_path(&a.file));
            }
            for d in dialogue {
                if let Some(audio) = &d.audio {
                    out.push(canonical_asset_path(audio));
                }
            }
            for layer in layers {
                if let LayerKind::Image { asset } = &layer.kind {
                    out.push(canonical_asset_path(asset));
                }
            }
        }
        let mut out = Vec::new();
        collect(
            &mut out,
            &self.characters,
            &self.audio_clips,
            &self.dialogue,
            &self.layers,
        );
        for scene in &self.scenes {
            collect(
                &mut out,
                &scene.characters,
                &scene.audio_clips,
                &scene.dialogue,
                &scene.layers,
            );
        }
        fn node_assets(out: &mut Vec<String>, nodes: &[SceneNode]) {
            for node in nodes {
                match &node.kind {
                    NodeKind::Character { asset, .. } | NodeKind::Sprite { asset, .. } => {
                        out.push(canonical_asset_path(asset));
                    }
                    NodeKind::Audio {
                        clip: Some(asset), ..
                    } => out.push(canonical_asset_path(asset)),
                    NodeKind::Rig {
                        skeleton_asset: Some(asset),
                        ..
                    } => out.push(canonical_asset_path(asset)),
                    _ => {}
                }
                for component in &node.components {
                    match component {
                        NodeComponent::Audio {
                            clip: Some(clip), ..
                        } => out.push(canonical_asset_path(clip)),
                        NodeComponent::Script { script, .. }
                            if script.contains('/') || script.contains('.') =>
                        {
                            out.push(canonical_asset_path(script));
                        }
                        _ => {}
                    }
                }
            }
        }
        node_assets(&mut out, &self.nodes);
        for scene in &self.scenes {
            node_assets(&mut out, &scene.nodes);
        }
        for prefab in &self.prefabs {
            node_assets(&mut out, &prefab.nodes);
            for dependency in &prefab.dependencies {
                if dependency.contains('/') || dependency.contains('.') {
                    out.push(canonical_asset_path(dependency));
                }
            }
        }
        // Wave 11: texture registry, environment map and LUT
        // files are referenced assets too.
        for texture in &self.textures {
            out.push(canonical_asset_path(&texture.path));
        }
        let look_assets = |look: &LookSettings, out: &mut Vec<String>| {
            if let Some(path) = look
                .environment
                .as_ref()
                .and_then(|env| env.map_path.as_ref())
            {
                out.push(canonical_asset_path(path));
            }
            if let Some(lut) = &look.lut {
                out.push(canonical_asset_path(&lut.path));
            }
        };
        look_assets(&self.look, &mut out);
        for scene in &self.scenes {
            look_assets(&scene.look, &mut out);
        }
        if let Some(font) = self
            .subtitle_style
            .as_ref()
            .and_then(|s| s.font_file.as_ref())
        {
            out.push(canonical_asset_path(font));
        }
        out.sort();
        out.dedup();
        out
    }

    /// Verify asset inventory against files on disk: every listed
    /// asset exists and (when a hash is recorded) matches its
    /// SHA-256. Returns human-readable problems; empty = clean.
    pub fn verify_assets(&self, project_dir: &Path) -> Vec<String> {
        let mut problems = Vec::new();
        for asset in &self.assets {
            let path = project_dir.join(&asset.path);
            match std::fs::read(&path) {
                Ok(bytes) => {
                    if let Some(expected) = &asset.sha256 {
                        let actual = sha256_hex(&bytes);
                        if &actual != expected {
                            problems.push(format!(
                                "asset '{}' ({}) SHA-256 mismatch: recorded {expected}, actual {actual}",
                                asset.id, asset.path
                            ));
                        }
                    }
                }
                Err(e) => problems.push(format!(
                    "asset '{}' ({}) cannot be read: {e}",
                    asset.id, asset.path
                )),
            }
        }
        problems
    }

    /// Stepwise migration to format v4: v1 -> v2 -> v3 -> v4.
    /// Each step only adds defaults; the final step wraps the
    /// single scene into a one-scene sequence, assigns stable
    /// UIDs, and builds the asset inventory (hashes filled when
    /// `project_dir` is given and files exist). Rendering the
    /// migrated project must match the original pixel-for-pixel
    /// (golden-statistics proof in CI).
    pub fn migrate_to_v4(&self, project_dir: Option<&Path>) -> Result<Project, ProjectError> {
        let mut project = self.clone();
        // v1 -> v2, v2 -> v3: fields already default-filled by serde.
        if project.format_version < 4 {
            project.format_version = 4;
        }
        if project.scenes.is_empty() {
            let scene = Scene {
                uid: stable_uid("scene", "scene-1"),
                id: "scene-1".to_string(),
                name: project.name.clone(),
                duration_frames: project.duration_frames,
                background: project.background,
                camera: project.camera.clone(),
                lights: project.lights.clone(),
                objects: std::mem::take(&mut project.objects),
                tracks: std::mem::take(&mut project.tracks),
                characters: std::mem::take(&mut project.characters),
                actions: std::mem::take(&mut project.actions),
                camera_track: project.camera_track.take(),
                audio_clips: std::mem::take(&mut project.audio_clips),
                dialogue: std::mem::take(&mut project.dialogue),
                subtitle_cues: std::mem::take(&mut project.subtitle_cues),
                layers: std::mem::take(&mut project.layers),
                transitions: std::mem::take(&mut project.transitions),
                groups: std::mem::take(&mut project.groups),
                nodes: std::mem::take(&mut project.nodes),
                active_layers: std::mem::take(&mut project.active_layers),
                look: project.look.clone(),
                animation: std::mem::take(&mut project.animation),
                rigs: std::mem::take(&mut project.rigs),
                acting: std::mem::take(&mut project.acting),
                simulation: std::mem::take(&mut project.simulation),
            };
            project.scenes = vec![scene];
        }
        project.duration_frames = project.computed_duration_frames();
        project.ensure_uids();
        if project.assets.is_empty() {
            for path in project.referenced_asset_paths() {
                let sha256 = project_dir.and_then(|dir| {
                    std::fs::read(dir.join(&path))
                        .ok()
                        .map(|bytes| sha256_hex(&bytes))
                });
                let id = path.rsplit('/').next().unwrap_or(&path).to_string();
                project.assets.push(AssetRef {
                    uid: stable_uid("asset", &path),
                    id,
                    path,
                    sha256,
                    kind: String::new(),
                    metadata: None,
                });
            }
        }
        project.validate()?;
        Ok(project)
    }

    /// Downgrade a one-scene v4 project back to v3 (the reverse
    /// migration). Multi-scene projects cannot downgrade; the
    /// error says so instead of silently dropping scenes.
    pub fn downgrade_to_v3(&self) -> Result<Project, ProjectError> {
        // The world model is v4-only: refuse rather than silently
        // dropping nodes/prefabs (RM-1199).
        if !self.nodes.is_empty()
            || !self.prefabs.is_empty()
            || !self.active_layers.is_empty()
            || self
                .scenes
                .iter()
                .any(|scene| !scene.nodes.is_empty() || !scene.active_layers.is_empty())
        {
            return Err(ProjectError::Validation(
                "cannot downgrade to format v3: project uses the v4 scene graph (nodes/prefabs)"
                    .into(),
            ));
        }
        if !self.acting.is_empty() || self.scenes.iter().any(|scene| !scene.acting.is_empty()) {
            return Err(ProjectError::Validation(
                "cannot downgrade to format v3: project uses the Wave 14 acting system".into(),
            ));
        }
        if !self.simulation.is_empty()
            || self.scenes.iter().any(|scene| !scene.simulation.is_empty())
        {
            return Err(ProjectError::Validation(
                "cannot downgrade to format v3: project uses the Wave 15 simulation system".into(),
            ));
        }
        if self.scenes.len() > 1 {
            return Err(ProjectError::Validation(format!(
                "cannot downgrade a {}-scene project to format v3 (single-scene only)",
                self.scenes.len()
            )));
        }
        if self.scenes.is_empty() {
            let mut project = self.clone();
            project.format_version = 3;
            project.assets.clear();
            project.sequence_transitions.clear();
            project.groups.clear();
            project.validate()?;
            return Ok(project);
        }
        let mut project = self.materialize_scene(0);
        project.name = self.name.clone();
        project.assets.clear();
        project.groups.clear();
        project.validate()?;
        Ok(project)
    }

    /// Group chain for a parent id, outermost first. Cycles and
    /// unknown parents yield the partial chain (validation rejects
    /// them before rendering).
    pub fn group_chain(&self, parent: Option<&str>) -> Vec<&Group> {
        let mut chain = Vec::new();
        let mut current = parent;
        let mut guard = 0;
        while let Some(id) = current {
            guard += 1;
            if guard > 64 {
                break;
            }
            match self.groups.iter().find(|g| g.id == id) {
                Some(group) => {
                    chain.push(group);
                    current = group.parent.as_deref();
                }
                None => break,
            }
        }
        chain.reverse();
        chain
    }

    /// Effective visibility: own flag and every ancestor group.
    pub fn entity_visible(&self, visible: bool, parent: Option<&str>) -> bool {
        visible && self.group_chain(parent).iter().all(|g| g.visible)
    }

    /// Compose a local transform with its group chain.
    pub fn world_transform(&self, local: Transform, parent: Option<&str>) -> Transform {
        let mut result = local;
        for group in self.group_chain(parent).into_iter().rev() {
            result = compose_transform(group.transform, result);
        }
        result
    }

    /// Object transform at an exact frame, with animation tracks applied.
    pub fn evaluated_transform(&self, object: &SceneObject, frame: u64) -> Transform {
        let mut transform = object.transform;
        for track in self.tracks.iter().filter(|t| t.target == object.id) {
            let value = Vec3::from_array(track.to_track().sample_frame(frame, self.fps));
            match track.property {
                AnimatedProperty::Position => transform.position = value,
                AnimatedProperty::RotationEulerDeg => transform.rotation_euler_deg = value,
                AnimatedProperty::Scale => transform.scale = value,
            }
        }
        let transform = self.apply_animation_transform(&object.id, transform, frame);
        self.world_transform(transform, object.parent.as_deref())
    }

    /// World position of a camera target (object with tracks applied,
    /// or character placement) at an exact frame. Character root
    /// motion is not included: targets track placement, documented
    /// in docs/CAMERA_SYSTEM.md.
    pub fn target_position(&self, id: &str, frame: u64) -> Option<Vec3> {
        if let Some(object) = self.objects.iter().find(|o| o.id == id) {
            return Some(self.evaluated_transform(object, frame).position);
        }
        if let Some(character) = self.characters.iter().find(|c| c.id == id) {
            let transform =
                self.apply_animation_transform(&character.id, character.transform, frame);
            return Some(
                self.world_transform(transform, character.parent.as_deref())
                    .position,
            );
        }
        // Wave 9: camera look targets may name a scene node.
        let evaluation = self.node_evaluation(frame);
        evaluation.get(id).map(|node| node.world_position())
    }

    /// Evaluate the scene graph (Wave 9) at a frame: authored
    /// nodes expanded through prefabs, world transforms/bounds
    /// computed, animation tracks targeting node names applied
    /// to their local transforms. Assumes a validated project.
    pub fn node_evaluation(&self, frame: u64) -> WorldEvaluation {
        let mut overrides: std::collections::HashMap<String, Transform> =
            std::collections::HashMap::new();
        for node in &self.nodes {
            let mut transform = node.transform;
            let mut touched = false;
            for track in self.tracks.iter().filter(|t| t.target == node.name) {
                let value = Vec3::from_array(track.to_track().sample_frame(frame, self.fps));
                match track.property {
                    AnimatedProperty::Position => transform.position = value,
                    AnimatedProperty::RotationEulerDeg => transform.rotation_euler_deg = value,
                    AnimatedProperty::Scale => transform.scale = value,
                }
                touched = true;
            }
            if !self.animation.is_empty() {
                let animated = self.apply_animation_transform(&node.name, transform, frame);
                if animated != transform {
                    transform = animated;
                    touched = true;
                }
            }
            if touched {
                overrides.insert(node.identity().to_string(), transform);
            }
        }
        world::evaluate_nodes(&self.nodes, &self.prefabs, &overrides)
    }

    /// Node counts + evaluation counters for this (single-scene)
    /// project at a frame.
    pub fn scene_stats(&self, frame: u64) -> WorldStats {
        self.node_evaluation(frame).stats
    }

    /// Whether a node's layers pass the active-layer filter:
    /// empty active set renders everything; an unlayered node
    /// always renders; otherwise intersection is required.
    pub fn node_layer_active(&self, node: &SceneNode) -> bool {
        self.layers_active(&node.layers)
    }

    /// Active-layer test for a node's layer list.
    pub fn layers_active(&self, layers: &[String]) -> bool {
        self.active_layers.is_empty()
            || layers.is_empty()
            || layers
                .iter()
                .any(|layer| self.active_layers.contains(layer))
    }

    /// The active camera node, if any (first in evaluation order
    /// with `active: true`, visible and render-enabled).
    pub fn active_camera_node(&self, frame: u64) -> Option<EvaluatedNode> {
        self.node_evaluation(frame).nodes.into_iter().find(|e| {
            matches!(e.kind, NodeKind::Camera { active: true, .. }) && e.visible && e.render_enabled
        })
    }

    /// Lights for rendering: legacy lights merged with visible,
    /// render-enabled, layer-active light nodes. With no light
    /// nodes this returns the legacy lights unchanged, so older
    /// projects render bit-identically.
    fn effective_lights_base(&self, frame: u64) -> Lights {
        let mut lights = self.lights.clone();
        if self.nodes.is_empty() {
            // Wave 11 light mixer solo/mute (RM-1279); identity
            // when nothing is muted/soloed.
            return materials::apply_light_mixer(&lights);
        }
        let evaluation = self.node_evaluation(frame);
        for entry in &evaluation.nodes {
            let NodeKind::Light {
                light,
                color,
                intensity,
                range,
                direction,
                inner_cone_degrees: inner_cone_deg,
                outer_cone_degrees: outer_cone_deg,
                cast_shadow,
                area_size,
            } = &entry.kind
            else {
                continue;
            };
            if !entry.visible || !entry.render_enabled || !self.layers_active(&entry.layers) {
                continue;
            }
            let position = entry.world_transform.position;
            let travel = rotate_euler_deg(*direction, entry.world_transform.rotation_euler_deg);
            match light {
                LightKind::Point => {
                    lights.point.push(PointLight {
                        uid: entry.uid.clone(),
                        id: entry.name.clone(),
                        position,
                        color: *color,
                        intensity: *intensity,
                        range: *range,
                        ..Default::default()
                    });
                }
                LightKind::Area => {
                    // Wave 11: real rectangular area light
                    // (RM-1272), extent from the node payload.
                    lights.area.push(AreaLight {
                        uid: entry.uid.clone(),
                        id: entry.name.clone(),
                        position,
                        direction: travel,
                        width: if area_size.x > 0.0 { area_size.x } else { 1.0 },
                        height: if area_size.y > 0.0 { area_size.y } else { 1.0 },
                        color: *color,
                        intensity: *intensity,
                        range: *range,
                        ..Default::default()
                    });
                }
                LightKind::Spot => {
                    lights.spot.push(SpotLight {
                        uid: entry.uid.clone(),
                        id: entry.name.clone(),
                        position,
                        direction: travel,
                        color: *color,
                        intensity: *intensity,
                        range: *range,
                        inner_cone_degrees: *inner_cone_deg,
                        outer_cone_degrees: *outer_cone_deg,
                        ..Default::default()
                    });
                }
                LightKind::Ambient => {
                    lights.ambient.color = Color::new(
                        (lights.ambient.color.r + color.r * intensity).clamp(0.0, 1.0),
                        (lights.ambient.color.g + color.g * intensity).clamp(0.0, 1.0),
                        (lights.ambient.color.b + color.b * intensity).clamp(0.0, 1.0),
                        1.0,
                    );
                }
                LightKind::Directional => {
                    if lights.directional.is_none() {
                        // Legacy directional direction points TOWARD
                        // the light; node direction is travel.
                        lights.directional = Some(DirectionalLight {
                            direction: Vec3::new(-travel.x, -travel.y, -travel.z),
                            color: *color,
                            intensity: *intensity,
                            cast_shadow: *cast_shadow,
                            shadow_bias: default_shadow_bias(),
                            shadow_extent: default_shadow_extent(),
                            ..Default::default()
                        });
                    }
                }
            }
        }
        materials::apply_light_mixer(&lights)
    }

    /// Lights with Wave 12 unified animation applied
    /// (`<light>.intensity|color|position|direction|range`,
    /// `directional.*`, `ambient.*`).
    pub fn effective_lights(&self, frame: u64) -> Lights {
        let mut lights = self.effective_lights_base(frame);
        if self.animation.is_empty() {
            return lights;
        }
        let values = self.animation_values(frame);
        let scalar = |path: &str| values.get(path).and_then(|v| v.as_scalar());
        let color = |path: &str| {
            values
                .get(path)
                .and_then(|v| v.as_color())
                .map(|c| Color::new(c[0], c[1], c[2], c[3]))
        };
        let vec3 = |path: &str| {
            values
                .get(path)
                .and_then(|v| v.as_vec3())
                .map(Vec3::from_array)
        };
        if let Some(dir) = &mut lights.directional {
            let id = if dir.id.is_empty() {
                "directional".to_string()
            } else {
                dir.id.clone()
            };
            if let Some(v) = scalar(&format!("{id}.intensity")) {
                dir.intensity = v.max(0.0);
            }
            if let Some(c) = color(&format!("{id}.color")) {
                dir.color = c;
            }
            if let Some(v) = vec3(&format!("{id}.direction")) {
                dir.direction = v;
            }
        }
        if let Some(v) = scalar("ambient.intensity") {
            lights.ambient.intensity = v.max(0.0);
        }
        if let Some(c) = color("ambient.color") {
            lights.ambient.color = c;
        }
        for light in &mut lights.point {
            if let Some(v) = scalar(&format!("{}.intensity", light.id)) {
                light.intensity = v.max(0.0);
            }
            if let Some(c) = color(&format!("{}.color", light.id)) {
                light.color = c;
            }
            if let Some(v) = vec3(&format!("{}.position", light.id)) {
                light.position = v;
            }
            if let Some(v) = scalar(&format!("{}.range", light.id)) {
                light.range = v.max(0.0);
            }
        }
        for light in &mut lights.spot {
            if let Some(v) = scalar(&format!("{}.intensity", light.id)) {
                light.intensity = v.max(0.0);
            }
            if let Some(c) = color(&format!("{}.color", light.id)) {
                light.color = c;
            }
            if let Some(v) = vec3(&format!("{}.position", light.id)) {
                light.position = v;
            }
            if let Some(v) = vec3(&format!("{}.direction", light.id)) {
                light.direction = v;
            }
        }
        for light in &mut lights.area {
            if let Some(v) = scalar(&format!("{}.intensity", light.id)) {
                light.intensity = v.max(0.0);
            }
            if let Some(c) = color(&format!("{}.color", light.id)) {
                light.color = c;
            }
            if let Some(v) = vec3(&format!("{}.position", light.id)) {
                light.position = v;
            }
        }
        lights
    }

    /// Camera with Wave 12 shot assignment + unified
    /// animation (`camera.position|look_at|fov_degrees`)
    /// applied over the legacy camera track.
    pub fn evaluated_camera(&self, frame: u64) -> Camera {
        let mut camera = self.evaluated_camera_base(frame);
        if self.animation.is_empty() {
            return camera;
        }
        // Shot camera assignment (RM-1322): a named camera
        // node supplies the shot framing.
        if let Some(shot) = self.animation.shot_at(frame) {
            if !shot.camera.is_empty() {
                if let Some(entry) = self.node_evaluation(frame).get(&shot.camera) {
                    camera.position = entry.world_position();
                    if let NodeKind::Camera {
                        fov_degrees,
                        look_at,
                        ..
                    } = entry.kind
                    {
                        camera.fov_degrees = fov_degrees;
                        if let Some(target) = look_at {
                            camera.look_at = target;
                        }
                    }
                } else if let Some(pos) = self.entity_position(&shot.camera, frame) {
                    camera.position = pos;
                }
            }
        }
        let values = self.animation_values(frame);
        if let Some(rm_animation::AnimValue::Vec3(v)) = values.get("camera.position") {
            camera.position = Vec3::from_array(*v);
        }
        if let Some(rm_animation::AnimValue::Vec3(v)) = values.get("camera.look_at") {
            camera.look_at = Vec3::from_array(*v);
        }
        if let Some(v) = values.get("camera.fov_degrees").and_then(|v| v.as_scalar()) {
            camera.fov_degrees = v.clamp(1.0, 179.0);
        }
        camera
    }

    /// Camera at an exact frame: static camera with the camera
    /// track (motion preset + shake) applied. Pure function of the
    /// frame number; safe for chunked rendering in any order.
    fn evaluated_camera_base(&self, frame: u64) -> Camera {
        let mut camera = self.camera.clone();
        // Wave 9: an active camera node supplies the base shot
        // (position/look-at/fov/near/far); the camera track, when
        // present, still animates on top. No camera node = the
        // legacy static camera, unchanged.
        if let Some(entry) = self.active_camera_node(frame) {
            if let NodeKind::Camera {
                fov_degrees,
                near,
                far,
                look_at,
                projection,
                ortho_half_height,
                ..
            } = entry.kind
            {
                camera.position = entry.world_position();
                if let Some(target) = look_at {
                    camera.look_at = target;
                }
                camera.fov_degrees = fov_degrees;
                camera.near = near;
                camera.far = far;
                camera.projection = projection;
                camera.ortho_half_height = ortho_half_height;
            }
        }
        let Some(track) = &self.camera_track else {
            return camera;
        };
        let duration = track.duration_frames.unwrap_or(self.duration_frames);
        let progress = if frame <= track.start_frame {
            0.0
        } else {
            ((frame - track.start_frame) as f32 / duration.saturating_sub(1).max(1) as f32)
                .clamp(0.0, 1.0)
        };
        // Presets ease in/out; keyframed tracks carry their own easing.
        let eased = Easing::Smoothstep.apply(progress);

        match &track.motion {
            CameraMotion::Keyframed {
                position_keys,
                look_at_keys,
                fov_keys,
            } => {
                if !position_keys.is_empty() {
                    camera.position =
                        Vec3::from_array(vec3_track(position_keys).sample_frame(frame, self.fps));
                }
                if !look_at_keys.is_empty() {
                    camera.look_at =
                        Vec3::from_array(vec3_track(look_at_keys).sample_frame(frame, self.fps));
                }
                if !fov_keys.is_empty() {
                    let track = Track::new(
                        fov_keys
                            .iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    camera.fov_degrees = track.sample_frame(frame, self.fps);
                }
            }
            CameraMotion::Orbit {
                center,
                look_target,
                radius_start,
                radius_end,
                height_start,
                height_end,
                angle_start_deg,
                angle_end_deg,
                fov_degrees,
            } => {
                let focus = look_target
                    .as_deref()
                    .and_then(|id| self.target_position(id, frame))
                    .unwrap_or(*center);
                let radius =
                    radius_start + (radius_end.unwrap_or(*radius_start) - radius_start) * eased;
                let height =
                    height_start + (height_end.unwrap_or(*height_start) - height_start) * eased;
                let angle =
                    (angle_start_deg + (angle_end_deg - angle_start_deg) * eased).to_radians();
                camera.position = Vec3::new(
                    focus.x + angle.sin() * radius,
                    focus.y + height,
                    focus.z + angle.cos() * radius,
                );
                camera.look_at = focus;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Dolly {
                from,
                to,
                look_at,
                look_target,
                fov_degrees,
            } => {
                camera.position = from.lerp(*to, eased);
                camera.look_at = look_target
                    .as_deref()
                    .and_then(|id| self.target_position(id, frame))
                    .unwrap_or(*look_at);
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Follow {
                target,
                offset,
                smoothing,
                look_offset,
                fov_degrees,
            } => {
                let target_pos = self.target_position(target, frame).unwrap_or(Vec3::ZERO);
                camera.position = if *smoothing <= 0.0 {
                    target_pos + *offset
                } else {
                    // Frame-exact smoothing: integrate from frame 0
                    // every evaluation. Deterministic in any render
                    // order; cost O(frame) per frame.
                    let alpha = 1.0 - (-smoothing / self.fps as f32).exp();
                    let mut pos = self.target_position(target, 0).unwrap_or(Vec3::ZERO) + *offset;
                    for f in 1..=frame {
                        let desired =
                            self.target_position(target, f).unwrap_or(Vec3::ZERO) + *offset;
                        pos = pos.lerp(desired, alpha);
                    }
                    pos
                };
                camera.look_at = target_pos + *look_offset;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Tracking {
                from,
                to,
                target,
                look_offset,
                fov_degrees,
            } => {
                camera.position = from.lerp(*to, eased);
                camera.look_at =
                    self.target_position(target, frame).unwrap_or(Vec3::ZERO) + *look_offset;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
        }

        if let Some(shake) = &track.shake {
            let t = frame as f64 / self.fps as f64;
            let offset = shake_offset(shake, t);
            camera.position = camera.position + offset;
            camera.look_at = camera.look_at + offset.scale(0.5);
        }
        camera
    }
}

fn vec3_track(keys: &[Vec3Keyframe]) -> Track<[f32; 3]> {
    Track::new(
        keys.iter()
            .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
            .collect(),
        LoopMode::Once,
    )
}

/// Deterministic value-noise shake offset in [-amplitude, amplitude]
/// per axis. Hash-based; no RNG state, so frame order cannot matter.
fn shake_offset(shake: &CameraShake, time_seconds: f64) -> Vec3 {
    let cell = time_seconds * shake.frequency_hz as f64;
    let axis = |salt: u64| {
        let i = cell.floor();
        let frac = (cell - i) as f32;
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        let a = hash_unit(shake.seed ^ salt, i as i64);
        let b = hash_unit(shake.seed ^ salt, i as i64 + 1);
        (a + (b - a) * smooth) * shake.amplitude
    };
    Vec3::new(axis(0xA53A_9D01), axis(0x5C3B_7E29), axis(0x1F2D_4B67))
}

/// SplitMix64-style hash to a value in [-1, 1].
fn hash_unit(seed: u64, cell: i64) -> f32 {
    let mut z = seed.wrapping_add((cell as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
}

/// Canonical form of a project-relative asset path: forward
/// slashes, no `.` components, no duplicate separators.
pub fn canonical_asset_path(asset: &str) -> String {
    asset
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// Compose parent * child transforms (euler XYZ degrees).
pub fn compose_transform(parent: Transform, child: Transform) -> Transform {
    let scaled = Vec3::new(
        child.position.x * parent.scale.x,
        child.position.y * parent.scale.y,
        child.position.z * parent.scale.z,
    );
    Transform {
        position: parent.position + rotate_euler_deg(scaled, parent.rotation_euler_deg),
        rotation_euler_deg: parent.rotation_euler_deg + child.rotation_euler_deg,
        scale: Vec3::new(
            parent.scale.x * child.scale.x,
            parent.scale.y * child.scale.y,
            parent.scale.z * child.scale.z,
        ),
    }
}

/// Rotate a vector by euler angles in degrees, applied X then Y
/// then Z (matching the renderer's model matrix convention).
pub fn rotate_euler_deg(v: Vec3, euler_deg: Vec3) -> Vec3 {
    let (x, y, z) = (
        euler_deg.x.to_radians(),
        euler_deg.y.to_radians(),
        euler_deg.z.to_radians(),
    );
    // X axis
    let v = Vec3::new(
        v.x,
        v.y * x.cos() - v.z * x.sin(),
        v.y * x.sin() + v.z * x.cos(),
    );
    // Y axis
    let v = Vec3::new(
        v.x * y.cos() + v.z * y.sin(),
        v.y,
        -v.x * y.sin() + v.z * y.cos(),
    );
    // Z axis
    Vec3::new(
        v.x * z.cos() - v.y * z.sin(),
        v.x * z.sin() + v.y * z.cos(),
        v.z,
    )
}

/// Asset paths must be project-relative and stay inside the project:
/// no absolute paths, no `..`, no empty path. This keeps projects
/// portable and prevents a project file from reading arbitrary
/// files on the render machine.
pub fn validate_asset_path(asset: &str) -> Result<(), String> {
    if asset.trim().is_empty() {
        return Err("asset path must not be empty".into());
    }
    let path = Path::new(asset);
    if path.is_absolute() {
        return Err(format!(
            "asset '{asset}' must be relative to the project directory"
        ));
    }
    for component in path.components() {
        use std::path::Component;
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => {
                return Err(format!(
                    "asset '{asset}' must stay inside the project directory (no '..')"
                ))
            }
        }
    }
    Ok(())
}

/// Resolve a validated asset path against the project directory.
pub fn resolve_asset_path(project_dir: &Path, asset: &str) -> Result<PathBuf, ProjectError> {
    validate_asset_path(asset).map_err(ProjectError::Validation)?;
    Ok(project_dir.join(asset))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"(
        format_version: 1,
        name: "test",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 60,
        objects: [
            (id: "cube", kind: Cube),
        ],
        tracks: [
            (
                target: "cube",
                property: RotationEulerDeg,
                keys: [
                    (time: 0.0, value: (x: 0.0, y: 0.0, z: 0.0)),
                    (time: 2.0, value: (x: 0.0, y: 360.0, z: 0.0)),
                ],
            ),
        ],
    )"#;

    #[test]
    fn parses_and_evaluates_minimal_project() {
        let project = Project::from_ron(MINIMAL).expect("valid project");
        assert_eq!(project.objects.len(), 1);
        let mid = project.evaluated_transform(&project.objects[0], 30);
        assert_eq!(mid.rotation_euler_deg.y, 180.0);
        let start = project.evaluated_transform(&project.objects[0], 0);
        assert_eq!(start.rotation_euler_deg.y, 0.0);
    }

    #[test]
    fn ron_round_trip() {
        let project = Project::from_ron(MINIMAL).expect("valid project");
        let text = project.to_ron().expect("serialize");
        let again = Project::from_ron(&text).expect("re-parse");
        assert_eq!(project, again);
    }

    #[test]
    fn rejects_bad_version_fps_and_resolution() {
        for (from, to) in [
            ("format_version: 1", "format_version: 99"),
            ("fps: 30", "fps: 0"),
            ("width: 640", "width: 4"),
            ("duration_frames: 60", "duration_frames: 0"),
        ] {
            let text = MINIMAL.replace(from, to);
            assert!(
                Project::from_ron(&text).is_err(),
                "should reject {from} -> {to}"
            );
        }
    }

    #[test]
    fn rejects_duplicate_ids_and_unknown_track_target() {
        let dup = MINIMAL.replace(
            "objects: [\n            (id: \"cube\", kind: Cube),\n        ]",
            "objects: [(id: \"cube\", kind: Cube), (id: \"cube\", kind: Sphere)]",
        );
        assert!(Project::from_ron(&dup).is_err(), "duplicate id: {dup}");

        let unknown = MINIMAL.replace("target: \"cube\"", "target: \"ghost\"");
        assert!(Project::from_ron(&unknown).is_err());
    }

    const V2: &str = r#"(
        format_version: 2,
        name: "walk",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 90,
        objects: [(id: "ground", kind: Plane)],
        characters: [
            (id: "fox", asset: "assets/Fox.glb",
             transform: (position: (x: 0.0, y: 0.0, z: 0.0),
                         scale: (x: 0.01, y: 0.01, z: 0.01))),
        ],
        actions: [
            (character: "fox", clip: "Survey", start_frame: 0,
             duration_frames: 30, loop_mode: Once),
            (character: "fox", clip: "Walk", start_frame: 20,
             duration_frames: 70, blend_in_frames: 10),
        ],
        camera_track: Some((
            start_frame: 0,
            duration_frames: Some(90),
            motion: Orbit(
                center: (x: 0.0, y: 0.4, z: 0.0),
                radius_start: 4.0,
                radius_end: Some(3.0),
                height_start: 1.2,
                angle_start_deg: -35.0,
                angle_end_deg: 35.0,
            ),
        )),
    )"#;

    #[test]
    fn v1_project_still_loads_and_v2_features_parse() {
        // MINIMAL is format v1: backward compatibility.
        let v1 = Project::from_ron(MINIMAL).expect("v1 loads");
        assert_eq!(v1.format_version, 1);
        assert!(v1.characters.is_empty());
        assert!(v1.camera_track.is_none());
        // Static camera is unchanged without a track.
        assert_eq!(v1.evaluated_camera(10), v1.camera);

        let v2 = Project::from_ron(V2).expect("v2 loads");
        assert_eq!(v2.characters.len(), 1);
        assert_eq!(v2.actions.len(), 2);
        assert_eq!(v2.actions[1].speed, 1.0);
        assert_eq!(v2.actions[1].loop_mode, LoopMode::Loop);
        let text = v2.to_ron().expect("serialize v2");
        assert_eq!(Project::from_ron(&text).expect("re-parse v2"), v2);
    }

    #[test]
    fn v2_features_rejected_in_v1_and_bad_timeline_rejected() {
        let v1_with_character = V2.replace("format_version: 2", "format_version: 1");
        assert!(Project::from_ron(&v1_with_character).is_err());

        // Overlap without enough blend.
        let overlap = V2.replace("blend_in_frames: 10", "blend_in_frames: 5");
        assert!(Project::from_ron(&overlap).is_err());
        // Unknown character.
        let ghost = V2.replace(
            "character: \"fox\", clip: \"Walk\"",
            "character: \"ghost\", clip: \"Walk\"",
        );
        assert!(Project::from_ron(&ghost).is_err());
        // Asset path traversal / absolute.
        let traversal = V2.replace("assets/Fox.glb", "../Fox.glb");
        assert!(Project::from_ron(&traversal).is_err());
        let absolute = V2.replace("assets/Fox.glb", "/tmp/Fox.glb");
        assert!(Project::from_ron(&absolute).is_err());
        // Duplicate id across objects and characters.
        let dup = V2.replace("id: \"fox\", asset", "id: \"ground\", asset");
        assert!(Project::from_ron(&dup).is_err());
    }

    #[test]
    fn orbit_camera_moves_and_pushes_in_deterministically() {
        let project = Project::from_ron(V2).expect("v2");
        let first = project.evaluated_camera(0);
        let last = project.evaluated_camera(89);
        // Radius shrinks 4 -> 3, angle sweeps -35 -> 35 degrees.
        let dist = |c: &Camera| (c.position - c.look_at).length();
        assert!((dist(&first) - (16.0f32 + 1.44).sqrt()).abs() < 1e-4);
        assert!(dist(&last) < dist(&first));
        assert!(first.position.x < 0.0 && last.position.x > 0.0);
        assert_eq!(first.look_at, Vec3::new(0.0, 0.4, 0.0));
        // Same frame, same camera, regardless of evaluation order.
        let _ = project.evaluated_camera(89);
        assert_eq!(project.evaluated_camera(0), first);
        // Beyond the track, framing holds.
        assert_eq!(project.evaluated_camera(500), last);
    }

    #[test]
    fn follow_smoothing_is_frame_exact() {
        let text = r#"(
            format_version: 2, name: "follow", width: 640, height: 360,
            fps: 30, duration_frames: 90,
            objects: [(id: "hero", kind: Cube)],
            tracks: [(
                target: "hero", property: Position, loop_mode: Once,
                keys: [
                    (time: 0.0, value: (x: 0.0, y: 0.0, z: 0.0)),
                    (time: 3.0, value: (x: 9.0, y: 0.0, z: 0.0)),
                ],
            )],
            camera_track: Some((
                motion: Follow(
                    target: "hero",
                    offset: (x: 0.0, y: 1.0, z: 5.0),
                    smoothing: 2.0,
                    look_offset: (x: 0.0, y: 0.5, z: 0.0),
                ),
            )),
        )"#;
        let project = Project::from_ron(text).expect("follow project");
        let cam50_direct = project.evaluated_camera(50);
        // Evaluating other frames first must not change frame 50.
        for f in 0..50 {
            let _ = project.evaluated_camera(f);
        }
        assert_eq!(project.evaluated_camera(50), cam50_direct);
        // Smoothed camera lags the rigid position but is catching up.
        let hero = project.target_position("hero", 50).expect("hero");
        assert!(cam50_direct.position.x < hero.x);
        assert!(cam50_direct.position.x > 0.0);
        assert_eq!(cam50_direct.look_at.y, 0.5);
    }

    #[test]
    fn shake_is_seeded_bounded_and_deterministic() {
        let shake = CameraShake {
            amplitude: 0.05,
            frequency_hz: 8.0,
            seed: 42,
        };
        for frame in 0..90 {
            let t = frame as f64 / 30.0;
            let offset = shake_offset(&shake, t);
            assert!(offset.x.abs() <= 0.05 && offset.y.abs() <= 0.05 && offset.z.abs() <= 0.05);
            assert_eq!(shake_offset(&shake, t), offset);
        }
        let other_seed = CameraShake { seed: 43, ..shake };
        assert_ne!(shake_offset(&other_seed, 0.5), shake_offset(&shake, 0.5));
    }
    const V3: &str = r#"(
        format_version: 3, name: "dialogue", width: 640, height: 360,
        fps: 30, duration_frames: 360,
        characters: [(id: "fox", asset: "assets/Fox.glb")],
        audio_clips: [(
            id: "music", file: "audio/music.wav", start_frame: 0,
            duration_frames: Some(360), gain_db: -18.0,
            fade_in_frames: 30, fade_out_frames: 30,
        )],
        dialogue: [(
            character: Some("fox"), text: "আমি স্কুলে যাচ্ছি",
            audio: Some("audio/line1.wav"), gain_db: -6.0,
            start_frame: 30, duration_frames: 90, language: "bn",
            words: [
                (text: "আমি", start_frame: 30, end_frame: 60),
                (text: "স্কুলে", start_frame: 60, end_frame: 90),
                (text: "যাচ্ছি", start_frame: 90, end_frame: 120),
            ],
        )],
        subtitle_style: Some((font_size_px: 28.0, bold: true)),
        layers: [(
            id: "title", start_frame: 0, duration_frames: 90,
            position: (x: 0.5, y: 0.12), fade_out_frames: 15,
            kind: Text(text: "শিয়ালের গল্প", font_size_px: 44.0, bold: true),
        )],
        transitions: [
            (kind: FadeIn, start_frame: 0, duration_frames: 20),
            (kind: FadeOut, start_frame: 340, duration_frames: 20),
        ],
    )"#;

    #[test]
    fn v3_project_parses_and_round_trips() {
        let project = Project::from_ron(V3).expect("v3 loads");
        assert_eq!(project.audio_clips.len(), 1);
        assert_eq!(project.dialogue[0].subtitle(), "আমি স্কুলে যাচ্ছি");
        assert_eq!(project.dialogue[0].words.len(), 3);
        assert_eq!(project.layers[0].opacity_at(0), 1.0);
        assert_eq!(project.layers[0].opacity_at(89), 1.0 / 15.0);
        assert_eq!(project.layers[0].opacity_at(200), 0.0);
        assert_eq!(project.transitions[0].reveal_at(0), 0.0);
        assert_eq!(project.transitions[0].reveal_at(20), 1.0);
        assert_eq!(project.transitions[1].reveal_at(340), 1.0);
        assert_eq!(project.transitions[1].reveal_at(360), 0.0);
        let text = project.to_ron().expect("serialize v3");
        assert_eq!(Project::from_ron(&text).expect("re-parse v3"), project);
        // v1/v2 still load (backward compatibility).
        assert!(Project::from_ron(MINIMAL).is_ok());
        assert!(Project::from_ron(V2).is_ok());
    }

    #[test]
    fn v3_validation_rejects_bad_references_and_timing() {
        let v2 = V3.replace("format_version: 3", "format_version: 2");
        assert!(Project::from_ron(&v2).is_err(), "v3 fields in v2 project");
        let ghost = V3.replace("character: Some(\"fox\")", "character: Some(\"ghost\")");
        assert!(
            Project::from_ron(&ghost).is_err(),
            "unknown dialogue character"
        );
        let traversal = V3.replace("audio/music.wav", "../music.wav");
        assert!(
            Project::from_ron(&traversal).is_err(),
            "audio path traversal"
        );
        let bad_word = V3.replace("end_frame: 120", "end_frame: 200");
        assert!(Project::from_ron(&bad_word).is_err(), "word outside cue");
        let overlap = V3.replace("start_frame: 340", "start_frame: 10");
        assert!(
            Project::from_ron(&overlap).is_err(),
            "overlapping transitions"
        );
        let bad_gain = V3.replace("gain_db: -18.0", "gain_db: 99.0");
        assert!(Project::from_ron(&bad_gain).is_err(), "gain out of range");
    }

    const V4: &str = r#"(
        format_version: 4,
        name: "story",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 205,
        scenes: [
            (
                id: "one",
                name: "One",
                duration_frames: 100,
                objects: [
                    (id: "ground", kind: Plane),
                    (id: "tree", parent: Some("props"), kind: Cube,
                     transform: (position: (x: 1.0, y: 0.5, z: 0.0))),
                ],
                groups: [(
                    id: "props",
                    transform: (position: (x: 2.0, y: 0.0, z: 0.0)),
                )],
                dialogue: [(
                    character: None,
                    text: "প্রথম দৃশ্য",
                    start_frame: 10,
                    duration_frames: 30,
                    language: "bn",
                )],
            ),
            (
                id: "two",
                name: "Two",
                duration_frames: 80,
                objects: [(id: "ground", kind: Plane)],
                dialogue: [(
                    character: None,
                    text: "দ্বিতীয় দৃশ্য",
                    start_frame: 5,
                    duration_frames: 30,
                    language: "bn",
                )],
            ),
            (
                id: "three",
                name: "Three",
                duration_frames: 50,
                objects: [(id: "ground", kind: Plane)],
            ),
        ],
        sequence_transitions: [
            (after_scene: 0, kind: Fade, duration_frames: 15),
            (after_scene: 1, kind: Dissolve, duration_frames: 10),
        ],
        assets: [
            (id: "music.wav", path: "audio/music.wav", kind: "audio"),
        ],
    )"#;

    #[test]
    fn v4_multi_scene_layout_and_locate() {
        let project = Project::from_ron(V4).expect("v4 loads");
        assert!(project.is_multi_scene());
        // 100 + 80 + 50 - 15 - 10 = 205.
        assert_eq!(project.computed_duration_frames(), 205);
        assert_eq!(project.scene_starts(), vec![0, 85, 155]);
        let first = project.locate_frame(0);
        assert_eq!((first.scene_index, first.local_frame), (0, 0));
        assert!(first.transition.is_none());
        // Overlap a->b runs global 85..100.
        let overlap = project.locate_frame(92);
        assert_eq!((overlap.scene_index, overlap.local_frame), (0, 92));
        let t = overlap.transition.expect("in transition");
        assert_eq!((t.next_scene, t.next_local_frame), (1, 7));
        assert!((t.progress - 7.0 / 15.0).abs() < 1e-6);
        // At scene one's end the incoming scene is primary.
        let second = project.locate_frame(100);
        assert_eq!((second.scene_index, second.local_frame), (1, 15));
        let last = project.locate_frame(204);
        assert_eq!((last.scene_index, last.local_frame), (2, 49));
        // Materialized scenes validate as single-scene projects.
        let scene = project.materialize_scene(1);
        assert_eq!(scene.duration_frames, 80);
        assert_eq!(scene.dialogue.len(), 1);
        assert!(scene.scenes.is_empty());
        // Round-trip.
        let text = project.to_ron().expect("serialize v4");
        assert_eq!(Project::from_ron(&text).expect("re-parse v4"), project);
    }

    #[test]
    fn v4_validation_rejects_bad_sequences() {
        let bad_total = V4.replace("duration_frames: 205", "duration_frames: 230");
        assert!(Project::from_ron(&bad_total).is_err(), "total mismatch");
        let bad_after = V4.replace("after_scene: 1", "after_scene: 2");
        assert!(
            Project::from_ron(&bad_after).is_err(),
            "transition after last"
        );
        let dup_after = V4.replace("after_scene: 1", "after_scene: 0");
        assert!(
            Project::from_ron(&dup_after).is_err(),
            "duplicate transition"
        );
        let too_long = V4.replace(
            "(after_scene: 1, kind: Dissolve, duration_frames: 10)",
            "(after_scene: 1, kind: Dissolve, duration_frames: 50)",
        );
        assert!(Project::from_ron(&too_long).is_err(), "overlap >= scene");
        let dup_scene = V4.replace("id: \"two\"", "id: \"one\"");
        assert!(Project::from_ron(&dup_scene).is_err(), "duplicate scene id");
        // v4 fields in a v3 file are rejected.
        let v3 = V4.replace("format_version: 4", "format_version: 3");
        assert!(Project::from_ron(&v3).is_err(), "scenes in v3 project");
        // Newer than supported: clear upgrade error.
        let future = V4.replace("format_version: 4", "format_version: 99");
        let err = Project::from_ron(&future).expect_err("future version");
        assert!(err.to_string().contains("upgrade RustMotion"), "{err}");
    }

    #[test]
    fn migration_v1_v2_v3_to_v4_and_back() {
        for (label, text) in [("v1", MINIMAL), ("v2", V2), ("v3", V3)] {
            let original = Project::from_ron(text).expect(label);
            let migrated = original.migrate_to_v4(None).expect("migrate");
            assert_eq!(migrated.format_version, 4, "{label}");
            assert_eq!(migrated.scenes.len(), 1, "{label}");
            assert_eq!(migrated.duration_frames, original.duration_frames);
            // Every entity gained a stable uid; scene content matches.
            assert!(!migrated.scenes[0].uid.is_empty());
            let uids = migrated.all_uids();
            let unique: std::collections::HashSet<_> = uids.iter().collect();
            assert_eq!(uids.len(), unique.len(), "{label} uid uniqueness");
            // Deterministic: migrating again yields identical uids.
            let again = original.migrate_to_v4(None).expect("migrate again");
            assert_eq!(migrated, again, "{label} deterministic migration");
            // Round-trip through RON and back down to v3 semantics.
            let ron = migrated.to_ron().expect("serialize migrated");
            let reparsed = Project::from_ron(&ron).expect("re-parse migrated");
            assert_eq!(reparsed, migrated, "{label} ron round-trip");
            let down = migrated.downgrade_to_v3().expect("downgrade one scene");
            assert_eq!(down.format_version, 3);
            assert_eq!(down.objects.len(), original.objects.len());
            assert_eq!(down.dialogue.len(), original.dialogue.len());
            assert_eq!(down.duration_frames, original.duration_frames);
        }
        // Multi-scene cannot downgrade.
        let multi = Project::from_ron(V4).expect("v4");
        assert!(multi.downgrade_to_v3().is_err());
    }

    #[test]
    fn uids_are_preserved_and_groups_compose() {
        let mut project = Project::from_ron(V4).expect("v4");
        project.ensure_uids();
        let scene_uid = project.scenes[0].uid.clone();
        let tree_uid = project.scenes[0].objects[1].uid.clone();
        assert!(!scene_uid.is_empty() && !tree_uid.is_empty());
        project.ensure_uids();
        assert_eq!(project.scenes[0].uid, scene_uid, "uid preserved");
        assert_eq!(project.scenes[0].objects[1].uid, tree_uid);
        // Group transform composes into the child's world transform.
        let scene = project.materialize_scene(0);
        let tree = &scene.objects[1];
        let world = scene.evaluated_transform(tree, 0);
        assert_eq!(world.position.x, 3.0);
        assert!(scene.entity_visible(true, tree.parent.as_deref()));
        let mut hidden = scene.clone();
        hidden.groups[0].visible = false;
        assert!(!hidden.entity_visible(true, tree.parent.as_deref()));
        // Unknown parent and group cycles are rejected.
        let bad_parent = V4.replace("parent: Some(\"props\")", "parent: Some(\"ghost\")");
        assert!(Project::from_ron(&bad_parent).is_err());
    }

    #[test]
    fn asset_paths_canonical_and_hashes_verified() {
        assert_eq!(canonical_asset_path("assets//./Fox.glb"), "assets/Fox.glb");
        assert!(validate_asset_path("../Fox.glb").is_err());
        assert!(validate_asset_path("/abs/Fox.glb").is_err());
        assert!(validate_asset_path("assets/../../Fox.glb").is_err());
        // Hash verification against real files in a temp dir.
        let dir = std::env::temp_dir().join("rustmotion-v4-asset-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("audio")).expect("mkdir");
        std::fs::create_dir_all(dir.join("assets")).expect("mkdir assets");
        std::fs::write(dir.join("audio/music.wav"), b"fake wav bytes").expect("write");
        std::fs::write(dir.join("audio/line1.wav"), b"fake line").expect("write line");
        std::fs::write(dir.join("assets/Fox.glb"), b"fake glb").expect("write glb");
        let mut project = Project::from_ron(V4).expect("v4");
        // No hash recorded yet: existence only.
        assert!(project.verify_assets(&dir).is_empty());
        // Migration fills the hash from disk.
        let migrated = Project::from_ron(V3)
            .expect("v3")
            .migrate_to_v4(Some(&dir))
            .expect("migrate with hashes");
        let music = migrated
            .assets
            .iter()
            .find(|a| a.path == "audio/music.wav")
            .expect("music asset inventoried");
        assert!(music.sha256.is_some());
        assert!(migrated.verify_assets(&dir).is_empty());
        // Tamper: hash mismatch is reported.
        std::fs::write(dir.join("audio/music.wav"), b"tampered").expect("tamper");
        let problems = migrated.verify_assets(&dir);
        assert!(
            problems.iter().any(|p| p.contains("SHA-256 mismatch")),
            "{problems:?}"
        );
        // Missing file is reported too.
        project.assets[0].path = "audio/gone.wav".to_string();
        assert!(!project.verify_assets(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wave3_look_and_material_defaults_are_legacy() {
        // Pre-Wave-3 RON (no look/material fields) parses with
        // legacy defaults: advanced() must be false so golden
        // frames stay byte-identical.
        let project = Project::from_ron(V3).expect("v3 parses");
        assert!(!project.look.advanced(&project.lights));
        assert_eq!(project.look.render_profile, RenderProfile::Standard);
        let material = Material::default();
        assert_eq!(material.metallic, 0.0);
        assert_eq!(material.alpha_mode, MaterialAlphaMode::Opaque);
        assert!(material.cast_shadow && material.receive_shadow);
    }

    #[test]
    fn wave3_look_material_lights_round_trip_and_validate() {
        let ron = r#"(
            format_version: 4, name: "look", width: 640, height: 360,
            fps: 30, duration_frames: 30,
            lights: (
                directional: Some((direction: (x: 0.0, y: 1.0, z: 0.0), cast_shadow: true)),
                ambient: (intensity: 0.2),
                point: [(id: "p", position: (x: 1.0, y: 2.0, z: 3.0), intensity: 10.0, range: 8.0)],
                spot: [(id: "s", position: (x: 0.0, y: 3.0, z: 0.0),
                        direction: (x: 0.0, y: -1.0, z: 0.0), intensity: 20.0)],
                hemisphere: Some((intensity: 0.3)),
            ),
            look: (
                pbr_enabled: true, tone_mapping: Aces, exposure: 1.2,
                bloom: (enabled: true, threshold: 0.8, intensity: 0.6, radius: 3.0),
                vignette: 0.2,
                fog: Some((mode: Exponential, density: 0.04)),
                render_profile: Film,
            ),
            objects: [(
                id: "glass", kind: Cube,
                material: (base_color: (r: 0.5, g: 0.7, b: 0.9, a: 0.3),
                           metallic: 0.1, roughness: 0.1,
                           emissive: (r: 1.5, g: 0.5, b: 0.0, a: 1.0),
                           alpha_mode: Blend, double_sided: true),
            )],
        )"#;
        let project = Project::from_ron(ron).expect("wave3 project parses");
        assert!(project.look.advanced(&project.lights));
        assert_eq!(project.look.render_profile.msaa_samples(), 4);
        assert_eq!(project.lights.point.len(), 1);
        assert_eq!(
            project.objects[0].material.alpha_mode,
            MaterialAlphaMode::Blend
        );
        let text = project.to_ron().expect("serialize");
        let reparsed = Project::from_ron(&text).expect("round trip");
        assert_eq!(reparsed.look, project.look);
        assert_eq!(reparsed.objects[0].material, project.objects[0].material);

        // Invalid values are rejected, never clamped.
        let bad = ron.replace("metallic: 0.1", "metallic: 1.5");
        assert!(Project::from_ron(&bad).is_err());
        let bad = ron.replace("exposure: 1.2", "exposure: 0.0");
        assert!(Project::from_ron(&bad).is_err());
        assert_eq!(RenderProfile::parse("film").unwrap(), RenderProfile::Film);
        assert!(RenderProfile::parse("ultra").is_err());
        assert_eq!(ToneMapping::parse("aces").unwrap(), ToneMapping::Aces);
    }

    #[test]
    fn markers_regions_validate_round_trip_and_chapters() {
        let ron = r#"(
            format_version: 4, name: "marked", width: 640, height: 360,
            fps: 30, duration_frames: 90,
            objects: [(id: "cube", kind: Cube)],
            markers: [
                (name: "Intro", frame: 0),
                (name: "Climax", frame: 60, note: "big reveal",
                 color: (r: 1.0, g: 0.2, b: 0.2, a: 1.0)),
            ],
            regions: [(name: "Act 1", start_frame: 0, end_frame: 90)],
        )"#;
        let mut project = Project::from_ron(ron).expect("markers parse");
        assert_eq!(project.markers.len(), 2);
        assert_eq!(project.markers[1].note, "big reveal");
        assert_eq!(project.regions[0].end_frame, 90);
        project.ensure_uids();
        assert!(!project.markers[0].uid.is_empty());
        assert!(!project.regions[0].uid.is_empty());
        let uids = project.all_uids();
        let unique: std::collections::HashSet<_> = uids.iter().collect();
        assert_eq!(uids.len(), unique.len());
        let text = project.to_ron().expect("serialize");
        assert_eq!(Project::from_ron(&text).expect("re-parse"), project);
        // Chapters: markers win the frame-0 tie over the project
        // name; starts strictly increase.
        assert_eq!(
            project.chapters(),
            vec![(0.0, "Intro".to_string()), (2.0, "Climax".to_string())]
        );
        // No markers: Wave 3 chapter behavior unchanged, and the
        // serialized form carries no markers/regions keys.
        let plain = Project::from_ron(MINIMAL).expect("minimal");
        assert_eq!(plain.chapters(), vec![(0.0, "test".to_string())]);
        let plain_ron = plain.to_ron().expect("serialize plain");
        assert!(!plain_ron.contains("markers"), "{plain_ron}");
        assert!(!plain_ron.contains("regions"), "{plain_ron}");

        // Invalid markers/regions are rejected.
        for bad in [
            ron.replace("frame: 60", "frame: 90"), // == duration
            ron.replace("frame: 60", "frame: 91"),
            ron.replace("name: \"Climax\"", "name: \"  \""),
            ron.replace("end_frame: 90", "end_frame: 91"),
            ron.replace(
                "start_frame: 0, end_frame: 90",
                "start_frame: 90, end_frame: 90",
            ),
            ron.replace("name: \"Act 1\"", "name: \"\""),
        ] {
            assert!(Project::from_ron(&bad).is_err(), "should reject: {bad}");
        }
    }

    #[test]
    fn markers_are_project_global_across_scenes() {
        // Marker in scene 3's global range (155..205) validates
        // against the sequence total, not any single scene.
        let text = V4.replace(
            "assets: [",
            "markers: [(name: \"Finale\", frame: 200)],\n            regions: [(name: \"Tail\", start_frame: 155, end_frame: 205)],\n            assets: [",
        );
        let project = Project::from_ron(&text).expect("global marker validates");
        // Materialized scene views carry them.
        let scene = project.materialize_scene(0);
        assert_eq!(scene.markers.len(), 1);
        assert_eq!(scene.regions.len(), 1);
        // Chapters merge scene boundaries + marker, sorted.
        let chapters = project.chapters();
        assert_eq!(chapters.len(), 4);
        assert_eq!(chapters[3].1, "Finale");
        assert!(chapters.windows(2).all(|w| w[0].0 < w[1].0));
        // Past the sequence total is rejected.
        let bad = text.replace("frame: 200", "frame: 205");
        assert!(Project::from_ron(&bad).is_err());
        // Migration/downgrade preserve markers.
        let mut single = Project::from_ron(V3).expect("v3");
        single.markers.push(Marker {
            uid: String::new(),
            name: "Beat".into(),
            frame: 30,
            color: Color::default(),
            note: String::new(),
        });
        let migrated = single.migrate_to_v4(None).expect("migrate");
        assert_eq!(migrated.markers.len(), 1);
        assert!(!migrated.markers[0].uid.is_empty());
        let down = migrated.downgrade_to_v3().expect("downgrade");
        assert_eq!(down.markers.len(), 1);
        assert_eq!(down.markers[0].name, "Beat");
    }

    const V4_NODES: &str = r#"(
        format_version: 4,
        name: "nodes",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 60,
        nodes: [
            (name: "set", kind: Group, tags: ["stage"]),
            (name: "orb", kind: Mesh(geometry: Sphere,
                material: (base_color: (r: 1.0, g: 0.4, b: 0.1, a: 1.0))),
             parent: Some("set"),
             transform: (position: (x: 1.0, y: 1.0, z: 0.0))),
            (name: "cam", kind: Camera(fov_degrees: 50.0, active: true,
                look_at: Some((x: 2.0, y: 1.0, z: 0.0)), shot: "wide"),
             transform: (position: (x: 0.0, y: 2.0, z: 6.0))),
            (name: "key", kind: Light(light: Point, intensity: 2.0, range: 9.0),
             transform: (position: (x: 2.0, y: 3.0, z: 2.0))),
            (name: "lamp-1", kind: PrefabInstance(prefab: "lamp", overrides: [
                (target: "bulb", color: Some((r: 0.2, g: 0.8, b: 1.0, a: 1.0))),
            ])),
        ],
        prefabs: [
            (id: "lamp", nodes: [
                (name: "post", kind: Mesh(geometry: Cube)),
                (name: "bulb", kind: Mesh(geometry: Sphere), parent: Some("post"),
                 transform: (position: (x: 0.0, y: 1.2, z: 0.0))),
            ]),
        ],
        tracks: [
            (target: "orb", property: Position, keys: [
                (time: 0.0, value: (x: 1.0, y: 1.0, z: 0.0)),
                (time: 1.0, value: (x: 2.0, y: 1.0, z: 0.0)),
            ]),
        ],
    )"#;

    #[test]
    fn old_ron_without_nodes_loads_unchanged_and_nodes_round_trip() {
        let old = Project::from_ron(MINIMAL).expect("v1 loads");
        assert!(old.nodes.is_empty() && old.prefabs.is_empty());
        assert!(old.active_layers.is_empty());
        // No node fields are emitted for node-less projects.
        let text = old.to_ron().expect("serialize old");
        assert!(!text.contains("nodes"), "{text}");

        let mut project = Project::from_ron(V4_NODES).expect("v4 nodes load");
        assert_eq!(project.nodes.len(), 5);
        assert_eq!(project.prefabs.len(), 1);
        project.ensure_uids();
        // Parent names normalized to UIDs on ensure/save.
        let set_uid = project.nodes[0].uid.clone();
        assert_eq!(project.nodes[1].parent.as_deref(), Some(set_uid.as_str()));
        let text = project.to_ron().expect("serialize nodes");
        let again = Project::from_ron(&text).expect("re-parse nodes");
        assert_eq!(again.nodes.len(), 5);
        // Deterministic: serializing twice is byte-identical.
        assert_eq!(text, again.to_ron().expect("serialize again"));
    }

    #[test]
    fn node_world_evaluation_camera_lights_and_track() {
        let mut project = Project::from_ron(V4_NODES).expect("load");
        project.ensure_uids();
        let eval = project.node_evaluation(30);
        let orb = eval.get("orb").expect("orb evaluated");
        assert_eq!(orb.world_transform.position.x, 2.0, "track at 1s");
        // Prefab expansion: bulb under lamp-1 with color override.
        let bulb = eval
            .nodes
            .iter()
            .find(|e| e.name == "bulb")
            .expect("expanded bulb");
        assert!(bulb.uid.contains('/'));
        assert_eq!(bulb.world_transform.position.y, 1.2);
        // Active camera node drives the shot, looking at the orb.
        let camera = project.evaluated_camera(30);
        assert_eq!(camera.position, Vec3::new(0.0, 2.0, 6.0));
        assert_eq!(camera.fov_degrees, 50.0);
        assert_eq!(camera.look_at.x, 2.0);
        // Light node merges into effective lights.
        let lights = project.effective_lights(30);
        assert_eq!(lights.point.len(), 1);
        assert_eq!(lights.point[0].id, "key");
        // Stats count authored + expanded.
        let stats = project.scene_stats(30);
        assert_eq!(stats.authored_nodes, 5);
        assert!(stats.expanded_nodes >= 7);
    }

    #[test]
    fn node_validation_errors_carry_stable_codes_and_downgrade_refuses() {
        let cycle = V4_NODES.replace(
            "(name: \"set\", kind: Group, tags: [\"stage\"])",
            "(name: \"set\", kind: Group, parent: Some(\"orb\"))",
        );
        let err = Project::from_ron(&cycle).unwrap_err().to_string();
        assert!(err.contains("[world_cycle]"), "{err}");
        let broken = V4_NODES.replace("prefab: \"lamp\"", "prefab: \"nope\"");
        let err = Project::from_ron(&broken).unwrap_err().to_string();
        assert!(err.contains("[world_broken_reference]"), "{err}");
        // Nodes require v4.
        let v3 = V4_NODES.replace("format_version: 4", "format_version: 3");
        assert!(Project::from_ron(&v3).is_err());
        // Downgrade refuses to drop the world model.
        let project = Project::from_ron(V4_NODES).expect("load");
        let err = project.downgrade_to_v3().unwrap_err().to_string();
        assert!(err.contains("scene graph"), "{err}");
        // Migration carries nodes into the wrapped scene.
        let migrated = project.migrate_to_v4(None).expect("migrate");
        assert_eq!(migrated.scenes.len(), 1);
        assert_eq!(migrated.scenes[0].nodes.len(), 5);
        assert_eq!(migrated.prefabs.len(), 1);
        // Scene-ref to an unknown scene is rejected.
        let bad_ref = V4_NODES.replace(
            "(name: \"lamp-1\"",
            "(name: \"ref\", kind: SceneRef(target_scene: \"ghost\")),\n            (name: \"lamp-1\"",
        );
        let err = Project::from_ron(&bad_ref).unwrap_err().to_string();
        assert!(err.contains("[world_broken_reference]"), "{err}");
    }
}
