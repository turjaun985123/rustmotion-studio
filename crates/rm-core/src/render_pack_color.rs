//! Color management and grading planning (Plan 3 C15
//! RM-4701..4750, grading parts of C14 RM-4651..4700).
//!
//! Pure math: sRGB/linear, ACES/Reinhard/AgX-approx tone mapping,
//! white balance, lift/gamma/gain, 3D LUT trilinear sampling,
//! histogram + auto-exposure percentile, gamut checks, and HDR
//! metadata planning. Phase A: not wired into `lib.rs`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpacePlan {
    LinearSrgb,
    Srgb,
    DisplayP3,
    Rec2020,
    AcesCg,
}

impl ColorSpacePlan {
    pub fn as_str(self) -> &'static str {
        match self {
            ColorSpacePlan::LinearSrgb => "linear-srgb",
            ColorSpacePlan::Srgb => "srgb",
            ColorSpacePlan::DisplayP3 => "display-p3",
            ColorSpacePlan::Rec2020 => "rec2020",
            ColorSpacePlan::AcesCg => "acescg",
        }
    }
    pub fn is_wide_gamut(self) -> bool {
        matches!(
            self,
            ColorSpacePlan::DisplayP3 | ColorSpacePlan::Rec2020 | ColorSpacePlan::AcesCg
        )
    }
}

pub fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = c.max(0.0);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn rgb_srgb_to_linear(rgb: [f32; 3]) -> [f32; 3] {
    [
        srgb_to_linear(rgb[0]),
        srgb_to_linear(rgb[1]),
        srgb_to_linear(rgb[2]),
    ]
}
pub fn rgb_linear_to_srgb(rgb: [f32; 3]) -> [f32; 3] {
    [
        linear_to_srgb(rgb[0]),
        linear_to_srgb(rgb[1]),
        linear_to_srgb(rgb[2]),
    ]
}

/// Rec.709 luminance of linear RGB.
pub fn luminance(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

// Linear sRGB <-> CIE XYZ (D65).
const SRGB_TO_XYZ: [[f32; 3]; 3] = [
    [0.4124, 0.3576, 0.1805],
    [0.2126, 0.7152, 0.0722],
    [0.0193, 0.1192, 0.9505],
];
const XYZ_TO_SRGB: [[f32; 3]; 3] = [
    [3.2406, -1.5372, -0.4986],
    [-0.9689, 1.8758, 0.0415],
    [0.0557, -0.2040, 1.0570],
];

fn apply_matrix(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}
pub fn linear_srgb_to_xyz(rgb: [f32; 3]) -> [f32; 3] {
    apply_matrix(&SRGB_TO_XYZ, rgb)
}
pub fn xyz_to_linear_srgb(xyz: [f32; 3]) -> [f32; 3] {
    apply_matrix(&XYZ_TO_SRGB, xyz)
}

/// True when linear RGB lies inside the sRGB gamut cube.
pub fn in_srgb_gamut(rgb: [f32; 3]) -> bool {
    rgb.iter().all(|c| (0.0..=1.0).contains(c))
}

/// Desaturate toward luminance until inside gamut (soft clamp).
pub fn gamut_clamp_soft(rgb: [f32; 3]) -> [f32; 3] {
    if in_srgb_gamut(rgb) {
        return rgb;
    }
    let lum = luminance(rgb).clamp(0.0, 1.0);
    let mut t = 0.0f32;
    for c in rgb {
        if c < 0.0 && lum > c {
            t = t.max((0.0 - c) / (lum - c));
        }
        if c > 1.0 && c > lum {
            t = t.max((c - 1.0) / (c - lum));
        }
    }
    let t = t.clamp(0.0, 1.0);
    [
        (rgb[0] + (lum - rgb[0]) * t).clamp(0.0, 1.0),
        (rgb[1] + (lum - rgb[1]) * t).clamp(0.0, 1.0),
        (rgb[2] + (lum - rgb[2]) * t).clamp(0.0, 1.0),
    ]
}

// ---- Tone mapping ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToneMapperPlan {
    None,
    Reinhard,
    AcesFilmic,
    AgxApprox,
    NeutralKhronos,
}

#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn tone_map(mapper: ToneMapperPlan, rgb: [f32; 3], exposure: f32) -> [f32; 3] {
    let exposed = [
        rgb[0].max(0.0) * exposure,
        rgb[1].max(0.0) * exposure,
        rgb[2].max(0.0) * exposure,
    ];
    match mapper {
        ToneMapperPlan::None => [
            exposed[0].clamp(0.0, 1.0),
            exposed[1].clamp(0.0, 1.0),
            exposed[2].clamp(0.0, 1.0),
        ],
        ToneMapperPlan::Reinhard => exposed.map(|c| c / (1.0 + c)),
        ToneMapperPlan::AcesFilmic => exposed
            .map(|c| ((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14)).clamp(0.0, 1.0)),
        ToneMapperPlan::AgxApprox => {
            // Simplified AgX: inset matrix, sigmoid, outset matrix.
            let inset = [
                0.84247906 * exposed[0] + 0.07843360 * exposed[1] + 0.07922375 * exposed[2],
                0.04232824 * exposed[0] + 0.87846864 * exposed[1] + 0.07916613 * exposed[2],
                0.04237565 * exposed[0] + 0.07843360 * exposed[1] + 0.87914297 * exposed[2],
            ];
            let sigmoid = inset.map(|c| {
                let x = ((c.max(1e-6).log2() + 12.47393) / 16.5).clamp(0.0, 1.0);
                let x2 = x * x;
                let x4 = x2 * x2;
                15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x
                    + 0.4298 * x2
                    + 0.1191 * x
                    - 0.00232
            });
            [
                (1.19687901 * sigmoid[0] - 0.09802088 * sigmoid[1] - 0.09902974 * sigmoid[2])
                    .clamp(0.0, 1.0),
                (-0.05289685 * sigmoid[0] + 1.15190313 * sigmoid[1] - 0.09896118 * sigmoid[2])
                    .clamp(0.0, 1.0),
                (-0.05297164 * sigmoid[0] - 0.09804345 * sigmoid[1] + 1.15107368 * sigmoid[2])
                    .clamp(0.0, 1.0),
            ]
        }
        ToneMapperPlan::NeutralKhronos => {
            // Khronos PBR Neutral approximation.
            let start = 0.8f32;
            let desat = 0.15f32;
            let x = exposed[0].min(exposed[1]).min(exposed[2]);
            let offset = if x < 0.08 { x - 6.25 * x * x } else { 0.04 };
            let shifted = [
                exposed[0] - offset,
                exposed[1] - offset,
                exposed[2] - offset,
            ];
            let peak = shifted[0].max(shifted[1]).max(shifted[2]);
            if peak < start {
                return shifted.map(|c| c.clamp(0.0, 1.0));
            }
            let d = 1.0 - start;
            let new_peak = 1.0 - d * d / (peak + d - start);
            let scale = new_peak / peak;
            let mut out = [shifted[0] * scale, shifted[1] * scale, shifted[2] * scale];
            let g = 1.0 - 1.0 / (desat * (peak - new_peak) + 1.0);
            let lum = luminance(out);
            for c in out.iter_mut() {
                *c = (*c + (lum - *c) * g).clamp(0.0, 1.0);
            }
            out
        }
    }
}

// ---- Grading ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradePlan {
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub saturation: f32,
    pub contrast: f32,
    pub temperature: f32,
    pub tint: f32,
}

impl Default for GradePlan {
    fn default() -> Self {
        GradePlan {
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
            saturation: 1.0,
            contrast: 1.0,
            temperature: 0.0,
            tint: 0.0,
        }
    }
}

impl GradePlan {
    pub fn apply(&self, rgb: [f32; 3]) -> [f32; 3] {
        let mut out = [0.0; 3];
        for i in 0..3 {
            let lifted = rgb[i] * (1.0 - self.lift[i]) + self.lift[i];
            let gained = lifted * self.gain[i];
            out[i] = gained.max(0.0).powf(1.0 / self.gamma[i].max(0.01));
        }
        // Temperature/tint as channel gains.
        out[0] *= 1.0 + self.temperature * 0.1;
        out[2] *= 1.0 - self.temperature * 0.1;
        out[1] *= 1.0 + self.tint * 0.1;
        let lum = luminance(out);
        for c in out.iter_mut() {
            *c = lum + (*c - lum) * self.saturation;
            *c = (*c - 0.5) * self.contrast + 0.5;
        }
        out
    }
    pub fn is_identity(&self) -> bool {
        *self == GradePlan::default()
    }
}

/// Trilinear sample of an N^3 RGB LUT (row-major r fastest).
pub fn lut_sample(lut: &[[f32; 3]], size: usize, rgb: [f32; 3]) -> Option<[f32; 3]> {
    if size < 2 || lut.len() != size * size * size {
        return None;
    }
    let coord = |c: f32| c.clamp(0.0, 1.0) * (size - 1) as f32;
    let (x, y, z) = (coord(rgb[0]), coord(rgb[1]), coord(rgb[2]));
    let (x0, y0, z0) = (x.floor() as usize, y.floor() as usize, z.floor() as usize);
    let (x1, y1, z1) = (
        (x0 + 1).min(size - 1),
        (y0 + 1).min(size - 1),
        (z0 + 1).min(size - 1),
    );
    let (fx, fy, fz) = (x - x0 as f32, y - y0 as f32, z - z0 as f32);
    let at = |xx: usize, yy: usize, zz: usize| lut[(zz * size + yy) * size + xx];
    let mut out = [0.0; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        let c00 = at(x0, y0, z0)[i] * (1.0 - fx) + at(x1, y0, z0)[i] * fx;
        let c10 = at(x0, y1, z0)[i] * (1.0 - fx) + at(x1, y1, z0)[i] * fx;
        let c01 = at(x0, y0, z1)[i] * (1.0 - fx) + at(x1, y0, z1)[i] * fx;
        let c11 = at(x0, y1, z1)[i] * (1.0 - fx) + at(x1, y1, z1)[i] * fx;
        *slot = (c00 * (1.0 - fy) + c10 * fy) * (1.0 - fz) + (c01 * (1.0 - fy) + c11 * fy) * fz;
    }
    Some(out)
}

pub fn identity_lut(size: usize) -> Vec<[f32; 3]> {
    let mut lut = Vec::with_capacity(size * size * size);
    let denom = (size - 1).max(1) as f32;
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                lut.push([x as f32 / denom, y as f32 / denom, z as f32 / denom]);
            }
        }
    }
    lut
}

// ---- Histogram / auto exposure ----

/// Log-luminance histogram over [min_ev, max_ev].
pub fn luminance_histogram(luminances: &[f32], bins: usize, min_ev: f32, max_ev: f32) -> Vec<u32> {
    let mut hist = vec![0u32; bins.max(1)];
    let range = (max_ev - min_ev).max(1e-6);
    for lum in luminances {
        if *lum <= 0.0 || !lum.is_finite() {
            hist[0] += 1;
            continue;
        }
        let ev = lum.log2();
        let t = ((ev - min_ev) / range).clamp(0.0, 0.999_999);
        hist[(t * bins as f32) as usize] += 1;
    }
    hist
}

/// Exposure multiplier placing the `percentile` luminance at
/// `target` (middle grey 0.18 by default in callers).
pub fn auto_exposure_multiplier(luminances: &[f32], percentile: f32, target: f32) -> f32 {
    let mut sorted: Vec<f32> = luminances
        .iter()
        .copied()
        .filter(|l| l.is_finite() && *l > 0.0)
        .collect();
    if sorted.is_empty() {
        return 1.0;
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((sorted.len() - 1) as f32 * percentile.clamp(0.0, 1.0)).round() as usize;
    let reference = sorted[idx].max(1e-6);
    (target / reference).clamp(0.01, 100.0)
}

/// HDR10 static metadata plan (mastering display + content light).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HdrMetadataPlan {
    pub max_mastering_nits: f32,
    pub min_mastering_nits: f32,
    pub max_cll_nits: f32,
    pub max_fall_nits: f32,
}

impl HdrMetadataPlan {
    pub fn validate(&self) -> Result<(), String> {
        if self.max_mastering_nits <= 0.0 || self.min_mastering_nits < 0.0 {
            return Err("mastering luminance must be positive".into());
        }
        if self.max_cll_nits > self.max_mastering_nits {
            return Err("MaxCLL exceeds mastering peak".into());
        }
        if self.max_fall_nits > self.max_cll_nits {
            return Err("MaxFALL exceeds MaxCLL".into());
        }
        Ok(())
    }
}

/// PQ (ST 2084) encode of normalized luminance (1.0 = 10000 nits).
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn pq_encode(linear: f32) -> f32 {
    let m1 = 0.159_301_757_812_5f32;
    let m2 = 78.843_75f32;
    let c1 = 0.835_937_5f32;
    let c2 = 18.851_562_5f32;
    let c3 = 18.687_5f32;
    let y = linear.clamp(0.0, 1.0).powf(m1);
    ((c1 + c2 * y) / (1.0 + c3 * y)).powf(m2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_round_trip() {
        for v in [0.0, 0.1, 0.5, 0.9, 1.0] {
            assert!((linear_to_srgb(srgb_to_linear(v)) - v).abs() < 1e-5);
        }
        assert!((srgb_to_linear(0.5) - 0.2140).abs() < 0.001);
    }

    #[test]
    fn xyz_round_trip_and_gamut() {
        let rgb = [0.2, 0.4, 0.6];
        let back = xyz_to_linear_srgb(linear_srgb_to_xyz(rgb));
        for i in 0..3 {
            assert!((back[i] - rgb[i]).abs() < 1e-3);
        }
        assert!(in_srgb_gamut(rgb));
        let clamped = gamut_clamp_soft([1.5, -0.2, 0.5]);
        assert!(in_srgb_gamut(clamped));
    }

    #[test]
    fn tone_mappers_are_monotonic_and_bounded() {
        for mapper in [
            ToneMapperPlan::Reinhard,
            ToneMapperPlan::AcesFilmic,
            ToneMapperPlan::AgxApprox,
            ToneMapperPlan::NeutralKhronos,
        ] {
            let low = tone_map(mapper, [0.1; 3], 1.0)[0];
            let mid = tone_map(mapper, [1.0; 3], 1.0)[0];
            let high = tone_map(mapper, [100.0; 3], 1.0)[0];
            assert!(low < mid && mid < high, "{mapper:?}");
            assert!(high <= 1.0 && low >= 0.0, "{mapper:?}");
        }
    }

    #[test]
    fn grade_identity_and_saturation() {
        assert!(GradePlan::default().is_identity());
        let rgb = [0.8, 0.2, 0.2];
        let out = GradePlan::default().apply(rgb);
        for i in 0..3 {
            assert!((out[i] - rgb[i]).abs() < 1e-6);
        }
        let grey = GradePlan {
            saturation: 0.0,
            ..GradePlan::default()
        }
        .apply(rgb);
        assert!((grey[0] - grey[1]).abs() < 1e-6);
    }

    #[test]
    fn lut_identity_sampling() {
        let lut = identity_lut(4);
        let out = lut_sample(&lut, 4, [0.25, 0.5, 0.75]).unwrap();
        assert!((out[0] - 0.25).abs() < 1e-6);
        assert!((out[2] - 0.75).abs() < 1e-6);
        assert!(lut_sample(&lut, 3, [0.0; 3]).is_none());
    }

    #[test]
    fn histogram_and_auto_exposure() {
        let lums = vec![0.01, 0.1, 1.0, 10.0];
        let hist = luminance_histogram(&lums, 4, -7.0, 4.0);
        assert_eq!(hist.iter().sum::<u32>(), 4);
        let mult = auto_exposure_multiplier(&lums, 0.5, 0.18);
        assert!(mult > 0.0);
        assert_eq!(auto_exposure_multiplier(&[], 0.5, 0.18), 1.0);
    }

    #[test]
    fn hdr_metadata_and_pq() {
        let meta = HdrMetadataPlan {
            max_mastering_nits: 1000.0,
            min_mastering_nits: 0.0001,
            max_cll_nits: 800.0,
            max_fall_nits: 200.0,
        };
        assert!(meta.validate().is_ok());
        assert!(HdrMetadataPlan {
            max_cll_nits: 2000.0,
            ..meta
        }
        .validate()
        .is_err());
        assert!((pq_encode(1.0) - 1.0).abs() < 1e-4);
        assert!(pq_encode(0.01) > 0.0 && pq_encode(0.01) < pq_encode(0.1));
    }
}
