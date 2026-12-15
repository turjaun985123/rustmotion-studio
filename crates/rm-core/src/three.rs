//! Three.js migration bridge: scene JSON (and the documented
//! JS/TS source subset in `three_source`) -> RustMotion project
//! (RON) + readable RMScript that rebuilds the same scene.
//!
//! One converter, three surfaces: native CLI
//! (`renderer three-convert` / `web three-convert`), the web
//! WASM runtime (`convertThreeScene`), and tests. It lives in
//! rm-core so the wasm build shares it without wgpu.
//!
//! Honesty contract: everything in the input lands in exactly
//! one report bucket — `converted` (with any approximation
//! named in the detail), `skipped` (unsupported, dropped), or
//! `manual` (needs a human port: ShaderMaterial GLSL,
//! onBeforeCompile, procedural code, font geometry, skinning
//! bind data). Nothing is silently faked; manual nodes keep a
//! placeholder group so hierarchy/transforms survive.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{json, Value};

use crate::geometry::MeshData;
use crate::materials::{TextureColorSpace, UvTransform, Vec2};
use crate::render_graph::hex_srgb_to_linear;
use crate::{
    AnimatedProperty, AnimationTrack, Camera, CameraProjection, Color, DirectionalLight, Fog,
    FogMode, HemisphereLight, InstanceData, Lights, LoopMode, Material, MaterialAlphaMode,
    NodeKind, PointLight, PrimitiveKind, Project, SceneNode, SpotLight, TextureAsset, ToneMapping,
    Transform, Vec3, Vec3Keyframe,
};

/// Typed migration failure (malformed input, not merely
/// unsupported content — that goes in the report).
#[derive(Debug, Clone, PartialEq)]
pub struct ThreeError {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

impl std::fmt::Display for ThreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.path, self.message)
    }
}
impl std::error::Error for ThreeError {}

fn err(path: &str, message: impl Into<String>) -> ThreeError {
    ThreeError {
        code: "three_unsupported",
        path: path.to_string(),
        message: message.into(),
    }
}

/// One report line: where in the input, what it was, what
/// happened to it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReportEntry {
    pub path: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ConversionReport {
    pub converted: Vec<ReportEntry>,
    pub skipped: Vec<ReportEntry>,
    pub manual: Vec<ReportEntry>,
}

impl ConversionReport {
    pub fn to_json(&self) -> Value {
        json!({
            "converted": self.converted,
            "skipped": self.skipped,
            "manual": self.manual,
            "counts": {
                "converted": self.converted.len(),
                "skipped": self.skipped.len(),
                "manual": self.manual.len(),
            },
        })
    }

    /// Flat warning strings (skipped + manual) for older
    /// consumers that only read `warnings`.
    pub fn warnings(&self) -> Vec<String> {
        self.skipped
            .iter()
            .chain(&self.manual)
            .map(|e| format!("{}: {} — {}", e.path, e.kind, e.detail))
            .collect()
    }
}

pub struct ConvertedScene {
    pub project: Project,
    pub rmscript: String,
    pub report: ConversionReport,
    /// Back-compat flat warnings (= skipped + manual).
    pub warnings: Vec<String>,
}

fn num(value: Option<&Value>) -> Option<f32> {
    value.and_then(Value::as_f64).map(|v| v as f32)
}

fn boolean(value: Option<&Value>) -> Option<bool> {
    value.and_then(Value::as_bool)
}

fn vec3(value: Option<&Value>, default: Vec3) -> Vec3 {
    match value {
        Some(Value::Array(items)) if items.len() >= 3 => Vec3::new(
            num(items.first()).unwrap_or(default.x),
            num(items.get(1)).unwrap_or(default.y),
            num(items.get(2)).unwrap_or(default.z),
        ),
        Some(Value::Object(map)) => Vec3::new(
            num(map.get("x")).unwrap_or(default.x),
            num(map.get("y")).unwrap_or(default.y),
            num(map.get("z")).unwrap_or(default.z),
        ),
        _ => default,
    }
}

/// Three.js colors: hex number (sRGB), "#rrggbb", or [r,g,b]
/// linear floats (the documented subset's array form).
fn color(value: Option<&Value>, path: &str) -> Result<Color, ThreeError> {
    match value {
        None => Ok(Color::default()),
        Some(Value::Number(n)) => {
            // Hex integer; JS source conversion may carry it
            // as an integral float.
            let hex = n.as_u64().or_else(|| {
                n.as_f64()
                    .filter(|f| f.fract() == 0.0 && *f >= 0.0 && *f <= 0xffffff as f64)
                    .map(|f| f as u64)
            });
            let hex = hex.ok_or_else(|| err(path, "color number must be a hex integer"))?;
            Ok(hex_srgb_to_linear(hex as u32))
        }
        Some(Value::String(text)) => {
            let trimmed = text.trim_start_matches('#');
            let hex = u32::from_str_radix(trimmed, 16)
                .map_err(|_| err(path, format!("color string '{text}' is not #rrggbb")))?;
            Ok(hex_srgb_to_linear(hex))
        }
        Some(Value::Array(items)) if items.len() >= 3 => Ok(Color::new(
            num(items.first()).unwrap_or(0.0),
            num(items.get(1)).unwrap_or(0.0),
            num(items.get(2)).unwrap_or(0.0),
            num(items.get(3)).unwrap_or(1.0),
        )),
        Some(Value::Object(map)) => Ok(Color::new(
            num(map.get("r")).unwrap_or(0.0),
            num(map.get("g")).unwrap_or(0.0),
            num(map.get("b")).unwrap_or(0.0),
            num(map.get("a")).unwrap_or(1.0),
        )),
        Some(other) => Err(err(path, format!("unsupported color form {other}"))),
    }
}

/// Quaternion (x,y,z,w) -> engine Euler degrees. The engine
/// composes R = Rz * Ry * Rx, so decompose in that order;
/// single-axis rotations come through exact.
fn quat_to_euler_deg(q: [f32; 4]) -> Vec3 {
    let [x, y, z, w] = q;
    let len = (x * x + y * y + z * z + w * w).sqrt();
    if len == 0.0 {
        return Vec3::ZERO;
    }
    let (x, y, z, w) = (x / len, y / len, z / len, w / len);
    // Rotation matrix elements (row-major m[row][col]).
    let m00 = 1.0 - 2.0 * (y * y + z * z);
    let m10 = 2.0 * (x * y + z * w);
    let m20 = 2.0 * (x * z - y * w);
    let m21 = 2.0 * (y * z + x * w);
    let m22 = 1.0 - 2.0 * (x * x + y * y);
    // R = Rz Ry Rx: m20 = -sin(y), m21/m22 -> x, m10/m00 -> z.
    let ey = (-m20).clamp(-1.0, 1.0).asin();
    let (ex, ez) = if ey.cos().abs() > 1e-6 {
        (m21.atan2(m22), m10.atan2(m00))
    } else {
        // Gimbal lock: fold z into x.
        let m11 = 1.0 - 2.0 * (x * x + z * z);
        let m12 = 2.0 * (y * z - x * w);
        (m12.atan2(m11), 0.0)
    };
    Vec3::new(ex.to_degrees(), ey.to_degrees(), ez.to_degrees())
}

/// Three.js Euler radians (XYZ order: q = qx * qy * qz) ->
/// engine Euler degrees with the same orientation.
fn three_euler_to_deg(rad: Vec3) -> Vec3 {
    let (sx, cx) = (rad.x / 2.0).sin_cos();
    let (sy, cy) = (rad.y / 2.0).sin_cos();
    let (sz, cz) = (rad.z / 2.0).sin_cos();
    // q = qx * qy * qz
    let q = [
        sx * cy * cz + cx * sy * sz,
        cx * sy * cz - sx * cy * sz,
        cx * cy * sz + sx * sy * cz,
        cx * cy * cz - sx * sy * sz,
    ];
    quat_to_euler_deg(q)
}

fn transform_of(node: &Value) -> Transform {
    // Object3D.toJSON matrix form (column-major 16 elements).
    if let Some(Value::Array(items)) = node.get("matrix") {
        if items.len() == 16 {
            let m: Vec<f32> = items.iter().map(|v| num(Some(v)).unwrap_or(0.0)).collect();
            let col = |c: usize| Vec3::new(m[c * 4], m[c * 4 + 1], m[c * 4 + 2]);
            let mut scale = Vec3::new(col(0).length(), col(1).length(), col(2).length());
            // Negative determinant = mirrored; fold into x scale.
            let det = col(0).x * (col(1).y * col(2).z - col(1).z * col(2).y)
                - col(1).x * (col(0).y * col(2).z - col(0).z * col(2).y)
                + col(2).x * (col(0).y * col(1).z - col(0).z * col(1).y);
            if det < 0.0 {
                scale.x = -scale.x;
            }
            let r = |c: usize, row: usize| -> f32 {
                let s = [scale.x, scale.y, scale.z][c];
                if s == 0.0 {
                    0.0
                } else {
                    m[c * 4 + row] / s
                }
            };
            // R = Rz Ry Rx decomposition from normalized columns:
            // m20 = r(0,2), m21 = r(1,2), m22 = r(2,2),
            // m10 = r(0,1), m00 = r(0,0).
            let ey = (-r(0, 2)).clamp(-1.0, 1.0).asin();
            let (ex, ez) = if ey.cos().abs() > 1e-6 {
                (r(1, 2).atan2(r(2, 2)), r(0, 1).atan2(r(0, 0)))
            } else {
                (r(2, 1).atan2(r(1, 1)), 0.0)
            };
            return Transform {
                position: Vec3::new(m[12], m[13], m[14]),
                rotation_euler_deg: Vec3::new(ex.to_degrees(), ey.to_degrees(), ez.to_degrees()),
                scale,
            };
        }
    }
    let rotation = if let Some(Value::Array(items)) = node.get("quaternion") {
        if items.len() >= 4 {
            quat_to_euler_deg([
                num(items.first()).unwrap_or(0.0),
                num(items.get(1)).unwrap_or(0.0),
                num(items.get(2)).unwrap_or(0.0),
                num(items.get(3)).unwrap_or(1.0),
            ])
        } else {
            Vec3::ZERO
        }
    } else {
        three_euler_to_deg(vec3(node.get("rotation"), Vec3::ZERO))
    };
    Transform {
        position: vec3(node.get("position"), Vec3::ZERO),
        rotation_euler_deg: rotation,
        scale: vec3(node.get("scale"), Vec3::ONE),
    }
}

fn sanitize_id(text: &str) -> String {
    let mut out: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    while out.starts_with('-') {
        out.remove(0);
    }
    if out.is_empty() {
        out = "texture".to_string();
    }
    out
}

// ---------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------

enum GeometryOut {
    /// Unit primitive; node scale multiplies `size`.
    Primitive(PrimitiveKind, Vec3),
    /// Real-size inline mesh; node scale passes through.
    Custom(MeshData, Vec<Color>),
}

struct GeometryResult {
    out: GeometryOut,
    /// Approximation notes (empty = exact).
    notes: Vec<String>,
}

fn points2(value: Option<&Value>) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    if let Some(Value::Array(items)) = value {
        for item in items {
            match item {
                Value::Array(pair) if pair.len() >= 2 => out.push([
                    num(pair.first()).unwrap_or(0.0),
                    num(pair.get(1)).unwrap_or(0.0),
                ]),
                Value::Object(map) => out.push([
                    num(map.get("x")).unwrap_or(0.0),
                    num(map.get("y")).unwrap_or(0.0),
                ]),
                _ => {}
            }
        }
    }
    out
}

fn points3(value: Option<&Value>) -> Vec<Vec3> {
    let mut out = Vec::new();
    // BufferAttribute form: {"array": [...], "itemSize": 3}.
    let value = match value {
        Some(Value::Object(map)) => map.get("array"),
        other => other,
    };
    if let Some(Value::Array(items)) = value {
        // Flat [x,y,z,x,y,z...] or nested [[x,y,z],...].
        if items.iter().all(|i| i.is_number()) {
            for tri in items.chunks_exact(3) {
                out.push(Vec3::new(
                    num(tri.first()).unwrap_or(0.0),
                    num(tri.get(1)).unwrap_or(0.0),
                    num(tri.get(2)).unwrap_or(0.0),
                ));
            }
        } else {
            for item in items {
                out.push(vec3(Some(item), Vec3::ZERO));
            }
        }
    }
    out
}

fn flat_numbers(value: Option<&Value>) -> Vec<f32> {
    // BufferAttribute form: {"array": [...], "itemSize": n}.
    let value = match value {
        Some(Value::Object(map)) => map.get("array"),
        other => other,
    };
    match value {
        Some(Value::Array(items)) => items.iter().map(|v| num(Some(v)).unwrap_or(0.0)).collect(),
        _ => Vec::new(),
    }
}

/// Ear-clipping triangulation of a simple polygon (either
/// winding). Returns index triples into `points`.
fn triangulate_polygon(points: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let area2: f32 = (0..n)
        .map(|i| {
            let a = points[i];
            let b = points[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let ccw = area2 > 0.0;
    let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::new();
    let mut guard = 0usize;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break; // Degenerate polygon; caller reports counts.
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            let cr = cross(a, b, c);
            if (ccw && cr <= 0.0) || (!ccw && cr >= 0.0) {
                continue;
            }
            let inside = idx.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let p = points[j];
                let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
                if ccw {
                    d1 > 0.0 && d2 > 0.0 && d3 > 0.0
                } else {
                    d1 < 0.0 && d2 < 0.0 && d3 < 0.0
                }
            });
            if inside {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    }
    tris
}

fn shape_mesh(points: &[[f32; 2]], depth: f32) -> MeshData {
    // Front cap z=depth, back cap z=0 (Three.js ExtrudeGeometry
    // extrudes +Z from the shape plane), side walls.
    let mut mesh = MeshData::default();
    let tris = triangulate_polygon(points);
    let area2: f32 = (0..points.len())
        .map(|i| {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let ccw = area2 > 0.0;
    for p in points {
        mesh.positions.push(Vec3::new(p[0], p[1], depth));
        mesh.normals.push(Vec3::new(0.0, 0.0, 1.0));
        mesh.uvs.push(*p);
    }
    for p in points {
        mesh.positions.push(Vec3::new(p[0], p[1], 0.0));
        mesh.normals.push(Vec3::new(0.0, 0.0, -1.0));
        mesh.uvs.push(*p);
    }
    let n = points.len() as u32;
    for tri in &tris {
        let (a, b, c) = (tri[0] as u32, tri[1] as u32, tri[2] as u32);
        if ccw {
            mesh.indices.extend_from_slice(&[a, b, c]);
            mesh.indices.extend_from_slice(&[a + n, c + n, b + n]);
        } else {
            mesh.indices.extend_from_slice(&[a, c, b]);
            mesh.indices.extend_from_slice(&[a + n, b + n, c + n]);
        }
    }
    if depth > 0.0 {
        for i in 0..points.len() {
            let j = (i + 1) % points.len();
            let (a, b) = (points[i], points[j]);
            let edge = [b[0] - a[0], b[1] - a[1]];
            let len = (edge[0] * edge[0] + edge[1] * edge[1]).sqrt().max(1e-9);
            let normal = if ccw {
                Vec3::new(edge[1] / len, -edge[0] / len, 0.0)
            } else {
                Vec3::new(-edge[1] / len, edge[0] / len, 0.0)
            };
            let base = mesh.positions.len() as u32;
            for (p, z) in [(a, 0.0), (b, 0.0), (b, depth), (a, depth)] {
                mesh.positions.push(Vec3::new(p[0], p[1], z));
                mesh.normals.push(normal);
                mesh.uvs.push(p);
            }
            if ccw {
                mesh.indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base,
                    base + 2,
                    base + 3,
                ]);
            } else {
                mesh.indices.extend_from_slice(&[
                    base,
                    base + 2,
                    base + 1,
                    base,
                    base + 3,
                    base + 2,
                ]);
            }
        }
    }
    mesh
}

fn lathe_mesh(points: &[[f32; 2]], segments: u32, phi_start: f32, phi_length: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let segments = segments.clamp(3, 256);
    for i in 0..=segments {
        let phi = phi_start + phi_length * i as f32 / segments as f32;
        let (sin, cos) = phi.sin_cos();
        for (row, p) in points.iter().enumerate() {
            // Profile normal from the local slope.
            let prev = points[row.saturating_sub(1)];
            let next = points[(row + 1).min(points.len() - 1)];
            let (dx, dy) = (next[0] - prev[0], next[1] - prev[1]);
            let len = (dx * dx + dy * dy).sqrt().max(1e-9);
            let (nx, ny) = (dy / len, -dx / len);
            mesh.positions.push(Vec3::new(p[0] * sin, p[1], p[0] * cos));
            mesh.normals.push(Vec3::new(nx * sin, ny, nx * cos));
            mesh.uvs.push([
                i as f32 / segments as f32,
                row as f32 / points.len().max(1) as f32,
            ]);
        }
    }
    let rows = points.len() as u32;
    for i in 0..segments {
        for row in 0..rows.saturating_sub(1) {
            let a = i * rows + row;
            mesh.indices
                .extend_from_slice(&[a, a + rows, a + 1, a + 1, a + rows, a + rows + 1]);
        }
    }
    mesh
}

fn tube_mesh(path: &[Vec3], radius: f32, radial: u32, closed: bool) -> MeshData {
    let mut mesh = MeshData::default();
    if path.len() < 2 {
        return mesh;
    }
    let radial = radial.clamp(3, 64);
    // Parallel-transport frames along the polyline.
    let tangent = |i: usize| -> Vec3 {
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(path.len() - 1)];
        let t = b - a;
        let len = t.length();
        if len > 0.0 {
            t.scale(1.0 / len)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        }
    };
    let mut normal = {
        let t = tangent(0);
        let seed = if t.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let n = seed - t.scale(seed.x * t.x + seed.y * t.y + seed.z * t.z);
        let len = n.length().max(1e-9);
        n.scale(1.0 / len)
    };
    let rings = if closed { path.len() + 1 } else { path.len() };
    for ring in 0..rings {
        let i = ring % path.len();
        let t = tangent(i);
        // Re-orthogonalize the carried normal against tangent.
        let d = normal.x * t.x + normal.y * t.y + normal.z * t.z;
        normal = normal - t.scale(d);
        let len = normal.length();
        if len < 1e-6 {
            normal = Vec3::new(1.0, 0.0, 0.0);
        } else {
            normal = normal.scale(1.0 / len);
        }
        let binormal = Vec3::new(
            t.y * normal.z - t.z * normal.y,
            t.z * normal.x - t.x * normal.z,
            t.x * normal.y - t.y * normal.x,
        );
        for j in 0..=radial {
            let angle = j as f32 / radial as f32 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            let dir = normal.scale(cos) + binormal.scale(sin);
            mesh.positions.push(path[i] + dir.scale(radius));
            mesh.normals.push(dir);
            mesh.uvs
                .push([ring as f32 / rings.max(1) as f32, j as f32 / radial as f32]);
        }
    }
    let stride = radial + 1;
    for ring in 0..rings - 1 {
        for j in 0..radial {
            let a = (ring as u32) * stride + j;
            mesh.indices.extend_from_slice(&[
                a,
                a + stride,
                a + 1,
                a + 1,
                a + stride,
                a + stride + 1,
            ]);
        }
    }
    mesh
}

fn polyhedron_mesh(kind: &str, radius: f32) -> Option<MeshData> {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let (verts, faces): (Vec<[f32; 3]>, Vec<[usize; 3]>) = match kind {
        "TetrahedronGeometry" => (
            vec![
                [1.0, 1.0, 1.0],
                [-1.0, -1.0, 1.0],
                [-1.0, 1.0, -1.0],
                [1.0, -1.0, -1.0],
            ],
            vec![[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]],
        ),
        "OctahedronGeometry" => (
            vec![
                [1.0, 0.0, 0.0],
                [-1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, -1.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 0.0, -1.0],
            ],
            vec![
                [0, 2, 4],
                [4, 2, 1],
                [1, 2, 5],
                [5, 2, 0],
                [4, 3, 0],
                [1, 3, 4],
                [5, 3, 1],
                [0, 3, 5],
            ],
        ),
        "IcosahedronGeometry" => (
            vec![
                [-1.0, t, 0.0],
                [1.0, t, 0.0],
                [-1.0, -t, 0.0],
                [1.0, -t, 0.0],
                [0.0, -1.0, t],
                [0.0, 1.0, t],
                [0.0, -1.0, -t],
                [0.0, 1.0, -t],
                [t, 0.0, -1.0],
                [t, 0.0, 1.0],
                [-t, 0.0, -1.0],
                [-t, 0.0, 1.0],
            ],
            vec![
                [0, 11, 5],
                [0, 5, 1],
                [0, 1, 7],
                [0, 7, 10],
                [0, 10, 11],
                [1, 5, 9],
                [5, 11, 4],
                [11, 10, 2],
                [10, 7, 6],
                [7, 1, 8],
                [3, 9, 4],
                [3, 4, 2],
                [3, 2, 6],
                [3, 6, 8],
                [3, 8, 9],
                [4, 9, 5],
                [2, 4, 11],
                [6, 2, 10],
                [8, 6, 7],
                [9, 8, 1],
            ],
        ),
        _ => return None,
    };
    let mut mesh = MeshData::default();
    for face in faces {
        let pts: Vec<Vec3> = face
            .iter()
            .map(|&i| {
                let v = Vec3::from_array(verts[i]);
                v.scale(radius / v.length().max(1e-9))
            })
            .collect();
        let u = pts[1] - pts[0];
        let v = pts[2] - pts[0];
        let normal = Vec3::new(
            u.y * v.z - u.z * v.y,
            u.z * v.x - u.x * v.z,
            u.x * v.y - u.y * v.x,
        );
        let normal = normal.scale(1.0 / normal.length().max(1e-9));
        let base = mesh.positions.len() as u32;
        for p in pts {
            mesh.positions.push(p);
            mesh.normals.push(normal);
            mesh.uvs.push([0.0, 0.0]);
        }
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
    Some(mesh)
}

fn torus_knot_mesh(radius: f32, tube: f32, tubular: u32, radial: u32) -> MeshData {
    // Standard (p=2, q=3) torus knot curve, parallel transport
    // via tube_mesh over sampled points.
    let tubular = tubular.clamp(16, 512);
    let mut path = Vec::new();
    for i in 0..tubular {
        let u = i as f32 / tubular as f32 * std::f32::consts::TAU;
        let r = radius * (2.0 + (3.0 * u).cos()) / 2.0;
        path.push(Vec3::new(
            r * (2.0 * u).cos(),
            r * (2.0 * u).sin(),
            radius * (3.0 * u).sin() / 2.0,
        ));
    }
    tube_mesh(&path, tube, radial, true)
}

fn geometry_of(geometry: &Value, path: &str) -> Result<GeometryResult, ThreeError> {
    let kind = geometry
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("BoxGeometry");
    let prim = |k: PrimitiveKind, size: Vec3| GeometryResult {
        out: GeometryOut::Primitive(k, size),
        notes: Vec::new(),
    };
    let custom = |mesh: MeshData| GeometryResult {
        out: GeometryOut::Custom(mesh, Vec::new()),
        notes: Vec::new(),
    };
    let g = |key: &str| num(geometry.get(key));
    Ok(match kind {
        "BoxGeometry" | "BoxBufferGeometry" => prim(
            PrimitiveKind::Cube,
            Vec3::new(
                g("width").unwrap_or(1.0),
                g("height").unwrap_or(1.0),
                g("depth").unwrap_or(1.0),
            ),
        ),
        "SphereGeometry" | "SphereBufferGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let partial = g("phiLength")
                .map(|v| v < std::f32::consts::TAU - 1e-4)
                .unwrap_or(false)
                || g("thetaLength")
                    .map(|v| v < std::f32::consts::PI - 1e-4)
                    .unwrap_or(false);
            if partial {
                // Parametric partial sphere as custom mesh.
                let phi_start = g("phiStart").unwrap_or(0.0);
                let phi_length = g("phiLength").unwrap_or(std::f32::consts::TAU);
                let theta_start = g("thetaStart").unwrap_or(0.0);
                let theta_length = g("thetaLength").unwrap_or(std::f32::consts::PI);
                let (w, h) = (32u32, 16u32);
                let mut mesh = MeshData::default();
                for iy in 0..=h {
                    let theta = theta_start + theta_length * iy as f32 / h as f32;
                    for ix in 0..=w {
                        let phi = phi_start + phi_length * ix as f32 / w as f32;
                        let normal = Vec3::new(
                            -phi.cos() * theta.sin(),
                            theta.cos(),
                            phi.sin() * theta.sin(),
                        );
                        mesh.positions.push(normal.scale(radius));
                        mesh.normals.push(normal);
                        mesh.uvs.push([ix as f32 / w as f32, iy as f32 / h as f32]);
                    }
                }
                let row = w + 1;
                for iy in 0..h {
                    for ix in 0..w {
                        let a = iy * row + ix;
                        mesh.indices.extend_from_slice(&[
                            a,
                            a + 1,
                            a + row,
                            a + 1,
                            a + row + 1,
                            a + row,
                        ]);
                    }
                }
                custom(mesh)
            } else {
                let d = radius * 2.0;
                prim(PrimitiveKind::Sphere, Vec3::new(d, d, d))
            }
        }
        "PlaneGeometry" | "PlaneBufferGeometry" => {
            let mut result = prim(
                PrimitiveKind::Plane,
                Vec3::new(g("width").unwrap_or(1.0), 1.0, g("height").unwrap_or(1.0)),
            );
            result.notes.push(
                "PlaneGeometry (XY in Three.js) maps to the engine ground plane (XZ); \
                 rotate the node if a wall was intended"
                    .to_string(),
            );
            result
        }
        "CylinderGeometry" | "CylinderBufferGeometry" => {
            let radius_top = g("radiusTop").unwrap_or(0.5);
            let radius_bottom = g("radiusBottom").unwrap_or(0.5);
            let height = g("height").unwrap_or(1.0);
            if (radius_top - radius_bottom).abs() > 1e-6 {
                // Tapered cylinder via lathe profile (exact).
                let profile = vec![
                    [0.0, -height / 2.0],
                    [radius_bottom, -height / 2.0],
                    [radius_top, height / 2.0],
                    [0.0, height / 2.0],
                ];
                custom(lathe_mesh(&profile, 32, 0.0, std::f32::consts::TAU))
            } else {
                let mut result = prim(
                    PrimitiveKind::Cylinder,
                    Vec3::new(radius_top * 2.0, height, radius_top * 2.0),
                );
                if boolean(geometry.get("openEnded")).unwrap_or(false) {
                    result
                        .notes
                        .push("openEnded cylinder approximated with caps".to_string());
                }
                result
            }
        }
        "ConeGeometry" | "ConeBufferGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let height = g("height").unwrap_or(1.0);
            let mut result = prim(
                PrimitiveKind::Cone,
                Vec3::new(radius * 2.0, height, radius * 2.0),
            );
            if boolean(geometry.get("openEnded")).unwrap_or(false) {
                result
                    .notes
                    .push("openEnded cone approximated with base cap".to_string());
            }
            result
        }
        "TorusGeometry" | "TorusBufferGeometry" => {
            let radius = g("radius").unwrap_or(0.35);
            let tube = g("tube").unwrap_or(0.15);
            let outer = radius + tube;
            let mut result = prim(
                PrimitiveKind::Torus,
                Vec3::new(outer * 2.0, outer * 2.0, tube * 2.0 / 0.3),
            );
            if (tube / outer.max(1e-9) - 0.3).abs() > 0.01 {
                result.notes.push(format!(
                    "torus tube ratio {:.3} approximated by unit torus ratio 0.300 (outer radius and depth exact)",
                    tube / outer.max(1e-9)
                ));
            }
            if g("arc")
                .map(|a| a < std::f32::consts::TAU - 1e-4)
                .unwrap_or(false)
            {
                result
                    .notes
                    .push("partial torus arc approximated as full torus".to_string());
            }
            result
        }
        "CapsuleGeometry" | "CapsuleBufferGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let length = g("length").unwrap_or(0.5);
            let total = length + radius * 2.0;
            let mut result = prim(
                PrimitiveKind::Capsule,
                Vec3::new(radius * 2.0, total / 1.5, radius * 2.0),
            );
            if (total / (radius * 2.0) - 1.5).abs() > 0.01 {
                result.notes.push(
                    "capsule proportions approximated by unit capsule (radius and total height exact)"
                        .to_string(),
                );
            }
            result
        }
        "CircleGeometry" | "CircleBufferGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let mut result = prim(
                PrimitiveKind::Circle,
                Vec3::new(radius * 2.0, radius * 2.0, 1.0),
            );
            if g("thetaLength")
                .map(|a| a < std::f32::consts::TAU - 1e-4)
                .unwrap_or(false)
            {
                result
                    .notes
                    .push("partial circle sector approximated as full circle".to_string());
            }
            result
        }
        "RingGeometry" | "RingBufferGeometry" => {
            let inner = g("innerRadius").unwrap_or(0.25);
            let outer = g("outerRadius").unwrap_or(0.5);
            let mut result = prim(
                PrimitiveKind::Ring,
                Vec3::new(outer * 2.0, outer * 2.0, 1.0),
            );
            if (inner / outer.max(1e-9) - 0.5).abs() > 0.01 {
                result.notes.push(format!(
                    "ring inner/outer ratio {:.3} approximated by unit ring ratio 0.500 (outer radius exact)",
                    inner / outer.max(1e-9)
                ));
            }
            result
        }
        "TubeGeometry" => {
            let path_points = points3(
                geometry
                    .get("path")
                    .and_then(|p| p.get("points").or(Some(p))),
            );
            if path_points.len() < 2 {
                return Err(err(
                    path,
                    "TubeGeometry needs path points (documented subset: path: [[x,y,z],...])",
                ));
            }
            custom(tube_mesh(
                &path_points,
                g("radius").unwrap_or(0.2),
                g("radialSegments").unwrap_or(12.0) as u32,
                boolean(geometry.get("closed")).unwrap_or(false),
            ))
        }
        "LatheGeometry" | "LatheBufferGeometry" => {
            let profile = points2(geometry.get("points"));
            if profile.len() < 2 {
                return Err(err(path, "LatheGeometry needs profile points [[x,y],...]"));
            }
            custom(lathe_mesh(
                &profile,
                g("segments").unwrap_or(32.0) as u32,
                g("phiStart").unwrap_or(0.0),
                g("phiLength").unwrap_or(std::f32::consts::TAU),
            ))
        }
        "ExtrudeGeometry" => {
            let shape = points2(
                geometry
                    .get("shape")
                    .and_then(|s| s.get("points").or(Some(s))),
            );
            if shape.len() < 3 {
                return Err(err(path, "ExtrudeGeometry needs shape points [[x,y],...]"));
            }
            let depth = g("depth").unwrap_or(1.0);
            let mut result = custom(shape_mesh(&shape, depth));
            if boolean(geometry.get("bevelEnabled")).unwrap_or(false) {
                result
                    .notes
                    .push("extrude bevel not generated (straight walls)".to_string());
            }
            result
        }
        "ShapeGeometry" => {
            let shape = points2(
                geometry
                    .get("shape")
                    .and_then(|s| s.get("points").or(Some(s))),
            );
            if shape.len() < 3 {
                return Err(err(path, "ShapeGeometry needs shape points [[x,y],...]"));
            }
            custom(shape_mesh(&shape, 0.0))
        }
        "TorusKnotGeometry" => custom(torus_knot_mesh(
            g("radius").unwrap_or(0.7),
            g("tube").unwrap_or(0.2),
            g("tubularSegments").unwrap_or(128.0) as u32,
            g("radialSegments").unwrap_or(12.0) as u32,
        )),
        "TetrahedronGeometry" | "OctahedronGeometry" | "IcosahedronGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let mut result = custom(polyhedron_mesh(kind, radius).expect("polyhedron kind"));
            if g("detail").unwrap_or(0.0) > 0.0 {
                result.notes.push(
                    "polyhedron detail subdivision not generated (base polyhedron)".to_string(),
                );
            }
            result
        }
        "DodecahedronGeometry" => {
            let radius = g("radius").unwrap_or(0.5);
            let mut result = prim(
                PrimitiveKind::Sphere,
                Vec3::new(radius * 2.0, radius * 2.0, radius * 2.0),
            );
            result
                .notes
                .push("DodecahedronGeometry approximated by sphere of equal radius".to_string());
            result
        }
        "BufferGeometry" => {
            let attributes = geometry.get("attributes").unwrap_or(geometry);
            let positions = points3(attributes.get("position"));
            if positions.is_empty() {
                return Err(err(
                    path,
                    "BufferGeometry needs attributes.position (flat or nested array)",
                ));
            }
            let normals = points3(attributes.get("normal"));
            let uv_flat = flat_numbers(attributes.get("uv"));
            let uvs: Vec<[f32; 2]> = uv_flat
                .chunks_exact(2)
                .map(|pair| [pair[0], pair[1]])
                .collect();
            let color_flat = flat_numbers(attributes.get("color"));
            let colors: Vec<Color> = if color_flat.len() == positions.len() * 4 {
                color_flat
                    .chunks_exact(4)
                    .map(|c| Color::new(c[0], c[1], c[2], c[3]))
                    .collect()
            } else if color_flat.len() == positions.len() * 3 {
                color_flat
                    .chunks_exact(3)
                    .map(|c| Color::new(c[0], c[1], c[2], 1.0))
                    .collect()
            } else {
                Vec::new()
            };
            let index = flat_numbers(geometry.get("index"));
            let indices: Vec<u32> = if index.is_empty() {
                (0..positions.len() as u32).collect()
            } else {
                index.iter().map(|v| *v as u32).collect()
            };
            let mut result = GeometryResult {
                out: GeometryOut::Custom(
                    MeshData {
                        positions,
                        normals,
                        uvs,
                        indices,
                    },
                    colors,
                ),
                notes: Vec::new(),
            };
            if geometry.get("groups").is_some() {
                result.notes.push(
                    "BufferGeometry groups (multi-material ranges) collapsed to one material"
                        .to_string(),
                );
            }
            if attributes.get("skinIndex").is_some() || attributes.get("skinWeight").is_some() {
                result.notes.push(
                    "skinIndex/skinWeight attributes not converted (bind pose mesh kept)"
                        .to_string(),
                );
            }
            result
        }
        other => {
            return Err(err(
                &format!("{path}.geometry.type"),
                format!("geometry type '{other}' is outside the migration subset"),
            ))
        }
    })
}

// ---------------------------------------------------------------------
// Materials + textures
// ---------------------------------------------------------------------

enum MaterialOut {
    Converted(Box<Material>),
    /// Shader/custom material: placeholder group + manual entry.
    Manual(String),
}

struct Converter {
    nodes: Vec<SceneNode>,
    lights: Lights,
    camera: Option<Camera>,
    textures: Vec<TextureAsset>,
    tracks: Vec<AnimationTrack>,
    report: ConversionReport,
    counter: usize,
    /// Object3D.toJSON registries by uuid.
    geometries: BTreeMap<String, Value>,
    materials: BTreeMap<String, Value>,
    texture_refs: BTreeMap<String, Value>,
    images: BTreeMap<String, Value>,
    /// Node name -> RMS comment (source path/type).
    source_comments: BTreeMap<String, String>,
    /// Node name -> original Three.js name (animation targets).
    name_map: BTreeMap<String, String>,
    max_animation_time: f64,
    /// Node name -> geometry size baked into node scale, so
    /// animation scale keys can be multiplied by the same
    /// factor (keys replace node scale at evaluation).
    scale_factors: BTreeMap<String, Vec3>,
}

impl Converter {
    fn converted(&mut self, path: &str, kind: &str, detail: String) {
        self.report.converted.push(ReportEntry {
            path: path.to_string(),
            kind: kind.to_string(),
            detail,
        });
    }
    fn skipped(&mut self, path: &str, kind: &str, detail: String) {
        self.report.skipped.push(ReportEntry {
            path: path.to_string(),
            kind: kind.to_string(),
            detail,
        });
    }
    fn manual(&mut self, path: &str, kind: &str, detail: String) {
        self.report.manual.push(ReportEntry {
            path: path.to_string(),
            kind: kind.to_string(),
            detail,
        });
    }

    fn resolve<'a>(
        &'a self,
        value: Option<&'a Value>,
        registry: &'a BTreeMap<String, Value>,
    ) -> Option<&'a Value> {
        match value {
            Some(Value::String(uuid)) => registry.get(uuid),
            other => other,
        }
    }

    /// Register a texture reference and return its registry id.
    /// `slot_srgb` selects the color-space variant; the same
    /// file used in sRGB and data slots registers twice.
    fn register_texture(&mut self, value: &Value, slot_srgb: bool, path: &str) -> Option<String> {
        // Resolve uuid -> texture entry -> image url.
        let mut reference: Option<String> = None;
        let mut uv = UvTransform::default();
        let mut repeat_note = false;
        let resolved = self.resolve(Some(value), &self.texture_refs).cloned();
        let entry = resolved.as_ref().unwrap_or(value);
        match entry {
            Value::String(text) => reference = Some(text.clone()),
            Value::Object(map) => {
                for key in ["src", "url", "path", "name"] {
                    if let Some(text) = map.get(key).and_then(Value::as_str) {
                        reference = Some(text.to_string());
                        break;
                    }
                }
                if reference.is_none() {
                    if let Some(image_uuid) = map.get("image").and_then(Value::as_str) {
                        if let Some(image) = self.images.get(image_uuid) {
                            reference = image
                                .get("url")
                                .and_then(Value::as_str)
                                .map(|s| s.to_string());
                        }
                    }
                }
                if let Some(repeat) = map.get("repeat") {
                    let r = vec3(Some(repeat), Vec3::ONE);
                    // repeat may be [x,y] or {x,y}
                    let (rx, ry) = match repeat {
                        Value::Array(items) => (
                            num(items.first()).unwrap_or(1.0),
                            num(items.get(1)).unwrap_or(1.0),
                        ),
                        _ => (r.x, r.y),
                    };
                    if rx != 1.0 || ry != 1.0 {
                        uv.tiling = Vec2::new(rx, ry);
                        repeat_note = true;
                    }
                }
                if let Some(offset) = map.get("offset") {
                    let (ox, oy) = match offset {
                        Value::Array(items) => (
                            num(items.first()).unwrap_or(0.0),
                            num(items.get(1)).unwrap_or(0.0),
                        ),
                        Value::Object(map) => (
                            num(map.get("x")).unwrap_or(0.0),
                            num(map.get("y")).unwrap_or(0.0),
                        ),
                        _ => (0.0, 0.0),
                    };
                    if ox != 0.0 || oy != 0.0 {
                        uv.offset = Vec2::new(ox, oy);
                        repeat_note = true;
                    }
                }
                if let Some(rotation) = num(map.get("rotation")) {
                    if rotation != 0.0 {
                        uv.rotation_degrees = rotation.to_degrees();
                        repeat_note = true;
                    }
                }
            }
            _ => {}
        }
        let reference = reference?;
        if reference.starts_with("data:") {
            self.manual(
                path,
                "Texture",
                "data: URI texture not embedded; save it as a project asset and rebind".to_string(),
            );
            return None;
        }
        let is_url = reference.contains("://");
        let file_name = reference
            .rsplit('/')
            .next()
            .unwrap_or("texture.png")
            .split(['?', '#'])
            .next()
            .unwrap_or("texture.png")
            .to_string();
        let asset_path = if is_url || reference.starts_with('/') || reference.contains("..") {
            self.manual(
                path,
                "Texture",
                format!(
                    "texture '{reference}' referenced by name only; copy it into the project as '{file_name}'"
                ),
            );
            file_name.clone()
        } else {
            reference.clone()
        };
        let stem = file_name
            .rsplit_once('.')
            .map(|(stem, _)| stem)
            .unwrap_or(&file_name);
        let base_id = sanitize_id(stem);
        let id = if slot_srgb {
            base_id.clone()
        } else {
            format!("{base_id}-data")
        };
        if let Some(existing) = self.textures.iter().find(|t| t.id == id) {
            if existing.path == asset_path {
                return Some(id);
            }
        }
        let mut unique = id.clone();
        let mut suffix = 2;
        while self.textures.iter().any(|t| t.id == unique) {
            unique = format!("{id}-{suffix}");
            suffix += 1;
        }
        self.textures.push(TextureAsset {
            id: unique.clone(),
            path: asset_path,
            color_space: if slot_srgb {
                TextureColorSpace::Srgb
            } else {
                TextureColorSpace::Linear
            },
            alpha: Default::default(),
            sampler: Default::default(),
            uv,
        });
        if repeat_note {
            self.converted(
                path,
                "Texture",
                format!("texture '{unique}' UV repeat/offset/rotation carried into registry"),
            );
        }
        Some(unique)
    }

    fn material_of(&mut self, node: &Value, path: &str) -> Result<MaterialOut, ThreeError> {
        let raw = node.get("material");
        // Multi-material array: first material wins, rest noted.
        let raw = match raw {
            Some(Value::Array(items)) => {
                if items.len() > 1 {
                    self.skipped(
                        &format!("{path}.material"),
                        "MaterialArray",
                        format!(
                            "{} materials (geometry groups) collapsed to the first",
                            items.len()
                        ),
                    );
                }
                items.first()
            }
            other => other,
        };
        let Some(material) = self.resolve(raw, &self.materials).cloned() else {
            return Ok(MaterialOut::Converted(Box::default()));
        };
        let kind = material
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("MeshStandardMaterial")
            .to_string();
        if material.get("onBeforeCompile").is_some() {
            self.manual(
                &format!("{path}.material.onBeforeCompile"),
                "onBeforeCompile",
                "shader patch not converted; base material converted, port the GLSL patch manually"
                    .to_string(),
            );
        }
        match kind.as_str() {
            "ShaderMaterial" | "RawShaderMaterial" => {
                return Ok(MaterialOut::Manual(format!(
                    "{kind} GLSL (vertex/fragment shaders, uniforms) needs a manual port; placeholder group preserves hierarchy"
                )));
            }
            "MeshMatcapMaterial" | "MeshDistanceMaterial" | "MeshDepthMaterial" => {
                return Ok(MaterialOut::Manual(format!(
                    "{kind} has no RustMotion equivalent; placeholder group preserves hierarchy"
                )));
            }
            "MeshStandardMaterial"
            | "MeshPhysicalMaterial"
            | "MeshPhongMaterial"
            | "MeshLambertMaterial"
            | "MeshBasicMaterial"
            | "MeshToonMaterial"
            | "MeshNormalMaterial"
            | "PointsMaterial"
            | "LineBasicMaterial"
            | "LineDashedMaterial"
            | "SpriteMaterial" => {}
            other => {
                self.skipped(
                    &format!("{path}.material.type"),
                    other,
                    "unknown material type; default material used".to_string(),
                );
                return Ok(MaterialOut::Converted(Box::default()));
            }
        }
        let m = |key: &str| num(material.get(key));
        let mut base = color(material.get("color"), &format!("{path}.material.color"))?;
        let opacity = m("opacity").unwrap_or(1.0);
        base.a = opacity.clamp(0.0, 1.0);
        let transparent = boolean(material.get("transparent")).unwrap_or(false);
        let alpha_test = m("alphaTest").unwrap_or(0.0);
        let (alpha_mode, alpha_cutoff) = if transparent || opacity < 1.0 {
            (MaterialAlphaMode::Blend, 0.5)
        } else if alpha_test > 0.0 {
            (MaterialAlphaMode::Mask, alpha_test.clamp(0.0, 1.0))
        } else {
            (MaterialAlphaMode::Opaque, 0.5)
        };
        let emissive = match material.get("emissive") {
            Some(_) => color(
                material.get("emissive"),
                &format!("{path}.material.emissive"),
            )?,
            None => Color::new(0.0, 0.0, 0.0, 1.0),
        };
        let mut roughness = m("roughness").unwrap_or(0.85).clamp(0.0, 1.0);
        let mut metallic = m("metalness").unwrap_or(0.0).clamp(0.0, 1.0);
        let mut emissive_out = emissive;
        let mut emissive_intensity = m("emissiveIntensity").unwrap_or(1.0);
        match kind.as_str() {
            "MeshPhongMaterial" => {
                if let Some(shininess) = m("shininess") {
                    roughness = (1.0 - (shininess / 100.0).clamp(0.0, 1.0).sqrt()).clamp(0.05, 1.0);
                    self.converted(
                        &format!("{path}.material"),
                        &kind,
                        format!("shininess {shininess} approximated as roughness {roughness:.3}"),
                    );
                }
                if material.get("specular").is_some() {
                    self.skipped(
                        &format!("{path}.material.specular"),
                        &kind,
                        "Phong specular color not converted (PBR metallic/roughness instead)"
                            .to_string(),
                    );
                }
            }
            "MeshBasicMaterial" | "PointsMaterial" | "LineBasicMaterial" | "LineDashedMaterial"
            | "SpriteMaterial" => {
                // Unlit in Three.js: carry color as emissive so it
                // reads unlit-ish under PBR; named approximation.
                emissive_out = base;
                emissive_intensity = 1.0;
                roughness = 1.0;
                metallic = 0.0;
                self.converted(
                    &format!("{path}.material"),
                    &kind,
                    "unlit material approximated as emissive base color".to_string(),
                );
            }
            "MeshToonMaterial" => {
                self.converted(
                    &format!("{path}.material"),
                    &kind,
                    "toon shading approximated as standard PBR (no gradient ramp)".to_string(),
                );
            }
            "MeshNormalMaterial" => {
                base = Color::new(0.5, 0.5, 1.0, base.a);
                self.converted(
                    &format!("{path}.material"),
                    &kind,
                    "normal-visualization material approximated as flat periwinkle".to_string(),
                );
            }
            _ => {}
        }
        if boolean(material.get("wireframe")).unwrap_or(false) {
            self.manual(
                &format!("{path}.material.wireframe"),
                &kind,
                "wireframe rendering not converted; solid material kept".to_string(),
            );
        }
        if boolean(material.get("flatShading")).unwrap_or(false) {
            self.skipped(
                &format!("{path}.material.flatShading"),
                &kind,
                "flatShading not converted (smooth normals kept)".to_string(),
            );
        }
        if boolean(material.get("vertexColors")).unwrap_or(false) {
            self.converted(
                &format!("{path}.material.vertexColors"),
                &kind,
                "vertex colors carried on custom mesh when present in geometry".to_string(),
            );
        }
        // Texture maps by reference.
        let mut textures = crate::MaterialTextures::default();
        let map_slots: [(&str, &str, bool); 6] = [
            ("map", "base_color", true),
            ("normalMap", "normal", false),
            ("aoMap", "occlusion", false),
            ("emissiveMap", "emissive", true),
            ("roughnessMap", "metallic_roughness", false),
            ("metalnessMap", "metallic_roughness", false),
        ];
        for (three_key, slot, srgb) in map_slots {
            if let Some(value) = material.get(three_key) {
                if !value.is_null() {
                    if let Some(id) =
                        self.register_texture(value, srgb, &format!("{path}.material.{three_key}"))
                    {
                        match slot {
                            "base_color" => textures.base_color = Some(id),
                            "normal" => textures.normal = Some(id),
                            "occlusion" => textures.occlusion = Some(id),
                            "emissive" => textures.emissive = Some(id),
                            "metallic_roughness" => {
                                if textures.metallic_roughness.is_some() {
                                    self.skipped(
                                        &format!("{path}.material.{three_key}"),
                                        &kind,
                                        "roughnessMap and metalnessMap share one packed metallic_roughness slot (glTF G/B); second map dropped — repack manually"
                                            .to_string(),
                                    );
                                } else {
                                    textures.metallic_roughness = Some(id);
                                    self.converted(
                                        &format!("{path}.material.{three_key}"),
                                        &kind,
                                        "map bound to packed metallic_roughness slot (glTF G=roughness B=metallic); Three.js single-channel map may need repacking"
                                            .to_string(),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        for (three_key, why) in [
            ("bumpMap", "bump mapping not converted (use normalMap)"),
            (
                "displacementMap",
                "displacement mapping needs a manual port",
            ),
            (
                "alphaMap",
                "alphaMap not converted (use map alpha + alphaTest)",
            ),
            (
                "envMap",
                "per-material envMap not converted (scene environment instead)",
            ),
            ("lightMap", "lightMap not converted"),
            ("specularMap", "specularMap not converted"),
            ("gradientMap", "toon gradientMap not converted"),
        ] {
            if material
                .get(three_key)
                .map(|v| !v.is_null())
                .unwrap_or(false)
            {
                if three_key == "displacementMap" {
                    self.manual(
                        &format!("{path}.material.{three_key}"),
                        &kind,
                        why.to_string(),
                    );
                } else {
                    self.skipped(
                        &format!("{path}.material.{three_key}"),
                        &kind,
                        why.to_string(),
                    );
                }
            }
        }
        let sheen_color = match material.get("sheenColor") {
            Some(_) => color(
                material.get("sheenColor"),
                &format!("{path}.material.sheenColor"),
            )?,
            None => Color::new(1.0, 1.0, 1.0, 1.0),
        };
        let attenuation_color = match material.get("attenuationColor") {
            Some(_) => color(
                material.get("attenuationColor"),
                &format!("{path}.material.attenuationColor"),
            )?,
            None => Color::new(1.0, 1.0, 1.0, 1.0),
        };
        if m("specularIntensity").is_some() || material.get("specularColor").is_some() {
            self.skipped(
                &format!("{path}.material.specularIntensity"),
                &kind,
                "physical specular intensity/color not in the material model".to_string(),
            );
        }
        let transmission = m("transmission").unwrap_or(0.0).clamp(0.0, 1.0);
        if transmission > 0.0 && metallic > 0.0 {
            self.converted(
                &format!("{path}.material"),
                &kind,
                "metalness forced to 0 under transmission (material model rule)".to_string(),
            );
            metallic = 0.0;
        }
        Ok(MaterialOut::Converted(Box::new(Material {
            base_color: base,
            metallic,
            roughness,
            emissive: emissive_out,
            emissive_intensity,
            alpha_mode,
            alpha_cutoff,
            double_sided: material.get("side").and_then(Value::as_u64) == Some(2),
            cast_shadow: boolean(node.get("castShadow")).unwrap_or(true),
            receive_shadow: boolean(node.get("receiveShadow")).unwrap_or(true),
            premultiplied: boolean(material.get("premultipliedAlpha")).unwrap_or(false),
            clearcoat: m("clearcoat").unwrap_or(0.0).clamp(0.0, 1.0),
            clearcoat_roughness: m("clearcoatRoughness").unwrap_or(0.0).clamp(0.0, 1.0),
            sheen: m("sheen").unwrap_or(0.0).clamp(0.0, 1.0),
            sheen_color,
            anisotropy: m("anisotropy").unwrap_or(0.0).clamp(0.0, 1.0),
            anisotropy_rotation: m("anisotropyRotation")
                .map(|r| r.to_degrees())
                .unwrap_or(0.0),
            transmission,
            ior: m("ior").unwrap_or(1.5),
            thickness: m("thickness").unwrap_or(0.0).max(0.0),
            attenuation_color,
            subsurface: 0.0,
            iridescence: m("iridescence").unwrap_or(0.0).clamp(0.0, 1.0),
            normal_scale: material
                .get("normalScale")
                .map(|v| vec3(Some(v), Vec3::ONE).x)
                .unwrap_or(1.0),
            ao_strength: m("aoMapIntensity").unwrap_or(1.0),
            textures,
            ..Material::default()
        })))
    }
}

// ---------------------------------------------------------------------
// Nodes
// ---------------------------------------------------------------------

impl Converter {
    fn unique_name(&mut self, node: &Value, fallback: &str) -> String {
        self.counter += 1;
        let base = node
            .get("name")
            .and_then(Value::as_str)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(fallback)
            .to_string();
        if self.nodes.iter().any(|n| n.name == base) {
            format!("{base}-{}", self.counter)
        } else {
            base
        }
    }

    fn decorate(&self, scene_node: &mut SceneNode, node: &Value, parent: Option<String>) {
        scene_node.parent = parent;
        scene_node.transform = transform_of(node);
        scene_node.visible = boolean(node.get("visible")).unwrap_or(true);
        if let Some(order) = num(node.get("renderOrder")) {
            scene_node.order = order as i32;
        }
        if let Some(user_data) = node.get("userData").and_then(Value::as_object) {
            for (key, value) in user_data {
                let text = match value {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                // Metadata keys become RMScript record keys;
                // sanitize once here so RON and RMS agree.
                let key: String = key
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '_' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let key = if key
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(true)
                {
                    format!("_{key}")
                } else {
                    key
                };
                scene_node.metadata.insert(key, text);
            }
        }
        if let Some(layers) = node.get("layers").and_then(Value::as_array) {
            for layer in layers {
                if let Some(name) = layer.as_str() {
                    scene_node.layers.push(name.to_string());
                } else if let Some(mask) = layer.as_u64() {
                    scene_node.layers.push(format!("three-layer-{mask}"));
                }
            }
        }
    }

    fn push_node(&mut self, node: &Value, path: &str, kind_label: &str, scene_node: SceneNode) {
        let original = node
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !original.is_empty() {
            self.name_map
                .entry(original)
                .or_insert_with(|| scene_node.name.clone());
        }
        self.source_comments.insert(
            scene_node.name.clone(),
            format!("source {path} {kind_label} {:?}", scene_node.name),
        );
        self.nodes.push(scene_node);
    }

    fn convert_children(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
    ) -> Result<(), ThreeError> {
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for (i, child) in children.iter().enumerate() {
                self.convert_node(child, &format!("{path}.children[{i}]"), parent.clone())?;
            }
        }
        Ok(())
    }

    fn placeholder(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
        kind_label: &str,
        detail: String,
    ) -> Result<(), ThreeError> {
        let name = self.unique_name(node, "manual");
        let mut scene_node = SceneNode::new(&name, NodeKind::Group);
        self.decorate(&mut scene_node, node, parent);
        scene_node
            .metadata
            .insert("three_manual".to_string(), detail.clone());
        self.push_node(node, path, kind_label, scene_node);
        self.manual(path, kind_label, detail);
        self.convert_children(node, path, Some(name))
    }

    fn mesh_node(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
        kind_label: &str,
        skin: Option<String>,
        morph_weights: Vec<f32>,
    ) -> Result<(), ThreeError> {
        let geometry_raw = node.get("geometry");
        let geometry = self.resolve(geometry_raw, &self.geometries).cloned();
        let geometry = geometry.unwrap_or_else(|| json!({"type": "BoxGeometry"}));
        let geometry_kind = geometry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("BoxGeometry")
            .to_string();
        if geometry_kind == "TextGeometry" {
            // Font glyph geometry is a manual port; keep the
            // text itself as a Text node so content survives.
            let text = geometry
                .get("text")
                .and_then(Value::as_str)
                .or_else(|| node.get("text").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            let name = self.unique_name(node, "text");
            let mut scene_node = SceneNode::new(
                &name,
                NodeKind::Text {
                    text: if text.is_empty() { name.clone() } else { text },
                    font_size_px: num(geometry.get("size")).map(|s| s * 48.0).unwrap_or(48.0),
                    color: Color::default(),
                },
            );
            self.decorate(&mut scene_node, node, parent);
            self.push_node(node, path, kind_label, scene_node);
            self.manual(
                path,
                "TextGeometry",
                "3D font glyph geometry not generated; text kept as a Text node — supply a font and rebuild, or import a GLB".to_string(),
            );
            return self.convert_children(node, path, Some(name));
        }
        let material = match self.material_of(node, path)? {
            MaterialOut::Converted(material) => *material,
            MaterialOut::Manual(detail) => {
                return self.placeholder(node, path, parent, kind_label, detail);
            }
        };
        let geometry_result = match geometry_of(&geometry, path) {
            Ok(result) => result,
            Err(e) => {
                return self.placeholder(
                    node,
                    path,
                    parent,
                    kind_label,
                    format!("{} — placeholder group preserves hierarchy", e.message),
                );
            }
        };
        for note in &geometry_result.notes {
            self.converted(path, &geometry_kind, note.clone());
        }
        let name = self.unique_name(node, "mesh");
        let transform = transform_of(node);
        let mut scene_node = match geometry_result.out {
            GeometryOut::Primitive(kind, size) => {
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::Mesh {
                        geometry: kind,
                        material,
                        skin,
                        morph_weights,
                        lod: Vec::new(),
                    },
                );
                self.decorate(&mut scene_node, node, parent);
                scene_node.transform.scale = Vec3::new(
                    transform.scale.x * size.x,
                    transform.scale.y * size.y,
                    transform.scale.z * size.z,
                );
                self.scale_factors.insert(name.clone(), size);
                scene_node
            }
            GeometryOut::Custom(mesh, colors) => {
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::CustomMesh {
                        positions: mesh.positions,
                        normals: mesh.normals,
                        uvs: mesh.uvs,
                        colors,
                        indices: mesh.indices,
                        material,
                        skin,
                        morph_weights,
                    },
                );
                self.decorate(&mut scene_node, node, parent);
                scene_node
            }
        };
        scene_node.visible = boolean(node.get("visible")).unwrap_or(true);
        self.push_node(node, path, kind_label, scene_node);
        self.converted(
            path,
            kind_label,
            format!("{geometry_kind} -> node '{name}'"),
        );
        self.convert_children(node, path, Some(name))
    }

    fn convert_node(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
    ) -> Result<(), ThreeError> {
        let kind = node
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("Object3D")
            .to_string();
        let transform = transform_of(node);
        match kind.as_str() {
            "Scene" | "Object3D" | "Group" | "Bone" => {
                let name = self.unique_name(node, "group");
                let mut scene_node = SceneNode::new(&name, NodeKind::Group);
                self.decorate(&mut scene_node, node, parent);
                if kind == "Bone" {
                    scene_node
                        .metadata
                        .insert("three_bone".to_string(), "true".to_string());
                }
                self.push_node(node, path, &kind, scene_node);
                self.converted(path, &kind, format!("hierarchy group '{name}'"));
                self.convert_children(node, path, Some(name))
            }
            "Mesh" => self.mesh_node(node, path, parent, "Mesh", None, Vec::new()),
            "SkinnedMesh" => {
                // Skin/morph references carry over; bind matrices
                // and skeleton weights are a manual/GLB port.
                let skin = node
                    .get("skeleton")
                    .and_then(|s| {
                        s.as_str().map(|s| s.to_string()).or_else(|| {
                            s.get("name").and_then(Value::as_str).map(|s| s.to_string())
                        })
                    })
                    .or_else(|| {
                        node.get("skin")
                            .and_then(Value::as_str)
                            .map(|s| s.to_string())
                    });
                let morph_weights: Vec<f32> = node
                    .get("morphTargetInfluences")
                    .and_then(Value::as_array)
                    .map(|items| items.iter().map(|v| num(Some(v)).unwrap_or(0.0)).collect())
                    .unwrap_or_default();
                if let Some(asset) = node.get("asset").and_then(Value::as_str) {
                    let name = self.unique_name(node, "character");
                    let clip = node
                        .get("clip")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string());
                    let mut scene_node = SceneNode::new(
                        &name,
                        NodeKind::Character {
                            asset: asset.to_string(),
                            clip,
                        },
                    );
                    self.decorate(&mut scene_node, node, parent);
                    self.push_node(node, path, &kind, scene_node);
                    self.converted(
                        path,
                        &kind,
                        format!("skinned asset reference '{asset}' -> character node '{name}'"),
                    );
                    return self.convert_children(node, path, Some(name));
                }
                self.manual(
                    path,
                    "SkinnedMesh",
                    "skeleton bind matrices/weights not converted; bind-pose mesh + skin/morph references kept — import the GLB for real skinning".to_string(),
                );
                self.mesh_node(node, path, parent, "SkinnedMesh", skin, morph_weights)
            }
            "InstancedMesh" => {
                let geometry_raw = node.get("geometry");
                let geometry = self
                    .resolve(geometry_raw, &self.geometries)
                    .cloned()
                    .unwrap_or_else(|| json!({"type": "BoxGeometry"}));
                let geometry_kind = geometry
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("BoxGeometry")
                    .to_string();
                let material = match self.material_of(node, path)? {
                    MaterialOut::Converted(material) => *material,
                    MaterialOut::Manual(detail) => {
                        return self.placeholder(node, path, parent, &kind, detail);
                    }
                };
                let geometry_result = match geometry_of(&geometry, path) {
                    Ok(result) => result,
                    Err(e) => {
                        return self.placeholder(node, path, parent, &kind, e.message);
                    }
                };
                for note in &geometry_result.notes {
                    self.converted(path, &geometry_kind, note.clone());
                }
                // Instance transforms: explicit list, or
                // instanceMatrix flat array (column-major 4x4s).
                let mut instance_transforms: Vec<Transform> = Vec::new();
                let mut instance_colors: Vec<Color> = Vec::new();
                if let Some(list) = node.get("instances").and_then(Value::as_array) {
                    for (i, instance) in list.iter().enumerate() {
                        instance_transforms.push(transform_of(instance));
                        instance_colors.push(color(
                            instance.get("color"),
                            &format!("{path}.instances[{i}].color"),
                        )?);
                    }
                } else if let Some(flat) = node.get("instanceMatrix").and_then(Value::as_array) {
                    for chunk in flat.chunks_exact(16) {
                        let fake = json!({"matrix": chunk});
                        instance_transforms.push(transform_of(&fake));
                        instance_colors.push(Color::new(1.0, 1.0, 1.0, 1.0));
                    }
                } else if let Some(count) = node.get("count").and_then(Value::as_u64) {
                    self.skipped(
                        path,
                        &kind,
                        format!(
                            "InstancedMesh count {count} without instance matrices; identity instances used"
                        ),
                    );
                    instance_transforms = vec![Transform::default(); count as usize];
                    instance_colors = vec![Color::new(1.0, 1.0, 1.0, 1.0); count as usize];
                }
                if let Some(colors) = node.get("instanceColor").and_then(Value::as_array) {
                    for (i, entry) in colors.iter().enumerate() {
                        if i < instance_colors.len() {
                            instance_colors[i] =
                                color(Some(entry), &format!("{path}.instanceColor[{i}]"))?;
                        }
                    }
                }
                match geometry_result.out {
                    GeometryOut::Primitive(primitive, size) => {
                        let name = self.unique_name(node, "instanced");
                        let instances: Vec<InstanceData> = instance_transforms
                            .iter()
                            .zip(&instance_colors)
                            .map(|(t, c)| InstanceData {
                                position: t.position,
                                rotation_euler_deg: t.rotation_euler_deg,
                                scale: Vec3::new(
                                    t.scale.x * size.x,
                                    t.scale.y * size.y,
                                    t.scale.z * size.z,
                                ),
                                color: *c,
                            })
                            .collect();
                        let count = instances.len();
                        let mut scene_node = SceneNode::new(
                            &name,
                            NodeKind::InstancedMesh {
                                geometry: primitive,
                                material,
                                instances,
                            },
                        );
                        self.decorate(&mut scene_node, node, parent);
                        self.push_node(node, path, &kind, scene_node);
                        self.converted(
                            path,
                            &kind,
                            format!("{geometry_kind} x{count} instances -> node '{name}'"),
                        );
                        self.convert_children(node, path, Some(name))
                    }
                    GeometryOut::Custom(mesh, colors) => {
                        // No instanced custom mesh in the model:
                        // expand to one node per instance.
                        let group_name = self.unique_name(node, "instanced");
                        let mut group = SceneNode::new(&group_name, NodeKind::Group);
                        self.decorate(&mut group, node, parent);
                        self.push_node(node, path, &kind, group);
                        let count = instance_transforms.len();
                        for (i, t) in instance_transforms.iter().enumerate() {
                            let name = format!("{group_name}-{i}");
                            let mut scene_node = SceneNode::new(
                                &name,
                                NodeKind::CustomMesh {
                                    positions: mesh.positions.clone(),
                                    normals: mesh.normals.clone(),
                                    uvs: mesh.uvs.clone(),
                                    colors: colors.clone(),
                                    indices: mesh.indices.clone(),
                                    material: material.clone(),
                                    skin: None,
                                    morph_weights: Vec::new(),
                                },
                            );
                            scene_node.parent = Some(group_name.clone());
                            scene_node.transform = *t;
                            self.nodes.push(scene_node);
                        }
                        self.converted(
                            path,
                            &kind,
                            format!(
                                "{geometry_kind} x{count} instances expanded to custom mesh nodes (no instanced custom mesh in model)"
                            ),
                        );
                        self.convert_children(node, path, Some(group_name))
                    }
                }
            }
            "Points" => {
                let geometry_raw = node.get("geometry");
                let geometry = self
                    .resolve(geometry_raw, &self.geometries)
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let attributes = geometry.get("attributes").unwrap_or(&geometry);
                let positions = points3(
                    attributes
                        .get("position")
                        .or_else(|| node.get("points"))
                        .or_else(|| node.get("positions")),
                );
                if positions.is_empty() {
                    self.skipped(path, &kind, "Points without positions dropped".to_string());
                    return self.convert_children(node, path, parent);
                }
                let material = match self.material_of(node, path)? {
                    MaterialOut::Converted(material) => *material,
                    MaterialOut::Manual(detail) => {
                        return self.placeholder(node, path, parent, &kind, detail);
                    }
                };
                let size = node
                    .get("material")
                    .and_then(|m| num(m.get("size")))
                    .unwrap_or(0.05);
                let name = self.unique_name(node, "points");
                let instances: Vec<InstanceData> = positions
                    .iter()
                    .map(|p| InstanceData {
                        position: *p,
                        rotation_euler_deg: Vec3::ZERO,
                        scale: Vec3::new(size, size, size),
                        color: Color::new(1.0, 1.0, 1.0, 1.0),
                    })
                    .collect();
                let count = instances.len();
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::InstancedMesh {
                        geometry: PrimitiveKind::Sphere,
                        material,
                        instances,
                    },
                );
                self.decorate(&mut scene_node, node, parent);
                self.push_node(node, path, &kind, scene_node);
                self.converted(
                    path,
                    &kind,
                    format!("{count} points approximated as instanced spheres (size {size})"),
                );
                self.convert_children(node, path, Some(name))
            }
            "Line" | "LineSegments" | "LineLoop" => {
                let geometry_raw = node.get("geometry");
                let geometry = self
                    .resolve(geometry_raw, &self.geometries)
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let attributes = geometry.get("attributes").unwrap_or(&geometry);
                let positions = points3(
                    attributes
                        .get("position")
                        .or_else(|| node.get("points"))
                        .or_else(|| node.get("positions")),
                );
                if positions.len() < 2 {
                    self.skipped(path, &kind, "Line without points dropped".to_string());
                    return self.convert_children(node, path, parent);
                }
                let name = self.unique_name(node, "line");
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::Curve {
                        points: positions,
                        closed: kind == "LineLoop",
                    },
                );
                self.decorate(&mut scene_node, node, parent);
                self.push_node(node, path, &kind, scene_node);
                self.manual(
                    path,
                    &kind,
                    "line path preserved as a Curve node; line rendering/width is manual (curve nodes are not drawn)".to_string(),
                );
                self.convert_children(node, path, Some(name))
            }
            "Sprite" => {
                let material_raw = node.get("material");
                let material = self.resolve(material_raw, &self.materials).cloned();
                let map_ref = material
                    .as_ref()
                    .and_then(|m| m.get("map").cloned())
                    .or_else(|| node.get("map").cloned());
                let asset = match &map_ref {
                    Some(value) => self
                        .register_texture(value, true, &format!("{path}.material.map"))
                        .and_then(|id| {
                            self.textures
                                .iter()
                                .find(|t| t.id == id)
                                .map(|t| t.path.clone())
                        })
                        .unwrap_or_else(|| "sprite.png".to_string()),
                    None => "sprite.png".to_string(),
                };
                if map_ref.is_none() {
                    self.manual(
                        path,
                        &kind,
                        "Sprite without a map texture; placeholder asset 'sprite.png' — bind a real image".to_string(),
                    );
                }
                let name = self.unique_name(node, "sprite");
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::Sprite {
                        asset,
                        billboard: true,
                    },
                );
                self.decorate(&mut scene_node, node, parent);
                self.push_node(node, path, &kind, scene_node);
                self.converted(path, &kind, format!("sprite node '{name}' (billboard)"));
                self.convert_children(node, path, Some(name))
            }
            "DirectionalLight" => {
                let target = vec3(node.get("target"), Vec3::ZERO);
                let direction = transform.position - target;
                let direction = if direction.length() == 0.0 {
                    Vec3::new(0.5, 1.0, 0.3)
                } else {
                    direction
                };
                if self.lights.directional.is_some() {
                    self.skipped(
                        path,
                        &kind,
                        "second DirectionalLight dropped (model has one directional slot)"
                            .to_string(),
                    );
                    return Ok(());
                }
                let shadow_extent = node
                    .get("shadow")
                    .and_then(|s| s.get("camera"))
                    .and_then(|c| num(c.get("right")))
                    .unwrap_or(8.0)
                    .abs()
                    .max(0.1);
                self.lights.directional = Some(DirectionalLight {
                    id: node
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("directional")
                        .to_string(),
                    direction,
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    cast_shadow: boolean(node.get("castShadow")).unwrap_or(false),
                    shadow_bias: node
                        .get("shadow")
                        .and_then(|s| num(s.get("bias")))
                        .map(|b| b.abs())
                        .unwrap_or(0.0005),
                    shadow_extent,
                    ..Default::default()
                });
                self.converted(
                    path,
                    &kind,
                    "directional light (toward-light direction)".to_string(),
                );
                Ok(())
            }
            "PointLight" => {
                let id = self.unique_name(node, "point-light");
                if boolean(node.get("castShadow")).unwrap_or(false) {
                    self.skipped(
                        path,
                        &kind,
                        "point light castShadow dropped (no point shadow maps)".to_string(),
                    );
                }
                self.lights.point.push(PointLight {
                    id: id.clone(),
                    position: transform.position,
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    range: num(node.get("distance")).unwrap_or(0.0),
                    ..Default::default()
                });
                self.converted(path, &kind, format!("point light '{id}'"));
                Ok(())
            }
            "SpotLight" => {
                let target = vec3(node.get("target"), Vec3::ZERO);
                let direction = target - transform.position;
                let id = self.unique_name(node, "spot-light");
                let angle_deg = num(node.get("angle"))
                    .map(|a| a.to_degrees().clamp(0.0, 90.0))
                    .unwrap_or(35.0);
                let penumbra = num(node.get("penumbra")).unwrap_or(0.0).clamp(0.0, 1.0);
                if boolean(node.get("castShadow")).unwrap_or(false) {
                    self.skipped(
                        path,
                        &kind,
                        "spot light castShadow dropped (no spot shadow maps; directional only)"
                            .to_string(),
                    );
                }
                self.lights.spot.push(SpotLight {
                    id: id.clone(),
                    position: transform.position,
                    direction: if direction.length() == 0.0 {
                        Vec3::new(0.0, -1.0, 0.0)
                    } else {
                        direction
                    },
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    range: num(node.get("distance")).unwrap_or(0.0),
                    inner_cone_degrees: angle_deg * (1.0 - penumbra),
                    outer_cone_degrees: angle_deg,
                    ..Default::default()
                });
                self.converted(
                    path,
                    &kind,
                    format!("spot light '{id}' (penumbra -> inner cone)"),
                );
                Ok(())
            }
            "AmbientLight" => {
                self.lights.ambient.color = color(node.get("color"), &format!("{path}.color"))?;
                self.lights.ambient.intensity = num(node.get("intensity")).unwrap_or(0.25);
                self.converted(path, &kind, "ambient light".to_string());
                Ok(())
            }
            "HemisphereLight" => {
                self.lights.hemisphere = Some(HemisphereLight {
                    sky_color: color(node.get("color"), &format!("{path}.color"))?,
                    ground_color: color(node.get("groundColor"), &format!("{path}.groundColor"))?,
                    intensity: num(node.get("intensity")).unwrap_or(0.5),
                    ..Default::default()
                });
                self.converted(path, &kind, "hemisphere light".to_string());
                Ok(())
            }
            "RectAreaLight" => {
                // Model has real area lights; Three.js rect
                // area faces its -Z (lookAt direction).
                let target = vec3(
                    node.get("lookAt"),
                    transform.position + Vec3::new(0.0, 0.0, -1.0),
                );
                let direction = target - transform.position;
                let id = self.unique_name(node, "area-light");
                if boolean(node.get("castShadow")).unwrap_or(false) {
                    self.skipped(
                        path,
                        &kind,
                        "rect area light castShadow dropped (no area shadow maps)".to_string(),
                    );
                }
                self.lights.area.push(crate::AreaLight {
                    id: id.clone(),
                    position: transform.position,
                    direction: if direction.length() == 0.0 {
                        Vec3::new(0.0, 0.0, -1.0)
                    } else {
                        direction
                    },
                    width: num(node.get("width")).unwrap_or(1.0),
                    height: num(node.get("height")).unwrap_or(1.0),
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    ..Default::default()
                });
                self.converted(
                    path,
                    &kind,
                    format!(
                        "rect area light '{id}' -> area light (renderer approximates area falloff)"
                    ),
                );
                Ok(())
            }
            "PerspectiveCamera" | "OrthographicCamera" => {
                if self.camera.is_some() {
                    self.skipped(
                        path,
                        &kind,
                        "additional camera dropped (first camera wins)".to_string(),
                    );
                    return Ok(());
                }
                let look_at = vec3(node.get("lookAt"), Vec3::ZERO);
                self.camera = Some(if kind == "PerspectiveCamera" {
                    Camera {
                        position: transform.position,
                        look_at,
                        fov_degrees: num(node.get("fov")).unwrap_or(45.0),
                        near: num(node.get("near")).unwrap_or(0.1),
                        far: num(node.get("far")).unwrap_or(100.0),
                        projection: CameraProjection::Perspective,
                        ortho_half_height: 3.0,
                    }
                } else {
                    let top = num(node.get("top")).unwrap_or(3.0);
                    let bottom = num(node.get("bottom")).unwrap_or(-top);
                    Camera {
                        position: transform.position,
                        look_at,
                        fov_degrees: 45.0,
                        near: num(node.get("near")).unwrap_or(0.1),
                        far: num(node.get("far")).unwrap_or(100.0),
                        projection: CameraProjection::Orthographic,
                        ortho_half_height: ((top - bottom) / 2.0).abs().max(0.001),
                    }
                });
                self.converted(path, &kind, "project camera".to_string());
                Ok(())
            }
            "LOD" => {
                self.skipped(
                    path,
                    &kind,
                    "LOD levels collapsed: children converted as plain hierarchy (distance switching manual)".to_string(),
                );
                let name = self.unique_name(node, "lod");
                let mut scene_node = SceneNode::new(&name, NodeKind::Group);
                self.decorate(&mut scene_node, node, parent);
                self.push_node(node, path, &kind, scene_node);
                self.convert_children(node, path, Some(name))
            }
            other => {
                self.skipped(
                    path,
                    other,
                    format!("node type '{other}' unsupported; dropped, children kept"),
                );
                self.convert_children(node, path, parent)
            }
        }
    }
}

// ---------------------------------------------------------------------
// Animation
// ---------------------------------------------------------------------

impl Converter {
    fn convert_animations(&mut self, input: &Value, root: &Value) {
        let clips = input
            .get("animations")
            .or_else(|| root.get("animations"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (clip_index, clip) in clips.iter().enumerate() {
            let clip_name = clip
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("clip")
                .to_string();
            let path = format!("$.animations[{clip_index}]");
            let Some(tracks) = clip.get("tracks").and_then(Value::as_array) else {
                continue;
            };
            for (track_index, track) in tracks.iter().enumerate() {
                let track_path = format!("{path}.tracks[{track_index}]");
                let name = track.get("name").and_then(Value::as_str).unwrap_or("");
                // Three.js track names: "node.property" or
                // "node.morphTargetInfluences[2]".
                let Some((target_raw, property_raw)) = name.rsplit_once('.') else {
                    self.skipped(
                        &track_path,
                        "AnimationTrack",
                        format!("track name '{name}' has no target.property form"),
                    );
                    continue;
                };
                let target = self
                    .name_map
                    .get(target_raw)
                    .cloned()
                    .unwrap_or_else(|| target_raw.to_string());
                if !self.nodes.iter().any(|n| n.name == target) {
                    self.skipped(
                        &track_path,
                        "AnimationTrack",
                        format!("track target '{target_raw}' is not a converted node"),
                    );
                    continue;
                }
                let times = flat_numbers(track.get("times"));
                let values = flat_numbers(track.get("values"));
                if times.is_empty() || values.is_empty() {
                    self.skipped(
                        &track_path,
                        "AnimationTrack",
                        "empty times/values".to_string(),
                    );
                    continue;
                }
                if let Some(last) = times.last() {
                    self.max_animation_time = self.max_animation_time.max(*last as f64);
                }
                let interpolation = track
                    .get("interpolation")
                    .and_then(Value::as_str)
                    .unwrap_or("Linear");
                let easing = match interpolation {
                    "Step" | "Discrete" => rm_animation::Easing::Step,
                    "Linear" => rm_animation::Easing::Linear,
                    other => {
                        self.converted(
                            &track_path,
                            "AnimationTrack",
                            format!("interpolation '{other}' approximated as linear keys"),
                        );
                        rm_animation::Easing::Linear
                    }
                };
                let property = match property_raw {
                    "position" => Some(AnimatedProperty::Position),
                    "scale" => Some(AnimatedProperty::Scale),
                    "quaternion" => Some(AnimatedProperty::RotationEulerDeg),
                    "rotation" => Some(AnimatedProperty::RotationEulerDeg),
                    _ => None,
                };
                let Some(property) = property else {
                    if property_raw.starts_with("morphTargetInfluences") {
                        self.manual(
                            &track_path,
                            "AnimationTrack",
                            format!("morph weight track '{name}' not converted (no morph track property); static morph_weights kept"),
                        );
                    } else {
                        self.manual(
                            &track_path,
                            "AnimationTrack",
                            format!("track '{name}' property '{property_raw}' not converted (position/quaternion/scale only)"),
                        );
                    }
                    continue;
                };
                let stride = if property_raw == "quaternion" { 4 } else { 3 };
                if values.len() < times.len() * stride {
                    self.skipped(
                        &track_path,
                        "AnimationTrack",
                        format!(
                            "values length {} < times {} x stride {stride}",
                            values.len(),
                            times.len()
                        ),
                    );
                    continue;
                }
                let keys: Vec<Vec3Keyframe> = times
                    .iter()
                    .enumerate()
                    .map(|(i, time)| {
                        let base = i * stride;
                        let value = if property_raw == "quaternion" {
                            quat_to_euler_deg([
                                values[base],
                                values[base + 1],
                                values[base + 2],
                                values[base + 3],
                            ])
                        } else if property_raw == "rotation" {
                            three_euler_to_deg(Vec3::new(
                                values[base],
                                values[base + 1],
                                values[base + 2],
                            ))
                        } else if property_raw == "scale" {
                            let raw = Vec3::new(values[base], values[base + 1], values[base + 2]);
                            match self.scale_factors.get(&target) {
                                Some(size) => {
                                    Vec3::new(raw.x * size.x, raw.y * size.y, raw.z * size.z)
                                }
                                None => raw,
                            }
                        } else {
                            Vec3::new(values[base], values[base + 1], values[base + 2])
                        };
                        Vec3Keyframe {
                            time: *time as f64,
                            value,
                            easing,
                        }
                    })
                    .collect();
                // Scale keys are multiplied by the geometry
                // size baked into node scale (see scale_factors).
                self.tracks.push(AnimationTrack {
                    uid: String::new(),
                    target: target.clone(),
                    property,
                    loop_mode: LoopMode::Once,
                    keys,
                });
                self.converted(
                    &track_path,
                    "AnimationTrack",
                    format!(
                        "clip '{clip_name}' track '{name}' -> {} keys on '{target}'{}",
                        times.len(),
                        if property_raw == "quaternion" {
                            " (quaternion keys decomposed to Euler; in-between interpolation differs)"
                        } else {
                            ""
                        }
                    ),
                );
            }
        }
    }
}

/// Convert a Three.js scene description into a RustMotion
/// project plus equivalent RMScript and a full report.
/// Accepts the documented subset shape and Object3D.toJSON
/// output (uuid registries + matrix transforms).
pub fn convert_three_scene(input: &Value) -> Result<ConvertedScene, ThreeError> {
    let root = input
        .get("scene")
        .or_else(|| input.get("object"))
        .unwrap_or(input);
    let registry = |key: &str| -> BTreeMap<String, Value> {
        let mut map = BTreeMap::new();
        if let Some(items) = input.get(key).and_then(Value::as_array) {
            for item in items {
                if let Some(uuid) = item.get("uuid").and_then(Value::as_str) {
                    map.insert(uuid.to_string(), item.clone());
                }
            }
        }
        map
    };
    let mut converter = Converter {
        nodes: Vec::new(),
        lights: Lights::default(),
        camera: None,
        textures: Vec::new(),
        tracks: Vec::new(),
        report: ConversionReport::default(),
        counter: 0,
        geometries: registry("geometries"),
        materials: registry("materials"),
        texture_refs: registry("textures"),
        images: registry("images"),
        source_comments: BTreeMap::new(),
        name_map: BTreeMap::new(),
        max_animation_time: 0.0,
        scale_factors: BTreeMap::new(),
    };
    converter.convert_node(root, "$", None)?;
    if let Some(camera) = input.get("camera") {
        if root.get("type").and_then(Value::as_str) != Some("PerspectiveCamera") {
            converter.convert_node(camera, "$.camera", None)?;
        }
    }
    converter.convert_animations(input, root);

    let mut project = Project::from_ron(
        "(format_version: 4, name: \"three-import\", width: 640, height: 360, fps: 30, duration_frames: 90)",
    )
    .map_err(|e| err("$", e.to_string()))?;
    project.name = root
        .get("name")
        .and_then(Value::as_str)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("three-import")
        .to_string();
    if let Some(background) = root.get("background") {
        if background.is_object() && background.get("type").is_some() {
            converter.manual(
                "$.background",
                "Background",
                "texture/cube background not converted; set a background color or environment manually".to_string(),
            );
        } else {
            project.background = color(Some(background), "$.background")?;
            converter.converted("$.background", "Background", "background color".to_string());
        }
    }
    if root
        .get("environment")
        .map(|v| !v.is_null())
        .unwrap_or(false)
    {
        converter.manual(
            "$.environment",
            "Environment",
            "scene environment map not converted; pick a RustMotion environment preset manually"
                .to_string(),
        );
    }
    if let Some(fog) = root.get("fog") {
        if !fog.is_null() {
            let fog_color = color(fog.get("color"), "$.fog.color")?;
            project.look.fog = Some(Fog {
                mode: if fog.get("type").and_then(Value::as_str) == Some("FogExp2") {
                    FogMode::Exponential
                } else {
                    FogMode::Linear
                },
                color: fog_color,
                near: num(fog.get("near")).unwrap_or(8.0),
                far: num(fog.get("far")).unwrap_or(40.0),
                density: num(fog.get("density")).unwrap_or(0.03),
            });
            converter.converted("$.fog", "Fog", "fog (linear/exponential)".to_string());
        }
    }
    if converter.max_animation_time > 0.0 {
        let frames = (converter.max_animation_time * project.fps as f64).ceil() as u64;
        project.duration_frames = frames.max(1);
    }
    project.nodes = converter.nodes;
    project.lights = converter.lights;
    project.textures = converter.textures;
    project.tracks = converter.tracks;
    if let Some(camera) = converter.camera {
        project.camera = camera;
    }
    project.look.pbr_enabled = true;
    project.look.tone_mapping = ToneMapping::Aces;
    project
        .validate()
        .map_err(|e| err("$", format!("converted project does not validate: {e}")))?;

    let rmscript =
        project_to_rmscript_with_comments(&project, &converter.source_comments, &converter.report);
    let warnings = converter.report.warnings();
    Ok(ConvertedScene {
        project,
        rmscript,
        report: converter.report,
        warnings,
    })
}

// ---------------------------------------------------------------------
// RMScript emission
// ---------------------------------------------------------------------

fn fmt_f32(v: f32) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let text = format!("{v}");
    text
}

fn fmt_vec3(v: Vec3) -> String {
    format!("vec3({}, {}, {})", fmt_f32(v.x), fmt_f32(v.y), fmt_f32(v.z))
}

fn fmt_color(c: Color) -> String {
    format!(
        "[{}, {}, {}, {}]",
        fmt_f32(c.r),
        fmt_f32(c.g),
        fmt_f32(c.b),
        fmt_f32(c.a)
    )
}

fn fmt_str(text: &str) -> String {
    format!("{text:?}")
}

fn var_name(prefix: &str, node_name: &str) -> String {
    let mut out = String::from(prefix);
    for c in node_name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    out
}

/// Material record literal; only non-default fields are
/// emitted (defaults match `Material::default()` and the
/// script builtin), keeping the script readable.
fn material_record(material: &Material) -> String {
    let default = Material::default();
    let mut fields: Vec<String> = vec![format!("color: {}", fmt_color(material.base_color))];
    if material.metallic != default.metallic {
        fields.push(format!("metallic: {}", fmt_f32(material.metallic)));
    }
    if material.roughness != default.roughness {
        fields.push(format!("roughness: {}", fmt_f32(material.roughness)));
    }
    if material.emissive != default.emissive {
        fields.push(format!("emissive: {}", fmt_color(material.emissive)));
    }
    if material.emissive_intensity != default.emissive_intensity {
        fields.push(format!(
            "emissive_intensity: {}",
            fmt_f32(material.emissive_intensity)
        ));
    }
    if material.alpha_mode != default.alpha_mode {
        fields.push(format!(
            "alpha_mode: {:?}",
            match material.alpha_mode {
                MaterialAlphaMode::Opaque => "opaque",
                MaterialAlphaMode::Mask => "mask",
                MaterialAlphaMode::Blend => "blend",
            }
        ));
    }
    if material.alpha_cutoff != default.alpha_cutoff {
        fields.push(format!("alpha_cutoff: {}", fmt_f32(material.alpha_cutoff)));
    }
    if material.double_sided != default.double_sided {
        fields.push(format!("double_sided: {}", material.double_sided));
    }
    if material.cast_shadow != default.cast_shadow {
        fields.push(format!("cast_shadow: {}", material.cast_shadow));
    }
    if material.receive_shadow != default.receive_shadow {
        fields.push(format!("receive_shadow: {}", material.receive_shadow));
    }
    if material.premultiplied != default.premultiplied {
        fields.push(format!("premultiplied: {}", material.premultiplied));
    }
    if material.clearcoat != 0.0 {
        fields.push(format!("clearcoat: {}", fmt_f32(material.clearcoat)));
    }
    if material.clearcoat_roughness != 0.0 {
        fields.push(format!(
            "clearcoat_roughness: {}",
            fmt_f32(material.clearcoat_roughness)
        ));
    }
    if material.sheen != 0.0 {
        fields.push(format!("sheen: {}", fmt_f32(material.sheen)));
        fields.push(format!("sheen_color: {}", fmt_color(material.sheen_color)));
    }
    if material.anisotropy != 0.0 {
        fields.push(format!("anisotropy: {}", fmt_f32(material.anisotropy)));
        fields.push(format!(
            "anisotropy_rotation: {}",
            fmt_f32(material.anisotropy_rotation)
        ));
    }
    if material.transmission != 0.0 {
        fields.push(format!("transmission: {}", fmt_f32(material.transmission)));
    }
    if material.ior != default.ior {
        fields.push(format!("ior: {}", fmt_f32(material.ior)));
    }
    if material.thickness != 0.0 {
        fields.push(format!("thickness: {}", fmt_f32(material.thickness)));
        fields.push(format!(
            "attenuation_color: {}",
            fmt_color(material.attenuation_color)
        ));
    }
    if material.subsurface != 0.0 {
        fields.push(format!("subsurface: {}", fmt_f32(material.subsurface)));
        fields.push(format!(
            "subsurface_color: {}",
            fmt_color(material.subsurface_color)
        ));
    }
    if material.iridescence != 0.0 {
        fields.push(format!("iridescence: {}", fmt_f32(material.iridescence)));
    }
    if material.normal_scale != default.normal_scale {
        fields.push(format!("normal_scale: {}", fmt_f32(material.normal_scale)));
    }
    if material.ao_strength != default.ao_strength {
        fields.push(format!("ao_strength: {}", fmt_f32(material.ao_strength)));
    }
    if !material.textures.is_empty() {
        let mut slots: Vec<String> = Vec::new();
        for (slot, id) in material.textures.iter() {
            slots.push(format!("{}: {:?}", slot.as_str(), id));
        }
        fields.push(format!("textures: {{{}}}", slots.join(", ")));
    }
    format!("{{{}}}", fields.join(", "))
}

fn node_material(node: &SceneNode) -> Option<&Material> {
    match &node.kind {
        NodeKind::Mesh { material, .. }
        | NodeKind::InstancedMesh { material, .. }
        | NodeKind::CustomMesh { material, .. }
        | NodeKind::Terrain { material, .. } => Some(material),
        _ => None,
    }
}

/// Emit RMScript that rebuilds `project` through scene
/// builtins. Reused materials/geometries become variables;
/// every node carries a comment naming its source.
pub fn project_to_rmscript(project: &Project) -> String {
    project_to_rmscript_with_comments(project, &BTreeMap::new(), &ConversionReport::default())
}

pub fn project_to_rmscript_with_comments(
    project: &Project,
    source_comments: &BTreeMap<String, String>,
    report: &ConversionReport,
) -> String {
    let mut out = String::new();
    out.push_str("// Generated by the Three.js migration bridge.\n");
    out.push_str("// Rebuilds the same scene as the converted RON project\n");
    out.push_str("// through scene builtins; edit freely from here.\n");
    if !report.converted.is_empty() || !report.skipped.is_empty() || !report.manual.is_empty() {
        out.push_str(&format!(
            "// Conversion report: {} converted, {} skipped, {} manual (see end of file).\n",
            report.converted.len(),
            report.skipped.len(),
            report.manual.len()
        ));
    }
    out.push_str(&format!(
        "set_project({{name: {:?}, width: {}, height: {}, fps: {}, duration_frames: {}, background: {}}});\n",
        project.name,
        project.width,
        project.height,
        project.fps,
        project.duration_frames,
        fmt_color(project.background)
    ));
    let camera = &project.camera;
    out.push_str(&format!(
        "set_camera({{position: {}, look_at: {}, fov: {}, near: {}, far: {}, projection: {:?}, ortho_half_height: {}}});\n",
        fmt_vec3(camera.position),
        fmt_vec3(camera.look_at),
        fmt_f32(camera.fov_degrees),
        fmt_f32(camera.near),
        fmt_f32(camera.far),
        match camera.projection {
            CameraProjection::Perspective => "perspective",
            CameraProjection::Orthographic => "orthographic",
        },
        fmt_f32(camera.ortho_half_height)
    ));
    // Lights (whole-struct edit: emit everything).
    let lights = &project.lights;
    let mut light_fields: Vec<String> = vec![
        format!("ambient_color: {}", fmt_color(lights.ambient.color)),
        format!("ambient_intensity: {}", fmt_f32(lights.ambient.intensity)),
    ];
    if let Some(dir) = &lights.directional {
        light_fields.push(format!("directional_id: {:?}", dir.id));
        light_fields.push(format!("direction: {}", fmt_vec3(dir.direction)));
        light_fields.push(format!("directional_color: {}", fmt_color(dir.color)));
        light_fields.push(format!("directional_intensity: {}", fmt_f32(dir.intensity)));
        light_fields.push(format!("cast_shadow: {}", dir.cast_shadow));
        light_fields.push(format!("shadow_bias: {}", fmt_f32(dir.shadow_bias)));
        light_fields.push(format!("shadow_extent: {}", fmt_f32(dir.shadow_extent)));
    }
    if let Some(hemi) = &lights.hemisphere {
        light_fields.push(format!(
            "hemisphere: {{sky_color: {}, ground_color: {}, intensity: {}}}",
            fmt_color(hemi.sky_color),
            fmt_color(hemi.ground_color),
            fmt_f32(hemi.intensity)
        ));
    }
    let point_list: Vec<String> = lights
        .point
        .iter()
        .map(|p| {
            format!(
                "{{id: {:?}, position: {}, color: {}, intensity: {}, range: {}, cast_shadow: {}}}",
                p.id,
                fmt_vec3(p.position),
                fmt_color(p.color),
                fmt_f32(p.intensity),
                fmt_f32(p.range),
                p.cast_shadow
            )
        })
        .collect();
    light_fields.push(format!("point: [{}]", point_list.join(", ")));
    let spot_list: Vec<String> = lights
        .spot
        .iter()
        .map(|s| {
            format!(
                "{{id: {:?}, position: {}, direction: {}, color: {}, intensity: {}, range: {}, inner_cone: {}, outer_cone: {}, cast_shadow: {}}}",
                s.id,
                fmt_vec3(s.position),
                fmt_vec3(s.direction),
                fmt_color(s.color),
                fmt_f32(s.intensity),
                fmt_f32(s.range),
                fmt_f32(s.inner_cone_degrees),
                fmt_f32(s.outer_cone_degrees),
                s.cast_shadow
            )
        })
        .collect();
    light_fields.push(format!("spot: [{}]", spot_list.join(", ")));
    let area_list: Vec<String> = lights
        .area
        .iter()
        .map(|a| {
            format!(
                "{{id: {:?}, position: {}, direction: {}, width: {}, height: {}, color: {}, intensity: {}, range: {}, cast_shadow: {}}}",
                a.id,
                fmt_vec3(a.position),
                fmt_vec3(a.direction),
                fmt_f32(a.width),
                fmt_f32(a.height),
                fmt_color(a.color),
                fmt_f32(a.intensity),
                fmt_f32(a.range),
                a.cast_shadow
            )
        })
        .collect();
    light_fields.push(format!("area: [{}]", area_list.join(", ")));
    out.push_str(&format!("set_lights({{{}}});\n", light_fields.join(", ")));
    // Texture registry.
    if !project.textures.is_empty() {
        let textures: Vec<String> = project
            .textures
            .iter()
            .map(|t| {
                let mut fields = vec![
                    format!("id: {:?}", t.id),
                    format!("path: {:?}", t.path),
                    format!(
                        "color_space: {:?}",
                        match t.color_space {
                            TextureColorSpace::Srgb => "Srgb",
                            TextureColorSpace::Linear => "Linear",
                            TextureColorSpace::Data => "Data",
                        }
                    ),
                ];
                if t.uv != UvTransform::default() {
                    fields.push(format!(
                        "uv: {{offset: {{x: {}, y: {}}}, tiling: {{x: {}, y: {}}}, rotation_degrees: {}}}",
                        fmt_f32(t.uv.offset.x),
                        fmt_f32(t.uv.offset.y),
                        fmt_f32(t.uv.tiling.x),
                        fmt_f32(t.uv.tiling.y),
                        fmt_f32(t.uv.rotation_degrees)
                    ));
                }
                format!("{{{}}}", fields.join(", "))
            })
            .collect();
        out.push_str(&format!(
            "set_material_library({{textures: [{}], materials: [], instances: []}});\n",
            textures.join(", ")
        ));
    }
    // Look.
    let mut look_fields = vec![
        format!("pbr: {}", project.look.pbr_enabled),
        format!(
            "tone_mapping: {:?}",
            match project.look.tone_mapping {
                ToneMapping::None => "none",
                ToneMapping::Aces => "aces",
                ToneMapping::Reinhard => "reinhard",
            }
        ),
    ];
    if let Some(fog) = &project.look.fog {
        look_fields.push(format!(
            "fog: {{mode: {:?}, color: {}, near: {}, far: {}, density: {}}}",
            match fog.mode {
                FogMode::Linear => "linear",
                FogMode::Exponential => "exponential",
            },
            fmt_color(fog.color),
            fmt_f32(fog.near),
            fmt_f32(fog.far),
            fmt_f32(fog.density)
        ));
    }
    out.push_str(&format!("set_look({{{}}});\n", look_fields.join(", ")));

    // Reused materials / geometries -> variables.
    let mut material_vars: BTreeMap<String, String> = BTreeMap::new(); // node name -> var
    {
        let mut groups: Vec<(&Material, Vec<&str>)> = Vec::new();
        for node in &project.nodes {
            if let Some(material) = node_material(node) {
                if let Some((_, names)) = groups.iter_mut().find(|(m, _)| *m == material) {
                    names.push(&node.name);
                } else {
                    groups.push((material, vec![&node.name]));
                }
            }
        }
        for (material, names) in groups {
            if names.len() >= 2 {
                let var = var_name("material_", names[0]);
                out.push_str(&format!(
                    "// Material shared by {} nodes: {}\nlet {var} = {};\n",
                    names.len(),
                    names.join(", "),
                    material_record(material)
                ));
                for name in names {
                    material_vars.insert(name.to_string(), var.clone());
                }
            }
        }
    }
    let mut geometry_vars: BTreeMap<String, String> = BTreeMap::new();
    {
        // Primitive kinds reused across nodes.
        let mut kind_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
        for node in &project.nodes {
            let kind = match &node.kind {
                NodeKind::Mesh { geometry, .. } | NodeKind::InstancedMesh { geometry, .. } => {
                    Some(geometry.as_str())
                }
                _ => None,
            };
            if let Some(kind) = kind {
                *kind_counts.entry(kind).or_default() += 1;
            }
        }
        for (kind, count) in &kind_counts {
            if *count >= 2 {
                let var = format!("geometry_{kind}");
                out.push_str(&format!("let {var} = {kind:?};\n"));
                geometry_vars.insert(kind.to_string(), var);
            }
        }
    }

    for node in &project.nodes {
        if let Some(comment) = source_comments.get(&node.name) {
            out.push_str(&format!("// {comment}\n"));
        }
        out.push_str(&node_rms(node, &material_vars, &geometry_vars));
        out.push('\n');
    }

    // Animation tracks.
    for track in &project.tracks {
        let property = match track.property {
            AnimatedProperty::Position => "position",
            AnimatedProperty::RotationEulerDeg => "rotation",
            AnimatedProperty::Scale => "scale",
        };
        let keys: Vec<String> = track
            .keys
            .iter()
            .map(|key| {
                let easing = match key.easing {
                    rm_animation::Easing::Step => "step",
                    rm_animation::Easing::Smoothstep => "smoothstep",
                    rm_animation::Easing::Cubic => "cubic",
                    _ => "linear",
                };
                format!("[{}, {}, {:?}]", key.time, fmt_vec3(key.value), easing)
            })
            .collect();
        out.push_str(&format!(
            "// Animation track: {} {}\nkeyframes({{target: {:?}, property: {:?}, keys: [{}], loop_mode: {:?}}});\n",
            track.target,
            property,
            track.target,
            property,
            keys.join(", "),
            match track.loop_mode {
                LoopMode::Once => "once",
                LoopMode::Loop => "loop",
                LoopMode::PingPong => "ping_pong",
            }
        ));
    }

    if !report.skipped.is_empty() || !report.manual.is_empty() {
        out.push_str("// ---- Conversion report: needs attention ----\n");
        for entry in &report.skipped {
            out.push_str(&format!(
                "// SKIPPED {} {}: {}\n",
                entry.path, entry.kind, entry.detail
            ));
        }
        for entry in &report.manual {
            out.push_str(&format!(
                "// MANUAL {} {}: {}\n",
                entry.path, entry.kind, entry.detail
            ));
        }
    }
    out
}

fn node_rms(
    node: &SceneNode,
    material_vars: &BTreeMap<String, String>,
    geometry_vars: &BTreeMap<String, String>,
) -> String {
    let mut fields: Vec<String> = vec![format!("name: {:?}", node.name)];
    let material_field = |node: &SceneNode, material: &Material| -> String {
        match material_vars.get(&node.name) {
            Some(var) => format!("material: {var}"),
            None => format!("material: {}", material_record(material)),
        }
    };
    let geometry_field = |kind: PrimitiveKind| -> String {
        match geometry_vars.get(kind.as_str()) {
            Some(var) => format!("geometry: {var}"),
            None => format!("geometry: {:?}", kind.as_str()),
        }
    };
    match &node.kind {
        NodeKind::Group => fields.push("kind: \"group\"".to_string()),
        NodeKind::Mesh {
            geometry,
            material,
            skin,
            morph_weights,
            ..
        } => {
            fields.push("kind: \"mesh\"".to_string());
            fields.push(geometry_field(*geometry));
            fields.push(material_field(node, material));
            if let Some(skin) = skin {
                fields.push(format!("skin: {skin:?}"));
            }
            if !morph_weights.is_empty() {
                let weights: Vec<String> = morph_weights.iter().map(|w| fmt_f32(*w)).collect();
                fields.push(format!("morph_weights: [{}]", weights.join(", ")));
            }
        }
        NodeKind::InstancedMesh {
            geometry,
            material,
            instances,
        } => {
            fields.push("kind: \"instanced_mesh\"".to_string());
            fields.push(geometry_field(*geometry));
            fields.push(material_field(node, material));
            let list: Vec<String> = instances
                .iter()
                .map(|instance| {
                    format!(
                        "{{position: {}, rotation: {}, scale: {}, color: {}}}",
                        fmt_vec3(instance.position),
                        fmt_vec3(instance.rotation_euler_deg),
                        fmt_vec3(instance.scale),
                        fmt_color(instance.color)
                    )
                })
                .collect();
            fields.push(format!("instances: [{}]", list.join(", ")));
        }
        NodeKind::CustomMesh {
            positions,
            normals,
            uvs,
            colors,
            indices,
            material,
            skin,
            morph_weights,
        } => {
            fields.push("kind: \"custom_mesh\"".to_string());
            let vec3_list = |items: &[Vec3]| -> String {
                let list: Vec<String> = items.iter().map(|p| fmt_vec3(*p)).collect();
                format!("[{}]", list.join(", "))
            };
            let mut data: Vec<String> = vec![format!("positions: {}", vec3_list(positions))];
            if !normals.is_empty() {
                data.push(format!("normals: {}", vec3_list(normals)));
            }
            if !uvs.is_empty() {
                let list: Vec<String> = uvs
                    .iter()
                    .map(|uv| format!("[{}, {}]", fmt_f32(uv[0]), fmt_f32(uv[1])))
                    .collect();
                data.push(format!("uvs: [{}]", list.join(", ")));
            }
            if !colors.is_empty() {
                let list: Vec<String> = colors.iter().map(|c| fmt_color(*c)).collect();
                data.push(format!("colors: [{}]", list.join(", ")));
            }
            let index_list: Vec<String> = indices.iter().map(|i| i.to_string()).collect();
            data.push(format!("indices: [{}]", index_list.join(", ")));
            fields.push(format!("mesh_data: {{{}}}", data.join(", ")));
            fields.push(material_field(node, material));
            if let Some(skin) = skin {
                fields.push(format!("skin: {skin:?}"));
            }
            if !morph_weights.is_empty() {
                let weights: Vec<String> = morph_weights.iter().map(|w| fmt_f32(*w)).collect();
                fields.push(format!("morph_weights: [{}]", weights.join(", ")));
            }
        }
        NodeKind::Sprite { asset, billboard } => {
            fields.push("kind: \"sprite\"".to_string());
            fields.push(format!("asset: {asset:?}"));
            fields.push(format!("billboard: {billboard}"));
        }
        NodeKind::Text {
            text,
            font_size_px,
            color,
        } => {
            fields.push("kind: \"text\"".to_string());
            fields.push(format!("text: {text:?}"));
            fields.push(format!("font_size_px: {}", fmt_f32(*font_size_px)));
            fields.push(format!("color: {}", fmt_color(*color)));
        }
        NodeKind::Curve { points, closed } => {
            fields.push("kind: \"curve\"".to_string());
            let list: Vec<String> = points.iter().map(|p| fmt_vec3(*p)).collect();
            fields.push(format!("points: [{}]", list.join(", ")));
            fields.push(format!("closed: {closed}"));
        }
        NodeKind::Character { asset, clip } => {
            fields.push("kind: \"character\"".to_string());
            fields.push(format!("asset: {asset:?}"));
            if let Some(clip) = clip {
                fields.push(format!("clip: {clip:?}"));
            }
        }
        other => {
            // Kinds the converter never produces: keep the name
            // and kind so the script stays honest about the gap.
            fields.push(format!("kind: {:?}", other.as_str()));
        }
    }
    if let Some(parent) = &node.parent {
        fields.push(format!("parent: {parent:?}"));
    }
    if node.order != 0 {
        fields.push(format!("order: {}", node.order));
    }
    fields.push(format!("position: {}", fmt_vec3(node.transform.position)));
    fields.push(format!(
        "rotation: {}",
        fmt_vec3(node.transform.rotation_euler_deg)
    ));
    fields.push(format!("scale: {}", fmt_vec3(node.transform.scale)));
    if node.pivot != Vec3::ZERO {
        fields.push(format!("pivot: {}", fmt_vec3(node.pivot)));
    }
    if !node.visible {
        fields.push("visible: false".to_string());
    }
    if !node.tags.is_empty() {
        let tags: Vec<String> = node.tags.iter().map(|t| fmt_str(t)).collect();
        fields.push(format!("tags: [{}]", tags.join(", ")));
    }
    if !node.layers.is_empty() {
        let layers: Vec<String> = node.layers.iter().map(|t| fmt_str(t)).collect();
        fields.push(format!("layers: [{}]", layers.join(", ")));
    }
    if !node.metadata.is_empty() {
        let entries: Vec<String> = node
            .metadata
            .iter()
            .map(|(k, v)| format!("{k}: {v:?}"))
            .collect();
        // Metadata keys must be valid record keys; converter
        // keys come from userData and may not be. Quote via
        // record with string keys is not RMScript syntax, so
        // only emit identifier-safe keys and comment the rest.
        let safe: Vec<String> = node
            .metadata
            .iter()
            .filter(|(k, _)| {
                !k.is_empty()
                    && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    && !k
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_digit())
                        .unwrap_or(false)
            })
            .map(|(k, v)| format!("{k}: {v:?}"))
            .collect();
        let _ = entries;
        if !safe.is_empty() {
            fields.push(format!("metadata: {{{}}}", safe.join(", ")));
        }
    }
    format!("add_node({{{}}});", fields.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NodeKind;
    use serde_json::json;

    fn scene(children: Value) -> Value {
        json!({"type": "Scene", "name": "test", "children": children})
    }

    #[test]
    fn geometries_materials_lights_and_report() {
        let converted = convert_three_scene(&scene(json!([
            {"type": "Mesh", "name": "cyl",
             "geometry": {"type": "CylinderGeometry", "radiusTop": 0.3, "radiusBottom": 0.3, "height": 2},
             "material": {"type": "MeshPhysicalMaterial", "color": 16711680, "roughness": 0.4,
                          "metalness": 0.2, "clearcoat": 0.5, "emissive": 256,
                          "map": "textures/albedo.png", "transparent": true, "opacity": 0.9},
             "position": [0, 1, 0], "castShadow": true,
             "userData": {"role": "hero"}},
            {"type": "Mesh", "name": "knot",
             "geometry": {"type": "TorusKnotGeometry", "radius": 0.4, "tube": 0.13},
             "material": {"type": "ShaderMaterial"}},
            {"type": "HemisphereLight", "name": "sky", "color": 16777215, "groundColor": 0, "intensity": 0.6},
            {"type": "RectAreaLight", "name": "soft", "color": 16777215, "intensity": 2,
             "width": 3, "height": 2, "position": [0, 3, 3]}
        ])))
        .expect("convert");
        let cyl = converted
            .project
            .nodes
            .iter()
            .find(|n| n.name == "cyl")
            .unwrap();
        match &cyl.kind {
            NodeKind::Mesh {
                geometry, material, ..
            } => {
                assert_eq!(*geometry, PrimitiveKind::Cylinder);
                assert_eq!(material.clearcoat, 0.5);
                assert_eq!(material.base_color.a, 0.9);
                assert!(material.textures.base_color.is_some());
            }
            other => panic!("expected mesh, got {other:?}"),
        }
        assert_eq!(cyl.metadata.get("role").map(|s| s.as_str()), Some("hero"));
        assert_eq!(converted.project.textures.len(), 1);
        assert!(converted.project.lights.hemisphere.is_some());
        assert_eq!(converted.project.lights.area.len(), 1);
        // ShaderMaterial is manual, never faked.
        assert_eq!(converted.report.manual.len(), 1);
        assert!(converted.report.manual[0].detail.contains("ShaderMaterial"));
        // RMS carries source comments + add_node.
        assert!(converted.rmscript.contains("// source"));
        assert!(converted.rmscript.contains("add_node("));
        converted.project.validate().expect("valid project");
    }

    #[test]
    fn animation_tracks_and_manual_morph() {
        let mut input = scene(json!([
            {"type": "Mesh", "name": "hero",
             "geometry": {"type": "BoxGeometry"},
             "material": {"type": "MeshStandardMaterial", "color": 255},
             "position": [0, 0.5, 0]}
        ]));
        input["animations"] = json!([{
            "name": "move", "duration": 2,
            "tracks": [
                {"name": "hero.position", "times": [0, 2],
                 "values": [0, 0.5, 0, 2, 0.5, 0]},
                {"name": "hero.morphTargetInfluences", "times": [0, 2], "values": [0, 1]}
            ]
        }]);
        let converted = convert_three_scene(&input).expect("convert");
        assert_eq!(converted.project.tracks.len(), 1);
        assert_eq!(converted.project.tracks[0].target, "hero");
        assert!(converted
            .report
            .manual
            .iter()
            .any(|e| e.detail.contains("morph")));
        assert!(converted.rmscript.contains("keyframes("));
    }

    #[test]
    fn reused_material_becomes_rms_variable() {
        let material = json!({"type": "MeshStandardMaterial", "color": 65280, "roughness": 0.5});
        let converted = convert_three_scene(&scene(json!([
            {"type": "Mesh", "name": "a",
             "geometry": {"type": "BoxGeometry"}, "material": material},
            {"type": "Mesh", "name": "b",
             "geometry": {"type": "BoxGeometry"}, "material": material,
             "position": [2, 0, 0]}
        ])))
        .expect("convert");
        assert!(converted.rmscript.contains("let material_a = {"));
        assert!(converted.rmscript.contains("material: material_a"));
        assert!(converted.rmscript.contains("let geometry_cube = \"cube\""));
    }

    #[test]
    fn buffer_attribute_array_form() {
        // Object3D.toJSON BufferAttribute shape
        // {"array": [...], "itemSize": n} for raw mesh,
        // Points and Line positions.
        let converted = convert_three_scene(&scene(json!([
            {"type": "Mesh", "name": "raw",
             "geometry": {"type": "BufferGeometry",
                          "attributes": {
                              "position": {"array": [0, 0, 0, 1, 0, 0, 0, 1, 0], "itemSize": 3},
                              "uv": {"array": [0, 0, 1, 0, 0, 1], "itemSize": 2}},
                          "index": {"array": [0, 1, 2], "itemSize": 1}},
             "material": {"type": "MeshStandardMaterial", "color": 65280}},
            {"type": "Points", "name": "sparks",
             "geometry": {"type": "BufferGeometry",
                          "attributes": {"position": {"array": [0, 1, 0, 1, 2, 0], "itemSize": 3}}},
             "material": {"type": "PointsMaterial", "color": 16777215, "size": 0.1}},
            {"type": "Line", "name": "guide",
             "geometry": {"type": "BufferGeometry",
                          "attributes": {"position": {"array": [0, 0, 0, 1, 1, 0], "itemSize": 3}}},
             "material": {"type": "LineBasicMaterial", "color": 16777215}}
        ])))
        .expect("convert");
        let names: Vec<&str> = converted
            .project
            .nodes
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert!(names.contains(&"raw"), "{names:?}");
        assert!(names.contains(&"sparks"), "{names:?}");
        assert!(names.contains(&"guide"), "{names:?}");
        assert!(
            !converted
                .report
                .skipped
                .iter()
                .any(|e| e.detail.contains("without")),
            "{:?}",
            converted.report.skipped
        );
        converted.project.validate().expect("valid project");
    }

    #[test]
    fn object3d_tojson_registries() {
        let input = json!({
            "metadata": {"version": 4.6, "type": "Object"},
            "geometries": [{"uuid": "g1", "type": "TorusGeometry", "radius": 0.7, "tube": 0.2}],
            "materials": [{"uuid": "m1", "type": "MeshStandardMaterial", "color": 255}],
            "object": {"uuid": "s1", "type": "Scene", "name": "tojson", "children": [
                {"uuid": "o1", "type": "Mesh", "name": "ring", "geometry": "g1",
                 "material": "m1", "matrix": [1,0,0,0, 0,1,0,0, 0,0,1,0, 0,1,0,1]}
            ]}
        });
        let converted = convert_three_scene(&input).expect("convert");
        let ring = converted
            .project
            .nodes
            .iter()
            .find(|n| n.name == "ring")
            .unwrap();
        assert!(matches!(
            &ring.kind,
            NodeKind::Mesh {
                geometry: PrimitiveKind::Torus,
                ..
            }
        ));
        assert_eq!(ring.transform.position.y, 1.0);
    }
}
