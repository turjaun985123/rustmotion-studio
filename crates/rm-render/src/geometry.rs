//! Primitive geometry: unit cube, XZ plane, and UV sphere, each
//! centered at the origin and scaled by the object transform.

use rm_core::PrimitiveKind;

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Linear-space vertex color.
    pub color: [f32; 4],
}

impl Vertex {
    pub fn with_uv(position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> Vertex {
        Vertex {
            position,
            normal,
            uv,
            color: [1.0, 1.0, 1.0, 1.0],
        }
    }

    /// Interleaved little-endian bytes:
    /// position xyz, normal xyz, uv, color rgba (48 bytes).
    pub fn write_bytes(&self, out: &mut Vec<u8>) {
        for v in self
            .position
            .iter()
            .chain(self.normal.iter())
            .chain(self.uv.iter())
            .chain(self.color.iter())
        {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

pub fn primitive(kind: PrimitiveKind) -> Mesh {
    match kind {
        PrimitiveKind::Cube => cube(),
        PrimitiveKind::Plane => plane(),
        PrimitiveKind::Sphere => sphere(24, 16),
        // Converter-era primitives tessellate in rm-core so the
        // native renderer, web draw list, and interchange
        // export share identical triangles.
        other => {
            let data = rm_core::geometry::primitive_mesh_data(other)
                .expect("non-legacy primitive tessellation");
            Mesh {
                vertices: data
                    .positions
                    .iter()
                    .zip(&data.normals)
                    .zip(&data.uvs)
                    .map(|((position, normal), uv)| {
                        Vertex::with_uv(position.to_array(), normal.to_array(), *uv)
                    })
                    .collect(),
                indices: data.indices,
            }
        }
    }
}

/// Build a render mesh from inline custom-mesh attributes.
/// Missing normals are computed flat per face (vertices are
/// duplicated); missing uvs/colors default to (0,0)/white.
pub fn custom_mesh(
    positions: &[rm_core::Vec3],
    normals: &[rm_core::Vec3],
    uvs: &[[f32; 2]],
    colors: &[rm_core::Color],
    indices: &[u32],
) -> Mesh {
    let color_of = |i: usize| -> [f32; 4] {
        colors
            .get(i)
            .map(|c| [c.r, c.g, c.b, c.a])
            .unwrap_or([1.0, 1.0, 1.0, 1.0])
    };
    if normals.len() == positions.len() {
        return Mesh {
            vertices: positions
                .iter()
                .enumerate()
                .map(|(i, position)| Vertex {
                    position: position.to_array(),
                    normal: normals[i].to_array(),
                    uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                    color: color_of(i),
                })
                .collect(),
            indices: indices.to_vec(),
        };
    }
    let mut vertices = Vec::with_capacity(indices.len());
    let mut out_indices = Vec::with_capacity(indices.len());
    for tri in indices.chunks_exact(3) {
        let (a, b, c) = (
            positions[tri[0] as usize],
            positions[tri[1] as usize],
            positions[tri[2] as usize],
        );
        let u = b - a;
        let v = c - a;
        let normal = rm_core::Vec3::new(
            u.y * v.z - u.z * v.y,
            u.z * v.x - u.x * v.z,
            u.x * v.y - u.y * v.x,
        );
        let len = normal.length();
        let normal = if len > 0.0 {
            normal.scale(1.0 / len)
        } else {
            rm_core::Vec3::new(0.0, 1.0, 0.0)
        };
        for &index in tri {
            let i = index as usize;
            out_indices.push(vertices.len() as u32);
            vertices.push(Vertex {
                position: positions[i].to_array(),
                normal: normal.to_array(),
                uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                color: color_of(i),
            });
        }
    }
    Mesh {
        vertices,
        indices: out_indices,
    }
}

/// Unit cube (side 1), 24 vertices so each face has a flat normal.
fn cube() -> Mesh {
    // (normal, four corners counter-clockwise seen from outside)
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        // +X
        (
            [1.0, 0.0, 0.0],
            [
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
            ],
        ),
        // -X
        (
            [-1.0, 0.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        // +Y
        (
            [0.0, 1.0, 0.0],
            [
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        // -Y
        (
            [0.0, -1.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
            ],
        ),
        // +Z
        (
            [0.0, 0.0, 1.0],
            [
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
        ),
        // -Z
        (
            [0.0, 0.0, -1.0],
            [
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
    ];
    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    // Wave 11: real per-face UVs (RM-1254) so texture slots
    // map 0..1 on every face; legacy white texture unaffected.
    let face_uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for (normal, corners) in faces {
        let base = vertices.len() as u32;
        for (position, uv) in corners.into_iter().zip(face_uvs) {
            vertices.push(Vertex::with_uv(position, normal, uv));
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Mesh { vertices, indices }
}

/// Unit plane in the XZ plane facing +Y (a ground plane when scaled).
fn plane() -> Mesh {
    let normal = [0.0, 1.0, 0.0];
    let vertices = vec![
        Vertex::with_uv([-0.5, 0.0, 0.5], normal, [0.0, 1.0]),
        Vertex::with_uv([0.5, 0.0, 0.5], normal, [1.0, 1.0]),
        Vertex::with_uv([0.5, 0.0, -0.5], normal, [1.0, 0.0]),
        Vertex::with_uv([-0.5, 0.0, -0.5], normal, [0.0, 0.0]),
    ];
    Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
    }
}

/// UV sphere of radius 0.5 with smooth normals.
fn sphere(longitude_segments: u32, latitude_segments: u32) -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for lat in 0..=latitude_segments {
        let theta = std::f32::consts::PI * lat as f32 / latitude_segments as f32;
        let (sin_theta, cos_theta) = theta.sin_cos();
        for lon in 0..=longitude_segments {
            let phi = 2.0 * std::f32::consts::TAU * lon as f32 / longitude_segments as f32;
            let (sin_phi, cos_phi) = phi.sin_cos();
            let normal = [sin_theta * cos_phi, cos_theta, sin_theta * sin_phi];
            vertices.push(Vertex::with_uv(
                [normal[0] * 0.5, normal[1] * 0.5, normal[2] * 0.5],
                normal,
                [
                    lon as f32 / longitude_segments as f32,
                    lat as f32 / latitude_segments as f32,
                ],
            ));
        }
    }
    let row = longitude_segments + 1;
    for lat in 0..latitude_segments {
        for lon in 0..longitude_segments {
            let a = lat * row + lon;
            let b = a + row;
            indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
        }
    }
    Mesh { vertices, indices }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_has_24_vertices_36_indices() {
        let mesh = primitive(PrimitiveKind::Cube);
        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < 24));
        let mut bytes = Vec::new();
        for vertex in &mesh.vertices {
            vertex.write_bytes(&mut bytes);
        }
        assert_eq!(bytes.len(), 24 * 48);
    }

    #[test]
    fn plane_faces_up() {
        let mesh = primitive(PrimitiveKind::Plane);
        assert!(mesh.vertices.iter().all(|v| v.normal == [0.0, 1.0, 0.0]));
    }

    #[test]
    fn sphere_normals_are_unit_length() {
        let mesh = primitive(PrimitiveKind::Sphere);
        for v in &mesh.vertices {
            let len = (v.normal[0].powi(2) + v.normal[1].powi(2) + v.normal[2].powi(2)).sqrt();
            assert!((len - 1.0).abs() < 1e-5, "normal length {len}");
        }
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
    }
}
