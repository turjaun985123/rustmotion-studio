//! Post-processing, particles, and environment planning (Plan 3
//! C14 RM-4651..4700, C16 RM-4751..4800, C17 RM-4801..4850).
//!
//! Pure planning/math: bloom mip chain, Gaussian blur kernels, DOF
//! gather plan, fog, sky gradient, deterministic particle stepping,
//! trail ribbons, and terrain height sampling. No wgpu types.
//! Phase A: not wired into `lib.rs`.

// ---- Bloom / blur (C14) ----

/// Downsample chain sizes for bloom, stopping at `min_size`.
pub fn bloom_chain(width: u32, height: u32, levels: usize, min_size: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let (mut w, mut h) = (width.max(1), height.max(1));
    for _ in 0..levels {
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        out.push((w, h));
        if w <= min_size && h <= min_size {
            break;
        }
    }
    out
}

/// Normalized 1D Gaussian kernel, radius = ceil(3*sigma).
pub fn gaussian_kernel(sigma: f32) -> Vec<f32> {
    let sigma = sigma.max(0.01);
    let radius = (3.0 * sigma).ceil() as i32;
    let mut kernel: Vec<f32> = (-radius..=radius)
        .map(|i| (-(i as f32 * i as f32) / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = kernel.iter().sum();
    for v in kernel.iter_mut() {
        *v /= sum;
    }
    kernel
}

/// Soft-knee bloom threshold (smoothstep around threshold).
pub fn bloom_threshold(color: [f32; 3], threshold: f32, knee: f32) -> [f32; 3] {
    let brightness = color[0].max(color[1]).max(color[2]);
    let knee = knee.max(0.001);
    let soft = ((brightness - threshold + knee) / (2.0 * knee)).clamp(0.0, 1.0);
    let factor = if brightness > threshold {
        (brightness - threshold + soft * soft * knee) / brightness.max(1e-6)
    } else {
        soft * soft * knee / brightness.max(1e-6)
    };
    let factor = factor.clamp(0.0, 1.0);
    [color[0] * factor, color[1] * factor, color[2] * factor]
}

/// Vignette factor at normalized screen position (-1..1).
pub fn vignette(ndc: [f32; 2], strength: f32, softness: f32) -> f32 {
    let dist = (ndc[0] * ndc[0] + ndc[1] * ndc[1]).sqrt();
    let edge = 1.0 - strength.clamp(0.0, 1.0);
    let t = ((dist - edge) / softness.max(0.01)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t) * strength.clamp(0.0, 1.0)
}

/// Chromatic aberration sample offsets (pixels) per channel.
pub fn chromatic_offsets(ndc: [f32; 2], amount_px: f32) -> [[f32; 2]; 3] {
    let scale = amount_px * (ndc[0] * ndc[0] + ndc[1] * ndc[1]).sqrt();
    [
        [ndc[0] * scale, ndc[1] * scale],
        [0.0, 0.0],
        [-ndc[0] * scale, -ndc[1] * scale],
    ]
}

// ---- DOF / motion blur plans ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DofPlan {
    pub focus_distance: f32,
    pub focal_range: f32,
    pub max_coc_px: f32,
}

impl DofPlan {
    /// Signed CoC in pixels: negative = foreground blur.
    pub fn coc_px(&self, depth: f32) -> f32 {
        if depth <= 0.0 || !depth.is_finite() {
            return 0.0;
        }
        let normalized = (depth - self.focus_distance) / self.focal_range.max(0.01);
        (normalized * self.max_coc_px).clamp(-self.max_coc_px, self.max_coc_px)
    }
    pub fn gather_taps(&self, depth: f32) -> usize {
        let coc = self.coc_px(depth).abs();
        if coc < 0.5 {
            1
        } else if coc < 4.0 {
            8
        } else if coc < 12.0 {
            16
        } else {
            32
        }
    }
}

/// Motion-blur sample count from screen-space velocity (pixels).
pub fn motion_blur_taps(velocity_px: f32, max_taps: usize) -> usize {
    let needed = (velocity_px.abs() / 4.0).ceil() as usize;
    needed.clamp(1, max_taps.max(1))
}

/// Temporal accumulation weight with rejection on large change.
pub fn temporal_weight(history_valid: bool, color_delta: f32) -> f32 {
    if !history_valid {
        return 0.0;
    }
    if color_delta > 0.5 {
        0.0
    } else if color_delta > 0.1 {
        0.5
    } else {
        0.9
    }
}

// ---- Fog / sky / terrain (C17) ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FogPlan {
    Linear { start: f32, end: f32 },
    Exponential { density: f32 },
    ExponentialSquared { density: f32 },
}

impl FogPlan {
    /// Fog factor 0 (clear) .. 1 (fully fogged).
    pub fn factor(&self, distance: f32) -> f32 {
        match *self {
            FogPlan::Linear { start, end } => {
                ((distance - start) / (end - start).max(0.01)).clamp(0.0, 1.0)
            }
            FogPlan::Exponential { density } => 1.0 - (-density.max(0.0) * distance.max(0.0)).exp(),
            FogPlan::ExponentialSquared { density } => {
                let d = density.max(0.0) * distance.max(0.0);
                1.0 - (-d * d).exp()
            }
        }
        .clamp(0.0, 1.0)
    }
    pub fn apply(&self, color: [f32; 3], fog_color: [f32; 3], distance: f32) -> [f32; 3] {
        let f = self.factor(distance);
        [
            color[0] + (fog_color[0] - color[0]) * f,
            color[1] + (fog_color[1] - color[1]) * f,
            color[2] + (fog_color[2] - color[2]) * f,
        ]
    }
}

/// Height fog: density grows below `height`, integrated approx.
pub fn height_fog_factor(
    camera_height: f32,
    point_height: f32,
    distance: f32,
    density: f32,
    height_falloff: f32,
) -> f32 {
    let avg_height = (camera_height + point_height) * 0.5;
    let density_at_height = density.max(0.0) * (-height_falloff.max(0.0) * avg_height).exp();
    (1.0 - (-density_at_height * distance.max(0.0)).exp()).clamp(0.0, 1.0)
}

/// Three-stop sky gradient by view direction Y.
pub fn sky_gradient(dir_y: f32, horizon: [f32; 3], zenith: [f32; 3], ground: [f32; 3]) -> [f32; 3] {
    let y = dir_y.clamp(-1.0, 1.0);
    let (from, to, t) = if y >= 0.0 {
        (horizon, zenith, y.powf(0.6))
    } else {
        (horizon, ground, (-y).powf(0.6))
    };
    [
        from[0] + (to[0] - from[0]) * t,
        from[1] + (to[1] - from[1]) * t,
        from[2] + (to[2] - from[2]) * t,
    ]
}

/// Bilinear height sample from a row-major heightfield.
pub fn sample_heightfield(
    heights: &[f32],
    width: usize,
    height: usize,
    u: f32,
    v: f32,
) -> Option<f32> {
    if width < 2 || height < 2 || heights.len() != width * height {
        return None;
    }
    let x = u.clamp(0.0, 1.0) * (width - 1) as f32;
    let y = v.clamp(0.0, 1.0) * (height - 1) as f32;
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |xx: usize, yy: usize| heights[yy * width + xx];
    let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
    let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
    Some(top * (1.0 - fy) + bottom * fy)
}

/// Terrain normal from central differences of the heightfield.
pub fn heightfield_normal(
    heights: &[f32],
    width: usize,
    height: usize,
    u: f32,
    v: f32,
    world_size: f32,
    height_scale: f32,
) -> [f32; 3] {
    let step_u = 1.0 / (width.max(2) - 1) as f32;
    let step_v = 1.0 / (height.max(2) - 1) as f32;
    let sample = |uu: f32, vv: f32| {
        sample_heightfield(heights, width, height, uu, vv).unwrap_or(0.0) * height_scale
    };
    let dx = sample(u + step_u, v) - sample(u - step_u, v);
    let dz = sample(u, v + step_v) - sample(u, v - step_v);
    let cell = world_size * step_u * 2.0;
    let normal = [-dx / cell.max(1e-6), 1.0, -dz / cell.max(1e-6)];
    let len = (normal[0] * normal[0] + 1.0 + normal[2] * normal[2]).sqrt();
    [normal[0] / len, normal[1] / len, normal[2] / len]
}

// ---- Particles / trails (C16) ----

/// Deterministic xorshift RNG for seeded emitters (D11).
#[derive(Debug, Clone, Copy)]
pub struct SeededRng(pub u64);

impl SeededRng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = if self.0 == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            self.0
        };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + self.next_f32() * (max - min)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticlePlan {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub age: f32,
    pub lifetime: f32,
    pub size: f32,
}

impl ParticlePlan {
    pub fn alive(&self) -> bool {
        self.age < self.lifetime
    }
    pub fn life_fraction(&self) -> f32 {
        (self.age / self.lifetime.max(1e-6)).clamp(0.0, 1.0)
    }
    /// Size over life: grow in, shrink out.
    pub fn size_at(&self) -> f32 {
        let t = self.life_fraction();
        let envelope = (t * 5.0).min(1.0) * (1.0 - t).max(0.0).powf(0.5);
        self.size * envelope
    }
}

/// One deterministic simulation step: gravity + drag + wind,
/// ground-plane bounce. Returns particles still alive.
pub fn step_particles(
    particles: &mut Vec<ParticlePlan>,
    dt: f32,
    gravity: [f32; 3],
    drag: f32,
    wind: [f32; 3],
    ground_y: Option<f32>,
) {
    let dt = dt.clamp(0.0, 0.1);
    let drag_factor = (-drag.max(0.0) * dt).exp();
    for particle in particles.iter_mut() {
        particle.age += dt;
        for axis in 0..3 {
            particle.velocity[axis] =
                particle.velocity[axis] * drag_factor + (gravity[axis] + wind[axis]) * dt;
            particle.position[axis] += particle.velocity[axis] * dt;
        }
        if let Some(ground) = ground_y {
            if particle.position[1] < ground {
                particle.position[1] = ground;
                particle.velocity[1] = particle.velocity[1].abs() * 0.4;
            }
        }
    }
    particles.retain(|p| p.alive());
}

/// Spawn `count` particles in a cone around `direction`.
pub fn spawn_cone(
    rng: &mut SeededRng,
    origin: [f32; 3],
    direction: [f32; 3],
    cone_deg: f32,
    speed: (f32, f32),
    lifetime: (f32, f32),
    count: usize,
) -> Vec<ParticlePlan> {
    let dir_len =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt()
            .max(1e-6);
    let dir = [
        direction[0] / dir_len,
        direction[1] / dir_len,
        direction[2] / dir_len,
    ];
    let spread = cone_deg.to_radians().tan();
    (0..count)
        .map(|_| {
            let jitter = [
                rng.range(-spread, spread),
                rng.range(-spread, spread),
                rng.range(-spread, spread),
            ];
            let mut velocity = [dir[0] + jitter[0], dir[1] + jitter[1], dir[2] + jitter[2]];
            let len =
                (velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2])
                    .sqrt()
                    .max(1e-6);
            let s = rng.range(speed.0, speed.1);
            for v in velocity.iter_mut() {
                *v = *v / len * s;
            }
            ParticlePlan {
                position: origin,
                velocity,
                age: 0.0,
                lifetime: rng.range(lifetime.0, lifetime.1),
                size: 1.0,
            }
        })
        .collect()
}

/// Trail ribbon: expand a polyline into camera-facing strip
/// vertices (two per point) with width tapering to the tail.
pub fn trail_ribbon(points: &[[f32; 3]], camera_position: [f32; 3], width: f32) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(points.len() * 2);
    for (i, point) in points.iter().enumerate() {
        let next = points.get(i + 1).copied().unwrap_or(*point);
        let prev = if i == 0 { *point } else { points[i - 1] };
        let tangent = [next[0] - prev[0], next[1] - prev[1], next[2] - prev[2]];
        let to_camera = [
            camera_position[0] - point[0],
            camera_position[1] - point[1],
            camera_position[2] - point[2],
        ];
        let side = [
            tangent[1] * to_camera[2] - tangent[2] * to_camera[1],
            tangent[2] * to_camera[0] - tangent[0] * to_camera[2],
            tangent[0] * to_camera[1] - tangent[1] * to_camera[0],
        ];
        let len = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2])
            .sqrt()
            .max(1e-6);
        let taper = 1.0 - i as f32 / points.len().max(1) as f32;
        let half = width * 0.5 * taper / len;
        out.push([
            point[0] + side[0] * half,
            point[1] + side[1] * half,
            point[2] + side[2] * half,
        ]);
        out.push([
            point[0] - side[0] * half,
            point[1] - side[1] * half,
            point[2] - side[2] * half,
        ]);
    }
    out
}

/// Beam quad between two points, camera-facing (laser/light shaft).
pub fn beam_quad(
    from: [f32; 3],
    to: [f32; 3],
    camera_position: [f32; 3],
    width: f32,
) -> [[f32; 3]; 4] {
    let ribbon = trail_ribbon(&[from, to], camera_position, width);
    [ribbon[0], ribbon[1], ribbon[2], ribbon[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloom_chain_halves() {
        assert_eq!(
            bloom_chain(1920, 1080, 4, 8),
            vec![(960, 540), (480, 270), (240, 135), (120, 67)]
        );
        assert_eq!(bloom_chain(64, 64, 10, 8).last(), Some(&(8, 8)));
    }

    #[test]
    fn gaussian_kernel_normalized_symmetric() {
        let kernel = gaussian_kernel(1.0);
        assert!((kernel.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        assert_eq!(kernel.len() % 2, 1);
        assert!((kernel[0] - kernel[kernel.len() - 1]).abs() < 1e-7);
    }

    #[test]
    fn bloom_threshold_and_vignette() {
        assert_eq!(bloom_threshold([0.1; 3], 1.0, 0.5), [0.0; 3]);
        let bright = bloom_threshold([2.0; 3], 1.0, 0.5);
        assert!(bright[0] > 0.9);
        assert_eq!(vignette([0.0, 0.0], 0.5, 0.5), 1.0);
        assert!(vignette([1.0, 1.0], 0.5, 0.5) < 1.0);
    }

    #[test]
    fn dof_and_motion_and_temporal() {
        let dof = DofPlan {
            focus_distance: 5.0,
            focal_range: 2.0,
            max_coc_px: 16.0,
        };
        assert_eq!(dof.coc_px(5.0), 0.0);
        assert!(dof.coc_px(2.0) < 0.0);
        assert_eq!(dof.gather_taps(5.0), 1);
        assert_eq!(motion_blur_taps(0.0, 16), 1);
        assert_eq!(motion_blur_taps(100.0, 16), 16);
        assert_eq!(temporal_weight(false, 0.0), 0.0);
        assert_eq!(temporal_weight(true, 0.0), 0.9);
    }

    #[test]
    fn fog_factors() {
        let linear = FogPlan::Linear {
            start: 10.0,
            end: 110.0,
        };
        assert_eq!(linear.factor(10.0), 0.0);
        assert_eq!(linear.factor(110.0), 1.0);
        let exp = FogPlan::ExponentialSquared { density: 0.01 };
        assert!(exp.factor(200.0) > 0.98);
        assert!(
            height_fog_factor(0.0, 0.0, 50.0, 0.02, 0.1)
                > height_fog_factor(50.0, 50.0, 50.0, 0.02, 0.1)
        );
    }

    #[test]
    fn sky_and_terrain() {
        let sky = sky_gradient(1.0, [0.8; 3], [0.2, 0.4, 0.9], [0.3; 3]);
        assert!((sky[2] - 0.9).abs() < 1e-6);
        let heights = vec![0.0, 1.0, 2.0, 3.0];
        assert_eq!(sample_heightfield(&heights, 2, 2, 0.5, 0.5), Some(1.5));
        let flat = vec![1.0; 9];
        let normal = heightfield_normal(&flat, 3, 3, 0.5, 0.5, 10.0, 1.0);
        assert!(normal[1] > 0.99);
    }

    #[test]
    fn particles_deterministic_and_die() {
        let mut rng_a = SeededRng(7);
        let mut rng_b = SeededRng(7);
        let mut a = spawn_cone(
            &mut rng_a,
            [0.0; 3],
            [0.0, 1.0, 0.0],
            15.0,
            (1.0, 2.0),
            (0.5, 1.0),
            32,
        );
        let b = spawn_cone(
            &mut rng_b,
            [0.0; 3],
            [0.0, 1.0, 0.0],
            15.0,
            (1.0, 2.0),
            (0.5, 1.0),
            32,
        );
        assert_eq!(a, b);
        for _ in 0..20 {
            step_particles(&mut a, 0.1, [0.0, -9.8, 0.0], 0.1, [0.0; 3], Some(0.0));
        }
        assert!(a.is_empty());
    }

    #[test]
    fn trail_and_beam_geometry() {
        let points = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let ribbon = trail_ribbon(&points, [0.0, 0.0, 10.0], 0.2);
        assert_eq!(ribbon.len(), 6);
        // Head wider than tail.
        let head = (ribbon[0][1] - ribbon[1][1]).abs();
        let tail = (ribbon[4][1] - ribbon[5][1]).abs();
        assert!(head > tail);
        assert_eq!(
            beam_quad([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 5.0], 0.1).len(),
            4
        );
    }
}
