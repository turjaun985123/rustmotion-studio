//! Lighting and shadow planning (Plan 3 C06 RM-4251..4300,
//! C07 RM-4301..4350).
//!
//! Pure math: physical falloff, spot cones, area-light solid-angle
//! approximation, light selection under a budget, CSM cascade
//! splits with texel snapping, PCF/PCSS kernel plans, and shadow
//! bias. Phase A: not wired into `lib.rs`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKindPlan {
    Directional,
    Point,
    Spot,
    Area,
    Ambient,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightPlan {
    pub id: u64,
    pub kind: LightKindPlan,
    pub color: [f32; 3],
    /// Candela for point/spot, lux for directional, nits for area.
    pub intensity: f32,
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub range: f32,
    pub inner_cone_deg: f32,
    pub outer_cone_deg: f32,
    pub casts_shadow: bool,
    pub priority: i32,
}

impl LightPlan {
    pub fn directional(id: u64, intensity_lux: f32) -> Self {
        LightPlan {
            id,
            kind: LightKindPlan::Directional,
            color: [1.0; 3],
            intensity: intensity_lux,
            position: [0.0; 3],
            direction: [0.0, -1.0, 0.0],
            range: 0.0,
            inner_cone_deg: 0.0,
            outer_cone_deg: 0.0,
            casts_shadow: true,
            priority: 0,
        }
    }
    pub fn point(id: u64, position: [f32; 3], intensity_cd: f32, range: f32) -> Self {
        LightPlan {
            id,
            kind: LightKindPlan::Point,
            color: [1.0; 3],
            intensity: intensity_cd,
            position,
            direction: [0.0, -1.0, 0.0],
            range,
            inner_cone_deg: 0.0,
            outer_cone_deg: 0.0,
            casts_shadow: false,
            priority: 0,
        }
    }
}

/// Inverse-square falloff with smooth range window (glTF/KHR style):
/// exactly 0 at and beyond `range` when range > 0.
pub fn distance_attenuation(distance: f32, range: f32) -> f32 {
    if distance <= 0.0 || !distance.is_finite() {
        return 1.0;
    }
    let inv_sq = 1.0 / (distance * distance).max(1e-4);
    if range > 0.0 {
        if distance >= range {
            return 0.0;
        }
        let ratio = distance / range;
        let window = (1.0 - ratio.powi(4)).clamp(0.0, 1.0).powi(2);
        inv_sq * window
    } else {
        inv_sq
    }
}

/// Spot cone factor: 1 inside inner cone, smooth to 0 at outer.
pub fn spot_attenuation(cos_angle: f32, inner_deg: f32, outer_deg: f32) -> f32 {
    let inner = inner_deg.clamp(0.0, 90.0).to_radians().cos();
    let outer = outer_deg.clamp(0.0, 90.0).to_radians().cos();
    if inner <= outer {
        return if cos_angle >= outer { 1.0 } else { 0.0 };
    }
    let t = ((cos_angle - outer) / (inner - outer)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(v: [f32; 3]) -> f32 {
    dot(v, v).sqrt()
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = length(v);
    if len <= f32::EPSILON {
        [0.0, 1.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Irradiance contribution estimate at a surface point, used for
/// light budgeting/selection (not a shading replacement).
pub fn irradiance_estimate(light: &LightPlan, point: [f32; 3], normal: [f32; 3]) -> f32 {
    let n = normalize(normal);
    match light.kind {
        LightKindPlan::Ambient => light.intensity,
        LightKindPlan::Directional => {
            let to_light = normalize([
                -light.direction[0],
                -light.direction[1],
                -light.direction[2],
            ]);
            light.intensity * dot(n, to_light).max(0.0)
        }
        LightKindPlan::Point | LightKindPlan::Spot | LightKindPlan::Area => {
            let to_light = sub(light.position, point);
            let dist = length(to_light);
            if dist <= f32::EPSILON {
                return light.intensity;
            }
            let dir = [to_light[0] / dist, to_light[1] / dist, to_light[2] / dist];
            let mut value =
                light.intensity * distance_attenuation(dist, light.range) * dot(n, dir).max(0.0);
            if light.kind == LightKindPlan::Spot {
                let axis = normalize(light.direction);
                let cos_angle = dot([-dir[0], -dir[1], -dir[2]], axis);
                value *= spot_attenuation(cos_angle, light.inner_cone_deg, light.outer_cone_deg);
            }
            value
        }
    }
}

/// Select at most `budget` lights for a point: directional/ambient
/// always kept first, then by priority, then irradiance, then id
/// (deterministic). Dropped lights are returned for diagnostics.
pub fn select_lights(
    lights: &[LightPlan],
    point: [f32; 3],
    normal: [f32; 3],
    budget: usize,
) -> (Vec<u64>, Vec<u64>) {
    let mut scored: Vec<(bool, i32, f32, u64)> = lights
        .iter()
        .map(|l| {
            (
                matches!(l.kind, LightKindPlan::Directional | LightKindPlan::Ambient),
                l.priority,
                irradiance_estimate(l, point, normal),
                l.id,
            )
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then(b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.3.cmp(&b.3))
    });
    let kept: Vec<u64> = scored.iter().take(budget).map(|s| s.3).collect();
    let dropped: Vec<u64> = scored.iter().skip(budget).map(|s| s.3).collect();
    (kept, dropped)
}

/// Shadow-casting subset under a shadow budget; same ordering.
pub fn select_shadow_lights(lights: &[LightPlan], budget: usize) -> Vec<u64> {
    let casters: Vec<LightPlan> = lights.iter().copied().filter(|l| l.casts_shadow).collect();
    select_lights(&casters, [0.0; 3], [0.0, 1.0, 0.0], budget).0
}

// ---- Shadows (C07) ----

/// Practical CSM splits: blend of logarithmic and uniform schemes.
/// Returns `count + 1` boundaries from near to far, monotonic.
pub fn cascade_splits(near: f32, far: f32, count: usize, lambda: f32) -> Vec<f32> {
    let count = count.clamp(1, 8);
    let near = near.max(0.01);
    let far = far.max(near + 0.01);
    let lambda = lambda.clamp(0.0, 1.0);
    let mut splits = Vec::with_capacity(count + 1);
    splits.push(near);
    for i in 1..count {
        let t = i as f32 / count as f32;
        let log_split = near * (far / near).powf(t);
        let uniform_split = near + (far - near) * t;
        splits.push(lambda * log_split + (1.0 - lambda) * uniform_split);
    }
    splits.push(far);
    splits
}

/// Which cascade a view depth falls into; None beyond far.
pub fn cascade_for_depth(splits: &[f32], depth: f32) -> Option<usize> {
    if splits.len() < 2 || depth < splits[0] {
        return None;
    }
    (0..splits.len() - 1).find(|&i| depth < splits[i + 1])
}

/// Snap a shadow-camera center to texel increments so cascades do
/// not shimmer when the camera moves (stable CSM).
pub fn snap_to_texel(center: [f32; 2], ortho_extent: f32, map_size: u32) -> [f32; 2] {
    if map_size == 0 || ortho_extent <= 0.0 {
        return center;
    }
    let texel = 2.0 * ortho_extent / map_size as f32;
    [
        (center[0] / texel).round() * texel,
        (center[1] / texel).round() * texel,
    ]
}

/// Depth bias scaled by slope: more bias at grazing angles.
pub fn shadow_bias(n_dot_l: f32, constant: f32, slope_scale: f32) -> f32 {
    let n_dot_l = n_dot_l.clamp(0.0, 1.0);
    let slope = (1.0 - n_dot_l * n_dot_l).sqrt() / n_dot_l.max(0.05);
    constant + slope_scale * slope.min(4.0)
}

/// Normal-offset bias distance in world units from texel size.
pub fn normal_offset(texel_world_size: f32, n_dot_l: f32) -> f32 {
    texel_world_size.max(0.0) * (1.0 - n_dot_l.clamp(0.0, 1.0)).max(0.1)
}

/// PCF tap offsets (in texels) for a (2r+1)^2 kernel, row-major.
pub fn pcf_offsets(radius: u32) -> Vec<[f32; 2]> {
    let r = radius.min(4) as i32;
    let mut out = Vec::new();
    for y in -r..=r {
        for x in -r..=r {
            out.push([x as f32, y as f32]);
        }
    }
    out
}

/// PCSS penumbra width estimate from blocker/receiver depths.
pub fn pcss_penumbra(receiver_depth: f32, blocker_depth: f32, light_size: f32) -> f32 {
    if blocker_depth <= 0.0 || receiver_depth <= blocker_depth {
        return 0.0;
    }
    (receiver_depth - blocker_depth) / blocker_depth * light_size.max(0.0)
}

/// Shadow map memory plan: bytes for `cascades` square maps.
pub fn shadow_map_bytes(map_size: u32, cascades: usize, bytes_per_texel: u32) -> u64 {
    map_size as u64 * map_size as u64 * cascades as u64 * bytes_per_texel as u64
}

/// Contact-shadow ray length from height above ground plane.
pub fn contact_shadow_length(height: f32, light_elevation_deg: f32) -> f32 {
    let elevation = light_elevation_deg.clamp(1.0, 89.0).to_radians();
    height.max(0.0) / elevation.tan()
}

/// Kelvin to linear RGB approximation (Tanner Helland), normalized
/// so the max channel is 1. Valid 1000K..40000K, clamped.
#[allow(clippy::excessive_precision)] // published constants (Kelvin/PQ/HLG/AgX)
pub fn kelvin_to_linear_rgb(kelvin: f32) -> [f32; 3] {
    let t = kelvin.clamp(1000.0, 40000.0) / 100.0;
    let r = if t <= 66.0 {
        255.0
    } else {
        329.698_727_446 * (t - 60.0).powf(-0.133_204_759_2)
    };
    let g = if t <= 66.0 {
        99.470_802_586_1 * t.ln() - 161.119_568_166_1
    } else {
        288.122_169_528_3 * (t - 60.0).powf(-0.075_514_849_2)
    };
    let b = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        138.517_731_223_1 * (t - 10.0).ln() - 305.044_792_730_7
    };
    let srgb = [
        r.clamp(0.0, 255.0) / 255.0,
        g.clamp(0.0, 255.0) / 255.0,
        b.clamp(0.0, 255.0) / 255.0,
    ];
    // sRGB -> linear.
    let linear = [srgb[0].powf(2.2), srgb[1].powf(2.2), srgb[2].powf(2.2)];
    let max = linear[0].max(linear[1]).max(linear[2]).max(1e-6);
    [linear[0] / max, linear[1] / max, linear[2] / max]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falloff_inverse_square_and_range_window() {
        assert!((distance_attenuation(2.0, 0.0) - 0.25).abs() < 1e-6);
        assert_eq!(distance_attenuation(10.0, 10.0), 0.0);
        assert!(distance_attenuation(5.0, 10.0) < distance_attenuation(5.0, 0.0));
        assert_eq!(distance_attenuation(0.0, 10.0), 1.0);
    }

    #[test]
    fn spot_cone_smooth() {
        assert_eq!(spot_attenuation(1.0, 20.0, 40.0), 1.0);
        assert_eq!(spot_attenuation(0.0, 20.0, 40.0), 0.0);
        let mid_cos = 30.0f32.to_radians().cos();
        let mid = spot_attenuation(mid_cos, 20.0, 40.0);
        assert!(mid > 0.0 && mid < 1.0);
    }

    #[test]
    fn irradiance_directional_and_point() {
        let sun = LightPlan::directional(1, 100_000.0);
        assert!((irradiance_estimate(&sun, [0.0; 3], [0.0, 1.0, 0.0]) - 100_000.0).abs() < 1.0);
        assert_eq!(irradiance_estimate(&sun, [0.0; 3], [0.0, -1.0, 0.0]), 0.0);
        let bulb = LightPlan::point(2, [0.0, 2.0, 0.0], 100.0, 0.0);
        assert!((irradiance_estimate(&bulb, [0.0; 3], [0.0, 1.0, 0.0]) - 25.0).abs() < 1e-4);
    }

    #[test]
    fn light_selection_budget_and_order() {
        let lights = vec![
            LightPlan::point(3, [0.0, 10.0, 0.0], 10.0, 0.0),
            LightPlan::directional(1, 50.0),
            LightPlan::point(2, [0.0, 1.0, 0.0], 10.0, 0.0),
        ];
        let (kept, dropped) = select_lights(&lights, [0.0; 3], [0.0, 1.0, 0.0], 2);
        assert_eq!(kept, vec![1, 2]);
        assert_eq!(dropped, vec![3]);
    }

    #[test]
    fn cascade_splits_monotonic_and_lookup() {
        let splits = cascade_splits(0.5, 100.0, 4, 0.5);
        assert_eq!(splits.len(), 5);
        assert!(splits.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(cascade_for_depth(&splits, 0.6), Some(0));
        assert_eq!(cascade_for_depth(&splits, 200.0), None);
        assert_eq!(cascade_splits(1.0, 10.0, 1, 0.5), vec![1.0, 10.0]);
    }

    #[test]
    fn texel_snap_is_idempotent() {
        let snapped = snap_to_texel([1.03, -2.07], 10.0, 1024);
        assert_eq!(snap_to_texel(snapped, 10.0, 1024), snapped);
    }

    #[test]
    fn bias_grows_at_grazing_angles() {
        assert!(shadow_bias(0.1, 0.001, 0.01) > shadow_bias(1.0, 0.001, 0.01));
        assert!(normal_offset(0.01, 0.0) > normal_offset(0.01, 1.0));
    }

    #[test]
    fn pcf_and_pcss_and_memory() {
        assert_eq!(pcf_offsets(1).len(), 9);
        assert_eq!(pcf_offsets(0), vec![[0.0, 0.0]]);
        assert!(pcss_penumbra(10.0, 5.0, 2.0) > 0.0);
        assert_eq!(pcss_penumbra(5.0, 10.0, 2.0), 0.0);
        assert_eq!(shadow_map_bytes(1024, 4, 4), 16 * 1024 * 1024);
        assert!(contact_shadow_length(1.0, 45.0) > 0.99);
    }

    #[test]
    fn kelvin_warm_vs_cool() {
        let warm = kelvin_to_linear_rgb(2700.0);
        let cool = kelvin_to_linear_rgb(10000.0);
        assert!(warm[0] > warm[2]);
        assert!(cool[2] >= cool[0]);
    }
}
