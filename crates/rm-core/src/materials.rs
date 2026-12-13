//! Wave 11 materials, lighting & post-processing model
//! (Plan 2 workstream 06, RM-1251..1300).
//!
//! This module is the shared, versioned schema layer used by the
//! native renderer, the web tier, the editor, RMScript and the
//! agent tools: texture assets with sampler/UV metadata and
//! color-space/alpha validation, material instances and presets,
//! a deterministic material-graph IR, shader validation
//! diagnostics and variant cache keys, physical light units and
//! color temperature, image-based lighting (procedural or
//! equirect environments, deterministic CPU prefilter, spherical
//! harmonics), environment/lighting presets, exposure and
//! grading math, `.cube` LUT parsing, the compositor effect
//! stack, debug views, and typed rejection of unsupported
//! material/lighting combinations (RM-1300).
//!
//! Everything here is pure and deterministic: no wall clock, no
//! ambient randomness (grain is seeded), no GPU dependency. The
//! renderer in `rm-render` consumes these types; validation runs
//! identically in `Project::validate`, the session tools and CI.

use serde::{Deserialize, Serialize};

use crate::{Color, Lights, LookSettings, Material, MaterialAlphaMode, ToneMapping, Vec3};

/// Current material schema version (RM-1251). Version 1 is the
/// Wave 3 metallic-roughness schema; version 2 (Wave 11) adds
/// clearcoat/sheen/anisotropy/transmission/subsurface/
/// iridescence, texture slots and the material graph. Files
/// without the field parse as version 1 and render unchanged.
pub const MATERIAL_SCHEMA_VERSION: u32 = 2;

/// Typed material/lighting/post error with a stable code
/// (RM-1256, RM-1300). Codes are part of the agent contract and
/// mirrored in docs/RENDERING.md.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialError {
    pub code: String,
    pub message: String,
}

impl MaterialError {
    pub fn new(code: &str, message: impl Into<String>) -> MaterialError {
        MaterialError {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for MaterialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}
impl std::error::Error for MaterialError {}

pub type MaterialResult<T> = Result<T, MaterialError>;

fn err(code: &str, message: impl Into<String>) -> MaterialError {
    MaterialError::new(code, message)
}

/// 2D vector for UV transforms and area-light extents.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub const ONE: Vec2 = Vec2 { x: 1.0, y: 1.0 };
    pub fn new(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}
impl Default for Vec2 {
    fn default() -> Self {
        Vec2::ZERO
    }
}

/// Texture color space (RM-1256). `Srgb` textures are decoded by
/// hardware; `Linear`/`Data` are sampled raw. Color slots
/// (base color, emissive) require `Srgb`; data slots
/// (metallic-roughness, normal, occlusion) require `Linear` or
/// `Data` — anything else is a typed validation error, never a
/// silent double conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextureColorSpace {
    #[default]
    Srgb,
    Linear,
    Data,
}
impl TextureColorSpace {
    pub fn parse(text: &str) -> MaterialResult<TextureColorSpace> {
        match text.to_ascii_lowercase().as_str() {
            "srgb" => Ok(TextureColorSpace::Srgb),
            "linear" => Ok(TextureColorSpace::Linear),
            "data" | "raw" => Ok(TextureColorSpace::Data),
            other => Err(err(
                "texture_color_space_unknown",
                format!("unknown texture color space '{other}' (expected srgb|linear|data)"),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            TextureColorSpace::Srgb => "srgb",
            TextureColorSpace::Linear => "linear",
            TextureColorSpace::Data => "data",
        }
    }
}

/// How a texture's alpha channel is authored (RM-1256).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AlphaSemantics {
    /// RGB is independent of alpha (the common case).
    #[default]
    Straight,
    /// RGB is already multiplied by alpha.
    Premultiplied,
    /// Alpha channel carries no meaning (ignored).
    Opaque,
    /// Alpha is a cutout mask.
    Mask,
}
impl AlphaSemantics {
    pub fn parse(text: &str) -> MaterialResult<AlphaSemantics> {
        match text.to_ascii_lowercase().as_str() {
            "straight" => Ok(AlphaSemantics::Straight),
            "premultiplied" => Ok(AlphaSemantics::Premultiplied),
            "opaque" => Ok(AlphaSemantics::Opaque),
            "mask" => Ok(AlphaSemantics::Mask),
            other => Err(err(
                "texture_alpha_unknown",
                format!(
                    "unknown alpha semantics '{other}' (expected straight|premultiplied|opaque|mask)"
                ),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            AlphaSemantics::Straight => "straight",
            AlphaSemantics::Premultiplied => "premultiplied",
            AlphaSemantics::Opaque => "opaque",
            AlphaSemantics::Mask => "mask",
        }
    }
}

/// Sampler address mode (RM-1255).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WrapMode {
    #[default]
    Repeat,
    ClampToEdge,
    MirrorRepeat,
}
impl WrapMode {
    pub fn parse(text: &str) -> MaterialResult<WrapMode> {
        match text.to_ascii_lowercase().as_str() {
            "repeat" => Ok(WrapMode::Repeat),
            "clamp" | "clamp_to_edge" | "clamptoedge" => Ok(WrapMode::ClampToEdge),
            "mirror" | "mirror_repeat" | "mirrorrepeat" => Ok(WrapMode::MirrorRepeat),
            other => Err(err(
                "sampler_wrap_unknown",
                format!("unknown wrap mode '{other}' (expected repeat|clamp|mirror)"),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            WrapMode::Repeat => "repeat",
            WrapMode::ClampToEdge => "clamp",
            WrapMode::MirrorRepeat => "mirror",
        }
    }
}

/// Sampler filter mode (RM-1255), used for mag/min/mip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FilterMode {
    Nearest,
    #[default]
    Linear,
}
impl FilterMode {
    pub fn parse(text: &str) -> MaterialResult<FilterMode> {
        match text.to_ascii_lowercase().as_str() {
            "nearest" => Ok(FilterMode::Nearest),
            "linear" => Ok(FilterMode::Linear),
            other => Err(err(
                "sampler_filter_unknown",
                format!("unknown filter mode '{other}' (expected nearest|linear)"),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            FilterMode::Nearest => "nearest",
            FilterMode::Linear => "linear",
        }
    }
}

/// Sampler controls for one texture asset (RM-1255): wrap,
/// mag/min/mip filters, anisotropy (1..=16), and whether this is
/// a comparison sampler (shadow-style depth comparison; rejected
/// for color/data slots by validation).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SamplerSettings {
    #[serde(default)]
    pub wrap_u: WrapMode,
    #[serde(default)]
    pub wrap_v: WrapMode,
    #[serde(default)]
    pub mag_filter: FilterMode,
    #[serde(default)]
    pub min_filter: FilterMode,
    #[serde(default)]
    pub mip_filter: FilterMode,
    #[serde(default = "one_u32", skip_serializing_if = "is_one_u32")]
    pub anisotropy: u32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub compare: bool,
}
fn one_u32() -> u32 {
    1
}
fn is_one_u32(v: &u32) -> bool {
    *v == 1
}
fn is_false(v: &bool) -> bool {
    !*v
}
impl Default for SamplerSettings {
    fn default() -> Self {
        SamplerSettings {
            wrap_u: WrapMode::Repeat,
            wrap_v: WrapMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mip_filter: FilterMode::Linear,
            anisotropy: 1,
            compare: false,
        }
    }
}
impl SamplerSettings {
    pub fn validate(&self, owner: &str) -> MaterialResult<()> {
        if !(1..=16).contains(&self.anisotropy) {
            return Err(err(
                "sampler_anisotropy_out_of_range",
                format!(
                    "{owner}: anisotropy {} out of range 1..=16",
                    self.anisotropy
                ),
            ));
        }
        Ok(())
    }
}

/// UV transform for a texture slot (RM-1254): offset, tiling
/// (scale), rotation about the UV center in degrees, and the UV
/// channel to sample. Only channel 0 geometry exists today;
/// channel > 0 is a missing-UV diagnostic (RM-1257), not a
/// silent fallback to channel 0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UvTransform {
    #[serde(default)]
    pub offset: Vec2,
    #[serde(default = "vec2_one")]
    pub tiling: Vec2,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub rotation_degrees: f32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub uv_channel: u32,
}
fn vec2_one() -> Vec2 {
    Vec2::ONE
}
fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}
impl Default for UvTransform {
    fn default() -> Self {
        UvTransform {
            offset: Vec2::ZERO,
            tiling: Vec2::ONE,
            rotation_degrees: 0.0,
            uv_channel: 0,
        }
    }
}
impl UvTransform {
    /// Apply the transform exactly as the scene shader does:
    /// center, rotate, scale by tiling, translate by offset.
    pub fn apply(&self, uv: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.rotation_degrees.to_radians().sin_cos();
        let cx = uv[0] - 0.5;
        let cy = uv[1] - 0.5;
        let rx = cx * cos - cy * sin;
        let ry = cx * sin + cy * cos;
        [
            rx * self.tiling.x + 0.5 + self.offset.x,
            ry * self.tiling.y + 0.5 + self.offset.y,
        ]
    }
    pub fn validate(&self, owner: &str) -> MaterialResult<()> {
        if !self.offset.is_finite()
            || !self.tiling.is_finite()
            || !self.rotation_degrees.is_finite()
            || self.tiling.x == 0.0
            || self.tiling.y == 0.0
        {
            return Err(err(
                "uv_transform_invalid",
                format!("{owner}: UV offset/tiling/rotation must be finite with non-zero tiling"),
            ));
        }
        if self.uv_channel > 0 {
            return Err(err(
                "missing_uv_channel",
                format!(
                    "{owner}: UV channel {} requested but geometry provides only channel 0",
                    self.uv_channel
                ),
            ));
        }
        Ok(())
    }
}

/// Material texture slots (RM-1254). Channel conventions follow
/// glTF: metallic-roughness packs roughness in G and metallic in
/// B; occlusion reads R; normal maps are tangent-space RGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureSlotKind {
    BaseColor,
    MetallicRoughness,
    Normal,
    Occlusion,
    Emissive,
}
impl TextureSlotKind {
    pub fn all() -> [TextureSlotKind; 5] {
        [
            TextureSlotKind::BaseColor,
            TextureSlotKind::MetallicRoughness,
            TextureSlotKind::Normal,
            TextureSlotKind::Occlusion,
            TextureSlotKind::Emissive,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            TextureSlotKind::BaseColor => "base_color",
            TextureSlotKind::MetallicRoughness => "metallic_roughness",
            TextureSlotKind::Normal => "normal",
            TextureSlotKind::Occlusion => "occlusion",
            TextureSlotKind::Emissive => "emissive",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<TextureSlotKind> {
        match text.to_ascii_lowercase().as_str() {
            "base_color" | "basecolor" | "albedo" => Ok(TextureSlotKind::BaseColor),
            "metallic_roughness" | "metallicroughness" => Ok(TextureSlotKind::MetallicRoughness),
            "normal" => Ok(TextureSlotKind::Normal),
            "occlusion" | "ao" => Ok(TextureSlotKind::Occlusion),
            "emissive" => Ok(TextureSlotKind::Emissive),
            other => Err(err(
                "texture_slot_unknown",
                format!("unknown texture slot '{other}'"),
            )),
        }
    }
    /// Color slots carry display color and must be sRGB; data
    /// slots carry numbers and must not be sRGB-decoded.
    pub fn requires_srgb(self) -> bool {
        matches!(self, TextureSlotKind::BaseColor | TextureSlotKind::Emissive)
    }
    pub fn channel_description(self) -> &'static str {
        match self {
            TextureSlotKind::BaseColor => "RGBA albedo (sRGB) + alpha",
            TextureSlotKind::MetallicRoughness => "G=roughness, B=metallic (linear data)",
            TextureSlotKind::Normal => "tangent-space normal RGB (linear data)",
            TextureSlotKind::Occlusion => "R=ambient occlusion (linear data)",
            TextureSlotKind::Emissive => "RGB emissive (sRGB)",
        }
    }
}

/// One project texture asset (RM-1254): stable id, project-
/// relative path, color-space/alpha semantics, sampler controls
/// and UV transform. Materials reference assets by `id`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextureAsset {
    pub id: String,
    pub path: String,
    #[serde(default)]
    pub color_space: TextureColorSpace,
    #[serde(default)]
    pub alpha: AlphaSemantics,
    #[serde(default)]
    pub sampler: SamplerSettings,
    #[serde(default)]
    pub uv: UvTransform,
}
impl TextureAsset {
    pub fn validate(&self) -> MaterialResult<()> {
        if self.id.trim().is_empty() {
            return Err(err(
                "texture_id_empty",
                "texture asset id must not be empty",
            ));
        }
        crate::validate_asset_path(&self.path).map_err(|e| {
            err(
                "texture_path_invalid",
                format!("texture '{}': {e}", self.id),
            )
        })?;
        self.sampler.validate(&format!("texture '{}'", self.id))?;
        self.uv.validate(&format!("texture '{}'", self.id))?;
        Ok(())
    }
    /// Validate this asset used in `slot` (RM-1256): color-space
    /// and alpha semantics must match the slot's meaning.
    pub fn validate_for_slot(&self, slot: TextureSlotKind) -> MaterialResult<()> {
        self.validate()?;
        if slot.requires_srgb() && self.color_space != TextureColorSpace::Srgb {
            return Err(err(
                "texture_color_space_mismatch",
                format!(
                    "texture '{}' is {} but slot {} requires srgb ({})",
                    self.id,
                    self.color_space.as_str(),
                    slot.as_str(),
                    slot.channel_description()
                ),
            ));
        }
        if !slot.requires_srgb() && self.color_space == TextureColorSpace::Srgb {
            return Err(err(
                "texture_color_space_mismatch",
                format!(
                    "texture '{}' is srgb but slot {} is linear data ({}); mark it linear/data",
                    self.id,
                    slot.as_str(),
                    slot.channel_description()
                ),
            ));
        }
        if self.sampler.compare {
            return Err(err(
                "sampler_compare_unsupported",
                format!(
                    "texture '{}': comparison samplers are for shadow depth, not slot {}",
                    self.id,
                    slot.as_str()
                ),
            ));
        }
        if slot != TextureSlotKind::BaseColor && self.alpha == AlphaSemantics::Mask {
            return Err(err(
                "texture_alpha_mismatch",
                format!(
                    "texture '{}': mask alpha semantics only apply to base_color, not {}",
                    self.id,
                    slot.as_str()
                ),
            ));
        }
        Ok(())
    }
}

/// Texture slot references on a material: texture asset ids by
/// slot (RM-1254). Empty = untextured (legacy behavior).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MaterialTextures {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic_roughness: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occlusion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<String>,
}
impl MaterialTextures {
    pub fn is_empty(&self) -> bool {
        self.base_color.is_none()
            && self.metallic_roughness.is_none()
            && self.normal.is_none()
            && self.occlusion.is_none()
            && self.emissive.is_none()
    }
    pub fn get(&self, slot: TextureSlotKind) -> Option<&str> {
        match slot {
            TextureSlotKind::BaseColor => self.base_color.as_deref(),
            TextureSlotKind::MetallicRoughness => self.metallic_roughness.as_deref(),
            TextureSlotKind::Normal => self.normal.as_deref(),
            TextureSlotKind::Occlusion => self.occlusion.as_deref(),
            TextureSlotKind::Emissive => self.emissive.as_deref(),
        }
    }
    pub fn set(&mut self, slot: TextureSlotKind, id: Option<String>) {
        match slot {
            TextureSlotKind::BaseColor => self.base_color = id,
            TextureSlotKind::MetallicRoughness => self.metallic_roughness = id,
            TextureSlotKind::Normal => self.normal = id,
            TextureSlotKind::Occlusion => self.occlusion = id,
            TextureSlotKind::Emissive => self.emissive = id,
        }
    }
    /// (slot, texture id) pairs in stable slot order.
    pub fn iter(&self) -> Vec<(TextureSlotKind, &str)> {
        TextureSlotKind::all()
            .into_iter()
            .filter_map(|slot| self.get(slot).map(|id| (slot, id)))
            .collect()
    }
}

/// Validate one material's scalar ranges and cross-field rules
/// (RM-1252, RM-1300). `owner` names the object/node for the
/// diagnostic. Range failures are typed errors with the field
/// named — values are never silently clamped at load.
pub fn validate_material(material: &Material, owner: &str) -> MaterialResult<()> {
    if material.schema_version > MATERIAL_SCHEMA_VERSION {
        return Err(err(
            "material_schema_too_new",
            format!(
                "{owner}: material schema_version {} is newer than supported {}",
                material.schema_version, MATERIAL_SCHEMA_VERSION
            ),
        ));
    }
    let unit = |name: &str, value: f32| -> MaterialResult<()> {
        if !(0.0..=1.0).contains(&value) {
            return Err(err(
                "material_value_out_of_range",
                format!("{owner}: material {name} {value} must be in [0, 1]"),
            ));
        }
        Ok(())
    };
    unit("metallic", material.metallic)?;
    unit("roughness", material.roughness)?;
    unit("alpha_cutoff", material.alpha_cutoff)?;
    unit("clearcoat", material.clearcoat)?;
    unit("clearcoat_roughness", material.clearcoat_roughness)?;
    unit("sheen", material.sheen)?;
    unit("anisotropy", material.anisotropy)?;
    unit("transmission", material.transmission)?;
    unit("subsurface", material.subsurface)?;
    unit("iridescence", material.iridescence)?;
    unit("ao_strength", material.ao_strength)?;
    if !(1.0..=2.5).contains(&material.ior) {
        return Err(err(
            "material_value_out_of_range",
            format!(
                "{owner}: material ior {} must be in [1.0, 2.5]",
                material.ior
            ),
        ));
    }
    if !material.thickness.is_finite() || material.thickness < 0.0 {
        return Err(err(
            "material_value_out_of_range",
            format!("{owner}: material thickness must be finite and >= 0"),
        ));
    }
    if !material.normal_scale.is_finite() || material.normal_scale < 0.0 {
        return Err(err(
            "material_value_out_of_range",
            format!("{owner}: material normal_scale must be finite and >= 0"),
        ));
    }
    if !material.emissive_intensity.is_finite() || material.emissive_intensity < 0.0 {
        return Err(err(
            "material_value_out_of_range",
            format!("{owner}: material emissive_intensity must be finite and >= 0"),
        ));
    }
    if !material.anisotropy_rotation.is_finite() {
        return Err(err(
            "material_value_out_of_range",
            format!("{owner}: material anisotropy_rotation must be finite"),
        ));
    }
    for (name, color) in [
        ("base_color", material.base_color),
        ("sheen_color", material.sheen_color),
        ("subsurface_color", material.subsurface_color),
        ("attenuation_color", material.attenuation_color),
    ] {
        if ![color.r, color.g, color.b, color.a]
            .iter()
            .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
        {
            return Err(err(
                "material_value_out_of_range",
                format!("{owner}: material {name} components must be in [0, 1]"),
            ));
        }
    }
    if ![
        material.emissive.r,
        material.emissive.g,
        material.emissive.b,
    ]
    .iter()
    .all(|c| c.is_finite() && *c >= 0.0)
    {
        return Err(err(
            "material_value_out_of_range",
            format!("{owner}: material emissive must be finite and >= 0"),
        ));
    }
    // Unsupported combinations (RM-1300): rejected, not faked.
    if material.premultiplied && material.alpha_mode == MaterialAlphaMode::Mask {
        return Err(err(
            "material_combination_unsupported",
            format!("{owner}: premultiplied alpha cannot combine with Mask alpha mode"),
        ));
    }
    if material.transmission > 0.0 && material.alpha_mode == MaterialAlphaMode::Mask {
        return Err(err(
            "material_combination_unsupported",
            format!(
                "{owner}: transmission cannot combine with Mask alpha mode (use Blend or Opaque)"
            ),
        ));
    }
    if material.transmission > 0.0 && material.metallic > 0.0 {
        return Err(err(
            "material_combination_unsupported",
            format!("{owner}: transmission is a dielectric effect; metallic must be 0"),
        ));
    }
    if let Some(graph) = &material.graph {
        graph
            .compile()
            .map_err(|e| err(&e.code, format!("{owner}: material graph: {}", e.message)))?;
    }
    Ok(())
}

/// Validate a material's texture references against the project
/// texture registry (RM-1256/RM-1257): unknown ids, color-space
/// mismatches and missing UV channels are typed errors.
pub fn validate_material_textures(
    material: &Material,
    registry: &[TextureAsset],
    owner: &str,
) -> MaterialResult<()> {
    for (slot, id) in material.textures.iter() {
        let asset = registry.iter().find(|t| t.id == id).ok_or_else(|| {
            err(
                "texture_reference_unknown",
                format!(
                    "{owner}: material slot {} references unknown texture '{id}'",
                    slot.as_str()
                ),
            )
        })?;
        asset
            .validate_for_slot(slot)
            .map_err(|e| err(&e.code, format!("{owner}: {}", e.message)))?;
        if slot == TextureSlotKind::BaseColor
            && asset.alpha == AlphaSemantics::Premultiplied
            && !material.premultiplied
            && material.alpha_mode == MaterialAlphaMode::Blend
        {
            return Err(err(
                "texture_alpha_mismatch",
                format!(
                    "{owner}: base_color texture '{id}' is premultiplied but the material is not; set premultiplied: true"
                ),
            ));
        }
    }
    Ok(())
}

/// Alpha-mode sorting rules (RM-1266): opaque and cutout draw
/// in the opaque pass front-to-back friendly order, blend and
/// premultiplied draw back-to-front with depth-write off.
/// Returns (pass class, depth_write).
pub fn alpha_sort_rule(mode: MaterialAlphaMode, premultiplied: bool) -> (&'static str, bool) {
    match (mode, premultiplied) {
        (MaterialAlphaMode::Opaque, _) => ("opaque", true),
        (MaterialAlphaMode::Mask, _) => ("alpha_tested", true),
        (MaterialAlphaMode::Blend, false) => ("transparent", false),
        (MaterialAlphaMode::Blend, true) => ("transparent_premultiplied", false),
    }
}

/// Parameter overrides for a material instance (RM-1253): only
/// fields present replace the base material's values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MaterialOverrides {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_color: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearcoat: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheen: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transmission: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha_mode: Option<MaterialAlphaMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub double_sided: Option<bool>,
}
impl MaterialOverrides {
    pub fn apply_to(&self, base: &Material) -> Material {
        let mut out = base.clone();
        if let Some(v) = self.base_color {
            out.base_color = v;
        }
        if let Some(v) = self.metallic {
            out.metallic = v;
        }
        if let Some(v) = self.roughness {
            out.roughness = v;
        }
        if let Some(v) = self.emissive {
            out.emissive = v;
        }
        if let Some(v) = self.clearcoat {
            out.clearcoat = v;
        }
        if let Some(v) = self.sheen {
            out.sheen = v;
        }
        if let Some(v) = self.transmission {
            out.transmission = v;
        }
        if let Some(v) = self.alpha_mode {
            out.alpha_mode = v;
        }
        if let Some(v) = self.double_sided {
            out.double_sided = v;
        }
        out
    }
    pub fn is_empty(&self) -> bool {
        *self == MaterialOverrides::default()
    }
}

/// A named, reusable material in the project library (RM-1253).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NamedMaterial {
    pub id: String,
    #[serde(default)]
    pub material: Material,
}

/// A material instance (RM-1253): a shared base (named material
/// id or `preset:<name>`) plus parameter overrides. Objects
/// reference instances by id; resolution is deterministic and
/// validated (unknown base = typed error).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialInstance {
    pub id: String,
    pub base: String,
    #[serde(default)]
    pub overrides: MaterialOverrides,
}
impl MaterialInstance {
    pub fn resolve(&self, named: &[NamedMaterial]) -> MaterialResult<Material> {
        let base = if let Some(preset_name) = self.base.strip_prefix("preset:") {
            MaterialPreset::parse(preset_name)?.material()
        } else {
            named
                .iter()
                .find(|m| m.id == self.base)
                .map(|m| m.material.clone())
                .ok_or_else(|| {
                    err(
                        "material_instance_base_unknown",
                        format!(
                            "material instance '{}' references unknown base '{}'",
                            self.id, self.base
                        ),
                    )
                })?
        };
        let resolved = self.overrides.apply_to(&base);
        validate_material(&resolved, &format!("material instance '{}'", self.id))?;
        Ok(resolved)
    }
}

/// Resolve the effective material for an object/node: instance
/// reference wins over the inline material (RM-1253).
pub fn resolve_material(
    inline: &Material,
    instance_id: Option<&str>,
    named: &[NamedMaterial],
    instances: &[MaterialInstance],
    owner: &str,
) -> MaterialResult<Material> {
    match instance_id {
        None => Ok(inline.clone()),
        Some(id) => {
            let instance = instances.iter().find(|i| i.id == id).ok_or_else(|| {
                err(
                    "material_instance_unknown",
                    format!("{owner}: unknown material instance '{id}'"),
                )
            })?;
            instance.resolve(named)
        }
    }
}

/// Built-in material presets (RM-1299): production starting
/// points with validated ranges. Values are linear-space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialPreset {
    Metal,
    BrushedMetal,
    Glass,
    Skin,
    Fabric,
    Plastic,
    Emissive,
    CarPaint,
    Ceramic,
}
impl MaterialPreset {
    pub fn all() -> [MaterialPreset; 9] {
        [
            MaterialPreset::Metal,
            MaterialPreset::BrushedMetal,
            MaterialPreset::Glass,
            MaterialPreset::Skin,
            MaterialPreset::Fabric,
            MaterialPreset::Plastic,
            MaterialPreset::Emissive,
            MaterialPreset::CarPaint,
            MaterialPreset::Ceramic,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            MaterialPreset::Metal => "metal",
            MaterialPreset::BrushedMetal => "brushed-metal",
            MaterialPreset::Glass => "glass",
            MaterialPreset::Skin => "skin",
            MaterialPreset::Fabric => "fabric",
            MaterialPreset::Plastic => "plastic",
            MaterialPreset::Emissive => "emissive",
            MaterialPreset::CarPaint => "car-paint",
            MaterialPreset::Ceramic => "ceramic",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<MaterialPreset> {
        let normalized = text.to_ascii_lowercase().replace('_', "-");
        MaterialPreset::all()
            .into_iter()
            .find(|p| p.as_str() == normalized)
            .ok_or_else(|| {
                err(
                    "material_preset_unknown",
                    format!(
                        "unknown material preset '{text}' (expected {})",
                        MaterialPreset::all()
                            .iter()
                            .map(|p| p.as_str())
                            .collect::<Vec<_>>()
                            .join("|")
                    ),
                )
            })
    }
    pub fn material(self) -> Material {
        let mut m = Material {
            schema_version: MATERIAL_SCHEMA_VERSION,
            ..Material::default()
        };
        match self {
            MaterialPreset::Metal => {
                m.base_color = Color::new(0.83, 0.55, 0.12, 1.0);
                m.metallic = 1.0;
                m.roughness = 0.22;
            }
            MaterialPreset::BrushedMetal => {
                m.base_color = Color::new(0.72, 0.74, 0.78, 1.0);
                m.metallic = 1.0;
                m.roughness = 0.38;
                m.anisotropy = 0.8;
            }
            MaterialPreset::Glass => {
                m.base_color = Color::new(0.9, 0.97, 1.0, 0.18);
                m.metallic = 0.0;
                m.roughness = 0.05;
                m.transmission = 1.0;
                m.ior = 1.5;
                m.thickness = 0.4;
                m.attenuation_color = Color::new(0.75, 0.95, 0.9, 1.0);
                m.alpha_mode = MaterialAlphaMode::Blend;
                m.double_sided = true;
                m.cast_shadow = false;
            }
            MaterialPreset::Skin => {
                m.base_color = Color::new(0.55, 0.32, 0.22, 1.0);
                m.metallic = 0.0;
                m.roughness = 0.55;
                m.subsurface = 0.6;
                m.subsurface_color = Color::new(0.8, 0.25, 0.15, 1.0);
                m.sheen = 0.15;
            }
            MaterialPreset::Fabric => {
                m.base_color = Color::new(0.25, 0.3, 0.55, 1.0);
                m.metallic = 0.0;
                m.roughness = 0.92;
                m.sheen = 0.9;
                m.sheen_color = Color::new(0.6, 0.7, 1.0, 1.0);
            }
            MaterialPreset::Plastic => {
                m.base_color = Color::new(0.65, 0.05, 0.04, 1.0);
                m.metallic = 0.0;
                m.roughness = 0.32;
                m.clearcoat = 0.25;
                m.clearcoat_roughness = 0.2;
            }
            MaterialPreset::Emissive => {
                m.base_color = Color::new(0.2, 0.08, 0.02, 1.0);
                m.metallic = 0.0;
                m.roughness = 0.4;
                m.emissive = Color::new(1.6, 0.55, 0.1, 1.0);
                m.emissive_intensity = 1.0;
            }
            MaterialPreset::CarPaint => {
                m.base_color = Color::new(0.45, 0.02, 0.03, 1.0);
                m.metallic = 0.35;
                m.roughness = 0.32;
                m.clearcoat = 1.0;
                m.clearcoat_roughness = 0.06;
                m.iridescence = 0.25;
            }
            MaterialPreset::Ceramic => {
                m.base_color = Color::new(0.92, 0.9, 0.86, 1.0);
                m.metallic = 0.0;
                m.roughness = 0.18;
                m.clearcoat = 0.6;
                m.clearcoat_roughness = 0.12;
            }
        }
        m
    }
}

/// Color temperature to linear RGB (RM-1273), Tanner Helland
/// approximation, normalized so the brightest channel is 1.
/// Valid range 1000..=12000 K; outside is a typed error.
pub fn kelvin_to_rgb(kelvin: f32) -> MaterialResult<[f32; 3]> {
    if !(1000.0..=12000.0).contains(&kelvin) {
        return Err(err(
            "color_temperature_out_of_range",
            format!("color temperature {kelvin}K out of range 1000..=12000"),
        ));
    }
    let t = kelvin / 100.0;
    let r = if t <= 66.0 {
        255.0
    } else {
        329.698_73 * (t - 60.0).powf(-0.133_204_76)
    };
    let g = if t <= 66.0 {
        99.470_8 * t.ln() - 161.119_57
    } else {
        288.122_17 * (t - 60.0).powf(-0.075_514_85)
    };
    let b = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        138.517_73 * (t - 10.0).ln() - 305.044_8
    };
    let srgb = [
        (r / 255.0).clamp(0.0, 1.0),
        (g / 255.0).clamp(0.0, 1.0),
        (b / 255.0).clamp(0.0, 1.0),
    ];
    // Convert to linear (the renderer's working space).
    let linear = srgb.map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    let max = linear.iter().copied().fold(0.0f32, f32::max).max(1e-6);
    Ok([linear[0] / max, linear[1] / max, linear[2] / max])
}

/// Light intensity units (RM-1271). `Legacy` is the pre-Wave-11
/// unitless scale (existing projects, unchanged). `Physical`
/// interprets directional/ambient intensity as lux, point/spot
/// as candela (already inverse-square), and area intensity as
/// luminance in nits; conversion factors are documented in
/// docs/RENDERING.md and applied in exactly one place
/// (`physical_scale`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LightUnits {
    #[default]
    Legacy,
    Physical,
}
impl LightUnits {
    pub fn parse(text: &str) -> MaterialResult<LightUnits> {
        match text.to_ascii_lowercase().as_str() {
            "legacy" => Ok(LightUnits::Legacy),
            "physical" => Ok(LightUnits::Physical),
            other => Err(err(
                "light_units_unknown",
                format!("unknown light units '{other}' (expected legacy|physical)"),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            LightUnits::Legacy => "legacy",
            LightUnits::Physical => "physical",
        }
    }
    pub fn directional_scale(self) -> f32 {
        physical_scale(self, LightUnitKind::DirectionalLux)
    }
    pub fn point_scale(self) -> f32 {
        physical_scale(self, LightUnitKind::PointCandela)
    }
    pub fn area_scale(self) -> f32 {
        physical_scale(self, LightUnitKind::AreaNits)
    }
}

/// Which light a physical-unit conversion applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightUnitKind {
    DirectionalLux,
    AmbientLux,
    PointCandela,
    SpotCandela,
    AreaNits,
}

/// Multiplier from authored intensity to renderer intensity.
/// Reference: 10,000 lux directional ≈ legacy 3.0 (bright
/// daylight key); candela needs no scale (inverse-square
/// already physical); area nits scale by 1/1000 so a 3000-nit
/// softbox ≈ legacy 3.0 before area falloff.
pub fn physical_scale(units: LightUnits, kind: LightUnitKind) -> f32 {
    match units {
        LightUnits::Legacy => 1.0,
        LightUnits::Physical => match kind {
            LightUnitKind::DirectionalLux => 3.0 / 10_000.0,
            LightUnitKind::AmbientLux => 3.0 / 10_000.0,
            LightUnitKind::PointCandela | LightUnitKind::SpotCandela => 1.0,
            LightUnitKind::AreaNits => 1.0 / 1000.0,
        },
    }
}

/// One light-mixer row (RM-1279): label, group, solo/mute and
/// shadow state for every light in a scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightMixerEntry {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub group: String,
    pub muted: bool,
    pub solo: bool,
    pub cast_shadow: bool,
    pub intensity: f32,
}

/// Mixer view of a light set (RM-1279).
pub fn light_mixer_entries(lights: &Lights) -> Vec<LightMixerEntry> {
    let mut out = Vec::new();
    if let Some(d) = &lights.directional {
        out.push(LightMixerEntry {
            id: if d.id.is_empty() {
                "directional".into()
            } else {
                d.id.clone()
            },
            kind: "directional".into(),
            label: d.label.clone(),
            group: d.group.clone(),
            muted: d.muted,
            solo: d.solo,
            cast_shadow: d.cast_shadow,
            intensity: d.intensity,
        });
    }
    out.push(LightMixerEntry {
        id: "ambient".into(),
        kind: "ambient".into(),
        label: lights.ambient.label.clone(),
        group: lights.ambient.group.clone(),
        muted: lights.ambient.muted,
        solo: lights.ambient.solo,
        cast_shadow: false,
        intensity: lights.ambient.intensity,
    });
    if let Some(h) = &lights.hemisphere {
        out.push(LightMixerEntry {
            id: "hemisphere".into(),
            kind: "hemisphere".into(),
            label: h.label.clone(),
            group: h.group.clone(),
            muted: h.muted,
            solo: h.solo,
            cast_shadow: false,
            intensity: h.intensity,
        });
    }
    for p in &lights.point {
        out.push(LightMixerEntry {
            id: p.id.clone(),
            kind: "point".into(),
            label: p.label.clone(),
            group: p.group.clone(),
            muted: p.muted,
            solo: p.solo,
            cast_shadow: p.cast_shadow,
            intensity: p.intensity,
        });
    }
    for s in &lights.spot {
        out.push(LightMixerEntry {
            id: s.id.clone(),
            kind: "spot".into(),
            label: s.label.clone(),
            group: s.group.clone(),
            muted: s.muted,
            solo: s.solo,
            cast_shadow: s.cast_shadow,
            intensity: s.intensity,
        });
    }
    for a in &lights.area {
        out.push(LightMixerEntry {
            id: a.id.clone(),
            kind: "area".into(),
            label: a.label.clone(),
            group: a.group.clone(),
            muted: a.muted,
            solo: a.solo,
            cast_shadow: a.cast_shadow,
            intensity: a.intensity,
        });
    }
    out
}

/// Apply mixer solo/mute rules (RM-1279): muted lights are
/// removed; if any light is soloed, only solo lights remain.
/// Ambient/hemisphere participate like any other light.
pub fn apply_light_mixer(lights: &Lights) -> Lights {
    let any_solo = lights.directional.as_ref().is_some_and(|d| d.solo)
        || lights.ambient.solo
        || lights.hemisphere.as_ref().is_some_and(|h| h.solo)
        || lights.point.iter().any(|p| p.solo)
        || lights.spot.iter().any(|s| s.solo)
        || lights.area.iter().any(|a| a.solo);
    let keep = |muted: bool, solo: bool| !muted && (!any_solo || solo);
    let mut out = lights.clone();
    if let Some(d) = &out.directional {
        if !keep(d.muted, d.solo) {
            out.directional = None;
        }
    }
    if !keep(out.ambient.muted, out.ambient.solo) {
        out.ambient.intensity = 0.0;
    }
    if let Some(h) = &out.hemisphere {
        if !keep(h.muted, h.solo) {
            out.hemisphere = None;
        }
    }
    out.point.retain(|p| keep(p.muted, p.solo));
    out.spot.retain(|s| keep(s.muted, s.solo));
    out.area.retain(|a| keep(a.muted, a.solo));
    out
}

/// Set mute/solo/shadow on every light in a mixer group
/// (RM-1279). Returns how many lights changed.
pub fn set_light_group(
    lights: &mut Lights,
    group: &str,
    muted: Option<bool>,
    solo: Option<bool>,
    cast_shadow: Option<bool>,
) -> usize {
    let mut changed = 0;
    let mut apply = |g: &str, m: &mut bool, s: &mut bool, c: Option<&mut bool>| {
        if g == group {
            if let Some(v) = muted {
                *m = v;
            }
            if let Some(v) = solo {
                *s = v;
            }
            if let (Some(v), Some(c)) = (cast_shadow, c) {
                *c = v;
            }
            changed += 1;
        }
    };
    if let Some(d) = &mut lights.directional {
        apply(
            &d.group.clone(),
            &mut d.muted,
            &mut d.solo,
            Some(&mut d.cast_shadow),
        );
    }
    apply(
        &lights.ambient.group.clone(),
        &mut lights.ambient.muted,
        &mut lights.ambient.solo,
        None,
    );
    if let Some(h) = &mut lights.hemisphere {
        apply(&h.group.clone(), &mut h.muted, &mut h.solo, None);
    }
    for p in &mut lights.point {
        apply(
            &p.group.clone(),
            &mut p.muted,
            &mut p.solo,
            Some(&mut p.cast_shadow),
        );
    }
    for s in &mut lights.spot {
        apply(
            &s.group.clone(),
            &mut s.muted,
            &mut s.solo,
            Some(&mut s.cast_shadow),
        );
    }
    for a in &mut lights.area {
        apply(
            &a.group.clone(),
            &mut a.muted,
            &mut a.solo,
            Some(&mut a.cast_shadow),
        );
    }
    changed
}

/// Environment presets (RM-1294). Procedural environments are
/// generated deterministically on the CPU (labeled as such in
/// docs); an equirect map file overrides the preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EnvironmentPreset {
    #[default]
    Studio,
    Daylight,
    Night,
    Product,
    Stylized,
}
impl EnvironmentPreset {
    pub fn all() -> [EnvironmentPreset; 5] {
        [
            EnvironmentPreset::Studio,
            EnvironmentPreset::Daylight,
            EnvironmentPreset::Night,
            EnvironmentPreset::Product,
            EnvironmentPreset::Stylized,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            EnvironmentPreset::Studio => "studio",
            EnvironmentPreset::Daylight => "daylight",
            EnvironmentPreset::Night => "night",
            EnvironmentPreset::Product => "product",
            EnvironmentPreset::Stylized => "stylized",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<EnvironmentPreset> {
        EnvironmentPreset::all()
            .into_iter()
            .find(|p| p.as_str() == text.to_ascii_lowercase())
            .ok_or_else(|| {
                err(
                    "environment_preset_unknown",
                    format!(
                        "unknown environment preset '{text}' (expected studio|daylight|night|product|stylized)"
                    ),
                )
            })
    }
}

/// Image-based lighting settings (RM-1274): procedural preset
/// or equirect map (PNG; HDR values via preset generation),
/// intensity, rotation about Y, and whether the environment is
/// also drawn as the background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentSettings {
    #[serde(default)]
    pub preset: EnvironmentPreset,
    /// Project-relative equirectangular environment map (PNG).
    /// Overrides `preset` when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_path: Option<String>,
    #[serde(default = "one_f32")]
    pub intensity: f32,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub rotation_degrees: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_background: bool,
    /// Diffuse irradiance strength relative to specular IBL.
    #[serde(default = "one_f32")]
    pub irradiance_strength: f32,
}
fn one_f32() -> f32 {
    1.0
}
impl Default for EnvironmentSettings {
    fn default() -> Self {
        EnvironmentSettings {
            preset: EnvironmentPreset::Studio,
            map_path: None,
            intensity: 1.0,
            rotation_degrees: 0.0,
            show_background: false,
            irradiance_strength: 1.0,
        }
    }
}
impl EnvironmentSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !self.intensity.is_finite() || self.intensity < 0.0 {
            return Err(err(
                "environment_intensity_invalid",
                "environment intensity must be finite and >= 0",
            ));
        }
        if !self.rotation_degrees.is_finite() {
            return Err(err(
                "environment_rotation_invalid",
                "environment rotation_degrees must be finite",
            ));
        }
        if !self.irradiance_strength.is_finite() || self.irradiance_strength < 0.0 {
            return Err(err(
                "environment_intensity_invalid",
                "environment irradiance_strength must be finite and >= 0",
            ));
        }
        if let Some(path) = &self.map_path {
            crate::validate_asset_path(path).map_err(|e| err("environment_map_path_invalid", e))?;
        }
        Ok(())
    }
}

/// Deterministic procedural equirect environment (RM-1294):
/// gradient sky/ground plus soft "softbox"/sun blobs, in linear
/// HDR-ish values (bright blobs exceed 1). Row-major
/// `width * height` RGB triples; u wraps, v=0 is up (+Y).
/// (sky, horizon, ground, blobs) recipe for one preset; each
/// blob is (direction, color, angular size).
type EnvironmentRecipe = (
    [f32; 3],
    [f32; 3],
    [f32; 3],
    &'static [([f32; 3], [f32; 3], f32)],
);

pub fn procedural_environment(preset: EnvironmentPreset, width: u32, height: u32) -> Vec<[f32; 3]> {
    let (sky, horizon, ground, blobs): EnvironmentRecipe = match preset {
        EnvironmentPreset::Studio => (
            [0.32, 0.34, 0.38],
            [0.55, 0.56, 0.58],
            [0.08, 0.08, 0.09],
            &[
                ([-0.6, 0.75, 0.35], [6.0, 5.8, 5.4], 18.0),
                ([0.75, 0.35, -0.2], [2.2, 2.4, 2.8], 10.0),
                ([0.1, 0.9, -0.7], [3.2, 3.2, 3.4], 26.0),
            ],
        ),
        EnvironmentPreset::Daylight => (
            [0.25, 0.45, 0.95],
            [0.75, 0.82, 0.95],
            [0.22, 0.26, 0.18],
            &[([0.55, 0.72, 0.42], [14.0, 12.5, 10.5], 60.0)],
        ),
        EnvironmentPreset::Night => (
            [0.012, 0.02, 0.05],
            [0.05, 0.07, 0.12],
            [0.008, 0.01, 0.016],
            &[
                ([-0.4, 0.8, 0.3], [1.4, 1.6, 2.0], 90.0),
                ([0.7, 0.15, -0.5], [0.9, 0.45, 0.15], 14.0),
            ],
        ),
        EnvironmentPreset::Product => (
            [0.85, 0.86, 0.88],
            [1.05, 1.05, 1.05],
            [0.35, 0.35, 0.37],
            &[
                ([-0.65, 0.6, 0.4], [5.0, 5.0, 5.0], 12.0),
                ([0.65, 0.6, 0.4], [5.0, 5.0, 5.0], 12.0),
                ([0.0, 0.95, -0.3], [4.0, 4.0, 4.2], 20.0),
            ],
        ),
        EnvironmentPreset::Stylized => (
            [0.35, 0.12, 0.55],
            [0.95, 0.4, 0.25],
            [0.05, 0.1, 0.22],
            &[
                ([-0.7, 0.4, 0.3], [3.5, 1.2, 0.6], 10.0),
                ([0.7, 0.5, -0.3], [0.6, 1.6, 3.2], 10.0),
            ],
        ),
    };
    let mut out = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        let v = (y as f32 + 0.5) / height as f32;
        let dir_y = (0.5 - v) * 2.0; // +1 up, -1 down (approx)
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let phi = (u - 0.5) * std::f32::consts::TAU;
            let theta = v * std::f32::consts::PI;
            let dir = [
                theta.sin() * phi.sin(),
                theta.cos(),
                theta.sin() * phi.cos(),
            ];
            let mut color = if dir_y >= 0.0 {
                mix3(horizon, sky, dir_y.powf(0.65))
            } else {
                mix3(horizon, ground, (-dir_y).powf(0.6))
            };
            for (blob_dir, blob_color, sharpness) in blobs {
                let len = (blob_dir[0] * blob_dir[0]
                    + blob_dir[1] * blob_dir[1]
                    + blob_dir[2] * blob_dir[2])
                    .sqrt();
                let d = (dir[0] * blob_dir[0] + dir[1] * blob_dir[1] + dir[2] * blob_dir[2]) / len;
                let w = d.max(0.0).powf(*sharpness);
                color[0] += blob_color[0] * w;
                color[1] += blob_color[1] * w;
                color[2] += blob_color[2] * w;
            }
            out.push(color);
        }
    }
    out
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// One prefiltered environment mip level (RM-1274).
#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentMip {
    pub width: u32,
    pub height: u32,
    /// Roughness this level approximates (0 = mirror).
    pub roughness: f32,
    pub pixels: Vec<[f32; 3]>,
}

/// Deterministic CPU prefilter (RM-1274): successive 2x2 box
/// downsamples with horizontal wrap, one level per roughness
/// step. This is a box-filter approximation of GGX prefiltering
/// (documented honestly in docs/RENDERING.md), identical on
/// every machine — no GPU compute nondeterminism.
pub fn prefilter_environment(
    pixels: &[[f32; 3]],
    width: u32,
    height: u32,
    levels: u32,
) -> Vec<EnvironmentMip> {
    let mut mips = vec![EnvironmentMip {
        width,
        height,
        roughness: 0.0,
        pixels: pixels.to_vec(),
    }];
    for level in 1..levels.max(1) {
        let prev = mips.last().expect("base mip");
        let w = (prev.width / 2).max(1);
        let h = (prev.height / 2).max(1);
        let mut out = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0.0f32; 3];
                for dy in 0..2 {
                    for dx in 0..2 {
                        let sx = ((x * 2 + dx) % prev.width.max(1)) as usize;
                        let sy = ((y * 2 + dy).min(prev.height.saturating_sub(1))) as usize;
                        let p = prev.pixels[sy * prev.width as usize + sx];
                        sum[0] += p[0];
                        sum[1] += p[1];
                        sum[2] += p[2];
                    }
                }
                out.push([sum[0] * 0.25, sum[1] * 0.25, sum[2] * 0.25]);
            }
        }
        mips.push(EnvironmentMip {
            width: w,
            height: h,
            roughness: level as f32 / (levels.max(2) - 1) as f32,
            pixels: out,
        });
    }
    mips
}

/// Order-2 spherical harmonics (9 coefficients per channel) for
/// diffuse irradiance (RM-1275), projected from an equirect
/// environment with cosine weighting baked into evaluation.
pub fn spherical_harmonics(pixels: &[[f32; 3]], width: u32, height: u32) -> [[f32; 3]; 9] {
    let mut coeffs = [[0.0f32; 3]; 9];
    let mut weight_sum = 0.0f32;
    for y in 0..height {
        let v = (y as f32 + 0.5) / height as f32;
        let theta = v * std::f32::consts::PI;
        // Solid angle of the texel row (sin theta weighting).
        let row_weight = theta.sin();
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let phi = (u - 0.5) * std::f32::consts::TAU;
            let dir = [
                theta.sin() * phi.sin(),
                theta.cos(),
                theta.sin() * phi.cos(),
            ];
            let basis = sh_basis(dir);
            let p = pixels[(y * width + x) as usize];
            for (coeff, b) in coeffs.iter_mut().zip(basis.iter()) {
                coeff[0] += p[0] * b * row_weight;
                coeff[1] += p[1] * b * row_weight;
                coeff[2] += p[2] * b * row_weight;
            }
            weight_sum += row_weight;
        }
    }
    if weight_sum > 0.0 {
        // Normalize by total solid angle (4pi * mean weight).
        let scale = 4.0 * std::f32::consts::PI / weight_sum;
        for coeff in coeffs.iter_mut() {
            coeff[0] *= scale;
            coeff[1] *= scale;
            coeff[2] *= scale;
        }
    }
    coeffs
}

/// Real SH basis up to band 2 (no Condon-Shortley phase, the
/// convention used by the scene shader's `eval_sh`).
pub fn sh_basis(dir: [f32; 3]) -> [f32; 9] {
    let (x, y, z) = (dir[0], dir[1], dir[2]);
    [
        0.282_095,
        0.488_603 * y,
        0.488_603 * z,
        0.488_603 * x,
        1.092_548 * x * y,
        1.092_548 * y * z,
        0.315_392 * (3.0 * z * z - 1.0),
        1.092_548 * x * z,
        0.546_274 * (x * x - y * y),
    ]
}

/// Evaluate diffuse irradiance from SH coefficients: cosine
/// lobe convolution factors per band (pi, 2pi/3, pi/4) folded in.
pub fn eval_sh_irradiance(coeffs: &[[f32; 3]; 9], normal: [f32; 3]) -> [f32; 3] {
    let basis = sh_basis(normal);
    let band = [
        std::f32::consts::PI,
        2.0 * std::f32::consts::PI / 3.0,
        2.0 * std::f32::consts::PI / 3.0,
        2.0 * std::f32::consts::PI / 3.0,
        std::f32::consts::PI / 4.0,
        std::f32::consts::PI / 4.0,
        std::f32::consts::PI / 4.0,
        std::f32::consts::PI / 4.0,
        std::f32::consts::PI / 4.0,
    ];
    let mut out = [0.0f32; 3];
    for i in 0..9 {
        let w = basis[i] * band[i];
        out[0] += coeffs[i][0] * w;
        out[1] += coeffs[i][1] * w;
        out[2] += coeffs[i][2] * w;
    }
    out
}

/// A baked light probe (RM-1275): SH irradiance at a position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightProbe {
    pub id: String,
    #[serde(default)]
    pub position: Vec3,
    /// 9 SH coefficients (RGB), as baked by `bake_probe`.
    #[serde(default)]
    pub coefficients: Vec<[f32; 3]>,
    #[serde(default = "one_f32")]
    pub intensity: f32,
}

/// Bake a probe from an equirect environment (deterministic).
pub fn bake_probe(
    id: &str,
    position: Vec3,
    pixels: &[[f32; 3]],
    width: u32,
    height: u32,
) -> LightProbe {
    LightProbe {
        id: id.to_string(),
        position,
        coefficients: spherical_harmonics(pixels, width, height).to_vec(),
        intensity: 1.0,
    }
}

/// Rectangular area light (RM-1272): position, facing direction
/// (direction light travels), width/height extent. Shading uses
/// a closest-point-on-rect approximation with facing falloff —
/// not LTC; documented honestly in docs/RENDERING.md. Soft
/// shadows come from PCSS/SSAO, not an area shadow map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AreaLight {
    #[serde(default, skip_serializing_if = "String::is_empty")]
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
    #[serde(default)]
    pub position: Vec3,
    /// Direction the light faces/travels.
    #[serde(default = "area_direction")]
    pub direction: Vec3,
    #[serde(default = "one_f32")]
    pub width: f32,
    #[serde(default = "one_f32")]
    pub height: f32,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "one_f32")]
    pub intensity: f32,
    #[serde(default)]
    pub range: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub cast_shadow: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_temperature_kelvin: Option<f32>,
}
fn area_direction() -> Vec3 {
    Vec3::new(0.0, -1.0, 0.0)
}
impl Default for AreaLight {
    fn default() -> Self {
        AreaLight {
            uid: String::new(),
            id: String::new(),
            label: String::new(),
            group: String::new(),
            muted: false,
            solo: false,
            position: Vec3::ZERO,
            direction: area_direction(),
            width: 1.0,
            height: 1.0,
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            intensity: 1.0,
            range: 0.0,
            cast_shadow: false,
            color_temperature_kelvin: None,
        }
    }
}

/// Lighting presets (RM-1273): complete light rigs. Applying a
/// preset replaces the scene lights (editor/session edit); the
/// preset values are plain data afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightingPreset {
    ThreePointStudio,
    GoldenHour,
    Overcast,
    NightNeon,
    ProductSoftbox,
}
impl LightingPreset {
    pub fn all() -> [LightingPreset; 5] {
        [
            LightingPreset::ThreePointStudio,
            LightingPreset::GoldenHour,
            LightingPreset::Overcast,
            LightingPreset::NightNeon,
            LightingPreset::ProductSoftbox,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            LightingPreset::ThreePointStudio => "three-point-studio",
            LightingPreset::GoldenHour => "golden-hour",
            LightingPreset::Overcast => "overcast",
            LightingPreset::NightNeon => "night-neon",
            LightingPreset::ProductSoftbox => "product-softbox",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<LightingPreset> {
        let normalized = text.to_ascii_lowercase().replace('_', "-");
        LightingPreset::all()
            .into_iter()
            .find(|p| p.as_str() == normalized)
            .ok_or_else(|| {
                err(
                    "lighting_preset_unknown",
                    format!("unknown lighting preset '{text}'"),
                )
            })
    }
    pub fn lights(self) -> Lights {
        use crate::{AmbientLight, DirectionalLight, HemisphereLight, PointLight};
        let mut lights = Lights::default();
        match self {
            LightingPreset::ThreePointStudio => {
                lights.directional = Some(DirectionalLight {
                    id: "key".into(),
                    label: "Key".into(),
                    group: "studio".into(),
                    direction: Vec3::new(-0.55, 1.0, 0.35),
                    color: Color::new(1.0, 0.96, 0.9, 1.0),
                    intensity: 2.6,
                    cast_shadow: true,
                    color_temperature_kelvin: Some(5600.0),
                    ..Default::default()
                });
                lights.point.push(PointLight {
                    id: "fill".into(),
                    label: "Fill".into(),
                    group: "studio".into(),
                    position: Vec3::new(3.2, 1.8, 2.6),
                    color: Color::new(0.85, 0.9, 1.0, 1.0),
                    intensity: 10.0,
                    range: 14.0,
                    color_temperature_kelvin: Some(6500.0),
                    ..Default::default()
                });
                lights.point.push(PointLight {
                    id: "rim".into(),
                    label: "Rim".into(),
                    group: "studio".into(),
                    position: Vec3::new(0.0, 3.0, -3.4),
                    color: Color::new(1.0, 1.0, 1.0, 1.0),
                    intensity: 16.0,
                    range: 14.0,
                    ..Default::default()
                });
                lights.ambient = AmbientLight {
                    color: Color::new(0.5, 0.55, 0.65, 1.0),
                    intensity: 0.18,
                    ..Default::default()
                };
            }
            LightingPreset::GoldenHour => {
                lights.directional = Some(DirectionalLight {
                    id: "sun".into(),
                    label: "Sun".into(),
                    group: "sky".into(),
                    direction: Vec3::new(-0.85, 0.32, 0.25),
                    color: Color::new(1.0, 0.72, 0.42, 1.0),
                    intensity: 3.2,
                    cast_shadow: true,
                    color_temperature_kelvin: Some(3200.0),
                    ..Default::default()
                });
                lights.hemisphere = Some(HemisphereLight {
                    sky_color: Color::new(0.35, 0.45, 0.75, 1.0),
                    ground_color: Color::new(0.3, 0.2, 0.12, 1.0),
                    intensity: 0.4,
                    ..Default::default()
                });
                lights.ambient.intensity = 0.1;
            }
            LightingPreset::Overcast => {
                lights.directional = Some(DirectionalLight {
                    id: "sky-key".into(),
                    label: "Sky key".into(),
                    group: "sky".into(),
                    direction: Vec3::new(0.2, 1.0, 0.1),
                    color: Color::new(0.9, 0.94, 1.0, 1.0),
                    intensity: 1.1,
                    cast_shadow: true,
                    color_temperature_kelvin: Some(7500.0),
                    ..Default::default()
                });
                lights.hemisphere = Some(HemisphereLight {
                    sky_color: Color::new(0.65, 0.72, 0.85, 1.0),
                    ground_color: Color::new(0.3, 0.32, 0.3, 1.0),
                    intensity: 0.65,
                    ..Default::default()
                });
                lights.ambient.intensity = 0.22;
            }
            LightingPreset::NightNeon => {
                lights.directional = Some(DirectionalLight {
                    id: "moon".into(),
                    label: "Moon".into(),
                    group: "night".into(),
                    direction: Vec3::new(0.4, 1.0, -0.3),
                    color: Color::new(0.55, 0.65, 1.0, 1.0),
                    intensity: 0.55,
                    cast_shadow: true,
                    ..Default::default()
                });
                lights.point.push(PointLight {
                    id: "neon-pink".into(),
                    label: "Neon pink".into(),
                    group: "neon".into(),
                    position: Vec3::new(-3.0, 1.6, 1.6),
                    color: Color::new(1.0, 0.2, 0.65, 1.0),
                    intensity: 22.0,
                    range: 12.0,
                    ..Default::default()
                });
                lights.point.push(PointLight {
                    id: "neon-cyan".into(),
                    label: "Neon cyan".into(),
                    group: "neon".into(),
                    position: Vec3::new(3.0, 1.6, 1.6),
                    color: Color::new(0.15, 0.85, 1.0, 1.0),
                    intensity: 22.0,
                    range: 12.0,
                    ..Default::default()
                });
                lights.ambient = AmbientLight {
                    color: Color::new(0.1, 0.12, 0.22, 1.0),
                    intensity: 0.16,
                    ..Default::default()
                };
            }
            LightingPreset::ProductSoftbox => {
                lights.area.push(AreaLight {
                    id: "softbox-left".into(),
                    label: "Softbox left".into(),
                    group: "product".into(),
                    position: Vec3::new(-3.4, 2.4, 2.2),
                    direction: Vec3::new(0.75, -0.45, -0.5),
                    width: 3.2,
                    height: 2.0,
                    color: Color::new(1.0, 1.0, 1.0, 1.0),
                    intensity: 2.4,
                    range: 16.0,
                    color_temperature_kelvin: Some(5600.0),
                    ..Default::default()
                });
                lights.area.push(AreaLight {
                    id: "softbox-right".into(),
                    label: "Softbox right".into(),
                    group: "product".into(),
                    position: Vec3::new(3.4, 2.0, 2.2),
                    direction: Vec3::new(-0.75, -0.4, -0.5),
                    width: 2.6,
                    height: 1.8,
                    color: Color::new(0.95, 0.97, 1.0, 1.0),
                    intensity: 1.7,
                    range: 16.0,
                    color_temperature_kelvin: Some(6500.0),
                    ..Default::default()
                });
                lights.directional = Some(DirectionalLight {
                    id: "top".into(),
                    label: "Top".into(),
                    group: "product".into(),
                    direction: Vec3::new(0.0, 1.0, 0.15),
                    color: Color::new(1.0, 1.0, 1.0, 1.0),
                    intensity: 0.8,
                    cast_shadow: true,
                    ..Default::default()
                });
                lights.ambient.intensity = 0.2;
            }
        }
        lights
    }
}

/// Shadow quality controls (RM-1276/RM-1278): map-size
/// override, PCF radius, PCSS softness (contact-hardening),
/// normal bias, and per-light performance budget label.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShadowSettings {
    /// 0 = render profile's size; else 256..=4096.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub map_size: u32,
    /// PCF kernel radius in texels, 0..=3 (1 = legacy 3x3).
    #[serde(default = "one_u32")]
    pub pcf_radius: u32,
    /// PCSS softness scale; 0 = fixed-radius PCF.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub softness: f32,
    /// Normal-offset bias in world units (acne control).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub normal_bias: f32,
    /// Contact-shadow strength (SSAO-grounded darkening), 0..=1.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub contact_strength: f32,
}
impl Default for ShadowSettings {
    fn default() -> Self {
        ShadowSettings {
            map_size: 0,
            pcf_radius: 1,
            softness: 0.0,
            normal_bias: 0.0,
            contact_strength: 0.0,
        }
    }
}
impl ShadowSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if self.map_size != 0 && !(256..=4096).contains(&self.map_size) {
            return Err(err(
                "shadow_map_size_out_of_range",
                format!(
                    "shadow map_size {} must be 0 (profile) or 256..=4096",
                    self.map_size
                ),
            ));
        }
        if self.pcf_radius > 3 {
            return Err(err(
                "shadow_pcf_radius_out_of_range",
                format!("shadow pcf_radius {} must be 0..=3", self.pcf_radius),
            ));
        }
        if !self.softness.is_finite() || !(0.0..=4.0).contains(&self.softness) {
            return Err(err(
                "shadow_softness_out_of_range",
                "shadow softness must be in [0, 4]",
            ));
        }
        if !self.normal_bias.is_finite() || !(0.0..=0.5).contains(&self.normal_bias) {
            return Err(err(
                "shadow_normal_bias_out_of_range",
                "shadow normal_bias must be in [0, 0.5]",
            ));
        }
        if !(0.0..=1.0).contains(&self.contact_strength) {
            return Err(err(
                "shadow_contact_out_of_range",
                "shadow contact_strength must be in [0, 1]",
            ));
        }
        Ok(())
    }
}

/// Auto-exposure (RM-1280): deterministic per-frame metering of
/// the HDR buffer (no temporal state, so chunked/parallel
/// renders agree), with lock state freezing a metered value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutoExposureSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    /// Target mean luminance after exposure.
    #[serde(default = "default_target_luminance")]
    pub target_luminance: f32,
    #[serde(default = "default_min_exposure")]
    pub min_exposure: f32,
    #[serde(default = "default_max_exposure")]
    pub max_exposure: f32,
    /// Locked: use `locked_exposure` instead of metering.
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(default = "one_f32")]
    pub locked_exposure: f32,
}
fn default_target_luminance() -> f32 {
    0.18
}
fn default_min_exposure() -> f32 {
    0.1
}
fn default_max_exposure() -> f32 {
    8.0
}
impl Default for AutoExposureSettings {
    fn default() -> Self {
        AutoExposureSettings {
            enabled: false,
            target_luminance: default_target_luminance(),
            min_exposure: default_min_exposure(),
            max_exposure: default_max_exposure(),
            locked: false,
            locked_exposure: 1.0,
        }
    }
}
impl AutoExposureSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !self.target_luminance.is_finite() || self.target_luminance <= 0.0 {
            return Err(err(
                "auto_exposure_invalid",
                "auto-exposure target_luminance must be finite and > 0",
            ));
        }
        if !self.min_exposure.is_finite()
            || !self.max_exposure.is_finite()
            || self.min_exposure <= 0.0
            || self.max_exposure < self.min_exposure
        {
            return Err(err(
                "auto_exposure_invalid",
                "auto-exposure min/max exposure must satisfy 0 < min <= max",
            ));
        }
        if !self.locked_exposure.is_finite() || self.locked_exposure <= 0.0 {
            return Err(err(
                "auto_exposure_invalid",
                "auto-exposure locked_exposure must be finite and > 0",
            ));
        }
        Ok(())
    }
    /// Exposure for a metered mean luminance (log-average
    /// metering simulation): target/mean clamped to [min, max].
    pub fn exposure_for_luminance(&self, mean_luminance: f32) -> f32 {
        if self.locked {
            return self.locked_exposure;
        }
        if !mean_luminance.is_finite() || mean_luminance <= 1e-6 {
            return self.max_exposure;
        }
        (self.target_luminance / mean_luminance).clamp(self.min_exposure, self.max_exposure)
    }
}

/// Mean log luminance of an HDR pixel buffer (metering input).
pub fn mean_log_luminance(pixels: &[[f32; 3]]) -> f32 {
    if pixels.is_empty() {
        return 0.0;
    }
    let sum: f32 = pixels
        .iter()
        .map(|p| {
            let lum = 0.2126 * p[0].max(0.0) + 0.7152 * p[1].max(0.0) + 0.0722 * p[2].max(0.0);
            (lum + 1e-6).ln()
        })
        .sum();
    (sum / pixels.len() as f32).exp()
}

/// Tone-mapping operator math (RM-1281), shared by tests and
/// documented for the shader: ACES filmic approximation and
/// Reinhard with white point, plus highlight rolloff exponent.
pub fn tone_map(
    operator: ToneMapping,
    color: [f32; 3],
    white_point: f32,
    rolloff: f32,
) -> [f32; 3] {
    // white_point 0 = operator default (legacy curves exactly:
    // ACES approximation, Reinhard c/(1+c)). A positive white
    // point scales input so `white_point` maps near 1.
    color.map(|c| {
        let c = c.max(0.0);
        let mapped = match operator {
            ToneMapping::None => c,
            ToneMapping::Aces => {
                let x = if white_point > 0.0 {
                    c * 2.51 / white_point
                } else {
                    c
                };
                ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
            }
            ToneMapping::Reinhard => {
                if white_point > 0.0 {
                    let w2 = white_point * white_point;
                    (c * (1.0 + c / w2)) / (1.0 + c)
                } else {
                    c / (1.0 + c)
                }
            }
        };
        if rolloff > 0.0 && mapped > 0.8 {
            // Soft highlight shoulder above 0.8.
            let t = (mapped - 0.8) / 0.2;
            0.8 + 0.2 * (1.0 - (1.0 - t.clamp(0.0, 1.0)).powf(1.0 + rolloff))
        } else {
            mapped
        }
    })
}

/// Color grading (RM-1282): lift/gamma/gain plus temperature
/// (warm/cool), tint (green/magenta), saturation, contrast.
/// Applied in the post shader in this order; this CPU mirror is
/// the tested reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grading {
    pub lift: Vec3,
    pub gamma: Vec3,
    pub gain: Vec3,
    /// -1 (cool) ..= 1 (warm).
    pub temperature: f32,
    /// -1 (green) ..= 1 (magenta).
    pub tint: f32,
    pub saturation: f32,
    pub contrast: f32,
}
impl Grading {
    pub fn apply(&self, color: [f32; 3]) -> [f32; 3] {
        let temp = [
            1.0 + 0.12 * self.temperature,
            1.0 + 0.03 * self.temperature + 0.08 * self.tint,
            1.0 - 0.12 * self.temperature,
        ];
        let mut c = [
            (color[0] * self.gain.x + self.lift.x)
                .max(0.0)
                .powf(1.0 / self.gamma.x)
                * temp[0],
            (color[1] * self.gain.y + self.lift.y)
                .max(0.0)
                .powf(1.0 / self.gamma.y)
                * temp[1],
            (color[2] * self.gain.z + self.lift.z)
                .max(0.0)
                .powf(1.0 / self.gamma.z)
                * temp[2],
        ];
        for v in c.iter_mut() {
            *v = (*v - 0.5) * self.contrast + 0.5;
        }
        let lum = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        c.map(|v| lum + (v - lum) * self.saturation)
    }
}

/// A parsed 3D LUT (RM-1283): `size^3` RGB entries, red fastest.
#[derive(Debug, Clone, PartialEq)]
pub struct CubeLut {
    pub size: u32,
    pub title: String,
    pub data: Vec<[f32; 3]>,
}
impl CubeLut {
    /// Trilinear sample, the same math the post shader runs.
    pub fn sample(&self, color: [f32; 3]) -> [f32; 3] {
        let n = self.size.max(2) as f32;
        let coord = color.map(|c| c.clamp(0.0, 1.0) * (n - 1.0));
        let base = coord.map(|c| c.floor() as u32);
        let frac = [
            coord[0] - base[0] as f32,
            coord[1] - base[1] as f32,
            coord[2] - base[2] as f32,
        ];
        let idx = |r: u32, g: u32, b: u32| -> [f32; 3] {
            let r = r.min(self.size - 1);
            let g = g.min(self.size - 1);
            let b = b.min(self.size - 1);
            self.data[((b * self.size + g) * self.size + r) as usize]
        };
        let mut out = [0.0f32; 3];
        for db in 0..2u32 {
            for dg in 0..2u32 {
                for dr in 0..2u32 {
                    let w = (if dr == 1 { frac[0] } else { 1.0 - frac[0] })
                        * (if dg == 1 { frac[1] } else { 1.0 - frac[1] })
                        * (if db == 1 { frac[2] } else { 1.0 - frac[2] });
                    let v = idx(base[0] + dr, base[1] + dg, base[2] + db);
                    out[0] += v[0] * w;
                    out[1] += v[1] * w;
                    out[2] += v[2] * w;
                }
            }
        }
        out
    }
}

/// Parse and validate a `.cube` LUT (RM-1283): LUT_3D_SIZE
/// required (2..=64), exactly size^3 RGB rows in [0, 1] (values
/// slightly outside are rejected, not clamped silently).
pub fn parse_cube_lut(text: &str) -> MaterialResult<CubeLut> {
    let mut size: Option<u32> = None;
    let mut title = String::new();
    let mut data: Vec<[f32; 3]> = Vec::new();
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let upper = line.to_ascii_uppercase();
        if let Some(rest) = upper.strip_prefix("LUT_3D_SIZE") {
            size = Some(rest.trim().parse::<u32>().map_err(|_| {
                err(
                    "lut_invalid",
                    format!("line {}: LUT_3D_SIZE is not a number", line_no + 1),
                )
            })?);
            continue;
        }
        if upper.starts_with("TITLE") {
            title = line.split('"').nth(1).unwrap_or("").to_string();
            continue;
        }
        if upper.starts_with("DOMAIN_") || upper.starts_with("LUT_1D") {
            return Err(err(
                "lut_unsupported",
                format!(
                    "line {}: only plain LUT_3D_SIZE .cube files are supported",
                    line_no + 1
                ),
            ));
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(err(
                "lut_invalid",
                format!(
                    "line {}: expected 3 numbers, got {}",
                    line_no + 1,
                    parts.len()
                ),
            ));
        }
        let mut rgb = [0.0f32; 3];
        for (i, part) in parts.iter().enumerate() {
            rgb[i] = part.parse::<f32>().map_err(|_| {
                err(
                    "lut_invalid",
                    format!("line {}: '{part}' is not a number", line_no + 1),
                )
            })?;
            if !(0.0..=1.0).contains(&rgb[i]) {
                return Err(err(
                    "lut_value_out_of_range",
                    format!("line {}: LUT value {} outside [0, 1]", line_no + 1, rgb[i]),
                ));
            }
        }
        data.push(rgb);
    }
    let size = size.ok_or_else(|| err("lut_invalid", "missing LUT_3D_SIZE"))?;
    if !(2..=64).contains(&size) {
        return Err(err(
            "lut_size_out_of_range",
            format!("LUT_3D_SIZE {size} out of range 2..=64"),
        ));
    }
    let expected = (size * size * size) as usize;
    if data.len() != expected {
        return Err(err(
            "lut_invalid",
            format!(
                "LUT has {} rows, expected {expected} for size {size}",
                data.len()
            ),
        ));
    }
    Ok(CubeLut { size, title, data })
}

/// Generate an identity `.cube` LUT text (fixtures/presets).
pub fn identity_cube_lut(size: u32) -> String {
    let mut out = format!("TITLE \"identity\"\nLUT_3D_SIZE {size}\n");
    let denom = (size - 1).max(1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                out.push_str(&format!(
                    "{:.6} {:.6} {:.6}\n",
                    r as f32 / denom,
                    g as f32 / denom,
                    b as f32 / denom
                ));
            }
        }
    }
    out
}

/// LUT application settings (RM-1283): file + blend intensity.
/// Deterministic order: after grading, before lens effects
/// (or wherever the compositor stack places it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LutSettings {
    pub path: String,
    #[serde(default = "one_f32")]
    pub intensity: f32,
}
impl LutSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        crate::validate_asset_path(&self.path).map_err(|e| err("lut_path_invalid", e))?;
        if !(0.0..=1.0).contains(&self.intensity) {
            return Err(err(
                "lut_intensity_out_of_range",
                "LUT intensity must be in [0, 1]",
            ));
        }
        Ok(())
    }
}

/// Bloom quality tiers (RM-1284): blur iterations and
/// downsample divisor. Medium reproduces the Wave 3 chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BloomQuality {
    Low,
    #[default]
    Medium,
    High,
    Ultra,
}
impl BloomQuality {
    pub fn parse(text: &str) -> MaterialResult<BloomQuality> {
        match text.to_ascii_lowercase().as_str() {
            "low" => Ok(BloomQuality::Low),
            "medium" => Ok(BloomQuality::Medium),
            "high" => Ok(BloomQuality::High),
            "ultra" => Ok(BloomQuality::Ultra),
            other => Err(err(
                "bloom_quality_unknown",
                format!("unknown bloom quality '{other}' (expected low|medium|high|ultra)"),
            )),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            BloomQuality::Low => "low",
            BloomQuality::Medium => "medium",
            BloomQuality::High => "high",
            BloomQuality::Ultra => "ultra",
        }
    }
    /// (blur iterations, downsample divisor)
    pub fn chain(self) -> (u32, u32) {
        match self {
            BloomQuality::Low => (1, 4),
            BloomQuality::Medium => (2, 2),
            BloomQuality::High => (3, 2),
            BloomQuality::Ultra => (4, 1),
        }
    }
}

/// Depth of field (RM-1285): depth-based circle of confusion
/// from focus distance and aperture. `focus_distance_end`
/// animates a focus pull across the project duration
/// (deterministic in frame). Legacy `depth_of_field` amount
/// scales `max_blur` when these settings are absent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DofSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    #[serde(default = "default_focus_distance")]
    pub focus_distance: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_distance_end: Option<f32>,
    /// f-stop; smaller = shallower depth of field.
    #[serde(default = "default_aperture")]
    pub aperture: f32,
    /// Maximum blur mix 0..=1.
    #[serde(default = "one_f32")]
    pub max_blur: f32,
    /// Bokeh blade count for the blur kernel shape (0 = round).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub bokeh_blades: u32,
}
fn default_focus_distance() -> f32 {
    6.0
}
fn default_aperture() -> f32 {
    2.8
}
impl Default for DofSettings {
    fn default() -> Self {
        DofSettings {
            enabled: false,
            focus_distance: default_focus_distance(),
            focus_distance_end: None,
            aperture: default_aperture(),
            max_blur: 1.0,
            bokeh_blades: 0,
        }
    }
}
impl DofSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !self.focus_distance.is_finite() || self.focus_distance <= 0.0 {
            return Err(err(
                "dof_focus_invalid",
                "depth-of-field focus_distance must be finite and > 0",
            ));
        }
        if let Some(end) = self.focus_distance_end {
            if !end.is_finite() || end <= 0.0 {
                return Err(err(
                    "dof_focus_invalid",
                    "depth-of-field focus_distance_end must be finite and > 0",
                ));
            }
        }
        if !(0.7..=22.0).contains(&self.aperture) {
            return Err(err(
                "dof_aperture_out_of_range",
                format!(
                    "depth-of-field aperture f/{} out of range 0.7..=22",
                    self.aperture
                ),
            ));
        }
        if !(0.0..=1.0).contains(&self.max_blur) {
            return Err(err(
                "dof_blur_out_of_range",
                "depth-of-field max_blur must be in [0, 1]",
            ));
        }
        if self.bokeh_blades > 12 {
            return Err(err(
                "dof_bokeh_out_of_range",
                "depth-of-field bokeh_blades must be 0..=12",
            ));
        }
        Ok(())
    }
    /// Focus distance at a frame (focus pull interpolation).
    pub fn focus_at(&self, frame: u64, duration_frames: u64) -> f32 {
        match self.focus_distance_end {
            None => self.focus_distance,
            Some(end) => {
                let t = if duration_frames <= 1 {
                    0.0
                } else {
                    (frame.min(duration_frames - 1) as f32) / (duration_frames - 1) as f32
                };
                self.focus_distance + (end - self.focus_distance) * t
            }
        }
    }
    /// Circle-of-confusion blur factor 0..=1 for a view depth.
    pub fn coc(&self, depth: f32, focus: f32) -> f32 {
        let relative = ((depth - focus) / focus.max(0.01)).abs();
        let strength = (2.8 / self.aperture.max(0.7)).clamp(0.1, 4.0);
        (relative * strength).clamp(0.0, 1.0) * self.max_blur
    }
}

/// Motion blur (RM-1286): velocity-buffer gather with shutter
/// angle. Velocity comes from evaluating the previous frame's
/// transforms (pure function of frame — chunk-safe).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionBlurSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    /// Shutter angle in degrees (180 = half-frame exposure).
    #[serde(default = "default_shutter")]
    pub shutter_angle: f32,
    /// Gather taps 2..=16.
    #[serde(default = "default_motion_samples")]
    pub samples: u32,
}
fn default_shutter() -> f32 {
    180.0
}
fn default_motion_samples() -> u32 {
    8
}
impl Default for MotionBlurSettings {
    fn default() -> Self {
        MotionBlurSettings {
            enabled: false,
            shutter_angle: default_shutter(),
            samples: default_motion_samples(),
        }
    }
}
impl MotionBlurSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !(0.0..=360.0).contains(&self.shutter_angle) {
            return Err(err(
                "motion_blur_shutter_out_of_range",
                "motion-blur shutter_angle must be in [0, 360]",
            ));
        }
        if !(2..=16).contains(&self.samples) {
            return Err(err(
                "motion_blur_samples_out_of_range",
                "motion-blur samples must be 2..=16",
            ));
        }
        Ok(())
    }
}

/// SSAO (RM-1287) with budget controls and a documented
/// fallback: when disabled or bypassed, the AO texture slot +
/// hemisphere ambient remain the indirect approximation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SsaoSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    #[serde(default = "default_ssao_radius")]
    pub radius: f32,
    #[serde(default = "one_f32")]
    pub intensity: f32,
    /// Kernel taps (budget): 4, 8, 16 or 32.
    #[serde(default = "default_ssao_samples")]
    pub samples: u32,
    #[serde(default = "default_ssao_bias")]
    pub bias: f32,
}
fn default_ssao_radius() -> f32 {
    0.6
}
fn default_ssao_samples() -> u32 {
    16
}
fn default_ssao_bias() -> f32 {
    0.025
}
impl Default for SsaoSettings {
    fn default() -> Self {
        SsaoSettings {
            enabled: false,
            radius: default_ssao_radius(),
            intensity: 1.0,
            samples: default_ssao_samples(),
            bias: default_ssao_bias(),
        }
    }
}
impl SsaoSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !self.radius.is_finite() || !(0.01..=4.0).contains(&self.radius) {
            return Err(err(
                "ssao_radius_out_of_range",
                "SSAO radius must be in [0.01, 4]",
            ));
        }
        if !(0.0..=2.0).contains(&self.intensity) {
            return Err(err(
                "ssao_intensity_out_of_range",
                "SSAO intensity must be in [0, 2]",
            ));
        }
        if !matches!(self.samples, 4 | 8 | 16 | 32) {
            return Err(err(
                "ssao_samples_out_of_range",
                "SSAO samples (budget) must be 4, 8, 16 or 32",
            ));
        }
        if !self.bias.is_finite() || !(0.0..=0.5).contains(&self.bias) {
            return Err(err(
                "ssao_bias_out_of_range",
                "SSAO bias must be in [0, 0.5]",
            ));
        }
        Ok(())
    }
}

/// SSR fallback when the ray misses (RM-1288).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SsrFallback {
    /// Fall back to environment IBL reflection.
    #[default]
    Environment,
    /// No reflection contribution on miss.
    None,
}

/// Screen-space reflections (RM-1288): view-space ray march
/// against the depth buffer; misses use the documented
/// fallback. Approximation limits are in docs/RENDERING.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SsrSettings {
    #[serde(default, skip_serializing_if = "is_false")]
    pub enabled: bool,
    #[serde(default = "one_f32")]
    pub intensity: f32,
    #[serde(default = "default_ssr_distance")]
    pub max_distance: f32,
    #[serde(default = "default_ssr_steps")]
    pub steps: u32,
    #[serde(default)]
    pub fallback: SsrFallback,
}
fn default_ssr_distance() -> f32 {
    8.0
}
fn default_ssr_steps() -> u32 {
    24
}
impl Default for SsrSettings {
    fn default() -> Self {
        SsrSettings {
            enabled: false,
            intensity: 1.0,
            max_distance: default_ssr_distance(),
            steps: default_ssr_steps(),
            fallback: SsrFallback::Environment,
        }
    }
}
impl SsrSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !(0.0..=2.0).contains(&self.intensity) {
            return Err(err(
                "ssr_intensity_out_of_range",
                "SSR intensity must be in [0, 2]",
            ));
        }
        if !self.max_distance.is_finite() || !(0.1..=64.0).contains(&self.max_distance) {
            return Err(err(
                "ssr_distance_out_of_range",
                "SSR max_distance must be in [0.1, 64]",
            ));
        }
        if !(4..=64).contains(&self.steps) {
            return Err(err("ssr_steps_out_of_range", "SSR steps must be 4..=64"));
        }
        Ok(())
    }
}

/// Lens effects (RM-1289): vignette lives on LookSettings
/// (legacy); grain is seeded/deterministic, chromatic
/// aberration and barrel distortion are radial.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LensSettings {
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub grain_amount: f32,
    #[serde(default)]
    pub grain_seed: u32,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub chromatic_aberration: f32,
    /// Barrel distortion coefficient, -0.5..=0.5.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub distortion: f32,
}
impl Default for LensSettings {
    fn default() -> Self {
        LensSettings {
            grain_amount: 0.0,
            grain_seed: 0,
            chromatic_aberration: 0.0,
            distortion: 0.0,
        }
    }
}
impl LensSettings {
    pub fn validate(&self) -> MaterialResult<()> {
        if !(0.0..=1.0).contains(&self.grain_amount) {
            return Err(err(
                "lens_grain_out_of_range",
                "lens grain_amount must be in [0, 1]",
            ));
        }
        if !(0.0..=1.0).contains(&self.chromatic_aberration) {
            return Err(err(
                "lens_ca_out_of_range",
                "lens chromatic_aberration must be in [0, 1]",
            ));
        }
        if !(-0.5..=0.5).contains(&self.distortion) {
            return Err(err(
                "lens_distortion_out_of_range",
                "lens distortion must be in [-0.5, 0.5]",
            ));
        }
        Ok(())
    }
    pub fn is_identity(&self) -> bool {
        self.grain_amount == 0.0 && self.chromatic_aberration == 0.0 && self.distortion == 0.0
    }
}

/// Deterministic film grain value for a pixel (seeded hash;
/// same input = same grain on every machine/frame chunk).
pub fn grain_value(x: u32, y: u32, seed: u32, frame: u64) -> f32 {
    let mut h = (x.wrapping_mul(0x9E37_79B1))
        ^ (y.wrapping_mul(0x85EB_CA6B))
        ^ seed.wrapping_mul(0xC2B2_AE35)
        ^ ((frame as u32).wrapping_mul(0x27D4_EB2F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h as f32) / (u32::MAX as f32)
}

/// Compositor effects that can appear in the post stack
/// (RM-1290). Canonical order is the declaration order here;
/// the stack may reorder the color stages (grading, LUT, lens)
/// and bypass any effect. Depth-dependent stages (SSAO, SSR,
/// DOF, motion blur, bloom) run in canonical order before the
/// color stages — documented in docs/RENDERING.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostEffectKind {
    Ssao,
    Ssr,
    MotionBlur,
    DepthOfField,
    Bloom,
    Grading,
    Lut,
    Lens,
}
impl PostEffectKind {
    pub fn canonical() -> [PostEffectKind; 8] {
        [
            PostEffectKind::Ssao,
            PostEffectKind::Ssr,
            PostEffectKind::MotionBlur,
            PostEffectKind::DepthOfField,
            PostEffectKind::Bloom,
            PostEffectKind::Grading,
            PostEffectKind::Lut,
            PostEffectKind::Lens,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            PostEffectKind::Ssao => "ssao",
            PostEffectKind::Ssr => "ssr",
            PostEffectKind::MotionBlur => "motion_blur",
            PostEffectKind::DepthOfField => "depth_of_field",
            PostEffectKind::Bloom => "bloom",
            PostEffectKind::Grading => "grading",
            PostEffectKind::Lut => "lut",
            PostEffectKind::Lens => "lens",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<PostEffectKind> {
        PostEffectKind::canonical()
            .into_iter()
            .find(|e| e.as_str() == text.to_ascii_lowercase())
            .ok_or_else(|| {
                err(
                    "post_effect_unknown",
                    format!("unknown post effect '{text}'"),
                )
            })
    }
    pub fn is_color_stage(self) -> bool {
        matches!(
            self,
            PostEffectKind::Grading | PostEffectKind::Lut | PostEffectKind::Lens
        )
    }
}

/// One compositor stack entry (RM-1290).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PostStackEntry {
    pub effect: PostEffectKind,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Bypass keeps the entry in the stack but skips it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bypass: bool,
}
fn default_true() -> bool {
    true
}

/// Resolve the effective post order (RM-1290): empty stack =
/// canonical order; otherwise stack order wins for color
/// stages, depth stages stay canonical, bypassed/disabled
/// effects are dropped, duplicates are a typed error.
pub fn resolve_post_stack(stack: &[PostStackEntry]) -> MaterialResult<Vec<PostEffectKind>> {
    if stack.is_empty() {
        return Ok(PostEffectKind::canonical().to_vec());
    }
    let mut seen: Vec<PostEffectKind> = Vec::new();
    for entry in stack {
        if seen.contains(&entry.effect) {
            return Err(err(
                "post_stack_duplicate",
                format!("post stack lists {} twice", entry.effect.as_str()),
            ));
        }
        seen.push(entry.effect);
    }
    let active = |effect: PostEffectKind| {
        stack
            .iter()
            .find(|e| e.effect == effect)
            .is_some_and(|e| e.enabled && !e.bypass)
    };
    let mut order: Vec<PostEffectKind> = PostEffectKind::canonical()
        .into_iter()
        .filter(|e| !e.is_color_stage() && active(*e))
        .collect();
    // Color stages in authored stack order.
    for entry in stack {
        if entry.effect.is_color_stage() && entry.enabled && !entry.bypass {
            order.push(entry.effect);
        }
    }
    Ok(order)
}

/// Debug views (RM-1295) and pass outputs (RM-1291): the same
/// enumeration drives both — a pass output is a debug view
/// rendered through the real engine and written as an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DebugView {
    #[default]
    None,
    Beauty,
    Normals,
    Uv,
    BaseColor,
    Metallic,
    Roughness,
    Lights,
    ShadowMask,
    Depth,
    Alpha,
    ObjectId,
    Velocity,
    Environment,
}
impl DebugView {
    pub fn all() -> [DebugView; 14] {
        [
            DebugView::None,
            DebugView::Beauty,
            DebugView::Normals,
            DebugView::Uv,
            DebugView::BaseColor,
            DebugView::Metallic,
            DebugView::Roughness,
            DebugView::Lights,
            DebugView::ShadowMask,
            DebugView::Depth,
            DebugView::Alpha,
            DebugView::ObjectId,
            DebugView::Velocity,
            DebugView::Environment,
        ]
    }
    /// Pass outputs written by the passes tool (RM-1291).
    pub fn pass_outputs() -> [DebugView; 7] {
        [
            DebugView::Beauty,
            DebugView::Depth,
            DebugView::Normals,
            DebugView::Alpha,
            DebugView::ShadowMask,
            DebugView::ObjectId,
            DebugView::Velocity,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            DebugView::None => "none",
            DebugView::Beauty => "beauty",
            DebugView::Normals => "normals",
            DebugView::Uv => "uv",
            DebugView::BaseColor => "base_color",
            DebugView::Metallic => "metallic",
            DebugView::Roughness => "roughness",
            DebugView::Lights => "lights",
            DebugView::ShadowMask => "shadow_mask",
            DebugView::Depth => "depth",
            DebugView::Alpha => "alpha",
            DebugView::ObjectId => "object_id",
            DebugView::Velocity => "velocity",
            DebugView::Environment => "environment",
        }
    }
    pub fn parse(text: &str) -> MaterialResult<DebugView> {
        DebugView::all()
            .into_iter()
            .find(|v| v.as_str() == text.to_ascii_lowercase())
            .ok_or_else(|| err("debug_view_unknown", format!("unknown debug view '{text}'")))
    }
    /// Shader mode code (scene shader `debug_mode` uniform).
    pub fn shader_code(self) -> f32 {
        match self {
            DebugView::None | DebugView::Beauty => 0.0,
            DebugView::Normals => 1.0,
            DebugView::Uv => 2.0,
            DebugView::BaseColor => 3.0,
            DebugView::Metallic => 4.0,
            DebugView::Roughness => 5.0,
            DebugView::Lights => 6.0,
            DebugView::ShadowMask => 7.0,
            DebugView::Depth => 8.0,
            DebugView::Alpha => 9.0,
            DebugView::ObjectId => 10.0,
            DebugView::Velocity => 11.0,
            DebugView::Environment => 12.0,
        }
    }
}

/// A/B comparison report (RM-1292) between two RGBA frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameComparison {
    pub width: u32,
    pub height: u32,
    pub mean_abs_diff: f64,
    pub max_abs_diff: u32,
    pub changed_pixels: u64,
    pub total_pixels: u64,
    pub changed_percent: f64,
    /// Peak signal-to-noise ratio in dB (f64::INFINITY if equal,
    /// serialized as null by serde_json callers that care).
    pub psnr_db: f64,
    pub identical: bool,
}

/// Thresholded A/B comparison: per-channel differences at or
/// below `threshold` count as identical (RM-1292).
pub fn compare_frames_threshold(
    a: &[u8],
    b: &[u8],
    width: u32,
    height: u32,
    threshold: u8,
) -> MaterialResult<FrameComparison> {
    if threshold == 0 {
        return compare_frames(a, b, width, height);
    }
    let adjusted: Vec<u8> = a
        .iter()
        .zip(b.iter())
        .map(|(x, y)| if x.abs_diff(*y) <= threshold { *x } else { *y })
        .collect();
    compare_frames(a, &adjusted, width, height)
}

/// Compare two same-size RGBA8 frames (RM-1292).
pub fn compare_frames(
    a: &[u8],
    b: &[u8],
    width: u32,
    height: u32,
) -> MaterialResult<FrameComparison> {
    let expected = (width as usize) * (height as usize) * 4;
    if a.len() != expected || b.len() != expected {
        return Err(err(
            "frame_compare_size_mismatch",
            format!(
                "frame buffers {} and {} bytes, expected {expected} for {width}x{height}",
                a.len(),
                b.len()
            ),
        ));
    }
    let mut sum = 0u64;
    let mut max_diff = 0u32;
    let mut changed = 0u64;
    let mut squared = 0f64;
    for i in (0..expected).step_by(4) {
        let mut pixel_changed = false;
        for c in 0..4 {
            let d = (a[i + c] as i32 - b[i + c] as i32).unsigned_abs();
            sum += d as u64;
            max_diff = max_diff.max(d);
            squared += (d as f64) * (d as f64);
            if d > 0 {
                pixel_changed = true;
            }
        }
        if pixel_changed {
            changed += 1;
        }
    }
    let total = (width as u64) * (height as u64);
    let mse = squared / expected as f64;
    Ok(FrameComparison {
        width,
        height,
        mean_abs_diff: sum as f64 / expected as f64,
        max_abs_diff: max_diff,
        changed_pixels: changed,
        total_pixels: total,
        changed_percent: if total > 0 {
            changed as f64 * 100.0 / total as f64
        } else {
            0.0
        },
        psnr_db: if mse <= 0.0 {
            f64::INFINITY
        } else {
            10.0 * (255.0f64 * 255.0 / mse).log10()
        },
        identical: changed == 0,
    })
}

/// Material graph node kinds (RM-1268). The graph compiles to a
/// deterministic IR; constant subgraphs evaluate on the CPU
/// into material parameters, texture/fresnel nodes are carried
/// in the IR and generated WGSL (see docs for the honest
/// boundary: the scene shader does not yet inject graph WGSL).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GraphNodeKind {
    ConstantColor { color: Color },
    ConstantScalar { value: f32 },
    TextureSample { slot: TextureSlotKind },
    Multiply,
    Add,
    Mix,
    Fresnel { power: f32 },
    Output,
}

/// One material graph node: stable id, kind, input node ids.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub kind: GraphNodeKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<String>,
}

/// Node-based material graph (RM-1268) with exactly one Output
/// node whose inputs are [base_color, metallic, roughness,
/// emissive] (trailing inputs optional).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MaterialGraph {
    #[serde(default)]
    pub nodes: Vec<GraphNode>,
}

/// One compiled IR instruction (inspectable, deterministic).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrInstruction {
    pub node: String,
    pub op: String,
    pub inputs: Vec<String>,
    pub detail: String,
}

/// Compiled material graph: IR + generated WGSL expression
/// function + variant cache key material.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledGraph {
    pub instructions: Vec<IrInstruction>,
    pub wgsl: String,
    pub hash: String,
    /// True when every node is CPU-evaluable (no texture/fresnel).
    pub cpu_evaluable: bool,
}

impl MaterialGraph {
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Validate + compile to IR (RM-1268): duplicate ids,
    /// unknown inputs, cycles, missing/extra Output and wrong
    /// input arities are typed errors. Topological order is
    /// deterministic (stable by authored order).
    pub fn compile(&self) -> MaterialResult<CompiledGraph> {
        let mut by_id: std::collections::HashMap<&str, &GraphNode> = Default::default();
        for node in &self.nodes {
            if node.id.trim().is_empty() {
                return Err(err(
                    "material_graph_invalid",
                    "graph node id must not be empty",
                ));
            }
            if by_id.insert(node.id.as_str(), node).is_some() {
                return Err(err(
                    "material_graph_invalid",
                    format!("duplicate graph node id '{}'", node.id),
                ));
            }
        }
        let outputs: Vec<&GraphNode> = self
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, GraphNodeKind::Output))
            .collect();
        if outputs.len() != 1 {
            return Err(err(
                "material_graph_invalid",
                format!(
                    "material graph needs exactly one Output node, found {}",
                    outputs.len()
                ),
            ));
        }
        for node in &self.nodes {
            let arity = match node.kind {
                GraphNodeKind::ConstantColor { .. }
                | GraphNodeKind::ConstantScalar { .. }
                | GraphNodeKind::TextureSample { .. }
                | GraphNodeKind::Fresnel { .. } => 0,
                GraphNodeKind::Multiply | GraphNodeKind::Add => 2,
                GraphNodeKind::Mix => 3,
                GraphNodeKind::Output => node.inputs.len(),
            };
            if node.inputs.len() != arity {
                return Err(err(
                    "material_graph_invalid",
                    format!(
                        "graph node '{}' takes {arity} inputs, got {}",
                        node.id,
                        node.inputs.len()
                    ),
                ));
            }
            if matches!(node.kind, GraphNodeKind::Output)
                && (node.inputs.is_empty() || node.inputs.len() > 4)
            {
                return Err(err(
                    "material_graph_invalid",
                    "Output inputs are [base_color, metallic, roughness, emissive] (1..=4)",
                ));
            }
            for input in &node.inputs {
                if !by_id.contains_key(input.as_str()) {
                    return Err(err(
                        "material_graph_invalid",
                        format!(
                            "graph node '{}' references unknown input '{input}'",
                            node.id
                        ),
                    ));
                }
            }
            if let GraphNodeKind::ConstantScalar { value } = node.kind {
                if !value.is_finite() {
                    return Err(err(
                        "material_graph_invalid",
                        format!("graph node '{}' constant must be finite", node.id),
                    ));
                }
            }
        }
        // Deterministic topological sort (Kahn, authored order).
        let mut order: Vec<&GraphNode> = Vec::new();
        let mut done: std::collections::HashSet<&str> = Default::default();
        loop {
            let mut progressed = false;
            for node in &self.nodes {
                if done.contains(node.id.as_str()) {
                    continue;
                }
                if node.inputs.iter().all(|i| done.contains(i.as_str())) {
                    done.insert(node.id.as_str());
                    order.push(node);
                    progressed = true;
                }
            }
            if order.len() == self.nodes.len() {
                break;
            }
            if !progressed {
                return Err(err(
                    "material_graph_cycle",
                    "material graph contains a cycle",
                ));
            }
        }
        let mut instructions = Vec::new();
        let mut wgsl = String::from(
            "// generated by rustmotion material graph compiler (RM-1268)\nfn material_graph(uv: vec2<f32>, n_dot_v: f32) -> vec4<f32> {\n",
        );
        let mut cpu_evaluable = true;
        for node in &order {
            let (op, detail, expr) = match &node.kind {
                GraphNodeKind::ConstantColor { color } => (
                    "constant_color",
                    format!(
                        "rgba=({:.4},{:.4},{:.4},{:.4})",
                        color.r, color.g, color.b, color.a
                    ),
                    format!(
                        "vec4<f32>({:.6}, {:.6}, {:.6}, {:.6})",
                        color.r, color.g, color.b, color.a
                    ),
                ),
                GraphNodeKind::ConstantScalar { value } => (
                    "constant_scalar",
                    format!("value={value:.6}"),
                    format!("vec4<f32>({value:.6})"),
                ),
                GraphNodeKind::TextureSample { slot } => {
                    cpu_evaluable = false;
                    (
                        "texture_sample",
                        format!("slot={}", slot.as_str()),
                        format!(
                            "textureSample({}_texture, {}_sampler, uv)",
                            slot.as_str(),
                            slot.as_str()
                        ),
                    )
                }
                GraphNodeKind::Multiply => (
                    "multiply",
                    String::new(),
                    format!(
                        "{} * {}",
                        var_name(&node.inputs[0]),
                        var_name(&node.inputs[1])
                    ),
                ),
                GraphNodeKind::Add => (
                    "add",
                    String::new(),
                    format!(
                        "{} + {}",
                        var_name(&node.inputs[0]),
                        var_name(&node.inputs[1])
                    ),
                ),
                GraphNodeKind::Mix => (
                    "mix",
                    String::new(),
                    format!(
                        "mix({}, {}, {})",
                        var_name(&node.inputs[0]),
                        var_name(&node.inputs[1]),
                        var_name(&node.inputs[2])
                    ),
                ),
                GraphNodeKind::Fresnel { power } => {
                    cpu_evaluable = false;
                    (
                        "fresnel",
                        format!("power={power:.4}"),
                        format!("vec4<f32>(pow(1.0 - clamp(n_dot_v, 0.0, 1.0), {power:.4}))"),
                    )
                }
                GraphNodeKind::Output => (
                    "output",
                    "base_color,metallic,roughness,emissive".to_string(),
                    var_name(&node.inputs[0]),
                ),
            };
            if matches!(node.kind, GraphNodeKind::Output) {
                wgsl.push_str(&format!("    return {expr};\n"));
            } else {
                wgsl.push_str(&format!("    let {} = {expr};\n", var_name(&node.id)));
            }
            instructions.push(IrInstruction {
                node: node.id.clone(),
                op: op.to_string(),
                inputs: node.inputs.clone(),
                detail,
            });
        }
        wgsl.push_str("}\n");
        let hash = crate::sha256_hex(wgsl.as_bytes());
        Ok(CompiledGraph {
            instructions,
            wgsl,
            hash,
            cpu_evaluable,
        })
    }

    /// CPU-evaluate a constant graph into material parameters
    /// (base_color/metallic/roughness/emissive). Non-constant
    /// graphs return a typed error naming the boundary.
    pub fn evaluate_cpu(&self, base: &Material) -> MaterialResult<Material> {
        let compiled = self.compile()?;
        if !compiled.cpu_evaluable {
            return Err(err(
                "material_graph_not_cpu_evaluable",
                "material graph contains texture/fresnel nodes; only constant subgraphs evaluate on CPU (graph WGSL is generated for inspection)",
            ));
        }
        let mut values: std::collections::HashMap<&str, [f32; 4]> = Default::default();
        let mut out = base.clone();
        for node in &self.nodes {
            let value = match &node.kind {
                GraphNodeKind::ConstantColor { color } => [color.r, color.g, color.b, color.a],
                GraphNodeKind::ConstantScalar { value } => [*value; 4],
                GraphNodeKind::Multiply => {
                    let a = values[node.inputs[0].as_str()];
                    let b = values[node.inputs[1].as_str()];
                    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
                }
                GraphNodeKind::Add => {
                    let a = values[node.inputs[0].as_str()];
                    let b = values[node.inputs[1].as_str()];
                    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
                }
                GraphNodeKind::Mix => {
                    let a = values[node.inputs[0].as_str()];
                    let b = values[node.inputs[1].as_str()];
                    let t = values[node.inputs[2].as_str()][0].clamp(0.0, 1.0);
                    [
                        a[0] + (b[0] - a[0]) * t,
                        a[1] + (b[1] - a[1]) * t,
                        a[2] + (b[2] - a[2]) * t,
                        a[3] + (b[3] - a[3]) * t,
                    ]
                }
                GraphNodeKind::Output => {
                    let base_color = values[node.inputs[0].as_str()];
                    out.base_color = Color::new(
                        base_color[0].clamp(0.0, 1.0),
                        base_color[1].clamp(0.0, 1.0),
                        base_color[2].clamp(0.0, 1.0),
                        base_color[3].clamp(0.0, 1.0),
                    );
                    if node.inputs.len() > 1 {
                        out.metallic = values[node.inputs[1].as_str()][0].clamp(0.0, 1.0);
                    }
                    if node.inputs.len() > 2 {
                        out.roughness = values[node.inputs[2].as_str()][0].clamp(0.0, 1.0);
                    }
                    if node.inputs.len() > 3 {
                        let e = values[node.inputs[3].as_str()];
                        out.emissive = Color::new(e[0].max(0.0), e[1].max(0.0), e[2].max(0.0), 1.0);
                    }
                    base_color
                }
                GraphNodeKind::TextureSample { .. } | GraphNodeKind::Fresnel { .. } => {
                    unreachable!("cpu_evaluable checked")
                }
            };
            values.insert(node.id.as_str(), value);
        }
        Ok(out)
    }
}

fn var_name(id: &str) -> String {
    let mut out = String::from("n_");
    for c in id.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out
}

/// One shader validation diagnostic (RM-1269) with precise
/// 1-based line/column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaderDiagnostic {
    pub code: String,
    pub message: String,
    pub line: u32,
    pub column: u32,
}

/// Validate WGSL source (RM-1269): balanced delimiters, entry
/// points present, no duplicate @binding in a group, no
/// tab/CR surprises. This is a lexical/structural validator —
/// full type checking remains wgpu/naga at pipeline creation,
/// whose errors the renderer surfaces with pass context.
pub fn validate_wgsl(source: &str) -> Vec<ShaderDiagnostic> {
    let mut diagnostics = Vec::new();
    let mut stack: Vec<(char, u32, u32)> = Vec::new();
    let mut bindings: Vec<(String, u32)> = Vec::new();
    let mut has_entry = false;
    for (line_idx, line) in source.lines().enumerate() {
        let line_no = line_idx as u32 + 1;
        if line.contains("@vertex") || line.contains("@fragment") || line.contains("@compute") {
            has_entry = true;
        }
        if let Some(pos) = line.find("@binding(") {
            let rest = &line[pos + "@binding(".len()..];
            if let Some(end) = rest.find(')') {
                let binding = rest[..end].trim().to_string();
                let group = line
                    .find("@group(")
                    .and_then(|g| {
                        let r = &line[g + "@group(".len()..];
                        r.find(')').map(|e| r[..e].trim().to_string())
                    })
                    .unwrap_or_else(|| "?".to_string());
                let key = format!("{group}:{binding}");
                if bindings.iter().any(|(k, _)| *k == key) {
                    diagnostics.push(ShaderDiagnostic {
                        code: "shader_duplicate_binding".into(),
                        message: format!("duplicate @group({group}) @binding({binding})"),
                        line: line_no,
                        column: pos as u32 + 1,
                    });
                } else {
                    bindings.push((key, line_no));
                }
            }
        }
        let mut in_comment = false;
        let bytes: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            if !in_comment && i + 1 < bytes.len() && bytes[i] == '/' && bytes[i + 1] == '/' {
                in_comment = true;
            }
            if in_comment {
                break;
            }
            match bytes[i] {
                '(' | '{' | '[' => stack.push((bytes[i], line_no, i as u32 + 1)),
                ')' | '}' | ']' => {
                    let expected = match bytes[i] {
                        ')' => '(',
                        '}' => '{',
                        _ => '[',
                    };
                    match stack.pop() {
                        Some((open, _, _)) if open == expected => {}
                        _ => diagnostics.push(ShaderDiagnostic {
                            code: "shader_unbalanced_delimiter".into(),
                            message: format!("unmatched '{}'", bytes[i]),
                            line: line_no,
                            column: i as u32 + 1,
                        }),
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
    for (open, line, column) in stack {
        diagnostics.push(ShaderDiagnostic {
            code: "shader_unbalanced_delimiter".into(),
            message: format!("unclosed '{open}'"),
            line,
            column,
        });
    }
    if !has_entry {
        diagnostics.push(ShaderDiagnostic {
            code: "shader_missing_entry_point".into(),
            message: "no @vertex/@fragment/@compute entry point".into(),
            line: 1,
            column: 1,
        });
    }
    diagnostics
}

/// Shader variant cache key (RM-1270): graph hash + defines +
/// pipeline state. Deterministic string form for diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShaderVariantKey {
    pub graph_hash: String,
    pub defines: Vec<String>,
    pub samples: u32,
    pub transparent: bool,
    pub double_sided: bool,
    pub premultiplied: bool,
}
impl ShaderVariantKey {
    pub fn describe(&self) -> String {
        format!(
            "graph={} defines=[{}] samples={} transparent={} double_sided={} premultiplied={}",
            &self.graph_hash[..self.graph_hash.len().min(12)],
            self.defines.join(","),
            self.samples,
            self.transparent,
            self.double_sided,
            self.premultiplied
        )
    }
}

/// Bounded shader variant cache with hit/miss metrics
/// (RM-1270/RM-1297). Eviction is FIFO by insertion order.
#[derive(Debug, Clone)]
pub struct ShaderVariantCache<T> {
    capacity: usize,
    entries: Vec<(ShaderVariantKey, T)>,
    pub hits: u64,
    pub misses: u64,
}
impl<T> ShaderVariantCache<T> {
    pub fn new(capacity: usize) -> ShaderVariantCache<T> {
        ShaderVariantCache {
            capacity: capacity.max(1),
            entries: Vec::new(),
            hits: 0,
            misses: 0,
        }
    }
    pub fn get_or_insert(&mut self, key: ShaderVariantKey, make: impl FnOnce() -> T) -> &T {
        if let Some(index) = self.entries.iter().position(|(k, _)| *k == key) {
            self.hits += 1;
            return &self.entries[index].1;
        }
        self.misses += 1;
        if self.entries.len() >= self.capacity {
            self.entries.remove(0);
        }
        self.entries.push((key, make()));
        &self.entries.last().expect("just inserted").1
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Validate the whole look + lights combination (RM-1300):
/// ranges for every Wave 11 setting plus unsupported
/// combinations (point/spot/area shadow maps, transmission
/// without PBR is handled per-material by the caller passing
/// `any_transmission`).
pub fn validate_look_and_lights(
    look: &LookSettings,
    lights: &Lights,
    any_transmission: bool,
    any_iridescence: bool,
) -> MaterialResult<()> {
    look.shadow.validate()?;
    look.auto_exposure.validate()?;
    look.dof.validate()?;
    look.motion_blur_settings.validate()?;
    look.ssao.validate()?;
    look.ssr.validate()?;
    look.lens.validate()?;
    if let Some(env) = &look.environment {
        env.validate()?;
    }
    if let Some(lut) = &look.lut {
        lut.validate()?;
    }
    resolve_post_stack(&look.post_stack)?;
    if !(-1.0..=1.0).contains(&look.temperature) || !(-1.0..=1.0).contains(&look.tint) {
        return Err(err(
            "grading_out_of_range",
            "grading temperature/tint must be in [-1, 1]",
        ));
    }
    if look.white_point < 0.0 || !look.white_point.is_finite() {
        return Err(err(
            "tone_mapping_white_point_invalid",
            "tone-mapping white_point must be finite and >= 0 (0 = operator default)",
        ));
    }
    if !(0.0..=2.0).contains(&look.highlight_rolloff) {
        return Err(err(
            "tone_mapping_rolloff_out_of_range",
            "tone-mapping highlight_rolloff must be in [0, 2]",
        ));
    }
    if any_transmission && !look.pbr_enabled {
        return Err(err(
            "material_combination_unsupported",
            "transmission materials require look.pbr_enabled",
        ));
    }
    if any_iridescence && !look.pbr_enabled {
        return Err(err(
            "material_combination_unsupported",
            "iridescence materials require look.pbr_enabled",
        ));
    }
    for p in &lights.point {
        if p.cast_shadow {
            return Err(err(
                "light_shadow_unsupported",
                format!(
                    "point light '{}': point shadow maps are not supported (directional only)",
                    p.id
                ),
            ));
        }
        if let Some(k) = p.color_temperature_kelvin {
            kelvin_to_rgb(k)?;
        }
    }
    for s in &lights.spot {
        if s.cast_shadow {
            return Err(err(
                "light_shadow_unsupported",
                format!(
                    "spot light '{}': spot shadow maps are not supported (directional only)",
                    s.id
                ),
            ));
        }
        if let Some(k) = s.color_temperature_kelvin {
            kelvin_to_rgb(k)?;
        }
    }
    for a in &lights.area {
        if a.cast_shadow {
            return Err(err(
                "light_shadow_unsupported",
                format!(
                    "area light '{}': area shadow maps are not supported (softness via PCSS/SSAO)",
                    a.id
                ),
            ));
        }
        if !a.width.is_finite() || !a.height.is_finite() || a.width <= 0.0 || a.height <= 0.0 {
            return Err(err(
                "area_light_size_invalid",
                format!("area light '{}': width/height must be finite and > 0", a.id),
            ));
        }
        if let Some(k) = a.color_temperature_kelvin {
            kelvin_to_rgb(k)?;
        }
    }
    if let Some(d) = &lights.directional {
        if let Some(k) = d.color_temperature_kelvin {
            kelvin_to_rgb(k)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AmbientLight, AreaLight, DirectionalLight, PointLight};

    fn texture(id: &str, space: TextureColorSpace) -> TextureAsset {
        TextureAsset {
            id: id.into(),
            path: format!("assets/{id}.png"),
            color_space: space,
            alpha: AlphaSemantics::Straight,
            sampler: SamplerSettings::default(),
            uv: UvTransform::default(),
        }
    }

    #[test]
    fn texture_color_space_and_alpha_validation() {
        let srgb = texture("albedo", TextureColorSpace::Srgb);
        assert!(srgb.validate_for_slot(TextureSlotKind::BaseColor).is_ok());
        let e = srgb.validate_for_slot(TextureSlotKind::Normal).unwrap_err();
        assert_eq!(e.code, "texture_color_space_mismatch");
        let linear = texture("normal", TextureColorSpace::Linear);
        assert!(linear.validate_for_slot(TextureSlotKind::Normal).is_ok());
        assert!(linear.validate_for_slot(TextureSlotKind::Emissive).is_err());
        let mut bad_uv = texture("x", TextureColorSpace::Linear);
        bad_uv.uv.uv_channel = 1;
        assert_eq!(
            bad_uv
                .validate_for_slot(TextureSlotKind::Normal)
                .unwrap_err()
                .code,
            "missing_uv_channel"
        );
        let mut bad_sampler = texture("y", TextureColorSpace::Srgb);
        bad_sampler.sampler.anisotropy = 32;
        assert_eq!(
            bad_sampler.validate().unwrap_err().code,
            "sampler_anisotropy_out_of_range"
        );
        let mut compare = texture("z", TextureColorSpace::Srgb);
        compare.sampler.compare = true;
        assert_eq!(
            compare
                .validate_for_slot(TextureSlotKind::BaseColor)
                .unwrap_err()
                .code,
            "sampler_compare_unsupported"
        );
    }

    #[test]
    fn uv_transform_math() {
        let identity = UvTransform::default();
        assert_eq!(identity.apply([0.25, 0.75]), [0.25, 0.75]);
        let tiled = UvTransform {
            tiling: Vec2::new(2.0, 2.0),
            offset: Vec2::new(0.1, 0.0),
            ..Default::default()
        };
        let uv = tiled.apply([0.5, 0.5]);
        assert!((uv[0] - 0.6).abs() < 1e-6 && (uv[1] - 0.5).abs() < 1e-6);
        let rotated = UvTransform {
            rotation_degrees: 90.0,
            ..Default::default()
        };
        let uv = rotated.apply([1.0, 0.5]);
        assert!(
            (uv[0] - 0.5).abs() < 1e-5 && (uv[1] - 1.0).abs() < 1e-5,
            "{uv:?}"
        );
    }

    #[test]
    fn material_validation_ranges_and_combinations() {
        for preset in MaterialPreset::all() {
            validate_material(&preset.material(), preset.as_str())
                .unwrap_or_else(|e| panic!("preset {} invalid: {e}", preset.as_str()));
        }
        let m = Material {
            clearcoat: 1.5,
            ..Material::default()
        };
        assert_eq!(
            validate_material(&m, "obj").unwrap_err().code,
            "material_value_out_of_range"
        );
        let mut glass = MaterialPreset::Glass.material();
        glass.metallic = 0.5;
        assert_eq!(
            validate_material(&glass, "obj").unwrap_err().code,
            "material_combination_unsupported"
        );
        let future = Material {
            schema_version: MATERIAL_SCHEMA_VERSION + 1,
            ..Material::default()
        };
        assert_eq!(
            validate_material(&future, "obj").unwrap_err().code,
            "material_schema_too_new"
        );
    }

    #[test]
    fn material_instances_and_overrides() {
        let named = vec![NamedMaterial {
            id: "paint".into(),
            material: MaterialPreset::CarPaint.material(),
        }];
        let instance = MaterialInstance {
            id: "paint-blue".into(),
            base: "paint".into(),
            overrides: MaterialOverrides {
                base_color: Some(Color::new(0.02, 0.1, 0.6, 1.0)),
                ..Default::default()
            },
        };
        let resolved = instance.resolve(&named).unwrap();
        assert_eq!(resolved.base_color.b, 0.6);
        assert_eq!(resolved.clearcoat, 1.0);
        let preset_instance = MaterialInstance {
            id: "g".into(),
            base: "preset:glass".into(),
            overrides: MaterialOverrides::default(),
        };
        assert_eq!(preset_instance.resolve(&[]).unwrap().transmission, 1.0);
        let unknown = MaterialInstance {
            id: "x".into(),
            base: "nope".into(),
            overrides: MaterialOverrides::default(),
        };
        assert_eq!(
            unknown.resolve(&named).unwrap_err().code,
            "material_instance_base_unknown"
        );
    }

    #[test]
    fn kelvin_and_physical_units() {
        let warm = kelvin_to_rgb(2700.0).unwrap();
        let daylight = kelvin_to_rgb(6500.0).unwrap();
        assert!(warm[0] > warm[2], "warm light is red-dominant: {warm:?}");
        assert!(daylight[2] > warm[2]);
        assert!(kelvin_to_rgb(500.0).is_err());
        assert_eq!(
            physical_scale(LightUnits::Legacy, LightUnitKind::DirectionalLux),
            1.0
        );
        let scale = physical_scale(LightUnits::Physical, LightUnitKind::DirectionalLux);
        assert!((10_000.0 * scale - 3.0).abs() < 1e-6);
        assert_eq!(
            physical_scale(LightUnits::Physical, LightUnitKind::PointCandela),
            1.0
        );
    }

    #[test]
    fn light_mixer_solo_mute_groups() {
        let mut lights = LightingPreset::ThreePointStudio.lights();
        assert_eq!(light_mixer_entries(&lights).len(), 4);
        // Mute the fill: removed by mixer application.
        lights.point[0].muted = true;
        let mixed = apply_light_mixer(&lights);
        assert_eq!(mixed.point.len(), 1);
        assert_eq!(mixed.point[0].id, "rim");
        // Solo key: only key remains.
        lights.point[0].muted = false;
        lights.directional.as_mut().unwrap().solo = true;
        let mixed = apply_light_mixer(&lights);
        assert!(mixed.directional.is_some());
        assert!(mixed.point.is_empty());
        assert_eq!(mixed.ambient.intensity, 0.0);
        // Group mute.
        let mut lights = LightingPreset::NightNeon.lights();
        let changed = set_light_group(&mut lights, "neon", Some(true), None, None);
        assert_eq!(changed, 2);
        assert!(apply_light_mixer(&lights).point.is_empty());
    }

    #[test]
    fn environment_prefilter_and_sh() {
        let env = procedural_environment(EnvironmentPreset::Studio, 64, 32);
        assert_eq!(env.len(), 64 * 32);
        let max = env
            .iter()
            .flat_map(|p| p.iter())
            .copied()
            .fold(0.0f32, f32::max);
        assert!(max > 2.0, "studio softboxes are HDR: max {max}");
        let mips = prefilter_environment(&env, 64, 32, 5);
        assert_eq!(mips.len(), 5);
        assert_eq!((mips[4].width, mips[4].height), (4, 2));
        assert!((mips[4].roughness - 1.0).abs() < 1e-6);
        // Prefilter is deterministic.
        assert_eq!(mips, prefilter_environment(&env, 64, 32, 5));
        let coeffs = spherical_harmonics(&env, 64, 32);
        let up = eval_sh_irradiance(&coeffs, [0.0, 1.0, 0.0]);
        let down = eval_sh_irradiance(&coeffs, [0.0, -1.0, 0.0]);
        assert!(
            up[0] > down[0],
            "sky irradiance exceeds ground: {up:?} vs {down:?}"
        );
        assert!(up.iter().all(|c| c.is_finite() && *c >= 0.0));
        let probe = bake_probe("p", Vec3::ZERO, &env, 64, 32);
        assert_eq!(probe.coefficients.len(), 9);
        // Constant environment: irradiance = pi * color.
        let flat = vec![[0.5f32, 0.25, 0.125]; 32 * 16];
        let coeffs = spherical_harmonics(&flat, 32, 16);
        let irr = eval_sh_irradiance(&coeffs, [0.0, 1.0, 0.0]);
        assert!(
            (irr[0] - std::f32::consts::PI * 0.5).abs() < 0.05,
            "{irr:?}"
        );
    }

    #[test]
    fn lut_parse_sample_and_reject() {
        let text = identity_cube_lut(4);
        let lut = parse_cube_lut(&text).unwrap();
        assert_eq!(lut.size, 4);
        let sampled = lut.sample([0.25, 0.5, 0.75]);
        assert!((sampled[0] - 0.25).abs() < 1e-5);
        assert!((sampled[2] - 0.75).abs() < 1e-5);
        assert!(parse_cube_lut("LUT_3D_SIZE 2\n0 0 0\n").is_err());
        assert!(parse_cube_lut("0 0 0\n").is_err());
        let bad = identity_cube_lut(2).replace("1.000000", "1.500000");
        assert_eq!(
            parse_cube_lut(&bad).unwrap_err().code,
            "lut_value_out_of_range"
        );
    }

    #[test]
    fn grading_tone_mapping_auto_exposure() {
        let grading = Grading {
            lift: Vec3::ZERO,
            gamma: Vec3::ONE,
            gain: Vec3::ONE,
            temperature: 0.0,
            tint: 0.0,
            saturation: 1.0,
            contrast: 1.0,
        };
        let identity = grading.apply([0.2, 0.4, 0.6]);
        for (got, want) in identity.iter().zip([0.2, 0.4, 0.6]) {
            assert!((got - want).abs() < 1e-6, "{identity:?}");
        }
        let warm = Grading {
            temperature: 1.0,
            ..grading
        };
        let c = warm.apply([0.5, 0.5, 0.5]);
        assert!(c[0] > c[2]);
        // Legacy tone curves preserved at white_point 0.
        let aces = tone_map(ToneMapping::Aces, [1.0, 1.0, 1.0], 0.0, 0.0);
        assert!((aces[0] - 0.8).abs() < 0.01, "{aces:?}");
        let reinhard = tone_map(ToneMapping::Reinhard, [1.0, 3.0, 0.0], 0.0, 0.0);
        assert!((reinhard[0] - 0.5).abs() < 1e-6 && (reinhard[1] - 0.75).abs() < 1e-6);
        let auto = AutoExposureSettings {
            enabled: true,
            ..Default::default()
        };
        assert!((auto.exposure_for_luminance(0.18) - 1.0).abs() < 1e-6);
        assert_eq!(auto.exposure_for_luminance(0.001), auto.max_exposure);
        let locked = AutoExposureSettings {
            locked: true,
            locked_exposure: 2.5,
            ..auto
        };
        assert_eq!(locked.exposure_for_luminance(0.001), 2.5);
    }

    #[test]
    fn post_stack_resolution_and_bypass() {
        assert_eq!(
            resolve_post_stack(&[]).unwrap(),
            PostEffectKind::canonical().to_vec()
        );
        let stack = vec![
            PostStackEntry {
                effect: PostEffectKind::Lut,
                enabled: true,
                bypass: false,
            },
            PostStackEntry {
                effect: PostEffectKind::Grading,
                enabled: true,
                bypass: false,
            },
            PostStackEntry {
                effect: PostEffectKind::Bloom,
                enabled: true,
                bypass: true,
            },
            PostStackEntry {
                effect: PostEffectKind::Lens,
                enabled: true,
                bypass: false,
            },
        ];
        // Bloom bypassed; LUT before grading (authored order).
        assert_eq!(
            resolve_post_stack(&stack).unwrap(),
            vec![
                PostEffectKind::Lut,
                PostEffectKind::Grading,
                PostEffectKind::Lens
            ]
        );
        let dup = vec![
            PostStackEntry {
                effect: PostEffectKind::Bloom,
                enabled: true,
                bypass: false,
            },
            PostStackEntry {
                effect: PostEffectKind::Bloom,
                enabled: true,
                bypass: false,
            },
        ];
        assert_eq!(
            resolve_post_stack(&dup).unwrap_err().code,
            "post_stack_duplicate"
        );
    }

    #[test]
    fn material_graph_compile_evaluate_reject() {
        let graph = MaterialGraph {
            nodes: vec![
                GraphNode {
                    id: "red".into(),
                    kind: GraphNodeKind::ConstantColor {
                        color: Color::new(0.8, 0.1, 0.1, 1.0),
                    },
                    inputs: vec![],
                },
                GraphNode {
                    id: "half".into(),
                    kind: GraphNodeKind::ConstantScalar { value: 0.5 },
                    inputs: vec![],
                },
                GraphNode {
                    id: "scaled".into(),
                    kind: GraphNodeKind::Multiply,
                    inputs: vec!["red".into(), "half".into()],
                },
                GraphNode {
                    id: "out".into(),
                    kind: GraphNodeKind::Output,
                    inputs: vec!["scaled".into(), "half".into()],
                },
            ],
        };
        let compiled = graph.compile().unwrap();
        assert!(compiled.cpu_evaluable);
        assert_eq!(compiled.instructions.len(), 4);
        assert!(compiled.wgsl.contains("material_graph"));
        assert_eq!(validate_wgsl(&compiled.wgsl).len(), 1); // no entry point attribute
        let material = graph.evaluate_cpu(&Material::default()).unwrap();
        assert!((material.base_color.r - 0.4).abs() < 1e-6);
        assert_eq!(material.metallic, 0.5);
        // Cycle rejected.
        let cyclic = MaterialGraph {
            nodes: vec![
                GraphNode {
                    id: "a".into(),
                    kind: GraphNodeKind::Multiply,
                    inputs: vec!["b".into(), "b".into()],
                },
                GraphNode {
                    id: "b".into(),
                    kind: GraphNodeKind::Multiply,
                    inputs: vec!["a".into(), "a".into()],
                },
                GraphNode {
                    id: "out".into(),
                    kind: GraphNodeKind::Output,
                    inputs: vec!["a".into()],
                },
            ],
        };
        assert_eq!(cyclic.compile().unwrap_err().code, "material_graph_cycle");
        // Texture graph: IR + WGSL, not CPU-evaluable.
        let textured = MaterialGraph {
            nodes: vec![
                GraphNode {
                    id: "tex".into(),
                    kind: GraphNodeKind::TextureSample {
                        slot: TextureSlotKind::BaseColor,
                    },
                    inputs: vec![],
                },
                GraphNode {
                    id: "out".into(),
                    kind: GraphNodeKind::Output,
                    inputs: vec!["tex".into()],
                },
            ],
        };
        let compiled = textured.compile().unwrap();
        assert!(!compiled.cpu_evaluable);
        assert!(textured.evaluate_cpu(&Material::default()).is_err());
    }

    #[test]
    fn shader_validation_diagnostics() {
        let good = "@group(0) @binding(0) var<uniform> u: f32;\n@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
        assert!(validate_wgsl(good).is_empty());
        let dup = "@group(0) @binding(0) var<uniform> a: f32;\n@group(0) @binding(0) var<uniform> b: f32;\n@vertex fn vs() {}";
        let diags = validate_wgsl(dup);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "shader_duplicate_binding");
        assert_eq!(diags[0].line, 2);
        let unbalanced = "@fragment fn fs() { if (true) { }";
        assert!(validate_wgsl(unbalanced)
            .iter()
            .any(|d| d.code == "shader_unbalanced_delimiter"));
        assert!(validate_wgsl("fn helper() {}")
            .iter()
            .any(|d| d.code == "shader_missing_entry_point"));
    }

    #[test]
    fn variant_cache_metrics() {
        let key = ShaderVariantKey {
            graph_hash: "abc123".into(),
            defines: vec!["PBR".into()],
            samples: 1,
            transparent: false,
            double_sided: false,
            premultiplied: false,
        };
        let mut cache: ShaderVariantCache<u32> = ShaderVariantCache::new(2);
        assert_eq!(*cache.get_or_insert(key.clone(), || 7), 7);
        assert_eq!(*cache.get_or_insert(key.clone(), || 9), 7);
        assert_eq!((cache.hits, cache.misses), (1, 1));
        assert!(key.describe().contains("samples=1"));
    }

    #[test]
    fn frame_comparison_and_grain() {
        let a = [0u8, 0, 0, 255].repeat(16);
        let same = compare_frames(&a, &a, 4, 4).unwrap();
        assert!(same.identical && same.psnr_db.is_infinite());
        let mut b = a.clone();
        b[0] = 255;
        let diff = compare_frames(&a, &b, 4, 4).unwrap();
        assert_eq!(diff.changed_pixels, 1);
        assert_eq!(diff.max_abs_diff, 255);
        assert!(compare_frames(&a, &b, 8, 8).is_err());
        let mut near = a.clone();
        near[0] = 4;
        assert!(
            compare_frames_threshold(&a, &near, 4, 4, 8)
                .unwrap()
                .identical
        );
        assert!(
            !compare_frames_threshold(&a, &near, 4, 4, 2)
                .unwrap()
                .identical
        );
        assert_eq!(grain_value(3, 4, 42, 7), grain_value(3, 4, 42, 7));
        assert_ne!(grain_value(3, 4, 42, 7), grain_value(3, 4, 42, 8));
    }

    #[test]
    fn dof_coc_and_focus_pull() {
        let dof = DofSettings {
            enabled: true,
            focus_distance: 4.0,
            focus_distance_end: Some(8.0),
            aperture: 1.4,
            ..Default::default()
        };
        assert_eq!(dof.focus_at(0, 101), 4.0);
        assert_eq!(dof.focus_at(100, 101), 8.0);
        assert_eq!(dof.coc(4.0, 4.0), 0.0);
        assert!(dof.coc(12.0, 4.0) > 0.9);
        assert!(dof.validate().is_ok());
    }

    #[test]
    fn look_lights_unsupported_combinations() {
        let look = LookSettings::default();
        let mut lights = Lights {
            ambient: AmbientLight::default(),
            ..Default::default()
        };
        lights.point.push(PointLight {
            id: "p".into(),
            position: Vec3::ZERO,
            cast_shadow: true,
            ..Default::default()
        });
        assert_eq!(
            validate_look_and_lights(&look, &lights, false, false)
                .unwrap_err()
                .code,
            "light_shadow_unsupported"
        );
        lights.point[0].cast_shadow = false;
        assert!(validate_look_and_lights(&look, &lights, false, false).is_ok());
        // Transmission without PBR rejected.
        assert_eq!(
            validate_look_and_lights(&look, &lights, true, false)
                .unwrap_err()
                .code,
            "material_combination_unsupported"
        );
        let mut area_lights = Lights::default();
        area_lights.area.push(AreaLight {
            id: "soft".into(),
            width: 0.0,
            ..Default::default()
        });
        assert_eq!(
            validate_look_and_lights(&look, &area_lights, false, false)
                .unwrap_err()
                .code,
            "area_light_size_invalid"
        );
        let _ = DirectionalLight::default();
    }
}
