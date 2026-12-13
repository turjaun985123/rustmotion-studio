//! Wave 13 rig bridge (RM-1351..1400): glTF model -> versioned
//! rig, deterministic rig evaluation over an animated pose
//! (pose-library blends, facial channels, IK chains,
//! constraints, joint limits, spring bones), and skinning
//! options (LBS / dual-quaternion / weight visualization).
//!
//! Evaluation order (docs/RIGGING.md): animated pose ->
//! pose-library blends -> facial bone channels -> IK chains
//! (authored order, IK/FK weight blend) -> constraints
//! (explicit order) -> joint limits -> spring bones.
//! Everything is a pure function of frame; spring bones
//! re-simulate from frame 0.

use std::collections::HashMap;

use rm_core::rig::{
    self, Bone, IkChain, IkKind, Influences, Rig, RigConstraintKind, SkinBinding, SkinningMode,
    WeightReport,
};
use serde::Serialize;

use crate::math::{quat_normalize, quat_slerp, Mat4, Quat, QUAT_IDENTITY};
use crate::{Model, Pose, Trs};

/// Skinning options for `Model::skin_with`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkinOptions {
    pub mode: SkinningMode,
    /// Bone name whose weights heat-color the mesh.
    pub weight_view_bone: Option<String>,
    /// Named morph-target weight overrides.
    pub morph_overrides: Vec<(String, f32)>,
    /// Wave 18: animated morph weights per node index
    /// (glTF weights channels), overriding static weights.
    pub animated_morph_weights: Vec<(usize, Vec<f32>)>,
}

impl Model {
    /// Node index by exact name.
    pub fn node_index(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }

    /// Build the versioned rig model from this glTF model
    /// (RM-1380): skeleton joints become bones with stable
    /// IDs (= joint names), rest/bind transforms, inverse
    /// binds, detected roles, and skin bindings.
    pub fn to_rig(&self, rig_id: &str, character: Option<&str>) -> Rig {
        let mut rig = Rig::new(rig_id);
        rig.character = character.map(str::to_string);
        let rest = self.rest_pose();
        let globals = self.global_transforms(&rest);
        // Joint set across skins (fall back to all nodes when
        // the model has no skin, e.g. a prop hierarchy).
        let mut joint_nodes: Vec<usize> = Vec::new();
        for skin in &self.skins {
            for &joint in &skin.joints {
                if !joint_nodes.contains(&joint) {
                    joint_nodes.push(joint);
                }
            }
        }
        if joint_nodes.is_empty() {
            joint_nodes = (0..self.nodes.len()).collect();
        }
        joint_nodes.sort_unstable();
        let name_of = |index: usize| {
            self.nodes
                .get(index)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| format!("node{index}"))
        };
        // Inverse binds by joint node.
        let mut inverse_binds: HashMap<usize, [f32; 16]> = HashMap::new();
        for skin in &self.skins {
            for (joint, inverse) in skin.joints.iter().zip(skin.inverse_bind_matrices.iter()) {
                inverse_binds.insert(*joint, inverse.0);
            }
        }
        for &index in &joint_nodes {
            let node = &self.nodes[index];
            // Parent = nearest ancestor that is also a joint.
            let mut parent = self.parents[index];
            let mut parent_name = None;
            while let Some(candidate) = parent {
                if joint_nodes.contains(&candidate) {
                    parent_name = Some(name_of(candidate));
                    break;
                }
                parent = self.parents[candidate];
            }
            // Local rest relative to the joint parent (skipping
            // non-joint ancestors by composing globals).
            let (rest_translation, rest_rotation, rest_scale) =
                match parent_name.as_ref().and_then(|name| self.node_index(name)) {
                    Some(parent_index) => {
                        let parent_global = globals[parent_index];
                        let relative = rig::mat_inverse(parent_global.0)
                            .map(|inv| rig::mat_mul(inv, globals[index].0))
                            .unwrap_or(globals[index].0);
                        rig::mat_decompose(relative)
                    }
                    None => {
                        let (t, q, s) = globals[index].decompose();
                        (t, q, s)
                    }
                };
            let (bind_translation, bind_rotation, _) = globals[index].decompose();
            let mut bone = Bone {
                id: node.name.clone(),
                name: node.name.clone(),
                parent: parent_name,
                rest_translation,
                rest_rotation,
                rest_scale,
                bind_translation,
                bind_rotation,
                inverse_bind: inverse_binds.get(&index).copied(),
                length: 0.0,
                role: String::new(),
                limits: None,
                rotation_order: rig::RotationOrder::Xyz,
                tags: Vec::new(),
            };
            if let Some((role, _)) = rig::detect_role(&node.name) {
                bone.role = role;
            }
            rig.bones.push(bone);
        }
        for (skin_index, skin) in self.skins.iter().enumerate() {
            // Mesh name from the node referencing this skin.
            let mesh_name = self
                .nodes
                .iter()
                .find(|n| n.skin == Some(skin_index))
                .and_then(|n| n.mesh)
                .and_then(|mesh| self.meshes.get(mesh))
                .map(|mesh| mesh.name.clone())
                .unwrap_or_else(|| format!("skin_{skin_index}"));
            rig.skins.push(SkinBinding {
                mesh: mesh_name,
                joints: skin.joints.iter().map(|&joint| name_of(joint)).collect(),
                max_influences: 4,
            });
        }
        // Profile guess from roles.
        let has_tail = rig.bones.iter().any(|b| b.role == "tail");
        rig.profile = if has_tail {
            "quadruped".to_string()
        } else if rig.bones.iter().any(|b| b.role == "hips") {
            "humanoid".to_string()
        } else {
            "generic".to_string()
        };
        rig.normalize();
        rig
    }

    /// All vertex influences across skinned primitives, joint
    /// indices in skin order (for weight validation/health).
    pub fn vertex_influences(&self) -> Vec<Influences> {
        let mut out = Vec::new();
        for node in &self.nodes {
            let (Some(mesh_index), Some(_)) = (node.mesh, node.skin) else {
                continue;
            };
            let Some(mesh) = self.meshes.get(mesh_index) else {
                continue;
            };
            for primitive in &mesh.primitives {
                if let (Some(joints), Some(weights)) = (&primitive.joints, &primitive.weights) {
                    for (joint_row, weight_row) in joints.iter().zip(weights.iter()) {
                        out.push(
                            (0..4)
                                .map(|k| (joint_row[k] as usize, weight_row[k]))
                                .collect(),
                        );
                    }
                }
            }
        }
        out
    }

    pub fn weight_report(&self, max_influences: u32) -> WeightReport {
        rig::validate_weights(&self.vertex_influences(), max_influences)
    }

    /// Morph target names across meshes (facial addressing).
    pub fn morph_target_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for mesh in &self.meshes {
            for primitive in &mesh.primitives {
                for target in &primitive.morph_targets {
                    if !target.name.is_empty() && !names.contains(&target.name) {
                        names.push(target.name.clone());
                    }
                }
            }
        }
        names
    }

    /// Clip channels as (bone name, rotation keys) for rig
    /// clip validation (RM-1379).
    pub fn clip_rotation_channels(&self, clip_name: &str) -> Vec<(String, Vec<Quat>)> {
        let Some(clip) = self.clip(clip_name) else {
            return Vec::new();
        };
        clip.channels
            .iter()
            .filter(|c| c.path == crate::ChannelPath::Rotation)
            .map(|channel| {
                let name = self
                    .nodes
                    .get(channel.node)
                    .map(|n| n.name.clone())
                    .unwrap_or_default();
                let keys = (0..channel.times.len())
                    .map(|i| channel.sample(channel.times[i]))
                    .collect();
                (name, keys)
            })
            .collect()
    }
}

/// Result of rig evaluation at one frame.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RigEvaluation {
    /// Bone world positions after evaluation (model space).
    pub bone_positions: Vec<(String, [f32; 3])>,
    /// End-effector error per IK chain (model units).
    pub ik_errors: Vec<(String, f32)>,
    /// Facial channel values at the frame.
    pub facial_values: Vec<(String, f32)>,
    /// Morph overrides from facial + corrective channels.
    pub morph_overrides: Vec<(String, f32)>,
    /// Socket world positions.
    pub socket_positions: Vec<(String, [f32; 3])>,
    /// Deterministic pose hash after rig evaluation.
    pub pose_hash: String,
}

fn quat_mul(a: Quat, b: Quat) -> Quat {
    rig::quat_mul(a, b)
}

fn quat_conj(q: Quat) -> Quat {
    rig::quat_conj(q)
}

/// Global (position, rotation) per node for a pose.
fn global_trs(model: &Model, pose: &Pose) -> Vec<([f32; 3], Quat)> {
    model
        .global_transforms(pose)
        .iter()
        .map(|matrix| {
            let (t, q, _) = matrix.decompose();
            (t, q)
        })
        .collect()
}

/// Rotate a bone in world space by `delta`, writing back the
/// local rotation. Returns false when the bone is unknown.
fn rotate_bone_world(model: &Model, pose: &mut Pose, node: usize, delta: Quat) -> bool {
    let globals = global_trs(model, pose);
    let (_, world_rotation) = globals[node];
    let new_world = quat_mul(delta, world_rotation);
    let parent_world = model.parents[node]
        .map(|parent| globals[parent].1)
        .unwrap_or(QUAT_IDENTITY);
    pose[node].rotation = quat_normalize(quat_mul(quat_conj(parent_world), new_world));
    true
}

/// Aim a chain segment: rotate `node` so the direction to
/// `child` points along `desired_direction`.
fn aim_segment(
    model: &Model,
    pose: &mut Pose,
    node: usize,
    child_position: [f32; 3],
    desired_direction: [f32; 3],
) {
    let globals = global_trs(model, pose);
    let from = rig::v_sub(child_position, globals[node].0);
    if rig::v_len(from) <= 1e-9 || rig::v_len(desired_direction) <= 1e-9 {
        return;
    }
    let delta = rig::quat_from_unit_vectors(from, desired_direction);
    rotate_bone_world(model, pose, node, delta);
}

impl Model {
    /// Apply a rig to an animated base pose at `frame`.
    /// `base_pose_at` samples the animated pose for any frame
    /// (spring-bone history); pass a closure over the action
    /// timeline / pose plan. Pure function of frame.
    pub fn apply_rig<F>(
        &self,
        rig_def: &Rig,
        frame: u64,
        fps: u32,
        base_pose_at: F,
    ) -> (Pose, RigEvaluation)
    where
        F: Fn(u64) -> Pose,
    {
        let mut pose = base_pose_at(frame);
        let node_of = |name: &str| self.node_index(name);
        // Effective rest: an authored rig may omit rest
        // transforms (identity defaults); fall back to the
        // asset's own rest TRS so pose blends and joint limits
        // are relative to the real skeleton, not identity.
        let model_rest = self.rest_pose();
        let rest_of = |name: &str| {
            rig_def.bone(name).map(|b| {
                let unauthored =
                    b.rest_translation == [0.0; 3] && b.rest_rotation == [0.0, 0.0, 0.0, 1.0];
                if unauthored {
                    if let Some(node) = self.node_index(name) {
                        let rest = &model_rest[node];
                        return (
                            rest.translation,
                            rest.rotation,
                            rest.scale,
                            b.rotation_order,
                        );
                    }
                }
                (
                    b.rest_translation,
                    b.rest_rotation,
                    b.rest_scale,
                    b.rotation_order,
                )
            })
        };

        // 1. Pose-library blends.
        for blend in &rig_def.pose_blends {
            let weight = blend.weight_at(frame);
            if weight <= 0.0 {
                continue;
            }
            let Some(library_pose) = rig_def.poses.iter().find(|p| p.id == blend.pose) else {
                continue;
            };
            for pose_bone in &library_pose.bones {
                let (Some(node), Some((rest_t, rest_q, _, order))) =
                    (node_of(&pose_bone.bone), rest_of(&pose_bone.bone))
                else {
                    continue;
                };
                if let Some(euler) = pose_bone.rotation_euler_deg {
                    let target = quat_mul(rig::euler_deg_to_quat_order(euler, order), rest_q);
                    pose[node].rotation = match blend.mode {
                        rig::PoseBlendMode::Replace => {
                            quat_slerp(pose[node].rotation, target, weight)
                        }
                        rig::PoseBlendMode::Add => {
                            let delta = quat_slerp(
                                QUAT_IDENTITY,
                                rig::euler_deg_to_quat_order(euler, order),
                                weight,
                            );
                            quat_normalize(quat_mul(pose[node].rotation, delta))
                        }
                    };
                }
                if let Some(translation) = pose_bone.translation {
                    pose[node].translation =
                        rig::v_lerp(pose[node].translation, translation, weight);
                } else if blend.mode == rig::PoseBlendMode::Replace {
                    let _ = rest_t;
                }
            }
        }

        // 2. Facial channels (bone-driving half; morph half is
        // reported as overrides for skinning).
        let mut facial_values: Vec<(String, f32)> = Vec::new();
        let mut morph_overrides: Vec<(String, f32)> = Vec::new();
        for channel in &rig_def.facial_channels {
            let value = channel.value_at(frame);
            facial_values.push((channel.name.clone(), value));
            if let Some(morph) = &channel.morph_target {
                morph_overrides.push((morph.clone(), value));
            }
            if let (Some(bone_name), true) = (&channel.bone, channel.bone_range_deg != 0.0) {
                if let Some(node) = node_of(bone_name) {
                    let span = (channel.max - channel.min).max(1e-6);
                    let normalized = (value - channel.min) / span;
                    let delta = rig::quat_axis_angle(
                        channel.bone_axis,
                        (normalized * channel.bone_range_deg).to_radians(),
                    );
                    pose[node].rotation = quat_normalize(quat_mul(pose[node].rotation, delta));
                }
            }
        }
        // Pose-library facial values blend in too.
        for blend in &rig_def.pose_blends {
            let weight = blend.weight_at(frame);
            if weight <= 0.0 {
                continue;
            }
            if let Some(library_pose) = rig_def.poses.iter().find(|p| p.id == blend.pose) {
                for channel_value in &library_pose.facial {
                    let entry = facial_values
                        .iter_mut()
                        .find(|(name, _)| name == &channel_value.name);
                    match entry {
                        Some((_, value)) => {
                            *value += (channel_value.value - *value) * weight;
                        }
                        None => facial_values
                            .push((channel_value.name.clone(), channel_value.value * weight)),
                    }
                }
            }
        }

        // 3. IK chains in authored order.
        let mut ik_errors: Vec<(String, f32)> = Vec::new();
        for chain in &rig_def.ik_chains {
            let weight = chain.weight_at(frame);
            if weight <= 0.0 || chain.bones.len() < 2 {
                continue;
            }
            let fk_pose = pose.clone();
            self.solve_ik_chain(chain, frame, &mut pose);
            if weight < 1.0 {
                // IK/FK blending: slerp chain bone rotations.
                for bone_name in &chain.bones {
                    if let Some(node) = node_of(bone_name) {
                        pose[node].rotation =
                            quat_slerp(fk_pose[node].rotation, pose[node].rotation, weight);
                        pose[node].translation =
                            rig::v_lerp(fk_pose[node].translation, pose[node].translation, weight);
                    }
                }
            }
            // Grip pose for hand targets.
            if chain.kind == IkKind::HandTarget {
                if let Some(grip_id) = &chain.grip_pose {
                    if let Some(grip) = rig_def.poses.iter().find(|p| &p.id == grip_id) {
                        for pose_bone in &grip.bones {
                            if let (Some(node), Some((_, rest_q, _, order))) =
                                (node_of(&pose_bone.bone), rest_of(&pose_bone.bone))
                            {
                                if let Some(euler) = pose_bone.rotation_euler_deg {
                                    let target = quat_mul(
                                        rig::euler_deg_to_quat_order(euler, order),
                                        rest_q,
                                    );
                                    pose[node].rotation =
                                        quat_slerp(pose[node].rotation, target, weight);
                                }
                            }
                        }
                    }
                }
            }
            let globals = global_trs(self, &pose);
            if let Some(end_node) = chain.bones.last().and_then(|name| node_of(name)) {
                let target = self.ik_target(chain, frame);
                ik_errors.push((
                    chain.id.clone(),
                    rig::v_len(rig::v_sub(globals[end_node].0, target)),
                ));
            }
        }

        // 4. Constraints in explicit order.
        for constraint in rig::constraints_in_order(rig_def) {
            let Some(node) = node_of(&constraint.bone) else {
                continue;
            };
            let weight = constraint.weight.clamp(0.0, 1.0);
            if weight <= 0.0 {
                continue;
            }
            let globals = global_trs(self, &pose);
            match constraint.kind {
                RigConstraintKind::Aim => {
                    if let Some(target) = constraint.target_position {
                        let axis_world = rig::quat_rotate(globals[node].1, constraint.aim_axis);
                        let desired = rig::v_sub(target, globals[node].0);
                        if rig::v_len(desired) > 1e-9 {
                            let delta = rig::quat_from_unit_vectors(axis_world, desired);
                            let partial = quat_slerp(QUAT_IDENTITY, delta, weight);
                            rotate_bone_world(self, &mut pose, node, partial);
                        }
                    }
                }
                RigConstraintKind::Orient | RigConstraintKind::Parent => {
                    if let Some(source) = constraint.source_bone.as_deref().and_then(node_of) {
                        let parent_world = self.parents[node]
                            .map(|parent| globals[parent].1)
                            .unwrap_or(QUAT_IDENTITY);
                        let target_local = quat_mul(quat_conj(parent_world), globals[source].1);
                        pose[node].rotation = quat_slerp(pose[node].rotation, target_local, weight);
                        if constraint.kind == RigConstraintKind::Parent {
                            // Also match world position via local
                            // translation solve.
                            let parent_matrix = self.parents[node]
                                .map(|parent| self.global_transforms(&pose)[parent])
                                .unwrap_or_else(Mat4::identity);
                            if let Some(inverse) = rig::mat_inverse(parent_matrix.0) {
                                let local = rig::mat_transform_point(inverse, globals[source].0);
                                pose[node].translation =
                                    rig::v_lerp(pose[node].translation, local, weight);
                            }
                        }
                    }
                }
                RigConstraintKind::Point => {
                    if let Some(source) = constraint.source_bone.as_deref().and_then(node_of) {
                        let parent_matrix = self.parents[node]
                            .map(|parent| self.global_transforms(&pose)[parent])
                            .unwrap_or_else(Mat4::identity);
                        if let Some(inverse) = rig::mat_inverse(parent_matrix.0) {
                            let local = rig::mat_transform_point(inverse, globals[source].0);
                            pose[node].translation =
                                rig::v_lerp(pose[node].translation, local, weight);
                        }
                    } else if let Some(target) = constraint.target_position {
                        let parent_matrix = self.parents[node]
                            .map(|parent| self.global_transforms(&pose)[parent])
                            .unwrap_or_else(Mat4::identity);
                        if let Some(inverse) = rig::mat_inverse(parent_matrix.0) {
                            let local = rig::mat_transform_point(inverse, target);
                            pose[node].translation =
                                rig::v_lerp(pose[node].translation, local, weight);
                        }
                    }
                }
                RigConstraintKind::Scale => {
                    if let Some(source) = constraint.source_bone.as_deref().and_then(node_of) {
                        pose[node].scale =
                            rig::v_lerp(pose[node].scale, pose[source].scale, weight);
                    }
                }
            }
        }

        // 5. Joint limits (relative to effective rest).
        for bone in &rig_def.bones {
            if let (Some(limit), Some(node)) = (&bone.limits, node_of(&bone.id)) {
                let rest_q = rest_of(&bone.id)
                    .map(|(_, q, _, _)| q)
                    .unwrap_or(bone.rest_rotation);
                let (clamped, _) =
                    limit.clamp_rotation(rest_q, pose[node].rotation, bone.rotation_order);
                pose[node].rotation = clamped;
            }
        }

        // 6. Spring bones: deterministic re-simulation from
        // frame 0 at fixed dt (pure function of frame).
        if !rig_def.spring_bones.is_empty() {
            let dt = 1.0 / fps.max(1) as f32;
            for spring in &rig_def.spring_bones {
                let Some(node) = node_of(&spring.bone) else {
                    continue;
                };
                // Tip = first child position, else bone + length
                // along world Y.
                let tip_of = |pose: &Pose| -> [f32; 3] {
                    let globals = global_trs(self, pose);
                    match self.nodes[node].children.first() {
                        Some(&child) => globals[child].0,
                        None => rig::v_add(globals[node].0, [0.0, 1.0, 0.0]),
                    }
                };
                let start_pose = base_pose_at(0);
                let mut position = tip_of(&start_pose);
                let mut previous = position;
                let steps = frame.min(3600);
                for step in 1..=steps {
                    let anchor = tip_of(&base_pose_at(step));
                    let (next, prev) = rig::spring_step(position, previous, anchor, spring, dt);
                    position = next;
                    previous = prev;
                }
                if frame > 0 {
                    let globals = global_trs(self, &pose);
                    let bone_position = globals[node].0;
                    let current_tip = tip_of(&pose);
                    let desired = rig::v_sub(position, bone_position);
                    aim_segment(self, &mut pose, node, current_tip, desired);
                }
            }
        }

        // Corrective morph overrides from final rotations.
        for corrective in &rig_def.correctives {
            if let Some(node) = node_of(&corrective.bone) {
                if let Some(bone) = rig_def.bone(&corrective.bone) {
                    let weight = corrective.weight_for(bone.rest_rotation, pose[node].rotation);
                    morph_overrides.push((corrective.morph_target.clone(), weight));
                }
            }
        }

        let globals = global_trs(self, &pose);
        let bone_positions: Vec<(String, [f32; 3])> = rig_def
            .bones
            .iter()
            .filter_map(|bone| node_of(&bone.id).map(|node| (bone.id.clone(), globals[node].0)))
            .collect();
        let rig_worlds: Vec<rig::BoneWorld> = rig_def
            .bones
            .iter()
            .filter_map(|bone| {
                node_of(&bone.id).map(|node| {
                    let matrix = self.global_transforms(&pose)[node];
                    rig::BoneWorld {
                        id: bone.id.clone(),
                        name: bone.name.clone(),
                        position: globals[node].0,
                        rotation: globals[node].1,
                        scale: pose[node].scale,
                        matrix: matrix.0,
                        depth: 0,
                    }
                })
            })
            .collect();
        let socket_positions: Vec<(String, [f32; 3])> = rig_def
            .sockets
            .iter()
            .filter_map(|socket| {
                rig::socket_world(rig_def, &rig_worlds, socket)
                    .map(|(position, _, _)| (socket.id.clone(), position))
            })
            .collect();
        let evaluation = RigEvaluation {
            bone_positions,
            ik_errors,
            facial_values,
            morph_overrides,
            socket_positions,
            pose_hash: format!("{:016x}", Model::pose_hash(&pose)),
        };
        (pose, evaluation)
    }

    fn ik_target(&self, chain: &IkChain, frame: u64) -> [f32; 3] {
        let target = chain.target_at(frame);
        match chain.kind {
            IkKind::FootPlant => match chain.ground_height {
                Some(ground) => rig::foot_plant_target(target, ground, chain.foot_offset),
                None => target,
            },
            _ => target,
        }
    }

    /// Solve one IK chain into `pose` (full weight; caller
    /// blends IK/FK).
    fn solve_ik_chain(&self, chain: &IkChain, frame: u64, pose: &mut Pose) {
        let nodes: Vec<usize> = chain
            .bones
            .iter()
            .filter_map(|name| self.node_index(name))
            .collect();
        if nodes.len() != chain.bones.len() || nodes.len() < 2 {
            return;
        }
        let target = self.ik_target(chain, frame);
        let globals = global_trs(self, pose);
        let positions: Vec<[f32; 3]> = nodes.iter().map(|&node| globals[node].0).collect();
        let solved: Vec<[f32; 3]> = match chain.kind {
            IkKind::TwoBone | IkKind::HandTarget | IkKind::FootPlant if nodes.len() == 3 => {
                let (joint, end) = rig::two_bone_ik(
                    positions[0],
                    positions[1],
                    positions[2],
                    target,
                    chain.pole,
                    chain.stretch_limit,
                );
                vec![positions[0], joint, end]
            }
            IkKind::Ccd => rig::ccd_ik(&positions, target, chain.iterations, 1e-4),
            _ => rig::fabrik_ik(&positions, target, chain.iterations, 1e-4),
        };
        // Convert solved positions to rotations root -> tip:
        // each bone aims its child segment at the solved
        // direction (positions recomputed after each rotation
        // so descendants follow).
        for index in 0..nodes.len() - 1 {
            let globals = global_trs(self, pose);
            let child_position = globals[nodes[index + 1]].0;
            let desired = rig::v_sub(solved[index + 1], solved[index]);
            aim_segment(self, pose, nodes[index], child_position, desired);
        }
        // Foot planting orientation: align end bone up to the
        // ground normal.
        if chain.kind == IkKind::FootPlant {
            if let Some(&end_node) = nodes.last() {
                let globals = global_trs(self, pose);
                let aligned = rig::ground_alignment(globals[end_node].1, chain.ground_normal, 1.0);
                let delta = quat_mul(aligned, quat_conj(globals[end_node].1));
                rotate_bone_world(self, pose, end_node, delta);
            }
        }
    }

    /// Skin options derived from a rig + evaluation.
    pub fn skin_options(rig_def: &Rig, evaluation: &RigEvaluation) -> SkinOptions {
        SkinOptions {
            mode: rig_def.skinning_mode,
            weight_view_bone: rig_def.weight_view_bone.clone(),
            morph_overrides: evaluation.morph_overrides.clone(),
            animated_morph_weights: Vec::new(),
        }
    }
}

/// Retarget a clip between two models via their rigs:
/// sample source pose per frame, transfer, return target
/// poses + report (RM-1367).
pub fn retarget_model_clip(
    source_model: &Model,
    source_rig: &Rig,
    target_rig: &Rig,
    clip_name: &str,
    frames: u64,
    fps: u32,
    options: rig::RetargetOptions,
) -> Option<(Vec<rig::LocalPose>, rig::RetargetReport)> {
    let clip = source_model.clip(clip_name)?;
    // Authored rigs may omit rest transforms; fill them from
    // the asset so proportion scaling uses real bind height.
    let mut effective_source;
    let source_rig = if source_rig.bind_height() < 1e-3 {
        effective_source = source_rig.clone();
        let derived = source_model.to_rig(&source_rig.id, source_rig.character.as_deref());
        for bone in &mut effective_source.bones {
            if let Some(from) = derived.bone(&bone.id) {
                bone.rest_translation = from.rest_translation;
                bone.rest_rotation = from.rest_rotation;
                bone.rest_scale = from.rest_scale;
                bone.bind_translation = from.bind_translation;
                bone.bind_rotation = from.bind_rotation;
                bone.length = from.length;
            }
        }
        &effective_source
    } else {
        source_rig
    };
    let mut poses = Vec::new();
    let mut report = None;
    for frame in 0..frames {
        let time = frame as f32 / fps.max(1) as f32;
        let pose = source_model.sample_clip(clip, time);
        let mut local: rig::LocalPose = HashMap::new();
        for bone in &source_rig.bones {
            if let Some(node) = source_model.node_index(&bone.id) {
                local.insert(
                    bone.id.clone(),
                    (
                        pose[node].translation,
                        pose[node].rotation,
                        pose[node].scale,
                    ),
                );
            }
        }
        let (retargeted, frame_report) =
            rig::retarget_pose(source_rig, target_rig, &local, options);
        report = Some(frame_report);
        poses.push(retargeted);
    }
    Some((poses, report?))
}

/// Trs from a rig local-pose entry (helper for surfaces).
pub fn trs_of(entry: ([f32; 3], Quat, [f32; 3])) -> Trs {
    Trs {
        translation: entry.0,
        rotation: entry.1,
        scale: entry.2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fox() -> Model {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../projects/examples/character-walk/assets/Fox.glb");
        Model::load(&path).expect("Fox.glb loads")
    }

    #[test]
    fn fox_to_rig_roles_and_health() {
        let model = fox();
        let rig = model.to_rig("fox-rig", Some("fox"));
        assert_eq!(rig.bones.len(), 24);
        assert_eq!(rig.profile, "quadruped");
        let report = rig::profile_report(&rig, "quadruped");
        assert!(
            report.missing_required.is_empty(),
            "{:?}",
            report.missing_required
        );
        assert!(rig::validate_rig(&rig).iter().all(|d| !d.is_error()));
        let weights = model.vertex_influences();
        assert_eq!(weights.len(), 1728);
        let health = rig::rig_health(&rig, Some(&weights), "quadruped");
        assert!(health.healthy, "{:?}", health.diagnostics);
        let weight_report = health.weight_report.expect("weights");
        assert_eq!(weight_report.unweighted, 0);
        // Rest FK of the rig matches model globals.
        let worlds = rig.rest_world();
        let head = worlds.iter().find(|w| w.id == "b_Head_05").unwrap();
        assert!(head.position[1] > 50.0, "head {:?}", head.position);
    }

    #[test]
    fn ik_foot_planting_holds_position() {
        let model = fox();
        let mut rig = model.to_rig("fox-rig", Some("fox"));
        // Plant the left hind foot at its Survey position.
        let survey = model.clip("Survey").unwrap().clone();
        let base = |frame: u64| model.sample_clip(&survey, frame as f32 / 30.0);
        let globals = global_trs(&model, &base(30));
        let foot_node = model.node_index("b_LeftFoot01_017").unwrap();
        let planted = globals[foot_node].0;
        rig.ik_chains.push(IkChain {
            id: "left-hind-plant".to_string(),
            kind: IkKind::FootPlant,
            bones: vec![
                "b_LeftLeg01_015".to_string(),
                "b_LeftLeg02_016".to_string(),
                "b_LeftFoot01_017".to_string(),
            ],
            target: planted,
            target_keys: Vec::new(),
            pole: Some(rig::v_add(planted, [0.0, 20.0, -40.0])),
            weight: 1.0,
            weight_keys: Vec::new(),
            stretch_limit: 1.0,
            iterations: 16,
            ground_height: Some(planted[1]),
            ground_normal: [0.0, 1.0, 0.0],
            foot_offset: 0.0,
            grip_pose: None,
        });
        for frame in [0u64, 30, 60, 90] {
            let (_, evaluation) = model.apply_rig(&rig, frame, 30, base);
            let error = evaluation.ik_errors[0].1;
            assert!(error < 1.5, "frame {frame} foot error {error}");
            let position = evaluation
                .bone_positions
                .iter()
                .find(|(id, _)| id == "b_LeftFoot01_017")
                .unwrap()
                .1;
            assert!(
                rig::v_len(rig::v_sub(position, planted)) < 1.5,
                "frame {frame} planted {position:?} vs {planted:?}"
            );
        }
        // Determinism: same frame, same hash.
        let (_, a) = model.apply_rig(&rig, 45, 30, base);
        let (_, b) = model.apply_rig(&rig, 45, 30, base);
        assert_eq!(a.pose_hash, b.pose_hash);
    }

    #[test]
    fn paw_reach_and_fabrik_tail() {
        let model = fox();
        let mut rig = model.to_rig("fox-rig", Some("fox"));
        let survey = model.clip("Survey").unwrap().clone();
        let base = |frame: u64| model.sample_clip(&survey, frame as f32 / 30.0);
        let globals = global_trs(&model, &base(0));
        let paw_node = model.node_index("b_RightHand_08").unwrap();
        let paw = globals[paw_node].0;
        // Reach forward/up in model space (+Z is head-ward
        // for the fox, +Y up).
        let reach = [paw[0], paw[1] + 18.0, paw[2] + 22.0];
        rig.ik_chains.push(IkChain {
            id: "right-paw-reach".to_string(),
            kind: IkKind::HandTarget,
            bones: vec![
                "b_RightUpperArm_06".to_string(),
                "b_RightForeArm_07".to_string(),
                "b_RightHand_08".to_string(),
            ],
            target: reach,
            target_keys: Vec::new(),
            pole: Some([paw[0] + 30.0, paw[1] - 10.0, paw[2] - 20.0]),
            weight: 1.0,
            weight_keys: Vec::new(),
            stretch_limit: 1.1,
            iterations: 16,
            ground_height: None,
            ground_normal: [0.0, 1.0, 0.0],
            foot_offset: 0.0,
            grip_pose: None,
        });
        let (_, evaluation) = model.apply_rig(&rig, 0, 30, base);
        assert!(
            evaluation.ik_errors[0].1 < 2.0,
            "{:?}",
            evaluation.ik_errors
        );
        // FABRIK tail chain.
        let tail_tip = globals[model.node_index("b_Tail03_014").unwrap()].0;
        rig.ik_chains.push(IkChain {
            id: "tail-fabrik".to_string(),
            kind: IkKind::Fabrik,
            bones: vec![
                "b_Tail01_012".to_string(),
                "b_Tail02_013".to_string(),
                "b_Tail03_014".to_string(),
            ],
            target: [tail_tip[0] + 15.0, tail_tip[1] + 10.0, tail_tip[2]],
            target_keys: Vec::new(),
            pole: None,
            weight: 1.0,
            weight_keys: Vec::new(),
            stretch_limit: 1.0,
            iterations: 32,
            ground_height: None,
            ground_normal: [0.0, 1.0, 0.0],
            foot_offset: 0.0,
            grip_pose: None,
        });
        let (_, evaluation) = model.apply_rig(&rig, 0, 30, base);
        let tail_error = evaluation
            .ik_errors
            .iter()
            .find(|(id, _)| id == "tail-fabrik")
            .unwrap()
            .1;
        assert!(tail_error < 3.0, "tail error {tail_error}");
    }

    #[test]
    fn dq_skinning_and_weight_view() {
        let model = fox();
        let pose = model.rest_pose();
        let lbs = model.skin(&pose);
        let dq = model.skin_with(
            &pose,
            &SkinOptions {
                mode: SkinningMode::DualQuaternion,
                ..SkinOptions::default()
            },
        );
        assert_eq!(lbs.len(), dq.len());
        // Rest pose is not the bind pose for this asset, so
        // LBS/DQ legitimately differ where rotations blend;
        // agreement is close on average with bounded outliers
        // (exact rigid agreement is unit-tested in rm-core).
        let mut max_delta = 0.0f32;
        let mut sum_delta = 0.0f32;
        for (a, b) in lbs[0].vertices.iter().zip(dq[0].vertices.iter()) {
            let delta = rig::v_len(rig::v_sub(a.position, b.position));
            max_delta = max_delta.max(delta);
            sum_delta += delta;
        }
        let mean_delta = sum_delta / lbs[0].vertices.len() as f32;
        assert!(
            mean_delta < 0.5 && max_delta < 3.0,
            "rest LBS/DQ mean {mean_delta} max {max_delta}"
        );
        // Weight view colors vertices.
        let view = model.skin_with(
            &pose,
            &SkinOptions {
                mode: SkinningMode::LinearBlend,
                weight_view_bone: Some("b_Head_05".to_string()),
                morph_overrides: Vec::new(),
                animated_morph_weights: Vec::new(),
            },
        );
        let hot = view[0].vertices.iter().filter(|v| v.color[0] > 0.8).count();
        assert!(hot > 0, "some head vertices heat-colored");
    }

    #[test]
    fn retarget_fox_clip_to_quadruped_template() {
        let model = fox();
        let source = model.to_rig("fox-rig", Some("fox"));
        let target = rig::quadruped_template(1.2);
        let (poses, report) = retarget_model_clip(
            &model,
            &source,
            &target,
            "Walk",
            30,
            30,
            rig::RetargetOptions::default(),
        )
        .expect("retarget");
        assert_eq!(poses.len(), 30);
        assert!(report.mapped.len() >= 15, "{}", report.mapped.len());
        // Poses vary over time.
        assert_ne!(poses[0]["head"].1, poses[15]["head"].1);
    }

    #[test]
    fn spring_tail_deterministic() {
        let model = fox();
        let mut rig = model.to_rig("fox-rig", Some("fox"));
        rig.spring_bones.push(rig::SpringBone {
            bone: "b_Tail02_013".to_string(),
            stiffness: 0.25,
            damping: 0.85,
            gravity: [0.0, -30.0, 0.0],
        });
        let walk = model.clip("Walk").unwrap().clone();
        let base = |frame: u64| model.sample_clip(&walk, frame as f32 / 30.0);
        let (_, a) = model.apply_rig(&rig, 60, 30, base);
        let (_, b) = model.apply_rig(&rig, 60, 30, base);
        assert_eq!(a.pose_hash, b.pose_hash);
        let (_, plain) = model.apply_rig(&model.to_rig("plain", None), 60, 30, base);
        assert_ne!(a.pose_hash, plain.pose_hash, "spring changes the pose");
    }
}
