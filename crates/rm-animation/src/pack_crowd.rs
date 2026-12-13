//! Plan 3 domain D14 (RM-5651..5700) — crowds pack.
//!
//! Pure logic: seeded per-agent variation (phase, speed, scale,
//! tint), shared-clip scheduling, animation LOD assignment by
//! distance with hysteresis, and crowd budget accounting. Agents
//! share assets; variation is data, not duplicated rigs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrowdAgent {
    pub id: u32,
    pub position: [f32; 3],
    pub heading_deg: f32,
    /// Clip phase offset in [0,1) so the crowd does not march in sync.
    pub phase_offset: f32,
    pub speed_scale: f32,
    pub height_scale: f32,
    pub tint: [f32; 3],
    pub clip_index: usize,
    pub variant_index: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrowdSpec {
    pub count: usize,
    pub clip_count: usize,
    pub variant_count: usize,
    pub area_min: [f32; 3],
    pub area_max: [f32; 3],
    pub seed: u64,
}

fn hash01(seed: u64, index: u64, salt: u64) -> f32 {
    let mut z = seed
        ^ index.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ salt.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Generate agents deterministically from a spec. Positions are
/// jittered-grid (even coverage, no clumping), variation seeded.
pub fn generate_crowd(spec: &CrowdSpec) -> Vec<CrowdAgent> {
    let count = spec.count.min(100_000);
    if count == 0 {
        return Vec::new();
    }
    let cols = (count as f32).sqrt().ceil() as usize;
    let rows = count.div_ceil(cols.max(1));
    let mut agents = Vec::with_capacity(count);
    for i in 0..count {
        let col = i % cols;
        let row = i / cols;
        let fx = (col as f32 + 0.5 + (hash01(spec.seed, i as u64, 1) - 0.5) * 0.8)
            / cols as f32;
        let fz = (row as f32 + 0.5 + (hash01(spec.seed, i as u64, 2) - 0.5) * 0.8)
            / rows.max(1) as f32;
        let x = spec.area_min[0] + fx.clamp(0.0, 1.0) * (spec.area_max[0] - spec.area_min[0]);
        let z = spec.area_min[2] + fz.clamp(0.0, 1.0) * (spec.area_max[2] - spec.area_min[2]);
        agents.push(CrowdAgent {
            id: i as u32,
            position: [x, spec.area_min[1], z],
            heading_deg: hash01(spec.seed, i as u64, 3) * 360.0,
            phase_offset: hash01(spec.seed, i as u64, 4),
            speed_scale: 0.85 + hash01(spec.seed, i as u64, 5) * 0.3,
            height_scale: 0.92 + hash01(spec.seed, i as u64, 6) * 0.16,
            tint: [
                0.8 + hash01(spec.seed, i as u64, 7) * 0.4,
                0.8 + hash01(spec.seed, i as u64, 8) * 0.4,
                0.8 + hash01(spec.seed, i as u64, 9) * 0.4,
            ],
            clip_index: if spec.clip_count == 0 {
                0
            } else {
                (hash01(spec.seed, i as u64, 10) * spec.clip_count as f32) as usize
                    % spec.clip_count
            },
            variant_index: if spec.variant_count == 0 {
                0
            } else {
                i % spec.variant_count
            },
        });
    }
    agents
}

/// Animation LOD tiers: full rig, reduced bones, baked/vertex
/// only, culled. Distances in metres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimLod {
    Full,
    Reduced,
    Baked,
    Culled,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LodDistances {
    pub full: f32,
    pub reduced: f32,
    pub baked: f32,
}

impl Default for LodDistances {
    fn default() -> Self {
        Self {
            full: 15.0,
            reduced: 40.0,
            baked: 100.0,
        }
    }
}

pub fn lod_for_distance(distance: f32, distances: &LodDistances) -> AnimLod {
    if distance <= distances.full {
        AnimLod::Full
    } else if distance <= distances.reduced {
        AnimLod::Reduced
    } else if distance <= distances.baked {
        AnimLod::Baked
    } else {
        AnimLod::Culled
    }
}

/// Hysteresis: only change tier when crossing a boundary by the
/// margin, so agents on a boundary do not flicker.
pub fn lod_with_hysteresis(
    current: AnimLod,
    distance: f32,
    distances: &LodDistances,
    margin: f32,
) -> AnimLod {
    let raw = lod_for_distance(distance, distances);
    if raw == current {
        return current;
    }
    let boundary = match (current, raw) {
        (AnimLod::Full, _) => distances.full,
        (AnimLod::Reduced, AnimLod::Full) => distances.full,
        (AnimLod::Reduced, _) => distances.reduced,
        (AnimLod::Baked, AnimLod::Culled) => distances.baked,
        (AnimLod::Baked, _) => distances.reduced,
        (AnimLod::Culled, _) => distances.baked,
    };
    if (distance - boundary).abs() < margin.max(0.0) {
        current
    } else {
        raw
    }
}

/// Per-frame update cost model (abstract units): full agents cost
/// bones, reduced a fraction, baked ~free. Budget check for
/// preflight, not a measured perf claim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrowdBudget {
    pub agents: usize,
    pub full: usize,
    pub reduced: usize,
    pub baked: usize,
    pub culled: usize,
    pub estimated_bone_evals: usize,
}

pub fn crowd_budget(
    agents: &[CrowdAgent],
    camera: [f32; 3],
    distances: &LodDistances,
    bones_per_agent: usize,
) -> CrowdBudget {
    let mut budget = CrowdBudget {
        agents: agents.len(),
        full: 0,
        reduced: 0,
        baked: 0,
        culled: 0,
        estimated_bone_evals: 0,
    };
    for agent in agents {
        let d = dist(agent.position, camera);
        match lod_for_distance(d, distances) {
            AnimLod::Full => {
                budget.full += 1;
                budget.estimated_bone_evals += bones_per_agent;
            }
            AnimLod::Reduced => {
                budget.reduced += 1;
                budget.estimated_bone_evals += bones_per_agent / 3;
            }
            AnimLod::Baked => budget.baked += 1,
            AnimLod::Culled => budget.culled += 1,
        }
    }
    budget
}

/// Staggered update schedule: which agents update on frame N when
/// spreading reduced-LOD agents over `spread` frames. Full agents
/// update every frame (caller handles); this returns the reduced
/// subset due this frame. Deterministic by agent id.
pub fn due_this_frame(agent_ids: &[u32], frame: u64, spread: u64) -> Vec<u32> {
    if spread <= 1 {
        return agent_ids.to_vec();
    }
    agent_ids
        .iter()
        .copied()
        .filter(|id| (*id as u64) % spread == frame % spread)
        .collect()
}

/// Separation steering: push agents apart when closer than
/// `min_distance`. O(n^2) reference implementation for small
/// crowds / validation; production path uses spatial hashing
/// elsewhere. Returns corrected positions.
pub fn separation_pass(
    positions: &[[f32; 3]],
    min_distance: f32,
    strength: f32,
) -> Vec<[f32; 3]> {
    let mut out = positions.to_vec();
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let d = dist(positions[i], positions[j]);
            if d > 1e-6 && d < min_distance {
                let push = (min_distance - d) / 2.0 * strength.clamp(0.0, 1.0);
                let dir = [
                    (positions[j][0] - positions[i][0]) / d,
                    0.0,
                    (positions[j][2] - positions[i][2]) / d,
                ];
                out[i][0] -= dir[0] * push;
                out[i][2] -= dir[2] * push;
                out[j][0] += dir[0] * push;
                out[j][2] += dir[2] * push;
            }
        }
    }
    out
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(count: usize) -> CrowdSpec {
        CrowdSpec {
            count,
            clip_count: 3,
            variant_count: 4,
            area_min: [-10.0, 0.0, -10.0],
            area_max: [10.0, 0.0, 10.0],
            seed: 1234,
        }
    }

    #[test]
    fn generation_deterministic_and_varied() {
        let a = generate_crowd(&spec(100));
        let b = generate_crowd(&spec(100));
        assert_eq!(a, b);
        assert_eq!(a.len(), 100);
        // Phases are spread, not synchronized.
        let phases: Vec<f32> = a.iter().map(|x| x.phase_offset).collect();
        let unique_ish = phases
            .iter()
            .filter(|p| phases.iter().filter(|q| (*q - *p).abs() < 0.01).count() <= 3)
            .count();
        assert!(unique_ish > 50);
        assert!(a.iter().all(|x| x.clip_index < 3 && x.variant_index < 4));
        assert!(a.iter().all(|x| x.position[0].abs() <= 10.0));
    }

    #[test]
    fn lod_tiers_and_hysteresis() {
        let d = LodDistances::default();
        assert_eq!(lod_for_distance(5.0, &d), AnimLod::Full);
        assert_eq!(lod_for_distance(20.0, &d), AnimLod::Reduced);
        assert_eq!(lod_for_distance(200.0, &d), AnimLod::Culled);
        // Just past the full boundary but inside margin: stay Full.
        assert_eq!(
            lod_with_hysteresis(AnimLod::Full, 15.5, &d, 1.0),
            AnimLod::Full
        );
        assert_eq!(
            lod_with_hysteresis(AnimLod::Full, 17.0, &d, 1.0),
            AnimLod::Reduced
        );
    }

    #[test]
    fn budget_and_stagger() {
        let agents = generate_crowd(&spec(50));
        let budget = crowd_budget(&agents, [0.0, 0.0, 0.0], &LodDistances::default(), 60);
        assert_eq!(budget.agents, 50);
        assert_eq!(
            budget.full + budget.reduced + budget.baked + budget.culled,
            50
        );
        let ids: Vec<u32> = (0..12).collect();
        let due = due_this_frame(&ids, 1, 3);
        assert_eq!(due, vec![1, 4, 7, 10]);
    }

    #[test]
    fn separation_pushes_apart() {
        let positions = vec![[0.0, 0.0, 0.0], [0.2, 0.0, 0.0], [5.0, 0.0, 0.0]];
        let out = separation_pass(&positions, 0.6, 1.0);
        assert!(dist(out[0], out[1]) > 0.2);
        assert_eq!(out[2], [5.0, 0.0, 0.0]);
    }
}
