//! Shot comparison mode (RM-0375): render the same frame of
//! the same scene through multiple cameras and return the
//! labelled frames, per-shot statistics, and a side-by-side
//! contact sheet.
//!
//! The explicit camera wins over the project's evaluated
//! camera (including camera nodes and camera animation) via
//! `Renderer::camera_override`, so each labelled shot is
//! exactly the framing the caller asked for. Labels are
//! returned as data in sheet order; they are not burned into
//! the pixels (rm-render has no text rasterizer — overlay
//! text belongs to rm-compositor).

use rm_core::{Camera, Project};
use serde::Serialize;

use crate::{frame_hash, LoadedAssets, RenderError, RenderedFrame, Renderer};

/// One labelled camera for a shot comparison.
#[derive(Debug, Clone)]
pub struct ShotCamera {
    pub label: String,
    pub camera: Camera,
}

impl ShotCamera {
    pub fn new(label: impl Into<String>, camera: Camera) -> ShotCamera {
        ShotCamera {
            label: label.into(),
            camera,
        }
    }
}

/// Per-shot frame statistics for comparing framings without
/// eyeballing pixels.
#[derive(Debug, Clone, Serialize)]
pub struct ShotStats {
    pub label: String,
    pub frame_hash: String,
    pub mean_rgb: [f64; 3],
    pub mean_luminance: f64,
    /// Fraction of pixels differing from the top-left
    /// (background) pixel — a rough subject-coverage measure.
    pub non_background_fraction: f64,
}

/// One rendered shot: label, frame, statistics.
#[derive(Debug, Clone)]
pub struct ShotFrame {
    pub label: String,
    pub frame: RenderedFrame,
    pub stats: ShotStats,
}

/// Result of a shot comparison: labelled frames in input
/// order plus the contact sheet (grid, row-major in the same
/// order, `columns` per row, dark gutters between cells).
#[derive(Debug, Clone)]
pub struct ShotComparison {
    pub shots: Vec<ShotFrame>,
    pub contact_sheet: RenderedFrame,
    pub columns: u32,
    pub rows: u32,
    pub gutter_px: u32,
}

const GUTTER_PX: u32 = 4;
const GUTTER_RGBA: [u8; 4] = [32, 32, 36, 255];

fn shot_stats(label: &str, frame: &RenderedFrame) -> ShotStats {
    let pixels = (frame.width as usize * frame.height as usize).max(1);
    let mut sum = [0f64; 3];
    let mut luminance = 0f64;
    let background = if frame.rgba.len() >= 4 {
        [frame.rgba[0], frame.rgba[1], frame.rgba[2]]
    } else {
        [0, 0, 0]
    };
    let mut non_background = 0usize;
    for px in frame.rgba.chunks_exact(4) {
        for (channel, value) in px[..3].iter().enumerate() {
            sum[channel] += *value as f64;
        }
        luminance += 0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64;
        if px[..3] != background {
            non_background += 1;
        }
    }
    ShotStats {
        label: label.to_string(),
        frame_hash: frame_hash(frame),
        mean_rgb: [
            sum[0] / pixels as f64,
            sum[1] / pixels as f64,
            sum[2] / pixels as f64,
        ],
        mean_luminance: luminance / pixels as f64,
        non_background_fraction: non_background as f64 / pixels as f64,
    }
}

/// Compose same-sized frames into a contact sheet grid.
/// Pure CPU composition; also useful for caller-rendered
/// frames. Errors on empty input or mismatched sizes.
pub fn contact_sheet(
    frames: &[RenderedFrame],
    columns: u32,
) -> Result<(RenderedFrame, u32, u32), RenderError> {
    if frames.is_empty() {
        return Err(RenderError::Asset(
            "contact sheet needs at least one frame".into(),
        ));
    }
    let (cell_w, cell_h) = (frames[0].width, frames[0].height);
    if frames
        .iter()
        .any(|f| f.width != cell_w || f.height != cell_h)
    {
        return Err(RenderError::Asset(
            "contact sheet frames must all have the same dimensions".into(),
        ));
    }
    let columns = columns.clamp(1, frames.len() as u32);
    let rows = (frames.len() as u32).div_ceil(columns);
    let sheet_w = columns * cell_w + (columns + 1) * GUTTER_PX;
    let sheet_h = rows * cell_h + (rows + 1) * GUTTER_PX;
    let mut rgba = Vec::with_capacity((sheet_w * sheet_h * 4) as usize);
    for _ in 0..sheet_w * sheet_h {
        rgba.extend_from_slice(&GUTTER_RGBA);
    }
    for (index, frame) in frames.iter().enumerate() {
        let col = (index as u32) % columns;
        let row = (index as u32) / columns;
        let origin_x = GUTTER_PX + col * (cell_w + GUTTER_PX);
        let origin_y = GUTTER_PX + row * (cell_h + GUTTER_PX);
        for y in 0..cell_h {
            let src = (y * cell_w * 4) as usize;
            let dst = (((origin_y + y) * sheet_w + origin_x) * 4) as usize;
            rgba[dst..dst + (cell_w * 4) as usize]
                .copy_from_slice(&frame.rgba[src..src + (cell_w * 4) as usize]);
        }
    }
    Ok((
        RenderedFrame {
            width: sheet_w,
            height: sheet_h,
            rgba,
        },
        columns,
        rows,
    ))
}

impl Renderer {
    /// Render `frame` of `project` through each camera in
    /// `cameras` (RM-0375). `columns == 0` means a single
    /// side-by-side row. The renderer's previous camera
    /// override (if any) is restored afterwards, including on
    /// error.
    #[allow(clippy::too_many_arguments)]
    pub fn compare_shots(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
        width: u32,
        height: u32,
        cameras: &[ShotCamera],
        columns: u32,
    ) -> Result<ShotComparison, RenderError> {
        if cameras.is_empty() {
            return Err(RenderError::Asset(
                "shot comparison needs at least one camera".into(),
            ));
        }
        if cameras.iter().any(|shot| shot.label.trim().is_empty()) {
            return Err(RenderError::Asset(
                "every shot camera needs a non-empty label".into(),
            ));
        }
        let previous = self.camera_override.borrow().clone();
        let result = (|| {
            let mut shots = Vec::with_capacity(cameras.len());
            for shot in cameras {
                *self.camera_override.borrow_mut() = Some(shot.camera.clone());
                let rendered =
                    self.render_frame_with_assets(project, assets, frame, width, height)?;
                let stats = shot_stats(&shot.label, &rendered);
                shots.push(ShotFrame {
                    label: shot.label.clone(),
                    frame: rendered,
                    stats,
                });
            }
            let frames: Vec<RenderedFrame> = shots.iter().map(|shot| shot.frame.clone()).collect();
            let columns = if columns == 0 {
                cameras.len() as u32
            } else {
                columns
            };
            let (sheet, columns, rows) = contact_sheet(&frames, columns)?;
            Ok(ShotComparison {
                shots,
                contact_sheet: sheet,
                columns,
                rows,
                gutter_px: GUTTER_PX,
            })
        })();
        *self.camera_override.borrow_mut() = previous;
        result
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rm_core::{Color, DirectionalLight, Material, PrimitiveKind, SceneObject, Transform, Vec3};

    /// Small legacy-path scene shared by the product-wave
    /// GPU tests: one lit cube on a plane, black background.
    pub(crate) fn simple_scene() -> Project {
        let mut project = Project::from_ron(
            "(format_version: 4, name: \"shot-compare\", width: 128, height: 128, fps: 30, duration_frames: 30)",
        )
        .expect("simple scene project");
        project.background = Color::new(0.0, 0.0, 0.0, 1.0);
        project.camera = Camera {
            position: Vec3::new(0.0, 1.2, 5.0),
            look_at: Vec3::new(0.0, 0.0, 0.0),
            ..Camera::default()
        };
        project.lights.directional = Some(DirectionalLight {
            direction: Vec3::new(0.5, 1.0, 0.3),
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            intensity: 2.0,
            ..Default::default()
        });
        project.lights.ambient.intensity = 0.35;
        project.objects.push(SceneObject {
            uid: String::new(),
            id: "cube".into(),
            parent: None,
            visible: true,
            locked: false,
            kind: PrimitiveKind::Cube,
            transform: Transform {
                position: Vec3::new(0.0, 0.0, 0.0),
                rotation_euler_deg: Vec3::new(0.0, 30.0, 0.0),
                scale: Vec3::new(1.6, 1.6, 1.6),
            },
            material: Material {
                base_color: Color::new(0.35, 0.55, 0.85, 1.0),
                ..Material::default()
            },
            material_instance: None,
        });
        project.objects.push(SceneObject {
            uid: String::new(),
            id: "ground".into(),
            parent: None,
            visible: true,
            locked: false,
            kind: PrimitiveKind::Plane,
            transform: Transform {
                position: Vec3::new(0.0, -0.85, 0.0),
                rotation_euler_deg: Vec3::ZERO,
                scale: Vec3::new(10.0, 1.0, 10.0),
            },
            material: Material {
                base_color: Color::new(0.10, 0.12, 0.10, 1.0),
                ..Material::default()
            },
            material_instance: None,
        });
        project
    }

    #[test]
    fn contact_sheet_grid_dimensions() {
        let frame = RenderedFrame {
            width: 10,
            height: 6,
            rgba: vec![255; 10 * 6 * 4],
        };
        let (sheet, columns, rows) =
            contact_sheet(&[frame.clone(), frame.clone(), frame], 2).expect("sheet");
        assert_eq!((columns, rows), (2, 2));
        assert_eq!(sheet.width, 2 * 10 + 3 * GUTTER_PX);
        assert_eq!(sheet.height, 2 * 6 + 3 * GUTTER_PX);
        assert!(contact_sheet(&[], 1).is_err());
    }

    #[test]
    fn compare_shots_renders_distinct_labelled_frames() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping shot comparison GPU test: {error}");
                return;
            }
        };
        let project = simple_scene();
        let cameras = vec![
            ShotCamera::new(
                "front",
                Camera {
                    position: Vec3::new(0.0, 1.2, 5.0),
                    look_at: Vec3::new(0.0, 0.0, 0.0),
                    ..Camera::default()
                },
            ),
            ShotCamera::new(
                "side-close",
                Camera {
                    position: Vec3::new(3.2, 0.6, 1.6),
                    look_at: Vec3::new(0.0, 0.0, 0.0),
                    ..Camera::default()
                },
            ),
            ShotCamera::new(
                "top",
                Camera {
                    position: Vec3::new(0.0, 5.5, 0.8),
                    look_at: Vec3::new(0.0, 0.0, 0.0),
                    ..Camera::default()
                },
            ),
        ];
        let comparison = renderer
            .compare_shots(&project, &LoadedAssets::empty(), 0, 96, 96, &cameras, 0)
            .expect("shot comparison");
        assert_eq!(comparison.shots.len(), 3);
        assert_eq!(comparison.shots[0].label, "front");
        assert_eq!(comparison.shots[1].label, "side-close");
        assert_ne!(
            comparison.shots[0].stats.frame_hash, comparison.shots[1].stats.frame_hash,
            "different cameras must produce different frames"
        );
        assert_ne!(
            comparison.shots[0].stats.frame_hash,
            comparison.shots[2].stats.frame_hash
        );
        for shot in &comparison.shots {
            assert!(
                shot.stats.non_background_fraction > 0.05,
                "{:?}",
                shot.stats
            );
            assert!(shot.stats.mean_luminance > 0.0);
        }
        // Single side-by-side row: 3 cells + 4 gutters.
        assert_eq!((comparison.columns, comparison.rows), (3, 1));
        assert_eq!(
            comparison.contact_sheet.width,
            3 * 96 + 4 * comparison.gutter_px
        );
        assert_eq!(
            comparison.contact_sheet.height,
            96 + 2 * comparison.gutter_px
        );
        // Override restored: a plain render matches "front"
        // (the project camera equals the front shot camera).
        let plain = renderer
            .render_frame(&project, 0, 96, 96)
            .expect("plain render after comparison");
        assert_eq!(frame_hash(&plain), comparison.shots[0].stats.frame_hash);
        assert!(renderer
            .compare_shots(&project, &LoadedAssets::empty(), 0, 32, 32, &[], 0)
            .is_err());
    }
}
