//! Ray intersection and BVH planning (Plan 3 C09 RM-4401..4450,
//! picking/verification parts of C20 RM-4951..5000).
//!
//! Pure CPU: ray-AABB slab test, Moller-Trumbore ray-triangle,
//! median-split BVH over AABBs with nearest/any-hit traversal, and
//! occlusion sampling. Phase A: not wired into `lib.rs`.

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayPlan {
    pub origin: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
}

impl RayPlan {
    pub fn new(origin: Vec3, direction: Vec3) -> RayPlan {
        let len = dot(direction, direction).sqrt();
        let direction = if len > f32::EPSILON {
            scale(direction, 1.0 / len)
        } else {
            [0.0, 0.0, -1.0]
        };
        RayPlan {
            origin,
            direction,
            max_distance: f32::INFINITY,
        }
    }
    pub fn at(&self, t: f32) -> Vec3 {
        add(self.origin, scale(self.direction, t))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AabbPlan {
    pub min: Vec3,
    pub max: Vec3,
}

impl AabbPlan {
    pub fn new(min: Vec3, max: Vec3) -> AabbPlan {
        AabbPlan {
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
    pub fn from_points(points: &[Vec3]) -> Option<AabbPlan> {
        let first = *points.first()?;
        let mut bounds = AabbPlan {
            min: first,
            max: first,
        };
        for p in points {
            bounds = bounds.union_point(*p);
        }
        Some(bounds)
    }
    pub fn union(&self, other: &AabbPlan) -> AabbPlan {
        AabbPlan {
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
    pub fn union_point(&self, p: Vec3) -> AabbPlan {
        self.union(&AabbPlan { min: p, max: p })
    }
    pub fn center(&self) -> Vec3 {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
            (self.min[2] + self.max[2]) * 0.5,
        ]
    }
    pub fn extents(&self) -> Vec3 {
        sub(self.max, self.min)
    }
    pub fn surface_area(&self) -> f32 {
        let e = self.extents();
        2.0 * (e[0] * e[1] + e[1] * e[2] + e[2] * e[0])
    }
    pub fn contains(&self, p: Vec3) -> bool {
        (0..3).all(|i| p[i] >= self.min[i] && p[i] <= self.max[i])
    }
    pub fn expanded(&self, margin: f32) -> AabbPlan {
        AabbPlan {
            min: sub(self.min, [margin; 3]),
            max: add(self.max, [margin; 3]),
        }
    }
}

/// Slab test. Returns (t_enter, t_exit) when the ray overlaps the
/// box within [0, max_distance]; t_enter is 0 when origin is inside.
pub fn ray_aabb(ray: &RayPlan, bounds: &AabbPlan) -> Option<(f32, f32)> {
    let mut t_min = 0.0f32;
    let mut t_max = ray.max_distance;
    for axis in 0..3 {
        let dir = ray.direction[axis];
        if dir.abs() <= f32::EPSILON {
            if ray.origin[axis] < bounds.min[axis] || ray.origin[axis] > bounds.max[axis] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir;
        let mut t0 = (bounds.min[axis] - ray.origin[axis]) * inv;
        let mut t1 = (bounds.max[axis] - ray.origin[axis]) * inv;
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        t_min = t_min.max(t0);
        t_max = t_max.min(t1);
        if t_min > t_max {
            return None;
        }
    }
    Some((t_min, t_max))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangleHit {
    pub t: f32,
    pub barycentric: [f32; 3],
    pub front_face: bool,
}

/// Moller-Trumbore. `cull_backface` rejects hits from behind.
pub fn ray_triangle(
    ray: &RayPlan,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    cull_backface: bool,
) -> Option<TriangleHit> {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let p = cross(ray.direction, e2);
    let det = dot(e1, p);
    if cull_backface {
        if det <= f32::EPSILON {
            return None;
        }
    } else if det.abs() <= f32::EPSILON {
        return None;
    }
    let inv_det = 1.0 / det;
    let tv = sub(ray.origin, a);
    let u = dot(tv, p) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(tv, e1);
    let v = dot(ray.direction, q) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, q) * inv_det;
    if t < 0.0 || t > ray.max_distance {
        return None;
    }
    Some(TriangleHit {
        t,
        barycentric: [1.0 - u - v, u, v],
        front_face: det > 0.0,
    })
}

/// Ray-sphere: nearest positive t.
pub fn ray_sphere(ray: &RayPlan, center: Vec3, radius: f32) -> Option<f32> {
    let oc = sub(ray.origin, center);
    let b = dot(oc, ray.direction);
    let c = dot(oc, oc) - radius * radius;
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    for t in [-b - root, -b + root] {
        if t >= 0.0 && t <= ray.max_distance {
            return Some(t);
        }
    }
    None
}

/// Ray-plane (infinite), plane given by point + normal.
pub fn ray_plane(ray: &RayPlan, point: Vec3, normal: Vec3) -> Option<f32> {
    let denom = dot(normal, ray.direction);
    if denom.abs() <= f32::EPSILON {
        return None;
    }
    let t = dot(normal, sub(point, ray.origin)) / denom;
    if t >= 0.0 && t <= ray.max_distance {
        Some(t)
    } else {
        None
    }
}

// ---- BVH ----

#[derive(Debug, Clone)]
enum BvhNode {
    Leaf {
        bounds: AabbPlan,
        items: Vec<u32>,
    },
    Internal {
        bounds: AabbPlan,
        left: Box<BvhNode>,
        right: Box<BvhNode>,
    },
}

impl BvhNode {
    fn bounds(&self) -> &AabbPlan {
        match self {
            BvhNode::Leaf { bounds, .. } => bounds,
            BvhNode::Internal { bounds, .. } => bounds,
        }
    }
}

/// Median-split BVH over item AABBs. Item ids are caller indices.
#[derive(Debug, Clone)]
pub struct BvhPlan {
    root: Option<BvhNode>,
    item_bounds: Vec<AabbPlan>,
    pub leaf_size: usize,
}

impl BvhPlan {
    pub fn build(item_bounds: Vec<AabbPlan>, leaf_size: usize) -> BvhPlan {
        let leaf_size = leaf_size.max(1);
        let mut ids: Vec<u32> = (0..item_bounds.len() as u32).collect();
        let root = if ids.is_empty() {
            None
        } else {
            Some(Self::build_node(&item_bounds, &mut ids, leaf_size))
        };
        BvhPlan {
            root,
            item_bounds,
            leaf_size,
        }
    }

    fn build_node(bounds: &[AabbPlan], ids: &mut [u32], leaf_size: usize) -> BvhNode {
        let mut node_bounds = bounds[ids[0] as usize];
        let mut centroid_bounds = AabbPlan {
            min: node_bounds.center(),
            max: node_bounds.center(),
        };
        for id in ids.iter() {
            node_bounds = node_bounds.union(&bounds[*id as usize]);
            centroid_bounds = centroid_bounds.union_point(bounds[*id as usize].center());
        }
        if ids.len() <= leaf_size {
            return BvhNode::Leaf {
                bounds: node_bounds,
                items: ids.to_vec(),
            };
        }
        let extents = centroid_bounds.extents();
        let axis = if extents[0] >= extents[1] && extents[0] >= extents[2] {
            0
        } else if extents[1] >= extents[2] {
            1
        } else {
            2
        };
        if extents[axis] <= f32::EPSILON {
            return BvhNode::Leaf {
                bounds: node_bounds,
                items: ids.to_vec(),
            };
        }
        ids.sort_by(|a, b| {
            bounds[*a as usize].center()[axis]
                .partial_cmp(&bounds[*b as usize].center()[axis])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.cmp(b))
        });
        let mid = ids.len() / 2;
        let (left_ids, right_ids) = ids.split_at_mut(mid);
        BvhNode::Internal {
            bounds: node_bounds,
            left: Box::new(Self::build_node(bounds, left_ids, leaf_size)),
            right: Box::new(Self::build_node(bounds, right_ids, leaf_size)),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }
    pub fn item_count(&self) -> usize {
        self.item_bounds.len()
    }
    pub fn depth(&self) -> usize {
        fn depth(node: &BvhNode) -> usize {
            match node {
                BvhNode::Leaf { .. } => 1,
                BvhNode::Internal { left, right, .. } => {
                    1 + depth(left).max(depth(right))
                }
            }
        }
        self.root.as_ref().map(depth).unwrap_or(0)
    }
    /// SAH-style cost estimate: sum of node areas / root area.
    pub fn traversal_cost(&self) -> f32 {
        fn sum_area(node: &BvhNode) -> f32 {
            match node {
                BvhNode::Leaf { bounds, items } => {
                    bounds.surface_area() * items.len() as f32
                }
                BvhNode::Internal {
                    bounds,
                    left,
                    right,
                } => bounds.surface_area() + sum_area(left) + sum_area(right),
            }
        }
        match &self.root {
            None => 0.0,
            Some(root) => {
                let root_area = root.bounds().surface_area().max(1e-6);
                sum_area(root) / root_area
            }
        }
    }

    /// All items whose AABB the ray hits, sorted by entry distance.
    pub fn query_ray(&self, ray: &RayPlan) -> Vec<(u32, f32)> {
        let mut hits = Vec::new();
        if let Some(root) = &self.root {
            Self::query_node(root, ray, &self.item_bounds, &mut hits);
        }
        hits.sort_by(|a, b| {
            a.1.partial_cmp(&b.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.0.cmp(&b.0))
        });
        hits
    }

    fn query_node(
        node: &BvhNode,
        ray: &RayPlan,
        item_bounds: &[AabbPlan],
        hits: &mut Vec<(u32, f32)>,
    ) {
        if ray_aabb(ray, node.bounds()).is_none() {
            return;
        }
        match node {
            BvhNode::Leaf { items, .. } => {
                for item in items {
                    if let Some((t, _)) = ray_aabb(ray, &item_bounds[*item as usize]) {
                        hits.push((*item, t));
                    }
                }
            }
            BvhNode::Internal { left, right, .. } => {
                Self::query_node(left, ray, item_bounds, hits);
                Self::query_node(right, ray, item_bounds, hits);
            }
        }
    }

    pub fn nearest(&self, ray: &RayPlan) -> Option<(u32, f32)> {
        self.query_ray(ray).into_iter().next()
    }
    /// Any-hit query (shadow rays): stops conceptually at first hit;
    /// implemented via nearest for simplicity and determinism.
    pub fn occluded(&self, ray: &RayPlan) -> bool {
        self.nearest(ray).is_some()
    }
    /// Items overlapping a query box (broadphase pairs / selection).
    pub fn query_box(&self, query: &AabbPlan) -> Vec<u32> {
        let mut out = Vec::new();
        for (i, bounds) in self.item_bounds.iter().enumerate() {
            let overlaps = (0..3).all(|axis| {
                bounds.min[axis] <= query.max[axis] && bounds.max[axis] >= query.min[axis]
            });
            if overlaps {
                out.push(i as u32);
            }
        }
        out
    }
}

/// Fraction of sample directions occluded from a point (ambient
/// occlusion estimate). Directions are caller-provided (e.g. a
/// deterministic hemisphere set).
pub fn occlusion_fraction(
    bvh: &BvhPlan,
    point: Vec3,
    directions: &[Vec3],
    max_distance: f32,
) -> f32 {
    if directions.is_empty() {
        return 0.0;
    }
    let mut blocked = 0usize;
    for dir in directions {
        let mut ray = RayPlan::new(point, *dir);
        ray.max_distance = max_distance;
        if bvh.occluded(&ray) {
            blocked += 1;
        }
    }
    blocked as f32 / directions.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_at(x: f32) -> AabbPlan {
        AabbPlan::new([x, -0.5, -0.5], [x + 1.0, 0.5, 0.5])
    }

    #[test]
    fn ray_aabb_hit_miss_inside() {
        let ray = RayPlan::new([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(ray_aabb(&ray, &box_at(2.0)), Some((2.0, 3.0)));
        assert!(ray_aabb(&ray, &box_at(-3.0)).is_none());
        let inside = RayPlan::new([2.5, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(ray_aabb(&inside, &box_at(2.0)).unwrap().0, 0.0);
        let parallel_miss = RayPlan::new([0.0, 5.0, 0.0], [1.0, 0.0, 0.0]);
        assert!(ray_aabb(&parallel_miss, &box_at(2.0)).is_none());
    }

    #[test]
    fn ray_triangle_barycentric() {
        let ray = RayPlan::new([0.25, 0.25, 1.0], [0.0, 0.0, -1.0]);
        let hit = ray_triangle(
            &ray,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            true,
        )
        .unwrap();
        assert!((hit.t - 1.0).abs() < 1e-6);
        assert!((hit.barycentric[0] - 0.5).abs() < 1e-6);
        assert!(hit.front_face);
        let behind = RayPlan::new([0.25, 0.25, -1.0], [0.0, 0.0, 1.0]);
        assert!(ray_triangle(
            &behind,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            true
        )
        .is_none());
    }

    #[test]
    fn ray_sphere_and_plane() {
        let ray = RayPlan::new([0.0, 0.0, 5.0], [0.0, 0.0, -1.0]);
        assert_eq!(ray_sphere(&ray, [0.0; 3], 1.0), Some(4.0));
        assert_eq!(ray_plane(&ray, [0.0; 3], [0.0, 0.0, 1.0]), Some(5.0));
        assert!(ray_sphere(&ray, [5.0, 0.0, 0.0], 1.0).is_none());
    }

    #[test]
    fn bvh_nearest_and_ordering() {
        let bounds: Vec<AabbPlan> = (0..16).map(|i| box_at(i as f32 * 2.0)).collect();
        let bvh = BvhPlan::build(bounds, 2);
        assert_eq!(bvh.item_count(), 16);
        assert!(bvh.depth() >= 3);
        let ray = RayPlan::new([-5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let hits = bvh.query_ray(&ray);
        assert_eq!(hits.len(), 16);
        assert_eq!(hits[0].0, 0);
        assert_eq!(bvh.nearest(&ray).unwrap().0, 0);
        let miss = RayPlan::new([-5.0, 10.0, 0.0], [1.0, 0.0, 0.0]);
        assert!(!bvh.occluded(&miss));
    }

    #[test]
    fn bvh_empty_and_box_query() {
        let empty = BvhPlan::build(vec![], 4);
        assert!(empty.is_empty());
        assert_eq!(empty.depth(), 0);
        let bvh = BvhPlan::build(vec![box_at(0.0), box_at(10.0)], 1);
        let query = AabbPlan::new([-1.0, -1.0, -1.0], [2.0, 1.0, 1.0]);
        assert_eq!(bvh.query_box(&query), vec![0]);
    }

    #[test]
    fn occlusion_fraction_counts_blocked() {
        let bvh = BvhPlan::build(vec![box_at(2.0)], 1);
        let dirs = vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let frac = occlusion_fraction(&bvh, [0.0; 3], &dirs, 10.0);
        assert!((frac - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(occlusion_fraction(&bvh, [0.0; 3], &[], 10.0), 0.0);
    }
}
