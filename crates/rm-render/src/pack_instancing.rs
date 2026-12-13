//! Instancing, LOD, draw sorting, and overlay batching plans
//! (Plan 3 C09 RM-4401..4450, C10 RM-4451..4500, C18
//! RM-4851..4900, C19 RM-4901..4950).
//!
//! Pure planning: instance grouping, screen-size LOD with
//! hysteresis, 64-bit draw sort keys, overdraw estimation, and
//! glyph-atlas shelf packing for text overlays. No wgpu types.
//! Phase A: not wired into `lib.rs`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct DrawItemPlan {
    pub entity: u64,
    pub mesh: u64,
    pub material: u64,
    pub transparent: bool,
    pub depth: f32,
    pub triangle_count: u32,
    pub screen_area_px: f32,
}

/// Group identical (mesh, material) opaque items into instanced
/// batches; transparent items stay individual (painter order).
/// Returns (batches as entity lists, individual entities).
pub fn plan_instancing(
    items: &[DrawItemPlan],
    min_batch: usize,
) -> (Vec<Vec<u64>>, Vec<u64>) {
    let mut groups: BTreeMap<(u64, u64), Vec<u64>> = BTreeMap::new();
    let mut individual: Vec<u64> = Vec::new();
    for item in items {
        if item.transparent {
            individual.push(item.entity);
        } else {
            groups
                .entry((item.mesh, item.material))
                .or_default()
                .push(item.entity);
        }
    }
    let mut batches = Vec::new();
    for (_, entities) in groups {
        if entities.len() >= min_batch.max(2) {
            batches.push(entities);
        } else {
            individual.extend(entities);
        }
    }
    batches.sort_by_key(|batch| batch.first().copied().unwrap_or(0));
    individual.sort_unstable();
    (batches, individual)
}

/// Draw calls after instancing vs before.
pub fn draw_call_savings(items: &[DrawItemPlan], min_batch: usize) -> (usize, usize) {
    let (batches, individual) = plan_instancing(items, min_batch);
    (items.len(), batches.len() + individual.len())
}

/// 64-bit sort key: opaque front-to-back grouped by material,
/// transparent back-to-front. Higher bits sort first when the
/// caller sorts ascending by (transparent flag handled here).
pub fn draw_sort_key(item: &DrawItemPlan) -> u64 {
    // Quantize depth to 24 bits over [0, 1000].
    let depth_q = ((item.depth.clamp(0.0, 1000.0) / 1000.0) * 0x00ff_ffff as f32) as u64;
    if item.transparent {
        // Transparent last, farthest first.
        (1u64 << 63) | ((0x00ff_ffff - depth_q) << 32) | (item.material & 0xffff_ffff)
    } else {
        // Opaque first, grouped by material then front-to-back.
        ((item.material & 0x0000_ffff) << 48)
            | ((item.mesh & 0x0000_ffff) << 32)
            | (depth_q << 8)
    }
}

pub fn sort_draw_items(items: &mut [DrawItemPlan]) {
    items.sort_by_key(draw_sort_key);
}

/// State changes between consecutive draws (material/mesh switches).
pub fn count_state_changes(items: &[DrawItemPlan]) -> (usize, usize) {
    let mut material_changes = 0;
    let mut mesh_changes = 0;
    for pair in items.windows(2) {
        if pair[0].material != pair[1].material {
            material_changes += 1;
        }
        if pair[0].mesh != pair[1].mesh {
            mesh_changes += 1;
        }
    }
    (material_changes, mesh_changes)
}

/// Overdraw estimate: total shaded pixels / viewport pixels.
pub fn overdraw_estimate(items: &[DrawItemPlan], viewport_px: f32) -> f32 {
    if viewport_px <= 0.0 {
        return 0.0;
    }
    items.iter().map(|i| i.screen_area_px.max(0.0)).sum::<f32>() / viewport_px
}

// ---- LOD (C09) ----

#[derive(Debug, Clone, PartialEq)]
pub struct LodChainPlan {
    /// Screen-height fractions at which to switch to the next LOD,
    /// descending (e.g. [0.5, 0.2, 0.05]).
    pub thresholds: Vec<f32>,
    pub triangle_counts: Vec<u32>,
}

impl LodChainPlan {
    pub fn level_count(&self) -> usize {
        self.triangle_counts.len()
    }
    /// Stateless selection by screen height fraction.
    pub fn select(&self, screen_fraction: f32) -> usize {
        let mut level = 0;
        for threshold in &self.thresholds {
            if screen_fraction < *threshold {
                level += 1;
            } else {
                break;
            }
        }
        level.min(self.triangle_counts.len().saturating_sub(1))
    }
    /// Selection with hysteresis around the current level so LODs
    /// do not flicker at boundaries.
    pub fn select_with_hysteresis(
        &self,
        screen_fraction: f32,
        current: usize,
        hysteresis: f32,
    ) -> usize {
        let target = self.select(screen_fraction);
        if target == current {
            return current;
        }
        if target > current {
            // Moving to coarser: require crossing below threshold - h.
            let threshold = self.thresholds.get(current).copied().unwrap_or(0.0);
            if screen_fraction < threshold * (1.0 - hysteresis.clamp(0.0, 0.9)) {
                target
            } else {
                current
            }
        } else {
            let threshold = self
                .thresholds
                .get(target)
                .copied()
                .unwrap_or(f32::MAX);
            if screen_fraction > threshold * (1.0 + hysteresis.clamp(0.0, 0.9)) {
                target
            } else {
                current
            }
        }
    }
    /// Screen height fraction of a bounding sphere.
    pub fn screen_fraction(
        radius: f32,
        distance: f32,
        fov_y_deg: f32,
    ) -> f32 {
        if distance <= 0.0 {
            return 1.0;
        }
        let half_fov_tan = (fov_y_deg.to_radians() * 0.5).tan().max(1e-6);
        (radius / (distance * half_fov_tan)).clamp(0.0, 2.0)
    }
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.triangle_counts.is_empty() {
            problems.push("LOD chain has no levels".into());
        }
        if self.thresholds.len() + 1 != self.triangle_counts.len() {
            problems.push("threshold count must be levels - 1".into());
        }
        if self.thresholds.windows(2).any(|w| w[0] <= w[1]) {
            problems.push("thresholds must descend".into());
        }
        if self.triangle_counts.windows(2).any(|w| w[0] <= w[1]) {
            problems.push("triangle counts must descend".into());
        }
        problems
    }
}

/// Cross-fade factor between LOD levels near a threshold (0 = keep
/// current, 1 = fully next) for dithered transitions.
pub fn lod_fade_factor(screen_fraction: f32, threshold: f32, band: f32) -> f32 {
    let band = band.max(1e-6);
    ((threshold + band * 0.5 - screen_fraction) / band).clamp(0.0, 1.0)
}

// ---- Text / overlay batching (C18) ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphRectPlan {
    pub id: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasPlacement {
    pub id: u32,
    pub x: u32,
    pub y: u32,
    pub page: u32,
}

/// Shelf-pack glyphs into square atlas pages. Returns placements
/// and page count; glyphs larger than a page get their own page
/// at origin (caller must use a bigger page or SDF fallback).
pub fn pack_glyph_atlas(
    glyphs: &[GlyphRectPlan],
    page_size: u32,
    padding: u32,
) -> (Vec<AtlasPlacement>, u32) {
    let page_size = page_size.max(1);
    // Tallest first packs shelves tighter; id breaks ties.
    let mut sorted: Vec<GlyphRectPlan> = glyphs.to_vec();
    sorted.sort_by(|a, b| b.height.cmp(&a.height).then(a.id.cmp(&b.id)));
    let mut placements = Vec::new();
    let (mut page, mut shelf_y, mut shelf_height, mut cursor_x) = (0u32, 0u32, 0u32, 0u32);
    for glyph in sorted {
        let w = glyph.width + padding;
        let h = glyph.height + padding;
        if w > page_size || h > page_size {
            page += 1;
            placements.push(AtlasPlacement {
                id: glyph.id,
                x: 0,
                y: 0,
                page,
            });
            page += 1;
            shelf_y = 0;
            shelf_height = 0;
            cursor_x = 0;
            continue;
        }
        if cursor_x + w > page_size {
            shelf_y += shelf_height;
            shelf_height = 0;
            cursor_x = 0;
        }
        if shelf_y + h > page_size {
            page += 1;
            shelf_y = 0;
            shelf_height = 0;
            cursor_x = 0;
        }
        placements.push(AtlasPlacement {
            id: glyph.id,
            x: cursor_x,
            y: shelf_y,
            page,
        });
        cursor_x += w;
        shelf_height = shelf_height.max(h);
    }
    let pages = if placements.is_empty() { 0 } else { page + 1 };
    placements.sort_by_key(|p| p.id);
    (placements, pages)
}

/// Atlas occupancy fraction for one page size.
pub fn atlas_occupancy(glyphs: &[GlyphRectPlan], page_size: u32, pages: u32) -> f32 {
    if pages == 0 || page_size == 0 {
        return 0.0;
    }
    let used: u64 = glyphs
        .iter()
        .map(|g| g.width as u64 * g.height as u64)
        .sum();
    used as f32 / (page_size as f32 * page_size as f32 * pages as f32)
}

/// Overlay quad batching: group quads by texture page.
pub fn plan_overlay_batches(placements: &[AtlasPlacement]) -> BTreeMap<u32, usize> {
    let mut batches: BTreeMap<u32, usize> = BTreeMap::new();
    for placement in placements {
        *batches.entry(placement.page).or_default() += 1;
    }
    batches
}

/// SDF text scale: distance range in texels for a font size.
pub fn sdf_distance_range(font_px: f32) -> f32 {
    (font_px / 8.0).clamp(2.0, 16.0)
}

// ---- Frame budget reporting (C19, planning only) ----

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameCostPlan {
    pub draw_calls: u32,
    pub triangles: u64,
    pub overdraw: f32,
    pub texture_bytes: u64,
    pub shadow_map_bytes: u64,
}

impl FrameCostPlan {
    pub fn from_items(items: &[DrawItemPlan], viewport_px: f32) -> FrameCostPlan {
        FrameCostPlan {
            draw_calls: items.len() as u32,
            triangles: items.iter().map(|i| i.triangle_count as u64).sum(),
            overdraw: overdraw_estimate(items, viewport_px),
            texture_bytes: 0,
            shadow_map_bytes: 0,
        }
    }
    /// Budget violations as named strings (no perf claims: these
    /// are counts against caller-supplied budgets).
    pub fn budget_violations(
        &self,
        max_draw_calls: u32,
        max_triangles: u64,
        max_overdraw: f32,
    ) -> Vec<String> {
        let mut out = Vec::new();
        if self.draw_calls > max_draw_calls {
            out.push(format!(
                "draw calls {} exceed budget {}",
                self.draw_calls, max_draw_calls
            ));
        }
        if self.triangles > max_triangles {
            out.push(format!(
                "triangles {} exceed budget {}",
                self.triangles, max_triangles
            ));
        }
        if self.overdraw > max_overdraw {
            out.push(format!(
                "overdraw {:.2} exceeds budget {:.2}",
                self.overdraw, max_overdraw
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(entity: u64, mesh: u64, material: u64, transparent: bool, depth: f32) -> DrawItemPlan {
        DrawItemPlan {
            entity,
            mesh,
            material,
            transparent,
            depth,
            triangle_count: 100,
            screen_area_px: 1000.0,
        }
    }

    #[test]
    fn instancing_groups_opaque_only() {
        let items = vec![
            item(1, 10, 20, false, 5.0),
            item(2, 10, 20, false, 6.0),
            item(3, 10, 20, true, 7.0),
            item(4, 11, 20, false, 5.0),
        ];
        let (batches, individual) = plan_instancing(&items, 2);
        assert_eq!(batches, vec![vec![1, 2]]);
        assert_eq!(individual, vec![3, 4]);
        assert_eq!(draw_call_savings(&items, 2), (4, 3));
    }

    #[test]
    fn sort_opaque_grouped_transparent_last_back_to_front() {
        let mut items = vec![
            item(1, 1, 2, false, 10.0),
            item(2, 1, 1, false, 50.0),
            item(3, 1, 1, true, 5.0),
            item(4, 1, 1, true, 20.0),
        ];
        sort_draw_items(&mut items);
        let order: Vec<u64> = items.iter().map(|i| i.entity).collect();
        assert_eq!(order, vec![2, 1, 4, 3]);
        let (material_changes, _) = count_state_changes(&items);
        assert_eq!(material_changes, 2);
    }

    #[test]
    fn overdraw_and_budget() {
        let items = vec![item(1, 1, 1, false, 1.0), item(2, 1, 1, false, 1.0)];
        assert!((overdraw_estimate(&items, 1000.0) - 2.0).abs() < 1e-6);
        let cost = FrameCostPlan::from_items(&items, 1000.0);
        assert_eq!(cost.triangles, 200);
        assert_eq!(cost.budget_violations(1, 1000, 3.0).len(), 1);
        assert!(cost.budget_violations(10, 1000, 3.0).is_empty());
    }

    #[test]
    fn lod_selection_and_hysteresis() {
        let chain = LodChainPlan {
            thresholds: vec![0.5, 0.2, 0.05],
            triangle_counts: vec![10000, 4000, 1000, 200],
        };
        assert!(chain.validate().is_empty());
        assert_eq!(chain.select(0.9), 0);
        assert_eq!(chain.select(0.3), 1);
        assert_eq!(chain.select(0.01), 3);
        // Just below threshold with hysteresis: stays.
        assert_eq!(chain.select_with_hysteresis(0.49, 0, 0.1), 0);
        assert_eq!(chain.select_with_hysteresis(0.4, 0, 0.1), 1);
        assert!(LodChainPlan::screen_fraction(1.0, 2.0, 60.0) > 0.5);
    }

    #[test]
    fn lod_fade_band() {
        assert_eq!(lod_fade_factor(0.6, 0.5, 0.1), 0.0);
        assert_eq!(lod_fade_factor(0.4, 0.5, 0.1), 1.0);
        assert!((lod_fade_factor(0.5, 0.5, 0.1) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn glyph_atlas_packing() {
        let glyphs: Vec<GlyphRectPlan> = (0..20)
            .map(|id| GlyphRectPlan {
                id,
                width: 16,
                height: 16,
            })
            .collect();
        let (placements, pages) = pack_glyph_atlas(&glyphs, 64, 1);
        assert_eq!(placements.len(), 20);
        // 3 per shelf (17px each), 3 shelves per page => 9/page.
        assert_eq!(pages, 3);
        let occupancy = atlas_occupancy(&glyphs, 64, pages);
        assert!(occupancy > 0.0 && occupancy < 1.0);
        let batches = plan_overlay_batches(&placements);
        assert_eq!(batches.values().sum::<usize>(), 20);
    }

    #[test]
    fn sdf_range_clamped() {
        assert_eq!(sdf_distance_range(8.0), 2.0);
        assert_eq!(sdf_distance_range(64.0), 8.0);
        assert_eq!(sdf_distance_range(1000.0), 16.0);
    }
}
