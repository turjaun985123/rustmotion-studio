//! Plan 3 domain D16 (RM-5751..5800) — cloth and hair pack.
//!
//! Pure logic: verlet cloth grid with structural/shear/bend
//! constraints, pinning, wind, sphere collision pushout, hair
//! strands as verlet chains with root attachment, quality tiers
//! with explicit budgets. Deterministic fixed iteration counts.

use serde::{Deserialize, Serialize};

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClothTier {
    Preview,
    Review,
    Final,
}

impl ClothTier {
    pub fn iterations(&self) -> usize {
        match self {
            ClothTier::Preview => 2,
            ClothTier::Review => 6,
            ClothTier::Final => 12,
        }
    }
    pub fn substeps(&self) -> usize {
        match self {
            ClothTier::Preview => 1,
            ClothTier::Review => 2,
            ClothTier::Final => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClothConstraint {
    pub a: usize,
    pub b: usize,
    pub rest: f32,
    pub stiffness: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackCloth {
    pub cols: usize,
    pub rows: usize,
    pub positions: Vec<Vec3>,
    pub previous: Vec<Vec3>,
    pub pinned: Vec<bool>,
    pub constraints: Vec<ClothConstraint>,
    pub gravity: Vec3,
    pub wind: Vec3,
    pub damping: f32,
}

impl PackCloth {
    /// Grid in the XZ... actually XY plane facing +Z, top row at
    /// `origin`, hanging down -Y. Top row pinned by default
    /// (flag/curtain); callers adjust `pinned`.
    pub fn grid(cols: usize, rows: usize, spacing: f32, origin: Vec3) -> Self {
        let cols = cols.clamp(2, 256);
        let rows = rows.clamp(2, 256);
        let mut positions = Vec::with_capacity(cols * rows);
        for row in 0..rows {
            for col in 0..cols {
                positions.push([
                    origin[0] + col as f32 * spacing,
                    origin[1] - row as f32 * spacing,
                    origin[2],
                ]);
            }
        }
        let mut constraints = Vec::new();
        let idx = |c: usize, r: usize| r * cols + c;
        let mut add = |a: usize, b: usize, positions: &[Vec3], stiffness: f32| {
            constraints.push(ClothConstraint {
                a,
                b,
                rest: dist(positions[a], positions[b]),
                stiffness,
            });
        };
        for row in 0..rows {
            for col in 0..cols {
                if col + 1 < cols {
                    add(idx(col, row), idx(col + 1, row), &positions, 1.0);
                }
                if row + 1 < rows {
                    add(idx(col, row), idx(col, row + 1), &positions, 1.0);
                }
                // Shear diagonals.
                if col + 1 < cols && row + 1 < rows {
                    add(idx(col, row), idx(col + 1, row + 1), &positions, 0.8);
                    add(idx(col + 1, row), idx(col, row + 1), &positions, 0.8);
                }
                // Bend (skip-one).
                if col + 2 < cols {
                    add(idx(col, row), idx(col + 2, row), &positions, 0.3);
                }
                if row + 2 < rows {
                    add(idx(col, row), idx(col, row + 2), &positions, 0.3);
                }
            }
        }
        let pinned: Vec<bool> = (0..cols * rows).map(|i| i < cols).collect();
        Self {
            cols,
            rows,
            previous: positions.clone(),
            positions,
            pinned,
            constraints,
            gravity: [0.0, -9.8, 0.0],
            wind: [0.0; 3],
            damping: 0.02,
        }
    }

    pub fn particle_count(&self) -> usize {
        self.positions.len()
    }

    /// Max constraint stretch ratio (1.0 = rest). Quality metric:
    /// credible cloth stays below ~1.1 at Final tier.
    pub fn max_stretch(&self) -> f32 {
        self.constraints
            .iter()
            .map(|c| dist(self.positions[c.a], self.positions[c.b]) / c.rest.max(1e-8))
            .fold(0.0f32, f32::max)
    }

    /// One step with substeps + constraint iterations per tier.
    /// `colliders` are (centre, radius) spheres pushed out of.
    pub fn step(&mut self, dt: f32, tier: ClothTier, colliders: &[(Vec3, f32)]) {
        let substeps = tier.substeps();
        let h = (dt.clamp(1e-5, 1.0 / 20.0)) / substeps as f32;
        for _ in 0..substeps {
            self.integrate(h);
            for _ in 0..tier.iterations() {
                self.satisfy_constraints();
                self.collide_spheres(colliders);
            }
        }
    }

    fn integrate(&mut self, dt: f32) {
        let accel = add(self.gravity, self.wind);
        for i in 0..self.positions.len() {
            if self.pinned[i] {
                self.previous[i] = self.positions[i];
                continue;
            }
            let current = self.positions[i];
            let velocity = scale(sub(current, self.previous[i]), 1.0 - self.damping);
            self.previous[i] = current;
            self.positions[i] = add(
                add(current, velocity),
                scale(accel, dt * dt),
            );
        }
    }

    fn satisfy_constraints(&mut self) {
        for c in &self.constraints {
            let (a, b) = (c.a, c.b);
            let delta = sub(self.positions[b], self.positions[a]);
            let d = len(delta).max(1e-8);
            let diff = (d - c.rest) / d * c.stiffness;
            let (wa, wb) = match (self.pinned[a], self.pinned[b]) {
                (true, true) => continue,
                (true, false) => (0.0, 1.0),
                (false, true) => (1.0, 0.0),
                (false, false) => (0.5, 0.5),
            };
            self.positions[a] = add(self.positions[a], scale(delta, diff * wa));
            self.positions[b] = sub(self.positions[b], scale(delta, diff * wb));
        }
    }

    fn collide_spheres(&mut self, colliders: &[(Vec3, f32)]) {
        for (centre, radius) in colliders {
            for i in 0..self.positions.len() {
                if self.pinned[i] {
                    continue;
                }
                let delta = sub(self.positions[i], *centre);
                let d = len(delta);
                if d < *radius {
                    let normal = if d < 1e-8 {
                        [0.0, 1.0, 0.0]
                    } else {
                        scale(delta, 1.0 / d)
                    };
                    self.positions[i] = add(*centre, scale(normal, *radius));
                }
            }
        }
    }

    /// Triangle indices for rendering (two per quad), CCW.
    pub fn triangles(&self) -> Vec<[u32; 3]> {
        let mut tris = Vec::new();
        let idx = |c: usize, r: usize| (r * self.cols + c) as u32;
        for row in 0..self.rows - 1 {
            for col in 0..self.cols - 1 {
                let (a, b, c, d) = (
                    idx(col, row),
                    idx(col + 1, row),
                    idx(col, row + 1),
                    idx(col + 1, row + 1),
                );
                tris.push([a, c, b]);
                tris.push([b, c, d]);
            }
        }
        tris
    }
}

// ---------- hair ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HairStrand {
    pub root: Vec3,
    pub points: Vec<Vec3>,
    pub previous: Vec<Vec3>,
    pub segment_length: f32,
    pub stiffness: f32,
}

impl HairStrand {
    pub fn new(root: Vec3, segments: usize, segment_length: f32, direction: Vec3) -> Self {
        let dir = normalize(direction);
        let points: Vec<Vec3> = (0..=segments)
            .map(|i| add(root, scale(dir, segment_length * i as f32)))
            .collect();
        Self {
            root,
            previous: points.clone(),
            points,
            segment_length,
            stiffness: 0.5,
        }
    }

    /// Step with root following the head; gravity + wind, length
    /// constraints, and a shape-memory pull toward the rest
    /// direction (stiffness) so hair is not wet rope.
    pub fn step(
        &mut self,
        new_root: Vec3,
        rest_direction: Vec3,
        gravity: Vec3,
        wind: Vec3,
        dt: f32,
    ) {
        let dt = dt.clamp(1e-5, 1.0 / 20.0);
        self.root = new_root;
        let accel = add(gravity, wind);
        for i in 1..self.points.len() {
            let current = self.points[i];
            let velocity = scale(sub(current, self.previous[i]), 0.98);
            self.previous[i] = current;
            self.points[i] = add(add(current, velocity), scale(accel, dt * dt));
        }
        self.points[0] = new_root;
        self.previous[0] = new_root;
        let rest_dir = normalize(rest_direction);
        for _ in 0..4 {
            self.points[0] = new_root;
            for i in 1..self.points.len() {
                // Shape memory: blend toward rest pose point.
                let rest_point = add(
                    new_root,
                    scale(rest_dir, self.segment_length * i as f32),
                );
                self.points[i] = lerp3(self.points[i], rest_point, self.stiffness * 0.1);
                let delta = sub(self.points[i], self.points[i - 1]);
                let d = len(delta).max(1e-8);
                self.points[i] = add(
                    self.points[i - 1],
                    scale(delta, self.segment_length / d),
                );
            }
        }
    }
}

/// Budget estimate: particles + constraints per tier. Preflight
/// numbers, not measured performance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClothBudget {
    pub particles: usize,
    pub constraints: usize,
    pub constraint_solves_per_frame: usize,
}

pub fn cloth_budget(cloth: &PackCloth, tier: ClothTier) -> ClothBudget {
    ClothBudget {
        particles: cloth.particle_count(),
        constraints: cloth.constraints.len(),
        constraint_solves_per_frame: cloth.constraints.len()
            * tier.iterations()
            * tier.substeps(),
    }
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
pub fn len(a: Vec3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
pub fn dist(a: Vec3, b: Vec3) -> f32 {
    len(sub(a, b))
}
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-8 {
        [0.0, -1.0, 0.0]
    } else {
        scale(a, 1.0 / l)
    }
}
pub fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloth_hangs_and_stays_bounded() {
        let mut cloth = PackCloth::grid(8, 8, 0.1, [0.0, 1.0, 0.0]);
        for _ in 0..240 {
            cloth.step(1.0 / 60.0, ClothTier::Review, &[]);
        }
        // Top row pinned exactly.
        assert_eq!(cloth.positions[0], [0.0, 1.0, 0.0]);
        // Bottom row hangs below, stretch bounded.
        let bottom = cloth.positions[cloth.positions.len() - 1];
        assert!(bottom[1] < 0.45, "bottom y {}", bottom[1]);
        assert!(cloth.max_stretch() < 1.2, "stretch {}", cloth.max_stretch());
        assert_eq!(cloth.triangles().len(), 7 * 7 * 2);
    }

    #[test]
    fn wind_billows_flag() {
        let mut cloth = PackCloth::grid(6, 6, 0.1, [0.0, 1.0, 0.0]);
        // Pin left column instead of top row (flag).
        for i in 0..cloth.pinned.len() {
            cloth.pinned[i] = i % cloth.cols == 0;
        }
        cloth.wind = [0.0, 0.0, 6.0];
        for _ in 0..240 {
            cloth.step(1.0 / 60.0, ClothTier::Review, &[]);
        }
        let tip = cloth.positions[cloth.cols - 1];
        assert!(tip[2] > 0.05, "tip z {}", tip[2]);
    }

    #[test]
    fn sphere_collision_pushes_out() {
        let mut cloth = PackCloth::grid(5, 5, 0.1, [-0.2, 1.0, 0.0]);
        let colliders = vec![([0.0, 0.7, 0.0], 0.25)];
        for _ in 0..240 {
            cloth.step(1.0 / 60.0, ClothTier::Final, &colliders);
        }
        for (i, p) in cloth.positions.iter().enumerate() {
            if !cloth.pinned[i] {
                assert!(dist(*p, [0.0, 0.7, 0.0]) >= 0.24, "particle {i} inside");
            }
        }
    }

    #[test]
    fn hair_follows_root_and_keeps_length() {
        let mut strand = HairStrand::new([0.0, 1.7, 0.0], 6, 0.08, [0.0, -1.0, -0.2]);
        for i in 0..120 {
            let root = [i as f32 * 0.002, 1.7, 0.0];
            strand.step(root, [0.0, -1.0, -0.2], [0.0, -9.8, 0.0], [0.0; 3], 1.0 / 60.0);
        }
        assert_eq!(strand.points[0][1], 1.7);
        for w in strand.points.windows(2) {
            assert!((dist(w[0], w[1]) - 0.08).abs() < 1e-4);
        }
        let budget = cloth_budget(&PackCloth::grid(10, 10, 0.1, [0.0; 3]), ClothTier::Final);
        assert_eq!(budget.particles, 100);
        assert!(budget.constraint_solves_per_frame > budget.constraints);
    }
}
