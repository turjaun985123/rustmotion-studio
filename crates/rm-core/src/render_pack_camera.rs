//! Camera, lens, and framing planning (Plan 3 C08 RM-4351..4400).
//!
//! Pure math: perspective/orthographic projection (wgpu clip space,
//! z in [0,1]), frustum corners, focal-length/FOV conversion,
//! depth-of-field optics, exposure (EV), and fit-to-bounds framing.
//! Phase A: not wired into `lib.rs`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProjectionPlan {
    Perspective {
        fov_y_deg: f32,
        aspect: f32,
        near: f32,
        far: f32,
    },
    Orthographic {
        half_height: f32,
        aspect: f32,
        near: f32,
        far: f32,
    },
}

impl ProjectionPlan {
    pub fn validate(&self) -> Result<(), String> {
        match *self {
            ProjectionPlan::Perspective {
                fov_y_deg,
                aspect,
                near,
                far,
            } => {
                if !(1.0..179.0).contains(&fov_y_deg) {
                    return Err(format!("fov_y {fov_y_deg} outside (1, 179)"));
                }
                if aspect <= 0.0 || !aspect.is_finite() {
                    return Err("aspect must be positive".into());
                }
                if near <= 0.0 || far <= near {
                    return Err("require 0 < near < far".into());
                }
            }
            ProjectionPlan::Orthographic {
                half_height,
                aspect,
                near,
                far,
            } => {
                if half_height <= 0.0 || aspect <= 0.0 {
                    return Err("half_height and aspect must be positive".into());
                }
                if far <= near {
                    return Err("require near < far".into());
                }
            }
        }
        Ok(())
    }

    /// Column-major projection matrix for wgpu clip space.
    pub fn matrix(&self) -> [f32; 16] {
        let mut m = [0.0f32; 16];
        match *self {
            ProjectionPlan::Perspective {
                fov_y_deg,
                aspect,
                near,
                far,
            } => {
                let f = 1.0 / (fov_y_deg.to_radians() * 0.5).tan();
                m[0] = f / aspect;
                m[5] = f;
                m[10] = far / (near - far);
                m[11] = -1.0;
                m[14] = near * far / (near - far);
            }
            ProjectionPlan::Orthographic {
                half_height,
                aspect,
                near,
                far,
            } => {
                m[0] = 1.0 / (half_height * aspect);
                m[5] = 1.0 / half_height;
                m[10] = 1.0 / (near - far);
                m[14] = near / (near - far);
                m[15] = 1.0;
            }
        }
        m
    }

    pub fn near_far(&self) -> (f32, f32) {
        match *self {
            ProjectionPlan::Perspective { near, far, .. } => (near, far),
            ProjectionPlan::Orthographic { near, far, .. } => (near, far),
        }
    }

    /// Depth precision ratio: far/near drives z-fighting risk.
    pub fn depth_ratio(&self) -> f32 {
        let (near, far) = self.near_far();
        far / near.max(1e-6)
    }
}

/// Apply projection to a view-space point; returns NDC.
pub fn project_point(proj: &[f32; 16], view_point: [f32; 3]) -> Option<[f32; 3]> {
    let clip = [
        proj[0] * view_point[0] + proj[4] * view_point[1] + proj[8] * view_point[2] + proj[12],
        proj[1] * view_point[0] + proj[5] * view_point[1] + proj[9] * view_point[2] + proj[13],
        proj[2] * view_point[0] + proj[6] * view_point[1] + proj[10] * view_point[2] + proj[14],
        proj[3] * view_point[0] + proj[7] * view_point[1] + proj[11] * view_point[2] + proj[15],
    ];
    if clip[3].abs() <= f32::EPSILON {
        return None;
    }
    Some([clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]])
}

pub fn focal_mm_to_fov_y_deg(focal_mm: f32, sensor_height_mm: f32) -> f32 {
    2.0 * (sensor_height_mm / (2.0 * focal_mm.max(0.1)))
        .atan()
        .to_degrees()
}
pub fn fov_y_deg_to_focal_mm(fov_y_deg: f32, sensor_height_mm: f32) -> f32 {
    sensor_height_mm / (2.0 * (fov_y_deg.to_radians() * 0.5).tan())
}

/// Horizontal FOV from vertical FOV and aspect.
pub fn fov_x_deg(fov_y_deg: f32, aspect: f32) -> f32 {
    2.0 * ((fov_y_deg.to_radians() * 0.5).tan() * aspect)
        .atan()
        .to_degrees()
}

/// Frustum corner offsets in view space at a given depth (camera
/// looks down -Z): [bottom-left, bottom-right, top-right, top-left].
pub fn frustum_corners_at(fov_y_deg: f32, aspect: f32, depth: f32) -> [[f32; 3]; 4] {
    let half_h = depth * (fov_y_deg.to_radians() * 0.5).tan();
    let half_w = half_h * aspect;
    [
        [-half_w, -half_h, -depth],
        [half_w, -half_h, -depth],
        [half_w, half_h, -depth],
        [-half_w, half_h, -depth],
    ]
}

// ---- Lens / DOF ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LensPlan {
    pub focal_mm: f32,
    pub aperture_fstop: f32,
    pub focus_distance_m: f32,
    pub sensor_height_mm: f32,
}

impl LensPlan {
    pub fn hyperfocal_m(&self) -> f32 {
        // Circle of confusion ~ sensor diagonal / 1500; use height/1000.
        let coc_mm = self.sensor_height_mm / 1000.0;
        let f = self.focal_mm;
        (f * f / (self.aperture_fstop.max(0.1) * coc_mm) + f) / 1000.0
    }
    /// (near, far) depth-of-field limits in metres; far may be inf.
    pub fn dof_limits_m(&self) -> (f32, f32) {
        let h = self.hyperfocal_m();
        let s = self.focus_distance_m.max(0.01);
        let f_m = self.focal_mm / 1000.0;
        let near = s * (h - f_m) / (h + s - 2.0 * f_m);
        let far = if h > s {
            s * (h - f_m) / (h - s)
        } else {
            f32::INFINITY
        };
        (near, far)
    }
    /// Circle of confusion diameter (mm on sensor) at a depth.
    pub fn coc_mm(&self, depth_m: f32) -> f32 {
        let s = self.focus_distance_m.max(0.01);
        let d = depth_m.max(0.01);
        let f = self.focal_mm;
        let aperture_mm = f / self.aperture_fstop.max(0.1);
        (aperture_mm * f * (d - s).abs() / (d * (s * 1000.0 - f))).abs()
    }
}

// ---- Exposure ----

/// EV100 from aperture, shutter seconds, ISO.
pub fn exposure_value(aperture_fstop: f32, shutter_s: f32, iso: f32) -> f32 {
    let ev = (aperture_fstop * aperture_fstop / shutter_s.max(1e-6)).log2();
    ev - (iso.max(1.0) / 100.0).log2()
}

/// Exposure multiplier for a given EV100 (luminance -> display).
pub fn exposure_multiplier(ev100: f32) -> f32 {
    1.0 / (1.2 * 2.0f32.powf(ev100))
}

// ---- Framing ----

/// Distance at which a bounding sphere of `radius` fits the frame
/// (both axes), with margin factor >= 1.
pub fn fit_distance(radius: f32, fov_y_deg: f32, aspect: f32, margin: f32) -> f32 {
    let half_y = (fov_y_deg.to_radians() * 0.5).tan();
    let half_x = half_y * aspect;
    let limiting = half_y.min(half_x).max(1e-6);
    radius.max(0.0) / limiting * margin.max(1.0)
}

/// Safe-frame rectangle (normalized) for action/title safe areas.
pub fn safe_frame_rect(safe_fraction: f32) -> [f32; 4] {
    let inset = ((1.0 - safe_fraction.clamp(0.0, 1.0)) * 0.5).clamp(0.0, 0.5);
    [inset, inset, 1.0 - inset, 1.0 - inset]
}

/// Rule-of-thirds guide positions (normalized x and y lines).
pub fn thirds_guides() -> ([f32; 2], [f32; 2]) {
    ([1.0 / 3.0, 2.0 / 3.0], [1.0 / 3.0, 2.0 / 3.0])
}

/// Shot scale classification from subject height fraction of frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotScale {
    ExtremeWide,
    Wide,
    Medium,
    CloseUp,
    ExtremeCloseUp,
}

pub fn classify_shot(subject_height_fraction: f32) -> ShotScale {
    match subject_height_fraction {
        f if f < 0.15 => ShotScale::ExtremeWide,
        f if f < 0.4 => ShotScale::Wide,
        f if f < 0.75 => ShotScale::Medium,
        f if f < 1.2 => ShotScale::CloseUp,
        _ => ShotScale::ExtremeCloseUp,
    }
}

/// Camera shake plan: deterministic pseudo-random offsets from a
/// seed and time (value noise, no state) for handheld looks.
pub fn shake_offset(seed: u64, time_s: f32, amplitude: f32, frequency_hz: f32) -> [f32; 2] {
    let sample = |channel: u64, t: f32| -> f32 {
        let cell = t.floor() as i64;
        let frac = t - t.floor();
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        let hash = |c: i64| -> f32 {
            let mut h = seed ^ channel.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            h ^= (c as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            h ^= h >> 27;
            h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
            h ^= h >> 31;
            (h % 2000) as f32 / 1000.0 - 1.0
        };
        hash(cell) * (1.0 - smooth) + hash(cell + 1) * smooth
    };
    let t = time_s * frequency_hz.max(0.01);
    [sample(1, t) * amplitude, sample(2, t) * amplitude]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perspective_near_far_map_to_ndc_bounds() {
        let proj = ProjectionPlan::Perspective {
            fov_y_deg: 60.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 100.0,
        };
        assert!(proj.validate().is_ok());
        let m = proj.matrix();
        let near = project_point(&m, [0.0, 0.0, -0.1]).unwrap();
        let far = project_point(&m, [0.0, 0.0, -100.0]).unwrap();
        assert!(near[2].abs() < 1e-4, "near z {}", near[2]);
        assert!((far[2] - 1.0).abs() < 1e-4, "far z {}", far[2]);
    }

    #[test]
    fn orthographic_corners() {
        let proj = ProjectionPlan::Orthographic {
            half_height: 2.0,
            aspect: 2.0,
            near: -10.0,
            far: 10.0,
        };
        let m = proj.matrix();
        let corner = project_point(&m, [4.0, 2.0, 0.0]).unwrap();
        assert!((corner[0] - 1.0).abs() < 1e-6);
        assert!((corner[1] - 1.0).abs() < 1e-6);
        assert!((corner[2] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn invalid_projection_rejected() {
        assert!(ProjectionPlan::Perspective {
            fov_y_deg: 200.0,
            aspect: 1.0,
            near: 0.1,
            far: 10.0
        }
        .validate()
        .is_err());
        assert!(ProjectionPlan::Perspective {
            fov_y_deg: 60.0,
            aspect: 1.0,
            near: 10.0,
            far: 1.0
        }
        .validate()
        .is_err());
    }

    #[test]
    fn focal_fov_round_trip() {
        let fov = focal_mm_to_fov_y_deg(50.0, 24.0);
        assert!((fov - 26.99).abs() < 0.1);
        assert!((fov_y_deg_to_focal_mm(fov, 24.0) - 50.0).abs() < 0.01);
        assert!(fov_x_deg(60.0, 16.0 / 9.0) > 60.0);
    }

    #[test]
    fn frustum_corners_scale_with_depth() {
        let near = frustum_corners_at(90.0, 1.0, 1.0);
        assert!((near[2][0] - 1.0).abs() < 1e-5);
        let far = frustum_corners_at(90.0, 1.0, 10.0);
        assert!((far[2][1] - 10.0).abs() < 1e-4);
    }

    #[test]
    fn dof_widens_when_stopped_down() {
        let wide = LensPlan {
            focal_mm: 50.0,
            aperture_fstop: 1.8,
            focus_distance_m: 3.0,
            sensor_height_mm: 24.0,
        };
        let stopped = LensPlan {
            aperture_fstop: 11.0,
            ..wide
        };
        let (n1, f1) = wide.dof_limits_m();
        let (n2, f2) = stopped.dof_limits_m();
        assert!(n2 < n1 && f2 > f1);
        assert!(wide.coc_mm(3.0) < 1e-6);
        assert!(wide.coc_mm(10.0) > wide.coc_mm(4.0));
    }

    #[test]
    fn exposure_math() {
        // f/8, 1/125, ISO100 is about EV 13.
        assert!((exposure_value(8.0, 1.0 / 125.0, 100.0) - 12.97).abs() < 0.05);
        assert!(exposure_multiplier(13.0) < exposure_multiplier(8.0));
    }

    #[test]
    fn framing_and_shot_scale() {
        let d = fit_distance(1.0, 60.0, 16.0 / 9.0, 1.0);
        assert!(d > 1.7 && d < 1.8);
        // Portrait aspect limits by width instead.
        assert!(fit_distance(1.0, 60.0, 0.5, 1.0) > d);
        assert_eq!(classify_shot(0.05), ShotScale::ExtremeWide);
        assert_eq!(classify_shot(0.5), ShotScale::Medium);
        assert_eq!(classify_shot(2.0), ShotScale::ExtremeCloseUp);
        let safe = safe_frame_rect(0.9);
        assert!((safe[0] - 0.05).abs() < 1e-6 && (safe[2] - 0.95).abs() < 1e-6);
    }

    #[test]
    fn shake_is_deterministic_and_bounded() {
        let a = shake_offset(42, 1.25, 0.01, 2.0);
        assert_eq!(a, shake_offset(42, 1.25, 0.01, 2.0));
        assert!(a[0].abs() <= 0.01 && a[1].abs() <= 0.01);
        assert_ne!(a, shake_offset(43, 1.25, 0.01, 2.0));
    }
}
