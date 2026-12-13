//! Culling, spatial indexing, LOD, and streaming/activation
//! decisions (Plan 2 WS17: RM-1806, RM-1808, RM-1809, RM-1836;
//! Plan 3 cells C09/C19 x D12/D13/D21/D33).
//!
//! Pure geometry/decision logic over plain arrays — no wgpu types,
//! so it is unit-testable headless and reusable by the editor and
//! web runtime. Phase A: not yet wired into `lib.rs`.

use std::collections::HashMap;

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb {
            min: [
                min[0].min(max[0]),
                min[1].min(max[1]),
                min[2].min(max[2]),
            ],
            max: [
                min[0].max(max[0]),
                min[1].max(max[1]),
                min[2].max(max[2]),
            ],
        }
    }
    pub fn center(&self) -> Vec3 {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
            (self.min[2] + self.max[2]) * 0.5,
        ]
    }
    pub fn extents(&self) -> Vec3 {
        [
            (self.max[0] - self.min[0]) * 0.5,
            (self.max[1] - self.min[1]) * 0.5,
            (self.max[2] - self.min[2]) * 0.5,
        ]
    }
    pub fn union(&self, other: &Aabb) -> Aabb {
        Aabb {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }
    pub fn surface_area(&self) -> f32 {
        let e = self.extents();
        8.0 * (e[0] * e[1] + e[1] * e[2] + e[2] * e[0])
    }
    pub fn contains_point(&self, p: Vec3) -> bool {
        (0..3).all(|i| p[i] >= self.min[i] && p[i] <= self.max[i])
    }
    pub fn intersects(&self, other: &Aabb) -> bool {
        (0..3).all(|i| self.min[i] <= other.max[i] && other.min[i] <= self.max[i])
    }
}

/// Plane: normal . x + d >= 0 is the inside half-space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub d: f32,
}

impl Plane {
    pub fn from_point_normal(point: Vec3, normal: Vec3) -> Plane {
        let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2])
            .sqrt()
            .max(1e-9);
        let n = [normal[0] / len, normal[1] / len, normal[2] / len];
        Plane {
            normal: n,
            d: -(n[0] * point[0] + n[1] * point[1] + n[2] * point[2]),
        }
    }
    pub fn distance(&self, p: Vec3) -> f32 {
        self.normal[0] * p[0] + self.normal[1] * p[1] + self.normal[2] * p[2] + self.d
    }
}

/// Six-plane view frustum (left, right, bottom, top, near, far).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Outside,
    Intersecting,
    Inside,
}

impl Frustum {
    /// Extract planes from a column-major view-projection matrix
    /// (Gribb-Hartmann), matching wgpu clip space (z in [0, 1]).
    pub fn from_view_projection(m: &[[f32; 4]; 4]) -> Frustum {
        // Rows of the matrix.
        let row = |i: usize| [m[0][i], m[1][i], m[2][i], m[3][i]];
        let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
        let combine = |a: [f32; 4], b: [f32; 4], sign: f32| {
            let n = [a[0] + sign * b[0], a[1] + sign * b[1], a[2] + sign * b[2]];
            let d = a[3] + sign * b[3];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
            Plane {
                normal: [n[0] / len, n[1] / len, n[2] / len],
                d: d / len,
            }
        };
        Frustum {
            planes: [
                combine(r3, r0, 1.0),  // left
                combine(r3, r0, -1.0), // right
                combine(r3, r1, 1.0),  // bottom
                combine(r3, r1, -1.0), // top
                // wgpu/D3D clip z in [0,1]: near plane is r2 alone.
                combine(r2, [0.0; 4], 0.0),
                combine(r3, r2, -1.0), // far
            ],
        }
    }

    pub fn classify_aabb(&self, aabb: &Aabb) -> Visibility {
        let center = aabb.center();
        let extents = aabb.extents();
        let mut result = Visibility::Inside;
        for plane in &self.planes {
            let dist = plane.distance(center);
            let radius = extents[0] * plane.normal[0].abs()
                + extents[1] * plane.normal[1].abs()
                + extents[2] * plane.normal[2].abs();
            if dist < -radius {
                return Visibility::Outside;
            }
            if dist < radius {
                result = Visibility::Intersecting;
            }
        }
        result
    }

    pub fn classify_sphere(&self, center: Vec3, radius: f32) -> Visibility {
        let mut result = Visibility::Inside;
        for plane in &self.planes {
            let dist = plane.distance(center);
            if dist < -radius {
                return Visibility::Outside;
            }
            if dist < radius {
                result = Visibility::Intersecting;
            }
        }
        result
    }
}

/// One cullable scene item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CullItem {
    pub id: u32,
    pub aabb: Aabb,
    /// Distance-cull ceiling; `f32::INFINITY` = never distance-culled.
    pub max_distance: f32,
    pub layer_mask: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CullReport {
    pub visible: Vec<u32>,
    pub frustum_culled: usize,
    pub distance_culled: usize,
    pub layer_culled: usize,
}

/// RM-1806: frustum + distance + layer culling in one pass.
pub fn cull_items(
    items: &[CullItem],
    frustum: &Frustum,
    camera_pos: Vec3,
    active_layers: u32,
) -> CullReport {
    let mut report = CullReport::default();
    for item in items {
        if item.layer_mask & active_layers == 0 {
            report.layer_culled += 1;
            continue;
        }
        let c = item.aabb.center();
        let dist2 = (0..3).map(|i| (c[i] - camera_pos[i]).powi(2)).sum::<f32>();
        if dist2 > item.max_distance * item.max_distance {
            report.distance_culled += 1;
            continue;
        }
        if frustum.classify_aabb(&item.aabb) == Visibility::Outside {
            report.frustum_culled += 1;
            continue;
        }
        report.visible.push(item.id);
    }
    report
}

/// RM-1806/RM-1836: uniform-grid spatial index for large scenes —
/// frustum/region queries touch only overlapped cells, and editor
/// selection queries stay sub-linear in hierarchy size.
#[derive(Debug, Clone)]
pub struct SpatialGrid {
    cell_size: f32,
    cells: HashMap<(i32, i32, i32), Vec<u32>>,
    bounds: HashMap<u32, Aabb>,
}

impl SpatialGrid {
    pub fn new(cell_size: f32) -> Self {
        SpatialGrid {
            cell_size: if cell_size > 0.0 { cell_size } else { 1.0 },
            cells: HashMap::new(),
            bounds: HashMap::new(),
        }
    }
    fn cell_of(&self, p: Vec3) -> (i32, i32, i32) {
        (
            (p[0] / self.cell_size).floor() as i32,
            (p[1] / self.cell_size).floor() as i32,
            (p[2] / self.cell_size).floor() as i32,
        )
    }
    pub fn insert(&mut self, id: u32, aabb: Aabb) {
        self.remove(id);
        let lo = self.cell_of(aabb.min);
        let hi = self.cell_of(aabb.max);
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    self.cells.entry((x, y, z)).or_default().push(id);
                }
            }
        }
        self.bounds.insert(id, aabb);
    }
    pub fn remove(&mut self, id: u32) -> bool {
        let Some(aabb) = self.bounds.remove(&id) else {
            return false;
        };
        let lo = self.cell_of(aabb.min);
        let hi = self.cell_of(aabb.max);
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(bucket) = self.cells.get_mut(&(x, y, z)) {
                        bucket.retain(|&b| b != id);
                    }
                }
            }
        }
        true
    }
    /// Ids whose AABB intersects `region`, sorted (deterministic).
    pub fn query_region(&self, region: &Aabb) -> Vec<u32> {
        let lo = self.cell_of(region.min);
        let hi = self.cell_of(region.max);
        let mut found: Vec<u32> = Vec::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(bucket) = self.cells.get(&(x, y, z)) {
                        for &id in bucket {
                            if let Some(b) = self.bounds.get(&id) {
                                if b.intersects(region) && !found.contains(&id) {
                                    found.push(id);
                                }
                            }
                        }
                    }
                }
            }
        }
        found.sort_unstable();
        found
    }
    /// Ids within `radius` of `center` (streaming/activation, RM-1809).
    pub fn query_radius(&self, center: Vec3, radius: f32) -> Vec<u32> {
        let region = Aabb::new(
            [center[0] - radius, center[1] - radius, center[2] - radius],
            [center[0] + radius, center[1] + radius, center[2] + radius],
        );
        self.query_region(&region)
            .into_iter()
            .filter(|id| {
                let c = self.bounds[id].center();
                (0..3).map(|i| (c[i] - center[i]).powi(2)).sum::<f32>() <= radius * radius
            })
            .collect()
    }
    pub fn len(&self) -> usize {
        self.bounds.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bounds.is_empty()
    }
}

/// RM-1836: BVH over AABBs for ray/selection queries in large
/// hierarchies. Median-split build, deterministic.
#[derive(Debug, Clone)]
pub struct Bvh {
    nodes: Vec<BvhNode>,
    items: Vec<(u32, Aabb)>,
}

#[derive(Debug, Clone)]
struct BvhNode {
    bounds: Aabb,
    /// Leaf: item range; interior: left child index (right = left+1
    /// is not guaranteed; store both).
    kind: BvhKind,
}

#[derive(Debug, Clone, Copy)]
enum BvhKind {
    Leaf { start: usize, count: usize },
    Interior { left: usize, right: usize },
}

impl Bvh {
    pub fn build(mut items: Vec<(u32, Aabb)>) -> Bvh {
        let mut nodes = Vec::new();
        if !items.is_empty() {
            let n = items.len();
            build_node(&mut items, 0, n, &mut nodes);
        }
        Bvh { nodes, items }
    }
    /// Ids whose AABB the ray (origin, normalized dir, max dist)
    /// intersects, sorted by entry distance.
    pub fn ray_query(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Vec<(u32, f32)> {
        let mut hits = Vec::new();
        if !self.nodes.is_empty() {
            self.ray_node(0, origin, dir, max_dist, &mut hits);
        }
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        hits
    }
    fn ray_node(
        &self,
        node_idx: usize,
        origin: Vec3,
        dir: Vec3,
        max_dist: f32,
        hits: &mut Vec<(u32, f32)>,
    ) {
        let node = &self.nodes[node_idx];
        if ray_aabb(origin, dir, &node.bounds).is_none_or(|t| t > max_dist) {
            return;
        }
        match node.kind {
            BvhKind::Leaf { start, count } => {
                for (id, aabb) in &self.items[start..start + count] {
                    if let Some(t) = ray_aabb(origin, dir, aabb) {
                        if t <= max_dist {
                            hits.push((*id, t));
                        }
                    }
                }
            }
            BvhKind::Interior { left, right } => {
                self.ray_node(left, origin, dir, max_dist, hits);
                self.ray_node(right, origin, dir, max_dist, hits);
            }
        }
    }
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

fn build_node(
    items: &mut [(u32, Aabb)],
    start: usize,
    end: usize,
    nodes: &mut Vec<BvhNode>,
) -> usize {
    let mut bounds = items[start].1;
    for (_, a) in &items[start + 1..end] {
        bounds = bounds.union(a);
    }
    let idx = nodes.len();
    nodes.push(BvhNode {
        bounds,
        kind: BvhKind::Leaf {
            start,
            count: end - start,
        },
    });
    if end - start <= 4 {
        return idx;
    }
    let extents = bounds.extents();
    let axis = (0..3)
        .max_by(|&a, &b| extents[a].total_cmp(&extents[b]))
        .unwrap_or(0);
    items[start..end].sort_by(|a, b| {
        a.1.center()[axis]
            .total_cmp(&b.1.center()[axis])
            .then(a.0.cmp(&b.0))
    });
    let mid = start + (end - start) / 2;
    let left = build_node(items, start, mid, nodes);
    let right = build_node(items, mid, end, nodes);
    nodes[idx].kind = BvhKind::Interior { left, right };
    idx
}

/// Slab ray/AABB test; returns entry distance (>= 0) if hit.
pub fn ray_aabb(origin: Vec3, dir: Vec3, aabb: &Aabb) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        if dir[i].abs() < 1e-9 {
            if origin[i] < aabb.min[i] || origin[i] > aabb.max[i] {
                return None;
            }
        } else {
            let inv = 1.0 / dir[i];
            let mut t0 = (aabb.min[i] - origin[i]) * inv;
            let mut t1 = (aabb.max[i] - origin[i]) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            tmin = tmin.max(t0);
            tmax = tmax.min(t1);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// RM-1808: LOD selection by screen-space size with hysteresis,
/// plus animation LOD (update-rate reduction with distance).
#[derive(Debug, Clone, PartialEq)]
pub struct LodChain {
    /// Screen-height fractions at which each LOD takes over,
    /// descending: lod 0 while fraction >= thresholds[0], etc.
    /// `thresholds.len() + 1` levels; last level may be culled.
    pub thresholds: Vec<f32>,
    pub hysteresis: f32,
}

impl LodChain {
    pub fn standard() -> Self {
        LodChain {
            thresholds: vec![0.25, 0.08, 0.02],
            hysteresis: 0.15,
        }
    }
    pub fn level_count(&self) -> usize {
        self.thresholds.len() + 1
    }
    /// Screen-height fraction of an object: size / (2*d*tan(fov/2)).
    pub fn screen_fraction(object_size: f32, distance: f32, fov_y_rad: f32) -> f32 {
        let d = distance.max(0.01);
        object_size / (2.0 * d * (fov_y_rad * 0.5).tan().max(1e-6))
    }
    pub fn select(&self, screen_fraction: f32, current: Option<usize>) -> usize {
        let mut level = self.thresholds.len();
        for (i, &t) in self.thresholds.iter().enumerate() {
            if screen_fraction >= t {
                level = i;
                break;
            }
        }
        if let Some(cur) = current {
            // Hysteresis: only switch when clearly past the boundary.
            if level > cur {
                let boundary = self.thresholds[cur];
                if screen_fraction >= boundary * (1.0 - self.hysteresis) {
                    return cur;
                }
            } else if level < cur && cur > 0 {
                let boundary = self.thresholds[cur - 1];
                if screen_fraction < boundary * (1.0 + self.hysteresis) {
                    return cur;
                }
            }
        }
        level
    }
}

/// Animation LOD: how often a distant character re-evaluates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimLod {
    Full,
    Half,
    Quarter,
    Frozen,
}

impl AnimLod {
    pub fn from_screen_fraction(fraction: f32) -> AnimLod {
        if fraction >= 0.08 {
            AnimLod::Full
        } else if fraction >= 0.02 {
            AnimLod::Half
        } else if fraction >= 0.005 {
            AnimLod::Quarter
        } else {
            AnimLod::Frozen
        }
    }
    /// Evaluate on frames where `frame % stride == phase`.
    pub fn stride(&self) -> u64 {
        match self {
            AnimLod::Full => 1,
            AnimLod::Half => 2,
            AnimLod::Quarter => 4,
            AnimLod::Frozen => u64::MAX,
        }
    }
    pub fn should_evaluate(&self, frame: u64, phase: u64) -> bool {
        match self {
            AnimLod::Frozen => false,
            _ => frame % self.stride() == phase % self.stride(),
        }
    }
}

/// RM-1809: streaming / activation ranges with hysteresis bands so
/// assets do not thrash at the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Unloaded,
    Loading,
    Active,
    Unloading,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StreamingRange {
    pub load_radius: f32,
    pub unload_radius: f32,
    pub state: Activation,
}

impl StreamingRange {
    pub fn new(load_radius: f32, unload_radius: f32) -> Self {
        StreamingRange {
            load_radius,
            unload_radius: unload_radius.max(load_radius),
            state: Activation::Unloaded,
        }
    }
    /// Advance state given viewer distance; returns the new state.
    pub fn update(&mut self, distance: f32) -> Activation {
        self.state = match self.state {
            Activation::Unloaded if distance <= self.load_radius => Activation::Loading,
            Activation::Loading => Activation::Active,
            Activation::Active if distance > self.unload_radius => Activation::Unloading,
            Activation::Unloading => Activation::Unloaded,
            s => s,
        };
        self.state
    }
}

/// Streaming budget planner: from candidate cells sorted by
/// distance, pick loads that fit the per-frame byte budget.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamCandidate {
    pub id: String,
    pub distance: f32,
    pub bytes: u64,
}

pub fn plan_stream_loads(
    mut candidates: Vec<StreamCandidate>,
    byte_budget_per_frame: u64,
) -> Vec<String> {
    candidates.sort_by(|a, b| a.distance.total_cmp(&b.distance).then(a.id.cmp(&b.id)));
    let mut plan = Vec::new();
    let mut used = 0u64;
    for c in candidates {
        if used + c.bytes <= byte_budget_per_frame || plan.is_empty() {
            used += c.bytes;
            plan.push(c.id);
            if used >= byte_budget_per_frame {
                break;
            }
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_frustum() -> Frustum {
        // Identity VP: clip cube [-1,1]x[-1,1]x[0,1].
        let m = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        Frustum::from_view_projection(&m)
    }

    #[test]
    fn frustum_classification() {
        let f = identity_frustum();
        let inside = Aabb::new([-0.5, -0.5, 0.2], [0.5, 0.5, 0.8]);
        assert_eq!(f.classify_aabb(&inside), Visibility::Inside);
        let outside = Aabb::new([5.0, 0.0, 0.5], [6.0, 1.0, 0.6]);
        assert_eq!(f.classify_aabb(&outside), Visibility::Outside);
        let straddle = Aabb::new([0.9, 0.0, 0.5], [1.5, 0.5, 0.6]);
        assert_eq!(f.classify_aabb(&straddle), Visibility::Intersecting);
        assert_eq!(
            f.classify_sphere([0.0, 0.0, 0.5], 0.1),
            Visibility::Inside
        );
    }

    #[test]
    fn cull_report_counts_each_reason() {
        let f = identity_frustum();
        let items = vec![
            CullItem {
                id: 1,
                aabb: Aabb::new([-0.5, -0.5, 0.2], [0.5, 0.5, 0.8]),
                max_distance: 100.0,
                layer_mask: 1,
            },
            CullItem {
                id: 2,
                aabb: Aabb::new([5.0, 0.0, 0.5], [6.0, 1.0, 0.6]),
                max_distance: 100.0,
                layer_mask: 1,
            },
            CullItem {
                id: 3,
                aabb: Aabb::new([-0.5, -0.5, 0.2], [0.5, 0.5, 0.8]),
                max_distance: 0.1,
                layer_mask: 1,
            },
            CullItem {
                id: 4,
                aabb: Aabb::new([-0.5, -0.5, 0.2], [0.5, 0.5, 0.8]),
                max_distance: 100.0,
                layer_mask: 2,
            },
        ];
        let report = cull_items(&items, &f, [0.0, 0.0, 0.0], 1);
        assert_eq!(report.visible, vec![1]);
        assert_eq!(report.frustum_culled, 1);
        assert_eq!(report.distance_culled, 1);
        assert_eq!(report.layer_culled, 1);
    }

    #[test]
    fn spatial_grid_queries() {
        let mut grid = SpatialGrid::new(10.0);
        grid.insert(1, Aabb::new([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]));
        grid.insert(2, Aabb::new([100.0, 0.0, 0.0], [102.0, 2.0, 2.0]));
        grid.insert(3, Aabb::new([5.0, 0.0, 0.0], [7.0, 2.0, 2.0]));
        assert_eq!(
            grid.query_region(&Aabb::new([-1.0, -1.0, -1.0], [10.0, 10.0, 10.0])),
            vec![1, 3]
        );
        assert_eq!(grid.query_radius([1.0, 1.0, 1.0], 6.0), vec![1, 3]);
        assert!(grid.remove(1));
        assert_eq!(grid.len(), 2);
    }

    #[test]
    fn bvh_ray_query_sorted_by_distance() {
        let items: Vec<(u32, Aabb)> = (0..20)
            .map(|i| {
                let x = i as f32 * 5.0;
                (i, Aabb::new([x, -1.0, -1.0], [x + 1.0, 1.0, 1.0]))
            })
            .collect();
        let bvh = Bvh::build(items);
        let hits = bvh.ray_query([-10.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1000.0);
        assert_eq!(hits.len(), 20);
        assert_eq!(hits[0].0, 0);
        assert!(hits.windows(2).all(|w| w[0].1 <= w[1].1));
        assert!(bvh
            .ray_query([-10.0, 50.0, 0.0], [1.0, 0.0, 0.0], 1000.0)
            .is_empty());
    }

    #[test]
    fn lod_selection_with_hysteresis() {
        let chain = LodChain::standard();
        assert_eq!(chain.select(0.5, None), 0);
        assert_eq!(chain.select(0.1, None), 1);
        assert_eq!(chain.select(0.001, None), 3);
        // Just below the 0.25 boundary: hysteresis holds LOD 0.
        assert_eq!(chain.select(0.24, Some(0)), 0);
        assert_eq!(chain.select(0.1, Some(0)), 1);
        let frac = LodChain::screen_fraction(2.0, 10.0, 1.0);
        assert!(frac > 0.1 && frac < 0.3);
    }

    #[test]
    fn anim_lod_and_streaming() {
        assert_eq!(AnimLod::from_screen_fraction(0.5), AnimLod::Full);
        assert_eq!(AnimLod::from_screen_fraction(0.001), AnimLod::Frozen);
        assert!(AnimLod::Half.should_evaluate(4, 0));
        assert!(!AnimLod::Half.should_evaluate(5, 0));
        let mut range = StreamingRange::new(50.0, 70.0);
        assert_eq!(range.update(100.0), Activation::Unloaded);
        assert_eq!(range.update(40.0), Activation::Loading);
        assert_eq!(range.update(60.0), Activation::Active);
        assert_eq!(range.update(60.0), Activation::Active); // hysteresis band
        assert_eq!(range.update(80.0), Activation::Unloading);
        let plan = plan_stream_loads(
            vec![
                StreamCandidate {
                    id: "far".into(),
                    distance: 90.0,
                    bytes: 10,
                },
                StreamCandidate {
                    id: "near".into(),
                    distance: 5.0,
                    bytes: 10,
                },
            ],
            10,
        );
        assert_eq!(plan, vec!["near".to_string()]);
    }
}
