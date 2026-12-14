//! CPU reference renderer + CPU-vs-GPU comparison (RM-0789).
//!
//! A small software rasterizer implementing the legacy
//! shader's exact shading model (directional + ambient,
//! base color x vertex color, alpha-mask discard, sRGB
//! encode on store) over primitive scene objects. It exists
//! so the GPU path can be checked against an independent
//! implementation of the same math, and so the documented
//! differences (docs/RENDERER_PARITY.md) are measured, not
//! asserted.
//!
//! Supported subset, stated plainly: visible primitive
//! `SceneObject`s with static transforms, opaque/mask/blend
//! materials without textures. Nodes, characters, instances,
//! animation, shadows, PBR/post (the advanced path) are out
//! of scope and reported in `CpuRenderReport::notes` when
//! present instead of being silently approximated. Triangles
//! crossing the near plane are rejected whole (no clipping);
//! interpolation is screen-space linear (exact for the flat
//! normals of cube/plane, approximate on spheres).

use rm_core::{MaterialAlphaMode, Project, Vec3};
use serde::Serialize;

use crate::geometry::primitive;
use crate::math::{normalize, Mat4};
use crate::{camera_projection, RenderedFrame};

/// CPU render plus honesty notes about unsupported scene
/// content that was skipped.
#[derive(Debug, Clone)]
pub struct CpuRenderReport {
    pub frame: RenderedFrame,
    pub objects_drawn: usize,
    pub triangles_drawn: usize,
    pub notes: Vec<String>,
}

/// Frame-difference statistics between two same-sized RGBA8
/// frames (channel differences in LSB units, alpha included).
#[derive(Debug, Clone, Serialize)]
pub struct FrameDifference {
    pub mean_abs_diff: f64,
    pub max_abs_diff: u32,
    /// Fraction of pixels whose every channel is within
    /// `tolerance_lsb`.
    pub within_tolerance_fraction: f64,
    pub tolerance_lsb: u32,
    pub differing_pixels: usize,
    pub total_pixels: usize,
}

/// Compare two frames channel-wise. `None` on size mismatch.
pub fn frame_difference(
    a: &RenderedFrame,
    b: &RenderedFrame,
    tolerance_lsb: u32,
) -> Option<FrameDifference> {
    if a.width != b.width || a.height != b.height || a.rgba.len() != b.rgba.len() {
        return None;
    }
    let total_pixels = (a.width as usize * a.height as usize).max(1);
    let mut sum = 0f64;
    let mut max_diff = 0u32;
    let mut within = 0usize;
    let mut differing = 0usize;
    for (pa, pb) in a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)) {
        let mut pixel_max = 0u32;
        for channel in 0..4 {
            let diff = (pa[channel] as i32 - pb[channel] as i32).unsigned_abs();
            sum += diff as f64;
            pixel_max = pixel_max.max(diff);
        }
        max_diff = max_diff.max(pixel_max);
        if pixel_max <= tolerance_lsb {
            within += 1;
        }
        if pixel_max > 0 {
            differing += 1;
        }
    }
    Some(FrameDifference {
        mean_abs_diff: sum / (total_pixels * 4) as f64,
        max_abs_diff: max_diff,
        within_tolerance_fraction: within as f64 / total_pixels as f64,
        tolerance_lsb,
        differing_pixels: differing,
        total_pixels,
    })
}

fn mul_vec4(m: &Mat4, v: [f32; 4]) -> [f32; 4] {
    let a = &m.0;
    [
        a[0] * v[0] + a[4] * v[1] + a[8] * v[2] + a[12] * v[3],
        a[1] * v[0] + a[5] * v[1] + a[9] * v[2] + a[13] * v[3],
        a[2] * v[0] + a[6] * v[1] + a[10] * v[2] + a[14] * v[3],
        a[3] * v[0] + a[7] * v[1] + a[11] * v[2] + a[15] * v[3],
    ]
}

fn srgb_encode(linear: f32) -> u8 {
    let c = linear.clamp(0.0, 1.0);
    let encoded = if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

struct CpuVertex {
    screen: [f32; 2],
    ndc_z: f32,
    world_normal: Vec3,
    color: [f32; 4],
}

/// Render the supported subset of `project` on the CPU with
/// legacy shading. See module docs for the subset and the
/// documented differences from the GPU path.
pub fn render_cpu_reference(
    project: &Project,
    frame: u64,
    width: u32,
    height: u32,
) -> CpuRenderReport {
    let mut notes = Vec::new();
    if !project.nodes.is_empty() {
        notes.push(format!(
            "{} scene node(s) skipped: CPU reference covers primitive objects only",
            project.nodes.len()
        ));
    }
    if !project.characters.is_empty() {
        notes.push(format!(
            "{} character(s) skipped: CPU reference has no skinning",
            project.characters.len()
        ));
    }
    if !project.animation.is_empty() {
        notes.push(
            "animation present: CPU reference uses static object transforms and the evaluated camera only"
                .into(),
        );
    }
    if project.look.advanced(&project.effective_lights(frame)) {
        notes.push(
            "advanced look (PBR/post) active: CPU reference implements legacy shading only, GPU comparison is not meaningful for this project"
                .into(),
        );
    }

    let bg = project.background;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..width * height {
        rgba.extend_from_slice(&[
            srgb_encode(bg.r),
            srgb_encode(bg.g),
            srgb_encode(bg.b),
            (bg.a.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]);
    }
    let mut depth = vec![1.0f32; (width * height) as usize];

    let camera = project.evaluated_camera(frame);
    let aspect = width as f32 / height.max(1) as f32;
    let view = Mat4::look_at(camera.position, camera.look_at, Vec3::new(0.0, 1.0, 0.0));
    let view_projection = camera_projection(&camera, aspect) * view;
    let lights = project.effective_lights(frame);
    let (light_dir, light_color, light_intensity) = match &lights.directional {
        Some(light) => (normalize(light.direction), light.color, light.intensity),
        None => (Vec3::new(0.0, 1.0, 0.0), rm_core::Color::default(), 0.0),
    };
    let ambient = &lights.ambient;

    // Opaque/mask first, then blend back-to-front (legacy
    // ordering), so transparency composites the same way.
    let mut objects: Vec<&rm_core::SceneObject> =
        project.objects.iter().filter(|o| o.visible).collect();
    objects.sort_by(|a, b| {
        let a_blend = a.material.alpha_mode == MaterialAlphaMode::Blend;
        let b_blend = b.material.alpha_mode == MaterialAlphaMode::Blend;
        let da = crate::dist2(a.transform.position, camera.position);
        let db = crate::dist2(b.transform.position, camera.position);
        a_blend
            .cmp(&b_blend)
            .then_with(|| db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut objects_drawn = 0usize;
    let mut triangles_drawn = 0usize;
    for object in objects {
        let material = &object.material;
        if material.advanced_features() || object.material_instance.is_some() {
            notes.push(format!(
                "object '{}' skipped: advanced material features are outside the CPU reference subset",
                object.id
            ));
            continue;
        }
        objects_drawn += 1;
        let mesh = primitive(object.kind);
        let model = Mat4::from_transform(
            object.transform.position,
            object.transform.rotation_euler_deg,
            object.transform.scale,
        );
        let mvp = view_projection * model;
        let transparent = material.alpha_mode == MaterialAlphaMode::Blend;
        let alpha_cutoff = match material.alpha_mode {
            MaterialAlphaMode::Mask => material.alpha_cutoff,
            _ => -1.0,
        };
        let vertices: Vec<Option<CpuVertex>> = mesh
            .vertices
            .iter()
            .map(|vertex| {
                let clip = mul_vec4(
                    &mvp,
                    [
                        vertex.position[0],
                        vertex.position[1],
                        vertex.position[2],
                        1.0,
                    ],
                );
                if clip[3] <= 1e-6 {
                    return None;
                }
                let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
                let world_normal4 = mul_vec4(
                    &model,
                    [vertex.normal[0], vertex.normal[1], vertex.normal[2], 0.0],
                );
                Some(CpuVertex {
                    screen: [
                        (ndc[0] * 0.5 + 0.5) * width as f32,
                        (0.5 - ndc[1] * 0.5) * height as f32,
                    ],
                    ndc_z: ndc[2],
                    world_normal: Vec3::new(world_normal4[0], world_normal4[1], world_normal4[2]),
                    color: vertex.color,
                })
            })
            .collect();

        for triangle in mesh.indices.chunks_exact(3) {
            let (Some(a), Some(b), Some(c)) = (
                &vertices[triangle[0] as usize],
                &vertices[triangle[1] as usize],
                &vertices[triangle[2] as usize],
            ) else {
                continue;
            };
            // Signed area with this module's edge convention:
            // GPU front faces (CCW in NDC, y up) have positive
            // area in screen space (y down). Cull back faces
            // unless double-sided.
            let area = edge(a.screen, b.screen, c.screen);
            if area == 0.0 || (area < 0.0 && !material.double_sided) {
                continue;
            }
            triangles_drawn += 1;
            let min_x = a.screen[0]
                .min(b.screen[0])
                .min(c.screen[0])
                .floor()
                .max(0.0) as i32;
            let max_x = a.screen[0]
                .max(b.screen[0])
                .max(c.screen[0])
                .ceil()
                .min(width as f32) as i32;
            let min_y = a.screen[1]
                .min(b.screen[1])
                .min(c.screen[1])
                .floor()
                .max(0.0) as i32;
            let max_y = a.screen[1]
                .max(b.screen[1])
                .max(c.screen[1])
                .ceil()
                .min(height as f32) as i32;
            for py in min_y..max_y {
                for px in min_x..max_x {
                    let point = [px as f32 + 0.5, py as f32 + 0.5];
                    let w0 = edge(b.screen, c.screen, point) / area;
                    let w1 = edge(c.screen, a.screen, point) / area;
                    let w2 = edge(a.screen, b.screen, point) / area;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * a.ndc_z + w1 * b.ndc_z + w2 * c.ndc_z;
                    if !(0.0..=1.0).contains(&z) {
                        continue;
                    }
                    let index = (py as u32 * width + px as u32) as usize;
                    if z >= depth[index] {
                        continue;
                    }
                    let normal = normalize(Vec3::new(
                        w0 * a.world_normal.x + w1 * b.world_normal.x + w2 * c.world_normal.x,
                        w0 * a.world_normal.y + w1 * b.world_normal.y + w2 * c.world_normal.y,
                        w0 * a.world_normal.z + w1 * b.world_normal.z + w2 * c.world_normal.z,
                    ));
                    let vertex_color = [
                        w0 * a.color[0] + w1 * b.color[0] + w2 * c.color[0],
                        w0 * a.color[1] + w1 * b.color[1] + w2 * c.color[1],
                        w0 * a.color[2] + w1 * b.color[2] + w2 * c.color[2],
                        w0 * a.color[3] + w1 * b.color[3] + w2 * c.color[3],
                    ];
                    let base = material.base_color;
                    let albedo = [
                        base.r * vertex_color[0],
                        base.g * vertex_color[1],
                        base.b * vertex_color[2],
                        base.a * vertex_color[3],
                    ];
                    if alpha_cutoff >= 0.0 && albedo[3] < alpha_cutoff {
                        continue;
                    }
                    let diffuse =
                        (normal.x * light_dir.x + normal.y * light_dir.y + normal.z * light_dir.z)
                            .max(0.0)
                            * light_intensity;
                    let lighting = [
                        ambient.color.r * ambient.intensity + light_color.r * diffuse,
                        ambient.color.g * ambient.intensity + light_color.g * diffuse,
                        ambient.color.b * ambient.intensity + light_color.b * diffuse,
                    ];
                    let shaded = [
                        srgb_encode(albedo[0] * lighting[0]),
                        srgb_encode(albedo[1] * lighting[1]),
                        srgb_encode(albedo[2] * lighting[2]),
                        (albedo[3].clamp(0.0, 1.0) * 255.0).round() as u8,
                    ];
                    let dst = index * 4;
                    if transparent {
                        // Legacy alpha blending in sRGB byte
                        // space (hardware blends the encoded
                        // values for Rgba8UnormSrgb targets in
                        // the legacy pipeline configuration).
                        let alpha = albedo[3].clamp(0.0, 1.0);
                        for channel in 0..3 {
                            rgba[dst + channel] = (shaded[channel] as f32 * alpha
                                + rgba[dst + channel] as f32 * (1.0 - alpha))
                                .round() as u8;
                        }
                        rgba[dst + 3] = (shaded[3] as f32 * alpha
                            + rgba[dst + 3] as f32 * (1.0 - alpha))
                            .round() as u8;
                    } else {
                        rgba[dst..dst + 4].copy_from_slice(&shaded);
                        depth[index] = z;
                    }
                }
            }
        }
    }

    CpuRenderReport {
        frame: RenderedFrame {
            width,
            height,
            rgba,
        },
        objects_drawn,
        triangles_drawn,
        notes,
    }
}

fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shot_compare::tests::simple_scene;
    use crate::Renderer;

    #[test]
    fn cpu_reference_draws_scene_without_gpu() {
        let project = simple_scene();
        let report = render_cpu_reference(&project, 0, 96, 96);
        assert_eq!(report.objects_drawn, 2);
        assert!(report.triangles_drawn > 0);
        assert!(report.notes.is_empty(), "{:?}", report.notes);
        let non_black = report
            .frame
            .rgba
            .chunks_exact(4)
            .filter(|px| px[..3] != [0, 0, 0])
            .count();
        assert!(non_black > 500, "cube+ground coverage {non_black}");
    }

    /// RM-0789: same simple scene through GPU legacy path and
    /// CPU reference; documented tolerance (see
    /// docs/RENDERER_PARITY.md): interiors match within a few
    /// LSB, edge pixels may differ by rasterization rules.
    #[test]
    fn cpu_vs_gpu_renderer_comparison_within_documented_tolerance() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping CPU/GPU comparison test: {error}");
                return;
            }
        };
        let project = simple_scene();
        let gpu = renderer
            .render_frame(&project, 0, 128, 128)
            .expect("gpu frame");
        let cpu = render_cpu_reference(&project, 0, 128, 128);
        assert!(cpu.notes.is_empty(), "{:?}", cpu.notes);
        let diff = frame_difference(&gpu, &cpu.frame, 4).expect("same size");
        assert!(
            diff.mean_abs_diff <= 2.0,
            "mean abs diff {} LSB exceeds documented tolerance: {diff:?}",
            diff.mean_abs_diff
        );
        assert!(
            diff.within_tolerance_fraction >= 0.97,
            "only {:.3} of pixels within 4 LSB: {diff:?}",
            diff.within_tolerance_fraction
        );
    }
}
