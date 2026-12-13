//! Plan 3 domain D01 (RM-5001..5050) — skeleton model pack.
//!
//! Pure logic, self-contained (std + serde only), no I/O, no wall
//! clock. Phase A write-all: not yet wired into `lib.rs`; Phase B
//! wires, runs CI, and only then may cells close.
//!
//! A skeleton is a flat, parent-before-child bone list with stable
//! string IDs. Bind pose is stored as local TRS per bone; world
//! transforms are derived by forward kinematics, never stored, so
//! import/export round-trips cannot drift.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PACK_SKELETON_SCHEMA: u32 = 1;
pub const MAX_BONES: usize = 4096;
pub const MAX_DEPTH: usize = 128;

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // x, y, z, w
pub const QUAT_IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackBone {
    /// Stable ID, unique within the skeleton, survives renames of
    /// `name` only if the author keeps it; validation enforces shape.
    pub id: String,
    pub name: String,
    /// Index of parent bone, must be < own index; `None` for roots.
    pub parent: Option<usize>,
    pub bind_translation: Vec3,
    pub bind_rotation: Quat,
    pub bind_scale: Vec3,
    /// Semantic role tag ("hips", "head", "upper_arm_l", ...), empty
    /// when unmapped. Retargeting keys off roles, not names.
    #[serde(default)]
    pub role: String,
}

impl PackBone {
    pub fn new(id: &str, parent: Option<usize>, translation: Vec3) -> Self {
        Self {
            id: id.to_string(),
            name: id.to_string(),
            parent,
            bind_translation: translation,
            bind_rotation: QUAT_IDENTITY,
            bind_scale: [1.0, 1.0, 1.0],
            role: String::new(),
        }
    }
    pub fn with_role(mut self, role: &str) -> Self {
        self.role = role.to_string();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackSkeleton {
    pub schema: u32,
    pub name: String,
    pub bones: Vec<PackBone>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkeletonIssue {
    Empty,
    TooManyBones { count: usize, cap: usize },
    DuplicateId { id: String },
    BadId { index: usize },
    ParentNotBeforeChild { index: usize, parent: usize },
    DepthExceeded { index: usize, depth: usize },
    NonFinite { index: usize, field: &'static str },
    ZeroScale { index: usize },
    NonUnitRotation { index: usize },
    DuplicateRole { role: String },
}

impl SkeletonIssue {
    pub fn code(&self) -> &'static str {
        match self {
            SkeletonIssue::Empty => "SKEL_EMPTY",
            SkeletonIssue::TooManyBones { .. } => "SKEL_TOO_MANY_BONES",
            SkeletonIssue::DuplicateId { .. } => "SKEL_DUPLICATE_ID",
            SkeletonIssue::BadId { .. } => "SKEL_BAD_ID",
            SkeletonIssue::ParentNotBeforeChild { .. } => "SKEL_PARENT_ORDER",
            SkeletonIssue::DepthExceeded { .. } => "SKEL_DEPTH",
            SkeletonIssue::NonFinite { .. } => "SKEL_NON_FINITE",
            SkeletonIssue::ZeroScale { .. } => "SKEL_ZERO_SCALE",
            SkeletonIssue::NonUnitRotation { .. } => "SKEL_NON_UNIT_ROTATION",
            SkeletonIssue::DuplicateRole { .. } => "SKEL_DUPLICATE_ROLE",
        }
    }
}

fn finite3(v: Vec3) -> bool {
    v.iter().all(|c| c.is_finite())
}

impl PackSkeleton {
    pub fn new(name: &str, bones: Vec<PackBone>) -> Self {
        Self {
            schema: PACK_SKELETON_SCHEMA,
            name: name.to_string(),
            bones,
        }
    }

    /// Structural + semantic validation. Deterministic issue order:
    /// skeleton-level first, then per-bone in index order.
    pub fn validate(&self) -> Vec<SkeletonIssue> {
        let mut issues = Vec::new();
        if self.bones.is_empty() {
            issues.push(SkeletonIssue::Empty);
            return issues;
        }
        if self.bones.len() > MAX_BONES {
            issues.push(SkeletonIssue::TooManyBones {
                count: self.bones.len(),
                cap: MAX_BONES,
            });
        }
        let mut seen_ids: BTreeMap<&str, usize> = BTreeMap::new();
        let mut seen_roles: BTreeMap<&str, usize> = BTreeMap::new();
        for (i, bone) in self.bones.iter().enumerate() {
            if bone.id.is_empty() || bone.id.chars().any(|c| c.is_whitespace() || c == '/') {
                issues.push(SkeletonIssue::BadId { index: i });
            }
            if seen_ids.insert(bone.id.as_str(), i).is_some() {
                issues.push(SkeletonIssue::DuplicateId {
                    id: bone.id.clone(),
                });
            }
            if !bone.role.is_empty() && seen_roles.insert(bone.role.as_str(), i).is_some() {
                issues.push(SkeletonIssue::DuplicateRole {
                    role: bone.role.clone(),
                });
            }
            if let Some(p) = bone.parent {
                if p >= i {
                    issues.push(SkeletonIssue::ParentNotBeforeChild {
                        index: i,
                        parent: p,
                    });
                }
            }
            if !finite3(bone.bind_translation) {
                issues.push(SkeletonIssue::NonFinite {
                    index: i,
                    field: "bind_translation",
                });
            }
            if !finite3(bone.bind_scale) {
                issues.push(SkeletonIssue::NonFinite {
                    index: i,
                    field: "bind_scale",
                });
            } else if bone.bind_scale.iter().any(|c| c.abs() < 1e-8) {
                issues.push(SkeletonIssue::ZeroScale { index: i });
            }
            let q = bone.bind_rotation;
            if !q.iter().all(|c| c.is_finite()) {
                issues.push(SkeletonIssue::NonFinite {
                    index: i,
                    field: "bind_rotation",
                });
            } else {
                let len2: f32 = q.iter().map(|c| c * c).sum();
                if (len2 - 1.0).abs() > 1e-3 {
                    issues.push(SkeletonIssue::NonUnitRotation { index: i });
                }
            }
            if self.depth(i) > MAX_DEPTH {
                issues.push(SkeletonIssue::DepthExceeded {
                    index: i,
                    depth: self.depth(i),
                });
            }
        }
        issues
    }

    pub fn depth(&self, mut index: usize) -> usize {
        let mut d = 0;
        // Parent-before-child invariant bounds this walk; the cap
        // also protects against malformed input loops.
        while let Some(p) = self.bones.get(index).and_then(|b| b.parent) {
            if p >= self.bones.len() || d > MAX_BONES {
                break;
            }
            d += 1;
            index = p;
        }
        d
    }

    pub fn index_of_id(&self, id: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.id == id)
    }

    pub fn index_of_role(&self, role: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.role == role)
    }

    pub fn children_of(&self, index: usize) -> Vec<usize> {
        self.bones
            .iter()
            .enumerate()
            .filter(|(_, b)| b.parent == Some(index))
            .map(|(i, _)| i)
            .collect()
    }

    /// All descendants in index order (deterministic).
    pub fn subtree(&self, root: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for i in 0..self.bones.len() {
            let mut cur = i;
            loop {
                if cur == root {
                    out.push(i);
                    break;
                }
                match self.bones[cur].parent {
                    Some(p) if p < cur => cur = p,
                    _ => break,
                }
            }
        }
        out
    }

    /// Ancestor chain from root down to `index`, inclusive.
    pub fn chain_to(&self, index: usize) -> Vec<usize> {
        let mut chain = vec![index];
        let mut cur = index;
        while let Some(p) = self.bones.get(cur).and_then(|b| b.parent) {
            if p >= cur {
                break;
            }
            chain.push(p);
            cur = p;
        }
        chain.reverse();
        chain
    }

    /// Bind-pose world position of every bone (FK over local TRS,
    /// rotation applied to child offsets, scale ignored for offsets
    /// of descendants beyond the bone's own — documented limit:
    /// production rigs keep unit bone scale).
    pub fn bind_world_positions(&self) -> Vec<Vec3> {
        let mut world_t: Vec<Vec3> = Vec::with_capacity(self.bones.len());
        let mut world_q: Vec<Quat> = Vec::with_capacity(self.bones.len());
        for bone in &self.bones {
            match bone.parent {
                Some(p) if p < world_t.len() => {
                    let offset = quat_rotate(world_q[p], bone.bind_translation);
                    world_t.push([
                        world_t[p][0] + offset[0],
                        world_t[p][1] + offset[1],
                        world_t[p][2] + offset[2],
                    ]);
                    world_q.push(quat_mul(world_q[p], bone.bind_rotation));
                }
                _ => {
                    world_t.push(bone.bind_translation);
                    world_q.push(bone.bind_rotation);
                }
            }
        }
        world_t
    }

    /// Length of the segment from a bone to its parent in bind pose.
    pub fn segment_length(&self, index: usize) -> f32 {
        let t = self.bones[index].bind_translation;
        (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt()
    }

    /// Total height estimate: max bind world Y minus min.
    pub fn bind_height(&self) -> f32 {
        let pos = self.bind_world_positions();
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for p in &pos {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
        }
        if pos.is_empty() {
            0.0
        } else {
            hi - lo
        }
    }

    /// Left/right mirror pairs by `_l`/`_r` id suffix (also `.L`/`.R`).
    pub fn mirror_pairs(&self) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for (i, bone) in self.bones.iter().enumerate() {
            for (l, r) in [("_l", "_r"), (".L", ".R"), ("_L", "_R")] {
                if let Some(stem) = bone.id.strip_suffix(l) {
                    let mirror = format!("{stem}{r}");
                    if let Some(j) = self.index_of_id(&mirror) {
                        pairs.push((i, j));
                    }
                }
            }
        }
        pairs
    }

    /// Rename map application for migration: returns a new skeleton
    /// with IDs remapped; unmapped IDs keep their value. Fails
    /// (returns issues) if the result would collide.
    pub fn remap_ids(
        &self,
        map: &BTreeMap<String, String>,
    ) -> Result<PackSkeleton, Vec<SkeletonIssue>> {
        let mut out = self.clone();
        for bone in &mut out.bones {
            if let Some(new_id) = map.get(&bone.id) {
                bone.id = new_id.clone();
            }
        }
        let issues = out.validate();
        if issues.is_empty() {
            Ok(out)
        } else {
            Err(issues)
        }
    }

    /// Deterministic content hash (FNV-1a over canonical fields).
    /// Used for round-trip / golden fixtures, not security.
    pub fn content_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |bytes: &[u8]| {
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        mix(self.schema.to_le_bytes().as_slice());
        mix(self.name.as_bytes());
        for bone in &self.bones {
            mix(bone.id.as_bytes());
            mix(bone.role.as_bytes());
            mix(bone
                .parent
                .map(|p| p as u64)
                .unwrap_or(u64::MAX)
                .to_le_bytes()
                .as_slice());
            for c in bone.bind_translation {
                mix(c.to_bits().to_le_bytes().as_slice());
            }
            for c in bone.bind_rotation {
                mix(c.to_bits().to_le_bytes().as_slice());
            }
        }
        h
    }
}

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    let (ax, ay, az, aw) = (a[0], a[1], a[2], a[3]);
    let (bx, by, bz, bw) = (b[0], b[1], b[2], b[3]);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    // v' = v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v)
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let cx = y * v[2] - z * v[1] + w * v[0];
    let cy = z * v[0] - x * v[2] + w * v[1];
    let cz = x * v[1] - y * v[0] + w * v[2];
    [
        v[0] + 2.0 * (y * cz - z * cy),
        v[1] + 2.0 * (z * cx - x * cz),
        v[2] + 2.0 * (x * cy - y * cx),
    ]
}

pub fn quat_from_axis_angle(axis: Vec3, radians: f32) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-8 {
        return QUAT_IDENTITY;
    }
    let s = (radians / 2.0).sin() / len;
    [axis[0] * s, axis[1] * s, axis[2] * s, (radians / 2.0).cos()]
}

/// Minimal humanoid template (template/preset dimension): hips,
/// spine chain, head, arms, legs with roles and mirror pairs.
/// Heights in metres, Y-up, character facing +Z.
pub fn humanoid_template() -> PackSkeleton {
    let mut bones = vec![
        PackBone::new("hips", None, [0.0, 0.95, 0.0]).with_role("hips"),
        PackBone::new("spine", Some(0), [0.0, 0.15, 0.0]).with_role("spine"),
        PackBone::new("chest", Some(1), [0.0, 0.20, 0.0]).with_role("chest"),
        PackBone::new("neck", Some(2), [0.0, 0.22, 0.0]).with_role("neck"),
        PackBone::new("head", Some(3), [0.0, 0.12, 0.0]).with_role("head"),
    ];
    // Arms: clavicle, upper, forearm, hand per side (indices 5..13).
    for (side, sign) in [("l", 1.0f32), ("r", -1.0f32)] {
        let base = bones.len();
        bones.push(
            PackBone::new(
                &format!("clavicle_{side}"),
                Some(2),
                [0.08 * sign, 0.18, 0.0],
            )
            .with_role(&format!("clavicle_{side}")),
        );
        bones.push(
            PackBone::new(
                &format!("upper_arm_{side}"),
                Some(base),
                [0.14 * sign, 0.0, 0.0],
            )
            .with_role(&format!("upper_arm_{side}")),
        );
        bones.push(
            PackBone::new(
                &format!("forearm_{side}"),
                Some(base + 1),
                [0.28 * sign, 0.0, 0.0],
            )
            .with_role(&format!("forearm_{side}")),
        );
        bones.push(
            PackBone::new(
                &format!("hand_{side}"),
                Some(base + 2),
                [0.26 * sign, 0.0, 0.0],
            )
            .with_role(&format!("hand_{side}")),
        );
    }
    // Legs: thigh, shin, foot, toe per side.
    for (side, sign) in [("l", 1.0f32), ("r", -1.0f32)] {
        let base = bones.len();
        bones.push(
            PackBone::new(&format!("thigh_{side}"), Some(0), [0.10 * sign, -0.05, 0.0])
                .with_role(&format!("thigh_{side}")),
        );
        bones.push(
            PackBone::new(&format!("shin_{side}"), Some(base), [0.0, -0.42, 0.0])
                .with_role(&format!("shin_{side}")),
        );
        bones.push(
            PackBone::new(&format!("foot_{side}"), Some(base + 1), [0.0, -0.42, 0.03])
                .with_role(&format!("foot_{side}")),
        );
        bones.push(
            PackBone::new(&format!("toe_{side}"), Some(base + 2), [0.0, -0.04, 0.14])
                .with_role(&format!("toe_{side}")),
        );
    }
    PackSkeleton::new("humanoid", bones)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humanoid_template_is_valid() {
        let skel = humanoid_template();
        assert_eq!(skel.validate(), Vec::new());
        assert_eq!(skel.bones.len(), 21);
        assert!(skel.index_of_role("head").is_some());
        assert_eq!(skel.mirror_pairs().len(), 8);
    }

    #[test]
    fn bind_world_positions_stack() {
        let skel = humanoid_template();
        let pos = skel.bind_world_positions();
        let head = skel.index_of_role("head").unwrap();
        assert!((pos[head][1] - 1.64).abs() < 1e-5);
        let foot = skel.index_of_role("foot_l").unwrap();
        assert!((pos[foot][1] - 0.06).abs() < 1e-5);
        assert!(skel.bind_height() > 1.5);
    }

    #[test]
    fn validation_catches_duplicates_and_order() {
        let mut skel = humanoid_template();
        skel.bones[1].id = "hips".to_string();
        skel.bones[2].parent = Some(9);
        let codes: Vec<&str> = skel.validate().iter().map(|i| i.code()).collect();
        assert!(codes.contains(&"SKEL_DUPLICATE_ID"));
        assert!(codes.contains(&"SKEL_PARENT_ORDER"));
    }

    #[test]
    fn subtree_and_chain() {
        let skel = humanoid_template();
        let chest = skel.index_of_role("chest").unwrap();
        let sub = skel.subtree(chest);
        assert!(sub.contains(&chest));
        assert!(sub.contains(&skel.index_of_role("hand_l").unwrap()));
        assert!(!sub.contains(&skel.index_of_role("foot_l").unwrap()));
        let head = skel.index_of_role("head").unwrap();
        assert_eq!(skel.chain_to(head).len(), 5);
        assert_eq!(skel.depth(head), 4);
    }

    #[test]
    fn remap_ids_and_hash_stability() {
        let skel = humanoid_template();
        let mut map = BTreeMap::new();
        map.insert("hips".to_string(), "pelvis".to_string());
        let remapped = skel.remap_ids(&map).unwrap();
        assert!(remapped.index_of_id("pelvis").is_some());
        assert_ne!(remapped.content_hash(), skel.content_hash());
        assert_eq!(skel.content_hash(), humanoid_template().content_hash());
        // Colliding remap is rejected, not silently applied.
        let mut bad = BTreeMap::new();
        bad.insert("spine".to_string(), "hips".to_string());
        assert!(skel.remap_ids(&bad).is_err());
    }

    #[test]
    fn quat_rotate_quarter_turn() {
        let q = quat_from_axis_angle([0.0, 0.0, 1.0], std::f32::consts::FRAC_PI_2);
        let v = quat_rotate(q, [1.0, 0.0, 0.0]);
        assert!(v[0].abs() < 1e-6 && (v[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn serde_round_trip_preserves_hash() {
        let skel = humanoid_template();
        let json = serde_json::to_string(&skel).unwrap();
        let back: PackSkeleton = serde_json::from_str(&json).unwrap();
        assert_eq!(back.content_hash(), skel.content_hash());
    }
}
