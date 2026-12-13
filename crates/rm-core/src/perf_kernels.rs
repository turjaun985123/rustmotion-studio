//! Hot-path kernel logic: RMScript VM dispatch accounting,
//! keyframe lookup, skinning/morph cost models, and physics
//! broadphase pair culling
//! (Plan 2 WS17: RM-1814, RM-1815, RM-1816, RM-1817;
//! Plan 3 cells B15/C19/D14 x D12/D21).
//!
//! These are the *algorithms and cost models* the optimizers use,
//! written as pure functions so they are testable without a GPU or
//! a running VM. Wiring them into rm-script / the solver is Phase B.

use std::collections::HashMap;

/// RM-1815: keyframe lookup — binary search with a last-index hint
/// (animation playback is overwhelmingly sequential, so the hint
/// makes the common case O(1) and scrubbing O(log n)).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeIndex {
    times: Vec<f64>,
    hint: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeySpan {
    /// Index of the key at or before the sample time.
    pub left: usize,
    /// Index of the key after (== left at the ends).
    pub right: usize,
    /// Interpolation factor in [0, 1] between left and right.
    pub t: f64,
}

impl KeyframeIndex {
    /// `times` must be sorted ascending; duplicates keep the last.
    pub fn new(mut times: Vec<f64>) -> Self {
        times.retain(|t| t.is_finite());
        times.sort_by(|a, b| a.total_cmp(b));
        times.dedup();
        KeyframeIndex { times, hint: 0 }
    }
    pub fn len(&self) -> usize {
        self.times.len()
    }
    pub fn is_empty(&self) -> bool {
        self.times.is_empty()
    }
    pub fn span(&mut self, time: f64) -> Option<KeySpan> {
        if self.times.is_empty() || !time.is_finite() {
            return None;
        }
        let last = self.times.len() - 1;
        if time <= self.times[0] {
            self.hint = 0;
            return Some(KeySpan {
                left: 0,
                right: 0,
                t: 0.0,
            });
        }
        if time >= self.times[last] {
            self.hint = last;
            return Some(KeySpan {
                left: last,
                right: last,
                t: 0.0,
            });
        }
        // Hint fast path: still inside the previous span or the next.
        let h = self.hint.min(last - 1);
        let left = if time >= self.times[h] && time < self.times[h + 1] {
            h
        } else if h + 2 <= last && time >= self.times[h + 1] && time < self.times[h + 2] {
            h + 1
        } else {
            // Binary search: largest index with times[i] <= time.
            match self.times.binary_search_by(|t| t.total_cmp(&time)) {
                Ok(i) => i.min(last - 1),
                Err(i) => i - 1,
            }
        };
        self.hint = left;
        let (a, b) = (self.times[left], self.times[left + 1]);
        Some(KeySpan {
            left,
            right: left + 1,
            t: if b > a { (time - a) / (b - a) } else { 0.0 },
        })
    }
}

/// RM-1814: RMScript VM execution budget + dispatch accounting.
/// The VM checks the budget at instruction granularity so a
/// runaway script yields instead of hanging a frame.
#[derive(Debug, Clone, PartialEq)]
pub struct VmBudget {
    pub max_instructions_per_frame: u64,
    pub max_alloc_bytes_per_frame: u64,
    used_instructions: u64,
    used_alloc_bytes: u64,
    pub opcode_counts: HashMap<String, u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmBudgetVerdict {
    Continue,
    YieldInstructions,
    YieldAllocations,
}

impl VmBudget {
    pub fn new(max_instructions_per_frame: u64, max_alloc_bytes_per_frame: u64) -> Self {
        VmBudget {
            max_instructions_per_frame,
            max_alloc_bytes_per_frame,
            used_instructions: 0,
            used_alloc_bytes: 0,
            opcode_counts: HashMap::new(),
        }
    }
    pub fn begin_frame(&mut self) {
        self.used_instructions = 0;
        self.used_alloc_bytes = 0;
    }
    /// Charge one dispatched instruction; returns whether the VM
    /// may continue this frame.
    pub fn charge(&mut self, opcode: &str, alloc_bytes: u64) -> VmBudgetVerdict {
        self.used_instructions += 1;
        self.used_alloc_bytes += alloc_bytes;
        *self.opcode_counts.entry(opcode.to_string()).or_insert(0) += 1;
        if self.used_alloc_bytes > self.max_alloc_bytes_per_frame {
            VmBudgetVerdict::YieldAllocations
        } else if self.used_instructions > self.max_instructions_per_frame {
            VmBudgetVerdict::YieldInstructions
        } else {
            VmBudgetVerdict::Continue
        }
    }
    /// Hottest opcodes first — where VM optimization pays (RM-1848).
    pub fn hot_opcodes(&self, top: usize) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self
            .opcode_counts
            .iter()
            .map(|(k, c)| (k.clone(), *c))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(top);
        v
    }
    pub fn frame_fraction_used(&self) -> f64 {
        if self.max_instructions_per_frame == 0 {
            return 1.0;
        }
        self.used_instructions as f64 / self.max_instructions_per_frame as f64
    }
}

/// RM-1816: skinning / morph cost model + bone-palette packing.
/// Decides CPU vs GPU skinning and influence pruning by measured
/// vertex counts, not vibes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinningPath {
    Cpu,
    Gpu,
    /// Static pose bake: no per-frame deformation at all.
    Baked,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinningCost {
    pub vertices: u32,
    pub influences_per_vertex: u32,
    pub morph_targets: u32,
    pub animated: bool,
}

impl SkinningCost {
    /// Rough multiply-add count per frame.
    pub fn flops_per_frame(&self) -> u64 {
        if !self.animated {
            return 0;
        }
        let skin = self.vertices as u64 * self.influences_per_vertex as u64 * 48;
        let morph = self.vertices as u64 * self.morph_targets as u64 * 6;
        skin + morph
    }
    pub fn choose_path(&self, gpu_available: bool) -> SkinningPath {
        if !self.animated {
            return SkinningPath::Baked;
        }
        // Small meshes: CPU avoids upload + dispatch overhead.
        if gpu_available && self.vertices >= 4096 {
            SkinningPath::Gpu
        } else {
            SkinningPath::Cpu
        }
    }
}

/// Prune influences below a weight epsilon and renormalize.
/// Returns kept (bone, weight) pairs, heaviest first, max 4.
pub fn prune_influences(influences: &[(u32, f32)], epsilon: f32) -> Vec<(u32, f32)> {
    let mut kept: Vec<(u32, f32)> = influences
        .iter()
        .copied()
        .filter(|(_, w)| *w > epsilon && w.is_finite())
        .collect();
    kept.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    kept.truncate(4);
    let sum: f32 = kept.iter().map(|(_, w)| *w).sum();
    if sum > 0.0 {
        for (_, w) in kept.iter_mut() {
            *w /= sum;
        }
    }
    kept
}

/// Pack bone indices used by a mesh into a compact palette;
/// returns (palette, remap old->palette index).
pub fn pack_bone_palette(used_bones: &[u32]) -> (Vec<u32>, HashMap<u32, u32>) {
    let mut palette: Vec<u32> = used_bones.to_vec();
    palette.sort_unstable();
    palette.dedup();
    let remap: HashMap<u32, u32> = palette
        .iter()
        .enumerate()
        .map(|(i, b)| (*b, i as u32))
        .collect();
    (palette, remap)
}

/// RM-1817: physics broadphase pair culling via spatial hash.
/// Deterministic output (sorted pairs) so solver order — and thus
/// the simulation hash — is stable across runs and worker counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodySphere {
    pub id: u32,
    pub center: [f32; 3],
    pub radius: f32,
    /// Sleeping bodies still collide but skip pair generation
    /// against other sleepers.
    pub sleeping: bool,
}

pub fn broadphase_pairs(bodies: &[BodySphere], cell_size: f32) -> Vec<(u32, u32)> {
    let cell = if cell_size > 0.0 { cell_size } else { 1.0 };
    let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    for (i, b) in bodies.iter().enumerate() {
        let key = (
            (b.center[0] / cell).floor() as i32,
            (b.center[1] / cell).floor() as i32,
            (b.center[2] / cell).floor() as i32,
        );
        grid.entry(key).or_default().push(i);
    }
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    for (i, a) in bodies.iter().enumerate() {
        let cx = (a.center[0] / cell).floor() as i32;
        let cy = (a.center[1] / cell).floor() as i32;
        let cz = (a.center[2] / cell).floor() as i32;
        // Neighbourhood radius must cover the largest reach; use
        // ceil((radius + max partner radius)/cell) bounded by
        // scanning enough cells for this body's own radius plus
        // one cell of partner extent. Callers size cells >= the
        // largest body diameter for the classic 27-cell scan.
        let reach = ((a.radius * 2.0) / cell).ceil() as i32;
        let reach = reach.clamp(1, 4);
        for dx in -reach..=reach {
            for dy in -reach..=reach {
                for dz in -reach..=reach {
                    if let Some(bucket) = grid.get(&(cx + dx, cy + dy, cz + dz)) {
                        for &j in bucket {
                            if j <= i {
                                continue;
                            }
                            let b = &bodies[j];
                            if a.sleeping && b.sleeping {
                                continue;
                            }
                            let d2 = (0..3)
                                .map(|k| {
                                    let d = a.center[k] - b.center[k];
                                    d * d
                                })
                                .sum::<f32>();
                            let r = a.radius + b.radius;
                            if d2 <= r * r {
                                pairs.push((a.id.min(b.id), a.id.max(b.id)));
                            }
                        }
                    }
                }
            }
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

/// Solver/particle/cloth budget check (RM-1817 + RM-1834/1835
/// cost side): estimated step cost vs a millisecond budget using
/// caller-calibrated per-unit costs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimCostModel {
    pub ns_per_contact: f64,
    pub ns_per_particle: f64,
    pub ns_per_cloth_constraint: f64,
}

impl SimCostModel {
    pub fn estimate_ms(&self, contacts: u64, particles: u64, cloth_constraints: u64) -> f64 {
        (contacts as f64 * self.ns_per_contact
            + particles as f64 * self.ns_per_particle
            + cloth_constraints as f64 * self.ns_per_cloth_constraint)
            / 1_000_000.0
    }
    /// Scale particle count down to fit the budget (graceful
    /// degradation, never a hitch).
    pub fn fit_particles(
        &self,
        contacts: u64,
        cloth_constraints: u64,
        wanted_particles: u64,
        budget_ms: f64,
    ) -> u64 {
        let fixed = self.estimate_ms(contacts, 0, cloth_constraints);
        if fixed >= budget_ms || self.ns_per_particle <= 0.0 {
            return 0;
        }
        let affordable = ((budget_ms - fixed) * 1_000_000.0 / self.ns_per_particle) as u64;
        wanted_particles.min(affordable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframe_span_hint_and_scrub() {
        let mut idx = KeyframeIndex::new(vec![0.0, 1.0, 2.0, 4.0]);
        let s = idx.span(1.5).unwrap();
        assert_eq!((s.left, s.right), (1, 2));
        assert!((s.t - 0.5).abs() < 1e-9);
        // Sequential advance uses the hint path.
        let s = idx.span(3.0).unwrap();
        assert_eq!((s.left, s.right), (2, 3));
        // Scrub backwards: binary search path.
        let s = idx.span(0.25).unwrap();
        assert_eq!((s.left, s.right), (0, 1));
        assert_eq!(idx.span(-5.0).unwrap().left, 0);
        assert_eq!(idx.span(99.0).unwrap().left, 3);
        assert!(KeyframeIndex::new(vec![]).span(0.0).is_none());
    }

    #[test]
    fn vm_budget_yields_and_reports_hot_opcodes() {
        let mut vm = VmBudget::new(3, 100);
        assert_eq!(vm.charge("add", 0), VmBudgetVerdict::Continue);
        vm.charge("add", 0);
        vm.charge("call", 0);
        assert_eq!(vm.charge("add", 0), VmBudgetVerdict::YieldInstructions);
        vm.begin_frame();
        assert_eq!(vm.charge("alloc", 200), VmBudgetVerdict::YieldAllocations);
        assert_eq!(vm.hot_opcodes(1)[0].0, "add");
    }

    #[test]
    fn skinning_path_and_influence_pruning() {
        let big = SkinningCost {
            vertices: 50_000,
            influences_per_vertex: 4,
            morph_targets: 8,
            animated: true,
        };
        assert_eq!(big.choose_path(true), SkinningPath::Gpu);
        assert_eq!(big.choose_path(false), SkinningPath::Cpu);
        let still = SkinningCost {
            animated: false,
            ..big
        };
        assert_eq!(still.choose_path(true), SkinningPath::Baked);
        assert_eq!(still.flops_per_frame(), 0);
        let pruned = prune_influences(&[(1, 0.6), (2, 0.3), (3, 0.001), (4, 0.099)], 0.01);
        assert_eq!(pruned.len(), 3);
        let sum: f32 = pruned.iter().map(|(_, w)| *w).sum();
        assert!((sum - 1.0).abs() < 1e-6);
        let (palette, remap) = pack_bone_palette(&[7, 3, 7, 9]);
        assert_eq!(palette, vec![3, 7, 9]);
        assert_eq!(remap[&7], 1);
    }

    #[test]
    fn broadphase_finds_overlaps_deterministically() {
        let bodies = vec![
            BodySphere {
                id: 1,
                center: [0.0, 0.0, 0.0],
                radius: 1.0,
                sleeping: false,
            },
            BodySphere {
                id: 2,
                center: [1.5, 0.0, 0.0],
                radius: 1.0,
                sleeping: false,
            },
            BodySphere {
                id: 3,
                center: [50.0, 0.0, 0.0],
                radius: 1.0,
                sleeping: false,
            },
            BodySphere {
                id: 4,
                center: [0.5, 0.0, 0.0],
                radius: 1.0,
                sleeping: true,
            },
            BodySphere {
                id: 5,
                center: [0.6, 0.0, 0.0],
                radius: 1.0,
                sleeping: true,
            },
        ];
        let pairs = broadphase_pairs(&bodies, 2.0);
        assert!(pairs.contains(&(1, 2)));
        assert!(pairs.contains(&(1, 4)));
        assert!(!pairs.contains(&(4, 5))); // both sleeping
        assert!(pairs.iter().all(|(_, b)| *b != 3));
        assert_eq!(pairs, broadphase_pairs(&bodies, 2.0));
    }

    #[test]
    fn sim_cost_fits_particles_to_budget() {
        let model = SimCostModel {
            ns_per_contact: 500.0,
            ns_per_particle: 100.0,
            ns_per_cloth_constraint: 200.0,
        };
        // 1000 contacts = 0.5ms; budget 1.5ms leaves 1ms = 10k particles.
        assert_eq!(model.fit_particles(1000, 0, 50_000, 1.5), 10_000);
        assert_eq!(model.fit_particles(100_000, 0, 50_000, 1.5), 0);
    }
}
