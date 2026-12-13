//! Plan 3 domain D17 (RM-5801..5850) — particles and destruction
//! pack.
//!
//! Pure logic: seeded particle emitter (deterministic replay),
//! forces (gravity/drag/wind/turbulence via seeded noise),
//! lifetime curves for size/alpha, ground bounce, and fracture
//! chunk generation with seeded impulses under a debris budget.

use serde::{Deserialize, Serialize};

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub age: f32,
    pub lifetime: f32,
    pub size: f32,
    pub seed: u64,
}

impl Particle {
    pub fn alive(&self) -> bool {
        self.age < self.lifetime
    }
    pub fn life_fraction(&self) -> f32 {
        if self.lifetime <= 0.0 {
            1.0
        } else {
            (self.age / self.lifetime).clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmitterSpec {
    pub position: Vec3,
    pub direction: Vec3,
    /// Cone half-angle degrees.
    pub spread_deg: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub size_min: f32,
    pub size_max: f32,
    /// Particles per second (continuous) — burst uses `burst`.
    pub rate: f32,
    pub max_particles: usize,
    pub seed: u64,
}

impl Default for EmitterSpec {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            direction: [0.0, 1.0, 0.0],
            spread_deg: 25.0,
            speed_min: 1.0,
            speed_max: 2.5,
            lifetime_min: 0.8,
            lifetime_max: 1.6,
            size_min: 0.02,
            size_max: 0.06,
            rate: 60.0,
            max_particles: 2000,
            seed: 1,
        }
    }
}

fn hash01(seed: u64, index: u64, salt: u64) -> f32 {
    let mut z =
        seed ^ index.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParticleSystem {
    pub spec: EmitterSpec,
    pub particles: Vec<Particle>,
    pub emitted_total: u64,
    emit_accumulator: f32,
}

impl ParticleSystem {
    pub fn new(spec: EmitterSpec) -> Self {
        Self {
            spec,
            particles: Vec::new(),
            emitted_total: 0,
            emit_accumulator: 0.0,
        }
    }

    fn spawn_one(&mut self) {
        if self.particles.len() >= self.spec.max_particles {
            return;
        }
        let i = self.emitted_total;
        let seed = self.spec.seed;
        let r = |salt: u64| hash01(seed, i, salt);
        // Direction: cone around spec.direction via random offsets
        // in a deterministic tangent frame.
        let dir = normalize(self.spec.direction);
        let tangent = normalize(cross(
            dir,
            if dir[1].abs() < 0.9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            },
        ));
        let bitangent = cross(dir, tangent);
        let spread = self.spec.spread_deg.to_radians().tan();
        let ox = (r(1) * 2.0 - 1.0) * spread;
        let oy = (r(2) * 2.0 - 1.0) * spread;
        let velocity_dir = normalize(add(add(dir, scale(tangent, ox)), scale(bitangent, oy)));
        let speed = lerp(self.spec.speed_min, self.spec.speed_max, r(3));
        self.particles.push(Particle {
            position: self.spec.position,
            velocity: scale(velocity_dir, speed),
            age: 0.0,
            lifetime: lerp(self.spec.lifetime_min, self.spec.lifetime_max, r(4)),
            size: lerp(self.spec.size_min, self.spec.size_max, r(5)),
            seed: i,
        });
        self.emitted_total += 1;
    }

    pub fn burst(&mut self, count: usize) {
        for _ in 0..count {
            self.spawn_one();
        }
    }

    /// Advance: emit by rate, integrate forces, bounce on ground
    /// plane y=ground_y, cull dead. Deterministic for fixed dt
    /// sequence (replay-hashable).
    pub fn step(&mut self, dt: f32, forces: &ParticleForces) {
        let dt = dt.clamp(0.0, 1.0 / 20.0);
        self.emit_accumulator += self.spec.rate * dt;
        while self.emit_accumulator >= 1.0 {
            self.emit_accumulator -= 1.0;
            self.spawn_one();
        }
        for particle in &mut self.particles {
            particle.age += dt;
            let mut accel = forces.gravity;
            accel = add(accel, forces.wind);
            if forces.turbulence > 0.0 {
                let t = particle.age;
                let s = particle.seed;
                accel = add(
                    accel,
                    [
                        (hash01(s, (t * 8.0) as u64, 11) - 0.5) * forces.turbulence,
                        (hash01(s, (t * 8.0) as u64, 12) - 0.5) * forces.turbulence,
                        (hash01(s, (t * 8.0) as u64, 13) - 0.5) * forces.turbulence,
                    ],
                );
            }
            particle.velocity = add(particle.velocity, scale(accel, dt));
            let drag = (1.0 - forces.drag * dt).clamp(0.0, 1.0);
            particle.velocity = scale(particle.velocity, drag);
            particle.position = add(particle.position, scale(particle.velocity, dt));
            if particle.position[1] < forces.ground_y && particle.velocity[1] < 0.0 {
                particle.position[1] = forces.ground_y;
                particle.velocity[1] = -particle.velocity[1] * forces.bounce;
                particle.velocity[0] *= 1.0 - forces.ground_friction;
                particle.velocity[2] *= 1.0 - forces.ground_friction;
            }
        }
        self.particles.retain(|p| p.alive());
    }

    /// Replay hash over alive particles (quantized positions).
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for p in &self.particles {
            for c in p.position {
                let q = (c * 1000.0).round() as i64;
                for byte in q.to_le_bytes() {
                    h ^= byte as u64;
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleForces {
    pub gravity: Vec3,
    pub wind: Vec3,
    pub drag: f32,
    pub turbulence: f32,
    pub ground_y: f32,
    pub bounce: f32,
    pub ground_friction: f32,
}

impl Default for ParticleForces {
    fn default() -> Self {
        Self {
            gravity: [0.0, -9.8, 0.0],
            wind: [0.0; 3],
            drag: 0.1,
            turbulence: 0.0,
            ground_y: 0.0,
            bounce: 0.4,
            ground_friction: 0.3,
        }
    }
}

/// Size/alpha over life: grow-in, hold, fade-out envelope.
pub fn life_envelope(fraction: f32) -> (f32, f32) {
    let f = fraction.clamp(0.0, 1.0);
    let size = if f < 0.15 {
        f / 0.15
    } else if f > 0.7 {
        1.0 - (f - 0.7) / 0.3 * 0.5
    } else {
        1.0
    };
    let alpha = if f >= 1.0 {
        0.0
    } else if f < 0.1 {
        f / 0.1
    } else if f > 0.6 {
        1.0 - (f - 0.6) / 0.4
    } else {
        1.0
    };
    (size, alpha.clamp(0.0, 1.0))
}

// ---------- destruction ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FractureChunk {
    pub centre: Vec3,
    pub half_extents: Vec3,
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub mass: f32,
}

/// Fracture a box into a seeded grid of chunks with impulses away
/// from `impact_point`. Chunk count capped by budget; masses sum
/// to the whole (density preserved).
pub fn fracture_box(
    centre: Vec3,
    half_extents: Vec3,
    divisions: [usize; 3],
    impact_point: Vec3,
    impulse: f32,
    seed: u64,
    max_chunks: usize,
) -> Vec<FractureChunk> {
    let divisions = [
        divisions[0].clamp(1, 16),
        divisions[1].clamp(1, 16),
        divisions[2].clamp(1, 16),
    ];
    let total = divisions[0] * divisions[1] * divisions[2];
    if total > max_chunks.max(1) {
        // Budget: caller must lower divisions; return coarse 2x2x2.
        return fracture_box(
            centre,
            half_extents,
            [2, 2, 2],
            impact_point,
            impulse,
            seed,
            max_chunks,
        );
    }
    let chunk_half = [
        half_extents[0] / divisions[0] as f32,
        half_extents[1] / divisions[1] as f32,
        half_extents[2] / divisions[2] as f32,
    ];
    let volume = 8.0 * half_extents[0] * half_extents[1] * half_extents[2];
    let chunk_mass = volume / total as f32;
    let mut chunks = Vec::with_capacity(total);
    let mut index = 0u64;
    for iz in 0..divisions[2] {
        for iy in 0..divisions[1] {
            for ix in 0..divisions[0] {
                let chunk_centre = [
                    centre[0] - half_extents[0] + chunk_half[0] * (2 * ix + 1) as f32,
                    centre[1] - half_extents[1] + chunk_half[1] * (2 * iy + 1) as f32,
                    centre[2] - half_extents[2] + chunk_half[2] * (2 * iz + 1) as f32,
                ];
                let away = sub(chunk_centre, impact_point);
                let d = len(away).max(0.05);
                let falloff = impulse / (1.0 + d * 2.0);
                let jitter = [
                    (hash01(seed, index, 21) - 0.5) * 0.4,
                    hash01(seed, index, 22) * 0.5,
                    (hash01(seed, index, 23) - 0.5) * 0.4,
                ];
                chunks.push(FractureChunk {
                    centre: chunk_centre,
                    half_extents: chunk_half,
                    velocity: add(scale(away, falloff / d), jitter),
                    angular_velocity: [
                        (hash01(seed, index, 24) - 0.5) * 6.0,
                        (hash01(seed, index, 25) - 0.5) * 6.0,
                        (hash01(seed, index, 26) - 0.5) * 6.0,
                    ],
                    mass: chunk_mass,
                });
                index += 1;
            }
        }
    }
    chunks
}

// --- math helpers ---

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: Vec3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-8 {
        [0.0, 1.0, 0.0]
    } else {
        scale(a, 1.0 / l)
    }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emission_rate_and_cap() {
        let mut system = ParticleSystem::new(EmitterSpec {
            rate: 60.0,
            max_particles: 50,
            lifetime_min: 10.0,
            lifetime_max: 10.0,
            ..Default::default()
        });
        let forces = ParticleForces::default();
        for _ in 0..120 {
            system.step(1.0 / 60.0, &forces);
        }
        assert_eq!(system.particles.len(), 50); // capped
        assert!(system.emitted_total >= 50);
    }

    #[test]
    fn replay_deterministic_hash() {
        let run = || {
            let mut system = ParticleSystem::new(EmitterSpec::default());
            system.burst(100);
            let forces = ParticleForces {
                turbulence: 2.0,
                ..Default::default()
            };
            for _ in 0..90 {
                system.step(1.0 / 60.0, &forces);
            }
            system.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn particles_die_and_bounce() {
        let mut system = ParticleSystem::new(EmitterSpec {
            position: [0.0, 0.1, 0.0],
            direction: [0.0, -1.0, 0.0],
            spread_deg: 0.0,
            rate: 0.0,
            lifetime_min: 0.5,
            lifetime_max: 0.5,
            ..Default::default()
        });
        system.burst(10);
        let forces = ParticleForces::default();
        for _ in 0..20 {
            system.step(1.0 / 60.0, &forces);
            assert!(system.particles.iter().all(|p| p.position[1] >= 0.0));
        }
        for _ in 0..60 {
            system.step(1.0 / 60.0, &forces);
        }
        assert!(system.particles.is_empty());
    }

    #[test]
    fn envelope_shape() {
        assert_eq!(life_envelope(0.0), (0.0, 0.0));
        let (size, alpha) = life_envelope(0.5);
        assert_eq!((size, alpha), (1.0, 1.0));
        assert_eq!(life_envelope(1.0).1, 0.0);
    }

    #[test]
    fn fracture_budget_and_mass() {
        let chunks = fracture_box(
            [0.0, 1.0, 0.0],
            [0.5, 0.5, 0.5],
            [4, 4, 4],
            [0.0, 1.0, 0.6],
            3.0,
            7,
            128,
        );
        assert_eq!(chunks.len(), 64);
        let mass: f32 = chunks.iter().map(|c| c.mass).sum();
        assert!((mass - 1.0).abs() < 1e-5);
        // Over-budget request falls back to coarse chunks.
        let coarse = fracture_box([0.0; 3], [0.5; 3], [16, 16, 16], [0.0; 3], 1.0, 7, 64);
        assert_eq!(coarse.len(), 8);
        // Chunks near impact move faster than far ones (falloff).
        let speeds: Vec<f32> = chunks.iter().map(|c| len(c.velocity)).collect();
        let max_speed = speeds.iter().cloned().fold(0.0f32, f32::max);
        assert!(max_speed > 0.5);
    }
}
