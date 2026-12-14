//! Write-only domain C depth: one substantive, tested algorithm
//! per workstream C01..C20, filling implementation gaps the
//! render pack named as remaining (prefab variants, normal
//! matrices, morph/skinned bounds, material-graph compile,
//! compression sizing, SH irradiance, contact shadows,
//! anamorphic/tilt-shift, Hi-Z occlusion, indirect draws, pass
//! fusion, backend negotiation/downgrade, SSR/SSAO kernels,
//! calibration, particle depth sort, terrain splat/LOD, Bangla
//! cluster segmentation, timestamp plans, backend comparison).
//! Pure CPU reference logic; GPU execution and look verdicts
//! stay with CI llvmpipe and the user's Vega 7 PC.

use std::collections::BTreeMap;

// C01 scene graph: prefab variant override application.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteCPrefabVariant {
    pub overrides: BTreeMap<String, f64>,
    pub removed: Vec<String>,
}

/// Apply a variant to prefab defaults; unknown override keys and
/// removing a missing key are reported, never silently dropped.
pub fn write_c_apply_variant(
    defaults: &BTreeMap<String, f64>,
    variant: &WriteCPrefabVariant,
) -> (BTreeMap<String, f64>, Vec<String>) {
    let mut out = defaults.clone();
    let mut issues = Vec::new();
    for (k, v) in &variant.overrides {
        if out.contains_key(k) {
            out.insert(k.clone(), *v);
        } else {
            issues.push(format!("override for unknown key {k}"));
        }
    }
    for k in &variant.removed {
        if out.remove(k).is_none() {
            issues.push(format!("removing missing key {k}"));
        }
    }
    (out, issues)
}

// C02 transforms: normal matrix = inverse-transpose of upper 3x3.
pub fn write_c_normal_matrix(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    // Cofactor matrix divided by det equals inverse-transpose.
    let cof = |r: usize, c: usize| {
        let rows: Vec<usize> = (0..3).filter(|x| *x != r).collect();
        let cols: Vec<usize> = (0..3).filter(|x| *x != c).collect();
        let minor =
            m[rows[0]][cols[0]] * m[rows[1]][cols[1]] - m[rows[0]][cols[1]] * m[rows[1]][cols[0]];
        if (r + c).is_multiple_of(2) {
            minor
        } else {
            -minor
        }
    };
    Some([
        [cof(0, 0) / det, cof(0, 1) / det, cof(0, 2) / det],
        [cof(1, 0) / det, cof(1, 1) / det, cof(1, 2) / det],
        [cof(2, 0) / det, cof(2, 1) / det, cof(2, 2) / det],
    ])
}

// C03 geometry: morph blend + skinned bounds expansion.
pub fn write_c_morph_blend(base: [f64; 3], targets: &[[f64; 3]], weights: &[f64]) -> [f64; 3] {
    let mut out = base;
    for (t, w) in targets.iter().zip(weights.iter()) {
        let w = if w.is_finite() {
            w.clamp(0.0, 1.0)
        } else {
            0.0
        };
        for i in 0..3 {
            out[i] += (t[i] - base[i]) * w;
        }
    }
    out
}

/// Conservative skinned AABB: expand bind bounds by the largest
/// joint displacement so culling never clips a posed limb.
pub fn write_c_skinned_bounds(
    min: [f64; 3],
    max: [f64; 3],
    joint_displacements: &[[f64; 3]],
) -> ([f64; 3], [f64; 3]) {
    let mut lo = min;
    let mut hi = max;
    for d in joint_displacements {
        for i in 0..3 {
            lo[i] = lo[i].min(min[i] + d[i]);
            hi[i] = hi[i].max(max[i] + d[i]);
        }
    }
    (lo, hi)
}

// C04 materials: graph compile (topological order, cycle check).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCGraphNode {
    pub name: String,
    pub inputs: Vec<String>,
}

pub fn write_c_compile_graph(nodes: &[WriteCGraphNode]) -> Result<Vec<String>, String> {
    let mut order: Vec<String> = Vec::new();
    let mut state: BTreeMap<&str, u8> = BTreeMap::new(); // 1 visiting, 2 done
    fn visit<'a>(
        name: &'a str,
        nodes: &'a [WriteCGraphNode],
        state: &mut BTreeMap<&'a str, u8>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        match state.get(name) {
            Some(2) => return Ok(()),
            Some(1) => return Err(format!("material graph cycle at {name}")),
            _ => {}
        }
        let node = nodes
            .iter()
            .find(|n| n.name == name)
            .ok_or_else(|| format!("unknown graph node {name}"))?;
        state.insert(name, 1);
        for input in &node.inputs {
            visit(input, nodes, state, order)?;
        }
        state.insert(name, 2);
        order.push(name.to_string());
        Ok(())
    }
    for node in nodes {
        visit(&node.name, nodes, &mut state, &mut order)?;
    }
    Ok(order)
}

// C05 textures: block-compression size estimate incl. mip tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCCompression {
    Bc7,     // 16 bytes per 4x4 block
    Etc2,    // 8 bytes per 4x4 (RGB)
    Astc6x6, // 16 bytes per 6x6 block
    Rgba8,
}

pub fn write_c_compressed_bytes(
    width: u32,
    height: u32,
    format: WriteCCompression,
    mips: bool,
) -> u64 {
    let level = |w: u32, h: u32| -> u64 {
        match format {
            WriteCCompression::Bc7 => u64::from(w.div_ceil(4) * h.div_ceil(4)) * 16,
            WriteCCompression::Etc2 => u64::from(w.div_ceil(4) * h.div_ceil(4)) * 8,
            WriteCCompression::Astc6x6 => u64::from(w.div_ceil(6) * h.div_ceil(6)) * 16,
            WriteCCompression::Rgba8 => u64::from(w) * u64::from(h) * 4,
        }
    };
    let mut total = level(width, height);
    if mips {
        let (mut w, mut h) = (width, height);
        while w > 1 || h > 1 {
            w = (w / 2).max(1);
            h = (h / 2).max(1);
            total += level(w, h);
            if w == 1 && h == 1 {
                break;
            }
        }
    }
    total
}

// C06 lighting: L0+L1 spherical-harmonics irradiance.
pub fn write_c_sh_irradiance(coeffs: [[f64; 3]; 4], normal: [f64; 3]) -> [f64; 3] {
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if len < 1e-9 {
        return [0.0; 3];
    }
    let n = [normal[0] / len, normal[1] / len, normal[2] / len];
    // Cosine-lobe convolution constants for bands 0 and 1.
    let basis = [
        0.282_095,
        0.488_603 * n[1],
        0.488_603 * n[2],
        0.488_603 * n[0],
    ];
    let band = [
        std::f64::consts::PI,
        2.0 * std::f64::consts::PI / 3.0,
        2.0 * std::f64::consts::PI / 3.0,
        2.0 * std::f64::consts::PI / 3.0,
    ];
    let mut out = [0.0; 3];
    for i in 0..4 {
        for c in 0..3 {
            out[c] += coeffs[i][c] * basis[i] * band[i];
        }
    }
    [out[0].max(0.0), out[1].max(0.0), out[2].max(0.0)]
}

// C07 shadows: screen-space contact shadow march over heights.
pub fn write_c_contact_shadow(
    heights: &[f64],
    start: usize,
    light_dir: f64, // height rise per step toward the light
    steps: usize,
) -> f64 {
    let origin = match heights.get(start) {
        Some(h) => *h,
        None => return 1.0,
    };
    for step in 1..=steps {
        let idx = start + step;
        let h = match heights.get(idx) {
            Some(h) => *h,
            None => break,
        };
        let ray_h = origin + light_dir * step as f64;
        if h > ray_h {
            // Soft edge: deeper penetration, darker contact.
            return (1.0 - ((h - ray_h) * 2.0).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        }
    }
    1.0
}

// C08 cameras: anamorphic squeeze + tilt-shift blur band.
pub fn write_c_anamorphic_fov_x(fov_y_deg: f64, aspect: f64, squeeze: f64) -> f64 {
    let squeeze = if squeeze.is_finite() && squeeze > 0.0 {
        squeeze
    } else {
        1.0
    };
    let half_y = (fov_y_deg.to_radians() / 2.0).tan();
    2.0 * (half_y * aspect * squeeze).atan().to_degrees()
}

/// Blur amount 0..1 for tilt-shift: sharp inside the focus band.
pub fn write_c_tilt_shift_blur(y01: f64, focus_y: f64, band: f64) -> f64 {
    let d = (y01.clamp(0.0, 1.0) - focus_y.clamp(0.0, 1.0)).abs();
    let band = band.clamp(0.01, 1.0);
    ((d - band / 2.0) / band).clamp(0.0, 1.0)
}

// C09 culling: Hi-Z occlusion test (conservative).
/// Visible unless the object's nearest depth is behind the
/// farthest occluder depth recorded over its screen footprint.
pub fn write_c_hiz_visible(object_near_depth: f64, hiz_max_depth: f64) -> bool {
    !object_near_depth.is_finite()
        || !hiz_max_depth.is_finite()
        || object_near_depth <= hiz_max_depth
}

// C10 instancing: indirect draw compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteCIndirectDraw {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub first_instance: u32,
}

/// Compact per-batch instance counts into indirect draws,
/// dropping empty batches and packing instance offsets.
pub fn write_c_compact_indirect(
    batches: &[(u32, u32)], // (index_count, instance_count)
) -> Vec<WriteCIndirectDraw> {
    let mut out = Vec::new();
    let mut first_instance = 0u32;
    for (index_count, instance_count) in batches {
        if *instance_count == 0 || *index_count == 0 {
            continue;
        }
        out.push(WriteCIndirectDraw {
            index_count: *index_count,
            instance_count: *instance_count,
            first_index: 0,
            first_instance,
        });
        first_instance += instance_count;
    }
    out
}

// C11 render graph: pass fusion decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteCPassShape {
    pub writes_depth: bool,
    pub reads_depth: bool,
    pub fullscreen: bool,
    pub side_effects: bool,
}

/// Two adjacent passes may fuse only when the second is a
/// fullscreen consumer of the first's color, neither touches
/// depth in a conflicting way, and neither has side effects.
pub fn write_c_can_fuse(a: WriteCPassShape, b: WriteCPassShape) -> bool {
    b.fullscreen
        && !a.side_effects
        && !b.side_effects
        && !(a.writes_depth && b.reads_depth)
        && !b.writes_depth
}

// C12 WebGPU: feature negotiation against adapter support.
pub fn write_c_negotiate_features(
    requested: &[&str],
    supported: &[&str],
    required: &[&str],
) -> Result<Vec<String>, Vec<String>> {
    let missing: Vec<String> = required
        .iter()
        .filter(|r| !supported.contains(r))
        .map(|r| r.to_string())
        .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(requested
        .iter()
        .filter(|r| supported.contains(r))
        .map(|r| r.to_string())
        .collect())
}

// C13 WebGL2: downgrade transform with named shader losses.
pub fn write_c_webgl2_downgrade(features: &[&str]) -> (Vec<String>, Vec<String>) {
    let mut kept = Vec::new();
    let mut losses = Vec::new();
    for f in features {
        match *f {
            "compute" => losses.push("compute -> fragment passes".to_string()),
            "storage-buffer" => losses.push("storage buffers -> textures/UBO".to_string()),
            "timestamp-query" => losses.push("timestamp queries unavailable".to_string()),
            "subgroup" => losses.push("subgroup ops -> scalar".to_string()),
            other => kept.push(other.to_string()),
        }
    }
    (kept, losses)
}

// C14 post: deterministic SSAO kernel + SSR step budget.
pub fn write_c_ssao_kernel(samples: usize, seed: u64) -> Vec<[f64; 3]> {
    let mut state = if seed == 0 { 0x9e37_79b9 } else { seed };
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 10_000) as f64 / 10_000.0
    };
    (0..samples)
        .map(|i| {
            let v = [next() * 2.0 - 1.0, next() * 2.0 - 1.0, next()];
            let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
            // Accelerating distribution: more samples near origin.
            let scale = 0.1 + 0.9 * ((i as f64 / samples.max(1) as f64).powi(2));
            [v[0] / len * scale, v[1] / len * scale, v[2] / len * scale]
        })
        .collect()
}

/// SSR march steps needed to cross `distance` with geometric
/// step growth; capped so a grazing ray cannot loop forever.
pub fn write_c_ssr_steps(distance: f64, start_step: f64, growth: f64, cap: usize) -> usize {
    if distance <= 0.0 || start_step <= 0.0 {
        return 0;
    }
    let growth = growth.max(1.0);
    let (mut covered, mut step, mut n) = (0.0, start_step, 0usize);
    while covered < distance && n < cap {
        covered += step;
        step *= growth;
        n += 1;
    }
    n
}

// C15 color: display calibration matrix + delta-E (CIE76 approx).
pub fn write_c_apply_calibration(rgb: [f64; 3], m: [[f64; 3]; 3]) -> [f64; 3] {
    [
        (m[0][0] * rgb[0] + m[0][1] * rgb[1] + m[0][2] * rgb[2]).clamp(0.0, 1.0),
        (m[1][0] * rgb[0] + m[1][1] * rgb[1] + m[1][2] * rgb[2]).clamp(0.0, 1.0),
        (m[2][0] * rgb[0] + m[2][1] * rgb[1] + m[2][2] * rgb[2]).clamp(0.0, 1.0),
    ]
}

pub fn write_c_delta_e(lab_a: [f64; 3], lab_b: [f64; 3]) -> f64 {
    ((lab_a[0] - lab_b[0]).powi(2) + (lab_a[1] - lab_b[1]).powi(2) + (lab_a[2] - lab_b[2]).powi(2))
        .sqrt()
}

// C16 particles: back-to-front depth sort for transparency.
pub fn write_c_sort_by_depth(depths: &[f64]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..depths.len()).collect();
    idx.sort_by(|a, b| {
        depths[*b]
            .partial_cmp(&depths[*a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
    idx
}

// C17 terrain: splat weight normalization + LOD morph factor.
pub fn write_c_normalize_splat(weights: &[f64]) -> Vec<f64> {
    let clean: Vec<f64> = weights
        .iter()
        .map(|w| if w.is_finite() && *w > 0.0 { *w } else { 0.0 })
        .collect();
    let sum: f64 = clean.iter().sum();
    if sum <= 0.0 {
        // No signal: first layer fully, never NaN weights.
        let mut out = vec![0.0; weights.len()];
        if let Some(first) = out.first_mut() {
            *first = 1.0;
        }
        return out;
    }
    clean.iter().map(|w| w / sum).collect()
}

pub fn write_c_terrain_morph(distance: f64, lod_start: f64, lod_end: f64) -> f64 {
    if lod_end <= lod_start {
        return if distance >= lod_end { 1.0 } else { 0.0 };
    }
    ((distance - lod_start) / (lod_end - lod_start)).clamp(0.0, 1.0)
}

// C18 text: Bangla grapheme-cluster segmentation.
/// Combining marks (vowel signs, nukta, chandrabindu) and
/// virama conjuncts stay with their base consonant, so shaping
/// and cursor movement never split a conjunct like ক্ষ.
pub fn write_c_bangla_clusters(text: &str) -> Vec<String> {
    fn is_combining(c: char) -> bool {
        matches!(c,
            '\u{0981}'..='\u{0983}'   // chandrabindu, anusvara, visarga
            | '\u{09BC}'              // nukta
            | '\u{09BE}'..='\u{09C4}' // vowel signs aa..vocalic
            | '\u{09C7}'..='\u{09C8}' // e, ai
            | '\u{09CB}'..='\u{09CD}' // o, ou, virama
            | '\u{09D7}'              // au length mark
            | '\u{09E2}'..='\u{09E3}' // vocalic signs
            | '\u{200C}'..='\u{200D}' // ZWNJ/ZWJ stay attached
        )
    }
    let mut clusters: Vec<String> = Vec::new();
    let mut prev_virama = false;
    for c in text.chars() {
        if clusters.is_empty() || (!is_combining(c) && !prev_virama) {
            clusters.push(c.to_string());
        } else if let Some(last) = clusters.last_mut() {
            last.push(c);
        }
        prev_virama = c == '\u{09CD}';
    }
    clusters
}

// C19 perf: timestamp query plan over named passes.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteCTimestampPlan {
    pub queries: usize,
    pub pass_names: Vec<String>,
    pub budget_ms: f64,
    pub over_budget: bool,
}

pub fn write_c_timestamp_plan(passes: &[(&str, f64)], budget_ms: f64) -> WriteCTimestampPlan {
    let total: f64 = passes.iter().map(|(_, ms)| ms.max(0.0)).sum();
    WriteCTimestampPlan {
        queries: passes.len() * 2,
        pass_names: passes.iter().map(|(n, _)| n.to_string()).collect(),
        budget_ms,
        over_budget: total > budget_ms,
    }
}

// C20 verification: cross-backend frame comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteCBackendDiff {
    pub mean_abs: f64,
    pub max_abs: u8,
    pub psnr_db: f64,
    pub within_tolerance: bool,
}

pub fn write_c_compare_frames(a: &[u8], b: &[u8], mean_tol: f64) -> Option<WriteCBackendDiff> {
    if a.is_empty() || a.len() != b.len() {
        return None;
    }
    let mut sum = 0u64;
    let mut sq = 0f64;
    let mut max_abs = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        let d = x.abs_diff(*y);
        sum += u64::from(d);
        sq += f64::from(d) * f64::from(d);
        max_abs = max_abs.max(d);
    }
    let mean_abs = sum as f64 / a.len() as f64;
    let mse = sq / a.len() as f64;
    let psnr_db = if mse <= 0.0 {
        f64::INFINITY
    } else {
        10.0 * (255.0f64.powi(2) / mse).log10()
    };
    Some(WriteCBackendDiff {
        mean_abs,
        max_abs,
        psnr_db,
        within_tolerance: mean_abs <= mean_tol,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c01_variant_reports_unknown_keys() {
        let defaults: BTreeMap<String, f64> = [("hp".into(), 10.0), ("speed".into(), 2.0)]
            .into_iter()
            .collect();
        let variant = WriteCPrefabVariant {
            overrides: [("hp".into(), 20.0), ("mana".into(), 5.0)]
                .into_iter()
                .collect(),
            removed: vec!["speed".into(), "ghost".into()],
        };
        let (out, issues) = write_c_apply_variant(&defaults, &variant);
        assert_eq!(out.get("hp"), Some(&20.0));
        assert!(!out.contains_key("speed"));
        assert_eq!(issues.len(), 2);
    }

    #[test]
    fn c02_normal_matrix_handles_nonuniform_scale() {
        // Scale x by 2: normals must scale x by 1/2.
        let n = write_c_normal_matrix([[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
        assert!((n[0][0] - 0.5).abs() < 1e-12);
        assert!(write_c_normal_matrix([[0.0; 3]; 3]).is_none());
    }

    #[test]
    fn c03_morph_and_skinned_bounds() {
        let p = write_c_morph_blend([0.0, 0.0, 0.0], &[[2.0, 0.0, 0.0]], &[0.5]);
        assert!((p[0] - 1.0).abs() < 1e-12);
        let (lo, hi) = write_c_skinned_bounds(
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            &[[0.0, 2.0, 0.0], [-1.0, 0.0, 0.0]],
        );
        assert_eq!(lo, [-1.0, 0.0, 0.0]);
        assert_eq!(hi, [1.0, 3.0, 1.0]);
    }

    #[test]
    fn c04_graph_compile_order_and_cycle() {
        let nodes = vec![
            WriteCGraphNode {
                name: "out".into(),
                inputs: vec!["mix".into()],
            },
            WriteCGraphNode {
                name: "mix".into(),
                inputs: vec!["tex".into(), "color".into()],
            },
            WriteCGraphNode {
                name: "tex".into(),
                inputs: vec![],
            },
            WriteCGraphNode {
                name: "color".into(),
                inputs: vec![],
            },
        ];
        let order = write_c_compile_graph(&nodes).unwrap();
        assert!(order.iter().position(|n| n == "tex") < order.iter().position(|n| n == "mix"));
        assert_eq!(order.last().map(String::as_str), Some("out"));
        let cyclic = vec![
            WriteCGraphNode {
                name: "a".into(),
                inputs: vec!["b".into()],
            },
            WriteCGraphNode {
                name: "b".into(),
                inputs: vec!["a".into()],
            },
        ];
        assert!(write_c_compile_graph(&cyclic).is_err());
    }

    #[test]
    fn c05_compression_sizes() {
        assert_eq!(
            write_c_compressed_bytes(4, 4, WriteCCompression::Bc7, false),
            16
        );
        assert_eq!(
            write_c_compressed_bytes(4, 4, WriteCCompression::Etc2, false),
            8
        );
        assert_eq!(
            write_c_compressed_bytes(6, 6, WriteCCompression::Astc6x6, false),
            16
        );
        let with_mips = write_c_compressed_bytes(256, 256, WriteCCompression::Bc7, true);
        let without = write_c_compressed_bytes(256, 256, WriteCCompression::Bc7, false);
        assert!(with_mips > without);
        // Mip chain adds roughly a third, never doubles.
        assert!(with_mips < without * 2);
    }

    #[test]
    fn c06_sh_constant_light_is_uniform() {
        let coeffs = [[1.0, 0.5, 0.25], [0.0; 3], [0.0; 3], [0.0; 3]];
        let up = write_c_sh_irradiance(coeffs, [0.0, 1.0, 0.0]);
        let side = write_c_sh_irradiance(coeffs, [1.0, 0.0, 0.0]);
        assert!((up[0] - side[0]).abs() < 1e-9);
        assert!(up[0] > up[1] && up[1] > up[2]);
        assert_eq!(write_c_sh_irradiance(coeffs, [0.0; 3]), [0.0; 3]);
    }

    #[test]
    fn c07_c08_c09_shadow_camera_hiz() {
        assert_eq!(write_c_contact_shadow(&[0.0, 0.0, 0.0], 0, 0.5, 2), 1.0);
        assert!(write_c_contact_shadow(&[0.0, 2.0], 0, 0.1, 1) < 0.1);
        let plain = write_c_anamorphic_fov_x(50.0, 16.0 / 9.0, 1.0);
        let squeezed = write_c_anamorphic_fov_x(50.0, 16.0 / 9.0, 1.33);
        assert!(squeezed > plain);
        assert_eq!(write_c_tilt_shift_blur(0.5, 0.5, 0.2), 0.0);
        assert_eq!(write_c_tilt_shift_blur(0.0, 0.5, 0.2), 1.0);
        assert!(write_c_hiz_visible(5.0, 10.0));
        assert!(!write_c_hiz_visible(15.0, 10.0));
        assert!(write_c_hiz_visible(f64::NAN, 10.0)); // conservative
    }

    #[test]
    fn c10_c11_indirect_and_fusion() {
        let draws = write_c_compact_indirect(&[(36, 10), (36, 0), (12, 5)]);
        assert_eq!(draws.len(), 2);
        assert_eq!(draws[1].first_instance, 10);
        let color = WriteCPassShape {
            writes_depth: false,
            reads_depth: false,
            fullscreen: false,
            side_effects: false,
        };
        let post = WriteCPassShape {
            writes_depth: false,
            reads_depth: false,
            fullscreen: true,
            side_effects: false,
        };
        assert!(write_c_can_fuse(color, post));
        let depth_writer = WriteCPassShape {
            writes_depth: true,
            ..color
        };
        let depth_reader = WriteCPassShape {
            reads_depth: true,
            ..post
        };
        assert!(!write_c_can_fuse(depth_writer, depth_reader));
    }

    #[test]
    fn c12_c13_negotiation_and_downgrade() {
        let ok = write_c_negotiate_features(&["compute", "subgroup"], &["compute"], &["compute"])
            .unwrap();
        assert_eq!(ok, vec!["compute".to_string()]);
        assert!(write_c_negotiate_features(&[], &[], &["compute"]).is_err());
        let (kept, losses) = write_c_webgl2_downgrade(&["compute", "texture-float"]);
        assert_eq!(kept, vec!["texture-float".to_string()]);
        assert_eq!(losses.len(), 1);
    }

    #[test]
    fn c14_c15_c16_kernels_color_sort() {
        let kernel = write_c_ssao_kernel(16, 42);
        assert_eq!(kernel.len(), 16);
        assert!(kernel.iter().all(|v| v[2] >= 0.0));
        assert_eq!(write_c_ssao_kernel(16, 42), kernel); // deterministic
        assert!(write_c_ssr_steps(10.0, 0.1, 1.5, 64) < 64);
        assert_eq!(write_c_ssr_steps(0.0, 0.1, 1.5, 64), 0);
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            write_c_apply_calibration([0.2, 0.4, 0.6], identity),
            [0.2, 0.4, 0.6]
        );
        assert!((write_c_delta_e([50.0, 0.0, 0.0], [53.0, 4.0, 0.0]) - 5.0).abs() < 1e-12);
        assert_eq!(write_c_sort_by_depth(&[1.0, 9.0, 5.0]), vec![1, 2, 0]);
    }

    #[test]
    fn c17_c18_splat_morph_bangla_clusters() {
        let w = write_c_normalize_splat(&[2.0, 1.0, 1.0]);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert_eq!(write_c_normalize_splat(&[0.0, 0.0]), vec![1.0, 0.0]);
        assert_eq!(write_c_terrain_morph(50.0, 0.0, 100.0), 0.5);
        // ক্ষ = ক + virama + ষ must stay one cluster; া attaches.
        assert_eq!(write_c_bangla_clusters("ক্ষা"), vec!["ক্ষা".to_string()]);
        assert_eq!(write_c_bangla_clusters("বাংলা").len(), 2); // বাং + লা
        assert_eq!(write_c_bangla_clusters("ab").len(), 2);
    }

    #[test]
    fn c19_c20_timestamp_and_backend_diff() {
        let plan = write_c_timestamp_plan(&[("shadow", 2.0), ("main", 8.0), ("post", 3.0)], 16.7);
        assert_eq!(plan.queries, 6);
        assert!(!plan.over_budget);
        assert!(write_c_timestamp_plan(&[("main", 20.0)], 16.7).over_budget);
        let same = write_c_compare_frames(&[10, 20], &[10, 20], 0.5).unwrap();
        assert_eq!(same.mean_abs, 0.0);
        assert!(same.psnr_db.is_infinite() && same.within_tolerance);
        let diff = write_c_compare_frames(&[0, 0], &[10, 10], 0.5).unwrap();
        assert!(!diff.within_tolerance && diff.max_abs == 10);
        assert!(write_c_compare_frames(&[1], &[1, 2], 0.5).is_none());
    }
}
