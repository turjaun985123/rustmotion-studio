//! Plan 3 domain D02 (RM-5051..5100) — skinning pack.
//!
//! Pure logic: per-vertex bone influences, normalization/pruning,
//! linear-blend (LBS) and dual-quaternion (DQS) deformation of
//! points and normals, weight-paint operations (smooth, mirror,
//! flood), and validation. Deterministic ordering everywhere.

use serde::{Deserialize, Serialize};

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub const MAX_INFLUENCES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Influence {
    pub bone: u32,
    pub weight: f32,
}

/// Influences for one vertex, kept sorted by descending weight
/// (ties by ascending bone) after `normalize`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VertexWeights {
    pub influences: Vec<Influence>,
}

impl VertexWeights {
    pub fn single(bone: u32) -> Self {
        Self {
            influences: vec![Influence { bone, weight: 1.0 }],
        }
    }

    pub fn total(&self) -> f32 {
        self.influences.iter().map(|i| i.weight).sum()
    }

    pub fn weight_of(&self, bone: u32) -> f32 {
        self.influences
            .iter()
            .filter(|i| i.bone == bone)
            .map(|i| i.weight)
            .sum()
    }

    /// Merge duplicate bones, drop non-positive/non-finite weights,
    /// keep the top `max` influences, renormalize to sum 1.
    /// Returns false when nothing usable remains (caller must repair;
    /// never silently invents a bone).
    pub fn normalize(&mut self, max: usize) -> bool {
        let mut merged: Vec<Influence> = Vec::new();
        for inf in self.influences.drain(..) {
            if !inf.weight.is_finite() || inf.weight <= 0.0 {
                continue;
            }
            if let Some(existing) = merged.iter_mut().find(|e| e.bone == inf.bone) {
                existing.weight += inf.weight;
            } else {
                merged.push(inf);
            }
        }
        merged.sort_by(|a, b| {
            b.weight
                .partial_cmp(&a.weight)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.bone.cmp(&b.bone))
        });
        merged.truncate(max.max(1));
        let total: f32 = merged.iter().map(|i| i.weight).sum();
        if total <= 0.0 {
            self.influences = merged;
            return false;
        }
        for inf in &mut merged {
            inf.weight /= total;
        }
        self.influences = merged;
        true
    }

    /// Add `delta` to a bone's weight (paint brush), clamped so no
    /// weight goes negative, then renormalize.
    pub fn paint(&mut self, bone: u32, delta: f32, max: usize) -> bool {
        if let Some(inf) = self.influences.iter_mut().find(|i| i.bone == bone) {
            inf.weight = (inf.weight + delta).max(0.0);
        } else if delta > 0.0 {
            self.influences.push(Influence {
                bone,
                weight: delta,
            });
        }
        self.normalize(max)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SkinIssue {
    EmptyVertex { vertex: usize },
    SumNotOne { vertex: usize, sum: f32 },
    TooManyInfluences { vertex: usize, count: usize },
    BoneOutOfRange { vertex: usize, bone: u32 },
    NegativeWeight { vertex: usize, bone: u32 },
}

impl SkinIssue {
    pub fn code(&self) -> &'static str {
        match self {
            SkinIssue::EmptyVertex { .. } => "SKIN_EMPTY_VERTEX",
            SkinIssue::SumNotOne { .. } => "SKIN_SUM_NOT_ONE",
            SkinIssue::TooManyInfluences { .. } => "SKIN_TOO_MANY_INFLUENCES",
            SkinIssue::BoneOutOfRange { .. } => "SKIN_BONE_RANGE",
            SkinIssue::NegativeWeight { .. } => "SKIN_NEGATIVE_WEIGHT",
        }
    }
}

pub fn validate_weights(
    weights: &[VertexWeights],
    bone_count: usize,
    max_influences: usize,
) -> Vec<SkinIssue> {
    let mut issues = Vec::new();
    for (v, vw) in weights.iter().enumerate() {
        if vw.influences.is_empty() {
            issues.push(SkinIssue::EmptyVertex { vertex: v });
            continue;
        }
        if vw.influences.len() > max_influences {
            issues.push(SkinIssue::TooManyInfluences {
                vertex: v,
                count: vw.influences.len(),
            });
        }
        for inf in &vw.influences {
            if (inf.bone as usize) >= bone_count {
                issues.push(SkinIssue::BoneOutOfRange {
                    vertex: v,
                    bone: inf.bone,
                });
            }
            if inf.weight < 0.0 || !inf.weight.is_finite() {
                issues.push(SkinIssue::NegativeWeight {
                    vertex: v,
                    bone: inf.bone,
                });
            }
        }
        let sum = vw.total();
        if (sum - 1.0).abs() > 1e-4 {
            issues.push(SkinIssue::SumNotOne { vertex: v, sum });
        }
    }
    issues
}

/// Rigid transform for one bone's skinning matrix, as rotation +
/// translation (uniform scale folded into translation by caller;
/// non-uniform bone scale is a documented non-goal for DQS).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoneTransform {
    pub rotation: Quat,
    pub translation: Vec3,
}

impl BoneTransform {
    pub const IDENTITY: Self = Self {
        rotation: [0.0, 0.0, 0.0, 1.0],
        translation: [0.0, 0.0, 0.0],
    };
    pub fn apply_point(&self, p: Vec3) -> Vec3 {
        let r = quat_rotate(self.rotation, p);
        [
            r[0] + self.translation[0],
            r[1] + self.translation[1],
            r[2] + self.translation[2],
        ]
    }
    pub fn apply_direction(&self, d: Vec3) -> Vec3 {
        quat_rotate(self.rotation, d)
    }
}

/// Linear blend skinning of one point.
pub fn skin_point_lbs(point: Vec3, weights: &VertexWeights, bones: &[BoneTransform]) -> Vec3 {
    let mut out = [0.0f32; 3];
    for inf in &weights.influences {
        if let Some(bone) = bones.get(inf.bone as usize) {
            let p = bone.apply_point(point);
            out[0] += p[0] * inf.weight;
            out[1] += p[1] * inf.weight;
            out[2] += p[2] * inf.weight;
        }
    }
    out
}

pub fn skin_normal_lbs(normal: Vec3, weights: &VertexWeights, bones: &[BoneTransform]) -> Vec3 {
    let mut out = [0.0f32; 3];
    for inf in &weights.influences {
        if let Some(bone) = bones.get(inf.bone as usize) {
            let d = bone.apply_direction(normal);
            out[0] += d[0] * inf.weight;
            out[1] += d[1] * inf.weight;
            out[2] += d[2] * inf.weight;
        }
    }
    normalize3(out)
}

/// Dual quaternion: (real, dual). Rigid transforms only.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DualQuat {
    pub real: Quat,
    pub dual: Quat,
}

impl DualQuat {
    pub fn from_transform(t: &BoneTransform) -> Self {
        let r = quat_normalize(t.rotation);
        // dual = 0.5 * t_quat * r, t_quat = (tx, ty, tz, 0)
        let tq: Quat = [t.translation[0], t.translation[1], t.translation[2], 0.0];
        let d = quat_mul(tq, r);
        Self {
            real: r,
            dual: [d[0] * 0.5, d[1] * 0.5, d[2] * 0.5, d[3] * 0.5],
        }
    }

    pub fn to_transform(&self) -> BoneTransform {
        let r = quat_normalize(self.real);
        // t = 2 * dual * conj(real), vector part
        let d2: Quat = [
            self.dual[0] * 2.0,
            self.dual[1] * 2.0,
            self.dual[2] * 2.0,
            self.dual[3] * 2.0,
        ];
        let t = quat_mul(d2, quat_conj(r));
        BoneTransform {
            rotation: r,
            translation: [t[0], t[1], t[2]],
        }
    }

    fn normalized(&self) -> Self {
        let len = quat_len(self.real);
        if len < 1e-8 {
            return Self {
                real: [0.0, 0.0, 0.0, 1.0],
                dual: [0.0, 0.0, 0.0, 0.0],
            };
        }
        let inv = 1.0 / len;
        Self {
            real: scale4(self.real, inv),
            dual: scale4(self.dual, inv),
        }
    }
}

/// Dual-quaternion skinning: antipodality handled by flipping
/// influences whose real part opposes the dominant influence.
pub fn skin_point_dqs(point: Vec3, weights: &VertexWeights, bones: &[BoneTransform]) -> Vec3 {
    let mut acc = DualQuat {
        real: [0.0; 4],
        dual: [0.0; 4],
    };
    let mut reference: Option<Quat> = None;
    for inf in &weights.influences {
        let Some(bone) = bones.get(inf.bone as usize) else {
            continue;
        };
        let dq = DualQuat::from_transform(bone);
        let sign = match reference {
            None => {
                reference = Some(dq.real);
                1.0
            }
            Some(r) => {
                if quat_dot(r, dq.real) < 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }
        };
        let w = inf.weight * sign;
        for i in 0..4 {
            acc.real[i] += dq.real[i] * w;
            acc.dual[i] += dq.dual[i] * w;
        }
    }
    acc.normalized().to_transform().apply_point(point)
}

/// Volume-loss proxy ("candy wrapper" metric): ratio of LBS result
/// distance-from-axis to DQS for a twisted joint; 1.0 = no loss.
/// Callers use it to recommend DQS per mesh.
pub fn lbs_volume_ratio(lbs: Vec3, dqs: Vec3, axis_point: Vec3) -> f32 {
    let dl = dist(lbs, axis_point);
    let dd = dist(dqs, axis_point);
    if dd < 1e-8 {
        1.0
    } else {
        dl / dd
    }
}

/// Smooth weights over mesh adjacency: each vertex moves toward the
/// average of its neighbours by `factor` in [0,1], `iterations`
/// times. Adjacency is caller-supplied index lists.
pub fn smooth_weights(
    weights: &mut [VertexWeights],
    adjacency: &[Vec<u32>],
    factor: f32,
    iterations: usize,
    max_influences: usize,
) {
    let factor = factor.clamp(0.0, 1.0);
    for _ in 0..iterations {
        let snapshot: Vec<VertexWeights> = weights.to_vec();
        for (v, vw) in weights.iter_mut().enumerate() {
            let Some(neighbours) = adjacency.get(v) else {
                continue;
            };
            if neighbours.is_empty() {
                continue;
            }
            // Average neighbour weights per bone, deterministic order.
            let mut bones_seen: Vec<u32> = Vec::new();
            for &n in neighbours {
                if let Some(nw) = snapshot.get(n as usize) {
                    for inf in &nw.influences {
                        if !bones_seen.contains(&inf.bone) {
                            bones_seen.push(inf.bone);
                        }
                    }
                }
            }
            bones_seen.sort_unstable();
            let mut blended: Vec<Influence> = Vec::new();
            for bone in bones_seen {
                let avg: f32 = neighbours
                    .iter()
                    .map(|&n| {
                        snapshot
                            .get(n as usize)
                            .map(|nw| nw.weight_of(bone))
                            .unwrap_or(0.0)
                    })
                    .sum::<f32>()
                    / neighbours.len() as f32;
                let own = snapshot[v].weight_of(bone);
                blended.push(Influence {
                    bone,
                    weight: own + (avg - own) * factor,
                });
            }
            // Keep own-only bones too (they decay toward 0 via blend
            // with neighbour average 0, handled above only if seen;
            // add missing own bones explicitly).
            for inf in &snapshot[v].influences {
                if !blended.iter().any(|b| b.bone == inf.bone) {
                    blended.push(Influence {
                        bone: inf.bone,
                        weight: inf.weight * (1.0 - factor),
                    });
                }
            }
            vw.influences = blended;
            vw.normalize(max_influences);
        }
    }
}

/// Mirror weights across bone pairs: vertex `mirror_of[v]` receives
/// v's weights with paired bones swapped. Unpaired bones keep ID.
pub fn mirror_weights(
    weights: &[VertexWeights],
    mirror_of: &[u32],
    bone_pairs: &[(u32, u32)],
) -> Vec<VertexWeights> {
    let map_bone = |bone: u32| -> u32 {
        for &(a, b) in bone_pairs {
            if bone == a {
                return b;
            }
            if bone == b {
                return a;
            }
        }
        bone
    };
    let mut out = weights.to_vec();
    for (v, vw) in weights.iter().enumerate() {
        if let Some(&m) = mirror_of.get(v) {
            if let Some(slot) = out.get_mut(m as usize) {
                *slot = VertexWeights {
                    influences: vw
                        .influences
                        .iter()
                        .map(|inf| Influence {
                            bone: map_bone(inf.bone),
                            weight: inf.weight,
                        })
                        .collect(),
                };
            }
        }
    }
    out
}

/// Influence histogram: how many vertices use each bone, and the
/// max influences on any vertex. Budget/observability evidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfluenceStats {
    pub vertices: usize,
    pub max_influences: usize,
    pub vertices_per_bone: Vec<(u32, usize)>,
    pub unused_bones: Vec<u32>,
}

pub fn influence_stats(weights: &[VertexWeights], bone_count: usize) -> InfluenceStats {
    let mut counts = vec![0usize; bone_count];
    let mut max_influences = 0;
    for vw in weights {
        max_influences = max_influences.max(vw.influences.len());
        for inf in &vw.influences {
            if let Some(c) = counts.get_mut(inf.bone as usize) {
                *c += 1;
            }
        }
    }
    InfluenceStats {
        vertices: weights.len(),
        max_influences,
        vertices_per_bone: counts
            .iter()
            .enumerate()
            .map(|(b, &c)| (b as u32, c))
            .collect(),
        unused_bones: counts
            .iter()
            .enumerate()
            .filter(|(_, &c)| c == 0)
            .map(|(b, _)| b as u32)
            .collect(),
    }
}

// --- small math helpers (self-contained by pack law) ---

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn quat_conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn quat_dot(a: Quat, b: Quat) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}
pub fn quat_len(q: Quat) -> f32 {
    quat_dot(q, q).sqrt()
}
pub fn quat_normalize(q: Quat) -> Quat {
    let len = quat_len(q);
    if len < 1e-8 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        scale4(q, 1.0 / len)
    }
}
fn scale4(q: Quat, s: f32) -> Quat {
    [q[0] * s, q[1] * s, q[2] * s, q[3] * s]
}
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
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
pub fn normalize3(v: Vec3) -> Vec3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1e-8 {
        [0.0, 0.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
pub fn dist(a: Vec3, b: Vec3) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn half_half() -> VertexWeights {
        let mut vw = VertexWeights {
            influences: vec![
                Influence {
                    bone: 0,
                    weight: 2.0,
                },
                Influence {
                    bone: 1,
                    weight: 2.0,
                },
                Influence {
                    bone: 1,
                    weight: 0.0,
                },
                Influence {
                    bone: 2,
                    weight: -1.0,
                },
            ],
        };
        assert!(vw.normalize(4));
        vw
    }

    #[test]
    fn normalize_merges_prunes_and_sums_to_one() {
        let vw = half_half();
        assert_eq!(vw.influences.len(), 2);
        assert!((vw.total() - 1.0).abs() < 1e-6);
        assert!((vw.weight_of(0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn normalize_top_k() {
        let mut vw = VertexWeights {
            influences: (0..6)
                .map(|b| Influence {
                    bone: b,
                    weight: (6 - b) as f32,
                })
                .collect(),
        };
        assert!(vw.normalize(4));
        assert_eq!(vw.influences.len(), 4);
        assert_eq!(vw.influences[0].bone, 0);
    }

    #[test]
    fn lbs_midpoint_and_dqs_rigidity() {
        let bones = vec![
            BoneTransform::IDENTITY,
            BoneTransform {
                rotation: [0.0, 0.0, 1.0, 0.0], // 180° about Z
                translation: [0.0, 0.0, 0.0],
            },
        ];
        let vw = half_half();
        let lbs = skin_point_lbs([1.0, 0.0, 0.0], &vw, &bones);
        // LBS collapses toward the axis (candy wrapper).
        assert!(lbs[0].abs() < 0.6);
        let dqs = skin_point_dqs([1.0, 0.0, 0.0], &vw, &bones);
        // DQS keeps the point on the rigid arc: 90-degree midpoint
        // rotation puts it at ~(0,1,0), not collapsed to the axis.
        assert!(dqs[1].abs() > 0.9, "dqs={dqs:?}");
        assert!(lbs_volume_ratio(lbs, dqs, [1.0, 0.0, 0.0]) < 1.0);
    }

    #[test]
    fn dual_quat_round_trip() {
        let t = BoneTransform {
            rotation: quat_normalize([0.1, 0.2, 0.3, 0.9]),
            translation: [1.0, -2.0, 0.5],
        };
        let back = DualQuat::from_transform(&t).to_transform();
        for i in 0..3 {
            assert!((back.translation[i] - t.translation[i]).abs() < 1e-5);
        }
    }

    #[test]
    fn smooth_and_mirror_weights() {
        let mut weights = vec![VertexWeights::single(0), VertexWeights::single(1)];
        let adjacency = vec![vec![1], vec![0]];
        smooth_weights(&mut weights, &adjacency, 0.5, 1, 4);
        assert!((weights[0].weight_of(1) - 0.5).abs() < 1e-6);
        let mirrored = mirror_weights(
            &[VertexWeights::single(3), VertexWeights::single(4)],
            &[1, 0],
            &[(3, 4)],
        );
        assert_eq!(mirrored[0].influences[0].bone, 3);
        assert_eq!(mirrored[1].influences[0].bone, 4);
    }

    #[test]
    fn validation_and_stats() {
        let weights = vec![
            VertexWeights::single(0),
            VertexWeights::default(),
            VertexWeights {
                influences: vec![Influence {
                    bone: 9,
                    weight: 0.5,
                }],
            },
        ];
        let codes: Vec<&str> = validate_weights(&weights, 4, 4)
            .iter()
            .map(|i| i.code())
            .collect();
        assert!(codes.contains(&"SKIN_EMPTY_VERTEX"));
        assert!(codes.contains(&"SKIN_BONE_RANGE"));
        assert!(codes.contains(&"SKIN_SUM_NOT_ONE"));
        let stats = influence_stats(&weights, 4);
        assert_eq!(stats.unused_bones, vec![1, 2, 3]);
    }
}
