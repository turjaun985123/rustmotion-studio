//! Unit primitive tessellation shared by the native renderer,
//! the web draw list, interchange export, and the Three.js
//! migration bridge. Cube/Plane/Sphere keep their legacy
//! tessellation in the renderer (golden stability); the kinds
//! added for the Three.js converter (Cylinder, Cone, Torus,
//! Capsule, Circle, Ring) tessellate here so every surface
//! draws the same triangles.
//!
//! Unit conventions (node scale carries real dimensions):
//! - Cylinder/Cone: radius 0.5, height 1, axis +Y, capped.
//! - Capsule: radius 0.5, total height 1.5 (0.5 cylinder +
//!   two hemispheres), axis +Y.
//! - Torus: ring in the XY plane (axis +Z, like Three.js),
//!   ring radius 0.35, tube radius 0.15, outer radius 0.5.
//! - Circle/Ring: in the XY plane facing +Z (like Three.js),
//!   outer radius 0.5; Ring inner radius 0.25.

use crate::{PrimitiveKind, Vec3};

/// Indexed triangle mesh data (positions/normals/uvs/indices).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshData {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    fn push(&mut self, position: Vec3, normal: Vec3, uv: [f32; 2]) -> u32 {
        self.positions.push(position);
        self.normals.push(normal);
        self.uvs.push(uv);
        (self.positions.len() - 1) as u32
    }
}

pub const RADIAL_SEGMENTS: u32 = 32;
pub const TORUS_TUBE_SEGMENTS: u32 = 16;
pub const CAPSULE_CAP_SEGMENTS: u32 = 8;

/// Triangle count of the shared tessellation for `kind`
/// (Cube/Plane/Sphere counts match the legacy renderer).
pub fn primitive_triangle_count(kind: PrimitiveKind) -> usize {
    match kind {
        PrimitiveKind::Cube => 12,
        PrimitiveKind::Plane => 2,
        PrimitiveKind::Sphere => 24 * 16 * 2,
        PrimitiveKind::Cylinder => (RADIAL_SEGMENTS * 4) as usize,
        PrimitiveKind::Cone => (RADIAL_SEGMENTS * 2) as usize,
        PrimitiveKind::Torus => (RADIAL_SEGMENTS * TORUS_TUBE_SEGMENTS * 2) as usize,
        PrimitiveKind::Capsule => (RADIAL_SEGMENTS * (CAPSULE_CAP_SEGMENTS * 2 + 1) * 2) as usize,
        PrimitiveKind::Circle => RADIAL_SEGMENTS as usize,
        PrimitiveKind::Ring => (RADIAL_SEGMENTS * 2) as usize,
    }
}

/// Tessellate a converter-era primitive. Returns `None` for
/// Cube/Plane/Sphere, whose legacy tessellation lives in the
/// renderer/web surfaces and must not change (golden images).
pub fn primitive_mesh_data(kind: PrimitiveKind) -> Option<MeshData> {
    match kind {
        PrimitiveKind::Cylinder => Some(cylinder()),
        PrimitiveKind::Cone => Some(cone()),
        PrimitiveKind::Torus => Some(torus()),
        PrimitiveKind::Capsule => Some(capsule()),
        PrimitiveKind::Circle => Some(circle()),
        PrimitiveKind::Ring => Some(ring()),
        PrimitiveKind::Cube | PrimitiveKind::Plane | PrimitiveKind::Sphere => None,
    }
}

fn ring_point(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(radius * angle.cos(), y, radius * angle.sin())
}

fn cylinder() -> MeshData {
    let mut mesh = MeshData::default();
    let n = RADIAL_SEGMENTS;
    // Side: smooth normals.
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let angle = t * std::f32::consts::TAU;
        let normal = Vec3::new(angle.cos(), 0.0, angle.sin());
        mesh.push(ring_point(angle, 0.5, -0.5), normal, [t, 0.0]);
        mesh.push(ring_point(angle, 0.5, 0.5), normal, [t, 1.0]);
    }
    for i in 0..n {
        let a = i * 2;
        mesh.indices
            .extend_from_slice(&[a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
    // Caps: triangle fans with flat normals.
    for (y, normal) in [
        (0.5f32, Vec3::new(0.0, 1.0, 0.0)),
        (-0.5, Vec3::new(0.0, -1.0, 0.0)),
    ] {
        let center = mesh.push(Vec3::new(0.0, y, 0.0), normal, [0.5, 0.5]);
        let start = mesh.positions.len() as u32;
        for i in 0..=n {
            let angle = i as f32 / n as f32 * std::f32::consts::TAU;
            let p = ring_point(angle, 0.5, y);
            mesh.push(p, normal, [p.x + 0.5, p.z + 0.5]);
        }
        for i in 0..n {
            if y > 0.0 {
                mesh.indices
                    .extend_from_slice(&[center, start + i + 1, start + i]);
            } else {
                mesh.indices
                    .extend_from_slice(&[center, start + i, start + i + 1]);
            }
        }
    }
    mesh
}

fn cone() -> MeshData {
    let mut mesh = MeshData::default();
    let n = RADIAL_SEGMENTS;
    // Side: apex + base ring, normals tilted by the slope
    // (radius 0.5 over height 1 -> slope factor 0.5).
    let slope = 0.5f32;
    let inv = 1.0 / (1.0 + slope * slope).sqrt();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let angle = t * std::f32::consts::TAU;
        let normal = Vec3::new(angle.cos() * inv, slope * inv, angle.sin() * inv);
        mesh.push(ring_point(angle, 0.5, -0.5), normal, [t, 0.0]);
        mesh.push(Vec3::new(0.0, 0.5, 0.0), normal, [t, 1.0]);
    }
    for i in 0..n {
        let a = i * 2;
        mesh.indices.extend_from_slice(&[a, a + 2, a + 1]);
    }
    // Base cap facing -Y.
    let normal = Vec3::new(0.0, -1.0, 0.0);
    let center = mesh.push(Vec3::new(0.0, -0.5, 0.0), normal, [0.5, 0.5]);
    let start = mesh.positions.len() as u32;
    for i in 0..=n {
        let angle = i as f32 / n as f32 * std::f32::consts::TAU;
        let p = ring_point(angle, 0.5, -0.5);
        mesh.push(p, normal, [p.x + 0.5, p.z + 0.5]);
    }
    for i in 0..n {
        mesh.indices
            .extend_from_slice(&[center, start + i, start + i + 1]);
    }
    mesh
}

fn torus() -> MeshData {
    let mut mesh = MeshData::default();
    let (ring_r, tube_r) = (0.35f32, 0.15f32);
    let (n, m) = (RADIAL_SEGMENTS, TORUS_TUBE_SEGMENTS);
    for i in 0..=n {
        let u = i as f32 / n as f32 * std::f32::consts::TAU;
        for j in 0..=m {
            let v = j as f32 / m as f32 * std::f32::consts::TAU;
            let center = Vec3::new(ring_r * u.cos(), ring_r * u.sin(), 0.0);
            let normal = Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
            mesh.push(
                center + normal.scale(tube_r),
                normal,
                [i as f32 / n as f32, j as f32 / m as f32],
            );
        }
    }
    let row = m + 1;
    for i in 0..n {
        for j in 0..m {
            let a = i * row + j;
            mesh.indices
                .extend_from_slice(&[a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    mesh
}

fn capsule() -> MeshData {
    // Lathe profile: bottom hemisphere (center y=-0.25),
    // cylinder section, top hemisphere (center y=+0.25),
    // radius 0.5. Total height 1.5.
    let mut mesh = MeshData::default();
    let n = RADIAL_SEGMENTS;
    let cap = CAPSULE_CAP_SEGMENTS;
    let mut profile: Vec<(f32, f32, f32)> = Vec::new(); // (radius, y, normal_y)
    for i in 0..=cap {
        // phi from -90deg (bottom pole) to 0 (equator).
        let phi =
            -std::f32::consts::FRAC_PI_2 + (i as f32 / cap as f32) * std::f32::consts::FRAC_PI_2;
        profile.push((0.5 * phi.cos(), -0.25 + 0.5 * phi.sin(), phi.sin()));
    }
    profile.push((0.5, 0.25, 0.0));
    for i in 1..=cap {
        let phi = (i as f32 / cap as f32) * std::f32::consts::FRAC_PI_2;
        profile.push((0.5 * phi.cos(), 0.25 + 0.5 * phi.sin(), phi.sin()));
    }
    let rows = profile.len() as u32;
    for (row, (radius, y, normal_y)) in profile.iter().enumerate() {
        let radial = (1.0 - normal_y * normal_y).max(0.0).sqrt();
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let angle = t * std::f32::consts::TAU;
            let normal = Vec3::new(angle.cos() * radial, *normal_y, angle.sin() * radial);
            mesh.push(
                ring_point(angle, *radius, *y),
                normal,
                [t, row as f32 / (rows - 1) as f32],
            );
        }
    }
    let stride = n + 1;
    for row in 0..rows - 1 {
        for i in 0..n {
            let a = row * stride + i;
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

fn circle() -> MeshData {
    let mut mesh = MeshData::default();
    let n = RADIAL_SEGMENTS;
    let normal = Vec3::new(0.0, 0.0, 1.0);
    let center = mesh.push(Vec3::ZERO, normal, [0.5, 0.5]);
    for i in 0..=n {
        let angle = i as f32 / n as f32 * std::f32::consts::TAU;
        let p = Vec3::new(0.5 * angle.cos(), 0.5 * angle.sin(), 0.0);
        mesh.push(p, normal, [p.x + 0.5, p.y + 0.5]);
    }
    for i in 0..n {
        mesh.indices.extend_from_slice(&[center, i + 1, i + 2]);
    }
    mesh
}

fn ring() -> MeshData {
    let mut mesh = MeshData::default();
    let n = RADIAL_SEGMENTS;
    let normal = Vec3::new(0.0, 0.0, 1.0);
    for i in 0..=n {
        let angle = i as f32 / n as f32 * std::f32::consts::TAU;
        let inner = Vec3::new(0.25 * angle.cos(), 0.25 * angle.sin(), 0.0);
        let outer = Vec3::new(0.5 * angle.cos(), 0.5 * angle.sin(), 0.0);
        mesh.push(inner, normal, [inner.x + 0.5, inner.y + 0.5]);
        mesh.push(outer, normal, [outer.x + 0.5, outer.y + 0.5]);
    }
    for i in 0..n {
        let a = i * 2;
        mesh.indices
            .extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_primitives_tessellate_within_unit_bounds() {
        for kind in [
            PrimitiveKind::Cylinder,
            PrimitiveKind::Cone,
            PrimitiveKind::Torus,
            PrimitiveKind::Capsule,
            PrimitiveKind::Circle,
            PrimitiveKind::Ring,
        ] {
            let mesh = primitive_mesh_data(kind).expect("tessellation");
            assert_eq!(
                mesh.triangle_count(),
                primitive_triangle_count(kind),
                "{kind:?} triangle count"
            );
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.uvs.len());
            assert!(mesh
                .indices
                .iter()
                .all(|&i| (i as usize) < mesh.positions.len()));
            for p in &mesh.positions {
                assert!(p.x.abs() <= 0.501 && p.z.abs() <= 0.501, "{kind:?} {p:?}");
                assert!(p.y.abs() <= 0.751, "{kind:?} {p:?}");
            }
            for normal in &mesh.normals {
                assert!((normal.length() - 1.0).abs() < 0.01, "{kind:?} {normal:?}");
            }
        }
        assert!(primitive_mesh_data(PrimitiveKind::Cube).is_none());
    }
}
