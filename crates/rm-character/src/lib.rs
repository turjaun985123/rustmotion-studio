//! glTF/GLB character importing, skeletal animation, and
//! deterministic CPU skinning.
//!
//! Phase 2 decision (see docs/ARCHITECTURE.md): RustMotion owns its
//! glTF pipeline instead of embedding Bevy. One renderer draws
//! primitives and characters, pose evaluation is a pure function of
//! exact frame + fps (chunked CI rendering depends on it), and
//! there is no engine compile weight or wgpu-version coupling.
//! GPU skinning can replace the CPU path later behind this API.
//!
//! Unsupported glTF features (Draco, sparse accessors,
//! unknown required extensions, animated morph weights, ...) are typed
//! errors at load time — the loader never silently renders wrong.
#![forbid(unsafe_code)]

mod gltf;
pub mod math;
pub mod rigging;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_autorig;
pub mod pack_control_rig;
pub mod pack_facial;
pub mod pack_retarget;
pub mod pack_skeleton;
pub mod pack_skinning;

// Domain D fix wiring: write-all remaining-cell pack
// (docs/mega/w-d-cells.md, audit docs/mega/fix-d-audit.md).
pub mod domain_d_registry;
pub mod write_d_d01_skeleton;
pub mod write_d_d02_skinning;
pub mod write_d_d03_control_rig;
pub mod write_d_d04_autorig;
pub mod write_d_d06_retarget;
pub mod write_d_d07_facial;

use std::path::Path;

use rm_animation::LoopMode;
use rm_core::ActionClip;
use serde::Serialize;

use math::{lerp3, normalize3, quat_normalize, quat_slerp, Mat4, Quat, QUAT_IDENTITY};

#[derive(Debug, thiserror::Error)]
pub enum CharacterError {
    #[error("cannot read model {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid glTF model: {0}")]
    Invalid(String),
    #[error("unsupported glTF feature: {0}")]
    Unsupported(String),
}

pub(crate) fn invalid(msg: impl Into<String>) -> CharacterError {
    CharacterError::Invalid(msg.into())
}

pub(crate) fn unsupported(msg: impl Into<String>) -> CharacterError {
    CharacterError::Unsupported(msg.into())
}

/// Node transform: translation, rotation quaternion (xyzw), scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trs {
    pub translation: [f32; 3],
    pub rotation: Quat,
    pub scale: [f32; 3],
}

impl Default for Trs {
    fn default() -> Self {
        Trs {
            translation: [0.0; 3],
            rotation: QUAT_IDENTITY,
            scale: [1.0; 3],
        }
    }
}

impl Trs {
    pub fn to_mat4(self) -> Mat4 {
        Mat4::from_trs(self.translation, self.rotation, self.scale)
    }

    /// Blend two poses: lerp translation/scale, slerp rotation.
    pub fn blend(self, other: Trs, t: f32) -> Trs {
        Trs {
            translation: lerp3(self.translation, other.translation, t),
            rotation: quat_slerp(self.rotation, other.rotation, t),
            scale: lerp3(self.scale, other.scale, t),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub children: Vec<usize>,
    pub rest: Trs,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    /// Wave 10 morph-target weights (glTF node.weights);
    /// overrides mesh weights when present.
    pub morph_weights: Option<Vec<f32>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlphaMode {
    Opaque,
    Mask {
        cutoff: f32,
    },
    /// Wave 3: alpha-blend transparency, sorted back-to-front.
    Blend,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: String,
    /// Linear-space RGBA (glTF baseColorFactor is linear).
    pub base_color: [f32; 4],
    /// Index into `Model::textures`.
    pub base_color_texture: Option<usize>,
    pub double_sided: bool,
    pub alpha_mode: AlphaMode,
    /// Wave 3 PBR factors (glTF defaults metallic 1, roughness 1
    /// when the file omits them; Fox ships 0 / 0.58).
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    /// Wave 11 texture slots (indices into `Model::textures`):
    /// tangent-space normal, occlusion (R), emissive (sRGB),
    /// metallic-roughness (G=roughness, B=metallic).
    pub normal_texture: Option<usize>,
    pub occlusion_texture: Option<usize>,
    pub emissive_texture: Option<usize>,
    pub metallic_roughness_texture: Option<usize>,
    pub normal_scale: f32,
    pub occlusion_strength: f32,
    /// KHR_materials_clearcoat / _sheen / _transmission /
    /// _ior / _specular factors when present (Wave 11).
    pub clearcoat: f32,
    pub clearcoat_roughness: f32,
    pub sheen: f32,
    pub transmission: f32,
    pub ior: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextureImage {
    pub width: u32,
    pub height: u32,
    /// Tight RGBA8 rows, sRGB-encoded (glTF base color space).
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Primitive {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Linear-space vertex colors.
    pub colors: Option<Vec<[f32; 4]>>,
    pub joints: Option<Vec<[u16; 4]>>,
    pub weights: Option<Vec<[f32; 4]>>,
    pub indices: Vec<u32>,
    pub material: Option<usize>,
    /// Wave 10 morph targets (position/normal deltas).
    pub morph_targets: Vec<MorphTarget>,
}

/// One morph target: per-vertex deltas blended by weight
/// before skinning (RM-1237).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MorphTarget {
    /// glTF extras.targetNames entry (Wave 13 facial/
    /// corrective channels address morphs by name).
    pub name: String,
    pub position_deltas: Vec<[f32; 3]>,
    pub normal_deltas: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub primitives: Vec<Primitive>,
    /// Default morph weights (glTF mesh.weights).
    pub weights: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub joints: Vec<usize>,
    pub inverse_bind_matrices: Vec<Mat4>,
    pub skeleton: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Linear,
    Step,
    CubicSpline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelPath {
    Translation,
    Rotation,
    Scale,
    /// Wave 18: animated morph-target weights. Values live in
    /// `Channel::weights` (flat, `weight_stride` per key).
    Weights,
}

/// One animation channel. `values` holds vec4s (translation/scale
/// use xyz); cubic-spline channels store three values per key
/// (in-tangent, value, out-tangent) per the glTF specification.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub node: usize,
    pub path: ChannelPath,
    pub interpolation: Interpolation,
    pub times: Vec<f32>,
    pub values: Vec<[f32; 4]>,
    /// Morph weights (Weights path only): flat values,
    /// `weight_stride` targets per key (x3 for cubic spline).
    pub weights: Vec<f32>,
    pub weight_stride: usize,
}

impl Channel {
    fn key_value(&self, key: usize) -> [f32; 4] {
        match self.interpolation {
            Interpolation::CubicSpline => self.values[key * 3 + 1],
            _ => self.values[key],
        }
    }

    /// Sample at a clip-local time (clamped to the keyed range).
    pub fn sample(&self, time: f32) -> [f32; 4] {
        let keys = self.times.len();
        if keys == 0 {
            return [0.0; 4];
        }
        if keys == 1 || time <= self.times[0] {
            return self.key_value(0);
        }
        if time >= self.times[keys - 1] {
            return self.key_value(keys - 1);
        }
        let idx = self.times.partition_point(|t| *t <= time);
        let (t0, t1) = (self.times[idx - 1], self.times[idx]);
        let dt = t1 - t0;
        let u = if dt > 0.0 { (time - t0) / dt } else { 0.0 };
        match self.interpolation {
            Interpolation::Step => self.key_value(idx - 1),
            Interpolation::Linear => {
                let a = self.key_value(idx - 1);
                let b = self.key_value(idx);
                if self.path == ChannelPath::Rotation {
                    quat_slerp(a, b, u)
                } else {
                    [
                        a[0] + (b[0] - a[0]) * u,
                        a[1] + (b[1] - a[1]) * u,
                        a[2] + (b[2] - a[2]) * u,
                        a[3] + (b[3] - a[3]) * u,
                    ]
                }
            }
            Interpolation::CubicSpline => {
                // Cubic Hermite per glTF spec: tangents are scaled
                // by the segment duration.
                let p0 = self.values[(idx - 1) * 3 + 1];
                let m0 = self.values[(idx - 1) * 3 + 2];
                let p1 = self.values[idx * 3 + 1];
                let m1 = self.values[idx * 3];
                let u2 = u * u;
                let u3 = u2 * u;
                let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
                let h10 = u3 - 2.0 * u2 + u;
                let h01 = -2.0 * u3 + 3.0 * u2;
                let h11 = u3 - u2;
                let mut out = [0.0f32; 4];
                for i in 0..4 {
                    out[i] = h00 * p0[i] + h10 * dt * m0[i] + h01 * p1[i] + h11 * dt * m1[i];
                }
                if self.path == ChannelPath::Rotation {
                    quat_normalize(out)
                } else {
                    out
                }
            }
        }
    }
}

impl Channel {
    /// Sample morph weights at a clip-local time (Weights
    /// path; empty for other paths).
    pub fn sample_weights(&self, time: f32) -> Vec<f32> {
        if self.path != ChannelPath::Weights || self.weight_stride == 0 || self.times.is_empty() {
            return Vec::new();
        }
        let stride = self.weight_stride;
        let per_key = match self.interpolation {
            Interpolation::CubicSpline => stride * 3,
            _ => stride,
        };
        let key = |k: usize| -> Vec<f32> {
            let base = match self.interpolation {
                Interpolation::CubicSpline => k * per_key + stride,
                _ => k * per_key,
            };
            (0..stride)
                .map(|i| self.weights.get(base + i).copied().unwrap_or(0.0))
                .collect()
        };
        let keys = self.times.len();
        if keys == 1 || time <= self.times[0] {
            return key(0);
        }
        if time >= self.times[keys - 1] {
            return key(keys - 1);
        }
        let idx = self.times.partition_point(|t| *t <= time);
        let (t0, t1) = (self.times[idx - 1], self.times[idx]);
        let dt = t1 - t0;
        let u = if dt > 0.0 { (time - t0) / dt } else { 0.0 };
        match self.interpolation {
            Interpolation::Step => key(idx - 1),
            Interpolation::Linear => {
                let a = key(idx - 1);
                let b = key(idx);
                a.iter()
                    .zip(b.iter())
                    .map(|(x, y)| x + (y - x) * u)
                    .collect()
            }
            Interpolation::CubicSpline => {
                let u2 = u * u;
                let u3 = u2 * u;
                let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
                let h10 = u3 - 2.0 * u2 + u;
                let h01 = -2.0 * u3 + 3.0 * u2;
                let h11 = u3 - u2;
                (0..stride)
                    .map(|i| {
                        let p0 = self
                            .weights
                            .get((idx - 1) * per_key + stride + i)
                            .copied()
                            .unwrap_or(0.0);
                        let m0 = self
                            .weights
                            .get((idx - 1) * per_key + 2 * stride + i)
                            .copied()
                            .unwrap_or(0.0);
                        let p1 = self
                            .weights
                            .get(idx * per_key + stride + i)
                            .copied()
                            .unwrap_or(0.0);
                        let m1 = self.weights.get(idx * per_key + i).copied().unwrap_or(0.0);
                        h00 * p0 + h10 * dt * m0 + h01 * p1 + h11 * dt * m1
                    })
                    .collect()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub name: String,
    /// Duration in seconds (max channel end time).
    pub duration: f32,
    pub channels: Vec<Channel>,
}

/// A loaded character model: hierarchy, meshes, materials, skins,
/// and animation clips, ready for deterministic pose evaluation.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub nodes: Vec<Node>,
    /// Scene root node indices.
    pub roots: Vec<usize>,
    /// Parent of each node (None for roots / unreferenced).
    pub parents: Vec<Option<usize>>,
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<TextureImage>,
    pub skins: Vec<Skin>,
    pub clips: Vec<Clip>,
}

/// One posed vertex in model space, ready for the renderer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Linear-space vertex color (white when the mesh has none).
    pub color: [f32; 4],
}

/// One posed primitive in model space. The renderer applies the
/// character placement transform on top.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawPrimitive {
    pub vertices: Vec<DrawVertex>,
    pub indices: Vec<u32>,
    pub material: Option<usize>,
}

/// Pose of every node at one instant.
pub type Pose = Vec<Trs>;

impl Model {
    /// Load a `.glb` or `.gltf` file. External buffers/images of a
    /// `.gltf` resolve relative to the file's directory.
    pub fn load(path: &Path) -> Result<Model, CharacterError> {
        gltf::load(path)
    }

    pub fn clip(&self, name: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.name == name)
    }

    pub fn rest_pose(&self) -> Pose {
        self.nodes.iter().map(|n| n.rest).collect()
    }

    /// Sample one clip at a clip-local time in seconds (clamped).
    /// Nodes the clip does not drive keep their rest transform.
    pub fn sample_clip(&self, clip: &Clip, time: f32) -> Pose {
        let mut pose = self.rest_pose();
        for channel in &clip.channels {
            if channel.node >= pose.len() {
                continue;
            }
            let value = channel.sample(time);
            match channel.path {
                ChannelPath::Translation => {
                    pose[channel.node].translation = [value[0], value[1], value[2]]
                }
                ChannelPath::Rotation => pose[channel.node].rotation = quat_normalize(value),
                ChannelPath::Scale => pose[channel.node].scale = [value[0], value[1], value[2]],
                // Morph weights ride alongside the pose; see
                // `clip_morph_weights`.
                ChannelPath::Weights => {}
            }
        }
        pose
    }

    /// Animated morph weights for one clip at a time:
    /// (node index, weights per target). Wave 18.
    pub fn clip_morph_weights(&self, clip: &Clip, time: f32) -> Vec<(usize, Vec<f32>)> {
        clip.channels
            .iter()
            .filter(|c| c.path == ChannelPath::Weights)
            .map(|c| (c.node, c.sample_weights(time)))
            .collect()
    }

    /// Animated morph weights for an action timeline at a
    /// frame (active action, blend-in crossfade like poses).
    pub fn actions_morph_weights(
        &self,
        actions: &[ActionClip],
        frame: u64,
        fps: u32,
    ) -> Vec<(usize, Vec<f32>)> {
        let mut sorted: Vec<&ActionClip> = actions.iter().collect();
        sorted.sort_by_key(|a| a.start_frame);
        if sorted.is_empty() {
            return Vec::new();
        }
        let weights_at = |action: &ActionClip, at: u64| -> Vec<(usize, Vec<f32>)> {
            let Some(clip) = self.clip(&action.clip) else {
                return Vec::new();
            };
            let effective = at.min(action.end_frame().saturating_sub(1).max(action.start_frame));
            let elapsed =
                (effective.saturating_sub(action.start_frame)) as f32 / fps as f32 * action.speed;
            let time = Self::map_clip_time(clip, elapsed, action.loop_mode);
            self.clip_morph_weights(clip, time)
        };
        if frame < sorted[0].start_frame {
            return weights_at(sorted[0], sorted[0].start_frame);
        }
        let current_idx = sorted
            .iter()
            .rposition(|a| a.start_frame <= frame)
            .unwrap_or(0);
        let current = sorted[current_idx];
        let current_weights = weights_at(current, frame);
        if current.blend_in_frames > 0 && frame < current.start_frame + current.blend_in_frames {
            let t = ((frame - current.start_frame) as f32 / current.blend_in_frames as f32)
                .clamp(0.0, 1.0);
            let t = t * t * (3.0 - 2.0 * t);
            let previous = if current_idx == 0 {
                Vec::new()
            } else {
                weights_at(sorted[current_idx - 1], frame)
            };
            let mut merged: Vec<(usize, Vec<f32>)> = Vec::new();
            for (node, weights) in &current_weights {
                let prev = previous
                    .iter()
                    .find(|(n, _)| n == node)
                    .map(|(_, w)| w.clone())
                    .unwrap_or_else(|| vec![0.0; weights.len()]);
                merged.push((
                    *node,
                    weights
                        .iter()
                        .enumerate()
                        .map(|(i, w)| {
                            let p = prev.get(i).copied().unwrap_or(0.0);
                            p + (w - p) * t
                        })
                        .collect(),
                ));
            }
            merged
        } else {
            current_weights
        }
    }

    /// Map an action-local elapsed time through its loop mode into
    /// clip-local time.
    fn map_clip_time(clip: &Clip, elapsed: f32, loop_mode: LoopMode) -> f32 {
        let duration = clip.duration;
        if duration <= 0.0 {
            return 0.0;
        }
        match loop_mode {
            LoopMode::Once => elapsed.clamp(0.0, duration),
            LoopMode::Loop => elapsed.rem_euclid(duration),
            LoopMode::PingPong => {
                let cycle = elapsed.rem_euclid(2.0 * duration);
                if cycle <= duration {
                    cycle
                } else {
                    2.0 * duration - cycle
                }
            }
        }
    }

    fn sample_action(&self, action: &ActionClip, frame: u64, fps: u32) -> Pose {
        let Some(clip) = self.clip(&action.clip) else {
            // Validation rejects unknown clips before rendering;
            // stay total here rather than panicking.
            return self.rest_pose();
        };
        // After the action ends, hold its final frame's pose.
        let effective = frame.min(action.end_frame().saturating_sub(1).max(action.start_frame));
        let elapsed =
            (effective.saturating_sub(action.start_frame)) as f32 / fps as f32 * action.speed;
        let time = Self::map_clip_time(clip, elapsed, action.loop_mode);
        self.sample_clip(clip, time)
    }

    /// Evaluate a character's action timeline at an exact frame.
    ///
    /// `actions` are this character's actions (any order). The
    /// active action is the last one that has started; during its
    /// `blend_in_frames` the pose crossfades from the previous
    /// action (or rest pose). Before the first action, its opening
    /// pose holds; after the last, its closing pose holds. With
    /// `root_motion` false, horizontal translation of scene roots
    /// and top-level joints is pinned to rest (in-place animation;
    /// vertical bob and hip sway are preserved).
    ///
    /// Pure function of frame: rendering frame 50 alone produces
    /// the identical pose to frame 50 inside a sequence.
    pub fn evaluate_actions(
        &self,
        actions: &[ActionClip],
        frame: u64,
        fps: u32,
        root_motion: bool,
    ) -> Pose {
        let mut sorted: Vec<&ActionClip> = actions.iter().collect();
        sorted.sort_by_key(|a| a.start_frame);
        let mut pose = if sorted.is_empty() {
            self.rest_pose()
        } else if frame < sorted[0].start_frame {
            self.sample_action(sorted[0], sorted[0].start_frame, fps)
        } else {
            let current_idx = sorted
                .iter()
                .rposition(|a| a.start_frame <= frame)
                .unwrap_or(0);
            let current = sorted[current_idx];
            let current_pose = self.sample_action(current, frame, fps);
            if current.blend_in_frames > 0 && frame < current.start_frame + current.blend_in_frames
            {
                let weight = (frame - current.start_frame) as f32 / current.blend_in_frames as f32;
                let weight = weight.clamp(0.0, 1.0);
                let weight = weight * weight * (3.0 - 2.0 * weight);
                let previous_pose = if current_idx == 0 {
                    self.rest_pose()
                } else {
                    self.sample_action(sorted[current_idx - 1], frame, fps)
                };
                previous_pose
                    .iter()
                    .zip(current_pose.iter())
                    .map(|(a, b)| a.blend(*b, weight))
                    .collect()
            } else {
                current_pose
            }
        };

        if !root_motion {
            for node in self.root_motion_nodes() {
                pose[node].translation[0] = self.nodes[node].rest.translation[0];
                pose[node].translation[2] = self.nodes[node].rest.translation[2];
            }
        }
        pose
    }

    /// Evaluate a Wave 12 pose plan: weighted clips (state
    /// machine / blend tree / crossfade) blended by weight,
    /// then additive joint rotations. Deterministic pure
    /// function of the plan.
    pub fn evaluate_pose_plan(
        &self,
        plan: &rm_core::animation::PosePlan,
        root_motion: bool,
    ) -> Pose {
        let total_weight: f32 = plan.clips.iter().map(|c| c.weight.max(0.0)).sum();
        let mut pose = self.rest_pose();
        if total_weight > 0.0 {
            // Weighted blend: start from the first clip, then
            // blend in the rest with renormalized weights.
            let mut accumulated = 0.0f32;
            for weighted in &plan.clips {
                let weight = weighted.weight.max(0.0) / total_weight;
                if weight <= 0.0 {
                    continue;
                }
                let clip_pose = match self.clip(&weighted.clip) {
                    Some(clip) => {
                        let time =
                            Self::map_clip_time(clip, weighted.local_seconds, weighted.loop_mode);
                        self.sample_clip(clip, time)
                    }
                    None => self.rest_pose(),
                };
                if accumulated == 0.0 {
                    pose = clip_pose;
                    accumulated = weight;
                } else {
                    let t = weight / (accumulated + weight);
                    pose = pose
                        .iter()
                        .zip(clip_pose.iter())
                        .map(|(a, b)| a.blend(*b, t))
                        .collect();
                    accumulated += weight;
                }
            }
        }
        // Additive joint overlays (head-look etc.): rotate the
        // named joint (exact name, else first containing it,
        // case-insensitive) by the euler offset * weight.
        for additive in &plan.additive_joints {
            let index = self
                .nodes
                .iter()
                .position(|n| n.name == additive.joint)
                .or_else(|| {
                    self.nodes.iter().position(|n| {
                        n.name
                            .to_lowercase()
                            .contains(&additive.joint.to_lowercase())
                    })
                });
            if let Some(index) = index {
                let scaled = [
                    additive.rotation_euler_deg[0] * additive.weight,
                    additive.rotation_euler_deg[1] * additive.weight,
                    additive.rotation_euler_deg[2] * additive.weight,
                ];
                let delta = rm_animation::euler_deg_to_quat(scaled);
                pose[index].rotation =
                    quat_normalize(rm_animation::quat_mul(pose[index].rotation, delta));
            }
        }
        if !root_motion {
            for node in self.root_motion_nodes() {
                pose[node].translation[0] = self.nodes[node].rest.translation[0];
                pose[node].translation[2] = self.nodes[node].rest.translation[2];
            }
        }
        pose
    }

    /// Extracted root-motion offset for a pose plan
    /// (RM-1316): weighted root translation relative to rest.
    pub fn root_motion_offset(&self, plan: &rm_core::animation::PosePlan) -> [f32; 3] {
        let pose = self.evaluate_pose_plan(plan, true);
        let mut offset = [0.0f32; 3];
        for node in self.root_motion_nodes() {
            for axis in 0..3 {
                offset[axis] +=
                    pose[node].translation[axis] - self.nodes[node].rest.translation[axis];
            }
        }
        offset
    }

    /// Deterministic pose hash (RM-1345).
    pub fn pose_hash(pose: &Pose) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for trs in pose {
            for value in trs
                .translation
                .iter()
                .chain(trs.rotation.iter())
                .chain(trs.scale.iter())
            {
                for byte in value.to_bits().to_le_bytes() {
                    hash ^= byte as u64;
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        hash
    }

    /// Import a glTF clip into the unified animation model
    /// (RM-1328): one typed track per channel targeting
    /// `<owner>.joint:<node>.<property>`.
    pub fn clip_to_anim_clip(
        &self,
        clip_name: &str,
        owner: &str,
        fps: u32,
    ) -> Option<rm_animation::AnimClip> {
        let clip = self.clip(clip_name)?;
        let mut tracks = Vec::new();
        for channel in &clip.channels {
            let node_name = self
                .nodes
                .get(channel.node)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| format!("node{}", channel.node));
            let (property, interpolation) = match channel.path {
                ChannelPath::Translation => ("translation", channel.interpolation),
                ChannelPath::Rotation => ("rotation_quat", channel.interpolation),
                ChannelPath::Scale => ("scale", channel.interpolation),
                ChannelPath::Weights => continue,
            };
            let keys: Vec<rm_animation::AnimKey> = channel
                .times
                .iter()
                .enumerate()
                .map(|(i, time)| {
                    let value = channel.key_value(i);
                    let anim_value = match channel.path {
                        ChannelPath::Rotation => rm_animation::AnimValue::Quat(value),
                        _ => rm_animation::AnimValue::Vec3([value[0], value[1], value[2]]),
                    };
                    let mut key = rm_animation::AnimKey::new(*time as f64, anim_value);
                    key.id = format!("{clip_name}-{node_name}-{property}-{i}");
                    key.interpolation = match interpolation {
                        Interpolation::Step => rm_animation::Interpolation::Stepped,
                        Interpolation::Linear => rm_animation::Interpolation::Linear,
                        Interpolation::CubicSpline => rm_animation::Interpolation::Cubic,
                    };
                    key
                })
                .collect();
            tracks.push(rm_animation::AnimTrack {
                id: format!("{clip_name}-{node_name}-{property}"),
                name: format!("{node_name} {property}"),
                target: format!("{owner}.joint:{node_name}.{property}"),
                keys,
                pre_infinity: rm_animation::InfinityMode::Constant,
                post_infinity: rm_animation::InfinityMode::Constant,
                muted: false,
            });
        }
        Some(rm_animation::AnimClip {
            id: clip_name.to_string(),
            name: clip_name.to_string(),
            owner: owner.to_string(),
            start_frame: 0,
            end_frame: (clip.duration * fps.max(1) as f32).round() as u64,
            loop_mode: LoopMode::Loop,
            tracks,
            events: Vec::new(),
        })
    }

    /// Nodes whose horizontal translation counts as root motion:
    /// scene roots and joints whose parent is not itself a joint.
    fn root_motion_nodes(&self) -> Vec<usize> {
        let mut nodes: Vec<usize> = self.roots.clone();
        for skin in &self.skins {
            for &joint in &skin.joints {
                let parent_is_joint = self.parents[joint]
                    .map(|p| skin.joints.contains(&p))
                    .unwrap_or(false);
                if !parent_is_joint && !nodes.contains(&joint) {
                    nodes.push(joint);
                }
            }
        }
        nodes
    }

    /// Global transform of every node for a pose.
    pub fn global_transforms(&self, pose: &Pose) -> Vec<Mat4> {
        let mut globals = vec![Mat4::identity(); self.nodes.len()];
        let mut done = vec![false; self.nodes.len()];
        // Roots first, then children; nodes unreachable from the
        // scene (e.g. joints under a skeleton root that is in the
        // scene) are covered because parents chain up to a root.
        fn visit(
            model: &Model,
            pose: &Pose,
            node: usize,
            parent: Mat4,
            globals: &mut [Mat4],
            done: &mut [bool],
            depth: usize,
        ) {
            if done[node] || depth > model.nodes.len() {
                return;
            }
            let global = parent.multiply(pose[node].to_mat4());
            globals[node] = global;
            done[node] = true;
            for &child in &model.nodes[node].children {
                if child < model.nodes.len() {
                    visit(model, pose, child, global, globals, done, depth + 1);
                }
            }
        }
        for &root in &self.roots {
            if root < self.nodes.len() {
                visit(
                    self,
                    pose,
                    root,
                    Mat4::identity(),
                    &mut globals,
                    &mut done,
                    0,
                );
            }
        }
        // Any node not reached (defensive): treat as its own root.
        for node in 0..self.nodes.len() {
            if !done[node] {
                visit(
                    self,
                    pose,
                    node,
                    Mat4::identity(),
                    &mut globals,
                    &mut done,
                    0,
                );
            }
        }
        globals
    }

    /// CPU-skin every mesh primitive for a pose into model-space
    /// draw primitives. Skinned vertices blend up to 4 joints
    /// (weights renormalized; zero total weight falls back to the
    /// mesh node's transform). Unskinned primitives use their node
    /// transform. Normals are transformed and renormalized.
    pub fn skin(&self, pose: &Pose) -> Vec<DrawPrimitive> {
        self.skin_with(pose, &rigging::SkinOptions::default())
    }

    /// CPU-skin with Wave 13 options: LBS or dual-quaternion
    /// deformation, weight visualization coloring, and named
    /// morph-weight overrides (facial/corrective channels).
    pub fn skin_with(&self, pose: &Pose, options: &rigging::SkinOptions) -> Vec<DrawPrimitive> {
        let globals = self.global_transforms(pose);
        let mut out = Vec::new();
        for (node_index, node) in self.nodes.iter().enumerate() {
            let Some(mesh_index) = node.mesh else {
                continue;
            };
            let Some(mesh) = self.meshes.get(mesh_index) else {
                continue;
            };
            let skin = node.skin.and_then(|s| self.skins.get(s));
            // Joint matrices: global joint transform * inverse bind.
            let joint_matrices: Vec<Mat4> = match skin {
                Some(skin) => skin
                    .joints
                    .iter()
                    .zip(skin.inverse_bind_matrices.iter())
                    .map(|(&joint, inverse_bind)| {
                        globals
                            .get(joint)
                            .copied()
                            .unwrap_or_else(Mat4::identity)
                            .multiply(*inverse_bind)
                    })
                    .collect(),
                None => Vec::new(),
            };
            let animated_weights: Option<&Vec<f32>> = options
                .animated_morph_weights
                .iter()
                .find(|(n, _)| *n == node_index)
                .map(|(_, w)| w);
            let base_morph_weights: &[f32] = match animated_weights {
                Some(weights) => weights,
                None => match &node.morph_weights {
                    Some(weights) => weights,
                    None => &mesh.weights,
                },
            };
            // Wave 13: named morph overrides (facial/corrective)
            // replace the authored weight for matching targets.
            let joint_names: Vec<String> = match skin {
                Some(skin) => skin
                    .joints
                    .iter()
                    .map(|&joint| {
                        self.nodes
                            .get(joint)
                            .map(|n| n.name.clone())
                            .unwrap_or_default()
                    })
                    .collect(),
                None => Vec::new(),
            };
            for primitive in &mesh.primitives {
                let morph_weights: Vec<f32> = primitive
                    .morph_targets
                    .iter()
                    .enumerate()
                    .map(|(index, target)| {
                        options
                            .morph_overrides
                            .iter()
                            .find(|(name, _)| name == &target.name && !target.name.is_empty())
                            .map(|(_, weight)| *weight)
                            .unwrap_or_else(|| {
                                base_morph_weights.get(index).copied().unwrap_or(0.0)
                            })
                    })
                    .collect();
                let vertices = primitive
                    .positions
                    .iter()
                    .enumerate()
                    .map(|(i, base_position)| {
                        // Morph blend (RM-1237): weighted deltas
                        // applied before skinning, as in Three.js.
                        let mut morphed = *base_position;
                        let mut morphed_normal = primitive.normals[i];
                        for (target, weight) in
                            primitive.morph_targets.iter().zip(morph_weights.iter())
                        {
                            if *weight == 0.0 {
                                continue;
                            }
                            if let Some(delta) = target.position_deltas.get(i) {
                                for axis in 0..3 {
                                    morphed[axis] += delta[axis] * weight;
                                }
                            }
                            if let Some(delta) = target.normal_deltas.get(i) {
                                for axis in 0..3 {
                                    morphed_normal[axis] += delta[axis] * weight;
                                }
                            }
                        }
                        let influences: Vec<(usize, f32)> =
                            match (&primitive.joints, &primitive.weights) {
                                (Some(joints), Some(weights)) if !joint_matrices.is_empty() => (0
                                    ..4)
                                    .filter(|&k| weights[i][k] > 0.0)
                                    .map(|k| (joints[i][k] as usize, weights[i][k]))
                                    .collect(),
                                _ => Vec::new(),
                            };
                        let total: f32 = influences.iter().map(|(_, w)| *w).sum();
                        let (position, normal) = if total > 0.0 {
                            let matrices: Vec<[f32; 16]> =
                                joint_matrices.iter().map(|m| m.0).collect();
                            match options.mode {
                                rm_core::rig::SkinningMode::LinearBlend => {
                                    let pairs: Vec<(Mat4, f32)> = influences
                                        .iter()
                                        .map(|(joint, weight)| {
                                            (
                                                joint_matrices
                                                    .get(*joint)
                                                    .copied()
                                                    .unwrap_or_else(Mat4::identity),
                                                weight / total,
                                            )
                                        })
                                        .collect();
                                    let matrix = Mat4::blend(&pairs);
                                    (
                                        matrix.transform_point(morphed),
                                        normalize3(matrix.transform_vector(morphed_normal)),
                                    )
                                }
                                rm_core::rig::SkinningMode::DualQuaternion => {
                                    let position =
                                        rm_core::rig::dq_transform(morphed, &matrices, &influences);
                                    // Normal via blended DQ rotation.
                                    let mut real = [0.0f32; 4];
                                    for (joint, weight) in &influences {
                                        let dq = rm_core::rig::DualQuat::from_matrix(
                                            matrices
                                                .get(*joint)
                                                .copied()
                                                .unwrap_or_else(rm_core::rig::mat_identity),
                                        );
                                        let w = weight / total;
                                        for axis in 0..4 {
                                            real[axis] += dq.real[axis] * w;
                                        }
                                    }
                                    let normal = normalize3(rm_core::rig::quat_rotate(
                                        rm_core::rig::quat_norm(real),
                                        morphed_normal,
                                    ));
                                    (position, normal)
                                }
                            }
                        } else {
                            (
                                globals[node_index].transform_point(morphed),
                                normalize3(globals[node_index].transform_vector(morphed_normal)),
                            )
                        };
                        // Wave 13 weight visualization (RM-1371):
                        // heat color of the viewed bone's weight.
                        let color = match &options.weight_view_bone {
                            Some(view_bone) => {
                                let weight = influences
                                    .iter()
                                    .filter(|(joint, _)| {
                                        joint_names.get(*joint).map(String::as_str)
                                            == Some(view_bone.as_str())
                                    })
                                    .map(|(_, w)| *w)
                                    .sum::<f32>()
                                    / total.max(1e-9);
                                rm_core::rig::weight_color(weight)
                            }
                            None => primitive
                                .colors
                                .as_ref()
                                .map(|colors| colors[i])
                                .unwrap_or([1.0, 1.0, 1.0, 1.0]),
                        };
                        DrawVertex {
                            position,
                            normal,
                            uv: primitive
                                .uvs
                                .as_ref()
                                .map(|uvs| uvs[i])
                                .unwrap_or([0.0, 0.0]),
                            color,
                        }
                    })
                    .collect();
                out.push(DrawPrimitive {
                    vertices,
                    indices: primitive.indices.clone(),
                    material: primitive.material,
                });
            }
        }
        out
    }

    /// Axis-aligned bounds of the rest pose in model space
    /// (min, max), or None for a model with no vertices.
    pub fn rest_bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let pose = self.rest_pose();
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        let mut any = false;
        for primitive in self.skin(&pose) {
            for vertex in &primitive.vertices {
                any = true;
                for axis in 0..3 {
                    min[axis] = min[axis].min(vertex.position[axis]);
                    max[axis] = max[axis].max(vertex.position[axis]);
                }
            }
        }
        if any {
            Some((min, max))
        } else {
            None
        }
    }

    /// Machine-readable asset manifest for AI agents / CLI inspect.
    pub fn inspect(&self) -> InspectReport {
        let mut joint_names: Vec<String> = Vec::new();
        for skin in &self.skins {
            for &joint in &skin.joints {
                if let Some(node) = self.nodes.get(joint) {
                    if !joint_names.contains(&node.name) {
                        joint_names.push(node.name.clone());
                    }
                }
            }
        }
        let (mut vertices, mut triangles) = (0usize, 0usize);
        for mesh in &self.meshes {
            for primitive in &mesh.primitives {
                vertices += primitive.positions.len();
                triangles += primitive.indices.len() / 3;
            }
        }
        let morph_targets = self
            .meshes
            .iter()
            .flat_map(|m| m.primitives.iter())
            .map(|p| p.morph_targets.len())
            .sum();
        InspectReport {
            nodes: self.nodes.len(),
            joints: joint_names,
            meshes: self.meshes.len(),
            materials: self.materials.iter().map(|m| m.name.clone()).collect(),
            textures: self
                .textures
                .iter()
                .map(|t| TextureInfo {
                    width: t.width,
                    height: t.height,
                })
                .collect(),
            vertices,
            triangles,
            morph_targets,
            clips: self
                .clips
                .iter()
                .map(|c| ClipInfo {
                    name: c.name.clone(),
                    duration_seconds: c.duration,
                    channels: c.channels.len(),
                })
                .collect(),
            rest_bounds: self.rest_bounds().map(|(min, max)| BoundsInfo { min, max }),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ClipInfo {
    pub name: String,
    pub duration_seconds: f32,
    pub channels: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TextureInfo {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoundsInfo {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Debug, Clone, Serialize)]
pub struct InspectReport {
    pub nodes: usize,
    pub joints: Vec<String>,
    pub meshes: usize,
    pub materials: Vec<String>,
    pub textures: Vec<TextureInfo>,
    pub vertices: usize,
    pub triangles: usize,
    pub morph_targets: usize,
    pub clips: Vec<ClipInfo>,
    pub rest_bounds: Option<BoundsInfo>,
}

/// Check that every action's clip exists in the model. Called by
/// `rustmotion validate` so a typo'd clip name fails before render.
pub fn validate_actions(model: &Model, actions: &[ActionClip]) -> Result<(), CharacterError> {
    for action in actions {
        if model.clip(&action.clip).is_none() {
            let available: Vec<&str> = model.clips.iter().map(|c| c.name.as_str()).collect();
            return Err(invalid(format!(
                "character '{}' action references unknown clip '{}' (available: {})",
                action.character,
                action.clip,
                if available.is_empty() {
                    "none".to_string()
                } else {
                    available.join(", ")
                }
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_animation::LoopMode;

    fn action(clip: &str, start: u64, duration: u64, blend: u64) -> ActionClip {
        ActionClip {
            uid: String::new(),
            character: "hero".into(),
            clip: clip.into(),
            start_frame: start,
            duration_frames: duration,
            speed: 1.0,
            blend_in_frames: blend,
            loop_mode: LoopMode::Loop,
        }
    }

    /// Synthetic two-joint model: root joint at origin, tip joint
    /// 1 unit up; one vertex fully weighted to the tip.
    fn synthetic_model() -> Model {
        let nodes = vec![
            Node {
                name: "root".into(),
                children: vec![1],
                rest: Trs::default(),
                mesh: None,
                skin: None,
                morph_weights: None,
            },
            Node {
                name: "tip".into(),
                children: vec![],
                rest: Trs {
                    translation: [0.0, 1.0, 0.0],
                    ..Trs::default()
                },
                mesh: None,
                skin: None,
                morph_weights: None,
            },
            Node {
                name: "mesh".into(),
                children: vec![],
                rest: Trs::default(),
                mesh: Some(0),
                skin: Some(0),
                morph_weights: None,
            },
        ];
        // Inverse bind for tip: translate down 1.
        let inverse_tip = Mat4::from_trs([0.0, -1.0, 0.0], QUAT_IDENTITY, [1.0; 3]);
        Model {
            parents: vec![None, Some(0), None],
            roots: vec![0, 2],
            nodes,
            meshes: vec![Mesh {
                name: "m".into(),
                primitives: vec![Primitive {
                    positions: vec![[0.0, 2.0, 0.0]],
                    normals: vec![[0.0, 1.0, 0.0]],
                    uvs: None,
                    colors: None,
                    joints: Some(vec![[1, 0, 0, 0]]),
                    weights: Some(vec![[1.0, 0.0, 0.0, 0.0]]),
                    indices: vec![],
                    material: None,
                    morph_targets: vec![MorphTarget {
                        name: "bulge".into(),
                        position_deltas: vec![[0.0, 0.5, 0.0]],
                        normal_deltas: vec![[0.0, 0.0, 0.0]],
                    }],
                }],
                weights: vec![1.0],
            }],
            materials: vec![],
            textures: vec![],
            skins: vec![Skin {
                joints: vec![0, 1],
                inverse_bind_matrices: vec![Mat4::identity(), inverse_tip],
                skeleton: Some(0),
            }],
            clips: vec![Clip {
                name: "raise".into(),
                duration: 1.0,
                channels: vec![Channel {
                    node: 1,
                    path: ChannelPath::Translation,
                    interpolation: Interpolation::Linear,
                    times: vec![0.0, 1.0],
                    values: vec![[0.0, 1.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]],
                    weights: Vec::new(),
                    weight_stride: 0,
                }],
            }],
        }
    }

    #[test]
    fn skinning_moves_vertex_with_joint() {
        let model = synthetic_model();
        let rest = model.skin(&model.rest_pose());
        // Morph delta +0.5y at weight 1 (see morph test).
        assert_eq!(rest[0].vertices[0].position, [0.0, 2.5, 0.0]);

        let pose = model.evaluate_actions(&[action("raise", 0, 30, 0)], 15, 30, true);
        // Tip joint at y=2 at t=0.5s; vertex follows to y=3.
        let skinned = model.skin(&pose);
        let y = skinned[0].vertices[0].position[1];
        assert!((y - 3.5).abs() < 1e-5, "y={y}");
    }

    #[test]
    fn morph_targets_blend_before_skinning() {
        // Synthetic model: morph weight 1.0 adds +0.5y delta.
        let model = synthetic_model();
        let rest = model.skin(&model.rest_pose());
        assert_eq!(rest[0].vertices[0].position, [0.0, 2.5, 0.0]);
        assert_eq!(model.inspect().morph_targets, 1);
    }

    #[test]
    fn frame_evaluation_is_order_independent() {
        let model = synthetic_model();
        let actions = [action("raise", 0, 90, 0)];
        let direct = model.evaluate_actions(&actions, 50, 30, true);
        for frame in 0..50 {
            let _ = model.evaluate_actions(&actions, frame, 30, true);
        }
        let after_sequence = model.evaluate_actions(&actions, 50, 30, true);
        assert_eq!(direct, after_sequence);
        assert_eq!(
            model.skin(&direct)[0].vertices,
            model.skin(&after_sequence)[0].vertices
        );
    }

    #[test]
    fn loop_mode_wraps_clip_time() {
        let model = synthetic_model();
        let actions = [action("raise", 0, 90, 0)];
        // Clip is 1s; frame 45 at 30fps = 1.5s -> wraps to 0.5s,
        // same pose as frame 15.
        assert_eq!(
            model.evaluate_actions(&actions, 45, 30, true),
            model.evaluate_actions(&actions, 15, 30, true)
        );
    }

    #[test]
    fn cubic_spline_channel_matches_hermite() {
        let channel = Channel {
            node: 0,
            path: ChannelPath::Translation,
            interpolation: Interpolation::CubicSpline,
            times: vec![0.0, 1.0],
            values: vec![
                [0.0; 4],              // in-tangent key 0
                [0.0, 0.0, 0.0, 0.0],  // value key 0
                [0.0, 0.0, 0.0, 0.0],  // out-tangent key 0
                [0.0, 0.0, 0.0, 0.0],  // in-tangent key 1
                [10.0, 0.0, 0.0, 0.0], // value key 1
                [0.0; 4],              // out-tangent key 1
            ],
            weights: Vec::new(),
            weight_stride: 0,
        };
        // Zero tangents = smoothstep: midpoint is half the value.
        assert!((channel.sample(0.5)[0] - 5.0).abs() < 1e-5);
        assert_eq!(channel.sample(0.0)[0], 0.0);
        assert_eq!(channel.sample(1.0)[0], 10.0);
    }

    #[test]
    fn step_channel_holds_value() {
        let channel = Channel {
            node: 0,
            path: ChannelPath::Translation,
            interpolation: Interpolation::Step,
            times: vec![0.0, 1.0],
            values: vec![[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]],
            weights: Vec::new(),
            weight_stride: 0,
        };
        assert_eq!(channel.sample(0.99)[0], 1.0);
        assert_eq!(channel.sample(1.0)[0], 2.0);
    }

    #[test]
    fn morph_weights_channel_samples_and_skins() {
        // Wave 18: animated morph weights interpolate and
        // drive skinning through SkinOptions.
        let channel = Channel {
            node: 0,
            path: ChannelPath::Weights,
            interpolation: Interpolation::Linear,
            times: vec![0.0, 1.0],
            values: Vec::new(),
            weights: vec![0.0, 1.0, 1.0, 0.0],
            weight_stride: 2,
        };
        assert_eq!(channel.sample_weights(0.0), vec![0.0, 1.0]);
        assert_eq!(channel.sample_weights(0.5), vec![0.5, 0.5]);
        assert_eq!(channel.sample_weights(1.0), vec![1.0, 0.0]);
    }

    #[test]
    fn committed_fox_asset_parses_and_animates() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../projects/examples/character-walk/assets/Fox.glb");
        let model = Model::load(&path).expect("Fox.glb loads");
        let report = model.inspect();
        assert_eq!(report.joints.len(), 24);
        let clip_names: Vec<&str> = report.clips.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(clip_names, ["Survey", "Walk", "Run"]);
        assert!(report.vertices > 1000);
        assert_eq!(report.textures.len(), 1);

        let actions = [
            ActionClip {
                loop_mode: LoopMode::Once,
                ..action("Survey", 0, 30, 0)
            },
            action("Walk", 20, 70, 10),
        ];
        validate_actions(&model, &actions).expect("clips exist");
        let early = model.skin(&model.evaluate_actions(&actions, 5, 30, false));
        let mid = model.skin(&model.evaluate_actions(&actions, 50, 30, false));
        let early_pos = &early[0].vertices[0].position;
        let mid_pos = &mid[0].vertices[0].position;
        assert_ne!(early_pos, mid_pos, "character must actually move");
        // Frame-order determinism on the real asset.
        let direct = model.evaluate_actions(&actions, 50, 30, false);
        for frame in 0..50 {
            let _ = model.evaluate_actions(&actions, frame, 30, false);
        }
        assert_eq!(model.evaluate_actions(&actions, 50, 30, false), direct);
        // Unknown clip is a validation error naming the clip.
        assert!(validate_actions(&model, &[action("Dance", 0, 30, 0)]).is_err());
    }
}
