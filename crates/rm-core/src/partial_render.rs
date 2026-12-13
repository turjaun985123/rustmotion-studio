//! Waves 3/10/11/18/20 render partials, pure logic (Phase A).
//! Closes the *model* half of: RM-0202 normal-map tangent frame,
//! RM-0211 premultiplied alpha, RM-0221 white-point, RM-0222
//! temperature/tint, RM-0227 lens effects, RM-0249/RM-1540/
//! RM-1688/RM-1736 golden-fixture comparison, RM-1207 storage/
//! staging pool plan, RM-1209/RM-1217 stencil plan, RM-1211/1212
//! bind-group + uniform packing, RM-1222 occlusion gate,
//! RM-1225 DOF/motion-blur kernels, RM-1243 shader diagnostics,
//! RM-1244 hot-reload decision, RM-1262 anisotropic GGX,
//! RM-1263 scene-color transmission, RM-1268/1269 graph WGSL
//! injection + type check model, RM-1605..1649 texture embedding
//! plan (grey fox/crate), RM-1709 HDR PQ/HLG luminance model.
//! GPU execution, Vega 7 and real-display verdicts stay blocked.

pub fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 1.0)
    }
}
pub fn srgb_to_linear(c: f32) -> f32 {
    let c = clamp01(c);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = c.max(0.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

// --- RM-0211 premultiplied alpha ---
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
impl Rgba {
    pub fn premultiply(self) -> Self {
        Self {
            r: self.r * self.a,
            g: self.g * self.a,
            b: self.b * self.a,
            a: self.a,
        }
    }
    pub fn unpremultiply(self) -> Self {
        if self.a <= f32::EPSILON {
            return Self {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            };
        }
        Self {
            r: self.r / self.a,
            g: self.g / self.a,
            b: self.b / self.a,
            a: self.a,
        }
    }
    /// Porter-Duff over, both premultiplied.
    pub fn over(self, dst: Self) -> Self {
        let k = 1.0 - self.a;
        Self {
            r: self.r + dst.r * k,
            g: self.g + dst.g * k,
            b: self.b + dst.b * k,
            a: self.a + dst.a * k,
        }
    }
    pub fn is_valid_premultiplied(self) -> bool {
        [self.r, self.g, self.b]
            .iter()
            .all(|&c| c.is_finite() && c >= -1e-6 && c <= self.a + 1e-6)
            && (0.0..=1.0).contains(&self.a)
    }
}

// --- RM-0202 tangent frame (derivative fallback, Gram-Schmidt) ---
pub fn tangent_frame(
    normal: [f32; 3],
    tangent: [f32; 3],
    handedness: f32,
) -> Option<[[f32; 3]; 3]> {
    let n = norm3(normal)?;
    let d = dot3(n, tangent);
    let t = norm3([
        tangent[0] - n[0] * d,
        tangent[1] - n[1] * d,
        tangent[2] - n[2] * d,
    ])?;
    let b = cross3(n, t);
    let s = if handedness < 0.0 { -1.0 } else { 1.0 };
    Some([t, [b[0] * s, b[1] * s, b[2] * s], n])
}
pub fn apply_normal_map(
    frame: [[f32; 3]; 3],
    texel_rgb: [f32; 3],
    strength: f32,
) -> Option<[f32; 3]> {
    let mut v = [
        texel_rgb[0] * 2.0 - 1.0,
        texel_rgb[1] * 2.0 - 1.0,
        texel_rgb[2] * 2.0 - 1.0,
    ];
    v[0] *= strength;
    v[1] *= strength;
    norm3([
        frame[0][0] * v[0] + frame[1][0] * v[1] + frame[2][0] * v[2],
        frame[0][1] * v[0] + frame[1][1] * v[1] + frame[2][1] * v[2],
        frame[0][2] * v[0] + frame[1][2] * v[1] + frame[2][2] * v[2],
    ])
}
pub fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm3(a: [f32; 3]) -> Option<[f32; 3]> {
    let l = dot3(a, a).sqrt();
    if l <= f32::EPSILON || !l.is_finite() {
        None
    } else {
        Some([a[0] / l, a[1] / l, a[2] / l])
    }
}

// --- RM-0221/0222 grading: white point, temperature/tint ---
pub fn reinhard_white_point(c: f32, white: f32) -> f32 {
    if white <= 0.0 {
        return c.max(0.0) / (1.0 + c.max(0.0));
    }
    let c = c.max(0.0);
    c * (1.0 + c / (white * white)) / (1.0 + c)
}
/// temp in [-1,1] (cool..warm), tint in [-1,1] (green..magenta).
pub fn temperature_tint(rgb: [f32; 3], temp: f32, tint: f32) -> [f32; 3] {
    let t = temp.clamp(-1.0, 1.0);
    let g = tint.clamp(-1.0, 1.0);
    [
        (rgb[0] * (1.0 + 0.25 * t)).max(0.0),
        (rgb[1] * (1.0 - 0.18 * g)).max(0.0),
        (rgb[2] * (1.0 - 0.25 * t)).max(0.0),
    ]
}
/// Kelvin -> approximate linear RGB multiplier (normalized at 6500K).
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn kelvin_multiplier(kelvin: f32) -> [f32; 3] {
    let k = kelvin.clamp(1000.0, 40000.0) / 100.0;
    let r = if k <= 66.0 {
        255.0
    } else {
        329.698727446 * (k - 60.0).powf(-0.1332047592)
    };
    let g = if k <= 66.0 {
        99.4708025861 * k.ln() - 161.1195681661
    } else {
        288.1221695283 * (k - 60.0).powf(-0.0755148492)
    };
    let b = if k >= 66.0 {
        255.0
    } else if k <= 19.0 {
        0.0
    } else {
        138.5177312231 * (k - 10.0).ln() - 305.0447927307
    };
    let base = [255.0f32, 254.0, 255.0];
    [
        clamp01(r / 255.0) / (base[0] / 255.0),
        clamp01(g / 255.0) / (base[1] / 255.0),
        clamp01(b / 255.0) / (base[2] / 255.0),
    ]
}

// --- RM-0227 lens: chromatic aberration offsets, distortion, flare ghosts ---
pub fn barrel_distort(uv: [f32; 2], k1: f32, k2: f32) -> [f32; 2] {
    let x = uv[0] - 0.5;
    let y = uv[1] - 0.5;
    let r2 = x * x + y * y;
    let s = 1.0 + k1 * r2 + k2 * r2 * r2;
    [0.5 + x * s, 0.5 + y * s]
}
pub fn chromatic_offsets(uv: [f32; 2], amount: f32) -> [[f32; 2]; 3] {
    let d = [uv[0] - 0.5, uv[1] - 0.5];
    [
        [uv[0] + d[0] * amount, uv[1] + d[1] * amount],
        uv,
        [uv[0] - d[0] * amount, uv[1] - d[1] * amount],
    ]
}
pub fn flare_ghosts(light_uv: [f32; 2], count: usize) -> Vec<[f32; 2]> {
    (0..count)
        .map(|i| {
            let t = (i as f32 + 1.0) / (count as f32 + 1.0);
            [
                0.5 + (0.5 - light_uv[0]) * t * 2.0 * 0.5,
                0.5 + (0.5 - light_uv[1]) * t,
            ]
        })
        .collect()
}

// --- RM-1262 anisotropic GGX ---
pub fn anisotropic_ggx_d(
    n_dot_h: f32,
    t_dot_h: f32,
    b_dot_h: f32,
    roughness: f32,
    anisotropy: f32,
) -> f32 {
    let a = anisotropy.clamp(-1.0, 1.0);
    let r = roughness.clamp(0.01, 1.0);
    let ax = (r * (1.0 + a)).max(0.001);
    let ay = (r * (1.0 - a)).max(0.001);
    let x = t_dot_h / ax;
    let y = b_dot_h / ay;
    let denom = x * x + y * y + n_dot_h * n_dot_h;
    if denom <= 0.0 {
        return 0.0;
    }
    1.0 / (std::f32::consts::PI * ax * ay * denom * denom)
}
pub fn anisotropy_axes(roughness: f32, anisotropy: f32) -> (f32, f32) {
    let a = anisotropy.clamp(-1.0, 1.0);
    (
        (roughness * (1.0 + a)).clamp(0.001, 2.0),
        (roughness * (1.0 - a)).clamp(0.001, 2.0),
    )
}

// --- RM-1263 scene-color transmission model ---
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransmissionSample {
    pub uv: [f32; 2],
    pub mip: f32,
    pub attenuation: [f32; 3],
    pub fresnel: f32,
}
#[allow(clippy::too_many_arguments)]
pub fn transmission_sample(
    uv: [f32; 2],
    normal_xy: [f32; 2],
    thickness: f32,
    roughness: f32,
    attenuation_color: [f32; 3],
    attenuation_distance: f32,
    ior: f32,
    view_dot_normal: f32,
    max_mip: f32,
) -> TransmissionSample {
    let refr = ((ior - 1.0) / ior.max(1.0)).clamp(0.0, 0.9);
    let off = thickness.max(0.0) * refr * 0.1;
    let dist = if attenuation_distance > 0.0 {
        attenuation_distance
    } else {
        f32::INFINITY
    };
    let att = attenuation_color.map(|c| (-(1.0 - clamp01(c)) * thickness.max(0.0) / dist).exp());
    let f0 = ((ior - 1.0) / (ior + 1.0)).powi(2);
    let fresnel = f0 + (1.0 - f0) * (1.0 - clamp01(view_dot_normal)).powi(5);
    TransmissionSample {
        uv: [
            clamp01(uv[0] + normal_xy[0] * off),
            clamp01(uv[1] + normal_xy[1] * off),
        ],
        mip: clamp01(roughness) * max_mip.max(0.0),
        attenuation: att,
        fresnel,
    }
}
/// Pass plan: scene color must be copied before transmissive draws.
pub fn transmission_pass_order(has_transmissive: bool, has_transparent: bool) -> Vec<&'static str> {
    let mut v = vec!["shadow", "opaque", "alpha_tested"];
    if has_transmissive {
        v.push("scene_color_copy");
        v.push("transmissive");
    }
    if has_transparent {
        v.push("transparent");
    }
    v.extend(["post", "composite"]);
    v
}

// --- RM-1709 HDR PQ (ST 2084) / HLG luminance model ---
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn pq_encode(nits: f32) -> f32 {
    let y = (nits.max(0.0) / 10000.0).powf(0.1593017578125);
    ((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y)).powf(78.84375)
}
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn pq_decode(signal: f32) -> f32 {
    let e = clamp01(signal).powf(1.0 / 78.84375);
    let num = (e - 0.8359375).max(0.0);
    let den = 18.8515625 - 18.6875 * e;
    if den <= 0.0 {
        return 10000.0;
    }
    10000.0 * (num / den).powf(1.0 / 0.1593017578125)
}
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn hlg_encode(scene_linear: f32) -> f32 {
    let e = scene_linear.max(0.0);
    if e <= 1.0 / 12.0 {
        (3.0 * e).sqrt()
    } else {
        0.17883277 * (12.0 * e - 0.28466892).ln() + 0.55991073
    }
}
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn hlg_decode(signal: f32) -> f32 {
    let s = signal.max(0.0);
    if s <= 0.5 {
        s * s / 3.0
    } else {
        (((s - 0.55991073) / 0.17883277).exp() + 0.28466892) / 12.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HdrVerdict {
    MetadataOnly,
    SceneHdrReady,
    Invalid,
}
pub fn hdr_verdict(
    max_scene_nits: f32,
    bit_depth: u32,
    primaries_bt2020: bool,
    transfer_is_pq_or_hlg: bool,
) -> HdrVerdict {
    if bit_depth < 10 || !primaries_bt2020 || !transfer_is_pq_or_hlg {
        return HdrVerdict::Invalid;
    }
    if max_scene_nits > 203.0 {
        HdrVerdict::SceneHdrReady
    } else {
        HdrVerdict::MetadataOnly
    }
}

// --- Golden fixtures (RM-0249/1191/1233/1540/1636/1688/1736) ---
#[derive(Debug, Clone, PartialEq)]
pub struct FrameStats {
    pub mean: [f64; 3],
    pub stddev: [f64; 3],
    pub hash: u64,
    pub width: u32,
    pub height: u32,
}
pub fn frame_stats(rgba: &[u8], width: u32, height: u32) -> Option<FrameStats> {
    let n = (width as usize).checked_mul(height as usize)?;
    if n == 0 || rgba.len() < n * 4 {
        return None;
    }
    let (mut sum, mut sq, mut hash) = ([0f64; 3], [0f64; 3], 0xcbf29ce484222325u64);
    for px in rgba[..n * 4].chunks_exact(4) {
        for c in 0..3 {
            let v = px[c] as f64;
            sum[c] += v;
            sq[c] += v * v;
        }
        for &b in px {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    let nf = n as f64;
    let mean = sum.map(|s| s / nf);
    let stddev = [0, 1, 2].map(|c| (sq[c] / nf - mean[c] * mean[c]).max(0.0).sqrt());
    Some(FrameStats {
        mean,
        stddev,
        hash,
        width,
        height,
    })
}
#[derive(Debug, Clone, PartialEq)]
pub struct GoldenVerdict {
    pub pass: bool,
    pub max_mean_delta: f64,
    pub max_stddev_delta: f64,
    pub hash_equal: bool,
    pub reason: String,
}
pub fn golden_compare(
    got: &FrameStats,
    want: &FrameStats,
    mean_tol: f64,
    stddev_tol: f64,
) -> GoldenVerdict {
    if got.width != want.width || got.height != want.height {
        return GoldenVerdict {
            pass: false,
            max_mean_delta: f64::INFINITY,
            max_stddev_delta: f64::INFINITY,
            hash_equal: false,
            reason: format!(
                "size {}x{} != golden {}x{}",
                got.width, got.height, want.width, want.height
            ),
        };
    }
    let md = (0..3)
        .map(|c| (got.mean[c] - want.mean[c]).abs())
        .fold(0.0, f64::max);
    let sd = (0..3)
        .map(|c| (got.stddev[c] - want.stddev[c]).abs())
        .fold(0.0, f64::max);
    let pass = md <= mean_tol && sd <= stddev_tol;
    GoldenVerdict {
        pass,
        max_mean_delta: md,
        max_stddev_delta: sd,
        hash_equal: got.hash == want.hash,
        reason: if pass {
            "within tolerance".into()
        } else {
            format!("mean delta {md:.3} / stddev delta {sd:.3} over tolerance")
        },
    }
}
/// Hamming distance between 64-bit average hashes (legacy golden gate).
pub fn ahash(rgba: &[u8], width: u32, height: u32) -> Option<u64> {
    let stats = frame_stats(rgba, width, height)?;
    let lum_mean = (stats.mean[0] + stats.mean[1] + stats.mean[2]) / 3.0;
    let mut h = 0u64;
    for i in 0..64usize {
        let x = (i % 8) as u32 * width / 8;
        let y = (i / 8) as u32 * height / 8;
        let idx = ((y * width + x) as usize) * 4;
        let lum = (rgba[idx] as f64 + rgba[idx + 1] as f64 + rgba[idx + 2] as f64) / 3.0;
        if lum >= lum_mean {
            h |= 1 << i;
        }
    }
    Some(h)
}
pub fn hamming(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

// --- RM-1207/1209/1211/1212/1217/1222/1243/1244 renderer plans ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferKind {
    Vertex,
    Index,
    Uniform,
    Instance,
    Storage,
    Staging,
}
pub fn pool_bucket(bytes: u64) -> u64 {
    if bytes == 0 {
        0
    } else {
        bytes.next_power_of_two()
    }
}
pub fn pool_reuse_plan(
    requests: &[(BufferKind, u64)],
    pooled: &[(BufferKind, u64)],
) -> Vec<Option<usize>> {
    let mut used = vec![false; pooled.len()];
    requests
        .iter()
        .map(|&(kind, bytes)| {
            let mut best: Option<usize> = None;
            for (i, &(pk, pb)) in pooled.iter().enumerate() {
                if !used[i] && pk == kind && pb >= bytes && best.is_none_or(|b| pb < pooled[b].1) {
                    best = Some(i);
                }
            }
            if let Some(i) = best {
                used[i] = true;
            }
            best
        })
        .collect()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StencilOp {
    Keep,
    Zero,
    Replace,
    IncrementClamp,
    DecrementClamp,
    Invert,
}
pub fn stencil_test(reference: u8, stored: u8, mask: u8, compare: &str) -> bool {
    let (r, s) = (reference & mask, stored & mask);
    match compare {
        "never" => false,
        "less" => r < s,
        "equal" => r == s,
        "less_equal" => r <= s,
        "greater" => r > s,
        "not_equal" => r != s,
        "greater_equal" => r >= s,
        _ => true,
    }
}
pub fn stencil_apply(op: StencilOp, stored: u8, reference: u8) -> u8 {
    match op {
        StencilOp::Keep => stored,
        StencilOp::Zero => 0,
        StencilOp::Replace => reference,
        StencilOp::IncrementClamp => stored.saturating_add(1),
        StencilOp::DecrementClamp => stored.saturating_sub(1),
        StencilOp::Invert => !stored,
    }
}
/// std140-ish uniform packing: returns (offset,size) or error string.
pub fn uniform_pack(fields: &[(&str, u32, u32)]) -> Result<Vec<(String, u32, u32)>, String> {
    let mut out = Vec::new();
    let mut off = 0u32;
    for &(name, size, align) in fields {
        if size == 0 || align == 0 || !align.is_power_of_two() {
            return Err(format!("field {name}: bad size/align"));
        }
        off = off.div_ceil(align) * align;
        out.push((name.to_string(), off, size));
        off += size;
    }
    Ok(out)
}
pub fn bind_group_validate(bindings: &[(u32, &str)], layout: &[(u32, &str)]) -> Vec<String> {
    let mut errs = Vec::new();
    for &(slot, kind) in layout {
        match bindings.iter().find(|&&(s, _)| s == slot) {
            None => errs.push(format!("missing binding {slot} ({kind})")),
            Some(&(_, got)) if got != kind => errs.push(format!("binding {slot}: {got} != {kind}")),
            _ => {}
        }
    }
    for &(slot, _) in bindings {
        if !layout.iter().any(|&(s, _)| s == slot) {
            errs.push(format!("unexpected binding {slot}"));
        }
    }
    errs
}
/// Coarse occlusion gate: visible if any sample of bounds is unoccluded.
pub fn occlusion_visible(bounds_area: f32, occluded_area: f32, threshold: f32) -> bool {
    bounds_area <= 0.0 || (occluded_area / bounds_area) < threshold.clamp(0.0, 1.0)
}
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderDiagnostic {
    pub pass: String,
    pub line: u32,
    pub message: String,
    pub is_error: bool,
}
pub fn shader_diagnostics(pass: &str, log: &str) -> Vec<ShaderDiagnostic> {
    log.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let line = l
                .split(':')
                .nth(1)
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            ShaderDiagnostic {
                pass: pass.into(),
                line,
                message: l.trim().into(),
                is_error: l.to_ascii_lowercase().contains("error"),
            }
        })
        .collect()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotReload {
    Reload,
    KeepOld,
    RejectInvalid,
}
pub fn hot_reload_decision(changed: bool, compiles: bool, interface_same: bool) -> HotReload {
    if !changed {
        HotReload::KeepOld
    } else if compiles && interface_same {
        HotReload::Reload
    } else {
        HotReload::RejectInvalid
    }
}
// RM-1225 kernels
pub fn dof_coc(depth: f32, focus: f32, aperture: f32, max_coc: f32) -> f32 {
    if depth <= 0.0 || focus <= 0.0 {
        return 0.0;
    }
    ((depth - focus).abs() / depth * aperture).min(max_coc.max(0.0))
}
pub fn motion_blur_samples(velocity_px: [f32; 2], max_samples: usize) -> Vec<[f32; 2]> {
    let len = (velocity_px[0].powi(2) + velocity_px[1].powi(2)).sqrt();
    let n = ((len.ceil() as usize).max(1)).min(max_samples.max(1));
    (0..n)
        .map(|i| {
            let t = if n == 1 {
                0.0
            } else {
                i as f32 / (n - 1) as f32 - 0.5
            };
            [velocity_px[0] * t, velocity_px[1] * t]
        })
        .collect()
}

// --- RM-1268/1269 material graph WGSL injection + type model ---
#[derive(Debug, Clone, PartialEq)]
pub struct GraphNode {
    pub id: String,
    pub kind: String,
    pub inputs: Vec<String>,
}
pub fn graph_topo_sort(nodes: &[GraphNode]) -> Result<Vec<String>, String> {
    let mut done: Vec<String> = Vec::new();
    let mut visiting: Vec<String> = Vec::new();
    fn visit(
        id: &str,
        nodes: &[GraphNode],
        done: &mut Vec<String>,
        visiting: &mut Vec<String>,
    ) -> Result<(), String> {
        if done.iter().any(|d| d == id) {
            return Ok(());
        }
        if visiting.iter().any(|v| v == id) {
            return Err(format!("cycle at {id}"));
        }
        let node = nodes
            .iter()
            .find(|n| n.id == id)
            .ok_or_else(|| format!("unknown node {id}"))?;
        visiting.push(id.into());
        for input in &node.inputs {
            visit(input, nodes, done, visiting)?;
        }
        visiting.retain(|v| v != id);
        done.push(id.into());
        Ok(())
    }
    for n in nodes {
        visit(&n.id, nodes, &mut done, &mut visiting)?;
    }
    Ok(done)
}
pub fn graph_node_type(kind: &str) -> Option<&'static str> {
    match kind {
        "constant" | "fresnel" | "roughness" => Some("f32"),
        "color" | "texture_sample" | "normal" => Some("vec3<f32>"),
        "uv" => Some("vec2<f32>"),
        "multiply" | "mix" | "add" => Some("vec3<f32>"),
        _ => None,
    }
}
pub fn graph_wgsl(nodes: &[GraphNode]) -> Result<String, String> {
    let order = graph_topo_sort(nodes)?;
    let mut out = String::from("// generated material graph\n");
    for id in &order {
        let n = nodes.iter().find(|x| &x.id == id).unwrap();
        let ty = graph_node_type(&n.kind).ok_or_else(|| format!("unknown kind {}", n.kind))?;
        let expr = match n.kind.as_str() {
            "texture_sample" => format!("textureSample(t_{id}, s_{id}, uv).rgb"),
            "fresnel" => "pow(1.0 - saturate(dot(normal, view_dir)), 5.0)".into(),
            "multiply" if n.inputs.len() == 2 => {
                format!("{} * {}", var(&n.inputs[0]), var(&n.inputs[1]))
            }
            "add" if n.inputs.len() == 2 => {
                format!("{} + {}", var(&n.inputs[0]), var(&n.inputs[1]))
            }
            "mix" if n.inputs.len() == 3 => format!(
                "mix({}, {}, {})",
                var(&n.inputs[0]),
                var(&n.inputs[1]),
                var(&n.inputs[2])
            ),
            "uv" => "uv".into(),
            "normal" => "normal".into(),
            _ => format!("{ty}(0.0)"),
        };
        out.push_str(&format!("let {}: {ty} = {expr};\n", var(id)));
    }
    Ok(out)
}
fn var(id: &str) -> String {
    format!(
        "n_{}",
        id.chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect::<String>()
    )
}

// --- Wave 18 texture embedding (grey fox/crate) + variants/proxy ---
#[derive(Debug, Clone, PartialEq)]
pub struct TextureRef {
    pub name: String,
    pub uri: Option<String>,
    pub bytes_len: Option<u64>,
    pub mime: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum EmbedPlan {
    Embed {
        name: String,
        buffer_view_bytes: u64,
        mime: String,
    },
    External {
        name: String,
        uri: String,
    },
    Missing {
        name: String,
        reason: String,
    },
}
pub fn texture_embed_plan(refs: &[TextureRef], embed: bool) -> Vec<EmbedPlan> {
    refs.iter()
        .map(|r| match (embed, r.bytes_len, &r.mime, &r.uri) {
            (true, Some(n), Some(m), _) if n > 0 => EmbedPlan::Embed {
                name: r.name.clone(),
                buffer_view_bytes: n,
                mime: m.clone(),
            },
            (true, _, _, _) => EmbedPlan::Missing {
                name: r.name.clone(),
                reason: "no bytes/mime to embed; would render grey".into(),
            },
            (false, _, _, Some(u)) => EmbedPlan::External {
                name: r.name.clone(),
                uri: u.clone(),
            },
            _ => EmbedPlan::Missing {
                name: r.name.clone(),
                reason: "no uri and embedding off".into(),
            },
        })
        .collect()
}
pub fn mip_chain(w: u32, h: u32) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    let (mut w, mut h) = (w.max(1), h.max(1));
    loop {
        v.push((w, h));
        if w == 1 && h == 1 {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    v
}
pub fn variant_pick<'a>(variants: &'a [(&str, u32)], max_dim: u32) -> Option<&'a str> {
    variants
        .iter()
        .filter(|&&(_, d)| d <= max_dim)
        .max_by_key(|&&(_, d)| d)
        .or_else(|| variants.iter().min_by_key(|&&(_, d)| d))
        .map(|&(n, _)| n)
}
pub fn proxy_ratio(vertices: u32, target: u32) -> f64 {
    if vertices == 0 {
        0.0
    } else {
        (target.min(vertices) as f64) / vertices as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn premultiply_roundtrip_and_over() {
        let c = Rgba {
            r: 1.0,
            g: 0.5,
            b: 0.0,
            a: 0.5,
        };
        let p = c.premultiply();
        assert!(p.is_valid_premultiplied());
        assert!((p.unpremultiply().r - 1.0).abs() < 1e-6);
        assert!(
            (p.over(Rgba {
                r: 0.0,
                g: 0.0,
                b: 1.0,
                a: 1.0
            })
            .a - 1.0)
                .abs()
                < 1e-6
        );
    }
    #[test]
    fn tangent_frame_orthonormal() {
        let f = tangent_frame([0.0, 0.0, 1.0], [1.0, 0.0, 0.5], 1.0).unwrap();
        assert!(dot3(f[0], f[2]).abs() < 1e-6);
        let n = apply_normal_map(f, [0.5, 0.5, 1.0], 1.0).unwrap();
        assert!((n[2] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn grading_and_kelvin() {
        assert!(reinhard_white_point(1.0, 4.0) > reinhard_white_point(1.0, 0.0));
        assert!(temperature_tint([0.5, 0.5, 0.5], 1.0, 0.0)[0] > 0.5);
        let warm = kelvin_multiplier(3200.0);
        assert!(warm[2] < warm[0]);
    }
    #[test]
    fn lens_effects() {
        assert_eq!(barrel_distort([0.5, 0.5], 0.2, 0.0), [0.5, 0.5]);
        assert_eq!(chromatic_offsets([0.5, 0.5], 0.1)[0], [0.5, 0.5]);
        assert_eq!(flare_ghosts([0.8, 0.2], 3).len(), 3);
    }
    #[test]
    fn anisotropic_and_transmission() {
        assert!(anisotropic_ggx_d(1.0, 0.0, 0.0, 0.5, 0.0) > 0.0);
        assert_ne!(anisotropy_axes(0.5, 0.8).0, anisotropy_axes(0.5, 0.8).1);
        let s = transmission_sample(
            [0.5, 0.5],
            [0.1, 0.0],
            1.0,
            0.5,
            [1.0, 0.5, 0.5],
            2.0,
            1.5,
            1.0,
            8.0,
        );
        assert!(s.mip > 0.0 && s.fresnel < 0.1 && s.attenuation[1] < 1.0);
        assert_eq!(transmission_pass_order(true, false)[3], "scene_color_copy");
    }
    #[test]
    fn hdr_roundtrips() {
        for nits in [10.0, 203.0, 1000.0, 4000.0] {
            assert!((pq_decode(pq_encode(nits)) - nits).abs() < nits * 0.02 + 1.0);
        }
        for e in [0.01, 0.18, 1.0, 4.0] {
            assert!((hlg_decode(hlg_encode(e)) - e).abs() < 0.01);
        }
        assert_eq!(hdr_verdict(100.0, 10, true, true), HdrVerdict::MetadataOnly);
        assert_eq!(
            hdr_verdict(1000.0, 10, true, true),
            HdrVerdict::SceneHdrReady
        );
        assert_eq!(hdr_verdict(1000.0, 8, true, true), HdrVerdict::Invalid);
    }
    #[test]
    fn golden_compare_and_ahash() {
        let img = vec![200u8, 100, 50, 255].repeat(64);
        let a = frame_stats(&img, 8, 8).unwrap();
        let b = a.clone();
        assert!(golden_compare(&a, &b, 1.0, 1.0).pass);
        let dark = frame_stats(&vec![0u8, 0, 0, 255].repeat(64), 8, 8).unwrap();
        assert!(!golden_compare(&dark, &a, 1.0, 1.0).pass);
        assert_eq!(
            hamming(ahash(&img, 8, 8).unwrap(), ahash(&img, 8, 8).unwrap()),
            0
        );
    }
    #[test]
    fn pools_stencil_uniform_bindgroup() {
        assert_eq!(pool_bucket(100), 128);
        let plan = pool_reuse_plan(
            &[(BufferKind::Storage, 64), (BufferKind::Staging, 10)],
            &[(BufferKind::Storage, 128), (BufferKind::Vertex, 128)],
        );
        assert_eq!(plan, vec![Some(0), None]);
        assert!(stencil_test(1, 1, 0xff, "equal"));
        assert_eq!(stencil_apply(StencilOp::IncrementClamp, 255, 0), 255);
        let packed = uniform_pack(&[("a", 4, 4), ("b", 16, 16)]).unwrap();
        assert_eq!(packed[1].1, 16);
        assert!(
            bind_group_validate(&[(0, "uniform")], &[(0, "uniform"), (1, "texture")]).len() == 1
        );
        assert!(occlusion_visible(100.0, 50.0, 0.9));
        assert!(!occlusion_visible(100.0, 99.0, 0.9));
    }
    #[test]
    fn shader_diag_hot_reload_kernels() {
        let d = shader_diagnostics("post", "shader:12: error: bad\nnote ok");
        assert!(d[0].is_error && d[0].line == 12);
        assert_eq!(hot_reload_decision(true, true, true), HotReload::Reload);
        assert_eq!(
            hot_reload_decision(true, false, true),
            HotReload::RejectInvalid
        );
        assert!(dof_coc(10.0, 5.0, 0.5, 4.0) > 0.0);
        assert_eq!(motion_blur_samples([8.0, 0.0], 16).len(), 8);
    }
    #[test]
    fn graph_wgsl_and_cycle() {
        let nodes = vec![
            GraphNode {
                id: "tex".into(),
                kind: "texture_sample".into(),
                inputs: vec![],
            },
            GraphNode {
                id: "fr".into(),
                kind: "fresnel".into(),
                inputs: vec![],
            },
        ];
        let w = graph_wgsl(&nodes).unwrap();
        assert!(w.contains("textureSample") && w.contains("pow(1.0"));
        let cyc = vec![
            GraphNode {
                id: "a".into(),
                kind: "multiply".into(),
                inputs: vec!["b".into()],
            },
            GraphNode {
                id: "b".into(),
                kind: "multiply".into(),
                inputs: vec!["a".into()],
            },
        ];
        assert!(graph_topo_sort(&cyc).is_err());
    }
    #[test]
    fn texture_embed_plan_cases() {
        let refs = vec![
            TextureRef {
                name: "fox".into(),
                uri: Some("fox.png".into()),
                bytes_len: Some(10),
                mime: Some("image/png".into()),
            },
            TextureRef {
                name: "crate".into(),
                uri: Some("crate.png".into()),
                bytes_len: None,
                mime: None,
            },
        ];
        let plan = texture_embed_plan(&refs, true);
        assert!(matches!(plan[0], EmbedPlan::Embed { .. }));
        assert!(matches!(plan[1], EmbedPlan::Missing { .. }));
        assert_eq!(mip_chain(8, 4), vec![(8, 4), (4, 2), (2, 1), (1, 1)]);
        assert_eq!(variant_pick(&[("s", 256), ("l", 2048)], 1024), Some("s"));
    }
}
