//! Geometry processing plans (Plan 3 C03 RM-4101..4150).
//!
//! Pure CPU mesh processing: area-weighted normals, tangents,
//! bounds, vertex welding, vertex-clustering decimation, box UV
//! projection, and mesh validation. No wgpu types. Phase A: not
//! wired into `lib.rs`, unverified until Phase B CI.

use std::collections::HashMap;

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}
fn normalize_or(v: Vec3, fallback: Vec3) -> Vec3 {
    let len = length(v);
    if len <= f32::EPSILON || !len.is_finite() {
        fallback
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshPlan {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub uvs: Vec<[f32; 2]>,
}

impl MeshPlan {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.indices.len() % 3 != 0 {
            problems.push("index count is not a multiple of 3".into());
        }
        let vertex_count = self.positions.len() as u32;
        for (i, index) in self.indices.iter().enumerate() {
            if *index >= vertex_count {
                problems.push(format!("index {i} references missing vertex {index}"));
                break;
            }
        }
        for (i, p) in self.positions.iter().enumerate() {
            if !p.iter().all(|c| c.is_finite()) {
                problems.push(format!("vertex {i} is non-finite"));
                break;
            }
        }
        if !self.uvs.is_empty() && self.uvs.len() != self.positions.len() {
            problems.push("uv count does not match vertex count".into());
        }
        let degenerate = self.degenerate_triangles();
        if degenerate > 0 {
            problems.push(format!("{degenerate} degenerate triangles"));
        }
        problems
    }
    pub fn degenerate_triangles(&self) -> usize {
        let mut count = 0;
        for tri in self.indices.chunks_exact(3) {
            let (a, b, c) = (
                self.positions[tri[0] as usize],
                self.positions[tri[1] as usize],
                self.positions[tri[2] as usize],
            );
            if length(cross(sub(b, a), sub(c, a))) <= f32::EPSILON {
                count += 1;
            }
        }
        count
    }
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = *self.positions.first()?;
        let mut min = first;
        let mut max = first;
        for p in &self.positions {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        Some((min, max))
    }
    pub fn bounding_sphere(&self) -> Option<(Vec3, f32)> {
        let (min, max) = self.bounds()?;
        let center = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let radius = self
            .positions
            .iter()
            .map(|p| length(sub(*p, center)))
            .fold(0.0f32, f32::max);
        Some((center, radius))
    }
    pub fn surface_area(&self) -> f32 {
        self.indices
            .chunks_exact(3)
            .map(|tri| {
                let (a, b, c) = (
                    self.positions[tri[0] as usize],
                    self.positions[tri[1] as usize],
                    self.positions[tri[2] as usize],
                );
                length(cross(sub(b, a), sub(c, a))) * 0.5
            })
            .sum()
    }
}

/// Area-weighted smooth vertex normals. Isolated vertices get +Y.
pub fn compute_normals(mesh: &MeshPlan) -> Vec<Vec3> {
    let mut normals = vec![[0.0f32; 3]; mesh.positions.len()];
    for tri in mesh.indices.chunks_exact(3) {
        let (ia, ib, ic) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let (a, b, c) = (
            mesh.positions[ia],
            mesh.positions[ib],
            mesh.positions[ic],
        );
        let face = cross(sub(b, a), sub(c, a));
        for i in [ia, ib, ic] {
            normals[i][0] += face[0];
            normals[i][1] += face[1];
            normals[i][2] += face[2];
        }
    }
    normals
        .into_iter()
        .map(|n| normalize_or(n, [0.0, 1.0, 0.0]))
        .collect()
}

/// Per-vertex tangents (xyz + handedness w) from UV gradients,
/// Gram-Schmidt orthogonalized against the normal. Requires UVs;
/// falls back to an arbitrary perpendicular when UVs are missing.
pub fn compute_tangents(mesh: &MeshPlan, normals: &[Vec3]) -> Vec<[f32; 4]> {
    let count = mesh.positions.len();
    let mut tan1 = vec![[0.0f32; 3]; count];
    let mut tan2 = vec![[0.0f32; 3]; count];
    if mesh.uvs.len() == count {
        for tri in mesh.indices.chunks_exact(3) {
            let (ia, ib, ic) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            let (a, b, c) = (
                mesh.positions[ia],
                mesh.positions[ib],
                mesh.positions[ic],
            );
            let (ua, ub, uc) = (mesh.uvs[ia], mesh.uvs[ib], mesh.uvs[ic]);
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let du1 = ub[0] - ua[0];
            let dv1 = ub[1] - ua[1];
            let du2 = uc[0] - ua[0];
            let dv2 = uc[1] - ua[1];
            let det = du1 * dv2 - du2 * dv1;
            if det.abs() <= f32::EPSILON {
                continue;
            }
            let r = 1.0 / det;
            let tangent = [
                (e1[0] * dv2 - e2[0] * dv1) * r,
                (e1[1] * dv2 - e2[1] * dv1) * r,
                (e1[2] * dv2 - e2[2] * dv1) * r,
            ];
            let bitangent = [
                (e2[0] * du1 - e1[0] * du2) * r,
                (e2[1] * du1 - e1[1] * du2) * r,
                (e2[2] * du1 - e1[2] * du2) * r,
            ];
            for i in [ia, ib, ic] {
                for k in 0..3 {
                    tan1[i][k] += tangent[k];
                    tan2[i][k] += bitangent[k];
                }
            }
        }
    }
    (0..count)
        .map(|i| {
            let n = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
            let t = tan1[i];
            let projected = [
                t[0] - n[0] * dot(n, t),
                t[1] - n[1] * dot(n, t),
                t[2] - n[2] * dot(n, t),
            ];
            let fallback = if n[1].abs() < 0.9 {
                normalize_or(cross([0.0, 1.0, 0.0], n), [1.0, 0.0, 0.0])
            } else {
                normalize_or(cross([1.0, 0.0, 0.0], n), [0.0, 0.0, 1.0])
            };
            let tangent = normalize_or(projected, fallback);
            let handedness = if dot(cross(n, tangent), tan2[i]) < 0.0 {
                -1.0
            } else {
                1.0
            };
            [tangent[0], tangent[1], tangent[2], handedness]
        })
        .collect()
}

/// Weld vertices closer than `epsilon` (quantized grid hashing).
/// Returns the welded mesh and how many vertices were merged away.
pub fn weld_vertices(mesh: &MeshPlan, epsilon: f32) -> (MeshPlan, usize) {
    let cell = epsilon.max(1e-6);
    let mut map: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let mut remap: Vec<u32> = Vec::with_capacity(mesh.positions.len());
    let mut positions: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for (i, p) in mesh.positions.iter().enumerate() {
        let key = (
            (p[0] / cell).round() as i64,
            (p[1] / cell).round() as i64,
            (p[2] / cell).round() as i64,
        );
        let index = *map.entry(key).or_insert_with(|| {
            positions.push(*p);
            if mesh.uvs.len() == mesh.positions.len() {
                uvs.push(mesh.uvs[i]);
            }
            (positions.len() - 1) as u32
        });
        remap.push(index);
    }
    let removed = mesh.positions.len() - positions.len();
    let indices = mesh
        .indices
        .iter()
        .map(|i| remap[*i as usize])
        .collect();
    (
        MeshPlan {
            positions,
            indices,
            uvs,
        },
        removed,
    )
}

/// Vertex-clustering decimation: merge vertices into grid cells of
/// `cell_size`, drop triangles that collapse. Deterministic output
/// order (first-seen cell order).
pub fn decimate_cluster(mesh: &MeshPlan, cell_size: f32) -> MeshPlan {
    let (welded, _) = weld_vertices(mesh, cell_size.max(1e-6));
    let mut indices = Vec::new();
    for tri in welded.indices.chunks_exact(3) {
        if tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2] {
            indices.extend_from_slice(tri);
        }
    }
    MeshPlan {
        positions: welded.positions,
        indices,
        uvs: welded.uvs,
    }
}

/// Box-projected UVs chosen by dominant normal axis, scaled by
/// world size so texel density is uniform.
pub fn box_uvs(positions: &[Vec3], normals: &[Vec3], scale: f32) -> Vec<[f32; 2]> {
    positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let n = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
            let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
            let uv = if ax >= ay && ax >= az {
                [p[2], p[1]]
            } else if ay >= az {
                [p[0], p[2]]
            } else {
                [p[0], p[1]]
            };
            [uv[0] * scale, uv[1] * scale]
        })
        .collect()
}

/// Flip triangle winding (mirrored transforms / backface fix).
pub fn flip_winding(mesh: &MeshPlan) -> MeshPlan {
    let mut indices = mesh.indices.clone();
    for tri in indices.chunks_exact_mut(3) {
        tri.swap(1, 2);
    }
    MeshPlan {
        positions: mesh.positions.clone(),
        indices,
        uvs: mesh.uvs.clone(),
    }
}

/// Indexed -> non-indexed expansion (flat shading preparation).
pub fn expand_to_flat(mesh: &MeshPlan) -> MeshPlan {
    let positions = mesh
        .indices
        .iter()
        .map(|i| mesh.positions[*i as usize])
        .collect::<Vec<_>>();
    let uvs = if mesh.uvs.len() == mesh.positions.len() {
        mesh.indices.iter().map(|i| mesh.uvs[*i as usize]).collect()
    } else {
        Vec::new()
    };
    let indices = (0..positions.len() as u32).collect();
    MeshPlan {
        positions,
        indices,
        uvs,
    }
}

/// Primitive generators with correct outward normals implied by
/// winding: unit cube centered at origin, UV sphere, ground plane.
pub fn unit_cube() -> MeshPlan {
    let p = [
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
    ];
    let indices = vec![
        0, 2, 1, 0, 3, 2, // back
        4, 5, 6, 4, 6, 7, // front
        0, 1, 5, 0, 5, 4, // bottom
        3, 7, 6, 3, 6, 2, // top
        0, 4, 7, 0, 7, 3, // left
        1, 2, 6, 1, 6, 5, // right
    ];
    MeshPlan {
        positions: p.to_vec(),
        indices,
        uvs: vec![[0.0, 0.0]; 8],
    }
}

pub fn uv_sphere(radius: f32, segments: u32, rings: u32) -> MeshPlan {
    let segments = segments.clamp(3, 256);
    let rings = rings.clamp(2, 256);
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for ring in 0..=rings {
        let v = ring as f32 / rings as f32;
        let phi = v * std::f32::consts::PI;
        for seg in 0..=segments {
            let u = seg as f32 / segments as f32;
            let theta = u * std::f32::consts::TAU;
            positions.push([
                radius * phi.sin() * theta.cos(),
                radius * phi.cos(),
                radius * phi.sin() * theta.sin(),
            ]);
            uvs.push([u, v]);
        }
    }
    let mut indices = Vec::new();
    let stride = segments + 1;
    for ring in 0..rings {
        for seg in 0..segments {
            let a = ring * stride + seg;
            let b = a + stride;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    MeshPlan {
        positions,
        indices,
        uvs,
    }
}

pub fn ground_plane(size: f32, subdivisions: u32) -> MeshPlan {
    let subdivisions = subdivisions.clamp(1, 512);
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    for z in 0..=subdivisions {
        for x in 0..=subdivisions {
            let u = x as f32 / subdivisions as f32;
            let v = z as f32 / subdivisions as f32;
            positions.push([(u - 0.5) * size, 0.0, (v - 0.5) * size]);
            uvs.push([u, v]);
        }
    }
    let mut indices = Vec::new();
    let stride = subdivisions + 1;
    for z in 0..subdivisions {
        for x in 0..subdivisions {
            let a = z * stride + x;
            let b = a + stride;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    MeshPlan {
        positions,
        indices,
        uvs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_bounds_area_and_validation() {
        let cube = unit_cube();
        assert_eq!(cube.triangle_count(), 12);
        assert!(cube.validate().is_empty());
        let (min, max) = cube.bounds().unwrap();
        assert_eq!(min, [-0.5; 3]);
        assert_eq!(max, [0.5; 3]);
        assert!((cube.surface_area() - 6.0).abs() < 1e-5);
        let (_, radius) = cube.bounding_sphere().unwrap();
        assert!((radius - 0.866).abs() < 0.001);
    }

    #[test]
    fn plane_normals_point_up() {
        let plane = ground_plane(2.0, 1);
        for normal in compute_normals(&plane) {
            assert!(normal[1] > 0.99, "{normal:?}");
        }
    }

    #[test]
    fn tangents_orthogonal_to_normals() {
        let sphere = uv_sphere(1.0, 16, 8);
        let normals = compute_normals(&sphere);
        let tangents = compute_tangents(&sphere, &normals);
        for (n, t) in normals.iter().zip(tangents.iter()) {
            let d = n[0] * t[0] + n[1] * t[1] + n[2] * t[2];
            assert!(d.abs() < 1e-4);
            assert!(t[3] == 1.0 || t[3] == -1.0);
        }
    }

    #[test]
    fn weld_merges_duplicates() {
        let mut mesh = unit_cube();
        mesh.positions.push(mesh.positions[0]);
        mesh.uvs.push([0.0, 0.0]);
        let (welded, removed) = weld_vertices(&mesh, 0.001);
        assert_eq!(removed, 1);
        assert_eq!(welded.positions.len(), 8);
    }

    #[test]
    fn decimation_reduces_sphere() {
        let sphere = uv_sphere(1.0, 32, 16);
        let coarse = decimate_cluster(&sphere, 0.5);
        assert!(coarse.triangle_count() < sphere.triangle_count());
        assert!(coarse.validate().iter().all(|p| !p.contains("missing")));
    }

    #[test]
    fn box_uv_picks_dominant_axis() {
        let uvs = box_uvs(&[[1.0, 2.0, 3.0]], &[[0.0, 1.0, 0.0]], 0.5);
        assert_eq!(uvs[0], [0.5, 1.5]);
    }

    #[test]
    fn flip_winding_reverses_normal() {
        let plane = ground_plane(2.0, 1);
        let flipped = flip_winding(&plane);
        assert!(compute_normals(&flipped)[0][1] < -0.99);
    }

    #[test]
    fn flat_expansion_and_bad_mesh_validation() {
        let cube = unit_cube();
        let flat = expand_to_flat(&cube);
        assert_eq!(flat.positions.len(), 36);
        let bad = MeshPlan {
            positions: vec![[0.0; 3]],
            indices: vec![0, 1, 2],
            uvs: vec![],
        };
        assert!(!bad.validate().is_empty());
    }
}
