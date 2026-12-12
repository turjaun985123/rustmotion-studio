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
    pub fn new(position: [f32; 3], normal: [f32; 3]) -> Vertex {
        Vertex {
            position,
            normal,
            uv: [0.0, 0.0],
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

impl Mesh {
    pub fn vertex_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.vertices.len() * 48);
        for v in &self.vertices {
            v.write_bytes(&mut out);
        }
        out
    }

    pub fn index_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.indices.len() * 4);
        for i in &self.indices {
            out.extend_from_slice(&i.to_le_bytes());
        }
        out
    }
}

pub fn primitive(kind: PrimitiveKind) -> Mesh {
    match kind {
        PrimitiveKind::Cube => cube(),
        PrimitiveKind::Plane => plane(),
        PrimitiveKind::Sphere => sphere(24, 16),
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
    for (normal, corners) in faces {
        let base = vertices.len() as u32;
        for position in corners {
            vertices.push(Vertex::new(position, normal));
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Mesh { vertices, indices }
}

/// Unit plane in the XZ plane facing +Y (a ground plane when scaled).
fn plane() -> Mesh {
    let normal = [0.0, 1.0, 0.0];
    let vertices = vec![
        Vertex::new([-0.5, 0.0, 0.5], normal),
        Vertex::new([0.5, 0.0, 0.5], normal),
        Vertex::new([0.5, 0.0, -0.5], normal),
        Vertex::new([-0.5, 0.0, -0.5], normal),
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
            vertices.push(Vertex::new(
                [normal[0] * 0.5, normal[1] * 0.5, normal[2] * 0.5],
                normal,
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
        assert_eq!(mesh.vertex_bytes().len(), 24 * 48);
        assert_eq!(mesh.index_bytes().len(), 36 * 4);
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
