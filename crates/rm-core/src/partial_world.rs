//! Waves 2/9/12/13/14/15 world/animation/rig partials, pure logic.
//! Model half of: RM-0107 unknown-field preservation, RM-0124
//! nested sequences, RM-0138 provenance, RM-1151 first-class
//! shots, RM-1162 scene-ref compositing plan, RM-1165 deformation
//! bounds, RM-1170 skin/morph deformation, RM-1171 camera rail,
//! RM-1172/1173 text/sprite layout, RM-1174 spatial audio,
//! RM-1176 particle render list, RM-1177 joint validation,
//! RM-1178 environment/IBL plan, RM-1179 heightfield + foot
//! contact, RM-1180 streaming ranges, RM-1181 scene inheritance,
//! RM-1187/1188/1189/1193 query/stats/debug completeness,
//! RM-1305 tangent drag, RM-1315 loop points/anchors, RM-1320
//! track kinds, RM-1364/1369/1376/1378 rig approximations,
//! RM-1405/1408/1418/1419 character partials, RM-1458 cross-
//! machine determinism quantization. Rendering/device blocked.

use std::collections::BTreeMap;

// --- RM-0107 unknown-field preservation (ordered, lossless) ---
#[derive(Debug, Clone, PartialEq)]
pub struct PreservedFields {
    pub known: BTreeMap<String, String>,
    pub unknown: Vec<(String, String)>,
}
pub fn split_fields(fields: &[(String, String)], known_keys: &[&str]) -> PreservedFields {
    let mut out = PreservedFields {
        known: BTreeMap::new(),
        unknown: Vec::new(),
    };
    for (k, v) in fields {
        if known_keys.contains(&k.as_str()) {
            out.known.insert(k.clone(), v.clone());
        } else {
            out.unknown.push((k.clone(), v.clone()));
        }
    }
    out
}
pub fn merge_fields(p: &PreservedFields) -> Vec<(String, String)> {
    let mut v: Vec<_> = p
        .known
        .iter()
        .map(|(k, val)| (k.clone(), val.clone()))
        .collect();
    v.extend(p.unknown.iter().cloned());
    v
}

// --- RM-0124 nested sequences: flatten with offsets, cycle-safe ---
#[derive(Debug, Clone, PartialEq)]
pub struct SeqNode {
    pub id: String,
    pub duration_frames: u32,
    pub children: Vec<(String, u32)>,
}
pub fn flatten_sequence(
    root: &str,
    seqs: &[SeqNode],
    max_depth: usize,
) -> Result<Vec<(String, u32, u32)>, String> {
    fn walk(
        id: &str,
        offset: u32,
        depth: usize,
        seqs: &[SeqNode],
        max: usize,
        stack: &mut Vec<String>,
        out: &mut Vec<(String, u32, u32)>,
    ) -> Result<(), String> {
        if depth > max {
            return Err(format!("nesting deeper than {max} at {id}"));
        }
        if stack.iter().any(|s| s == id) {
            return Err(format!("sequence cycle at {id}"));
        }
        let node = seqs
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("unknown sequence {id}"))?;
        if node.children.is_empty() {
            out.push((id.into(), offset, node.duration_frames));
            return Ok(());
        }
        stack.push(id.into());
        for (child, at) in &node.children {
            walk(child, offset + at, depth + 1, seqs, max, stack, out)?;
        }
        stack.pop();
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, 0, 0, seqs, max_depth, &mut Vec::new(), &mut out)?;
    out.sort_by_key(|&(_, at, _)| at);
    Ok(out)
}
pub fn sequence_total_frames(flat: &[(String, u32, u32)]) -> u32 {
    flat.iter().map(|&(_, at, dur)| at + dur).max().unwrap_or(0)
}

// --- RM-0138 provenance manifest model ---
#[derive(Debug, Clone, PartialEq)]
pub struct Provenance {
    pub tool: String,
    pub tool_version: String,
    pub model_schema: u32,
    pub inputs: Vec<(String, String)>,
    pub policy: Vec<String>,
}
impl Provenance {
    pub fn validate(&self) -> Vec<String> {
        let mut e = Vec::new();
        if self.tool.is_empty() || self.tool_version.is_empty() {
            e.push("tool/version required".into());
        }
        for (name, hash) in &self.inputs {
            if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                e.push(format!("input {name}: sha256 hex required"));
            }
        }
        e
    }
    pub fn digest(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let s = format!(
            "{}|{}|{}|{:?}|{:?}",
            self.tool, self.tool_version, self.model_schema, self.inputs, self.policy
        );
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }
}

// --- RM-1151 shots / RM-1162 scene-ref composite / RM-1180/1181 ---
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub id: String,
    pub scene: String,
    pub camera: String,
    pub start: u32,
    pub end: u32,
}
pub fn shot_at(shots: &[Shot], frame: u32) -> Option<&Shot> {
    shots
        .iter()
        .filter(|s| frame >= s.start && frame < s.end)
        .min_by_key(|s| s.start)
}
pub fn shot_overlaps(shots: &[Shot]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, a) in shots.iter().enumerate() {
        for b in &shots[i + 1..] {
            if a.start < b.end && b.start < a.end {
                out.push((a.id.clone(), b.id.clone()));
            }
        }
    }
    out
}
#[derive(Debug, Clone, PartialEq)]
pub struct SceneRefPlan {
    pub order: Vec<String>,
    pub time_offset_frames: i64,
    pub flattened: bool,
}
pub fn scene_ref_plan(refs: &[(&str, i64, u32)], frame: u32) -> SceneRefPlan {
    let mut active: Vec<_> = refs
        .iter()
        .filter(|&&(_, off, dur)| {
            let local = frame as i64 - off;
            local >= 0 && (local as u32) < dur
        })
        .collect();
    active.sort_by_key(|&&(_, off, _)| off);
    SceneRefPlan {
        order: active.iter().map(|&&(n, _, _)| n.to_string()).collect(),
        time_offset_frames: active.first().map(|&&(_, o, _)| o).unwrap_or(0),
        flattened: false,
    }
}
pub fn streaming_active(
    distance: f32,
    load_range: f32,
    unload_range: f32,
    was_active: bool,
) -> bool {
    if was_active {
        distance <= unload_range.max(load_range)
    } else {
        distance <= load_range
    }
}
/// RM-1181 inheritance: child overrides parent by key, deletions win.
pub fn inherit_fields(
    parent: &[(String, String)],
    overrides: &[(String, Option<String>)],
) -> Vec<(String, String)> {
    let mut map: BTreeMap<String, String> = parent.iter().cloned().collect();
    for (k, v) in overrides {
        match v {
            Some(val) => {
                map.insert(k.clone(), val.clone());
            }
            None => {
                map.remove(k);
            }
        }
    }
    map.into_iter().collect()
}

// --- RM-1165 deformation bounds / RM-1170 skin+morph CPU reference ---
pub fn deformed_bounds(
    positions: &[[f32; 3]],
    skin: &dyn Fn([f32; 3]) -> [f32; 3],
    pad: f32,
) -> Option<([f32; 3], [f32; 3])> {
    if positions.is_empty() {
        return None;
    }
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for &p in positions {
        let q = skin(p);
        for c in 0..3 {
            lo[c] = lo[c].min(q[c] - pad);
            hi[c] = hi[c].max(q[c] + pad);
        }
    }
    Some((lo, hi))
}
pub fn skin_lbs(base: [f32; 3], joints: &[(f32, [f32; 3])]) -> [f32; 3] {
    let total: f32 = joints.iter().map(|&(w, _)| w.max(0.0)).sum();
    if total <= 0.0 {
        return base;
    }
    let mut out = [0.0; 3];
    for &(w, offset) in joints {
        let k = w.max(0.0) / total;
        for c in 0..3 {
            out[c] += k * (base[c] + offset[c]);
        }
    }
    out
}
pub fn morph_blend(base: [f32; 3], targets: &[(f32, [f32; 3])]) -> [f32; 3] {
    let mut out = base;
    for &(w, delta) in targets {
        for c in 0..3 {
            out[c] += w.clamp(-1.0, 2.0) * delta[c];
        }
    }
    out
}

// --- RM-1171 camera rail (Catmull-Rom) / RM-1172 text / RM-1173 sprite ---
pub fn catmull_rom(p: [[f32; 3]; 4], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    let mut out = [0.0; 3];
    for c in 0..3 {
        out[c] = 0.5
            * ((2.0 * p[1][c])
                + (-p[0][c] + p[2][c]) * t
                + (2.0 * p[0][c] - 5.0 * p[1][c] + 4.0 * p[2][c] - p[3][c]) * t2
                + (-p[0][c] + 3.0 * p[1][c] - 3.0 * p[2][c] + p[3][c]) * t3);
    }
    out
}
pub fn rail_sample(points: &[[f32; 3]], t: f32) -> Option<[f32; 3]> {
    if points.len() < 2 {
        return points.first().copied();
    }
    let seg = (t.clamp(0.0, 1.0) * (points.len() - 1) as f32).min((points.len() - 1) as f32 - 1e-6);
    let i = seg as usize;
    let get = |j: i64| points[j.clamp(0, points.len() as i64 - 1) as usize];
    Some(catmull_rom(
        [
            get(i as i64 - 1),
            get(i as i64),
            get(i as i64 + 1),
            get(i as i64 + 2),
        ],
        seg - i as f32,
    ))
}
/// Monospace-advance text layout model; real shaping stays in renderer.
pub fn text_layout(
    text: &str,
    advance: f32,
    line_height: f32,
    max_width: f32,
) -> Vec<(String, f32, f32)> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut y = 0.0;
    for word in text.split_whitespace() {
        let cand = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if cand.chars().count() as f32 * advance > max_width && !cur.is_empty() {
            lines.push((cur.clone(), cur.chars().count() as f32 * advance, y));
            y += line_height;
            cur = word.into();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push((cur.clone(), cur.chars().count() as f32 * advance, y));
    }
    lines
}
pub fn billboard_corners(
    center: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    w: f32,
    h: f32,
) -> [[f32; 3]; 4] {
    let (hw, hh) = (w / 2.0, h / 2.0);
    [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| {
        [
            center[0] + right[0] * x + up[0] * y,
            center[1] + right[1] * x + up[1] * y,
            center[2] + right[2] * x + up[2] * y,
        ]
    })
}

// --- RM-1174 spatial audio / RM-1176 particles / RM-1177 joints ---
pub fn spatial_audio(listener: [f32; 3], source: [f32; 3], ref_dist: f32) -> (f32, f32) {
    let d = [
        source[0] - listener[0],
        source[1] - listener[1],
        source[2] - listener[2],
    ];
    let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let gain = if dist <= ref_dist.max(0.01) {
        1.0
    } else {
        ref_dist.max(0.01) / dist
    };
    let pan = if dist <= f32::EPSILON {
        0.0
    } else {
        (d[0] / dist).clamp(-1.0, 1.0)
    };
    (gain, pan)
}
pub fn particle_render_list(
    seed: u64,
    count: usize,
    frame: u32,
    gravity: f32,
) -> Vec<([f32; 3], f32)> {
    (0..count)
        .map(|i| {
            let mut h = seed ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
            let mut rnd = move || {
                h ^= h << 13;
                h ^= h >> 7;
                h ^= h << 17;
                (h % 10000) as f32 / 10000.0
            };
            let (vx, vy, vz, life) = (rnd() - 0.5, rnd(), rnd() - 0.5, 30.0 + rnd() * 60.0);
            let t = (frame as f32 % life) / 30.0;
            (
                [vx * t, vy * t - 0.5 * gravity * t * t, vz * t],
                1.0 - (frame as f32 % life) / life,
            )
        })
        .collect()
}
#[derive(Debug, Clone, PartialEq)]
pub struct JointSpec {
    pub kind: String,
    pub min: f32,
    pub max: f32,
    pub stiffness: f32,
}
pub fn joint_validate(j: &JointSpec) -> Vec<String> {
    let mut e = Vec::new();
    if !["hinge", "ball", "slider", "fixed", "spring"].contains(&j.kind.as_str()) {
        e.push(format!("unknown joint {}", j.kind));
    }
    if j.min > j.max {
        e.push("joint min > max".into());
    }
    if j.stiffness < 0.0 || !j.stiffness.is_finite() {
        e.push("stiffness must be finite >= 0".into());
    }
    e
}
pub fn joint_clamp(j: &JointSpec, value: f32) -> f32 {
    value.clamp(j.min, j.max)
}

// --- RM-1178 IBL plan / RM-1179 heightfield ---
pub fn ibl_mip_plan(base_size: u32, roughness_levels: usize) -> Vec<(u32, f32)> {
    (0..roughness_levels)
        .map(|i| {
            let size = (base_size >> i.min(15)).max(1);
            let rough = if roughness_levels <= 1 {
                0.0
            } else {
                i as f32 / (roughness_levels - 1) as f32
            };
            (size, rough)
        })
        .collect()
}
pub fn heightfield_sample(grid: &[Vec<f32>], u: f32, v: f32) -> Option<f32> {
    if grid.is_empty() || grid[0].is_empty() {
        return None;
    }
    let (rows, cols) = (grid.len(), grid[0].len());
    let x = u.clamp(0.0, 1.0) * (cols - 1) as f32;
    let y = v.clamp(0.0, 1.0) * (rows - 1) as f32;
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(cols - 1), (y0 + 1).min(rows - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    Some(
        grid[y0][x0] * (1.0 - fx) * (1.0 - fy)
            + grid[y0][x1] * fx * (1.0 - fy)
            + grid[y1][x0] * (1.0 - fx) * fy
            + grid[y1][x1] * fx * fy,
    )
}
pub fn foot_contact_error(foot_y: f32, ground_y: f32) -> f32 {
    foot_y - ground_y
}

// --- RM-1187/1188/1189/1193 query + stats completeness ---
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorldStats {
    pub nodes: usize,
    pub draws: usize,
    pub triangles: u64,
    pub bones: usize,
    pub estimated_bytes: u64,
    pub query_count: u64,
}
pub fn world_stats(
    nodes: usize,
    draws: usize,
    triangles: u64,
    bones: usize,
    queries: u64,
) -> WorldStats {
    WorldStats {
        nodes,
        draws,
        triangles,
        bones,
        query_count: queries,
        estimated_bytes: nodes as u64 * 512 + triangles * 36 + bones as u64 * 256,
    }
}
pub fn debug_overlay_items(
    bounds: usize,
    origins: usize,
    lights: usize,
    bones: usize,
    colliders: usize,
) -> Vec<(&'static str, usize)> {
    vec![
        ("bounds", bounds),
        ("origins", origins),
        ("lights", lights),
        ("bones", bones),
        ("colliders", colliders),
    ]
    .into_iter()
    .filter(|&(_, n)| n > 0)
    .collect()
}
pub fn node_filter<'a>(
    nodes: &'a [(&str, &str, &str)],
    material: Option<&str>,
    rig: Option<&str>,
) -> Vec<&'a str> {
    nodes
        .iter()
        .filter(|&&(_, m, r)| material.map_or(true, |x| x == m) && rig.map_or(true, |x| x == r))
        .map(|&(id, _, _)| id)
        .collect()
}

// --- RM-1305 tangent drag / RM-1315 anchors / RM-1320 tracks ---
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tangent {
    pub dt: f32,
    pub dv: f32,
    pub mode: &'static str,
}
pub fn tangent_drag(t: Tangent, delta_dt: f32, delta_dv: f32, snap: f32) -> Tangent {
    let snapv = |v: f32| {
        if snap > 0.0 {
            (v / snap).round() * snap
        } else {
            v
        }
    };
    match t.mode {
        "flat" => Tangent {
            dt: t.dt,
            dv: 0.0,
            mode: t.mode,
        },
        "auto" => t,
        _ => Tangent {
            dt: snapv(t.dt + delta_dt).max(0.001),
            dv: snapv(t.dv + delta_dv),
            mode: t.mode,
        },
    }
}
pub fn loop_region(anchors: &[(&str, u32)], start: &str, end: &str) -> Option<(u32, u32)> {
    let s = anchors.iter().find(|&&(n, _)| n == start)?.1;
    let e = anchors.iter().find(|&&(n, _)| n == end)?.1;
    if e > s {
        Some((s, e))
    } else {
        None
    }
}
pub fn track_kind_valid(kind: &str) -> bool {
    [
        "transform",
        "scalar",
        "color",
        "camera",
        "effects",
        "script_cue",
        "audio",
        "subtitle",
        "visibility",
        "material",
    ]
    .contains(&kind)
}

// --- RM-1364/1369/1376/1378 rig approximations, honestly bounded ---
pub fn fullbody_residual(chains: &[(f32, f32)], root_shift: f32) -> f32 {
    // Sum of per-chain reach errors after root shift; NOT a global optimizer.
    chains
        .iter()
        .map(|&(err, weight)| (err - root_shift).max(0.0) * weight.max(0.0))
        .sum()
}
pub fn auto_rig_confidence(
    landmarks_found: usize,
    landmarks_expected: usize,
    symmetry: f32,
) -> f32 {
    if landmarks_expected == 0 {
        return 0.0;
    }
    ((landmarks_found as f32 / landmarks_expected as f32).clamp(0.0, 1.0) * 0.7
        + symmetry.clamp(0.0, 1.0) * 0.3)
        .clamp(0.0, 1.0)
}
pub fn spring_cloth_coupling(spring_angle: f32, cloth_offset: f32, coupling: f32) -> f32 {
    spring_angle + cloth_offset * coupling.clamp(0.0, 1.0)
}
pub fn ragdoll_capsules(bones: &[(&str, f32, f32)]) -> Vec<(String, f32, f32)> {
    bones
        .iter()
        .filter(|&&(_, len, rad)| len > 0.0 && rad > 0.0)
        .map(|&(n, len, rad)| (n.to_string(), len, rad))
        .collect()
}

// --- RM-1405/1408/1418/1419 character ---
pub fn foot_correction(foot: [f32; 3], ground_y: f32, weight: f32) -> [f32; 3] {
    let w = weight.clamp(0.0, 1.0);
    [foot[0], foot[1] + (ground_y - foot[1]) * w, foot[2]]
}
pub fn nearest_anchor<'a>(
    point: [f32; 3],
    anchors: &'a [(&str, [f32; 3])],
) -> Option<(&'a str, f32)> {
    anchors
        .iter()
        .map(|&(n, p)| {
            (
                n,
                ((p[0] - point[0]).powi(2) + (p[1] - point[1]).powi(2) + (p[2] - point[2]).powi(2))
                    .sqrt(),
            )
        })
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
}
pub fn mesh_lod_pick(distance: f32, thresholds: &[f32]) -> usize {
    thresholds.iter().filter(|&&t| distance > t).count()
}
pub fn quantize_keys(values: &[f32], step: f32) -> (Vec<f32>, f32) {
    if step <= 0.0 {
        return (values.to_vec(), 0.0);
    }
    let out: Vec<f32> = values.iter().map(|&v| (v / step).round() * step).collect();
    let err = values
        .iter()
        .zip(&out)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    (out, err)
}

// --- RM-1458 cross-machine determinism: quantize before hashing ---
pub fn quantized_hash(values: &[f64], quantum: f64) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &v in values {
        let q = if quantum > 0.0 {
            (v / quantum).round() as i64
        } else {
            v.to_bits() as i64
        };
        for b in q.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}
pub fn cross_machine_equal(a: &[f64], b: &[f64], quantum: f64) -> bool {
    a.len() == b.len() && quantized_hash(a, quantum) == quantized_hash(b, quantum)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_fields_roundtrip() {
        let f = vec![
            ("name".into(), "fox".into()),
            ("future_x".into(), "1".into()),
        ];
        let p = split_fields(&f, &["name"]);
        assert_eq!(p.unknown.len(), 1);
        assert!(merge_fields(&p).contains(&("future_x".into(), "1".into())));
    }
    #[test]
    fn nested_sequences_and_cycle() {
        let seqs = vec![
            SeqNode {
                id: "root".into(),
                duration_frames: 0,
                children: vec![("a".into(), 0), ("b".into(), 30)],
            },
            SeqNode {
                id: "a".into(),
                duration_frames: 30,
                children: vec![],
            },
            SeqNode {
                id: "b".into(),
                duration_frames: 20,
                children: vec![],
            },
        ];
        let flat = flatten_sequence("root", &seqs, 4).unwrap();
        assert_eq!(sequence_total_frames(&flat), 50);
        let cyc = vec![SeqNode {
            id: "x".into(),
            duration_frames: 0,
            children: vec![("x".into(), 0)],
        }];
        assert!(flatten_sequence("x", &cyc, 4).is_err());
    }
    #[test]
    fn provenance_validation() {
        let p = Provenance {
            tool: "rustmotion".into(),
            tool_version: "0.2".into(),
            model_schema: 4,
            inputs: vec![("a".into(), "a".repeat(64))],
            policy: vec!["no-network".into()],
        };
        assert!(p.validate().is_empty());
        assert_ne!(p.digest(), 0);
    }
    #[test]
    fn shots_refs_streaming_inherit() {
        let shots = vec![Shot {
            id: "s1".into(),
            scene: "a".into(),
            camera: "c".into(),
            start: 0,
            end: 30,
        }];
        assert_eq!(shot_at(&shots, 10).unwrap().id, "s1");
        assert!(shot_overlaps(&shots).is_empty());
        assert_eq!(
            scene_ref_plan(&[("a", 0, 30), ("b", 30, 30)], 10).order,
            vec!["a"]
        );
        assert!(streaming_active(15.0, 10.0, 20.0, true));
        assert!(!streaming_active(15.0, 10.0, 20.0, false));
        let inh = inherit_fields(
            &[("a".into(), "1".into()), ("b".into(), "2".into())],
            &[("b".into(), None), ("c".into(), Some("3".into()))],
        );
        assert_eq!(inh.len(), 2);
    }
    #[test]
    fn deform_skin_morph() {
        let b = deformed_bounds(
            &[[0.0, 0.0, 0.0], [1.0, 2.0, 0.0]],
            &|p| [p[0] + 1.0, p[1], p[2]],
            0.1,
        )
        .unwrap();
        assert!((b.1[0] - 2.1).abs() < 1e-6);
        assert_eq!(
            skin_lbs([0.0, 0.0, 0.0], &[(1.0, [2.0, 0.0, 0.0])]),
            [2.0, 0.0, 0.0]
        );
        assert_eq!(
            morph_blend([0.0, 0.0, 0.0], &[(0.5, [0.0, 2.0, 0.0])]),
            [0.0, 1.0, 0.0]
        );
    }
    #[test]
    fn rail_text_sprite() {
        let pts = vec![[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
        assert!(rail_sample(&pts, 0.5).unwrap()[1] > 0.5);
        assert_eq!(text_layout("hello brave world", 1.0, 1.0, 11.0).len(), 2);
        assert_eq!(
            billboard_corners([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 2.0, 2.0)[2],
            [1.0, 1.0, 0.0]
        );
    }
    #[test]
    fn spatial_particles_joints() {
        let (g, p) = spatial_audio([0.0; 3], [10.0, 0.0, 0.0], 1.0);
        assert!(g < 0.2 && p > 0.9);
        let a = particle_render_list(7, 8, 10, 9.8);
        assert_eq!(a, particle_render_list(7, 8, 10, 9.8));
        let j = JointSpec {
            kind: "hinge".into(),
            min: -1.0,
            max: 1.0,
            stiffness: 10.0,
        };
        assert!(joint_validate(&j).is_empty());
        assert_eq!(joint_clamp(&j, 5.0), 1.0);
    }
    #[test]
    fn ibl_heightfield_stats() {
        assert_eq!(ibl_mip_plan(256, 4)[0], (256, 0.0));
        let grid = vec![vec![0.0, 1.0], vec![2.0, 3.0]];
        assert!((heightfield_sample(&grid, 0.5, 0.5).unwrap() - 1.5).abs() < 1e-6);
        assert!((foot_contact_error(1.2, 1.0) - 0.2).abs() < 1e-6);
        assert!(world_stats(10, 5, 100, 4, 3).estimated_bytes > 0);
        assert_eq!(debug_overlay_items(1, 0, 1, 2, 0).len(), 3);
        assert_eq!(
            node_filter(
                &[("a", "gold", "fox"), ("b", "glass", "fox")],
                Some("gold"),
                None
            ),
            vec!["a"]
        );
    }
    #[test]
    fn tangents_anchors_tracks_rig_character() {
        let t = tangent_drag(
            Tangent {
                dt: 0.5,
                dv: 1.0,
                mode: "broken",
            },
            0.1,
            0.2,
            0.0,
        );
        assert!((t.dt - 0.6).abs() < 1e-6);
        assert_eq!(
            loop_region(&[("in", 10), ("out", 40)], "in", "out"),
            Some((10, 40))
        );
        assert!(track_kind_valid("script_cue"));
        assert!(fullbody_residual(&[(2.0, 1.0)], 0.5) > 0.0);
        assert!(auto_rig_confidence(9, 10, 0.9) > 0.8);
        assert_eq!(
            ragdoll_capsules(&[("arm", 1.0, 0.1), ("bad", 0.0, 0.1)]).len(),
            1
        );
        assert_eq!(foot_correction([0.0, 2.0, 0.0], 1.0, 1.0)[1], 1.0);
        assert_eq!(
            nearest_anchor([0.0; 3], &[("a", [3.0, 0.0, 0.0]), ("b", [1.0, 0.0, 0.0])])
                .unwrap()
                .0,
            "b"
        );
        assert_eq!(mesh_lod_pick(50.0, &[10.0, 30.0, 80.0]), 2);
        let (_, err) = quantize_keys(&[0.13, 0.27], 0.1);
        assert!(err <= 0.05);
    }
    #[test]
    fn cross_machine_quantized() {
        assert!(cross_machine_equal(&[1.00001, 2.0], &[1.00002, 2.0], 0.001));
        assert!(!cross_machine_equal(&[1.0], &[1.1], 0.001));
    }
}
