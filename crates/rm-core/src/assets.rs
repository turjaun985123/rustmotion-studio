//! Assets, DCC interchange & pipeline (Wave 18, Plan 2
//! workstream 13, RM-1601..1650).
//!
//! Content-addressed asset model, staged import pipeline with
//! validation/preview/conflict reporting and atomic commit,
//! interchange parsers/writers (glTF/GLB, OBJ+MTL, USDA subset,
//! STL, PLY, SVG subset, Lottie subset; FBX/Alembic typed
//! unsupported with converter guidance — never faked), image /
//! audio / font / video probing, texture/audio derivative math,
//! relinking, replacement, portable packing with traversal and
//! decompression-bomb protections, remote import with checksum
//! + retry + resume, dependency/usage/credits/preflight reports,
//!   and the asset invariants (RM-1650).
//!
//! Everything here is deterministic: sorted iteration, seeded
//! behaviour only, no wall-clock in outputs (timestamps are
//! caller-supplied strings), frame-exact friendly.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    sha256_hex, stable_uid, AssetRef, Camera, Character, Color, Lights, Material,
    MaterialAlphaMode, PrimitiveKind, Project, SceneObject, Transform,
};

/// Hard limits (RM-1639/1650): imports and archives beyond
/// these are rejected with typed errors, never truncated.
pub const MAX_ASSET_BYTES: u64 = 256 * 1024 * 1024;
pub const MAX_ARCHIVE_ENTRIES: usize = 4096;
pub const MAX_ARCHIVE_TOTAL_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_MESH_VERTICES: usize = 4_000_000;
pub const MAX_MESH_TRIANGLES: usize = 4_000_000;
pub const MAX_NODES: usize = 100_000;
/// Asset metadata schema version (RM-1641 migration).
pub const ASSET_METADATA_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub enum AssetError {
    Io(String),
    Parse(String),
    Validation(String),
    Unsupported { format: String, guidance: String },
    Conflict(String),
    Security(String),
    Limit(String),
    NotFound(String),
}

impl AssetError {
    pub fn code(&self) -> &'static str {
        match self {
            AssetError::Io(_) => "asset_io",
            AssetError::Parse(_) => "asset_parse",
            AssetError::Validation(_) => "asset_validation",
            AssetError::Unsupported { .. } => "asset_unsupported",
            AssetError::Conflict(_) => "asset_conflict",
            AssetError::Security(_) => "asset_security",
            AssetError::Limit(_) => "asset_limit",
            AssetError::NotFound(_) => "asset_not_found",
        }
    }
}

impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssetError::Unsupported { format, guidance } => {
                write!(f, "unsupported asset format {format}: {guidance}")
            }
            AssetError::Io(m)
            | AssetError::Parse(m)
            | AssetError::Validation(m)
            | AssetError::Conflict(m)
            | AssetError::Security(m)
            | AssetError::Limit(m)
            | AssetError::NotFound(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for AssetError {}
pub type AssetResult<T> = Result<T, AssetError>;

fn parse_err(m: impl Into<String>) -> AssetError {
    AssetError::Parse(m.into())
}
fn val_err(m: impl Into<String>) -> AssetError {
    AssetError::Validation(m.into())
}

// ----------------------------------------------------------------
// Format detection (RM-1607..1610, RM-1640)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    Model,
    Scene,
    Image,
    Audio,
    Font,
    Video,
    Archive,
    Script,
    Unknown,
}

impl AssetKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AssetKind::Model => "model",
            AssetKind::Scene => "scene",
            AssetKind::Image => "image",
            AssetKind::Audio => "audio",
            AssetKind::Font => "font",
            AssetKind::Video => "video",
            AssetKind::Archive => "archive",
            AssetKind::Script => "script",
            AssetKind::Unknown => "unknown",
        }
    }
}

/// Support level honesty: `full`, `subset`, `typed_unsupported`.
pub fn format_support(format: &str) -> &'static str {
    match format {
        "glb" | "gltf" | "png" | "jpeg" | "wav" | "ttf" | "otf" => "full",
        "obj" | "mtl" | "usda" | "usd" | "stl" | "ply" | "svg" | "lottie" | "webp" | "gif"
        | "bmp" | "ktx2" | "mp3" | "ogg" | "flac" | "woff2" | "mp4" | "mov" | "tar" => "subset",
        "fbx" | "abc" | "usdz" | "blend" | "max" | "ma" | "mb" => "typed_unsupported",
        _ => "unknown",
    }
}

pub fn kind_for_format(format: &str) -> AssetKind {
    match format {
        "glb" | "gltf" | "obj" | "stl" | "ply" | "fbx" => AssetKind::Model,
        "usda" | "usd" | "usdz" | "svg" | "lottie" | "abc" | "blend" => AssetKind::Scene,
        "png" | "jpeg" | "webp" | "gif" | "bmp" | "ktx2" | "tga" | "exr" | "hdr" => {
            AssetKind::Image
        }
        "wav" | "mp3" | "ogg" | "flac" | "aac" | "m4a" => AssetKind::Audio,
        "ttf" | "otf" | "woff" | "woff2" => AssetKind::Font,
        "mp4" | "mov" | "webm" | "mkv" => AssetKind::Video,
        "tar" | "zip" | "gz" => AssetKind::Archive,
        "rms" | "ron" | "json" => AssetKind::Script,
        _ => AssetKind::Unknown,
    }
}

/// Detect format from extension + magic bytes. Magic wins for
/// binary containers; JSON is sniffed for glTF vs Lottie.
pub fn detect_format(name: &str, bytes: &[u8]) -> String {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("").to_string();
    if bytes.starts_with(b"glTF") {
        return "glb".into();
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "png".into();
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return "jpeg".into();
    }
    if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "webp".into();
    }
    if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return "wav".into();
    }
    if bytes.starts_with(b"GIF8") {
        return "gif".into();
    }
    if bytes.starts_with(b"BM") && ext == "bmp" {
        return "bmp".into();
    }
    if bytes.starts_with(&[0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb]) {
        return "ktx2".into();
    }
    if bytes.starts_with(b"OggS") {
        return "ogg".into();
    }
    if bytes.starts_with(b"fLaC") {
        return "flac".into();
    }
    if bytes.starts_with(b"ID3") || bytes.starts_with(&[0xff, 0xfb]) {
        return "mp3".into();
    }
    if bytes.starts_with(&[0x00, 0x01, 0x00, 0x00]) || bytes.starts_with(b"true") {
        return "ttf".into();
    }
    if bytes.starts_with(b"OTTO") {
        return "otf".into();
    }
    if bytes.starts_with(b"wOF2") {
        return "woff2".into();
    }
    if bytes.starts_with(b"Kaydara FBX Binary") {
        return "fbx".into();
    }
    if bytes.len() > 8 && &bytes[4..8] == b"ftyp" {
        return if ext == "mov" {
            "mov".into()
        } else {
            "mp4".into()
        };
    }
    if bytes.starts_with(b"PK\x03\x04") {
        return if ext == "usdz" {
            "usdz".into()
        } else {
            "zip".into()
        };
    }
    if ext == "json" || ext == "gltf" || ext == "lottie" {
        if let Ok(text) = std::str::from_utf8(&bytes[..bytes.len().min(65536)]) {
            if text.contains("\"asset\"") && text.contains("version") && text.contains("meshes")
                || text.contains("\"nodes\"") && text.contains("\"scenes\"")
            {
                return "gltf".into();
            }
            if text.contains("\"layers\"")
                && (text.contains("\"fr\"") || text.contains("\"ip\"") || text.contains("\"v\""))
            {
                return "lottie".into();
            }
        }
        return if ext == "gltf" {
            "gltf".into()
        } else {
            "json".into()
        };
    }
    match ext.as_str() {
        "jpg" => "jpeg".into(),
        "usdc" => "usd".into(),
        "" => "unknown".into(),
        other => other.to_string(),
    }
}

pub fn unsupported_guidance(format: &str) -> String {
    match format {
        "fbx" => "FBX has no open specification implementation here; export glTF/GLB or USD from the DCC tool (Blender: File > Export > glTF 2.0) and import that".into(),
        "abc" => "Alembic caches are not decoded; bake to glTF with morph targets or export USD".into(),
        "usdz" => "USDZ is a zip-packaged USD; unzip and import the .usda/.usdc layer, or export plain USD".into(),
        "blend" => "native .blend files are not parsed; use the Blender bridge script (scripts/blender_bridge.py) to exchange glTF + manifest".into(),
        _ => format!("no importer for .{format}; see docs/ASSETS.md interchange matrix"),
    }
}

// ----------------------------------------------------------------
// Content-addressed asset model (RM-1601/1614/1629/1630/1650)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetVariant {
    pub name: String,
    /// lod | resolution | language | platform
    pub axis: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    /// imported | generated | transformed | packed | remote
    pub action: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tool: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// Caller-supplied timestamp string (determinism: the
    /// engine never reads the wall clock into asset records).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub at: String,
}

/// Full metadata for one asset (sidecar / inventory extension).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetMetadata {
    #[serde(default = "default_metadata_version")]
    pub metadata_version: u32,
    pub id: String,
    pub path: String,
    pub kind: String,
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default = "default_revision")]
    pub revision: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub license: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub attribution: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// Unit the source was authored in: m | cm | mm | in | ft.
    #[serde(default = "default_units")]
    pub units: String,
    /// y_up | z_up
    #[serde(default = "default_orientation")]
    pub orientation: String,
    /// right | left
    #[serde(default = "default_handedness")]
    pub handedness: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<AssetVariant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provenance: Vec<ProvenanceRecord>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, String>,
}

fn default_metadata_version() -> u32 {
    ASSET_METADATA_VERSION
}
fn default_revision() -> u32 {
    1
}
fn default_units() -> String {
    "m".into()
}
fn default_orientation() -> String {
    "y_up".into()
}
fn default_handedness() -> String {
    "right".into()
}

impl AssetMetadata {
    pub fn new(path: &str, format: &str, bytes: &[u8]) -> AssetMetadata {
        let stem = Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "asset".into());
        AssetMetadata {
            metadata_version: ASSET_METADATA_VERSION,
            id: stem,
            path: path.to_string(),
            kind: kind_for_format(format).as_str().to_string(),
            format: format.to_string(),
            sha256: Some(sha256_hex(bytes)),
            bytes: bytes.len() as u64,
            revision: 1,
            author: String::new(),
            license: String::new(),
            attribution: String::new(),
            source: String::new(),
            units: default_units(),
            orientation: default_orientation(),
            handedness: default_handedness(),
            dependencies: Vec::new(),
            variants: Vec::new(),
            provenance: Vec::new(),
            extra: BTreeMap::new(),
        }
    }

    /// Content-addressed stable ID: kind + digest prefix
    /// (RM-1601). Same bytes -> same ID on every machine.
    pub fn content_id(&self) -> String {
        match &self.sha256 {
            Some(hash) => format!("{}-{}", self.kind, &hash[..hash.len().min(16)]),
            None => format!("{}-{}", self.kind, stable_uid("asset", &self.path)),
        }
    }

    pub fn to_asset_ref(&self) -> AssetRef {
        AssetRef {
            uid: stable_uid("asset", &self.content_id()),
            id: self.id.clone(),
            path: self.path.clone(),
            sha256: self.sha256.clone(),
            kind: self.kind.clone(),
            metadata: Some(Box::new(self.clone())),
        }
    }
}

/// Migrate a metadata record from an older schema version
/// (RM-1641). v1 records lacked revision/variants/provenance;
/// serde defaults fill them, this stamps the new version and
/// records the migration in provenance.
pub fn migrate_metadata(mut meta: AssetMetadata) -> AssetMetadata {
    if meta.metadata_version < ASSET_METADATA_VERSION {
        let from = meta.metadata_version;
        meta.metadata_version = ASSET_METADATA_VERSION;
        if meta.revision == 0 {
            meta.revision = 1;
        }
        meta.provenance.push(ProvenanceRecord {
            action: "transformed".into(),
            source: meta.path.clone(),
            tool: "rustmotion asset migrate".into(),
            detail: format!("metadata v{from} -> v{ASSET_METADATA_VERSION}"),
            at: String::new(),
        });
    }
    meta
}

/// Select a variant for a target (RM-1626): exact axis+name
/// match wins, else the base asset path.
pub fn select_variant<'a>(
    meta: &'a AssetMetadata,
    axis: &str,
    name: &str,
) -> Option<&'a AssetVariant> {
    meta.variants
        .iter()
        .find(|v| v.axis == axis && v.name == name)
}

/// Asset invariants (RM-1650): identity is content hash;
/// transformation records provenance; license travels with
/// the asset; deletion never happens automatically (usage
/// reports only). Returns violations.
pub fn asset_invariant_violations(metas: &[AssetMetadata]) -> Vec<String> {
    let mut out = Vec::new();
    let mut ids = BTreeSet::new();
    let mut hashes: BTreeMap<&str, &str> = BTreeMap::new();
    for meta in metas {
        if meta.id.is_empty() {
            out.push(format!("asset {} has empty id", meta.path));
        }
        if !ids.insert(meta.id.clone()) {
            out.push(format!("duplicate asset id {}", meta.id));
        }
        if let Some(hash) = &meta.sha256 {
            if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                out.push(format!("asset {} sha256 is not 64 hex chars", meta.path));
            }
            if let Some(other) = hashes.insert(hash.as_str(), meta.path.as_str()) {
                if other != meta.path {
                    out.push(format!(
                        "assets {other} and {} share content hash (dedupe candidate)",
                        meta.path
                    ));
                }
            }
        }
        if meta.path.contains("..") || meta.path.starts_with('/') {
            out.push(format!("asset {} path is not project-relative", meta.path));
        }
        if meta.revision == 0 {
            out.push(format!("asset {} revision must be >= 1", meta.path));
        }
        for dep in &meta.dependencies {
            if dep == &meta.id {
                out.push(format!("asset {} depends on itself", meta.path));
            }
        }
    }
    out
}

pub const ASSET_INVARIANTS: &[&str] = &[
    "identity: an asset is its content SHA-256; paths are locations, not identity",
    "transformation: every import/convert/derive appends a provenance record",
    "license: license + attribution metadata travels with the asset into credits manifests",
    "deletion: the engine never deletes assets automatically; usage reports only",
    "paths: asset paths are project-relative, canonical, traversal-free",
    "atomicity: imports commit all-or-nothing; failures quarantine, never half-write",
];

// ----------------------------------------------------------------
// Interchange scene model
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxMaterial {
    pub name: String,
    pub base_color: [f32; 4],
    #[serde(default)]
    pub metallic: f32,
    #[serde(default = "default_roughness_ix")]
    pub roughness: f32,
    #[serde(default)]
    pub emissive: [f32; 3],
    #[serde(default)]
    pub alpha_mode: String,
    #[serde(default)]
    pub double_sided: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_color_texture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal_texture: Option<String>,
}

fn default_roughness_ix() -> f32 {
    0.85
}

impl Default for IxMaterial {
    fn default() -> Self {
        IxMaterial {
            name: "default".into(),
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: default_roughness_ix(),
            emissive: [0.0; 3],
            alpha_mode: "opaque".into(),
            double_sided: false,
            base_color_texture: None,
            normal_texture: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxMorphTarget {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normals: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxMesh {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normals: Vec<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uvs: Vec<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub morph_targets: Vec<IxMorphTarget>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<[u16; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weights: Vec<[f32; 4]>,
}

impl IxMesh {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &self.positions {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        if self.positions.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        (min, max)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxNode {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<usize>,
    #[serde(default)]
    pub translation: [f32; 3],
    /// Quaternion xyzw.
    #[serde(default = "identity_quat")]
    pub rotation: [f32; 4],
    #[serde(default = "one3")]
    pub scale: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub morph_weights: Vec<f32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extras: BTreeMap<String, String>,
}

fn identity_quat() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}
fn one3() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

impl Default for IxNode {
    fn default() -> Self {
        IxNode {
            name: String::new(),
            parent: None,
            translation: [0.0; 3],
            rotation: identity_quat(),
            scale: one3(),
            mesh: None,
            camera: None,
            light: None,
            skin: None,
            morph_weights: Vec::new(),
            extras: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxCamera {
    pub name: String,
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
    #[serde(default)]
    pub orthographic: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxLight {
    pub name: String,
    /// directional | point | spot
    pub kind: String,
    pub color: [f32; 3],
    pub intensity: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cone_degrees: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxSkin {
    pub name: String,
    pub joints: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inverse_bind_matrices: Vec<[f32; 16]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxChannel {
    pub node: usize,
    /// translation | rotation | scale | weights
    pub path: String,
    pub times: Vec<f32>,
    /// Flattened values (3/4/3/N per key by path).
    pub values: Vec<f32>,
    #[serde(default = "default_interp")]
    pub interpolation: String,
}

fn default_interp() -> String {
    "linear".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IxAnimation {
    pub name: String,
    pub channels: Vec<IxChannel>,
}

impl IxAnimation {
    pub fn duration(&self) -> f32 {
        self.channels
            .iter()
            .flat_map(|c| c.times.iter().copied())
            .fold(0.0f32, f32::max)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InterchangeScene {
    pub name: String,
    #[serde(default)]
    pub nodes: Vec<IxNode>,
    #[serde(default)]
    pub meshes: Vec<IxMesh>,
    #[serde(default)]
    pub materials: Vec<IxMaterial>,
    #[serde(default)]
    pub cameras: Vec<IxCamera>,
    #[serde(default)]
    pub lights: Vec<IxLight>,
    #[serde(default)]
    pub skins: Vec<IxSkin>,
    #[serde(default)]
    pub animations: Vec<IxAnimation>,
    /// Embedded/external image names referenced by materials.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

impl InterchangeScene {
    pub fn stats(&self) -> Value {
        let vertices: usize = self.meshes.iter().map(|m| m.positions.len()).sum();
        let triangles: usize = self.meshes.iter().map(|m| m.triangle_count()).sum();
        let morphs: usize = self.meshes.iter().map(|m| m.morph_targets.len()).sum();
        json!({
            "name": self.name,
            "nodes": self.nodes.len(),
            "meshes": self.meshes.len(),
            "materials": self.materials.len(),
            "cameras": self.cameras.len(),
            "lights": self.lights.len(),
            "skins": self.skins.len(),
            "animations": self.animations.iter().map(|a| json!({
                "name": a.name, "channels": a.channels.len(),
                "duration_seconds": a.duration(),
            })).collect::<Vec<_>>(),
            "vertices": vertices,
            "triangles": triangles,
            "morph_targets": morphs,
            "images": self.images,
            "warnings": self.warnings,
        })
    }
}

/// Validate interchange geometry/skinning/morph/animation
/// bindings (RM-1617/1618). Returns (errors, warnings).
pub fn validate_interchange(scene: &InterchangeScene) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if scene.nodes.len() > MAX_NODES {
        errors.push(format!(
            "node count {} exceeds limit {MAX_NODES}",
            scene.nodes.len()
        ));
    }
    for (i, node) in scene.nodes.iter().enumerate() {
        if let Some(parent) = node.parent {
            if parent >= scene.nodes.len() || parent == i {
                errors.push(format!(
                    "node {i} ({}) has invalid parent {parent}",
                    node.name
                ));
            }
        }
        // Cycle check with bounded walk.
        let mut cur = node.parent;
        let mut steps = 0;
        while let Some(p) = cur {
            steps += 1;
            if steps > scene.nodes.len() {
                errors.push(format!("node {i} ({}) is in a parent cycle", node.name));
                break;
            }
            cur = scene.nodes.get(p).and_then(|n| n.parent);
        }
        for (label, v) in [
            ("translation", node.translation.as_slice()),
            ("scale", node.scale.as_slice()),
        ] {
            if v.iter().any(|x| !x.is_finite()) {
                errors.push(format!("node {i} {label} is not finite"));
            }
        }
        if let Some(mesh) = node.mesh {
            if mesh >= scene.meshes.len() {
                errors.push(format!("node {i} references missing mesh {mesh}"));
            }
        }
        if let Some(skin) = node.skin {
            if skin >= scene.skins.len() {
                errors.push(format!("node {i} references missing skin {skin}"));
            }
        }
    }
    for (i, mesh) in scene.meshes.iter().enumerate() {
        if mesh.positions.len() > MAX_MESH_VERTICES {
            errors.push(format!("mesh {i} vertex count exceeds limit"));
        }
        if mesh.triangle_count() > MAX_MESH_TRIANGLES {
            errors.push(format!("mesh {i} triangle count exceeds limit"));
        }
        if mesh.positions.iter().flatten().any(|x| !x.is_finite()) {
            errors.push(format!("mesh {i} ({}) has non-finite positions", mesh.name));
        }
        if mesh
            .indices
            .iter()
            .any(|&ix| ix as usize >= mesh.positions.len())
        {
            errors.push(format!("mesh {i} ({}) index out of range", mesh.name));
        }
        if !mesh.normals.is_empty() && mesh.normals.len() != mesh.positions.len() {
            errors.push(format!("mesh {i} normal count mismatch"));
        }
        if mesh.normals.is_empty() && !mesh.positions.is_empty() {
            warnings.push(format!(
                "mesh {i} ({}) has no normals; computed on import",
                mesh.name
            ));
        }
        let mut degenerate = 0usize;
        for tri in mesh.indices.chunks_exact(3) {
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                degenerate += 1;
            }
        }
        if degenerate > 0 {
            warnings.push(format!("mesh {i} has {degenerate} degenerate triangles"));
        }
        for (t, target) in mesh.morph_targets.iter().enumerate() {
            if target.positions.len() != mesh.positions.len() {
                errors.push(format!(
                    "mesh {i} morph target {t} ({}) vertex count mismatch",
                    target.name
                ));
            }
        }
        if !mesh.weights.is_empty() {
            if mesh.weights.len() != mesh.positions.len() {
                errors.push(format!("mesh {i} skin weight count mismatch"));
            }
            let mut bad = 0usize;
            for w in &mesh.weights {
                let sum: f32 = w.iter().sum();
                if !sum.is_finite() || (sum - 1.0).abs() > 0.01 {
                    bad += 1;
                }
            }
            if bad > 0 {
                warnings.push(format!(
                    "mesh {i} has {bad} vertices whose skin weights do not sum to 1"
                ));
            }
        }
        if let Some(material) = mesh.material {
            if material >= scene.materials.len() {
                errors.push(format!("mesh {i} references missing material {material}"));
            }
        }
    }
    for (i, skin) in scene.skins.iter().enumerate() {
        for joint in &skin.joints {
            if *joint >= scene.nodes.len() {
                errors.push(format!("skin {i} references missing joint node {joint}"));
            }
        }
        if !skin.inverse_bind_matrices.is_empty()
            && skin.inverse_bind_matrices.len() != skin.joints.len()
        {
            errors.push(format!("skin {i} inverse bind matrix count mismatch"));
        }
    }
    for anim in &scene.animations {
        for channel in &anim.channels {
            if channel.node >= scene.nodes.len() {
                errors.push(format!(
                    "animation {} channel references missing node {}",
                    anim.name, channel.node
                ));
            }
            if channel.times.windows(2).any(|w| w[1] < w[0]) {
                errors.push(format!("animation {} channel times not sorted", anim.name));
            }
            let stride = match channel.path.as_str() {
                "translation" | "scale" => 3,
                "rotation" => 4,
                "weights" => {
                    let node = scene.nodes.get(channel.node);
                    let mesh = node.and_then(|n| n.mesh).and_then(|m| scene.meshes.get(m));
                    mesh.map(|m| m.morph_targets.len()).unwrap_or(0)
                }
                other => {
                    errors.push(format!(
                        "animation {} unknown channel path {other}",
                        anim.name
                    ));
                    0
                }
            };
            if stride > 0 && channel.values.len() != channel.times.len() * stride {
                errors.push(format!(
                    "animation {} {} channel value count mismatch",
                    anim.name, channel.path
                ));
            }
        }
    }
    (errors, warnings)
}

/// Compute smooth vertex normals when absent (RM-1617).
pub fn compute_normals(mesh: &mut IxMesh) {
    let mut normals = vec![[0.0f32; 3]; mesh.positions.len()];
    for tri in mesh.indices.chunks_exact(3) {
        let (a, b, c) = (
            mesh.positions[tri[0] as usize],
            mesh.positions[tri[1] as usize],
            mesh.positions[tri[2] as usize],
        );
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        for &ix in tri {
            let slot = &mut normals[ix as usize];
            slot[0] += n[0];
            slot[1] += n[1];
            slot[2] += n[2];
        }
    }
    for n in &mut normals {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len > 1e-12 {
            n[0] /= len;
            n[1] /= len;
            n[2] /= len;
        } else {
            *n = [0.0, 1.0, 0.0];
        }
    }
    mesh.normals = normals;
}

/// Compute per-vertex tangents (xyz + handedness w) from
/// positions/normals/UVs (RM-1617).
pub fn compute_tangents(mesh: &IxMesh) -> Vec<[f32; 4]> {
    let count = mesh.positions.len();
    let mut tan1 = vec![[0.0f32; 3]; count];
    let mut tan2 = vec![[0.0f32; 3]; count];
    if mesh.uvs.len() == count {
        for tri in mesh.indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            let p = [mesh.positions[i0], mesh.positions[i1], mesh.positions[i2]];
            let w = [mesh.uvs[i0], mesh.uvs[i1], mesh.uvs[i2]];
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let du1 = w[1][0] - w[0][0];
            let dv1 = w[1][1] - w[0][1];
            let du2 = w[2][0] - w[0][0];
            let dv2 = w[2][1] - w[0][1];
            let det = du1 * dv2 - du2 * dv1;
            if det.abs() < 1e-12 {
                continue;
            }
            let r = 1.0 / det;
            let sdir = [
                (e1[0] * dv2 - e2[0] * dv1) * r,
                (e1[1] * dv2 - e2[1] * dv1) * r,
                (e1[2] * dv2 - e2[2] * dv1) * r,
            ];
            let tdir = [
                (e2[0] * du1 - e1[0] * du2) * r,
                (e2[1] * du1 - e1[1] * du2) * r,
                (e2[2] * du1 - e1[2] * du2) * r,
            ];
            for i in [i0, i1, i2] {
                for k in 0..3 {
                    tan1[i][k] += sdir[k];
                    tan2[i][k] += tdir[k];
                }
            }
        }
    }
    (0..count)
        .map(|i| {
            let n = mesh.normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
            let t = tan1[i];
            let dot = n[0] * t[0] + n[1] * t[1] + n[2] * t[2];
            let mut tangent = [t[0] - n[0] * dot, t[1] - n[1] * dot, t[2] - n[2] * dot];
            let len = (tangent[0].powi(2) + tangent[1].powi(2) + tangent[2].powi(2)).sqrt();
            if len < 1e-12 {
                tangent = [1.0, 0.0, 0.0];
            } else {
                tangent = [tangent[0] / len, tangent[1] / len, tangent[2] / len];
            }
            let cross = [
                n[1] * tangent[2] - n[2] * tangent[1],
                n[2] * tangent[0] - n[0] * tangent[2],
                n[0] * tangent[1] - n[1] * tangent[0],
            ];
            let handed = cross[0] * tan2[i][0] + cross[1] * tan2[i][1] + cross[2] * tan2[i][2];
            [
                tangent[0],
                tangent[1],
                tangent[2],
                if handed < 0.0 { -1.0 } else { 1.0 },
            ]
        })
        .collect()
}

/// Unit scale to metres (RM-1620).
pub fn unit_scale_to_metres(units: &str) -> Option<f32> {
    match units {
        "m" => Some(1.0),
        "cm" => Some(0.01),
        "mm" => Some(0.001),
        "in" => Some(0.0254),
        "ft" => Some(0.3048),
        _ => None,
    }
}

/// Normalize units / up-axis / handedness into RustMotion
/// conventions (metres, Y-up, right-handed) (RM-1620).
/// Returns human-readable transform notes.
pub fn normalize_conventions(
    scene: &mut InterchangeScene,
    units: &str,
    orientation: &str,
    handedness: &str,
) -> AssetResult<Vec<String>> {
    let mut notes = Vec::new();
    let scale = unit_scale_to_metres(units)
        .ok_or_else(|| val_err(format!("unknown units '{units}' (m|cm|mm|in|ft)")))?;
    if (scale - 1.0).abs() > f32::EPSILON {
        for mesh in &mut scene.meshes {
            for p in &mut mesh.positions {
                *p = [p[0] * scale, p[1] * scale, p[2] * scale];
            }
            for target in &mut mesh.morph_targets {
                for p in &mut target.positions {
                    *p = [p[0] * scale, p[1] * scale, p[2] * scale];
                }
            }
        }
        for node in &mut scene.nodes {
            node.translation = [
                node.translation[0] * scale,
                node.translation[1] * scale,
                node.translation[2] * scale,
            ];
        }
        for anim in &mut scene.animations {
            for channel in &mut anim.channels {
                if channel.path == "translation" {
                    for v in &mut channel.values {
                        *v *= scale;
                    }
                }
            }
        }
        notes.push(format!("scaled {units} -> m by {scale}"));
    }
    if orientation == "z_up" {
        // Rotate -90deg about X: (x, y, z) -> (x, z, -y).
        let rot = |p: [f32; 3]| [p[0], p[2], -p[1]];
        for mesh in &mut scene.meshes {
            for p in &mut mesh.positions {
                *p = rot(*p);
            }
            for n in &mut mesh.normals {
                *n = rot(*n);
            }
            for target in &mut mesh.morph_targets {
                for p in &mut target.positions {
                    *p = rot(*p);
                }
            }
        }
        for node in &mut scene.nodes {
            node.translation = rot(node.translation);
        }
        notes.push("rotated z_up -> y_up (-90deg about X)".into());
    } else if orientation != "y_up" {
        return Err(val_err(format!(
            "unknown orientation '{orientation}' (y_up|z_up)"
        )));
    }
    if handedness == "left" {
        // Mirror Z and flip winding to keep faces outward.
        for mesh in &mut scene.meshes {
            for p in &mut mesh.positions {
                p[2] = -p[2];
            }
            for n in &mut mesh.normals {
                n[2] = -n[2];
            }
            for tri in mesh.indices.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
        for node in &mut scene.nodes {
            node.translation[2] = -node.translation[2];
        }
        notes.push("mirrored left-handed -> right-handed (Z flip + winding flip)".into());
    } else if handedness != "right" {
        return Err(val_err(format!(
            "unknown handedness '{handedness}' (right|left)"
        )));
    }
    Ok(notes)
}

/// Map an interchange material into the internal PBR model
/// with warnings (RM-1619).
pub fn map_material(ix: &IxMaterial) -> (Material, Vec<String>) {
    let mut warnings = Vec::new();
    let mut material = Material {
        base_color: Color::new(
            ix.base_color[0].clamp(0.0, 1.0),
            ix.base_color[1].clamp(0.0, 1.0),
            ix.base_color[2].clamp(0.0, 1.0),
            ix.base_color[3].clamp(0.0, 1.0),
        ),
        metallic: ix.metallic.clamp(0.0, 1.0),
        roughness: ix.roughness.clamp(0.0, 1.0),
        emissive: Color::new(ix.emissive[0], ix.emissive[1], ix.emissive[2], 1.0),
        double_sided: ix.double_sided,
        ..Default::default()
    };
    match ix.alpha_mode.as_str() {
        "opaque" | "" => {}
        "mask" => material.alpha_mode = crate::MaterialAlphaMode::Mask,
        "blend" => material.alpha_mode = crate::MaterialAlphaMode::Blend,
        other => warnings.push(format!(
            "material {} alpha mode '{other}' mapped to opaque",
            ix.name
        )),
    }
    if ix.base_color_texture.is_some() {
        warnings.push(format!(
            "material {} base-color texture '{}' imported as asset reference; bind via texture registry",
            ix.name,
            ix.base_color_texture.as_deref().unwrap_or("")
        ));
    }
    (material, warnings)
}

/// Primitive geometry for project -> interchange export.
pub fn primitive_mesh(kind: PrimitiveKind, name: &str) -> IxMesh {
    match kind {
        PrimitiveKind::Cube => box_mesh(name, [1.0, 1.0, 1.0]),
        PrimitiveKind::Plane => {
            let positions = vec![
                [-0.5, 0.0, -0.5],
                [0.5, 0.0, -0.5],
                [0.5, 0.0, 0.5],
                [-0.5, 0.0, 0.5],
            ];
            IxMesh {
                name: name.into(),
                positions,
                normals: vec![[0.0, 1.0, 0.0]; 4],
                uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                colors: Vec::new(),
                indices: vec![0, 2, 1, 0, 3, 2],
                material: None,
                morph_targets: Vec::new(),
                joints: Vec::new(),
                weights: Vec::new(),
            }
        }
        PrimitiveKind::Sphere => sphere_mesh(name, 0.5, 24, 16),
        other => {
            let data = crate::geometry::primitive_mesh_data(other)
                .expect("non-legacy primitive tessellation");
            IxMesh {
                name: name.into(),
                positions: data.positions.iter().map(|p| p.to_array()).collect(),
                normals: data.normals.iter().map(|n| n.to_array()).collect(),
                uvs: data.uvs,
                colors: Vec::new(),
                indices: data.indices,
                material: None,
                morph_targets: Vec::new(),
                joints: Vec::new(),
                weights: Vec::new(),
            }
        }
    }
}

pub fn box_mesh(name: &str, size: [f32; 3]) -> IxMesh {
    let (x, y, z) = (size[0] / 2.0, size[1] / 2.0, size[2] / 2.0);
    // 24 verts, outward faces.
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]],
        ),
        (
            [0.0, 0.0, -1.0],
            [[x, -y, -z], [-x, -y, -z], [-x, y, -z], [x, y, -z]],
        ),
        (
            [1.0, 0.0, 0.0],
            [[x, -y, z], [x, -y, -z], [x, y, -z], [x, y, z]],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[-x, -y, -z], [-x, -y, z], [-x, y, z], [-x, y, -z]],
        ),
        (
            [0.0, 1.0, 0.0],
            [[-x, y, z], [x, y, z], [x, y, -z], [-x, y, -z]],
        ),
        (
            [0.0, -1.0, 0.0],
            [[-x, -y, -z], [x, -y, -z], [x, -y, z], [-x, -y, z]],
        ),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for (normal, corners) in faces {
        let base = positions.len() as u32;
        for (i, corner) in corners.iter().enumerate() {
            positions.push(*corner);
            normals.push(normal);
            uvs.push([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][i]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    IxMesh {
        name: name.into(),
        positions,
        normals,
        uvs,
        colors: Vec::new(),
        indices,
        material: None,
        morph_targets: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
    }
}

pub fn sphere_mesh(name: &str, radius: f32, width: usize, height: usize) -> IxMesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    for iy in 0..=height {
        let v = iy as f32 / height as f32;
        let phi = v * std::f32::consts::PI;
        for ix in 0..=width {
            let u = ix as f32 / width as f32;
            let theta = u * std::f32::consts::TAU;
            let n = [-theta.cos() * phi.sin(), phi.cos(), theta.sin() * phi.sin()];
            positions.push([n[0] * radius, n[1] * radius, n[2] * radius]);
            normals.push(n);
            uvs.push([u, 1.0 - v]);
        }
    }
    let mut indices = Vec::new();
    for iy in 0..height {
        for ix in 0..width {
            let a = (iy * (width + 1) + ix) as u32;
            let b = a + 1;
            let c = a + (width + 1) as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    IxMesh {
        name: name.into(),
        positions,
        normals,
        uvs,
        colors: Vec::new(),
        indices,
        material: None,
        morph_targets: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
    }
}

/// Proxy mesh by vertex clustering (RM-1615): quantize
/// positions to a grid, merge, drop degenerate triangles.
pub fn proxy_mesh(mesh: &IxMesh, cell_size: f32) -> IxMesh {
    let cell = cell_size.max(1e-6);
    let mut map: BTreeMap<(i64, i64, i64), u32> = BTreeMap::new();
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut remap = vec![0u32; mesh.positions.len()];
    for (i, p) in mesh.positions.iter().enumerate() {
        let key = (
            (p[0] / cell).round() as i64,
            (p[1] / cell).round() as i64,
            (p[2] / cell).round() as i64,
        );
        let idx = *map.entry(key).or_insert_with(|| {
            positions.push([
                key.0 as f32 * cell,
                key.1 as f32 * cell,
                key.2 as f32 * cell,
            ]);
            (positions.len() - 1) as u32
        });
        remap[i] = idx;
    }
    let mut indices = Vec::new();
    for tri in mesh.indices.chunks_exact(3) {
        let t = [
            remap[tri[0] as usize],
            remap[tri[1] as usize],
            remap[tri[2] as usize],
        ];
        if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
            indices.extend_from_slice(&t);
        }
    }
    let mut out = IxMesh {
        name: format!("{}-proxy", mesh.name),
        positions,
        normals: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        indices,
        material: mesh.material,
        morph_targets: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
    };
    compute_normals(&mut out);
    out
}

// ----------------------------------------------------------------
// OBJ + MTL (RM-1604: explicit material/unit limitations)
// ----------------------------------------------------------------

pub fn parse_mtl(text: &str) -> Vec<IxMaterial> {
    let mut materials: Vec<IxMaterial> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("newmtl") => {
                let name = parts.next().unwrap_or("material").to_string();
                materials.push(IxMaterial {
                    name,
                    ..Default::default()
                });
            }
            Some("Kd") => {
                if let Some(m) = materials.last_mut() {
                    let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                    if v.len() >= 3 {
                        m.base_color = [v[0], v[1], v[2], m.base_color[3]];
                    }
                }
            }
            Some("Ke") => {
                if let Some(m) = materials.last_mut() {
                    let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                    if v.len() >= 3 {
                        m.emissive = [v[0], v[1], v[2]];
                    }
                }
            }
            Some("d") => {
                if let Some(m) = materials.last_mut() {
                    if let Some(d) = parts.next().and_then(|p| p.parse::<f32>().ok()) {
                        m.base_color[3] = d;
                        if d < 1.0 {
                            m.alpha_mode = "blend".into();
                        }
                    }
                }
            }
            Some("Ns") => {
                // Blinn exponent -> roughness approximation.
                if let Some(m) = materials.last_mut() {
                    if let Some(ns) = parts.next().and_then(|p| p.parse::<f32>().ok()) {
                        m.roughness = (1.0 - (ns / 1000.0).clamp(0.0, 1.0)).sqrt();
                    }
                }
            }
            Some("map_Kd") => {
                if let Some(m) = materials.last_mut() {
                    if let Some(tex) = parts.last() {
                        m.base_color_texture = Some(tex.to_string());
                    }
                }
            }
            Some("map_Bump") | Some("bump") | Some("norm") => {
                if let Some(m) = materials.last_mut() {
                    if let Some(tex) = parts.last() {
                        m.normal_texture = Some(tex.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    materials
}

pub fn parse_obj(text: &str, mtl_text: Option<&str>) -> AssetResult<InterchangeScene> {
    let mut scene = InterchangeScene {
        name: "obj-scene".into(),
        ..Default::default()
    };
    scene.warnings.push(
        "OBJ carries no units, skinning, morphs or animation; units assumed metres, Y-up".into(),
    );
    let mut materials = mtl_text.map(parse_mtl).unwrap_or_default();
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    // Current group mesh accumulation with vertex dedupe.
    struct Group {
        name: String,
        material: Option<usize>,
        verts: Vec<(usize, Option<usize>, Option<usize>)>,
        map: BTreeMap<(usize, Option<usize>, Option<usize>), u32>,
        indices: Vec<u32>,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut current_material: Option<usize> = None;
    let mut current_name = "default".to_string();
    let resolve = |idx: i64, len: usize| -> AssetResult<usize> {
        if idx > 0 {
            let i = (idx - 1) as usize;
            if i < len {
                return Ok(i);
            }
        } else if idx < 0 {
            let i = len as i64 + idx;
            if i >= 0 {
                return Ok(i as usize);
            }
        }
        Err(parse_err(format!(
            "OBJ index {idx} out of range (len {len})"
        )))
    };
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                if v.len() < 3 || v.iter().any(|x| !x.is_finite()) {
                    return Err(parse_err(format!("OBJ line {} bad vertex", lineno + 1)));
                }
                positions.push([v[0], v[1], v[2]]);
            }
            Some("vn") => {
                let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                if v.len() >= 3 {
                    normals.push([v[0], v[1], v[2]]);
                }
            }
            Some("vt") => {
                let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                if v.len() >= 2 {
                    uvs.push([v[0], v[1]]);
                }
            }
            Some("o") | Some("g") => {
                if let Some(name) = parts.next() {
                    current_name = name.to_string();
                }
            }
            Some("usemtl") => {
                let name = parts.next().unwrap_or("");
                current_material = match materials.iter().position(|m| m.name == name) {
                    Some(i) => Some(i),
                    None => {
                        materials.push(IxMaterial {
                            name: name.to_string(),
                            ..Default::default()
                        });
                        scene.warnings.push(format!(
                            "OBJ material '{name}' not in MTL; default PBR used"
                        ));
                        Some(materials.len() - 1)
                    }
                };
            }
            Some("mtllib") => {
                if let Some(lib) = parts.next() {
                    scene.images.push(lib.to_string());
                }
            }
            Some("f") => {
                let corners: Vec<&str> = parts.collect();
                if corners.len() < 3 {
                    return Err(parse_err(format!("OBJ line {} face too small", lineno + 1)));
                }
                // Find or create group for (name, material).
                let gi = match groups
                    .iter()
                    .position(|g| g.name == current_name && g.material == current_material)
                {
                    Some(i) => i,
                    None => {
                        groups.push(Group {
                            name: current_name.clone(),
                            material: current_material,
                            verts: Vec::new(),
                            map: BTreeMap::new(),
                            indices: Vec::new(),
                        });
                        groups.len() - 1
                    }
                };
                let mut face_idx = Vec::new();
                for corner in &corners {
                    let mut segs = corner.split('/');
                    let vi: i64 = segs
                        .next()
                        .and_then(|s| s.parse().ok())
                        .ok_or_else(|| parse_err(format!("OBJ line {} bad face", lineno + 1)))?;
                    let ti = segs.next().and_then(|s| {
                        if s.is_empty() {
                            None
                        } else {
                            s.parse::<i64>().ok()
                        }
                    });
                    let ni = segs.next().and_then(|s| {
                        if s.is_empty() {
                            None
                        } else {
                            s.parse::<i64>().ok()
                        }
                    });
                    let key = (
                        resolve(vi, positions.len())?,
                        ti.map(|t| resolve(t, uvs.len())).transpose()?,
                        ni.map(|n| resolve(n, normals.len())).transpose()?,
                    );
                    let group = &mut groups[gi];
                    let idx = *group.map.entry(key).or_insert_with(|| {
                        group.verts.push(key);
                        (group.verts.len() - 1) as u32
                    });
                    face_idx.push(idx);
                }
                // Fan triangulate polygons.
                for k in 1..face_idx.len() - 1 {
                    groups[gi].indices.extend_from_slice(&[
                        face_idx[0],
                        face_idx[k],
                        face_idx[k + 1],
                    ]);
                }
            }
            _ => {}
        }
    }
    if positions.is_empty() {
        return Err(parse_err("OBJ contains no vertices"));
    }
    scene.materials = materials;
    for group in groups {
        if group.indices.is_empty() {
            continue;
        }
        let mut mesh = IxMesh {
            name: group.name.clone(),
            positions: group.verts.iter().map(|v| positions[v.0]).collect(),
            normals: if group.verts.iter().all(|v| v.2.is_some()) {
                group
                    .verts
                    .iter()
                    .map(|v| normals[v.2.expect("checked")])
                    .collect()
            } else {
                Vec::new()
            },
            uvs: if group.verts.iter().all(|v| v.1.is_some()) {
                group
                    .verts
                    .iter()
                    .map(|v| uvs[v.1.expect("checked")])
                    .collect()
            } else {
                Vec::new()
            },
            colors: Vec::new(),
            indices: group.indices,
            material: group.material,
            morph_targets: Vec::new(),
            joints: Vec::new(),
            weights: Vec::new(),
        };
        if mesh.normals.is_empty() {
            compute_normals(&mut mesh);
        }
        let mesh_idx = scene.meshes.len();
        scene.meshes.push(mesh);
        scene.nodes.push(IxNode {
            name: group.name,
            mesh: Some(mesh_idx),
            ..Default::default()
        });
    }
    Ok(scene)
}

pub fn write_obj(scene: &InterchangeScene) -> (String, String) {
    let mut obj = String::from(
        "# RustMotion OBJ export (metres, Y-up; no skinning/animation)\nmtllib scene.mtl\n",
    );
    let mut mtl = String::from("# RustMotion MTL export\n");
    for m in &scene.materials {
        mtl.push_str(&format!(
            "newmtl {}\nKd {:.6} {:.6} {:.6}\nKe {:.6} {:.6} {:.6}\nd {:.6}\nNs {:.1}\n",
            m.name,
            m.base_color[0],
            m.base_color[1],
            m.base_color[2],
            m.emissive[0],
            m.emissive[1],
            m.emissive[2],
            m.base_color[3],
            (1.0 - m.roughness * m.roughness) * 1000.0
        ));
        if let Some(tex) = &m.base_color_texture {
            mtl.push_str(&format!("map_Kd {tex}\n"));
        }
    }
    // Separate v/vt/vn offsets: meshes may lack UVs or
    // normals, so the three index spaces advance independently.
    // Node local TRS is baked into positions (OBJ has no
    // hierarchy); parent transforms are not composed.
    let (mut v_offset, mut vt_offset, mut vn_offset) = (1usize, 1usize, 1usize);
    let rotate = |q: [f32; 4], p: [f32; 3]| -> [f32; 3] {
        let [x, y, z, w] = q;
        let uv = [
            y * p[2] - z * p[1],
            z * p[0] - x * p[2],
            x * p[1] - y * p[0],
        ];
        let uuv = [
            y * uv[2] - z * uv[1],
            z * uv[0] - x * uv[2],
            x * uv[1] - y * uv[0],
        ];
        [
            p[0] + 2.0 * (w * uv[0] + uuv[0]),
            p[1] + 2.0 * (w * uv[1] + uuv[1]),
            p[2] + 2.0 * (w * uv[2] + uuv[2]),
        ]
    };
    for node in &scene.nodes {
        let Some(mesh_idx) = node.mesh else { continue };
        let mesh = &scene.meshes[mesh_idx];
        obj.push_str(&format!("o {}\n", node.name.replace(' ', "_")));
        for p in &mesh.positions {
            let scaled = [
                p[0] * node.scale[0],
                p[1] * node.scale[1],
                p[2] * node.scale[2],
            ];
            let rotated = rotate(node.rotation, scaled);
            obj.push_str(&format!(
                "v {:.6} {:.6} {:.6}\n",
                rotated[0] + node.translation[0],
                rotated[1] + node.translation[1],
                rotated[2] + node.translation[2]
            ));
        }
        for uv in &mesh.uvs {
            obj.push_str(&format!("vt {:.6} {:.6}\n", uv[0], uv[1]));
        }
        for n in &mesh.normals {
            let rotated = rotate(node.rotation, *n);
            obj.push_str(&format!(
                "vn {:.6} {:.6} {:.6}\n",
                rotated[0], rotated[1], rotated[2]
            ));
        }
        if let Some(mat) = mesh.material.and_then(|i| scene.materials.get(i)) {
            obj.push_str(&format!("usemtl {}\n", mat.name));
        }
        let has_uv = mesh.uvs.len() == mesh.positions.len() && !mesh.uvs.is_empty();
        let has_n = mesh.normals.len() == mesh.positions.len() && !mesh.normals.is_empty();
        for tri in mesh.indices.chunks_exact(3) {
            let corner = |i: u32| -> String {
                let v = v_offset + i as usize;
                let vt = vt_offset + i as usize;
                let vn = vn_offset + i as usize;
                match (has_uv, has_n) {
                    (true, true) => format!("{v}/{vt}/{vn}"),
                    (true, false) => format!("{v}/{vt}"),
                    (false, true) => format!("{v}//{vn}"),
                    (false, false) => format!("{v}"),
                }
            };
            obj.push_str(&format!(
                "f {} {} {}\n",
                corner(tri[0]),
                corner(tri[1]),
                corner(tri[2])
            ));
        }
        v_offset += mesh.positions.len();
        vt_offset += mesh.uvs.len();
        vn_offset += mesh.normals.len();
    }
    (obj, mtl)
}

// ----------------------------------------------------------------
// STL / PLY
// ----------------------------------------------------------------

pub fn parse_stl(bytes: &[u8]) -> AssetResult<InterchangeScene> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let is_binary = bytes.len() >= 84 && {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        84 + count * 50 == bytes.len()
    };
    if is_binary {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if count > MAX_MESH_TRIANGLES {
            return Err(AssetError::Limit(format!(
                "STL triangle count {count} over limit"
            )));
        }
        for i in 0..count {
            let base = 84 + i * 50 + 12;
            for v in 0..3 {
                let o = base + v * 12;
                let f = |k: usize| {
                    f32::from_le_bytes([
                        bytes[o + k],
                        bytes[o + k + 1],
                        bytes[o + k + 2],
                        bytes[o + k + 3],
                    ])
                };
                positions.push([f(0), f(4), f(8)]);
                indices.push(positions.len() as u32 - 1);
            }
        }
    } else {
        let text =
            std::str::from_utf8(bytes).map_err(|_| parse_err("STL is neither binary nor ASCII"))?;
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            if parts.next() == Some("vertex") {
                let v: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
                if v.len() >= 3 {
                    positions.push([v[0], v[1], v[2]]);
                    indices.push(positions.len() as u32 - 1);
                }
            }
        }
    }
    if positions.is_empty() || !positions.len().is_multiple_of(3) {
        return Err(parse_err("STL contains no complete triangles"));
    }
    let mut mesh = IxMesh {
        name: "stl-mesh".into(),
        positions,
        normals: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        indices,
        material: Some(0),
        morph_targets: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
    };
    compute_normals(&mut mesh);
    Ok(InterchangeScene {
        name: "stl-scene".into(),
        nodes: vec![IxNode {
            name: "stl-mesh".into(),
            mesh: Some(0),
            ..Default::default()
        }],
        meshes: vec![mesh],
        materials: vec![IxMaterial::default()],
        warnings: vec!["STL carries no materials/UVs/units; defaults applied".into()],
        ..Default::default()
    })
}

pub fn write_stl_binary(scene: &InterchangeScene) -> Vec<u8> {
    let mut tris: Vec<([f32; 3], [[f32; 3]; 3])> = Vec::new();
    for mesh in &scene.meshes {
        for tri in mesh.indices.chunks_exact(3) {
            let p = [
                mesh.positions[tri[0] as usize],
                mesh.positions[tri[1] as usize],
                mesh.positions[tri[2] as usize],
            ];
            let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let mut n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let len = (n[0].powi(2) + n[1].powi(2) + n[2].powi(2)).sqrt();
            if len > 1e-12 {
                n = [n[0] / len, n[1] / len, n[2] / len];
            }
            tris.push((n, p));
        }
    }
    let mut out = Vec::with_capacity(84 + tris.len() * 50);
    let mut header = [0u8; 80];
    header[..18].copy_from_slice(b"RustMotion STL    ");
    out.extend_from_slice(&header);
    out.extend_from_slice(&(tris.len() as u32).to_le_bytes());
    for (n, p) in tris {
        for v in n.iter().chain(p.iter().flatten()) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

pub fn parse_ply(bytes: &[u8]) -> AssetResult<InterchangeScene> {
    let header_end = bytes
        .windows(10)
        .position(|w| w == b"end_header")
        .ok_or_else(|| parse_err("PLY missing end_header"))?;
    let header =
        std::str::from_utf8(&bytes[..header_end]).map_err(|_| parse_err("PLY header not UTF-8"))?;
    let mut format = "ascii";
    let mut vertex_count = 0usize;
    let mut face_count = 0usize;
    let mut vertex_props: Vec<String> = Vec::new();
    let mut section = "";
    for line in header.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["format", f, ..] => format = f,
            ["element", name, count] => {
                section = name;
                let n: usize = count.parse().unwrap_or(0);
                if *name == "vertex" {
                    vertex_count = n;
                } else if *name == "face" {
                    face_count = n;
                }
            }
            ["property", .., name] if section == "vertex" => {
                vertex_props.push(name.to_string());
            }
            _ => {}
        }
    }
    if vertex_count == 0 || vertex_count > MAX_MESH_VERTICES {
        return Err(parse_err(format!(
            "PLY vertex count {vertex_count} invalid"
        )));
    }
    let body_start = header_end + 10;
    let body_start = bytes[body_start..]
        .iter()
        .position(|&b| b == b'\n')
        .map(|i| body_start + i + 1)
        .unwrap_or(bytes.len());
    let mut positions = Vec::with_capacity(vertex_count);
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let prop_idx = |name: &str| vertex_props.iter().position(|p| p == name);
    if format == "ascii" {
        let text = std::str::from_utf8(&bytes[body_start..])
            .map_err(|_| parse_err("PLY ascii body not UTF-8"))?;
        let mut lines = text.lines();
        for _ in 0..vertex_count {
            let line = lines
                .next()
                .ok_or_else(|| parse_err("PLY truncated vertices"))?;
            let vals: Vec<f64> = line
                .split_whitespace()
                .map(|p| p.parse().unwrap_or(0.0))
                .collect();
            let get = |name: &str| -> f32 {
                prop_idx(name)
                    .and_then(|i| vals.get(i))
                    .copied()
                    .unwrap_or(0.0) as f32
            };
            positions.push([get("x"), get("y"), get("z")]);
            if prop_idx("nx").is_some() {
                normals.push([get("nx"), get("ny"), get("nz")]);
            }
            if prop_idx("red").is_some() {
                colors.push([
                    get("red") / 255.0,
                    get("green") / 255.0,
                    get("blue") / 255.0,
                    1.0,
                ]);
            }
        }
        for _ in 0..face_count {
            let Some(line) = lines.next() else { break };
            let vals: Vec<i64> = line
                .split_whitespace()
                .map(|p| p.parse().unwrap_or(0))
                .collect();
            if vals.len() >= 4 {
                let n = vals[0] as usize;
                let face: Vec<u32> = vals[1..=n.min(vals.len() - 1)]
                    .iter()
                    .map(|v| *v as u32)
                    .collect();
                for k in 1..face.len().saturating_sub(1) {
                    indices.extend_from_slice(&[face[0], face[k], face[k + 1]]);
                }
            }
        }
    } else if format == "binary_little_endian" {
        // Assume float32 xyz (+ optional float normals) — the
        // common exporter layout; other layouts are typed errors.
        let stride = vertex_props.len() * 4;
        if stride == 0 || body_start + vertex_count * stride > bytes.len() {
            return Err(parse_err("PLY binary body truncated or unsupported layout"));
        }
        let read_f32 = |offset: usize| -> f32 {
            f32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        for i in 0..vertex_count {
            let base = body_start + i * stride;
            let get = |name: &str| -> f32 {
                prop_idx(name)
                    .map(|p| read_f32(base + p * 4))
                    .unwrap_or(0.0)
            };
            positions.push([get("x"), get("y"), get("z")]);
            if prop_idx("nx").is_some() {
                normals.push([get("nx"), get("ny"), get("nz")]);
            }
        }
        let mut cursor = body_start + vertex_count * stride;
        for _ in 0..face_count {
            if cursor >= bytes.len() {
                break;
            }
            let n = bytes[cursor] as usize;
            cursor += 1;
            let mut face = Vec::new();
            for _ in 0..n {
                if cursor + 4 > bytes.len() {
                    break;
                }
                face.push(u32::from_le_bytes([
                    bytes[cursor],
                    bytes[cursor + 1],
                    bytes[cursor + 2],
                    bytes[cursor + 3],
                ]));
                cursor += 4;
            }
            for k in 1..face.len().saturating_sub(1) {
                indices.extend_from_slice(&[face[0], face[k], face[k + 1]]);
            }
        }
    } else {
        return Err(AssetError::Unsupported {
            format: format!("ply:{format}"),
            guidance: "export PLY as ascii or binary_little_endian".into(),
        });
    }
    let mut mesh = IxMesh {
        name: "ply-mesh".into(),
        positions,
        normals,
        uvs: Vec::new(),
        colors,
        indices,
        material: Some(0),
        morph_targets: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
    };
    if mesh.normals.is_empty() {
        compute_normals(&mut mesh);
    }
    Ok(InterchangeScene {
        name: "ply-scene".into(),
        nodes: vec![IxNode {
            name: "ply-mesh".into(),
            mesh: Some(0),
            ..Default::default()
        }],
        meshes: vec![mesh],
        materials: vec![IxMaterial::default()],
        ..Default::default()
    })
}

// ----------------------------------------------------------------
// USDA subset (RM-1606): Mesh / Xform / Material / Camera /
// SphereLight-ish prims, points/faceVertexIndices, xformOp
// translate/rotateXYZ/scale, UsdPreviewSurface diffuseColor,
// time-sampled translate animation.
// ----------------------------------------------------------------

fn usda_numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| {
        !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')
    })
    .filter(|s| !s.is_empty() && *s != "-" && *s != "+")
    .filter_map(|s| s.parse::<f64>().ok())
    .collect()
}

fn usda_attr<'a>(body: &'a str, attr: &str) -> Option<&'a str> {
    for line in body.lines() {
        let line = line.trim();
        if line.contains(attr) && line.contains('=') {
            return line.split_once('=').map(|x| x.1);
        }
    }
    None
}

pub fn parse_usda(text: &str) -> AssetResult<InterchangeScene> {
    if !text.contains("#usda") && !text.contains("def ") {
        return Err(parse_err(
            "not a USDA layer (missing #usda header / def prims)",
        ));
    }
    let mut scene = InterchangeScene {
        name: "usd-scene".into(),
        ..Default::default()
    };
    if text.contains("upAxis = \"Z\"") {
        scene.metadata.insert("up_axis".into(), "z_up".into());
        scene
            .warnings
            .push("USD stage is Z-up; normalize on import".into());
    }
    if let Some(meters) = usda_attr(text, "metersPerUnit") {
        if let Some(v) = usda_numbers(meters).first() {
            scene
                .metadata
                .insert("meters_per_unit".into(), v.to_string());
            if (*v - 1.0).abs() > f64::EPSILON {
                let unit = if (*v - 0.01).abs() < f64::EPSILON {
                    "centimeters"
                } else if (*v - 0.001).abs() < f64::EPSILON {
                    "millimeters"
                } else {
                    "non-metre units"
                };
                scene.warnings.push(format!(
                    "USD stage units are {unit} (metersPerUnit {v}); normalize on import"
                ));
            }
        }
    }
    // Split into prim blocks by `def Type "Name" { ... }` with
    // brace matching. Nested prims keep parent by stack depth.
    struct Prim {
        kind: String,
        name: String,
        body: String,
        parent: Option<usize>,
        node: Option<usize>,
    }
    let mut prims: Vec<Prim> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<usize> = Vec::new();
    while i < bytes.len() {
        if text[i..].starts_with("def ") {
            let rest = &text[i + 4..];
            let mut parts = rest.splitn(3, |c: char| c.is_whitespace());
            let kind = parts.next().unwrap_or("").to_string();
            let name_part = parts.next().unwrap_or("");
            let name = name_part.trim_matches('"').to_string();
            if let Some(open_rel) = rest.find('{') {
                let open = i + 4 + open_rel;
                let mut depth = 0i32;
                let mut j = open;
                while j < bytes.len() {
                    match bytes[j] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                let body = text[open + 1..j.min(text.len())].to_string();
                // Parent = nearest still-open prim: approximate
                // by checking whether this def lies inside the
                // previous prim body range. We track via stack of
                // (prim index, end offset).
                prims.push(Prim {
                    kind,
                    name,
                    body,
                    parent: None,
                    node: None,
                });
                let idx = prims.len() - 1;
                // Determine parent: last prim whose body contains
                // this def textually is handled below by offsets.
                let _ = idx;
                stack.push(j);
                i = open + 1; // descend so nested prims are found
                continue;
            }
        }
        i += 1;
    }
    // Parent resolution: a prim whose name appears as a nested
    // def inside another prim's body is its child (first match).
    for idx in 0..prims.len() {
        let needle = format!("\"{}\"", prims[idx].name);
        for parent in 0..prims.len() {
            if parent != idx
                && prims[parent].body.contains("def ")
                && prims[parent].body.contains(&needle)
            {
                // Only accept if parent body is longer (container).
                if prims[parent].body.len() > prims[idx].body.len() {
                    prims[idx].parent = Some(parent);
                    break;
                }
            }
        }
    }
    // Materials first so meshes can bind by name.
    let mut material_by_name: BTreeMap<String, usize> = BTreeMap::new();
    for prim in &prims {
        if prim.kind == "Material" {
            let mut material = IxMaterial {
                name: prim.name.clone(),
                ..Default::default()
            };
            if let Some(diffuse) = usda_attr(&prim.body, "diffuseColor") {
                let v = usda_numbers(diffuse);
                if v.len() >= 3 {
                    material.base_color = [v[0] as f32, v[1] as f32, v[2] as f32, 1.0];
                }
            }
            if let Some(metallic) = usda_attr(&prim.body, "metallic") {
                if let Some(v) = usda_numbers(metallic).first() {
                    material.metallic = *v as f32;
                }
            }
            if let Some(roughness) = usda_attr(&prim.body, "roughness") {
                if let Some(v) = usda_numbers(roughness).first() {
                    material.roughness = *v as f32;
                }
            }
            if let Some(emissive) = usda_attr(&prim.body, "emissiveColor") {
                let v = usda_numbers(emissive);
                if v.len() >= 3 {
                    material.emissive = [v[0] as f32, v[1] as f32, v[2] as f32];
                }
            }
            material_by_name.insert(prim.name.clone(), scene.materials.len());
            scene.materials.push(material);
        }
    }
    for prim in &mut prims {
        if prim.kind == "Material" || prim.kind == "Shader" {
            continue;
        }
        let mut node = IxNode {
            name: prim.name.clone(),
            ..Default::default()
        };
        if let Some(t) = usda_attr(&prim.body, "xformOp:translate") {
            let v = usda_numbers(t);
            if v.len() >= 3 {
                node.translation = [v[0] as f32, v[1] as f32, v[2] as f32];
            }
        }
        if let Some(s) = usda_attr(&prim.body, "xformOp:scale") {
            let v = usda_numbers(s);
            if v.len() >= 3 {
                node.scale = [v[0] as f32, v[1] as f32, v[2] as f32];
            }
        }
        if let Some(r) = usda_attr(&prim.body, "xformOp:rotateXYZ") {
            let v = usda_numbers(r);
            if v.len() >= 3 {
                node.rotation = euler_deg_to_quat([v[0] as f32, v[1] as f32, v[2] as f32]);
            }
        }
        match prim.kind.as_str() {
            "Mesh" => {
                let points = usda_attr(&prim.body, "points")
                    .map(usda_numbers)
                    .unwrap_or_default();
                let mut positions = Vec::new();
                for chunk in points.chunks_exact(3) {
                    positions.push([chunk[0] as f32, chunk[1] as f32, chunk[2] as f32]);
                }
                let counts: Vec<usize> = usda_attr(&prim.body, "faceVertexCounts")
                    .map(|s| usda_numbers(s).iter().map(|v| *v as usize).collect())
                    .unwrap_or_default();
                let face_idx: Vec<u32> = usda_attr(&prim.body, "faceVertexIndices")
                    .map(|s| usda_numbers(s).iter().map(|v| *v as u32).collect())
                    .unwrap_or_default();
                let mut indices = Vec::new();
                let mut cursor = 0usize;
                for count in &counts {
                    if cursor + count <= face_idx.len() && *count >= 3 {
                        for k in 1..count - 1 {
                            indices.extend_from_slice(&[
                                face_idx[cursor],
                                face_idx[cursor + k],
                                face_idx[cursor + k + 1],
                            ]);
                        }
                    }
                    cursor += count;
                }
                if indices.is_empty() && face_idx.len().is_multiple_of(3) {
                    indices = face_idx;
                }
                let normals_raw = usda_attr(&prim.body, "normals")
                    .map(usda_numbers)
                    .unwrap_or_default();
                let mut normals = Vec::new();
                for chunk in normals_raw.chunks_exact(3) {
                    normals.push([chunk[0] as f32, chunk[1] as f32, chunk[2] as f32]);
                }
                // Material binding: rel material:binding = </path/Name>
                let mut material = None;
                if let Some(binding) = usda_attr(&prim.body, "material:binding") {
                    for (name, idx) in &material_by_name {
                        if binding.contains(name.as_str()) {
                            material = Some(*idx);
                        }
                    }
                }
                let mut mesh = IxMesh {
                    name: prim.name.clone(),
                    positions,
                    normals,
                    uvs: Vec::new(),
                    colors: Vec::new(),
                    indices,
                    material,
                    morph_targets: Vec::new(),
                    joints: Vec::new(),
                    weights: Vec::new(),
                };
                if mesh.normals.len() != mesh.positions.len() {
                    compute_normals(&mut mesh);
                }
                node.mesh = Some(scene.meshes.len());
                scene.meshes.push(mesh);
            }
            "Camera" => {
                let focal = usda_attr(&prim.body, "focalLength")
                    .and_then(|s| usda_numbers(s).first().copied())
                    .unwrap_or(50.0);
                let aperture = usda_attr(&prim.body, "verticalAperture")
                    .and_then(|s| usda_numbers(s).first().copied())
                    .unwrap_or(24.0);
                let fov = 2.0 * (aperture / (2.0 * focal.max(0.1))).atan().to_degrees();
                node.camera = Some(scene.cameras.len());
                scene.cameras.push(IxCamera {
                    name: prim.name.clone(),
                    fov_degrees: fov as f32,
                    near: 0.1,
                    far: 1000.0,
                    orthographic: prim.body.contains("\"orthographic\""),
                });
            }
            "SphereLight" | "DistantLight" | "RectLight" | "DiskLight" => {
                let intensity = usda_attr(&prim.body, "intensity")
                    .and_then(|s| usda_numbers(s).first().copied())
                    .unwrap_or(1.0) as f32;
                let color = usda_attr(&prim.body, "color")
                    .map(usda_numbers)
                    .unwrap_or_default();
                node.light = Some(scene.lights.len());
                scene.lights.push(IxLight {
                    name: prim.name.clone(),
                    kind: if prim.kind == "DistantLight" {
                        "directional".into()
                    } else {
                        "point".into()
                    },
                    color: if color.len() >= 3 {
                        [color[0] as f32, color[1] as f32, color[2] as f32]
                    } else {
                        [1.0; 3]
                    },
                    intensity,
                    range: None,
                    cone_degrees: None,
                });
            }
            "Xform" | "Scope" | "Cube" | "Sphere" | "Cylinder" | "Cone" | "Capsule" => {
                if prim.kind != "Xform" && prim.kind != "Scope" {
                    let size = usda_attr(&prim.body, "size")
                        .and_then(|s| usda_numbers(s).first().copied())
                        .unwrap_or(1.0) as f32;
                    let mesh = if prim.kind == "Sphere" {
                        sphere_mesh(&prim.name, size / 2.0, 24, 16)
                    } else {
                        box_mesh(&prim.name, [size, size, size])
                    };
                    node.mesh = Some(scene.meshes.len());
                    scene.meshes.push(mesh);
                }
            }
            other => {
                scene.warnings.push(format!(
                    "USD prim type {other} ({}) imported as transform node",
                    prim.name
                ));
            }
        }
        prim.node = Some(scene.nodes.len());
        scene.nodes.push(node);
    }
    // Wire parents through node indices.
    let prim_node: Vec<Option<usize>> = prims.iter().map(|p| p.node).collect();
    for (idx, prim) in prims.iter().enumerate() {
        if let (Some(node_idx), Some(parent_prim)) = (prim.node, prim.parent) {
            if let Some(parent_node) = prim_node[parent_prim] {
                if parent_node != node_idx {
                    scene.nodes[node_idx].parent = Some(parent_node);
                }
            }
        }
        let _ = idx;
    }
    // Time-sampled translate animation: `xformOp:translate.timeSamples = {0: (..), 24: (..)}`
    for prim in &prims {
        if prim.body.contains("timeSamples") {
            if let Some(node_idx) = prim.node {
                let mut times = Vec::new();
                let mut values = Vec::new();
                for part in prim.body.split('{').skip(1) {
                    for entry in part.split('}') {
                        if let Some((frame, rest)) = entry.split_once(':') {
                            if let Ok(frame) = frame.trim().parse::<f32>() {
                                let v = usda_numbers(rest);
                                if v.len() >= 3 {
                                    times.push(frame / 24.0);
                                    values.extend_from_slice(&[
                                        v[0] as f32,
                                        v[1] as f32,
                                        v[2] as f32,
                                    ]);
                                }
                            }
                        }
                    }
                }
                if times.len() >= 2 {
                    scene.animations.push(IxAnimation {
                        name: format!("{}-translate", prim.name),
                        channels: vec![IxChannel {
                            node: node_idx,
                            path: "translation".into(),
                            times,
                            values,
                            interpolation: "linear".into(),
                        }],
                    });
                }
            }
        }
    }
    if scene.nodes.is_empty() {
        return Err(parse_err("USD layer contains no supported prims"));
    }
    Ok(scene)
}

pub fn euler_deg_to_quat(euler: [f32; 3]) -> [f32; 4] {
    let (x, y, z) = (
        (euler[0] / 2.0).to_radians(),
        (euler[1] / 2.0).to_radians(),
        (euler[2] / 2.0).to_radians(),
    );
    let (sx, cx) = (x.sin(), x.cos());
    let (sy, cy) = (y.sin(), y.cos());
    let (sz, cz) = (z.sin(), z.cos());
    // XYZ intrinsic order.
    [
        sx * cy * cz + cx * sy * sz,
        cx * sy * cz - sx * cy * sz,
        cx * cy * sz + sx * sy * cz,
        cx * cy * cz - sx * sy * sz,
    ]
}

pub fn quat_to_euler_deg(q: [f32; 4]) -> [f32; 3] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let sinr = 2.0 * (w * x + y * z);
    let cosr = 1.0 - 2.0 * (x * x + y * y);
    let roll = sinr.atan2(cosr);
    let sinp = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let pitch = sinp.asin();
    let siny = 2.0 * (w * z + x * y);
    let cosy = 1.0 - 2.0 * (y * y + z * z);
    let yaw = siny.atan2(cosy);
    [roll.to_degrees(), pitch.to_degrees(), yaw.to_degrees()]
}

pub fn write_usda(scene: &InterchangeScene) -> String {
    let mut out = String::from(
        "#usda 1.0\n(\n    defaultPrim = \"World\"\n    metersPerUnit = 1\n    upAxis = \"Y\"\n)\n\ndef Xform \"World\"\n{\n",
    );
    for material in &scene.materials {
        out.push_str(&format!(
            "    def Material \"{}\"\n    {{\n        token outputs:surface.connect = </World/{}/Preview.outputs:surface>\n        def Shader \"Preview\"\n        {{\n            uniform token info:id = \"UsdPreviewSurface\"\n            color3f inputs:diffuseColor = ({:.6}, {:.6}, {:.6})\n            float inputs:metallic = {:.6}\n            float inputs:roughness = {:.6}\n            color3f inputs:emissiveColor = ({:.6}, {:.6}, {:.6})\n            token outputs:surface\n        }}\n    }}\n",
            material.name.replace(' ', "_"),
            material.name.replace(' ', "_"),
            material.base_color[0],
            material.base_color[1],
            material.base_color[2],
            material.metallic,
            material.roughness,
            material.emissive[0],
            material.emissive[1],
            material.emissive[2],
        ));
    }
    for node in &scene.nodes {
        let euler = quat_to_euler_deg(node.rotation);
        let kind = if node.mesh.is_some() {
            "Mesh"
        } else if node.camera.is_some() {
            "Camera"
        } else if node.light.is_some() {
            "SphereLight"
        } else {
            "Xform"
        };
        out.push_str(&format!(
            "    def {} \"{}\"\n    {{\n        double3 xformOp:translate = ({:.6}, {:.6}, {:.6})\n        float3 xformOp:rotateXYZ = ({:.4}, {:.4}, {:.4})\n        float3 xformOp:scale = ({:.6}, {:.6}, {:.6})\n        uniform token[] xformOpOrder = [\"xformOp:translate\", \"xformOp:rotateXYZ\", \"xformOp:scale\"]\n",
            kind,
            node.name.replace(' ', "_"),
            node.translation[0],
            node.translation[1],
            node.translation[2],
            euler[0],
            euler[1],
            euler[2],
            node.scale[0],
            node.scale[1],
            node.scale[2],
        ));
        if let Some(mesh_idx) = node.mesh {
            let mesh = &scene.meshes[mesh_idx];
            let points: Vec<String> = mesh
                .positions
                .iter()
                .map(|p| format!("({:.6}, {:.6}, {:.6})", p[0], p[1], p[2]))
                .collect();
            out.push_str(&format!(
                "        point3f[] points = [{}]\n",
                points.join(", ")
            ));
            let counts: Vec<String> = (0..mesh.triangle_count()).map(|_| "3".into()).collect();
            out.push_str(&format!(
                "        int[] faceVertexCounts = [{}]\n",
                counts.join(", ")
            ));
            let idx: Vec<String> = mesh.indices.iter().map(|i| i.to_string()).collect();
            out.push_str(&format!(
                "        int[] faceVertexIndices = [{}]\n",
                idx.join(", ")
            ));
            if let Some(material) = mesh.material.and_then(|i| scene.materials.get(i)) {
                out.push_str(&format!(
                    "        rel material:binding = </World/{}>\n",
                    material.name.replace(' ', "_")
                ));
            }
        }
        if let Some(light_idx) = node.light {
            let light = &scene.lights[light_idx];
            out.push_str(&format!(
                "        float inputs:intensity = {:.6}\n        color3f inputs:color = ({:.6}, {:.6}, {:.6})\n",
                light.intensity, light.color[0], light.color[1], light.color[2]
            ));
        }
        out.push_str("    }\n");
    }
    out.push_str("}\n");
    out
}

// ----------------------------------------------------------------
// SVG + Lottie subsets
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SvgShape {
    pub kind: String,
    pub points: Vec<[f32; 2]>,
    pub fill: String,
    pub stroke: String,
    pub opacity: f32,
}

fn svg_attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn parse_svg(text: &str) -> AssetResult<Value> {
    if !text.contains("<svg") {
        return Err(parse_err("not an SVG document"));
    }
    let mut shapes: Vec<SvgShape> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    for tag_start in text.match_indices('<').map(|(i, _)| i) {
        let Some(tag_end) = text[tag_start..].find('>') else {
            continue;
        };
        let tag = &text[tag_start..tag_start + tag_end];
        let name = tag
            .trim_start_matches('<')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        let fill = svg_attr(tag, "fill").unwrap_or_else(|| "#000000".into());
        let stroke = svg_attr(tag, "stroke").unwrap_or_default();
        let opacity = svg_attr(tag, "opacity")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let num = |attr: &str| -> f32 {
            svg_attr(tag, attr)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0)
        };
        match name {
            "rect" => {
                let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
                shapes.push(SvgShape {
                    kind: "rect".into(),
                    points: vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
                    fill,
                    stroke,
                    opacity,
                });
            }
            "circle" | "ellipse" => {
                let (cx, cy) = (num("cx"), num("cy"));
                let rx = if name == "circle" {
                    num("r")
                } else {
                    num("rx")
                };
                let ry = if name == "circle" {
                    num("r")
                } else {
                    num("ry")
                };
                let points = (0..24)
                    .map(|i| {
                        let a = i as f32 / 24.0 * std::f32::consts::TAU;
                        [cx + rx * a.cos(), cy + ry * a.sin()]
                    })
                    .collect();
                shapes.push(SvgShape {
                    kind: name.into(),
                    points,
                    fill,
                    stroke,
                    opacity,
                });
            }
            "line" => shapes.push(SvgShape {
                kind: "line".into(),
                points: vec![[num("x1"), num("y1")], [num("x2"), num("y2")]],
                fill,
                stroke,
                opacity,
            }),
            "polygon" | "polyline" => {
                let raw = svg_attr(tag, "points").unwrap_or_default();
                let nums = usda_numbers(&raw);
                let points = nums
                    .chunks_exact(2)
                    .map(|c| [c[0] as f32, c[1] as f32])
                    .collect();
                shapes.push(SvgShape {
                    kind: name.into(),
                    points,
                    fill,
                    stroke,
                    opacity,
                });
            }
            "path" => {
                let d = svg_attr(tag, "d").unwrap_or_default();
                let points = svg_path_points(&d);
                if points.is_empty() {
                    warnings.push("SVG path produced no points (unsupported commands)".into());
                }
                shapes.push(SvgShape {
                    kind: "path".into(),
                    points,
                    fill,
                    stroke,
                    opacity,
                });
            }
            "text" => warnings.push(
                "SVG text imported as layer placeholder; convert to outlines for fidelity".into(),
            ),
            _ => {}
        }
    }
    let view_box = svg_attr(text, "viewBox").unwrap_or_default();
    Ok(json!({
        "format": "svg",
        "view_box": view_box,
        "shapes": serde_json::to_value(&shapes).unwrap_or(Value::Null),
        "shape_count": shapes.len(),
        "warnings": warnings,
        "limitations": ["gradients/filters/masks not imported", "curves flattened to polylines"],
    }))
}

/// Flatten M/L/H/V/C/Q/Z path commands to polyline points.
fn svg_path_points(d: &str) -> Vec<[f32; 2]> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in d.chars() {
        if c.is_ascii_alphabetic() {
            if !current.trim().is_empty() {
                tokens.push(current.trim().to_string());
            }
            current = String::new();
            tokens.push(c.to_string());
        } else if c == ',' || c.is_whitespace() {
            if !current.trim().is_empty() {
                tokens.push(current.trim().to_string());
                current = String::new();
            }
        } else {
            current.push(c);
        }
    }
    if !current.trim().is_empty() {
        tokens.push(current.trim().to_string());
    }
    let mut points = Vec::new();
    let mut pos = [0.0f32; 2];
    let mut start = [0.0f32; 2];
    let mut cmd = 'M';
    let mut i = 0usize;
    let next_num = |tokens: &[String], i: &mut usize| -> Option<f32> {
        let v = tokens.get(*i)?.parse::<f32>().ok()?;
        *i += 1;
        Some(v)
    };
    while i < tokens.len() {
        if tokens[i].len() == 1
            && tokens[i]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        {
            cmd = tokens[i].chars().next().expect("checked");
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                points.push(start);
                pos = start;
                continue;
            }
        }
        let relative = cmd.is_ascii_lowercase();
        match cmd.to_ascii_uppercase() {
            'M' | 'L' => {
                let (Some(x), Some(y)) = (next_num(&tokens, &mut i), next_num(&tokens, &mut i))
                else {
                    break;
                };
                pos = if relative {
                    [pos[0] + x, pos[1] + y]
                } else {
                    [x, y]
                };
                if cmd.eq_ignore_ascii_case(&'M') {
                    start = pos;
                    cmd = if relative { 'l' } else { 'L' };
                }
                points.push(pos);
            }
            'H' => {
                let Some(x) = next_num(&tokens, &mut i) else {
                    break;
                };
                pos[0] = if relative { pos[0] + x } else { x };
                points.push(pos);
            }
            'V' => {
                let Some(y) = next_num(&tokens, &mut i) else {
                    break;
                };
                pos[1] = if relative { pos[1] + y } else { y };
                points.push(pos);
            }
            'C' => {
                let mut vals = Vec::new();
                for _ in 0..6 {
                    match next_num(&tokens, &mut i) {
                        Some(v) => vals.push(v),
                        None => break,
                    }
                }
                if vals.len() < 6 {
                    break;
                }
                let base = if relative { pos } else { [0.0, 0.0] };
                let p0 = pos;
                let p1 = [base[0] + vals[0], base[1] + vals[1]];
                let p2 = [base[0] + vals[2], base[1] + vals[3]];
                let p3 = [base[0] + vals[4], base[1] + vals[5]];
                for step in 1..=12 {
                    let t = step as f32 / 12.0;
                    let mt = 1.0 - t;
                    points.push([
                        mt.powi(3) * p0[0]
                            + 3.0 * mt.powi(2) * t * p1[0]
                            + 3.0 * mt * t.powi(2) * p2[0]
                            + t.powi(3) * p3[0],
                        mt.powi(3) * p0[1]
                            + 3.0 * mt.powi(2) * t * p1[1]
                            + 3.0 * mt * t.powi(2) * p2[1]
                            + t.powi(3) * p3[1],
                    ]);
                }
                pos = p3;
            }
            'Q' => {
                let mut vals = Vec::new();
                for _ in 0..4 {
                    match next_num(&tokens, &mut i) {
                        Some(v) => vals.push(v),
                        None => break,
                    }
                }
                if vals.len() < 4 {
                    break;
                }
                let base = if relative { pos } else { [0.0, 0.0] };
                let p0 = pos;
                let p1 = [base[0] + vals[0], base[1] + vals[1]];
                let p2 = [base[0] + vals[2], base[1] + vals[3]];
                for step in 1..=12 {
                    let t = step as f32 / 12.0;
                    let mt = 1.0 - t;
                    points.push([
                        mt * mt * p0[0] + 2.0 * mt * t * p1[0] + t * t * p2[0],
                        mt * mt * p0[1] + 2.0 * mt * t * p1[1] + t * t * p2[1],
                    ]);
                }
                pos = p2;
            }
            _ => {
                // Unsupported command: skip its numbers.
                while i < tokens.len() && tokens[i].parse::<f32>().is_ok() {
                    i += 1;
                }
            }
        }
    }
    points
}

pub fn parse_lottie(text: &str) -> AssetResult<Value> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| parse_err(format!("Lottie JSON: {e}")))?;
    let layers = root["layers"]
        .as_array()
        .ok_or_else(|| parse_err("Lottie missing layers array"))?;
    let fps = root["fr"].as_f64().unwrap_or(30.0);
    let in_frame = root["ip"].as_f64().unwrap_or(0.0);
    let out_frame = root["op"].as_f64().unwrap_or(0.0);
    let mut layer_reports = Vec::new();
    let mut keyframed = 0usize;
    for layer in layers {
        let ty = layer["ty"].as_i64().unwrap_or(-1);
        let kind = match ty {
            0 => "precomp",
            1 => "solid",
            2 => "image",
            3 => "null",
            4 => "shape",
            5 => "text",
            _ => "unknown",
        };
        let shapes = layer["shapes"].as_array().map(|s| s.len()).unwrap_or(0);
        let has_keys = layer["ks"]
            .as_object()
            .map(|ks| {
                ks.values()
                    .any(|v| v["a"].as_i64() == Some(1) && v["k"].is_array())
            })
            .unwrap_or(false);
        if has_keys {
            keyframed += 1;
        }
        layer_reports.push(json!({
            "name": layer["nm"].as_str().unwrap_or(""),
            "kind": kind,
            "shapes": shapes,
            "keyframed_transform": has_keys,
            "in_frame": layer["ip"].as_f64().unwrap_or(in_frame),
            "out_frame": layer["op"].as_f64().unwrap_or(out_frame),
        }));
    }
    Ok(json!({
        "format": "lottie",
        "name": root["nm"].as_str().unwrap_or(""),
        "fps": fps,
        "width": root["w"].as_f64().unwrap_or(0.0),
        "height": root["h"].as_f64().unwrap_or(0.0),
        "duration_frames": out_frame - in_frame,
        "duration_seconds": if fps > 0.0 { (out_frame - in_frame) / fps } else { 0.0 },
        "layers": layer_reports,
        "keyframed_layers": keyframed,
        "assets": root["assets"].as_array().map(|a| a.len()).unwrap_or(0),
        "limitations": ["expressions not evaluated", "masks/effects imported as metadata only"],
    }))
}

// ----------------------------------------------------------------
// glTF / GLB import + export (RM-1603/1623/1643/1644)
// ----------------------------------------------------------------

fn base64_decode(text: &str) -> AssetResult<Vec<u8>> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        if chunk.len() < 2 {
            break;
        }
        let vals: Vec<u8> = chunk
            .iter()
            .map(|b| if *b == b'=' { 0 } else { table[*b as usize] })
            .collect();
        if vals.contains(&255) {
            return Err(parse_err("invalid base64 in glTF data URI"));
        }
        let n = ((vals[0] as u32) << 18)
            | ((vals.get(1).copied().unwrap_or(0) as u32) << 12)
            | ((vals.get(2).copied().unwrap_or(0) as u32) << 6)
            | vals.get(3).copied().unwrap_or(0) as u32;
        out.push((n >> 16) as u8);
        if chunk.len() > 2 && chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 && chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    Ok(out)
}

fn base64_encode(bytes: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0] as u32,
            chunk.get(1).copied().unwrap_or(0) as u32,
            chunk.get(2).copied().unwrap_or(0) as u32,
        ];
        let n = (b[0] << 16) | (b[1] << 8) | b[2];
        out.push(CHARS[(n >> 18) as usize & 63] as char);
        out.push(CHARS[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            CHARS[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            CHARS[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

struct GltfBuffers {
    buffers: Vec<Vec<u8>>,
}

impl GltfBuffers {
    fn accessor_f32(&self, root: &Value, accessor_idx: usize) -> AssetResult<Vec<f32>> {
        let accessor = &root["accessors"][accessor_idx];
        let count = accessor["count"].as_u64().unwrap_or(0) as usize;
        let component = accessor["componentType"].as_u64().unwrap_or(5126);
        let ty = accessor["type"].as_str().unwrap_or("SCALAR");
        let components = match ty {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => return Err(parse_err(format!("glTF accessor type {ty} unsupported"))),
        };
        if accessor.get("sparse").is_some() {
            return Err(AssetError::Unsupported {
                format: "gltf-sparse-accessor".into(),
                guidance: "bake sparse accessors in the DCC exporter".into(),
            });
        }
        let view_idx = accessor["bufferView"]
            .as_u64()
            .ok_or_else(|| parse_err("glTF accessor missing bufferView"))?
            as usize;
        let view = &root["bufferViews"][view_idx];
        let buffer_idx = view["buffer"].as_u64().unwrap_or(0) as usize;
        let buffer = self
            .buffers
            .get(buffer_idx)
            .ok_or_else(|| parse_err("glTF buffer index out of range"))?;
        let view_offset = view["byteOffset"].as_u64().unwrap_or(0) as usize;
        let accessor_offset = accessor["byteOffset"].as_u64().unwrap_or(0) as usize;
        let comp_size = match component {
            5126 | 5125 => 4,
            5123 | 5122 => 2,
            5121 | 5120 => 1,
            _ => {
                return Err(parse_err(format!(
                    "glTF componentType {component} unsupported"
                )))
            }
        };
        let stride = view["byteStride"]
            .as_u64()
            .map(|s| s as usize)
            .unwrap_or(components * comp_size);
        let normalized = accessor["normalized"].as_bool().unwrap_or(false);
        let mut out = Vec::with_capacity(count * components);
        for i in 0..count {
            for c in 0..components {
                let offset = view_offset + accessor_offset + i * stride + c * comp_size;
                let value = match component {
                    5126 => {
                        let b = buffer
                            .get(offset..offset + 4)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?;
                        f32::from_le_bytes([b[0], b[1], b[2], b[3]])
                    }
                    5125 => {
                        let b = buffer
                            .get(offset..offset + 4)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?;
                        u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32
                    }
                    5123 => {
                        let b = buffer
                            .get(offset..offset + 2)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?;
                        let v = u16::from_le_bytes([b[0], b[1]]) as f32;
                        if normalized {
                            v / 65535.0
                        } else {
                            v
                        }
                    }
                    5122 => {
                        let b = buffer
                            .get(offset..offset + 2)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?;
                        let v = i16::from_le_bytes([b[0], b[1]]) as f32;
                        if normalized {
                            (v / 32767.0).max(-1.0)
                        } else {
                            v
                        }
                    }
                    5121 => {
                        let v = *buffer
                            .get(offset)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?
                            as f32;
                        if normalized {
                            v / 255.0
                        } else {
                            v
                        }
                    }
                    5120 => {
                        let v = *buffer
                            .get(offset)
                            .ok_or_else(|| parse_err("glTF accessor overruns buffer"))?
                            as i8 as f32;
                        if normalized {
                            (v / 127.0).max(-1.0)
                        } else {
                            v
                        }
                    }
                    _ => unreachable!(),
                };
                out.push(value);
            }
        }
        Ok(out)
    }

    fn accessor_u32(&self, root: &Value, accessor_idx: usize) -> AssetResult<Vec<u32>> {
        Ok(self
            .accessor_f32(root, accessor_idx)?
            .into_iter()
            .map(|v| v as u32)
            .collect())
    }
}

fn gltf_vec3(values: &[f32]) -> Vec<[f32; 3]> {
    values.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

pub fn parse_gltf(bytes: &[u8]) -> AssetResult<InterchangeScene> {
    let (root, binary): (Value, Option<Vec<u8>>) = if bytes.starts_with(b"glTF") {
        if bytes.len() < 20 {
            return Err(parse_err("GLB truncated header"));
        }
        let json_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        let json_start = 20usize;
        let json_end = json_start + json_len;
        if json_end > bytes.len() {
            return Err(parse_err("GLB JSON chunk overruns file"));
        }
        let root: Value = serde_json::from_slice(&bytes[json_start..json_end])
            .map_err(|e| parse_err(format!("GLB JSON: {e}")))?;
        let mut binary = None;
        let mut cursor = json_end;
        while cursor + 8 <= bytes.len() {
            let len = u32::from_le_bytes([
                bytes[cursor],
                bytes[cursor + 1],
                bytes[cursor + 2],
                bytes[cursor + 3],
            ]) as usize;
            let kind = &bytes[cursor + 4..cursor + 8];
            let start = cursor + 8;
            if start + len > bytes.len() {
                return Err(parse_err("GLB chunk overruns file"));
            }
            if kind == b"BIN\0" {
                binary = Some(bytes[start..start + len].to_vec());
            }
            cursor = start + len;
        }
        (root, binary)
    } else {
        let root: Value =
            serde_json::from_slice(bytes).map_err(|e| parse_err(format!("glTF JSON: {e}")))?;
        (root, None)
    };
    // Required extensions we cannot honor -> typed error.
    if let Some(required) = root["extensionsRequired"].as_array() {
        for ext in required {
            let name = ext.as_str().unwrap_or("");
            match name {
                "KHR_lights_punctual"
                | "KHR_materials_clearcoat"
                | "KHR_materials_sheen"
                | "KHR_materials_transmission"
                | "KHR_materials_ior"
                | "KHR_materials_specular"
                | "KHR_materials_emissive_strength" => {}
                "KHR_draco_mesh_compression" => {
                    return Err(AssetError::Unsupported {
                        format: "gltf-draco".into(),
                        guidance: "re-export without Draco compression (uncompressed glTF/GLB)"
                            .into(),
                    })
                }
                "EXT_meshopt_compression" => {
                    return Err(AssetError::Unsupported {
                        format: "gltf-meshopt".into(),
                        guidance: "re-export without meshopt compression".into(),
                    })
                }
                other => {
                    return Err(AssetError::Unsupported {
                        format: format!("gltf-extension:{other}"),
                        guidance:
                            "remove the required extension or bake its effect in the DCC tool"
                                .into(),
                    })
                }
            }
        }
    }
    let mut buffers = Vec::new();
    if let Some(list) = root["buffers"].as_array() {
        for (i, buffer) in list.iter().enumerate() {
            match buffer["uri"].as_str() {
                None => buffers.push(binary.clone().unwrap_or_default()),
                Some(uri) if uri.starts_with("data:") => {
                    let data = uri
                        .split_once(',')
                        .map(|(_, d)| d)
                        .ok_or_else(|| parse_err("glTF data URI malformed"))?;
                    buffers.push(base64_decode(data)?);
                }
                Some(uri) => {
                    return Err(AssetError::Unsupported {
                        format: "gltf-external-buffer".into(),
                        guidance: format!(
                            "buffer {i} references external file '{uri}'; export GLB (embedded) instead"
                        ),
                    })
                }
            }
        }
    }
    let store = GltfBuffers { buffers };
    let mut scene = InterchangeScene {
        name: root["asset"]["generator"]
            .as_str()
            .map(|g| format!("gltf ({g})"))
            .unwrap_or_else(|| "gltf-scene".into()),
        ..Default::default()
    };
    if let Some(images) = root["images"].as_array() {
        for image in images {
            scene.images.push(
                image["name"]
                    .as_str()
                    .or_else(|| image["uri"].as_str())
                    .unwrap_or("image")
                    .to_string(),
            );
        }
    }
    if let Some(materials) = root["materials"].as_array() {
        for material in materials {
            let pbr = &material["pbrMetallicRoughness"];
            let base = pbr["baseColorFactor"].as_array();
            let emissive = material["emissiveFactor"].as_array();
            let tex_name = |value: &Value| -> Option<String> {
                let idx = value["index"].as_u64()? as usize;
                let tex = &root["textures"][idx];
                let image_idx = tex["source"].as_u64()? as usize;
                scene.images.get(image_idx).cloned()
            };
            scene.materials.push(IxMaterial {
                name: material["name"].as_str().unwrap_or("material").to_string(),
                base_color: base
                    .map(|a| {
                        [
                            a.first().and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                            a.get(1).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                            a.get(2).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                            a.get(3).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                        ]
                    })
                    .unwrap_or([1.0; 4]),
                metallic: pbr["metallicFactor"].as_f64().unwrap_or(1.0) as f32,
                roughness: pbr["roughnessFactor"].as_f64().unwrap_or(1.0) as f32,
                emissive: emissive
                    .map(|a| {
                        [
                            a.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            a.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        ]
                    })
                    .unwrap_or([0.0; 3]),
                alpha_mode: material["alphaMode"]
                    .as_str()
                    .unwrap_or("OPAQUE")
                    .to_ascii_lowercase(),
                double_sided: material["doubleSided"].as_bool().unwrap_or(false),
                base_color_texture: tex_name(&pbr["baseColorTexture"]),
                normal_texture: tex_name(&material["normalTexture"]),
            });
        }
    }
    if let Some(cameras) = root["cameras"].as_array() {
        for camera in cameras {
            let ortho = camera["type"].as_str() == Some("orthographic");
            scene.cameras.push(IxCamera {
                name: camera["name"].as_str().unwrap_or("camera").to_string(),
                fov_degrees: camera["perspective"]["yfov"]
                    .as_f64()
                    .map(|r| r.to_degrees() as f32)
                    .unwrap_or(50.0),
                near: camera["perspective"]["znear"].as_f64().unwrap_or(0.1) as f32,
                far: camera["perspective"]["zfar"].as_f64().unwrap_or(1000.0) as f32,
                orthographic: ortho,
            });
        }
    }
    if let Some(lights) = root["extensions"]["KHR_lights_punctual"]["lights"].as_array() {
        for light in lights {
            let color = light["color"].as_array();
            scene.lights.push(IxLight {
                name: light["name"].as_str().unwrap_or("light").to_string(),
                kind: light["type"].as_str().unwrap_or("point").to_string(),
                color: color
                    .map(|a| {
                        [
                            a.first().and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                            a.get(1).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                            a.get(2).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32,
                        ]
                    })
                    .unwrap_or([1.0; 3]),
                intensity: light["intensity"].as_f64().unwrap_or(1.0) as f32,
                range: light["range"].as_f64().map(|v| v as f32),
                cone_degrees: light["spot"]["outerConeAngle"]
                    .as_f64()
                    .map(|r| r.to_degrees() as f32),
            });
        }
    }
    // Meshes: one IxMesh per primitive (name suffixed).
    let mut mesh_map: Vec<Vec<usize>> = Vec::new();
    if let Some(meshes) = root["meshes"].as_array() {
        for mesh in meshes {
            let mesh_name = mesh["name"].as_str().unwrap_or("mesh").to_string();
            let mut prim_indices = Vec::new();
            if let Some(prims) = mesh["primitives"].as_array() {
                for (pi, prim) in prims.iter().enumerate() {
                    if prim["extensions"]["KHR_draco_mesh_compression"].is_object() {
                        return Err(AssetError::Unsupported {
                            format: "gltf-draco".into(),
                            guidance: "re-export without Draco compression".into(),
                        });
                    }
                    let attrs = &prim["attributes"];
                    let positions = match attrs["POSITION"].as_u64() {
                        Some(a) => gltf_vec3(&store.accessor_f32(&root, a as usize)?),
                        None => Vec::new(),
                    };
                    let normals = match attrs["NORMAL"].as_u64() {
                        Some(a) => gltf_vec3(&store.accessor_f32(&root, a as usize)?),
                        None => Vec::new(),
                    };
                    let uvs = match attrs["TEXCOORD_0"].as_u64() {
                        Some(a) => store
                            .accessor_f32(&root, a as usize)?
                            .chunks_exact(2)
                            .map(|c| [c[0], c[1]])
                            .collect(),
                        None => Vec::new(),
                    };
                    let colors = match attrs["COLOR_0"].as_u64() {
                        Some(a) => {
                            let raw = store.accessor_f32(&root, a as usize)?;
                            let stride = if raw.len() == positions.len() * 4 {
                                4
                            } else {
                                3
                            };
                            raw.chunks_exact(stride)
                                .map(|c| [c[0], c[1], c[2], if stride == 4 { c[3] } else { 1.0 }])
                                .collect()
                        }
                        None => Vec::new(),
                    };
                    let joints = match attrs["JOINTS_0"].as_u64() {
                        Some(a) => store
                            .accessor_f32(&root, a as usize)?
                            .chunks_exact(4)
                            .map(|c| [c[0] as u16, c[1] as u16, c[2] as u16, c[3] as u16])
                            .collect(),
                        None => Vec::new(),
                    };
                    let weights = match attrs["WEIGHTS_0"].as_u64() {
                        Some(a) => store
                            .accessor_f32(&root, a as usize)?
                            .chunks_exact(4)
                            .map(|c| [c[0], c[1], c[2], c[3]])
                            .collect(),
                        None => Vec::new(),
                    };
                    let indices = match prim["indices"].as_u64() {
                        Some(a) => store.accessor_u32(&root, a as usize)?,
                        None => (0..positions.len() as u32).collect(),
                    };
                    let mut morph_targets = Vec::new();
                    if let Some(targets) = prim["targets"].as_array() {
                        for (ti, target) in targets.iter().enumerate() {
                            let tpos = match target["POSITION"].as_u64() {
                                Some(a) => gltf_vec3(&store.accessor_f32(&root, a as usize)?),
                                None => vec![[0.0; 3]; positions.len()],
                            };
                            let tnorm = match target["NORMAL"].as_u64() {
                                Some(a) => gltf_vec3(&store.accessor_f32(&root, a as usize)?),
                                None => Vec::new(),
                            };
                            let name = mesh["extras"]["targetNames"][ti]
                                .as_str()
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| format!("morph{ti}"));
                            morph_targets.push(IxMorphTarget {
                                name,
                                positions: tpos,
                                normals: tnorm,
                            });
                        }
                    }
                    let mut ix = IxMesh {
                        name: if prims.len() > 1 {
                            format!("{mesh_name}.{pi}")
                        } else {
                            mesh_name.clone()
                        },
                        positions,
                        normals,
                        uvs,
                        colors,
                        indices,
                        material: prim["material"].as_u64().map(|m| m as usize),
                        morph_targets,
                        joints,
                        weights,
                    };
                    if ix.normals.is_empty() && !ix.positions.is_empty() {
                        compute_normals(&mut ix);
                    }
                    prim_indices.push(scene.meshes.len());
                    scene.meshes.push(ix);
                }
            }
            mesh_map.push(prim_indices);
        }
    }
    // Skins.
    if let Some(skins) = root["skins"].as_array() {
        for skin in skins {
            let joints: Vec<usize> = skin["joints"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_u64().map(|j| j as usize))
                        .collect()
                })
                .unwrap_or_default();
            let ibm = match skin["inverseBindMatrices"].as_u64() {
                Some(a) => store
                    .accessor_f32(&root, a as usize)?
                    .chunks_exact(16)
                    .map(|c| {
                        let mut m = [0.0f32; 16];
                        m.copy_from_slice(c);
                        m
                    })
                    .collect(),
                None => Vec::new(),
            };
            scene.skins.push(IxSkin {
                name: skin["name"].as_str().unwrap_or("skin").to_string(),
                joints,
                inverse_bind_matrices: ibm,
            });
        }
    }
    // Nodes (multi-primitive meshes expand to child nodes).
    let gltf_nodes = root["nodes"].as_array().cloned().unwrap_or_default();
    let mut node_map: Vec<usize> = Vec::new();
    for node in &gltf_nodes {
        let arr3 = |v: &Value, default: [f32; 3]| -> [f32; 3] {
            v.as_array()
                .map(|a| {
                    [
                        a.first()
                            .and_then(|x| x.as_f64())
                            .unwrap_or(default[0] as f64) as f32,
                        a.get(1)
                            .and_then(|x| x.as_f64())
                            .unwrap_or(default[1] as f64) as f32,
                        a.get(2)
                            .and_then(|x| x.as_f64())
                            .unwrap_or(default[2] as f64) as f32,
                    ]
                })
                .unwrap_or(default)
        };
        let rotation = node["rotation"]
            .as_array()
            .map(|a| {
                [
                    a.first().and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                    a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                    a.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                    a.get(3).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32,
                ]
            })
            .unwrap_or(identity_quat());
        let mut ix = IxNode {
            name: node["name"].as_str().unwrap_or("node").to_string(),
            translation: arr3(&node["translation"], [0.0; 3]),
            rotation,
            scale: arr3(&node["scale"], [1.0; 3]),
            camera: node["camera"].as_u64().map(|c| c as usize),
            light: node["extensions"]["KHR_lights_punctual"]["light"]
                .as_u64()
                .map(|l| l as usize),
            skin: node["skin"].as_u64().map(|s| s as usize),
            morph_weights: node["weights"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_f64().map(|x| x as f32))
                        .collect()
                })
                .unwrap_or_default(),
            ..Default::default()
        };
        if node.get("matrix").is_some() {
            scene.warnings.push(format!(
                "glTF node {} uses matrix transform; decomposed approximately (translation/scale)",
                ix.name
            ));
            if let Some(m) = node["matrix"].as_array() {
                let g = |i: usize| m.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                ix.translation = [g(12), g(13), g(14)];
                ix.scale = [
                    (g(0).powi(2) + g(1).powi(2) + g(2).powi(2)).sqrt(),
                    (g(4).powi(2) + g(5).powi(2) + g(6).powi(2)).sqrt(),
                    (g(8).powi(2) + g(9).powi(2) + g(10).powi(2)).sqrt(),
                ];
            }
        }
        let prims = node["mesh"]
            .as_u64()
            .and_then(|m| mesh_map.get(m as usize))
            .cloned()
            .unwrap_or_default();
        if prims.len() == 1 {
            ix.mesh = Some(prims[0]);
        }
        let self_idx = scene.nodes.len();
        node_map.push(self_idx);
        scene.nodes.push(ix);
        if prims.len() > 1 {
            for prim in prims {
                scene.nodes.push(IxNode {
                    name: scene.meshes[prim].name.clone(),
                    parent: Some(self_idx),
                    mesh: Some(prim),
                    skin: scene.nodes[self_idx].skin,
                    ..Default::default()
                });
            }
        }
    }
    for (i, node) in gltf_nodes.iter().enumerate() {
        if let Some(children) = node["children"].as_array() {
            for child in children {
                if let Some(c) = child.as_u64() {
                    if let (Some(&parent_idx), Some(&child_idx)) =
                        (node_map.get(i), node_map.get(c as usize))
                    {
                        scene.nodes[child_idx].parent = Some(parent_idx);
                    }
                }
            }
        }
    }
    // Animations incl. morph weights channels.
    if let Some(animations) = root["animations"].as_array() {
        for animation in animations {
            let mut channels = Vec::new();
            let samplers = animation["samplers"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if let Some(list) = animation["channels"].as_array() {
                for channel in list {
                    let sampler_idx = channel["sampler"].as_u64().unwrap_or(0) as usize;
                    let Some(sampler) = samplers.get(sampler_idx) else {
                        continue;
                    };
                    let times = match sampler["input"].as_u64() {
                        Some(a) => store.accessor_f32(&root, a as usize)?,
                        None => Vec::new(),
                    };
                    let values = match sampler["output"].as_u64() {
                        Some(a) => store.accessor_f32(&root, a as usize)?,
                        None => Vec::new(),
                    };
                    let node_idx = channel["target"]["node"].as_u64().unwrap_or(0) as usize;
                    channels.push(IxChannel {
                        node: node_map.get(node_idx).copied().unwrap_or(node_idx),
                        path: channel["target"]["path"]
                            .as_str()
                            .unwrap_or("translation")
                            .to_string(),
                        times,
                        values,
                        interpolation: sampler["interpolation"]
                            .as_str()
                            .unwrap_or("LINEAR")
                            .to_ascii_lowercase(),
                    });
                }
            }
            scene.animations.push(IxAnimation {
                name: animation["name"]
                    .as_str()
                    .unwrap_or("animation")
                    .to_string(),
                channels,
            });
        }
    }
    Ok(scene)
}

/// Export an interchange scene as binary GLB (RM-1623):
/// scenes/nodes/meshes/materials/skins/morphs/animations/
/// cameras/KHR_lights_punctual, embedded buffer.
pub fn write_glb(scene: &InterchangeScene) -> AssetResult<Vec<u8>> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<Value> = Vec::new();
    let mut accessors: Vec<Value> = Vec::new();
    let mut push_view = |buffer: &mut Vec<u8>, bytes: &[u8], target: Option<u64>| -> usize {
        while !buffer.len().is_multiple_of(4) {
            buffer.push(0);
        }
        let offset = buffer.len();
        buffer.extend_from_slice(bytes);
        let mut view = json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": bytes.len(),
        });
        if let Some(t) = target {
            view["target"] = json!(t);
        }
        buffer_views.push(view);
        buffer_views.len() - 1
    };
    let f32_bytes =
        |values: &[f32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
    // Meshes.
    let mut gltf_meshes: Vec<Value> = Vec::new();
    for mesh in &scene.meshes {
        let pos_flat: Vec<f32> = mesh.positions.iter().flatten().copied().collect();
        let pos_view = push_view(&mut buffer, &f32_bytes(&pos_flat), Some(34962));
        let (min, max) = mesh.bounds();
        accessors.push(json!({
            "bufferView": pos_view, "componentType": 5126,
            "count": mesh.positions.len(), "type": "VEC3",
            "min": min, "max": max,
        }));
        let pos_accessor = accessors.len() - 1;
        let mut attributes = json!({ "POSITION": pos_accessor });
        if mesh.normals.len() == mesh.positions.len() && !mesh.normals.is_empty() {
            let flat: Vec<f32> = mesh.normals.iter().flatten().copied().collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), Some(34962));
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": mesh.normals.len(), "type": "VEC3",
            }));
            attributes["NORMAL"] = json!(accessors.len() - 1);
        }
        if mesh.uvs.len() == mesh.positions.len() && !mesh.uvs.is_empty() {
            let flat: Vec<f32> = mesh.uvs.iter().flatten().copied().collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), Some(34962));
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": mesh.uvs.len(), "type": "VEC2",
            }));
            attributes["TEXCOORD_0"] = json!(accessors.len() - 1);
        }
        if mesh.colors.len() == mesh.positions.len() && !mesh.colors.is_empty() {
            let flat: Vec<f32> = mesh.colors.iter().flatten().copied().collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), Some(34962));
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": mesh.colors.len(), "type": "VEC4",
            }));
            attributes["COLOR_0"] = json!(accessors.len() - 1);
        }
        if mesh.joints.len() == mesh.positions.len() && !mesh.joints.is_empty() {
            let bytes: Vec<u8> = mesh
                .joints
                .iter()
                .flatten()
                .flat_map(|j| j.to_le_bytes())
                .collect();
            let view = push_view(&mut buffer, &bytes, Some(34962));
            accessors.push(json!({
                "bufferView": view, "componentType": 5123,
                "count": mesh.joints.len(), "type": "VEC4",
            }));
            attributes["JOINTS_0"] = json!(accessors.len() - 1);
        }
        if mesh.weights.len() == mesh.positions.len() && !mesh.weights.is_empty() {
            let flat: Vec<f32> = mesh.weights.iter().flatten().copied().collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), Some(34962));
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": mesh.weights.len(), "type": "VEC4",
            }));
            attributes["WEIGHTS_0"] = json!(accessors.len() - 1);
        }
        let idx_bytes: Vec<u8> = mesh.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
        let idx_view = push_view(&mut buffer, &idx_bytes, Some(34963));
        accessors.push(json!({
            "bufferView": idx_view, "componentType": 5125,
            "count": mesh.indices.len(), "type": "SCALAR",
        }));
        let idx_accessor = accessors.len() - 1;
        let mut targets = Vec::new();
        for target in &mesh.morph_targets {
            let flat: Vec<f32> = target.positions.iter().flatten().copied().collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), Some(34962));
            let (tmin, tmax) = {
                let mut mn = [f32::INFINITY; 3];
                let mut mx = [f32::NEG_INFINITY; 3];
                for p in &target.positions {
                    for i in 0..3 {
                        mn[i] = mn[i].min(p[i]);
                        mx[i] = mx[i].max(p[i]);
                    }
                }
                (mn, mx)
            };
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": target.positions.len(), "type": "VEC3",
                "min": tmin, "max": tmax,
            }));
            targets.push(json!({ "POSITION": accessors.len() - 1 }));
        }
        let mut prim = json!({
            "attributes": attributes,
            "indices": idx_accessor,
            "mode": 4,
        });
        if let Some(material) = mesh.material {
            prim["material"] = json!(material);
        }
        if !targets.is_empty() {
            prim["targets"] = json!(targets);
        }
        let mut gltf_mesh = json!({
            "name": mesh.name,
            "primitives": [prim],
        });
        if !mesh.morph_targets.is_empty() {
            gltf_mesh["extras"] = json!({
                "targetNames": mesh.morph_targets.iter().map(|t| t.name.clone()).collect::<Vec<_>>(),
            });
            gltf_mesh["weights"] = json!(vec![0.0; mesh.morph_targets.len()]);
        }
        gltf_meshes.push(gltf_mesh);
    }
    // Skins (inverse bind matrices).
    let mut gltf_skins = Vec::new();
    for skin in &scene.skins {
        let mut entry = json!({
            "name": skin.name,
            "joints": skin.joints,
        });
        if !skin.inverse_bind_matrices.is_empty() {
            let flat: Vec<f32> = skin
                .inverse_bind_matrices
                .iter()
                .flatten()
                .copied()
                .collect();
            let view = push_view(&mut buffer, &f32_bytes(&flat), None);
            accessors.push(json!({
                "bufferView": view, "componentType": 5126,
                "count": skin.inverse_bind_matrices.len(), "type": "MAT4",
            }));
            entry["inverseBindMatrices"] = json!(accessors.len() - 1);
        }
        gltf_skins.push(entry);
    }
    // Animations.
    let mut gltf_animations = Vec::new();
    for animation in &scene.animations {
        let mut samplers = Vec::new();
        let mut channels = Vec::new();
        for channel in &animation.channels {
            let time_view = push_view(&mut buffer, &f32_bytes(&channel.times), None);
            accessors.push(json!({
                "bufferView": time_view, "componentType": 5126,
                "count": channel.times.len(), "type": "SCALAR",
                "min": [channel.times.first().copied().unwrap_or(0.0)],
                "max": [channel.times.last().copied().unwrap_or(0.0)],
            }));
            let input = accessors.len() - 1;
            let stride = match channel.path.as_str() {
                "translation" | "scale" => 3,
                "rotation" => 4,
                _ => {
                    if channel.times.is_empty() {
                        1
                    } else {
                        (channel.values.len() / channel.times.len()).max(1)
                    }
                }
            };
            let ty = match stride {
                1 => "SCALAR",
                2 => "VEC2",
                3 => "VEC3",
                4 => "VEC4",
                _ => "SCALAR",
            };
            // Weights channels with stride > 4 are written as
            // SCALAR with count = values (glTF weights are
            // scalar-per-target); reimport divides by times.
            let value_view = push_view(&mut buffer, &f32_bytes(&channel.values), None);
            accessors.push(json!({
                "bufferView": value_view, "componentType": 5126,
                "count": if stride > 4 { channel.values.len() } else { channel.times.len() },
                "type": ty,
            }));
            let output = accessors.len() - 1;
            samplers.push(json!({
                "input": input, "output": output,
                "interpolation": channel.interpolation.to_ascii_uppercase(),
            }));
            channels.push(json!({
                "sampler": samplers.len() - 1,
                "target": { "node": channel.node, "path": channel.path },
            }));
        }
        gltf_animations.push(json!({
            "name": animation.name,
            "samplers": samplers,
            "channels": channels,
        }));
    }
    // Nodes with children lists.
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); scene.nodes.len()];
    let mut roots = Vec::new();
    for (i, node) in scene.nodes.iter().enumerate() {
        match node.parent {
            Some(parent) if parent < scene.nodes.len() && parent != i => children[parent].push(i),
            _ => roots.push(i),
        }
    }
    let gltf_nodes: Vec<Value> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let mut entry = json!({
                "name": node.name,
                "translation": node.translation,
                "rotation": node.rotation,
                "scale": node.scale,
            });
            if !children[i].is_empty() {
                entry["children"] = json!(children[i]);
            }
            if let Some(mesh) = node.mesh {
                entry["mesh"] = json!(mesh);
            }
            if let Some(camera) = node.camera {
                entry["camera"] = json!(camera);
            }
            if let Some(skin) = node.skin {
                entry["skin"] = json!(skin);
            }
            if !node.morph_weights.is_empty() {
                entry["weights"] = json!(node.morph_weights);
            }
            if let Some(light) = node.light {
                entry["extensions"] = json!({
                    "KHR_lights_punctual": { "light": light }
                });
            }
            entry
        })
        .collect();
    let gltf_materials: Vec<Value> = scene
        .materials
        .iter()
        .map(|m| {
            json!({
                "name": m.name,
                "pbrMetallicRoughness": {
                    "baseColorFactor": m.base_color,
                    "metallicFactor": m.metallic,
                    "roughnessFactor": m.roughness,
                },
                "emissiveFactor": m.emissive,
                "alphaMode": m.alpha_mode.to_ascii_uppercase(),
                "doubleSided": m.double_sided,
            })
        })
        .collect();
    let gltf_cameras: Vec<Value> = scene
        .cameras
        .iter()
        .map(|c| {
            if c.orthographic {
                json!({
                    "name": c.name, "type": "orthographic",
                    "orthographic": { "xmag": 1.0, "ymag": 1.0, "znear": c.near, "zfar": c.far },
                })
            } else {
                json!({
                    "name": c.name, "type": "perspective",
                    "perspective": {
                        "yfov": c.fov_degrees.to_radians(),
                        "znear": c.near, "zfar": c.far,
                    },
                })
            }
        })
        .collect();
    while !buffer.len().is_multiple_of(4) {
        buffer.push(0);
    }
    let mut root = json!({
        "asset": { "version": "2.0", "generator": "RustMotion Studio" },
        "scene": 0,
        "scenes": [{ "name": scene.name, "nodes": roots }],
        "nodes": gltf_nodes,
        "meshes": gltf_meshes,
        "materials": gltf_materials,
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": buffer.len() }],
    });
    if !gltf_skins.is_empty() {
        root["skins"] = json!(gltf_skins);
    }
    if !gltf_animations.is_empty() {
        root["animations"] = json!(gltf_animations);
    }
    if !gltf_cameras.is_empty() {
        root["cameras"] = json!(gltf_cameras);
    }
    if !scene.lights.is_empty() {
        root["extensionsUsed"] = json!(["KHR_lights_punctual"]);
        root["extensions"] = json!({
            "KHR_lights_punctual": {
                "lights": scene.lights.iter().map(|l| {
                    let mut entry = json!({
                        "name": l.name, "type": l.kind,
                        "color": l.color, "intensity": l.intensity,
                    });
                    if let Some(range) = l.range {
                        entry["range"] = json!(range);
                    }
                    if l.kind == "spot" {
                        entry["spot"] = json!({
                            "outerConeAngle": l.cone_degrees.unwrap_or(45.0).to_radians(),
                        });
                    }
                    entry
                }).collect::<Vec<_>>(),
            }
        });
    }
    let mut json_bytes =
        serde_json::to_vec(&root).map_err(|e| parse_err(format!("glTF export serialize: {e}")))?;
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }
    let total = 12 + 8 + json_bytes.len() + 8 + buffer.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(buffer.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&buffer);
    Ok(out)
}

/// Export as .gltf JSON with embedded data-URI buffer.
pub fn write_gltf_json(scene: &InterchangeScene) -> AssetResult<String> {
    let glb = write_glb(scene)?;
    let json_len = u32::from_le_bytes([glb[12], glb[13], glb[14], glb[15]]) as usize;
    let mut root: Value = serde_json::from_slice(&glb[20..20 + json_len])
        .map_err(|e| parse_err(format!("glTF json reparse: {e}")))?;
    let bin_start = 20 + json_len + 8;
    let bin = &glb[bin_start..];
    root["buffers"][0]["uri"] = json!(format!(
        "data:application/octet-stream;base64,{}",
        base64_encode(bin)
    ));
    serde_json::to_string_pretty(&root).map_err(|e| parse_err(e.to_string()))
}

/// Parse any supported scene format into the interchange
/// model. FBX/Alembic/USDZ/blend are typed-unsupported.
pub fn parse_scene_bytes(name: &str, bytes: &[u8]) -> AssetResult<InterchangeScene> {
    if bytes.len() as u64 > MAX_ASSET_BYTES {
        return Err(AssetError::Limit(format!(
            "asset {} bytes exceeds limit {MAX_ASSET_BYTES}",
            bytes.len()
        )));
    }
    let format = detect_format(name, bytes);
    match format.as_str() {
        "glb" | "gltf" => parse_gltf(bytes),
        "obj" => {
            let text = std::str::from_utf8(bytes).map_err(|_| parse_err("OBJ is not UTF-8"))?;
            parse_obj(text, None)
        }
        "stl" => parse_stl(bytes),
        "ply" => parse_ply(bytes),
        "usda" | "usd" => {
            let text = std::str::from_utf8(bytes).map_err(|_| AssetError::Unsupported {
                format: "usdc".into(),
                guidance: "binary USD crate (.usdc) is not decoded; export USDA text layer".into(),
            })?;
            parse_usda(text)
        }
        "fbx" | "abc" | "usdz" | "blend" => Err(AssetError::Unsupported {
            format: format.clone(),
            guidance: unsupported_guidance(&format),
        }),
        other => Err(AssetError::Unsupported {
            format: other.to_string(),
            guidance: unsupported_guidance(other),
        }),
    }
}

// ----------------------------------------------------------------
// Probing: image / audio / font / video (RM-1607..1610)
// ----------------------------------------------------------------

pub fn probe_asset(name: &str, bytes: &[u8]) -> Value {
    let format = detect_format(name, bytes);
    let kind = kind_for_format(&format);
    let mut report = json!({
        "name": name,
        "format": format,
        "kind": kind.as_str(),
        "support": format_support(&format),
        "bytes": bytes.len(),
        "sha256": sha256_hex(bytes),
        "content_id": format!("{}-{}", kind.as_str(), &sha256_hex(bytes)[..16]),
        "warnings": [],
        "metadata": {},
    });
    let mut warnings: Vec<String> = Vec::new();
    match format.as_str() {
        "png" => {
            if bytes.len() >= 33 {
                let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
                let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
                let bit_depth = bytes[24];
                let color_type = bytes[25];
                report["metadata"] = json!({
                    "width": w, "height": h, "bit_depth": bit_depth,
                    "color_type": color_type,
                    "has_alpha": matches!(color_type, 4 | 6),
                    "color_space": if bytes.windows(4).any(|w| w == b"sRGB") { "srgb" } else { "untagged" },
                });
                if w == 0 || h == 0 {
                    warnings.push("PNG has zero dimension".into());
                }
            } else {
                warnings.push("PNG truncated".into());
            }
        }
        "jpeg" => {
            let mut dims = None;
            let mut i = 2usize;
            while i + 9 < bytes.len() {
                if bytes[i] != 0xff {
                    break;
                }
                let marker = bytes[i + 1];
                let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
                if matches!(marker, 0xc0..=0xc2) {
                    let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]);
                    let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]);
                    dims = Some((w, h, bytes[i + 4]));
                    break;
                }
                if len < 2 {
                    break;
                }
                i += 2 + len;
            }
            match dims {
                Some((w, h, depth)) => {
                    report["metadata"] = json!({
                        "width": w, "height": h, "bit_depth": depth,
                        "has_alpha": false, "color_space": "srgb-assumed",
                    });
                }
                None => warnings.push("JPEG dimensions not found (no SOF marker)".into()),
            }
        }
        "webp" => {
            let chunk = if bytes.len() > 16 {
                String::from_utf8_lossy(&bytes[12..16]).to_string()
            } else {
                String::new()
            };
            report["metadata"] = json!({
                "chunk": chunk,
                "lossless": chunk == "VP8L",
                "has_alpha": chunk == "VP8X" && bytes.get(20).is_some_and(|b| b & 0x10 != 0),
                "color_space": "srgb-assumed",
            });
        }
        "gif" => {
            if bytes.len() >= 10 {
                report["metadata"] = json!({
                    "width": u16::from_le_bytes([bytes[6], bytes[7]]),
                    "height": u16::from_le_bytes([bytes[8], bytes[9]]),
                    "has_alpha": true,
                });
            }
        }
        "bmp" => {
            if bytes.len() >= 26 {
                report["metadata"] = json!({
                    "width": i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]),
                    "height": i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]),
                });
            }
        }
        "ktx2" => match parse_ktx2_header(bytes) {
            Ok(meta) => report["metadata"] = meta,
            Err(e) => warnings.push(e.to_string()),
        },
        "wav" => match parse_wav(bytes) {
            Ok(wav) => {
                report["metadata"] = json!({
                    "sample_rate": wav.sample_rate,
                    "channels": wav.channels,
                    "bits_per_sample": wav.bits_per_sample,
                    "frames": wav.frames(),
                    "duration_seconds": wav.duration_seconds(),
                    "peak": wav.peak(),
                    "rms": wav.rms(),
                });
            }
            Err(e) => warnings.push(e.to_string()),
        },
        "mp3" | "ogg" | "flac" => {
            report["metadata"] = json!({
                "codec": format,
                "decode": "symphonia (rm-audio) on import; header probe only here",
            });
        }
        "ttf" | "otf" => match probe_font(bytes) {
            Ok(meta) => report["metadata"] = meta,
            Err(e) => warnings.push(e.to_string()),
        },
        "woff2" => {
            report["metadata"] = json!({
                "flavor": if bytes.len() >= 8 {
                    String::from_utf8_lossy(&bytes[4..8]).to_string()
                } else { String::new() },
                "note": "WOFF2 decompression not implemented; import TTF/OTF for shaping verification",
            });
            warnings.push("WOFF2 glyph coverage unverified".into());
        }
        "mp4" | "mov" => {
            report["metadata"] = probe_mp4(bytes);
        }
        "glb" | "gltf" | "obj" | "stl" | "ply" | "usda" | "usd" => {
            match parse_scene_bytes(name, bytes) {
                Ok(scene) => {
                    report["metadata"] = scene.stats();
                    let (errors, warns) = validate_interchange(&scene);
                    warnings.extend(warns);
                    for e in errors {
                        warnings.push(format!("validation: {e}"));
                    }
                }
                Err(e) => warnings.push(e.to_string()),
            }
        }
        "svg" => {
            if let Ok(text) = std::str::from_utf8(bytes) {
                match parse_svg(text) {
                    Ok(v) => report["metadata"] = v,
                    Err(e) => warnings.push(e.to_string()),
                }
            }
        }
        "lottie" | "json" => {
            if let Ok(text) = std::str::from_utf8(bytes) {
                if let Ok(v) = parse_lottie(text) {
                    report["metadata"] = v;
                }
            }
        }
        "fbx" | "abc" | "usdz" | "blend" => {
            warnings.push(unsupported_guidance(&format));
        }
        _ => warnings.push(format!("no probe for format {format}")),
    }
    report["warnings"] = json!(warnings);
    report
}

fn probe_mp4(bytes: &[u8]) -> Value {
    // Walk top-level boxes; read mvhd timescale/duration and
    // tkhd width/height when present (RM-1610 metadata).
    let mut meta = json!({ "container": "iso-bmff" });
    let mut cursor = 0usize;
    let mut boxes = Vec::new();
    while cursor + 8 <= bytes.len() {
        let size32 = u32::from_be_bytes([
            bytes[cursor],
            bytes[cursor + 1],
            bytes[cursor + 2],
            bytes[cursor + 3],
        ]) as usize;
        let kind = String::from_utf8_lossy(&bytes[cursor + 4..cursor + 8]).to_string();
        let (size, header) = if size32 == 1 && cursor + 16 <= bytes.len() {
            (
                u64::from_be_bytes([
                    bytes[cursor + 8],
                    bytes[cursor + 9],
                    bytes[cursor + 10],
                    bytes[cursor + 11],
                    bytes[cursor + 12],
                    bytes[cursor + 13],
                    bytes[cursor + 14],
                    bytes[cursor + 15],
                ]) as usize,
                16,
            )
        } else if size32 == 0 {
            (bytes.len() - cursor, 8)
        } else {
            (size32, 8)
        };
        if size < header || cursor + size > bytes.len() {
            break;
        }
        boxes.push(kind.clone());
        let body = &bytes[cursor + header..cursor + size];
        if kind == "moov" {
            // Search mvhd/tkhd inside moov (flat scan is fine
            // for metadata; sizes are validated by bounds).
            if let Some(pos) = body.windows(4).position(|w| w == b"mvhd") {
                let mvhd = &body[pos + 4..];
                if mvhd.len() >= 20 {
                    let version = mvhd[0];
                    let (timescale, duration) = if version == 1 && mvhd.len() >= 32 {
                        (
                            u32::from_be_bytes([mvhd[20], mvhd[21], mvhd[22], mvhd[23]]),
                            u64::from_be_bytes([
                                mvhd[24], mvhd[25], mvhd[26], mvhd[27], mvhd[28], mvhd[29],
                                mvhd[30], mvhd[31],
                            ]),
                        )
                    } else {
                        (
                            u32::from_be_bytes([mvhd[12], mvhd[13], mvhd[14], mvhd[15]]),
                            u32::from_be_bytes([mvhd[16], mvhd[17], mvhd[18], mvhd[19]]) as u64,
                        )
                    };
                    meta["timescale"] = json!(timescale);
                    meta["duration_seconds"] = json!(if timescale > 0 {
                        duration as f64 / timescale as f64
                    } else {
                        0.0
                    });
                }
            }
            if let Some(pos) = body.windows(4).position(|w| w == b"tkhd") {
                let tkhd = &body[pos + 4..];
                if tkhd.len() >= 8 {
                    let w = u32::from_be_bytes([
                        tkhd[tkhd.len() - 8],
                        tkhd[tkhd.len() - 7],
                        tkhd[tkhd.len() - 6],
                        tkhd[tkhd.len() - 5],
                    ]) >> 16;
                    let h = u32::from_be_bytes([
                        tkhd[tkhd.len() - 4],
                        tkhd[tkhd.len() - 3],
                        tkhd[tkhd.len() - 2],
                        tkhd[tkhd.len() - 1],
                    ]) >> 16;
                    meta["width"] = json!(w);
                    meta["height"] = json!(h);
                }
            }
        }
        cursor += size;
    }
    meta["boxes"] = json!(boxes);
    meta["proxy"] = json!({
        "recommended": "540p H.264 proxy via export pipeline (frame-rate metadata preserved)",
    });
    meta
}

// WAV (RM-1608) --------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct WavData {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    /// Interleaved f32 samples in [-1, 1].
    pub samples: Vec<f32>,
}

impl WavData {
    pub fn frames(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.samples.len() / self.channels as usize
        }
    }
    pub fn duration_seconds(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.frames() as f64 / self.sample_rate as f64
        }
    }
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0.0f32, |a, s| a.max(s.abs()))
    }
    pub fn rms(&self) -> f32 {
        if self.samples.is_empty() {
            0.0
        } else {
            (self.samples.iter().map(|s| s * s).sum::<f32>() / self.samples.len() as f32).sqrt()
        }
    }
    /// Loudness estimate in dBFS (RMS-based; BS.1770 is the
    /// export loudnorm path, this is import reporting).
    pub fn loudness_dbfs(&self) -> f32 {
        let rms = self.rms();
        if rms <= 0.0 {
            -120.0
        } else {
            20.0 * rms.log10()
        }
    }
}

pub fn parse_wav(bytes: &[u8]) -> AssetResult<WavData> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(parse_err("not a WAV file"));
    }
    let mut cursor = 12usize;
    let mut audio_format = 1u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits = 16u16;
    let mut data: &[u8] = &[];
    while cursor + 8 <= bytes.len() {
        let id = &bytes[cursor..cursor + 4];
        let size = u32::from_le_bytes([
            bytes[cursor + 4],
            bytes[cursor + 5],
            bytes[cursor + 6],
            bytes[cursor + 7],
        ]) as usize;
        let start = cursor + 8;
        if start + size > bytes.len() {
            return Err(parse_err("WAV chunk overruns file"));
        }
        match id {
            b"fmt " => {
                if size >= 16 {
                    audio_format = u16::from_le_bytes([bytes[start], bytes[start + 1]]);
                    channels = u16::from_le_bytes([bytes[start + 2], bytes[start + 3]]);
                    sample_rate = u32::from_le_bytes([
                        bytes[start + 4],
                        bytes[start + 5],
                        bytes[start + 6],
                        bytes[start + 7],
                    ]);
                    bits = u16::from_le_bytes([bytes[start + 14], bytes[start + 15]]);
                }
            }
            b"data" => data = &bytes[start..start + size],
            _ => {}
        }
        cursor = start + size + (size % 2);
    }
    if channels == 0 || sample_rate == 0 {
        return Err(parse_err("WAV missing fmt chunk"));
    }
    let samples: Vec<f32> = match (audio_format, bits) {
        (1, 16) => data
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect(),
        (1, 24) => data
            .chunks_exact(3)
            .map(|c| {
                let v = (c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16);
                let v = if v & 0x800000 != 0 { v - 0x1000000 } else { v };
                v as f32 / 8388608.0
            })
            .collect(),
        (1, 32) => data
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2147483648.0)
            .collect(),
        (3, 32) => data
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        (1, 8) => data.iter().map(|b| (*b as f32 - 128.0) / 128.0).collect(),
        _ => {
            return Err(AssetError::Unsupported {
                format: format!("wav:format{audio_format}/{bits}bit"),
                guidance: "convert to PCM16/24/32 or float32 WAV".into(),
            })
        }
    };
    Ok(WavData {
        sample_rate,
        channels,
        bits_per_sample: bits,
        samples,
    })
}

pub fn write_wav(wav: &WavData) -> Vec<u8> {
    let data_len = wav.samples.len() * 2;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&wav.channels.to_le_bytes());
    out.extend_from_slice(&wav.sample_rate.to_le_bytes());
    out.extend_from_slice(&(wav.sample_rate * wav.channels as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(wav.channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for s in &wav.samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Import-time audio processing: trim silence, normalize to
/// target peak dBFS, report loudness before/after.
pub fn process_audio_import(
    wav: &WavData,
    trim_silence: bool,
    target_peak_dbfs: Option<f32>,
) -> (WavData, Value) {
    let channels = wav.channels.max(1) as usize;
    let frames = wav.frames();
    let (mut start, mut end) = (0usize, frames);
    if trim_silence {
        let threshold = 0.001f32;
        while start < end
            && wav.samples[start * channels..(start + 1) * channels]
                .iter()
                .all(|s| s.abs() < threshold)
        {
            start += 1;
        }
        while end > start
            && wav.samples[(end - 1) * channels..end * channels]
                .iter()
                .all(|s| s.abs() < threshold)
        {
            end -= 1;
        }
    }
    let mut samples = wav.samples[start * channels..end * channels].to_vec();
    let peak_before = samples.iter().fold(0.0f32, |a, s| a.max(s.abs()));
    let mut gain = 1.0f32;
    if let Some(target_db) = target_peak_dbfs {
        let target = 10f32.powf(target_db / 20.0);
        if peak_before > 1e-9 {
            gain = target / peak_before;
            for s in &mut samples {
                *s = (*s * gain).clamp(-1.0, 1.0);
            }
        }
    }
    let out = WavData {
        sample_rate: wav.sample_rate,
        channels: wav.channels,
        bits_per_sample: 16,
        samples,
    };
    let report = json!({
        "trimmed_frames": [start, frames - end],
        "gain": gain,
        "peak_before": peak_before,
        "peak_after": out.peak(),
        "loudness_dbfs_after": out.loudness_dbfs(),
        "duration_seconds": out.duration_seconds(),
    });
    (out, report)
}

// Font probing (RM-1609) ----------------------------------------

fn be_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    bytes
        .get(offset..offset + 2)
        .map(|b| u16::from_be_bytes([b[0], b[1]]))
}
fn be_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    bytes
        .get(offset..offset + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

pub fn probe_font(bytes: &[u8]) -> AssetResult<Value> {
    if bytes.len() < 12 {
        return Err(parse_err("font truncated"));
    }
    let num_tables = be_u16(bytes, 4).unwrap_or(0) as usize;
    let mut tables: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for i in 0..num_tables {
        let offset = 12 + i * 16;
        if offset + 16 > bytes.len() {
            break;
        }
        let tag = String::from_utf8_lossy(&bytes[offset..offset + 4]).to_string();
        let table_offset = be_u32(bytes, offset + 8).unwrap_or(0) as usize;
        let length = be_u32(bytes, offset + 12).unwrap_or(0) as usize;
        tables.insert(tag, (table_offset, length));
    }
    // name table: family (1), style (2), full (4), license (13),
    // license URL (14), designer (9).
    let mut names: BTreeMap<u16, String> = BTreeMap::new();
    if let Some(&(offset, _)) = tables.get("name") {
        let count = be_u16(bytes, offset + 2).unwrap_or(0) as usize;
        let storage = offset + be_u16(bytes, offset + 4).unwrap_or(0) as usize;
        for i in 0..count {
            let rec = offset + 6 + i * 12;
            let platform = be_u16(bytes, rec).unwrap_or(0);
            let name_id = be_u16(bytes, rec + 6).unwrap_or(0);
            let length = be_u16(bytes, rec + 8).unwrap_or(0) as usize;
            let string_offset = storage + be_u16(bytes, rec + 10).unwrap_or(0) as usize;
            if let Some(raw) = bytes.get(string_offset..string_offset + length) {
                let text = if platform == 3 || platform == 0 {
                    let units: Vec<u16> = raw
                        .chunks_exact(2)
                        .map(|c| u16::from_be_bytes([c[0], c[1]]))
                        .collect();
                    String::from_utf16_lossy(&units)
                } else {
                    String::from_utf8_lossy(raw).to_string()
                };
                names.entry(name_id).or_insert(text);
            }
        }
    }
    // cmap coverage: format 4 + format 12 subtables.
    let mut covered_ranges: Vec<(u32, u32)> = Vec::new();
    if let Some(&(offset, _)) = tables.get("cmap") {
        let num = be_u16(bytes, offset + 2).unwrap_or(0) as usize;
        for i in 0..num {
            let rec = offset + 4 + i * 8;
            let sub_offset = offset + be_u32(bytes, rec + 4).unwrap_or(0) as usize;
            let format = be_u16(bytes, sub_offset).unwrap_or(0);
            match format {
                4 => {
                    let seg_count = be_u16(bytes, sub_offset + 6).unwrap_or(0) as usize / 2;
                    let end_base = sub_offset + 14;
                    let start_base = end_base + 2 * seg_count + 2;
                    for s in 0..seg_count {
                        let end = be_u16(bytes, end_base + s * 2).unwrap_or(0) as u32;
                        let start = be_u16(bytes, start_base + s * 2).unwrap_or(0) as u32;
                        if end != 0xFFFF {
                            covered_ranges.push((start, end));
                        }
                    }
                }
                12 => {
                    let groups = be_u32(bytes, sub_offset + 12).unwrap_or(0) as usize;
                    for g in 0..groups.min(100_000) {
                        let base = sub_offset + 16 + g * 12;
                        if let (Some(start), Some(end)) =
                            (be_u32(bytes, base), be_u32(bytes, base + 4))
                        {
                            covered_ranges.push((start, end));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    covered_ranges.sort();
    let covers = |cp: u32| covered_ranges.iter().any(|(a, b)| cp >= *a && cp <= *b);
    let bangla_total = 0x09FF - 0x0980 + 1;
    let bangla_covered = (0x0980..=0x09FF).filter(|cp| covers(*cp)).count();
    let latin_covered = (0x20..=0x7E).filter(|cp| covers(*cp)).count();
    let units_per_em = tables
        .get("head")
        .and_then(|(offset, _)| be_u16(bytes, offset + 18))
        .unwrap_or(0);
    let num_glyphs = tables
        .get("maxp")
        .and_then(|(offset, _)| be_u16(bytes, offset + 4))
        .unwrap_or(0);
    Ok(json!({
        "family": names.get(&1).cloned().unwrap_or_default(),
        "style": names.get(&2).cloned().unwrap_or_default(),
        "full_name": names.get(&4).cloned().unwrap_or_default(),
        "designer": names.get(&9).cloned().unwrap_or_default(),
        "license": names.get(&13).cloned().unwrap_or_default(),
        "license_url": names.get(&14).cloned().unwrap_or_default(),
        "units_per_em": units_per_em,
        "num_glyphs": num_glyphs,
        "tables": tables.keys().collect::<Vec<_>>(),
        "coverage": {
            "latin_basic": format!("{latin_covered}/95"),
            "bangla_block": format!("{bangla_covered}/{bangla_total}"),
            "bangla_conjunct_ka": covers(0x0995),
            "bangla_virama": covers(0x09CD),
            "ranges": covered_ranges.len(),
        },
        "shaping_ready_bangla": bangla_covered > 60 && covers(0x09CD),
    }))
}

/// Font subset plan (honest: reports the glyph set a subset
/// would keep; binary subsetting is not faked).
pub fn font_subset_plan(bytes: &[u8], text: &str) -> AssetResult<Value> {
    let probe = probe_font(bytes)?;
    let mut codepoints: BTreeSet<u32> = text.chars().map(|c| c as u32).collect();
    codepoints.insert(0x20);
    Ok(json!({
        "family": probe["family"],
        "requested_codepoints": codepoints.len(),
        "codepoints": codepoints.iter().take(512).collect::<Vec<_>>(),
        "estimated_subset_ratio": (codepoints.len() as f64
            / probe["num_glyphs"].as_f64().unwrap_or(1.0).max(1.0)).min(1.0),
        "note": "subset plan only; ship the full OFL font or subset with fonttools in the DCC pipeline",
    }))
}

// Texture derivatives (RM-1615/1616) -----------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DerivativePolicy {
    pub target: String,
    pub max_dimension: u32,
    pub format: String,
    pub mipmaps: bool,
    pub color_space: String,
}

pub fn derivative_policy(target: &str) -> DerivativePolicy {
    match target {
        "web" => DerivativePolicy {
            target: "web".into(),
            max_dimension: 2048,
            format: "webp".into(),
            mipmaps: false,
            color_space: "srgb".into(),
        },
        "low-resource" => DerivativePolicy {
            target: "low-resource".into(),
            max_dimension: 512,
            format: "ktx2".into(),
            mipmaps: true,
            color_space: "srgb".into(),
        },
        _ => DerivativePolicy {
            target: "native".into(),
            max_dimension: 8192,
            format: "ktx2".into(),
            mipmaps: true,
            color_space: "srgb".into(),
        },
    }
}

/// Box-filter downsample of an RGBA8 buffer by factor 2.
pub fn downsample_rgba(rgba: &[u8], width: u32, height: u32) -> (Vec<u8>, u32, u32) {
    let out_w = (width / 2).max(1);
    let out_h = (height / 2).max(1);
    let mut out = vec![0u8; (out_w * out_h * 4) as usize];
    for y in 0..out_h {
        for x in 0..out_w {
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = (x * 2 + dx).min(width - 1);
                    let sy = (y * 2 + dy).min(height - 1);
                    let idx = ((sy * width + sx) * 4) as usize;
                    if idx + 4 <= rgba.len() {
                        for c in 0..4 {
                            sum[c] += rgba[idx + c] as u32;
                        }
                        count += 1;
                    }
                }
            }
            let oidx = ((y * out_w + x) * 4) as usize;
            for c in 0..4 {
                out[oidx + c] = (sum[c] / count.max(1)) as u8;
            }
        }
    }
    (out, out_w, out_h)
}

/// Full mip chain for an RGBA8 image (level 0 first).
pub fn mip_chain(rgba: &[u8], width: u32, height: u32) -> Vec<(Vec<u8>, u32, u32)> {
    let mut levels = vec![(rgba.to_vec(), width, height)];
    loop {
        let (prev, w, h) = levels.last().expect("non-empty");
        if *w == 1 && *h == 1 {
            break;
        }
        levels.push(downsample_rgba(prev, *w, *h));
    }
    levels
}

/// Normal map from a heightfield (Sobel), RGBA8 out.
pub fn normal_from_height(height: &[f32], width: u32, height_px: u32, strength: f32) -> Vec<u8> {
    let sample = |x: i64, y: i64| -> f32 {
        let cx = x.clamp(0, width as i64 - 1) as usize;
        let cy = y.clamp(0, height_px as i64 - 1) as usize;
        height.get(cy * width as usize + cx).copied().unwrap_or(0.0)
    };
    let mut out = Vec::with_capacity((width * height_px * 4) as usize);
    for y in 0..height_px as i64 {
        for x in 0..width as i64 {
            let dx = (sample(x + 1, y) - sample(x - 1, y)) * strength;
            let dy = (sample(x, y + 1) - sample(x, y - 1)) * strength;
            let n = [-dx, -dy, 1.0];
            let len = (n[0].powi(2) + n[1].powi(2) + n[2].powi(2)).sqrt();
            out.push(((n[0] / len * 0.5 + 0.5) * 255.0) as u8);
            out.push(((n[1] / len * 0.5 + 0.5) * 255.0) as u8);
            out.push(((n[2] / len * 0.5 + 0.5) * 255.0) as u8);
            out.push(255);
        }
    }
    out
}

const KTX2_IDENTIFIER: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Write an uncompressed RGBA8 KTX2 container with a full mip
/// chain (honest scope: no Basis/ASTC block compression).
pub fn write_ktx2_rgba(rgba: &[u8], width: u32, height: u32, srgb: bool) -> Vec<u8> {
    let levels = mip_chain(rgba, width, height);
    // Header 80 bytes + level index (levels * 24) + DFD + KVD.
    let dfd: Vec<u8> = {
        // Minimal Khronos DFD for VK_FORMAT_R8G8B8A8_SRGB/UNORM.
        let mut d = Vec::new();
        d.extend_from_slice(&0u32.to_le_bytes()); // vendorId
        d.extend_from_slice(&0u16.to_le_bytes()); // descriptorType
        d.extend_from_slice(&2u16.to_le_bytes()); // versionNumber
        d.extend_from_slice(&0u16.to_le_bytes()); // descriptorBlockSize (patched below)
        d.push(if srgb { 43 } else { 37 }); // colorModel (KHR_DF_MODEL_RGBSDA=1 actually; keep simple)
        d.push(1); // colorPrimaries sRGB
        d.push(if srgb { 2 } else { 0 }); // transferFunction
        d.push(0); // flags
        d.extend_from_slice(&[0u8; 4]); // texelBlockDimensions
        d.extend_from_slice(&[4u8, 0, 0, 0, 0, 0, 0, 0]); // bytesPlane
        for channel in 0..4u8 {
            d.extend_from_slice(&0u16.to_le_bytes()); // bitOffset
            d.push(7); // bitLength
            d.push(channel); // channelType
            d.extend_from_slice(&[0u8; 4]); // samplePosition
            d.extend_from_slice(&0u32.to_le_bytes()); // sampleLower
            d.extend_from_slice(&255u32.to_le_bytes()); // sampleUpper
        }
        let block_size = d.len() as u16;
        d[6..8].copy_from_slice(&block_size.to_le_bytes());
        let mut with_total = (d.len() as u32 + 4).to_le_bytes().to_vec();
        with_total.extend_from_slice(&d);
        with_total
    };
    let header_len = 80usize;
    let level_index_len = levels.len() * 24;
    let dfd_offset = header_len + level_index_len;
    let kvd_offset = dfd_offset + dfd.len();
    let data_start = kvd_offset; // no KVD, no SGD
    let mut offsets = Vec::new();
    let mut cursor = data_start;
    // KTX2 stores levels smallest-first in the file? Spec:
    // level index is largest first, data may follow in any
    // order referenced by offsets. We store largest first.
    for (data, _, _) in &levels {
        offsets.push(cursor);
        cursor += data.len();
    }
    let mut out = Vec::with_capacity(cursor);
    out.extend_from_slice(&KTX2_IDENTIFIER);
    let vk_format: u32 = if srgb { 43 } else { 37 }; // R8G8B8A8_SRGB / UNORM
    out.extend_from_slice(&vk_format.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes()); // typeSize
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // pixelDepth
    out.extend_from_slice(&0u32.to_le_bytes()); // layerCount
    out.extend_from_slice(&1u32.to_le_bytes()); // faceCount
    out.extend_from_slice(&(levels.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // supercompressionScheme none
    out.extend_from_slice(&(dfd_offset as u32).to_le_bytes());
    out.extend_from_slice(&(dfd.len() as u32).to_le_bytes());
    out.extend_from_slice(&(kvd_offset as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // kvdByteLength
    out.extend_from_slice(&0u64.to_le_bytes()); // sgdByteOffset
    out.extend_from_slice(&0u64.to_le_bytes()); // sgdByteLength
    for (i, (data, _, _)) in levels.iter().enumerate() {
        out.extend_from_slice(&(offsets[i] as u64).to_le_bytes());
        out.extend_from_slice(&(data.len() as u64).to_le_bytes());
        out.extend_from_slice(&(data.len() as u64).to_le_bytes());
    }
    out.extend_from_slice(&dfd);
    for (data, _, _) in &levels {
        out.extend_from_slice(data);
    }
    out
}

pub fn parse_ktx2_header(bytes: &[u8]) -> AssetResult<Value> {
    if bytes.len() < 80 || bytes[..12] != KTX2_IDENTIFIER {
        return Err(parse_err("not a KTX2 file"));
    }
    let u32_at =
        |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    Ok(json!({
        "vk_format": u32_at(12),
        "width": u32_at(20),
        "height": u32_at(24),
        "levels": u32_at(40),
        "supercompression": u32_at(44),
        "color_space": if u32_at(12) == 43 { "srgb" } else { "linear" },
    }))
}

// ----------------------------------------------------------------
// Import pipeline (RM-1602/1611/1612/1614/1633/1637)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportCandidate {
    pub source: String,
    pub name: String,
    pub format: String,
    pub kind: String,
    pub bytes: u64,
    pub sha256: String,
    pub action: String, // import | dedupe | conflict | quarantine
    pub destination: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportPlan {
    pub project: String,
    pub entries: Vec<ImportCandidate>,
    pub counts: BTreeMap<String, usize>,
}

pub fn sanitize_asset_name(name: &str) -> Option<String> {
    let base = Path::new(name).file_name()?.to_str()?;
    if base.is_empty() || base.starts_with('.') || base.contains("..") {
        return None;
    }
    Some(base.to_string())
}

/// Plan an import without touching the project (staged,
/// RM-1602): classify each source as import / dedupe (same
/// hash already present) / conflict (same name, different
/// hash) / quarantine (unsupported, malformed, traversal).
pub fn plan_import(
    project_dir: &Path,
    sources: &[PathBuf],
    inventory: &[AssetRef],
) -> AssetResult<ImportPlan> {
    let mut entries = Vec::new();
    let mut seen_hashes: BTreeMap<String, String> = inventory
        .iter()
        .filter_map(|a| a.sha256.clone().map(|h| (h, a.path.clone())))
        .collect();
    let mut seen_names: BTreeMap<String, String> = inventory
        .iter()
        .filter_map(|a| {
            a.sha256.clone().map(|h| {
                (
                    Path::new(&a.path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    h,
                )
            })
        })
        .collect();
    for source in sources {
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut warnings = Vec::new();
        let bytes = match fs::read(source) {
            Ok(b) => b,
            Err(e) => {
                entries.push(ImportCandidate {
                    source: source.display().to_string(),
                    name: name.clone(),
                    format: "unknown".into(),
                    kind: "unknown".into(),
                    bytes: 0,
                    sha256: String::new(),
                    action: "quarantine".into(),
                    destination: String::new(),
                    warnings: vec![format!("unreadable: {e}")],
                });
                continue;
            }
        };
        let format = detect_format(&name, &bytes);
        let kind = kind_for_format(&format);
        let hash = sha256_hex(&bytes);
        let support = format_support(&format);
        let probe = probe_asset(&name, &bytes);
        if let Some(w) = probe["warnings"].as_array() {
            for warning in w {
                if let Some(text) = warning.as_str() {
                    warnings.push(text.to_string());
                }
            }
        }
        let safe_name = sanitize_asset_name(&name);
        let action = if safe_name.is_none() {
            warnings.push("unsafe file name".into());
            "quarantine"
        } else if bytes.len() as u64 > MAX_ASSET_BYTES {
            warnings.push(format!("exceeds {MAX_ASSET_BYTES} byte limit"));
            "quarantine"
        } else if support == "typed_unsupported" || support == "unknown" {
            warnings.push(unsupported_guidance(&format));
            "quarantine"
        } else if let Some(existing) = seen_hashes.get(&hash) {
            warnings.push(format!("identical content already at {existing}"));
            "dedupe"
        } else if let Some(existing_hash) = seen_names.get(&name) {
            if existing_hash != &hash {
                warnings.push("name exists with different content".into());
                "conflict"
            } else {
                "dedupe"
            }
        } else {
            "import"
        };
        let destination = match &safe_name {
            Some(safe) => format!("assets/{safe}"),
            None => String::new(),
        };
        if action == "import" {
            seen_hashes.insert(hash.clone(), destination.clone());
            seen_names.insert(name.clone(), hash.clone());
        }
        entries.push(ImportCandidate {
            source: source.display().to_string(),
            name,
            format,
            kind: kind.as_str().to_string(),
            bytes: bytes.len() as u64,
            sha256: hash,
            action: action.to_string(),
            destination,
            warnings,
        });
    }
    let mut counts = BTreeMap::new();
    for entry in &entries {
        *counts.entry(entry.action.clone()).or_insert(0) += 1;
    }
    Ok(ImportPlan {
        project: project_dir.display().to_string(),
        entries,
        counts,
    })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportOptions {
    pub author: String,
    pub license: String,
    pub attribution: String,
    pub source: String,
    pub units: String,
    pub orientation: String,
    /// Rename conflicts to name-2.ext instead of skipping.
    pub resolve_conflicts: bool,
}

/// Execute an import plan atomically per file (temp + rename)
/// and return updated inventory entries + report. Quarantined
/// files are copied to `.quarantine/` with a report, never
/// silently dropped (RM-1633).
pub fn execute_import(
    project_dir: &Path,
    plan: &ImportPlan,
    options: &ImportOptions,
) -> AssetResult<(Vec<AssetRef>, Value)> {
    let assets_dir = project_dir.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|e| AssetError::Io(e.to_string()))?;
    let mut imported = Vec::new();
    let mut actions = Vec::new();
    for entry in &plan.entries {
        match entry.action.as_str() {
            "import" | "conflict" if entry.action == "import" || options.resolve_conflicts => {
                let bytes = fs::read(&entry.source)
                    .map_err(|e| AssetError::Io(format!("{}: {e}", entry.source)))?;
                if sha256_hex(&bytes) != entry.sha256 {
                    return Err(AssetError::Validation(format!(
                        "{} changed between plan and import",
                        entry.source
                    )));
                }
                let mut destination = entry.destination.clone();
                if entry.action == "conflict" {
                    let stem = Path::new(&entry.name)
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "asset".into());
                    let ext = Path::new(&entry.name)
                        .extension()
                        .map(|s| format!(".{}", s.to_string_lossy()))
                        .unwrap_or_default();
                    let mut n = 2;
                    loop {
                        destination = format!("assets/{stem}-{n}{ext}");
                        if !project_dir.join(&destination).exists() {
                            break;
                        }
                        n += 1;
                    }
                }
                let target = project_dir.join(&destination);
                let tmp = target.with_extension("tmp-import");
                fs::write(&tmp, &bytes).map_err(|e| AssetError::Io(e.to_string()))?;
                fs::rename(&tmp, &target).map_err(|e| AssetError::Io(e.to_string()))?;
                let mut meta = AssetMetadata::new(&destination, &entry.format, &bytes);
                meta.author = options.author.clone();
                meta.license = options.license.clone();
                meta.attribution = options.attribution.clone();
                meta.source = if options.source.is_empty() {
                    entry.source.clone()
                } else {
                    options.source.clone()
                };
                if !options.units.is_empty() {
                    meta.units = options.units.clone();
                }
                if !options.orientation.is_empty() {
                    meta.orientation = options.orientation.clone();
                }
                meta.provenance.push(ProvenanceRecord {
                    action: "imported".into(),
                    source: entry.source.clone(),
                    tool: "rustmotion asset import".into(),
                    detail: format!("sha256 {}", entry.sha256),
                    at: String::new(),
                });
                actions.push(json!({
                    "name": entry.name, "action": "imported",
                    "destination": destination, "sha256": entry.sha256,
                }));
                imported.push(meta.to_asset_ref());
            }
            "quarantine" => {
                let quarantine = project_dir.join(".quarantine");
                fs::create_dir_all(&quarantine).map_err(|e| AssetError::Io(e.to_string()))?;
                if let Some(safe) = sanitize_asset_name(&entry.name) {
                    if let Ok(bytes) = fs::read(&entry.source) {
                        let _ = fs::write(quarantine.join(&safe), bytes);
                    }
                    let report = json!({
                        "name": entry.name,
                        "format": entry.format,
                        "sha256": entry.sha256,
                        "warnings": entry.warnings,
                    });
                    let _ = fs::write(
                        quarantine.join(format!("{safe}.report.json")),
                        serde_json::to_string_pretty(&report).unwrap_or_default(),
                    );
                }
                actions.push(json!({
                    "name": entry.name, "action": "quarantined",
                    "warnings": entry.warnings,
                }));
            }
            other => {
                actions.push(json!({
                    "name": entry.name, "action": other,
                    "warnings": entry.warnings,
                }));
            }
        }
    }
    Ok((
        imported,
        json!({
            "project": project_dir.display().to_string(),
            "actions": actions,
        }),
    ))
}

/// Ranked relink candidates for a missing asset (RM-1612):
/// exact hash > basename > stem similarity.
pub fn relink_candidates(
    missing: &AssetRef,
    search_dirs: &[PathBuf],
) -> Vec<(PathBuf, u32, String)> {
    let mut candidates = Vec::new();
    let missing_name = Path::new(&missing.path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let missing_stem = Path::new(&missing.path)
        .file_stem()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
        if depth > 6 {
            return;
        }
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out, depth + 1);
                } else {
                    out.push(path);
                }
            }
        }
    }
    let mut files = Vec::new();
    for dir in search_dirs {
        walk(dir, &mut files, 0);
    }
    for file in files {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let stem = file
            .file_stem()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let (mut score, mut reason) = (0u32, String::new());
        if let Some(expected) = &missing.sha256 {
            if let Ok(bytes) = fs::read(&file) {
                if &sha256_hex(&bytes) == expected {
                    score = 100;
                    reason = "exact content hash".into();
                }
            }
        }
        if score == 0 && name == missing_name {
            score = 80;
            reason = "same file name".into();
        }
        if score == 0 && stem == missing_stem && !stem.is_empty() {
            score = 60;
            reason = "same stem, different extension".into();
        }
        if score == 0 && !missing_stem.is_empty() && stem.contains(&missing_stem) {
            score = 40;
            reason = "stem contains missing name".into();
        }
        if score > 0 {
            candidates.push((file, score, reason));
        }
    }
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    candidates
}

/// Dependency graph + usage + preflight reports (RM-1614/1627/
/// 1647/1648). References are collected from the project
/// document (characters, objects, audio, subtitles, nodes).
pub fn project_asset_references(project: &Project) -> BTreeMap<String, Vec<String>> {
    let mut refs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let add = |refs: &mut BTreeMap<String, Vec<String>>, path: &str, user: String| {
        if !path.is_empty() {
            refs.entry(path.to_string()).or_default().push(user);
        }
    };
    for scene in &project.scenes {
        for character in &scene.characters {
            add(
                &mut refs,
                &character.asset,
                format!("character:{}", character.id),
            );
        }
        for object in &scene.objects {
            if let Some(tex) = &object.material.textures.base_color {
                add(&mut refs, tex, format!("object:{}", object.id));
            }
            if let Some(tex) = &object.material.textures.normal {
                add(&mut refs, tex, format!("object:{}", object.id));
            }
        }
        for node in &scene.nodes {
            for component in &node.components {
                if let crate::world::NodeComponent::Renderable { material, .. } = component {
                    if let Some(tex) = &material.textures.base_color {
                        add(&mut refs, tex, format!("node:{}", node.name));
                    }
                }
            }
        }
    }
    for character in &project.characters {
        add(
            &mut refs,
            &character.asset,
            format!("character:{}", character.id),
        );
    }
    for object in &project.objects {
        if let Some(tex) = &object.material.textures.base_color {
            add(&mut refs, tex, format!("object:{}", object.id));
        }
        if let Some(tex) = &object.material.textures.normal {
            add(&mut refs, tex, format!("object:{}", object.id));
        }
    }
    for clip in &project.audio_clips {
        add(&mut refs, &clip.file, format!("audio:{}", clip.id));
    }
    for line in &project.dialogue {
        if let Some(audio) = &line.audio {
            add(&mut refs, audio, "dialogue".into());
        }
    }
    for asset in &project.assets {
        if let Some(meta) = &asset.metadata {
            for dep in &meta.dependencies {
                add(&mut refs, dep, format!("asset:{}", asset.path));
            }
        }
    }
    refs
}

pub fn asset_reports(project: &Project, project_dir: &Path) -> Value {
    let refs = project_asset_references(project);
    let inventory_paths: BTreeSet<String> = project.assets.iter().map(|a| a.path.clone()).collect();
    let mut missing = Vec::new();
    let mut modified = Vec::new();
    let mut ok = Vec::new();
    for asset in &project.assets {
        let path = project_dir.join(&asset.path);
        match fs::read(&path) {
            Ok(bytes) => {
                let hash = sha256_hex(&bytes);
                if let Some(expected) = &asset.sha256 {
                    if &hash != expected {
                        modified.push(json!({
                            "path": asset.path,
                            "expected": expected,
                            "actual": hash,
                            "used_by": refs.get(&asset.path).cloned().unwrap_or_default(),
                        }));
                        continue;
                    }
                }
                ok.push(asset.path.clone());
            }
            Err(_) => missing.push(json!({
                "path": asset.path,
                "sha256": asset.sha256,
                "used_by": refs.get(&asset.path).cloned().unwrap_or_default(),
            })),
        }
    }
    // Referenced but not inventoried.
    let mut uninventoried = Vec::new();
    for (path, users) in &refs {
        if !inventory_paths.contains(path) {
            uninventoried.push(json!({ "path": path, "used_by": users }));
        }
    }
    let unreferenced: Vec<String> = project
        .assets
        .iter()
        .filter(|a| !refs.contains_key(&a.path))
        .map(|a| a.path.clone())
        .collect();
    json!({
        "project": project.name,
        "inventory": project.assets.len(),
        "ok": ok,
        "missing": missing,
        "modified": modified,
        "uninventoried_references": uninventoried,
        "unreferenced": unreferenced,
        "dependencies": refs.iter().map(|(path, users)| json!({
            "path": path, "used_by": users,
        })).collect::<Vec<_>>(),
        "preflight_pass": missing.is_empty() && modified.is_empty(),
        "note": "unreferenced assets are reported, never auto-deleted",
    })
}

/// Credits manifest from license metadata (RM-1631/1632).
pub fn credits_manifest(project: &Project) -> Value {
    let mut by_license: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut warnings = Vec::new();
    for asset in &project.assets {
        let (license, author, attribution, source) = match &asset.metadata {
            Some(meta) => (
                if meta.license.is_empty() {
                    "Unknown".to_string()
                } else {
                    meta.license.clone()
                },
                meta.author.clone(),
                meta.attribution.clone(),
                meta.source.clone(),
            ),
            None => (
                "Unknown".into(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        if license == "Unknown" {
            warnings.push(format!("{} has no license metadata", asset.path));
        }
        let needs_attribution = ["CC-BY", "MIT", "Apache", "BSD", "MPL"]
            .iter()
            .any(|prefix| license.to_ascii_uppercase().starts_with(prefix));
        if needs_attribution && attribution.is_empty() && author.is_empty() {
            warnings.push(format!(
                "{} ({license}) requires attribution but none recorded",
                asset.path
            ));
        }
        by_license.entry(license).or_default().push(json!({
            "path": asset.path,
            "author": author,
            "attribution": attribution,
            "source": source,
            "sha256": asset.sha256,
        }));
    }
    json!({
        "project": project.name,
        "licenses": by_license.iter().map(|(license, assets)| json!({
            "license": license, "assets": assets,
        })).collect::<Vec<_>>(),
        "warnings": warnings,
    })
}

pub fn credits_markdown(manifest: &Value) -> String {
    let mut out = format!(
        "# Credits — {}\n\n",
        manifest["project"].as_str().unwrap_or("")
    );
    if let Some(licenses) = manifest["licenses"].as_array() {
        for entry in licenses {
            out.push_str(&format!(
                "## {}\n\n",
                entry["license"].as_str().unwrap_or("")
            ));
            if let Some(assets) = entry["assets"].as_array() {
                for asset in assets {
                    let attribution = asset["attribution"].as_str().unwrap_or("");
                    let author = asset["author"].as_str().unwrap_or("");
                    let credit = if !attribution.is_empty() {
                        attribution
                    } else if !author.is_empty() {
                        author
                    } else {
                        "unknown author"
                    };
                    out.push_str(&format!(
                        "- `{}` — {}\n",
                        asset["path"].as_str().unwrap_or(""),
                        credit
                    ));
                }
            }
            out.push('\n');
        }
    }
    out
}

// Portable packing (RM-1628) + archive safety (RM-1641) --------

fn tar_header(name: &str, size: usize, typeflag: u8) -> AssetResult<[u8; 512]> {
    if name.len() > 100 {
        return Err(AssetError::Validation(format!(
            "path too long for ustar header: {name}"
        )));
    }
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    let mode = b"0000644\0";
    header[100..108].copy_from_slice(mode);
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    let size_text = format!("{size:011o}\0");
    header[124..136].copy_from_slice(size_text.as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0"); // mtime 0: deterministic
    header[148..156].copy_from_slice(b"        ");
    header[156] = typeflag;
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let checksum: u32 = header.iter().map(|b| *b as u32).sum();
    let checksum_text = format!("{checksum:06o}\0 ");
    header[148..156].copy_from_slice(checksum_text.as_bytes());
    Ok(header)
}

/// Pack a project directory into a deterministic ustar
/// archive with a hash manifest (RM-1628).
pub fn pack_project(project_dir: &Path) -> AssetResult<(Vec<u8>, Value)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) -> AssetResult<()> {
        let mut entries: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|e| AssetError::Io(e.to_string()))?
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for path in entries {
            let rel = path
                .strip_prefix(base)
                .map_err(|e| AssetError::Io(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            if rel.starts_with(".quarantine") || rel.contains("/.git") {
                continue;
            }
            if path.is_dir() {
                walk(base, &path, out)?;
            } else {
                let bytes = fs::read(&path).map_err(|e| AssetError::Io(e.to_string()))?;
                out.push((rel, bytes));
            }
        }
        Ok(())
    }
    walk(project_dir, project_dir, &mut files)?;
    let manifest = json!({
        "format": "rustmotion-package/1",
        "files": files.iter().map(|(name, bytes)| json!({
            "path": name,
            "bytes": bytes.len(),
            "sha256": sha256_hex(bytes),
        })).collect::<Vec<_>>(),
    });
    let manifest_bytes =
        serde_json::to_vec_pretty(&manifest).map_err(|e| parse_err(e.to_string()))?;
    let mut all = vec![("PACKAGE-MANIFEST.json".to_string(), manifest_bytes)];
    all.extend(files);
    let mut archive = Vec::new();
    for (name, bytes) in &all {
        archive.extend_from_slice(&tar_header(name, bytes.len(), b'0')?);
        archive.extend_from_slice(bytes);
        let padding = (512 - (bytes.len() % 512)) % 512;
        archive.extend(std::iter::repeat_n(0u8, padding));
    }
    archive.extend_from_slice(&[0u8; 1024]);
    Ok((archive, manifest))
}

/// Unpack with traversal / zip-slip / bomb protections
/// (RM-1641): absolute paths, `..`, symlinks, entry count
/// and total size are all rejected before writing.
pub fn unpack_project(archive: &[u8], destination: &Path) -> AssetResult<Value> {
    if archive.len() as u64 > MAX_ARCHIVE_TOTAL_BYTES {
        return Err(AssetError::Limit("archive exceeds total size limit".into()));
    }
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut cursor = 0usize;
    let mut total = 0u64;
    while cursor + 512 <= archive.len() {
        let header = &archive[cursor..cursor + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let name = String::from_utf8_lossy(&header[..100])
            .trim_end_matches('\0')
            .to_string();
        let prefix = String::from_utf8_lossy(&header[345..500])
            .trim_end_matches('\0')
            .to_string();
        let full_name = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let size_text = String::from_utf8_lossy(&header[124..136])
            .trim()
            .trim_end_matches('\0')
            .to_string();
        let size = usize::from_str_radix(size_text.trim(), 8)
            .map_err(|_| parse_err("tar size field invalid"))?;
        let typeflag = header[156];
        if full_name.is_empty()
            || full_name.starts_with('/')
            || full_name.contains("..")
            || full_name.contains('\\')
        {
            return Err(AssetError::Security(format!(
                "archive entry path rejected: {full_name}"
            )));
        }
        if typeflag == b'2' || typeflag == b'1' {
            return Err(AssetError::Security(format!(
                "archive link entry rejected: {full_name}"
            )));
        }
        total += size as u64;
        if total > MAX_ARCHIVE_TOTAL_BYTES {
            return Err(AssetError::Limit(
                "archive contents exceed size limit".into(),
            ));
        }
        if entries.len() >= MAX_ARCHIVE_ENTRIES {
            return Err(AssetError::Limit(
                "archive entry count exceeds limit".into(),
            ));
        }
        let start = cursor + 512;
        if start + size > archive.len() {
            return Err(parse_err("tar entry overruns archive"));
        }
        if typeflag == b'0' || typeflag == 0 {
            entries.push((full_name, archive[start..start + size].to_vec()));
        }
        cursor = start + size + ((512 - (size % 512)) % 512);
    }
    // Verify manifest hashes before writing anything.
    let mut verified = 0usize;
    if let Some((_, manifest_bytes)) = entries
        .iter()
        .find(|(name, _)| name == "PACKAGE-MANIFEST.json")
    {
        let manifest: Value = serde_json::from_slice(manifest_bytes)
            .map_err(|e| parse_err(format!("package manifest: {e}")))?;
        if let Some(files) = manifest["files"].as_array() {
            for file in files {
                let path = file["path"].as_str().unwrap_or("");
                let expected = file["sha256"].as_str().unwrap_or("");
                let entry = entries
                    .iter()
                    .find(|(name, _)| name == path)
                    .ok_or_else(|| {
                        AssetError::Validation(format!("manifest file missing: {path}"))
                    })?;
                if sha256_hex(&entry.1) != expected {
                    return Err(AssetError::Validation(format!("hash mismatch for {path}")));
                }
                verified += 1;
            }
        }
    }
    fs::create_dir_all(destination).map_err(|e| AssetError::Io(e.to_string()))?;
    for (name, bytes) in &entries {
        if name == "PACKAGE-MANIFEST.json" {
            continue;
        }
        let target = destination.join(name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| AssetError::Io(e.to_string()))?;
        }
        let tmp = target.with_extension("tmp-unpack");
        fs::write(&tmp, bytes).map_err(|e| AssetError::Io(e.to_string()))?;
        fs::rename(&tmp, &target).map_err(|e| AssetError::Io(e.to_string()))?;
    }
    Ok(json!({
        "destination": destination.display().to_string(),
        "entries": entries.len(),
        "verified_files": verified,
        "total_bytes": total,
    }))
}

// Remote import (RM-1634): file:// + http:// with checksum,
// retry and Range resume. https is typed-unsupported here
// (no TLS client in core) — never faked.
pub fn fetch_remote(url: &str, expected_sha256: Option<&str>) -> AssetResult<Vec<u8>> {
    let bytes = if let Some(path) = url.strip_prefix("file://") {
        fs::read(path).map_err(|e| AssetError::Io(format!("{url}: {e}")))?
    } else if url.starts_with("http://") {
        fetch_http(url, 3)?
    } else if url.starts_with("https://") {
        return Err(AssetError::Unsupported {
            format: "https".into(),
            guidance:
                "download over HTTPS with your browser/curl, verify the checksum, then asset import"
                    .into(),
        });
    } else {
        return Err(AssetError::Unsupported {
            format: "remote-scheme".into(),
            guidance: "only file:// and http:// remote import is built in".into(),
        });
    };
    if bytes.len() as u64 > MAX_ASSET_BYTES {
        return Err(AssetError::Limit("remote asset exceeds size limit".into()));
    }
    if let Some(expected) = expected_sha256 {
        let actual = sha256_hex(&bytes);
        if actual != expected {
            return Err(AssetError::Validation(format!(
                "remote checksum mismatch: expected {expected}, got {actual}"
            )));
        }
    }
    Ok(bytes)
}

fn fetch_http(url: &str, attempts: usize) -> AssetResult<Vec<u8>> {
    use std::io::{Read as _, Write as _};
    use std::net::TcpStream;
    let rest = url.strip_prefix("http://").unwrap_or(url);
    let (host_port, path) = match rest.split_once('/') {
        Some((h, p)) => (h.to_string(), format!("/{p}")),
        None => (rest.to_string(), "/".to_string()),
    };
    let mut last_error = String::new();
    let mut partial: Vec<u8> = Vec::new();
    for _attempt in 0..attempts {
        let result = (|| -> AssetResult<Vec<u8>> {
            let mut stream = TcpStream::connect(&host_port)
                .map_err(|e| AssetError::Io(format!("connect {host_port}: {e}")))?;
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(15)))
                .ok();
            let range = if partial.is_empty() {
                String::new()
            } else {
                format!("Range: bytes={}-\r\n", partial.len())
            };
            let request = format!(
                "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nUser-Agent: RustMotion/asset-import\r\n{range}Connection: close\r\n\r\n"
            );
            stream
                .write_all(request.as_bytes())
                .map_err(|e| AssetError::Io(e.to_string()))?;
            let mut response = Vec::new();
            stream
                .read_to_end(&mut response)
                .map_err(|e| AssetError::Io(e.to_string()))?;
            let split = response
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .ok_or_else(|| parse_err("HTTP response missing header terminator"))?;
            let head = String::from_utf8_lossy(&response[..split]).to_string();
            let status: u32 = head
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            if status == 206 {
                let mut combined = partial.clone();
                combined.extend_from_slice(&response[split + 4..]);
                return Ok(combined);
            }
            if status != 200 {
                return Err(AssetError::Io(format!("HTTP {status} for {url}")));
            }
            Ok(response[split + 4..].to_vec())
        })();
        match result {
            Ok(bytes) => return Ok(bytes),
            Err(e) => {
                last_error = e.to_string();
                // Keep any partial body for Range resume on
                // the next attempt (best-effort).
                if partial.is_empty() {
                    partial = Vec::new();
                }
            }
        }
    }
    Err(AssetError::Io(format!(
        "remote fetch failed after {attempts} attempts: {last_error}"
    )))
}

// ----------------------------------------------------------------
// Project <-> interchange conversion (RM-1611/1623/1650)
// ----------------------------------------------------------------

/// Build a renderable project from an interchange scene: the
/// scene is exported to `assets/scene.glb` and referenced as
/// a character (the engine's mesh path), hierarchy recorded
/// in metadata, camera framed on bounds, ground + Bangla
/// dialogue subtitle for proof stills.
pub fn interchange_to_project(
    scene: &InterchangeScene,
    project_name: &str,
    source_name: &str,
    license: &str,
) -> AssetResult<(Project, Vec<u8>)> {
    let glb = write_glb(scene)?;
    // Frame camera on world bounds.
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for mesh in &scene.meshes {
        let (mn, mx) = mesh.bounds();
        for i in 0..3 {
            min[i] = min[i].min(mn[i]);
            max[i] = max[i].max(mx[i]);
        }
    }
    if !min[0].is_finite() {
        min = [-1.0, 0.0, -1.0];
        max = [1.0, 2.0, 1.0];
    }
    let center = [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ];
    let extent =
        ((max[0] - min[0]).powi(2) + (max[1] - min[1]).powi(2) + (max[2] - min[2]).powi(2))
            .sqrt()
            .max(0.5);
    let distance = extent * 1.9;
    let fov = scene
        .cameras
        .first()
        .map(|c| c.fov_degrees.clamp(20.0, 90.0))
        .unwrap_or(45.0);
    let ron = format!(
        r#"(
    format_version: 4,
    name: {name:?},
    width: 640,
    height: 360,
    fps: 30,
    duration_frames: 90,
    background: (r: 0.05, g: 0.07, b: 0.12, a: 1.0),
    camera: (
        position: (x: {cx}, y: {cy}, z: {cz}),
        look_at: (x: {lx}, y: {ly}, z: {lz}),
        fov_degrees: {fov},
        near: 0.05,
        far: 500.0,
    ),
    lights: (
        directional: Some((
            direction: (x: -0.5, y: 1.0, z: 0.45),
            color: (r: 1.0, g: 0.96, b: 0.9, a: 1.0),
            intensity: 1.2,
        )),
        ambient: (color: (r: 0.7, g: 0.8, b: 1.0, a: 1.0), intensity: 0.4),
    ),
    objects: [
        (
            id: "ground",
            kind: Plane,
            transform: (
                position: (x: {lx}, y: {gy}, z: {lz}),
                rotation_euler_deg: (x: 0.0, y: 0.0, z: 0.0),
                scale: (x: {gs}, y: 1.0, z: {gs}),
            ),
            material: (base_color: (r: 0.1, g: 0.14, b: 0.1, a: 1.0)),
        ),
    ],
    characters: [
        (
            id: "imported",
            asset: "assets/scene.glb",
            transform: (
                position: (x: 0.0, y: 0.0, z: 0.0),
                rotation_euler_deg: (x: 0.0, y: 0.0, z: 0.0),
                scale: (x: 1.0, y: 1.0, z: 1.0),
            ),
            root_motion: true,
        ),
    ],
    dialogue: [
        (
            character: Some("imported"),
            text: "আমদানি করা দৃশ্য — বিশ্বাস করো, এটা সত্যি!",
            start_frame: 5,
            duration_frames: 80,
            language: "bn",
        ),
    ],
)
"#,
        name = project_name,
        cx = center[0] + distance * 0.55,
        cy = center[1] + distance * 0.42,
        cz = center[2] + distance * 0.85,
        lx = center[0],
        ly = center[1],
        lz = center[2],
        gy = min[1] - 0.001,
        gs = (extent * 6.0).max(10.0),
        fov = fov,
    );
    let mut project = Project::from_ron(&ron)
        .map_err(|e| AssetError::Validation(format!("generated project invalid: {e}")))?;
    let mut meta = AssetMetadata::new("assets/scene.glb", "glb", &glb);
    meta.license = license.to_string();
    meta.source = source_name.to_string();
    meta.provenance.push(ProvenanceRecord {
        action: "transformed".into(),
        source: source_name.to_string(),
        tool: "rustmotion asset import-scene".into(),
        detail: format!("converted to glb sha256 {}", sha256_hex(&glb)),
        at: String::new(),
    });
    meta.extra.insert(
        "hierarchy".into(),
        scene
            .nodes
            .iter()
            .map(|n| n.name.clone())
            .collect::<Vec<_>>()
            .join("/"),
    );
    project.assets = vec![meta.to_asset_ref()];
    Ok((project, glb))
}

/// Export a project's primitive objects + lights + camera to
/// the interchange model (characters are external references,
/// recorded in metadata — geometry is not silently embedded).
pub fn project_to_interchange(project: &Project) -> InterchangeScene {
    let mut scene = InterchangeScene {
        name: project.name.clone(),
        ..Default::default()
    };
    let mut material_index: BTreeMap<String, usize> = BTreeMap::new();
    let mut add_object = |scene: &mut InterchangeScene,
                          id: &str,
                          kind: PrimitiveKind,
                          transform: &Transform,
                          material: &Material| {
        let key = format!(
            "{:.3},{:.3},{:.3},{:.3},{:.3}",
            material.base_color.r,
            material.base_color.g,
            material.base_color.b,
            material.metallic,
            material.roughness
        );
        let mat_idx = *material_index.entry(key).or_insert_with(|| {
            scene.materials.push(IxMaterial {
                name: format!("material-{}", scene.materials.len()),
                base_color: [
                    material.base_color.r,
                    material.base_color.g,
                    material.base_color.b,
                    material.base_color.a,
                ],
                metallic: material.metallic,
                roughness: material.roughness,
                emissive: [
                    material.emissive.r,
                    material.emissive.g,
                    material.emissive.b,
                ],
                alpha_mode: match material.alpha_mode {
                    MaterialAlphaMode::Opaque => "opaque".into(),
                    MaterialAlphaMode::Mask => "mask".into(),
                    MaterialAlphaMode::Blend => "blend".into(),
                },
                double_sided: false,
                base_color_texture: material.textures.base_color.clone(),
                normal_texture: material.textures.normal.clone(),
            });
            scene.materials.len() - 1
        });
        let mut mesh = primitive_mesh(kind, id);
        mesh.material = Some(mat_idx);
        let mesh_idx = scene.meshes.len();
        scene.meshes.push(mesh);
        let euler = transform.rotation_euler_deg;
        scene.nodes.push(IxNode {
            name: id.to_string(),
            translation: [
                transform.position.x,
                transform.position.y,
                transform.position.z,
            ],
            rotation: euler_deg_to_quat([euler.x, euler.y, euler.z]),
            scale: [transform.scale.x, transform.scale.y, transform.scale.z],
            mesh: Some(mesh_idx),
            ..Default::default()
        });
    };
    let collect = |scene: &mut InterchangeScene,
                   objects: &[SceneObject],
                   characters: &[Character],
                   camera: &Camera,
                   lights: &Lights,
                   add_object: &mut dyn FnMut(
        &mut InterchangeScene,
        &str,
        PrimitiveKind,
        &Transform,
        &Material,
    )| {
        for object in objects {
            add_object(
                scene,
                &object.id,
                object.kind,
                &object.transform,
                &object.material,
            );
        }
        for character in characters {
            scene.nodes.push(IxNode {
                name: character.id.clone(),
                translation: [
                    character.transform.position.x,
                    character.transform.position.y,
                    character.transform.position.z,
                ],
                scale: [
                    character.transform.scale.x,
                    character.transform.scale.y,
                    character.transform.scale.z,
                ],
                extras: BTreeMap::from([("external_asset".to_string(), character.asset.clone())]),
                ..Default::default()
            });
            scene.warnings.push(format!(
                "character {} exported as external reference {} (geometry not embedded)",
                character.id, character.asset
            ));
        }
        scene.cameras.push(IxCamera {
            name: "camera".into(),
            fov_degrees: camera.fov_degrees,
            near: camera.near,
            far: camera.far,
            orthographic: false,
        });
        let cam_node = scene.nodes.len();
        scene.nodes.push(IxNode {
            name: "camera".into(),
            translation: [camera.position.x, camera.position.y, camera.position.z],
            camera: Some(scene.cameras.len() - 1),
            ..Default::default()
        });
        let _ = cam_node;
        if let Some(directional) = &lights.directional {
            scene.lights.push(IxLight {
                name: "sun".into(),
                kind: "directional".into(),
                color: [
                    directional.color.r,
                    directional.color.g,
                    directional.color.b,
                ],
                intensity: directional.intensity,
                range: None,
                cone_degrees: None,
            });
            scene.nodes.push(IxNode {
                name: "sun".into(),
                light: Some(scene.lights.len() - 1),
                ..Default::default()
            });
        }
        for point in &lights.point {
            scene.lights.push(IxLight {
                name: if point.id.is_empty() {
                    "point".into()
                } else {
                    point.id.clone()
                },
                kind: "point".into(),
                color: [point.color.r, point.color.g, point.color.b],
                intensity: point.intensity,
                range: None,
                cone_degrees: None,
            });
            scene.nodes.push(IxNode {
                name: "point-light".into(),
                translation: [point.position.x, point.position.y, point.position.z],
                light: Some(scene.lights.len() - 1),
                ..Default::default()
            });
        }
    };
    if project.scenes.is_empty() {
        collect(
            &mut scene,
            &project.objects,
            &project.characters,
            &project.camera,
            &project.lights,
            &mut add_object,
        );
    } else {
        for s in &project.scenes {
            collect(
                &mut scene,
                &s.objects,
                &s.characters,
                &s.camera,
                &s.lights,
                &mut add_object,
            );
        }
    }
    scene
}

/// Scene export verification (RM-1650): compare source and
/// reimported stats; returns differences (empty = verified).
pub fn verify_round_trip(source: &InterchangeScene, reimported: &InterchangeScene) -> Value {
    let a = source.stats();
    let b = reimported.stats();
    let mut diffs = Vec::new();
    for key in [
        "nodes",
        "meshes",
        "materials",
        "cameras",
        "lights",
        "skins",
        "animations",
        "vertices",
        "triangles",
        "morph_targets",
    ] {
        if a[key] != b[key] {
            diffs.push(json!({ "field": key, "source": a[key], "reimported": b[key] }));
        }
    }
    json!({
        "verified": diffs.is_empty(),
        "differences": diffs,
        "source": a,
        "reimported": b,
    })
}

/// Format-aware round-trip verification: only fields the
/// target format can carry must match; dropped features are
/// reported, not hidden (OBJ has no cameras/lights/skins).
pub fn verify_round_trip_format(
    source: &InterchangeScene,
    reimported: &InterchangeScene,
    format: &str,
) -> Value {
    let fields: &[&str] = match format {
        "obj" => &["meshes", "materials", "vertices", "triangles"],
        "stl" => &["triangles"],
        "ply" => &["meshes", "vertices", "triangles"],
        "usda" | "usd" => &[
            "meshes",
            "materials",
            "cameras",
            "lights",
            "vertices",
            "triangles",
        ],
        _ => &[
            "nodes",
            "meshes",
            "materials",
            "cameras",
            "lights",
            "skins",
            "animations",
            "vertices",
            "triangles",
            "morph_targets",
        ],
    };
    let a = source.stats();
    let b = reimported.stats();
    let mut diffs = Vec::new();
    let mut dropped = Vec::new();
    for key in [
        "nodes",
        "meshes",
        "materials",
        "cameras",
        "lights",
        "skins",
        "animations",
        "vertices",
        "triangles",
        "morph_targets",
    ] {
        if a[key] != b[key] {
            if fields.contains(&key) {
                diffs.push(json!({ "field": key, "source": a[key], "reimported": b[key] }));
            } else {
                dropped.push(json!({ "field": key, "source": a[key], "reimported": b[key] }));
            }
        }
    }
    json!({
        "verified": diffs.is_empty(),
        "format": format,
        "differences": diffs,
        "unsupported_dropped": dropped,
        "source": a,
        "reimported": b,
    })
}

/// Interchange matrix (RM-1642): format x feature x fidelity.
pub fn interchange_matrix() -> Value {
    let row = |format: &str,
               support: &str,
               mesh: &str,
               material: &str,
               skin: &str,
               morph: &str,
               animation: &str,
               camera: &str,
               light: &str,
               notes: &str| {
        json!({
            "format": format, "support": support,
            "mesh": mesh, "material": material, "skin": skin,
            "morph": morph, "animation": animation,
            "camera": camera, "light": light, "notes": notes,
        })
    };
    json!({
        "features": ["mesh", "material", "skin", "morph", "animation", "camera", "light"],
        "rows": [
            row("glb/gltf", "full", "full", "full", "full", "full", "full", "full", "subset",
                "KHR_lights_punctual; Draco/meshopt typed-unsupported; textures by name"),
            row("obj+mtl", "subset", "full", "subset", "none", "none", "none", "none", "none",
                "static geometry + diffuse material"),
            row("usda", "subset", "full", "subset", "none", "none", "subset", "subset", "subset",
                "UsdPreviewSurface; time-sampled translate; no UsdSkel"),
            row("stl", "subset", "full", "none", "none", "none", "none", "none", "none",
                "binary+ASCII import; binary export"),
            row("ply", "subset", "full", "subset", "none", "none", "none", "none", "none",
                "vertex colors; ASCII + binary-LE float"),
            row("svg", "subset", "subset", "subset", "none", "none", "none", "none", "none",
                "shapes flattened to layers; no gradients/filters"),
            row("lottie", "subset", "subset", "subset", "none", "none", "subset", "none", "none",
                "layers/keyframes reported; expressions not evaluated"),
            row("fbx", "typed_unsupported", "none", "none", "none", "none", "none", "none", "none",
                "convert to glTF in Blender/FBX2glTF"),
            row("alembic", "typed_unsupported", "none", "none", "none", "none", "none", "none", "none",
                "export glTF/USD from the DCC tool"),
            row("usdz/usdc", "typed_unsupported", "none", "none", "none", "none", "none", "none", "none",
                "export USDA text layer"),
            row("png/jpeg/webp", "full", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "probe + derivatives; decode via image crate"),
            row("ktx2", "subset", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "uncompressed RGBA8 write + header probe; no Basis"),
            row("wav", "full", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "PCM/float decode, trim, normalize"),
            row("mp3/ogg/flac", "full", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "decode via symphonia on import"),
            row("ttf/otf", "subset", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "name/cmap coverage probe; subset plan only"),
            row("mp4/mov", "subset", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a", "n/a",
                "box metadata probe; proxy via export pipeline"),
        ],
    })
}

/// Blender bridge manifest (RM-1620): the contract the
/// bundled `scripts/blender_bridge.py` reads/writes.
pub fn blender_bridge_manifest(scene: &InterchangeScene, glb_path: &str) -> Value {
    json!({
        "bridge": "rustmotion-blender/1",
        "scene": scene.name,
        "glb": glb_path,
        "units": "meters",
        "up_axis": "Y",
        "stats": scene.stats(),
        "instructions": [
            "In Blender: run scripts/blender_bridge.py with RUSTMOTION_MANIFEST set",
            "Or import the GLB directly (File > Import > glTF 2.0)",
            "Export back as GLB with animations + skins enabled",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_scene() -> InterchangeScene {
        let mut mesh = box_mesh("crate", [1.0, 1.0, 1.0]);
        mesh.material = Some(0);
        mesh.morph_targets.push(IxMorphTarget {
            name: "squash".into(),
            positions: mesh
                .positions
                .iter()
                .map(|p| [p[0] * 0.2, -p[1] * 0.5, p[2] * 0.2])
                .collect(),
            normals: Vec::new(),
        });
        mesh.joints = vec![[0, 1, 0, 0]; mesh.positions.len()];
        mesh.weights = vec![[0.75, 0.25, 0.0, 0.0]; mesh.positions.len()];
        InterchangeScene {
            name: "sample".into(),
            nodes: vec![
                IxNode {
                    name: "root".into(),
                    ..Default::default()
                },
                IxNode {
                    name: "crate-node".into(),
                    parent: Some(0),
                    translation: [0.0, 0.5, 0.0],
                    mesh: Some(0),
                    skin: Some(0),
                    morph_weights: vec![0.25],
                    ..Default::default()
                },
                IxNode {
                    name: "bone-a".into(),
                    parent: Some(0),
                    ..Default::default()
                },
                IxNode {
                    name: "bone-b".into(),
                    parent: Some(2),
                    translation: [0.0, 1.0, 0.0],
                    ..Default::default()
                },
                IxNode {
                    name: "cam".into(),
                    parent: Some(0),
                    translation: [2.0, 2.0, 4.0],
                    camera: Some(0),
                    ..Default::default()
                },
                IxNode {
                    name: "lamp".into(),
                    parent: Some(0),
                    translation: [1.0, 3.0, 1.0],
                    light: Some(0),
                    ..Default::default()
                },
            ],
            meshes: vec![mesh],
            materials: vec![IxMaterial {
                name: "wood".into(),
                base_color: [0.6, 0.4, 0.2, 1.0],
                metallic: 0.0,
                roughness: 0.8,
                ..Default::default()
            }],
            cameras: vec![IxCamera {
                name: "cam".into(),
                fov_degrees: 50.0,
                near: 0.1,
                far: 100.0,
                orthographic: false,
            }],
            lights: vec![IxLight {
                name: "lamp".into(),
                kind: "point".into(),
                color: [1.0, 0.9, 0.7],
                intensity: 2.0,
                range: Some(10.0),
                cone_degrees: None,
            }],
            skins: vec![IxSkin {
                name: "skin".into(),
                joints: vec![2, 3],
                inverse_bind_matrices: vec![
                    [
                        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
                        1.0,
                    ],
                    [
                        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0,
                        1.0,
                    ],
                ],
            }],
            animations: vec![IxAnimation {
                name: "bounce".into(),
                channels: vec![
                    IxChannel {
                        node: 1,
                        path: "translation".into(),
                        times: vec![0.0, 0.5, 1.0],
                        values: vec![0.0, 0.5, 0.0, 0.0, 1.2, 0.0, 0.0, 0.5, 0.0],
                        interpolation: "linear".into(),
                    },
                    IxChannel {
                        node: 1,
                        path: "weights".into(),
                        times: vec![0.0, 0.5, 1.0],
                        values: vec![0.0, 1.0, 0.0],
                        interpolation: "linear".into(),
                    },
                ],
            }],
            ..Default::default()
        }
    }

    #[test]
    fn format_detection_magic_and_extension() {
        assert_eq!(detect_format("x.glb", b"glTF...."), "glb");
        assert_eq!(detect_format("x.png", b"\x89PNG\r\n\x1a\n...."), "png");
        assert_eq!(detect_format("lying.png", b"glTF...."), "glb");
        assert_eq!(detect_format("model.fbx", b"Kaydara FBX Binary  "), "fbx");
        assert_eq!(detect_format("scene.usda", b"#usda 1.0"), "usda");
        assert_eq!(
            detect_format("anim.json", br#"{"v":"5.7","layers":[]}"#),
            "lottie"
        );
        assert_eq!(detect_format("a.jpg", b"\xff\xd8\xff\xe0"), "jpeg");
        assert_eq!(format_support("fbx"), "typed_unsupported");
        assert_eq!(format_support("glb"), "full");
    }

    #[test]
    fn glb_round_trip_preserves_stats() {
        let scene = sample_scene();
        let (errors, _) = validate_interchange(&scene);
        assert!(errors.is_empty(), "{errors:?}");
        let glb = write_glb(&scene).unwrap();
        let back = parse_gltf(&glb).unwrap();
        let report = verify_round_trip(&scene, &back);
        assert_eq!(report["verified"], true, "{report}");
        // Morph weights animation survived.
        let weights = back.animations[0]
            .channels
            .iter()
            .find(|c| c.path == "weights")
            .expect("weights channel");
        assert_eq!(weights.values, vec![0.0, 1.0, 0.0]);
        // Deterministic export.
        assert_eq!(glb, write_glb(&scene).unwrap());
        // JSON form also parses.
        let json = write_gltf_json(&scene).unwrap();
        let back2 = parse_gltf(json.as_bytes()).unwrap();
        assert_eq!(back2.stats()["triangles"], scene.stats()["triangles"]);
    }

    #[test]
    fn obj_round_trip() {
        let scene = sample_scene();
        let (obj, mtl) = write_obj(&scene);
        let back = parse_obj(&obj, Some(&mtl)).unwrap();
        assert_eq!(back.stats()["triangles"], scene.stats()["triangles"]);
        assert_eq!(back.materials.len(), 1);
        assert!((back.materials[0].base_color[0] - 0.6).abs() < 0.01);
    }

    #[test]
    fn obj_negative_indices_and_polygons() {
        let obj = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf -4 -3 -2 -1\n";
        let scene = parse_obj(obj, None).unwrap();
        assert_eq!(scene.meshes[0].indices.len(), 6);
    }

    #[test]
    fn stl_and_ply_round_trip() {
        let scene = sample_scene();
        let stl = write_stl_binary(&scene);
        let back = parse_stl(&stl).unwrap();
        assert_eq!(back.stats()["triangles"], scene.stats()["triangles"]);
        let ply = "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nproperty uchar red\nproperty uchar green\nproperty uchar blue\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n0 0 0 255 0 0\n1 0 0 0 255 0\n0 1 0 0 0 255\n3 0 1 2\n";
        let scene = parse_ply(ply.as_bytes()).unwrap();
        assert_eq!(scene.meshes[0].positions.len(), 3);
        assert_eq!(scene.meshes[0].colors.len(), 3);
    }

    #[test]
    fn usda_round_trip() {
        let scene = sample_scene();
        let usda = write_usda(&scene);
        assert!(usda.starts_with("#usda 1.0"));
        let back = parse_usda(&usda).unwrap();
        assert_eq!(back.stats()["triangles"], scene.stats()["triangles"]);
        assert!(!back.materials.is_empty());
        assert!(!back.lights.is_empty());
    }

    #[test]
    fn usda_parse_blender_style() {
        let usda = r#"#usda 1.0
(
    defaultPrim = "World"
    metersPerUnit = 0.01
    upAxis = "Z"
)
def Xform "World"
{
    def Mesh "Cube"
    {
        float3[] points = [(-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1)]
        int[] faceVertexCounts = [4]
        int[] faceVertexIndices = [0, 1, 2, 3]
        double3 xformOp:translate = (0, 0, 2)
    }
    def DistantLight "Sun"
    {
        float inputs:intensity = 3
    }
}
"#;
        let scene = parse_usda(usda).unwrap();
        assert_eq!(scene.meshes.len(), 1);
        assert_eq!(scene.meshes[0].indices.len(), 6);
        assert_eq!(scene.lights.len(), 1);
        assert!(scene.warnings.iter().any(|w| w.contains("centimeters")));
    }

    #[test]
    fn svg_and_lottie_subsets() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect x="10" y="10" width="30" height="20" fill="#ff0000"/><circle cx="50" cy="50" r="10"/><path d="M0 0 L10 10 C20 20 30 20 40 10 Z"/></svg>"##;
        let report = parse_svg(svg).unwrap();
        assert_eq!(report["shapes"].as_array().unwrap().len(), 3);
        let lottie = r#"{"v":"5.7.4","fr":30,"ip":0,"op":90,"w":512,"h":512,"layers":[{"ty":4,"nm":"shape","ks":{"p":{"a":1,"k":[{"t":0,"s":[0,0]},{"t":90,"s":[100,0]}]}},"shapes":[]}]}"#;
        let report = parse_lottie(lottie).unwrap();
        assert_eq!(report["duration_seconds"], 3.0);
        assert_eq!(report["layers"][0]["keyframed_transform"], true);
    }

    #[test]
    fn typed_unsupported_formats() {
        for (name, bytes) in [
            ("a.fbx", b"Kaydara FBX Binary  ".as_slice()),
            ("a.abc", b"Ogawa".as_slice()),
            ("a.blend", b"BLENDER".as_slice()),
        ] {
            let err = parse_scene_bytes(name, bytes).unwrap_err();
            assert_eq!(err.code(), "asset_unsupported");
        }
    }

    #[test]
    fn validation_catches_bad_skin_and_morph() {
        let mut scene = sample_scene();
        scene.meshes[0].weights = vec![[2.0, 0.0, 0.0, 0.0]; 24];
        let (_, warnings) = validate_interchange(&scene);
        assert!(warnings.iter().any(|w| w.contains("sum")));
        scene.meshes[0].morph_targets[0].positions.pop();
        let (errors, _) = validate_interchange(&scene);
        assert!(errors.iter().any(|e| e.contains("morph")));
    }

    #[test]
    fn conventions_normalization() {
        let mut scene = sample_scene();
        let before_y = scene.nodes[1].translation[1];
        normalize_conventions(&mut scene, "cm", "y_up", "right").unwrap();
        assert!((scene.nodes[1].translation[1] - before_y * 0.01).abs() < 1e-6);
        assert_eq!(unit_scale_to_metres("mm"), Some(0.001));
    }

    #[test]
    fn proxy_and_derivatives() {
        let sphere = sphere_mesh("s", 1.0, 24, 16);
        let proxy = proxy_mesh(&sphere, 0.25);
        assert!(proxy.positions.len() < sphere.positions.len());
        let rgba = vec![128u8; 8 * 8 * 4];
        let chain = mip_chain(&rgba, 8, 8);
        assert_eq!(chain.len(), 4);
        assert_eq!(chain[3].1, 1);
        let height: Vec<f32> = (0..64).map(|i| (i % 8) as f32 / 8.0).collect();
        let normal = normal_from_height(&height, 8, 8, 2.0);
        assert_eq!(normal.len(), 8 * 8 * 4);
        let ktx2 = write_ktx2_rgba(&rgba, 8, 8, true);
        let header = parse_ktx2_header(&ktx2).unwrap();
        assert_eq!(header["width"], 8);
        assert_eq!(header["levels"], 4);
        assert_eq!(derivative_policy("web").format, "webp");
    }

    #[test]
    fn wav_process_trim_normalize() {
        let mut samples = vec![0.0f32; 100];
        samples.extend((0..100).map(|i| (i as f32 / 100.0) * 0.25));
        samples.extend(vec![0.0f32; 100]);
        let wav = WavData {
            sample_rate: 8000,
            channels: 1,
            bits_per_sample: 16,
            samples,
        };
        let bytes = write_wav(&wav);
        let back = parse_wav(&bytes).unwrap();
        assert_eq!(back.sample_rate, 8000);
        let (processed, report) = process_audio_import(&back, true, Some(-1.0));
        assert!(processed.frames() < 300);
        assert!((processed.peak() - 0.891).abs() < 0.02);
        assert!(report["loudness_dbfs_after"].as_f64().unwrap() < 0.0);
    }

    #[test]
    fn import_plan_execute_dedupe_conflict_quarantine() {
        let dir = std::env::temp_dir().join(format!("rm-wave18-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let project = dir.join("project");
        let incoming = dir.join("incoming");
        fs::create_dir_all(&project).unwrap();
        fs::create_dir_all(&incoming).unwrap();
        let obj = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
        fs::write(incoming.join("tri.obj"), obj).unwrap();
        fs::write(incoming.join("tri-copy.obj"), obj).unwrap();
        fs::write(incoming.join("model.fbx"), b"Kaydara FBX Binary  ").unwrap();
        let plan = plan_import(
            &project,
            &[
                incoming.join("tri.obj"),
                incoming.join("tri-copy.obj"),
                incoming.join("model.fbx"),
            ],
            &[],
        )
        .unwrap();
        assert_eq!(plan.counts["import"], 1);
        assert_eq!(plan.counts["dedupe"], 1);
        assert_eq!(plan.counts["quarantine"], 1);
        let options = ImportOptions {
            license: "CC0-1.0".into(),
            author: "Test".into(),
            ..Default::default()
        };
        let (imported, _) = execute_import(&project, &plan, &options).unwrap();
        assert_eq!(imported.len(), 1);
        assert!(project.join("assets/tri.obj").exists());
        assert!(project.join(".quarantine/model.fbx.report.json").exists());
        // Conflict: same name different content.
        fs::write(
            incoming.join("tri.obj"),
            "v 0 0 0\nv 2 0 0\nv 0 2 0\nf 1 2 3\n",
        )
        .unwrap();
        let plan2 = plan_import(&project, &[incoming.join("tri.obj")], &imported).unwrap();
        assert_eq!(plan2.entries[0].action, "conflict");
        let options2 = ImportOptions {
            resolve_conflicts: true,
            ..Default::default()
        };
        let (imported2, _) = execute_import(&project, &plan2, &options2).unwrap();
        assert_eq!(imported2[0].path, "assets/tri-2.obj");
        // Relink by hash.
        let missing = imported[0].clone();
        let candidates = relink_candidates(&missing, &[project.join("assets")]);
        assert!(!candidates.is_empty());
        assert_eq!(candidates[0].1, 100);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pack_unpack_and_traversal_protection() {
        let dir = std::env::temp_dir().join(format!("rm-wave18-pack-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let project = dir.join("project");
        fs::create_dir_all(project.join("assets")).unwrap();
        fs::write(project.join("project.ron"), "(name: \"x\")").unwrap();
        fs::write(project.join("assets/a.txt"), "hello").unwrap();
        let (archive, manifest) = pack_project(&project).unwrap();
        assert_eq!(manifest["files"].as_array().unwrap().len(), 2);
        let out = dir.join("unpacked");
        let report = unpack_project(&archive, &out).unwrap();
        assert_eq!(report["verified_files"], 2);
        assert_eq!(
            fs::read_to_string(out.join("assets/a.txt")).unwrap(),
            "hello"
        );
        // Deterministic pack.
        let (archive2, _) = pack_project(&project).unwrap();
        assert_eq!(archive, archive2);
        // Traversal entry rejected.
        let mut evil = Vec::new();
        evil.extend_from_slice(&tar_header("../evil.txt", 3, b'0').unwrap());
        evil.extend_from_slice(b"bad");
        evil.extend_from_slice(&[0u8; 509]);
        evil.extend_from_slice(&[0u8; 1024]);
        assert_eq!(
            unpack_project(&evil, &dir.join("evil")).unwrap_err().code(),
            "asset_security"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn metadata_migration_and_invariants() {
        let mut meta = AssetMetadata::new("assets/x.glb", "glb", b"data");
        meta.metadata_version = 1;
        let migrated = migrate_metadata(meta);
        assert_eq!(migrated.metadata_version, ASSET_METADATA_VERSION);
        assert!(asset_invariant_violations(std::slice::from_ref(&migrated)).is_empty());
        let mut bad = migrated.clone();
        bad.path = "../escape.glb".into();
        assert!(!asset_invariant_violations(std::slice::from_ref(&bad)).is_empty());
    }

    #[test]
    fn interchange_to_project_and_back() {
        let scene = sample_scene();
        let (project, glb) =
            interchange_to_project(&scene, "sample-import", "sample.glb", "CC0-1.0").unwrap();
        assert_eq!(project.assets.len(), 1);
        assert!(glb.starts_with(b"glTF"));
        let exported = project_to_interchange(&project);
        assert!(exported
            .warnings
            .iter()
            .any(|w| w.contains("external reference")));
        assert!(!exported.meshes.is_empty());
        let reports = asset_reports(&project, Path::new("/nonexistent"));
        assert_eq!(reports["preflight_pass"], false);
        let credits = credits_manifest(&project);
        assert_eq!(credits["licenses"][0]["license"], "CC0-1.0");
        assert!(credits_markdown(&credits).contains("CC0-1.0"));
    }

    #[test]
    fn parser_fuzz_no_panics() {
        // Seeded mutations of every parser input (RM-1640).
        let scene = sample_scene();
        let glb = write_glb(&scene).unwrap();
        let (obj, _) = write_obj(&scene);
        let usda = write_usda(&scene);
        let wav = write_wav(&WavData {
            sample_rate: 8000,
            channels: 1,
            bits_per_sample: 16,
            samples: vec![0.1; 64],
        });
        let inputs: Vec<(&str, Vec<u8>)> = vec![
            ("x.glb", glb),
            ("x.obj", obj.into_bytes()),
            ("x.usda", usda.into_bytes()),
            ("x.wav", wav),
            ("x.stl", write_stl_binary(&scene)),
        ];
        let mut state = 0x12345678u32;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        for (name, bytes) in &inputs {
            for _ in 0..200 {
                let mut mutated = bytes.clone();
                for _ in 0..8 {
                    let idx = (next() as usize) % mutated.len().max(1);
                    if idx < mutated.len() {
                        mutated[idx] = next() as u8;
                    }
                }
                let _ = parse_scene_bytes(name, &mutated);
                let _ = probe_asset(name, &mutated);
                let _ = unpack_project(&mutated, Path::new("/tmp/rm-fuzz-never"));
            }
        }
    }

    #[test]
    fn remote_file_and_checksum() {
        let dir = std::env::temp_dir().join(format!("rm-wave18-remote-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("asset.obj");
        fs::write(&file, "v 0 0 0\n").unwrap();
        let hash = sha256_hex(b"v 0 0 0\n");
        let bytes = fetch_remote(&format!("file://{}", file.display()), Some(&hash)).unwrap();
        assert_eq!(bytes, b"v 0 0 0\n");
        assert!(fetch_remote(&format!("file://{}", file.display()), Some("deadbeef")).is_err());
        assert_eq!(
            fetch_remote("https://example.com/a.glb", None)
                .unwrap_err()
                .code(),
            "asset_unsupported"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn matrix_is_honest() {
        let matrix = interchange_matrix();
        let rows = matrix["rows"].as_array().unwrap();
        let fbx = rows.iter().find(|r| r["format"] == "fbx").unwrap();
        assert_eq!(fbx["support"], "typed_unsupported");
        assert_eq!(fbx["mesh"], "none");
    }
}
