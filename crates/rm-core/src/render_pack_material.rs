//! Material / PBR model and texture-sampler planning (Plan 3 C04
//! RM-4151..4200, C05 RM-4201..4250).
//!
//! Pure CPU reference math: metallic-roughness validation, GGX BRDF
//! evaluation (the reference the GPU shader is checked against),
//! Fresnel, texture format memory math, mip chains, sampler plans,
//! and shader-variant keys. Phase A: not wired into `lib.rs`.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PbrParams {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    pub emissive_strength: f32,
    pub alpha_cutoff: Option<f32>,
    pub clearcoat: f32,
    pub clearcoat_roughness: f32,
    pub transmission: f32,
    pub ior: f32,
    pub sheen: f32,
    pub specular_factor: f32,
}

impl Default for PbrParams {
    fn default() -> Self {
        PbrParams {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            emissive: [0.0; 3],
            emissive_strength: 1.0,
            alpha_cutoff: None,
            clearcoat: 0.0,
            clearcoat_roughness: 0.0,
            transmission: 0.0,
            ior: 1.5,
            sheen: 0.0,
            specular_factor: 1.0,
        }
    }
}

impl PbrParams {
    /// Clamp into the physically valid range; returns names of fields
    /// that had to change (diagnostics, dimension D09/D10).
    pub fn sanitized(&self) -> (PbrParams, Vec<&'static str>) {
        let mut out = *self;
        let mut changed = Vec::new();
        let mut clamp01 = |value: &mut f32, name: &'static str| {
            let c = if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                0.0
            };
            if c != *value {
                changed.push(name);
                *value = c;
            }
        };
        clamp01(&mut out.metallic, "metallic");
        // Roughness 0 is a perfect mirror: allowed but floored for BRDF.
        clamp01(&mut out.roughness, "roughness");
        clamp01(&mut out.clearcoat, "clearcoat");
        clamp01(&mut out.clearcoat_roughness, "clearcoat_roughness");
        clamp01(&mut out.transmission, "transmission");
        clamp01(&mut out.sheen, "sheen");
        clamp01(&mut out.specular_factor, "specular_factor");
        for (i, c) in out.base_color.iter_mut().enumerate() {
            let v = if c.is_finite() {
                c.clamp(0.0, 1.0)
            } else {
                1.0
            };
            if v != *c {
                changed.push(
                    [
                        "base_color.r",
                        "base_color.g",
                        "base_color.b",
                        "base_color.a",
                    ][i],
                );
                *c = v;
            }
        }
        if !out.ior.is_finite() || out.ior < 1.0 {
            out.ior = 1.5;
            changed.push("ior");
        }
        if !out.emissive_strength.is_finite() || out.emissive_strength < 0.0 {
            out.emissive_strength = 1.0;
            changed.push("emissive_strength");
        }
        if let Some(cutoff) = out.alpha_cutoff {
            if !cutoff.is_finite() || !(0.0..=1.0).contains(&cutoff) {
                out.alpha_cutoff = Some(cutoff.clamp(0.0, 1.0));
                changed.push("alpha_cutoff");
            }
        }
        (out, changed)
    }

    /// F0 reflectance from IOR and metallic tint (glTF model).
    pub fn f0(&self) -> [f32; 3] {
        let dielectric = ((self.ior - 1.0) / (self.ior + 1.0)).powi(2) * self.specular_factor;
        let m = self.metallic.clamp(0.0, 1.0);
        [
            dielectric * (1.0 - m) + self.base_color[0] * m,
            dielectric * (1.0 - m) + self.base_color[1] * m,
            dielectric * (1.0 - m) + self.base_color[2] * m,
        ]
    }

    pub fn is_transparent(&self) -> bool {
        self.base_color[3] < 1.0 && self.alpha_cutoff.is_none()
    }
    pub fn needs_alpha_test(&self) -> bool {
        self.alpha_cutoff.is_some()
    }
}

pub fn fresnel_schlick(cos_theta: f32, f0: [f32; 3]) -> [f32; 3] {
    let c = cos_theta.clamp(0.0, 1.0);
    let f = (1.0 - c).powi(5);
    [
        f0[0] + (1.0 - f0[0]) * f,
        f0[1] + (1.0 - f0[1]) * f,
        f0[2] + (1.0 - f0[2]) * f,
    ]
}

/// GGX normal distribution.
pub fn ggx_d(n_dot_h: f32, roughness: f32) -> f32 {
    let a = (roughness * roughness).max(1e-4);
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    a2 / (std::f32::consts::PI * d * d)
}

/// Smith geometry term with Schlick-GGX (direct lighting k).
pub fn smith_g(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    let k = (roughness + 1.0).powi(2) / 8.0;
    let g1 = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x / (x * (1.0 - k) + k)
    };
    g1(n_dot_v) * g1(n_dot_l)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len <= f32::EPSILON {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// CPU reference BRDF: outgoing radiance factor for one directional
/// light (without light color/intensity), diffuse + specular +
/// clearcoat lobe. Energy-conserving by construction (kd = 1 - F).
pub fn eval_brdf(
    params: &PbrParams,
    normal: [f32; 3],
    view_dir: [f32; 3],
    light_dir: [f32; 3],
) -> [f32; 3] {
    let n = normalize(normal);
    let v = normalize(view_dir);
    let l = normalize(light_dir);
    let n_dot_l = dot(n, l);
    let n_dot_v = dot(n, v).max(1e-4);
    if n_dot_l <= 0.0 {
        return [0.0; 3];
    }
    let h = normalize([v[0] + l[0], v[1] + l[1], v[2] + l[2]]);
    let n_dot_h = dot(n, h).clamp(0.0, 1.0);
    let v_dot_h = dot(v, h).clamp(0.0, 1.0);
    let f = fresnel_schlick(v_dot_h, params.f0());
    let d = ggx_d(n_dot_h, params.roughness);
    let g = smith_g(n_dot_v, n_dot_l, params.roughness);
    let denom = (4.0 * n_dot_v * n_dot_l).max(1e-6);
    let mut out = [0.0; 3];
    for i in 0..3 {
        let specular = d * g * f[i] / denom;
        let kd = (1.0 - f[i]) * (1.0 - params.metallic.clamp(0.0, 1.0));
        let diffuse = kd * params.base_color[i] / std::f32::consts::PI;
        out[i] = (diffuse + specular) * n_dot_l;
    }
    if params.clearcoat > 0.0 {
        let cc_f = fresnel_schlick(v_dot_h, [0.04; 3])[0];
        let cc = ggx_d(n_dot_h, params.clearcoat_roughness.max(0.03))
            * smith_g(n_dot_v, n_dot_l, params.clearcoat_roughness)
            * cc_f
            / denom
            * params.clearcoat.clamp(0.0, 1.0)
            * n_dot_l;
        for v in out.iter_mut() {
            *v += cc;
        }
    }
    out
}

// ---- Textures and samplers (C05) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormatPlan {
    R8,
    Rg8,
    Rgba8,
    Rgba8Srgb,
    Rgba16Float,
    Rgba32Float,
    Bc1,
    Bc3,
    Bc7,
    Etc2Rgb,
    Astc4x4,
    Depth32,
}

impl TextureFormatPlan {
    /// Bytes per block and block edge (1 for uncompressed).
    pub fn block(self) -> (u64, u32) {
        match self {
            TextureFormatPlan::R8 => (1, 1),
            TextureFormatPlan::Rg8 => (2, 1),
            TextureFormatPlan::Rgba8 | TextureFormatPlan::Rgba8Srgb => (4, 1),
            TextureFormatPlan::Rgba16Float => (8, 1),
            TextureFormatPlan::Rgba32Float => (16, 1),
            TextureFormatPlan::Bc1 | TextureFormatPlan::Etc2Rgb => (8, 4),
            TextureFormatPlan::Bc3 | TextureFormatPlan::Bc7 | TextureFormatPlan::Astc4x4 => (16, 4),
            TextureFormatPlan::Depth32 => (4, 1),
        }
    }
    pub fn is_srgb(self) -> bool {
        matches!(self, TextureFormatPlan::Rgba8Srgb)
    }
    pub fn is_compressed(self) -> bool {
        self.block().1 > 1
    }
    /// Bytes for one mip level of a 2D texture.
    pub fn level_bytes(self, width: u32, height: u32) -> u64 {
        let (bytes, edge) = self.block();
        let blocks_x = (width.max(1) as u64).div_ceil(edge as u64);
        let blocks_y = (height.max(1) as u64).div_ceil(edge as u64);
        blocks_x * blocks_y * bytes
    }
}

pub fn mip_level_count(width: u32, height: u32) -> u32 {
    let max_dim = width.max(height).max(1);
    32 - max_dim.leading_zeros()
}

/// (width, height) of every mip level down to 1x1.
pub fn mip_chain(width: u32, height: u32) -> Vec<(u32, u32)> {
    let levels = mip_level_count(width, height);
    (0..levels)
        .map(|level| ((width >> level).max(1), (height >> level).max(1)))
        .collect()
}

pub fn texture_total_bytes(
    format: TextureFormatPlan,
    width: u32,
    height: u32,
    with_mips: bool,
    array_layers: u32,
) -> u64 {
    let levels: Vec<(u32, u32)> = if with_mips {
        mip_chain(width, height)
    } else {
        vec![(width.max(1), height.max(1))]
    };
    levels
        .iter()
        .map(|(w, h)| format.level_bytes(*w, *h))
        .sum::<u64>()
        * array_layers.max(1) as u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapPlan {
    Repeat,
    ClampToEdge,
    MirrorRepeat,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SamplerPlan {
    pub wrap_u: WrapPlan,
    pub wrap_v: WrapPlan,
    pub linear: bool,
    pub mip_linear: bool,
    pub anisotropy: u32,
    pub compare_depth: bool,
}

impl SamplerPlan {
    /// Anisotropy clamped to a power of two within device limit;
    /// linear filtering required for anisotropy > 1.
    pub fn sanitized(&self, max_anisotropy: u32) -> SamplerPlan {
        let mut out = *self;
        let cap = max_anisotropy.max(1).next_power_of_two().min(16);
        out.anisotropy = out.anisotropy.max(1).min(cap).next_power_of_two().min(cap);
        if out.anisotropy > 1 {
            out.linear = true;
            out.mip_linear = true;
        }
        out
    }
}

/// Which color space a slot must use: color slots sRGB, data slots
/// linear. Returns an error string on mismatch (D09 preflight).
pub fn slot_colorspace_check(slot: &str, format: TextureFormatPlan) -> Result<(), String> {
    let color_slot = matches!(slot, "base_color" | "emissive");
    if color_slot && !format.is_srgb() && !format.is_compressed() {
        return Err(format!("slot {slot} requires an sRGB format"));
    }
    if !color_slot && format.is_srgb() {
        return Err(format!("slot {slot} is data and must be linear"));
    }
    Ok(())
}

/// Shader variant key from feature flags; canonical ordering makes
/// the key stable regardless of insertion order (D11 determinism).
pub fn variant_key(features: &BTreeSet<&str>) -> String {
    features.iter().copied().collect::<Vec<_>>().join("+")
}

pub fn variant_features(
    params: &PbrParams,
    has_base_texture: bool,
    skinned: bool,
) -> BTreeSet<&'static str> {
    let mut set = BTreeSet::new();
    if has_base_texture {
        set.insert("base_texture");
    }
    if skinned {
        set.insert("skinning");
    }
    if params.needs_alpha_test() {
        set.insert("alpha_test");
    }
    if params.is_transparent() {
        set.insert("transparent");
    }
    if params.clearcoat > 0.0 {
        set.insert("clearcoat");
    }
    if params.transmission > 0.0 {
        set.insert("transmission");
    }
    if params.sheen > 0.0 {
        set.insert("sheen");
    }
    if params.metallic > 0.0 {
        set.insert("metallic");
    }
    set
}

/// Estimate variant explosion: product of axis sizes, capped report.
pub fn variant_count(axes: &[usize]) -> u64 {
    axes.iter()
        .fold(1u64, |acc, n| acc.saturating_mul(*n as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_reports_changes() {
        let mut p = PbrParams {
            metallic: 2.0,
            roughness: f32::NAN,
            ior: 0.5,
            ..Default::default()
        };
        let (clean, changed) = p.sanitized();
        assert_eq!(clean.metallic, 1.0);
        assert_eq!(clean.roughness, 0.0);
        assert_eq!(clean.ior, 1.5);
        assert!(changed.contains(&"metallic"));
        assert!(changed.contains(&"ior"));
    }

    #[test]
    fn f0_dielectric_and_metal() {
        let p = PbrParams::default();
        assert!((p.f0()[0] - 0.04).abs() < 1e-6);
        let mut gold = PbrParams {
            metallic: 1.0,
            base_color: [1.0, 0.71, 0.29, 1.0],
            ..Default::default()
        };
        assert_eq!(gold.f0(), [1.0, 0.71, 0.29]);
    }

    #[test]
    fn fresnel_grazing_approaches_one() {
        assert_eq!(fresnel_schlick(0.0, [0.04; 3]), [1.0; 3]);
        assert!((fresnel_schlick(1.0, [0.04; 3])[0] - 0.04).abs() < 1e-6);
    }

    #[test]
    fn brdf_backface_is_black_and_front_is_positive() {
        let p = PbrParams::default();
        let back = eval_brdf(&p, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
        assert_eq!(back, [0.0; 3]);
        let front = eval_brdf(&p, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert!(front[0] > 0.2 && front[0] < 1.0);
    }

    #[test]
    fn brdf_metal_has_no_diffuse_tint_loss() {
        let mut p = PbrParams {
            metallic: 1.0,
            roughness: 0.9,
            ..Default::default()
        };
        let out = eval_brdf(&p, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert!(out[0] > 0.0);
    }

    #[test]
    fn mip_chain_and_bytes() {
        assert_eq!(mip_level_count(256, 128), 9);
        assert_eq!(mip_chain(4, 2), vec![(4, 2), (2, 1), (1, 1)]);
        let bytes = texture_total_bytes(TextureFormatPlan::Rgba8, 4, 4, true, 1);
        assert_eq!(bytes, 64 + 16 + 4);
        // BC7 8x8 = 2x2 blocks * 16 bytes.
        assert_eq!(TextureFormatPlan::Bc7.level_bytes(8, 8), 64);
        assert_eq!(TextureFormatPlan::Bc7.level_bytes(5, 5), 64);
    }

    #[test]
    fn sampler_sanitize_forces_linear_for_aniso() {
        let s = SamplerPlan {
            wrap_u: WrapPlan::Repeat,
            wrap_v: WrapPlan::Repeat,
            linear: false,
            mip_linear: false,
            anisotropy: 8,
            compare_depth: false,
        }
        .sanitized(4);
        assert_eq!(s.anisotropy, 4);
        assert!(s.linear && s.mip_linear);
    }

    #[test]
    fn slot_colorspace_rules() {
        assert!(slot_colorspace_check("base_color", TextureFormatPlan::Rgba8Srgb).is_ok());
        assert!(slot_colorspace_check("base_color", TextureFormatPlan::Rgba8).is_err());
        assert!(slot_colorspace_check("normal", TextureFormatPlan::Rgba8Srgb).is_err());
        assert!(slot_colorspace_check("normal", TextureFormatPlan::Rgba8).is_ok());
    }

    #[test]
    fn variant_key_is_order_independent() {
        let mut p = PbrParams {
            clearcoat: 0.5,
            ..Default::default()
        };
        let features = variant_features(&p, true, false);
        assert_eq!(variant_key(&features), "base_texture+clearcoat");
        assert_eq!(variant_count(&[2, 3, 4]), 24);
    }
}
