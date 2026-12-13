//! Instancing/batching plans, draw sorting and state-change
//! minimization, draw-call accounting, text/UI batching, and
//! particle/cloth/hair performance tiers
//! (Plan 2 WS17: RM-1807, RM-1831, RM-1832, RM-1833, RM-1834,
//! RM-1835; Plan 3 cells C10/C16/C18/C19 x D12/D21/D35).
//!
//! Pure planning logic: given draw items, produce the batch plan
//! and the draw-call report. GPU submission is Phase B wiring.

use std::collections::BTreeMap;

/// One drawable instance before batching.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawItem {
    pub id: u32,
    pub mesh_key: u64,
    pub material_key: u64,
    pub pipeline_key: u64,
    pub transparent: bool,
    /// View depth (larger = farther) for transparent sorting.
    pub depth: f32,
    pub triangle_count: u32,
    pub skinned: bool,
}

/// A planned draw: one instanced/batched submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawBatch {
    pub mesh_key: u64,
    pub material_key: u64,
    pub pipeline_key: u64,
    pub transparent: bool,
    pub instance_ids: Vec<u32>,
    pub triangle_count: u64,
}

impl DrawBatch {
    pub fn instance_count(&self) -> usize {
        self.instance_ids.len()
    }
}

/// RM-1807: group repeated mesh+material+pipeline into instanced
/// batches. Transparent items are never instanced together unless
/// `instance_transparent` is set (per-instance sorting would be
/// lost); skinned items batch only with identical mesh+material.
pub fn plan_batches(items: &[DrawItem], instance_transparent: bool) -> Vec<DrawBatch> {
    let mut groups: BTreeMap<(bool, u64, u64, u64), DrawBatch> = BTreeMap::new();
    let mut singles: Vec<DrawBatch> = Vec::new();
    for item in items {
        if item.transparent && !instance_transparent {
            singles.push(DrawBatch {
                mesh_key: item.mesh_key,
                material_key: item.material_key,
                pipeline_key: item.pipeline_key,
                transparent: true,
                instance_ids: vec![item.id],
                triangle_count: item.triangle_count as u64,
            });
            continue;
        }
        let key = (
            item.transparent,
            item.pipeline_key,
            item.material_key,
            item.mesh_key,
        );
        let batch = groups.entry(key).or_insert_with(|| DrawBatch {
            mesh_key: item.mesh_key,
            material_key: item.material_key,
            pipeline_key: item.pipeline_key,
            transparent: item.transparent,
            instance_ids: Vec::new(),
            triangle_count: 0,
        });
        batch.instance_ids.push(item.id);
        batch.triangle_count += item.triangle_count as u64;
    }
    let mut batches: Vec<DrawBatch> = groups.into_values().collect();
    batches.extend(singles);
    batches
}

/// RM-1831: sort batches to minimize state changes — opaque
/// front-to-back grouped by pipeline then material (early-z +
/// fewest binds); transparent strictly back-to-front.
pub fn sort_batches(batches: &mut [DrawBatch], depth_of: &dyn Fn(&DrawBatch) -> f32) {
    batches.sort_by(|a, b| {
        match (a.transparent, b.transparent) {
            (false, true) => std::cmp::Ordering::Less,
            (true, false) => std::cmp::Ordering::Greater,
            (false, false) => a
                .pipeline_key
                .cmp(&b.pipeline_key)
                .then(a.material_key.cmp(&b.material_key))
                .then(a.mesh_key.cmp(&b.mesh_key))
                .then(depth_of(a).total_cmp(&depth_of(b))),
            (true, true) => depth_of(b).total_cmp(&depth_of(a)),
        }
    });
}

/// Count pipeline/material/mesh state changes a batch sequence
/// would cause — the measurable output of RM-1831.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StateChanges {
    pub pipeline_binds: usize,
    pub material_binds: usize,
    pub mesh_binds: usize,
}

impl StateChanges {
    pub fn total(&self) -> usize {
        self.pipeline_binds + self.material_binds + self.mesh_binds
    }
}

pub fn count_state_changes(batches: &[DrawBatch]) -> StateChanges {
    let mut changes = StateChanges::default();
    let mut prev: Option<&DrawBatch> = None;
    for batch in batches {
        match prev {
            None => {
                changes.pipeline_binds += 1;
                changes.material_binds += 1;
                changes.mesh_binds += 1;
            }
            Some(p) => {
                if p.pipeline_key != batch.pipeline_key {
                    changes.pipeline_binds += 1;
                }
                if p.material_key != batch.material_key {
                    changes.material_binds += 1;
                }
                if p.mesh_key != batch.mesh_key {
                    changes.mesh_binds += 1;
                }
            }
        }
        prev = Some(batch);
    }
    changes
}

/// RM-1832: draw-call accounting for a representative scene —
/// before/after batching, with the reduction made explicit.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawCallReport {
    pub items: usize,
    pub draw_calls: usize,
    pub instanced_draws: usize,
    pub total_instances: usize,
    pub triangles: u64,
    pub state_changes: StateChanges,
}

impl DrawCallReport {
    pub fn from_plan(items: &[DrawItem], batches: &[DrawBatch]) -> Self {
        DrawCallReport {
            items: items.len(),
            draw_calls: batches.len(),
            instanced_draws: batches.iter().filter(|b| b.instance_count() > 1).count(),
            total_instances: batches.iter().map(|b| b.instance_count()).sum(),
            triangles: batches.iter().map(|b| b.triangle_count).sum(),
            state_changes: count_state_changes(batches),
        }
    }
    /// Fraction of draw calls eliminated by batching, [0, 1].
    pub fn reduction_fraction(&self) -> f64 {
        if self.items == 0 {
            0.0
        } else {
            1.0 - self.draw_calls as f64 / self.items as f64
        }
    }
    pub fn within_budget(&self, max_draw_calls: usize) -> bool {
        self.draw_calls <= max_draw_calls
    }
}

/// RM-1833: text/overlay/UI batching — group glyph quads by atlas
/// page + material, preserving submission order within a group
/// (painter's order for UI), one draw per group run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiQuad {
    pub id: u32,
    pub atlas_page: u32,
    pub material_key: u64,
    /// Layer: higher draws later; batching never crosses layers.
    pub layer: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiBatch {
    pub atlas_page: u32,
    pub material_key: u64,
    pub layer: i32,
    pub quad_ids: Vec<u32>,
}

pub fn plan_ui_batches(quads: &[UiQuad]) -> Vec<UiBatch> {
    // Stable sort by layer only; within a layer keep author order,
    // then merge consecutive same-atlas/material runs. Merging
    // non-consecutive runs would break painter's order.
    let mut ordered: Vec<&UiQuad> = quads.iter().collect();
    ordered.sort_by_key(|q| q.layer);
    let mut batches: Vec<UiBatch> = Vec::new();
    for quad in ordered {
        match batches.last_mut() {
            Some(last)
                if last.atlas_page == quad.atlas_page
                    && last.material_key == quad.material_key
                    && last.layer == quad.layer =>
            {
                last.quad_ids.push(quad.id);
            }
            _ => batches.push(UiBatch {
                atlas_page: quad.atlas_page,
                material_key: quad.material_key,
                layer: quad.layer,
                quad_ids: vec![quad.id],
            }),
        }
    }
    batches
}

/// RM-1834: particle/effect performance tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTier {
    Off,
    Minimal,
    Standard,
    Rich,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectSettings {
    pub max_particles: u32,
    pub soft_particles: bool,
    pub trails: bool,
    pub secondary_emitters: bool,
}

impl EffectTier {
    pub fn settings(&self) -> EffectSettings {
        match self {
            EffectTier::Off => EffectSettings {
                max_particles: 0,
                soft_particles: false,
                trails: false,
                secondary_emitters: false,
            },
            EffectTier::Minimal => EffectSettings {
                max_particles: 2_000,
                soft_particles: false,
                trails: false,
                secondary_emitters: false,
            },
            EffectTier::Standard => EffectSettings {
                max_particles: 50_000,
                soft_particles: true,
                trails: true,
                secondary_emitters: false,
            },
            EffectTier::Rich => EffectSettings {
                max_particles: 500_000,
                soft_particles: true,
                trails: true,
                secondary_emitters: true,
            },
        }
    }
    /// Pick the richest tier whose particle cap covers the scene's
    /// authored count scaled by the quality budget.
    pub fn for_budget(particle_budget: u32) -> EffectTier {
        if particle_budget == 0 {
            EffectTier::Off
        } else if particle_budget <= 2_000 {
            EffectTier::Minimal
        } else if particle_budget <= 50_000 {
            EffectTier::Standard
        } else {
            EffectTier::Rich
        }
    }
    /// Emission scale so authored rates fit the tier cap.
    pub fn emission_scale(&self, authored_particles: u32) -> f32 {
        let cap = self.settings().max_particles;
        if authored_particles == 0 || cap == 0 {
            return if cap == 0 { 0.0 } else { 1.0 };
        }
        (cap as f32 / authored_particles as f32).min(1.0)
    }
}

/// RM-1835: cloth/hair budgets with graceful quality fallback —
/// reduce solver iterations, then strand count, then freeze to a
/// baked pose, in that order, until the estimate fits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClothHairBudget {
    pub budget_ms: f64,
    /// Caller-calibrated cost per constraint iteration (ns).
    pub ns_per_constraint_iter: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClothHairPlan {
    pub iterations: u32,
    pub active_strands: u32,
    pub frozen: bool,
    pub estimated_ms: f64,
}

impl ClothHairBudget {
    pub fn plan(&self, constraints: u64, strands: u32, wanted_iterations: u32) -> ClothHairPlan {
        let cost = |iters: u32, strand_fraction: f64| -> f64 {
            constraints as f64 * strand_fraction * iters as f64 * self.ns_per_constraint_iter
                / 1_000_000.0
        };
        // 1) Full quality.
        let full = cost(wanted_iterations, 1.0);
        if full <= self.budget_ms {
            return ClothHairPlan {
                iterations: wanted_iterations,
                active_strands: strands,
                frozen: false,
                estimated_ms: full,
            };
        }
        // 2) Fewer iterations (floor 2 for stability).
        let mut iters = wanted_iterations;
        while iters > 2 && cost(iters, 1.0) > self.budget_ms {
            iters -= 1;
        }
        if cost(iters, 1.0) <= self.budget_ms {
            return ClothHairPlan {
                iterations: iters,
                active_strands: strands,
                frozen: false,
                estimated_ms: cost(iters, 1.0),
            };
        }
        // 3) Fewer strands at minimum iterations.
        let per_strand_ms = if strands > 0 {
            cost(2, 1.0) / strands as f64
        } else {
            0.0
        };
        if per_strand_ms > 0.0 {
            let affordable = (self.budget_ms / per_strand_ms) as u32;
            if affordable >= 1 {
                let active = affordable.min(strands);
                return ClothHairPlan {
                    iterations: 2,
                    active_strands: active,
                    frozen: false,
                    estimated_ms: cost(2, active as f64 / strands.max(1) as f64),
                };
            }
        }
        // 4) Freeze to baked pose — honest last resort.
        ClothHairPlan {
            iterations: 0,
            active_strands: 0,
            frozen: true,
            estimated_ms: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u32, mesh: u64, mat: u64, transparent: bool, depth: f32) -> DrawItem {
        DrawItem {
            id,
            mesh_key: mesh,
            material_key: mat,
            pipeline_key: 1,
            transparent,
            depth,
            triangle_count: 100,
            skinned: false,
        }
    }

    #[test]
    fn instancing_groups_repeated_mesh_material() {
        let items: Vec<DrawItem> = (0..100)
            .map(|i| item(i, 7, 3, false, i as f32))
            .collect();
        let batches = plan_batches(&items, false);
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].instance_count(), 100);
        let report = DrawCallReport::from_plan(&items, &batches);
        assert_eq!(report.draw_calls, 1);
        assert!(report.reduction_fraction() > 0.98);
        assert!(report.within_budget(10));
    }

    #[test]
    fn transparent_items_stay_single_by_default() {
        let items = vec![
            item(1, 7, 3, true, 5.0),
            item(2, 7, 3, true, 9.0),
            item(3, 7, 3, false, 1.0),
        ];
        let batches = plan_batches(&items, false);
        assert_eq!(batches.len(), 3);
        let instanced = plan_batches(&items, true);
        assert_eq!(instanced.len(), 2);
    }

    #[test]
    fn sorting_minimizes_state_changes_and_orders_transparency() {
        let mut items = Vec::new();
        for i in 0..10 {
            // Alternate materials to create worst-case ordering.
            items.push(item(i, 1, (i % 2) as u64, false, i as f32));
        }
        items.push(item(100, 2, 9, true, 3.0));
        items.push(item(101, 2, 9, true, 8.0));
        let mut batches = plan_batches(&items, false);
        sort_batches(&mut batches, &|b: &DrawBatch| {
            // Depth proxy: first instance id for the test fixture.
            b.instance_ids[0] as f32
        });
        let changes = count_state_changes(&batches);
        assert_eq!(changes.pipeline_binds, 1);
        // Opaque first, transparent last back-to-front (101 before 100
        // only if depth proxy says so; ids 101 > 100 = farther first).
        let last_two: Vec<u32> = batches[batches.len() - 2..]
            .iter()
            .map(|b| b.instance_ids[0])
            .collect();
        assert_eq!(last_two, vec![101, 100]);
        assert!(batches[..batches.len() - 2].iter().all(|b| !b.transparent));
    }

    #[test]
    fn ui_batching_preserves_painter_order() {
        let quads = vec![
            UiQuad {
                id: 1,
                atlas_page: 0,
                material_key: 1,
                layer: 0,
            },
            UiQuad {
                id: 2,
                atlas_page: 0,
                material_key: 1,
                layer: 0,
            },
            UiQuad {
                id: 3,
                atlas_page: 1,
                material_key: 1,
                layer: 0,
            },
            UiQuad {
                id: 4,
                atlas_page: 0,
                material_key: 1,
                layer: 0,
            },
            UiQuad {
                id: 5,
                atlas_page: 0,
                material_key: 1,
                layer: 1,
            },
        ];
        let batches = plan_ui_batches(&quads);
        // Runs: [1,2], [3], [4], [5] — non-consecutive same-atlas
        // quads must not merge across painter order.
        assert_eq!(batches.len(), 4);
        assert_eq!(batches[0].quad_ids, vec![1, 2]);
    }

    #[test]
    fn effect_tiers_and_emission_scale() {
        assert_eq!(EffectTier::for_budget(0), EffectTier::Off);
        assert_eq!(EffectTier::for_budget(50_000), EffectTier::Standard);
        assert_eq!(EffectTier::for_budget(500_000), EffectTier::Rich);
        assert!((EffectTier::Minimal.emission_scale(10_000) - 0.2).abs() < 1e-6);
        assert_eq!(EffectTier::Rich.emission_scale(100), 1.0);
    }

    #[test]
    fn cloth_hair_fallback_ladder() {
        let budget = ClothHairBudget {
            budget_ms: 1.0,
            ns_per_constraint_iter: 100.0,
        };
        // 1000 constraints * 8 iters * 100ns = 0.8ms: full quality.
        let plan = budget.plan(1000, 100, 8);
        assert_eq!(plan.iterations, 8);
        assert!(!plan.frozen);
        // 5000 constraints: iterations drop first.
        let plan = budget.plan(5000, 100, 8);
        assert!(plan.iterations < 8 && plan.iterations >= 2);
        assert_eq!(plan.active_strands, 100);
        // Huge: strands drop, still not frozen.
        let plan = budget.plan(1_000_000, 1000, 8);
        assert!(!plan.frozen);
        assert!(plan.active_strands < 1000);
        // Impossible budget: freeze honestly.
        let tiny = ClothHairBudget {
            budget_ms: 0.0,
            ns_per_constraint_iter: 100.0,
        };
        assert!(tiny.plan(1000, 100, 8).frozen);
    }
}
