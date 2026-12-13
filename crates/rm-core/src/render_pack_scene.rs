//! Scene-graph and transform-hierarchy planning (Plan 3 C01
//! RM-4001..4050, C02 RM-4051..4100).
//!
//! Pure logic over plain data: hierarchy validation (cycles, depth,
//! duplicate ids), TRS composition, pivot-aware local matrices,
//! visibility inheritance, prefab-override resolution, and semantic
//! diff of two hierarchies. No renderer types; Phase A: not yet
//! wired into `lib.rs`, unverified until Phase B CI.

use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type NodeId = u64;
pub const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, PartialEq)]
pub enum SceneError {
    DuplicateId(NodeId),
    UnknownParent { node: NodeId, parent: NodeId },
    Cycle(Vec<NodeId>),
    TooDeep { node: NodeId, depth: usize },
    NonFinite(NodeId),
    UnknownNode(NodeId),
}

impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SceneError::DuplicateId(id) => write!(f, "duplicate node id {id}"),
            SceneError::UnknownParent { node, parent } => {
                write!(f, "node {node} references unknown parent {parent}")
            }
            SceneError::Cycle(path) => write!(f, "parent cycle through {path:?}"),
            SceneError::TooDeep { node, depth } => {
                write!(f, "node {node} at depth {depth} exceeds {MAX_DEPTH}")
            }
            SceneError::NonFinite(id) => write!(f, "node {id} has non-finite transform"),
            SceneError::UnknownNode(id) => write!(f, "unknown node {id}"),
        }
    }
}
impl std::error::Error for SceneError {}

/// Translation / rotation (unit quaternion xyzw) / scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trs {
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for Trs {
    fn default() -> Self {
        Trs {
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl Trs {
    pub fn is_finite(&self) -> bool {
        self.translation.iter().all(|v| v.is_finite())
            && self.rotation.iter().all(|v| v.is_finite())
            && self.scale.iter().all(|v| v.is_finite())
    }
    /// Normalized quaternion; identity when degenerate.
    pub fn normalized_rotation(&self) -> [f32; 4] {
        let q = self.rotation;
        let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        if len <= f32::EPSILON || !len.is_finite() {
            [0.0, 0.0, 0.0, 1.0]
        } else {
            [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
        }
    }
    /// Column-major 4x4 local matrix, pivot applied as
    /// T(translation) * T(pivot) * R * S * T(-pivot).
    pub fn to_matrix(&self, pivot: [f32; 3]) -> [f32; 16] {
        let [x, y, z, w] = self.normalized_rotation();
        let (xx, yy, zz) = (x * x, y * y, z * z);
        let (xy, xz, yz) = (x * y, x * z, y * z);
        let (wx, wy, wz) = (w * x, w * y, w * z);
        let r = [
            [1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy)],
            [2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx)],
            [2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy)],
        ];
        // r[col][row] layout above is row-major rotation rows.
        let s = self.scale;
        let mut m = [0.0f32; 16];
        for col in 0..3 {
            for row in 0..3 {
                m[col * 4 + row] = r[row][col] * s[col];
            }
        }
        // translation column: t + pivot - R*S*pivot
        for row in 0..3 {
            let rsp = r[row][0] * s[0] * pivot[0]
                + r[row][1] * s[1] * pivot[1]
                + r[row][2] * s[2] * pivot[2];
            m[12 + row] = self.translation[row] + pivot[row] - rsp;
        }
        m[15] = 1.0;
        m
    }
}

pub fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

pub fn transform_point(m: &[f32; 16], p: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
    }
    out
}

/// Determinant of the upper 3x3; negative means mirrored (winding flips).
pub fn mat_det3(m: &[f32; 16]) -> f32 {
    let (a, b, c) = (m[0], m[4], m[8]);
    let (d, e, f) = (m[1], m[5], m[9]);
    let (g, h, i) = (m[2], m[6], m[10]);
    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneNodePlan {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub name: String,
    pub local: Trs,
    pub pivot: [f32; 3],
    pub visible: bool,
    pub render_enabled: bool,
    pub layer_mask: u32,
    pub prefab_source: Option<String>,
}

impl SceneNodePlan {
    pub fn new(id: NodeId, parent: Option<NodeId>, name: &str) -> Self {
        SceneNodePlan {
            id,
            parent,
            name: name.to_string(),
            local: Trs::default(),
            pivot: [0.0; 3],
            visible: true,
            render_enabled: true,
            layer_mask: 1,
            prefab_source: None,
        }
    }
}

/// Validated hierarchy with deterministic (id-sorted) child lists.
#[derive(Debug, Clone)]
pub struct Hierarchy {
    nodes: BTreeMap<NodeId, SceneNodePlan>,
    children: BTreeMap<NodeId, Vec<NodeId>>,
    roots: Vec<NodeId>,
    depth: BTreeMap<NodeId, usize>,
}

impl Hierarchy {
    pub fn build(nodes: Vec<SceneNodePlan>) -> Result<Hierarchy, SceneError> {
        let mut map: BTreeMap<NodeId, SceneNodePlan> = BTreeMap::new();
        for node in nodes {
            if !node.local.is_finite() || !node.pivot.iter().all(|v| v.is_finite()) {
                return Err(SceneError::NonFinite(node.id));
            }
            if map.insert(node.id, node.clone()).is_some() {
                return Err(SceneError::DuplicateId(node.id));
            }
        }
        for node in map.values() {
            if let Some(parent) = node.parent {
                if !map.contains_key(&parent) {
                    return Err(SceneError::UnknownParent {
                        node: node.id,
                        parent,
                    });
                }
            }
        }
        // Depth + cycle check by walking parents with a visited set.
        let mut depth: BTreeMap<NodeId, usize> = BTreeMap::new();
        for &id in map.keys() {
            let mut path: Vec<NodeId> = Vec::new();
            let mut seen: BTreeSet<NodeId> = BTreeSet::new();
            let mut cur = Some(id);
            while let Some(c) = cur {
                if !seen.insert(c) {
                    path.push(c);
                    return Err(SceneError::Cycle(path));
                }
                path.push(c);
                cur = map[&c].parent;
            }
            let d = path.len() - 1;
            if d > MAX_DEPTH {
                return Err(SceneError::TooDeep { node: id, depth: d });
            }
            depth.insert(id, d);
        }
        let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        let mut roots = Vec::new();
        for node in map.values() {
            match node.parent {
                Some(parent) => children.entry(parent).or_default().push(node.id),
                None => roots.push(node.id),
            }
        }
        for list in children.values_mut() {
            list.sort_unstable();
        }
        roots.sort_unstable();
        Ok(Hierarchy {
            nodes: map,
            children,
            roots,
            depth,
        })
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }
    pub fn depth_of(&self, id: NodeId) -> Option<usize> {
        self.depth.get(&id).copied()
    }
    pub fn children_of(&self, id: NodeId) -> &[NodeId] {
        self.children.get(&id).map(|v| v.as_slice()).unwrap_or(&[])
    }
    /// Ancestors from immediate parent up to the root.
    pub fn ancestors(&self, id: NodeId) -> Result<Vec<NodeId>, SceneError> {
        let mut out = Vec::new();
        let mut cur = self
            .nodes
            .get(&id)
            .ok_or(SceneError::UnknownNode(id))?
            .parent;
        while let Some(c) = cur {
            out.push(c);
            cur = self.nodes[&c].parent;
        }
        Ok(out)
    }
    /// Pre-order traversal, children in id order (deterministic).
    pub fn preorder(&self) -> Vec<NodeId> {
        let mut out = Vec::with_capacity(self.nodes.len());
        let mut stack: Vec<NodeId> = self.roots.iter().rev().copied().collect();
        while let Some(id) = stack.pop() {
            out.push(id);
            for child in self.children_of(id).iter().rev() {
                stack.push(*child);
            }
        }
        out
    }
    /// World matrix per node, computed parent-first.
    pub fn world_matrices(&self) -> BTreeMap<NodeId, [f32; 16]> {
        let mut out: BTreeMap<NodeId, [f32; 16]> = BTreeMap::new();
        for id in self.preorder() {
            let node = &self.nodes[&id];
            let local = node.local.to_matrix(node.pivot);
            let world = match node.parent {
                Some(parent) => mat_mul(&out[&parent], &local),
                None => local,
            };
            out.insert(id, world);
        }
        out
    }
    /// Effective visibility: own flags ANDed with every ancestor's.
    pub fn effectively_visible(&self, id: NodeId) -> Result<bool, SceneError> {
        let node = self.nodes.get(&id).ok_or(SceneError::UnknownNode(id))?;
        if !node.visible || !node.render_enabled {
            return Ok(false);
        }
        for ancestor in self.ancestors(id)? {
            let a = &self.nodes[&ancestor];
            if !a.visible || !a.render_enabled {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// Nodes passing visibility + layer-mask filter, pre-order.
    pub fn renderable(&self, camera_layer_mask: u32) -> Vec<NodeId> {
        self.preorder()
            .into_iter()
            .filter(|id| {
                self.nodes[id].layer_mask & camera_layer_mask != 0
                    && self.effectively_visible(*id).unwrap_or(false)
            })
            .collect()
    }
    /// True when reparenting `id` under `new_parent` would cycle.
    pub fn would_cycle(&self, id: NodeId, new_parent: NodeId) -> bool {
        if id == new_parent {
            return true;
        }
        self.ancestors(new_parent)
            .map(|anc| anc.contains(&id))
            .unwrap_or(true)
    }
    /// Stable content hash (FNV-1a over sorted node fields) for
    /// determinism / golden-fixture comparison.
    pub fn content_hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |bytes: &[u8]| {
            for b in bytes {
                hash ^= *b as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for node in self.nodes.values() {
            mix(&node.id.to_le_bytes());
            mix(&node.parent.unwrap_or(0).to_le_bytes());
            mix(node.name.as_bytes());
            for v in node.local.translation {
                mix(&v.to_bits().to_le_bytes());
            }
            for v in node.local.scale {
                mix(&v.to_bits().to_le_bytes());
            }
            mix(&[node.visible as u8, node.render_enabled as u8]);
            mix(&node.layer_mask.to_le_bytes());
        }
        hash
    }
}

/// One prefab instance override: field path -> replacement value.
#[derive(Debug, Clone, PartialEq)]
pub struct PrefabOverridePlan {
    pub node_name: String,
    pub field: String,
    pub value: String,
}

/// Resolve overrides against prefab node names. Returns applied
/// (node, field) pairs and overrides whose node/field is unknown —
/// loss is reported, never silently dropped (dimension D08).
pub fn resolve_prefab_overrides(
    prefab_node_names: &[&str],
    known_fields: &[&str],
    overrides: &[PrefabOverridePlan],
) -> (Vec<(String, String)>, Vec<PrefabOverridePlan>) {
    let names: BTreeSet<&str> = prefab_node_names.iter().copied().collect();
    let fields: BTreeSet<&str> = known_fields.iter().copied().collect();
    let mut applied = Vec::new();
    let mut lost = Vec::new();
    // Later overrides of the same field win; keep last occurrence.
    let mut last: HashMap<(String, String), usize> = HashMap::new();
    for (i, o) in overrides.iter().enumerate() {
        last.insert((o.node_name.clone(), o.field.clone()), i);
    }
    for (i, o) in overrides.iter().enumerate() {
        if last[&(o.node_name.clone(), o.field.clone())] != i {
            continue;
        }
        if names.contains(o.node_name.as_str()) && fields.contains(o.field.as_str()) {
            applied.push((o.node_name.clone(), o.field.clone()));
        } else {
            lost.push(o.clone());
        }
    }
    applied.sort();
    (applied, lost)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HierarchyDiff {
    pub added: Vec<NodeId>,
    pub removed: Vec<NodeId>,
    pub moved: Vec<NodeId>,
    pub renamed: Vec<NodeId>,
    pub transform_changed: Vec<NodeId>,
}

pub fn diff_hierarchies(before: &Hierarchy, after: &Hierarchy) -> HierarchyDiff {
    let mut diff = HierarchyDiff::default();
    for (id, node) in &after.nodes {
        match before.nodes.get(id) {
            None => diff.added.push(*id),
            Some(old) => {
                if old.parent != node.parent {
                    diff.moved.push(*id);
                }
                if old.name != node.name {
                    diff.renamed.push(*id);
                }
                if old.local != node.local || old.pivot != node.pivot {
                    diff.transform_changed.push(*id);
                }
            }
        }
    }
    for id in before.nodes.keys() {
        if !after.nodes.contains_key(id) {
            diff.removed.push(*id);
        }
    }
    diff
}

/// Expand a group selection to itself plus all descendants (sorted).
pub fn expand_selection(hierarchy: &Hierarchy, selected: &[NodeId]) -> Vec<NodeId> {
    let mut out: BTreeSet<NodeId> = BTreeSet::new();
    let mut stack: Vec<NodeId> = selected.to_vec();
    while let Some(id) = stack.pop() {
        if hierarchy.nodes.contains_key(&id) && out.insert(id) {
            stack.extend(hierarchy.children_of(id).iter().copied());
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: NodeId, parent: Option<NodeId>, name: &str) -> SceneNodePlan {
        SceneNodePlan::new(id, parent, name)
    }

    #[test]
    fn identity_matrix() {
        let m = Trs::default().to_matrix([0.0; 3]);
        assert_eq!(transform_point(&m, [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert!((mat_det3(&m) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn translation_and_scale_compose() {
        let mut parent = node(1, None, "p");
        parent.local.translation = [10.0, 0.0, 0.0];
        parent.local.scale = [2.0, 2.0, 2.0];
        let mut child = node(2, Some(1), "c");
        child.local.translation = [1.0, 0.0, 0.0];
        let h = Hierarchy::build(vec![child, parent]).unwrap();
        let world = h.world_matrices();
        assert_eq!(transform_point(&world[&2], [0.0; 3]), [12.0, 0.0, 0.0]);
    }

    #[test]
    fn pivot_keeps_pivot_point_fixed_under_scale() {
        let mut trs = Trs {
            scale: [3.0, 3.0, 3.0],
            ..Default::default()
        };
        let m = trs.to_matrix([1.0, 0.0, 0.0]);
        assert_eq!(transform_point(&m, [1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
        assert_eq!(transform_point(&m, [2.0, 0.0, 0.0]), [4.0, 0.0, 0.0]);
    }

    #[test]
    fn rotation_quarter_turn_about_z() {
        let mut trs = Trs::default();
        let s = (std::f32::consts::FRAC_PI_4).sin();
        trs.rotation = [0.0, 0.0, s, s];
        let p = transform_point(&trs.to_matrix([0.0; 3]), [1.0, 0.0, 0.0]);
        assert!(p[0].abs() < 1e-5 && (p[1] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn mirrored_scale_flips_determinant() {
        let mut trs = Trs {
            scale: [-1.0, 1.0, 1.0],
            ..Default::default()
        };
        assert!(mat_det3(&trs.to_matrix([0.0; 3])) < 0.0);
    }

    #[test]
    fn cycle_and_duplicate_and_unknown_parent_rejected() {
        assert!(matches!(
            Hierarchy::build(vec![node(1, Some(2), "a"), node(2, Some(1), "b")]),
            Err(SceneError::Cycle(_))
        ));
        assert!(matches!(
            Hierarchy::build(vec![node(1, None, "a"), node(1, None, "b")]),
            Err(SceneError::DuplicateId(1))
        ));
        assert!(matches!(
            Hierarchy::build(vec![node(1, Some(9), "a")]),
            Err(SceneError::UnknownParent { .. })
        ));
    }

    #[test]
    fn visibility_inherits_and_layers_filter() {
        let mut root = node(1, None, "root");
        root.visible = false;
        let child = node(2, Some(1), "child");
        let mut other = node(3, None, "other");
        other.layer_mask = 0b10;
        let h = Hierarchy::build(vec![root, child, other]).unwrap();
        assert!(!h.effectively_visible(2).unwrap());
        assert_eq!(h.renderable(0b01), Vec::<NodeId>::new());
        assert_eq!(h.renderable(0b10), vec![3]);
    }

    #[test]
    fn preorder_is_deterministic() {
        let h = Hierarchy::build(vec![
            node(3, Some(1), "c"),
            node(1, None, "a"),
            node(2, Some(1), "b"),
        ])
        .unwrap();
        assert_eq!(h.preorder(), vec![1, 2, 3]);
        assert_eq!(h.depth_of(3), Some(1));
        assert!(h.would_cycle(1, 3));
        assert!(!h.would_cycle(3, 2));
    }

    #[test]
    fn prefab_overrides_report_loss_and_last_wins() {
        let overrides = vec![
            PrefabOverridePlan {
                node_name: "wheel".into(),
                field: "visible".into(),
                value: "false".into(),
            },
            PrefabOverridePlan {
                node_name: "wheel".into(),
                field: "visible".into(),
                value: "true".into(),
            },
            PrefabOverridePlan {
                node_name: "ghost".into(),
                field: "visible".into(),
                value: "true".into(),
            },
        ];
        let (applied, lost) = resolve_prefab_overrides(&["wheel"], &["visible"], &overrides);
        assert_eq!(applied, vec![("wheel".to_string(), "visible".to_string())]);
        assert_eq!(lost.len(), 1);
    }

    #[test]
    fn diff_and_selection_and_hash() {
        let before = Hierarchy::build(vec![node(1, None, "a"), node(2, Some(1), "b")]).unwrap();
        let mut moved = node(2, None, "b2");
        moved.local.translation = [1.0, 0.0, 0.0];
        let after = Hierarchy::build(vec![node(1, None, "a"), moved, node(3, None, "c")]).unwrap();
        let diff = diff_hierarchies(&before, &after);
        assert_eq!(diff.added, vec![3]);
        assert_eq!(diff.moved, vec![2]);
        assert_eq!(diff.renamed, vec![2]);
        assert_eq!(diff.transform_changed, vec![2]);
        assert_eq!(expand_selection(&before, &[1]), vec![1, 2]);
        assert_ne!(before.content_hash(), after.content_hash());
        assert_eq!(before.content_hash(), before.clone().content_hash());
    }

    #[test]
    fn non_finite_rejected() {
        let mut bad = node(1, None, "bad");
        bad.local.translation = [f32::NAN, 0.0, 0.0];
        assert!(matches!(
            Hierarchy::build(vec![bad]),
            Err(SceneError::NonFinite(1))
        ));
    }
}
