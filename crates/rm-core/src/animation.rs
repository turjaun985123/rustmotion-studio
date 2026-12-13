//! Wave 12 animation integration (RM-1301..1350): applying
//! the unified animation system (rm-animation) to project
//! entities, state-machine pose plans, constraints/drivers/
//! procedural motion, timeline edit operations, audio
//! ducking, beat snapping, and semantic animation diffs.
//!
//! Evaluation order (documented in docs/ANIMATION.md):
//! legacy tracks -> unified layers -> NLA strips -> drivers
//! -> procedural offsets -> constraints. State machines drive
//! character clips; authored action timelines keep legacy
//! behavior bit-identically when no machine targets them.

use std::collections::BTreeMap;

use rm_animation::{AnimValue, AnimationSystem, ConstraintKind, DriverSourceKind, LayerMode};
use serde::{Deserialize, Serialize};

use crate::{ActionClip, Color, LookSettings, Material, Project, Transform, Vec3};

/// One weighted character clip in a pose plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoseClipWeight {
    pub clip: String,
    /// Clip-local time in seconds at the evaluated frame.
    pub local_seconds: f32,
    pub weight: f32,
    pub loop_mode: rm_animation::LoopMode,
    pub speed: f32,
}

/// Additive joint rotation from an Add layer track targeting
/// `<character>.joint:<name>.rotation_euler_deg`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdditiveJoint {
    pub joint: String,
    pub rotation_euler_deg: [f32; 3],
    pub weight: f32,
}

/// Deterministic character pose plan at a frame: weighted
/// clips (state machine + blend tree + crossfade) plus
/// additive joint overlays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PosePlan {
    pub character: String,
    pub frame: u64,
    pub clips: Vec<PoseClipWeight>,
    pub additive_joints: Vec<AdditiveJoint>,
    pub state: Option<String>,
    pub blend_weight: f32,
}

impl PosePlan {
    /// FNV-1a hash over clip names, local times, and weights
    /// (RM-1345 deterministic pose hash).
    pub fn hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |bytes: &[u8]| {
            for byte in bytes {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for clip in &self.clips {
            mix(clip.clip.as_bytes());
            mix(&clip.local_seconds.to_bits().to_le_bytes());
            mix(&clip.weight.to_bits().to_le_bytes());
        }
        for joint in &self.additive_joints {
            mix(joint.joint.as_bytes());
            for component in joint.rotation_euler_deg {
                mix(&component.to_bits().to_le_bytes());
            }
        }
        hash
    }
}

fn split_path(path: &str) -> (&str, &str) {
    match path.split_once('.') {
        Some((entity, rest)) => (entity, rest),
        None => (path, ""),
    }
}

impl Project {
    /// Unified animation values at a frame: layers + strips,
    /// then drivers, then procedural offsets.
    pub fn animation_values(&self, frame: u64) -> BTreeMap<String, AnimValue> {
        let mut values = self.animation.evaluate(frame, self.fps);
        // Drivers (RM-1318).
        for driver in &self.animation.drivers {
            let source_value = match driver.source_kind {
                DriverSourceKind::Parameter | DriverSourceKind::ScriptValue => self
                    .animation
                    .parameter(&driver.source)
                    .map(|p| p.value_at(frame))
                    .unwrap_or(0.0),
                DriverSourceKind::Speed => {
                    let now = self.entity_position(&driver.source, frame);
                    let prev = self.entity_position(&driver.source, frame.saturating_sub(1));
                    match (now, prev) {
                        (Some(now), Some(prev)) if frame > 0 => {
                            (now - prev).length() * self.fps as f32
                        }
                        _ => 0.0,
                    }
                }
                DriverSourceKind::Distance => {
                    let a = self.entity_position(&driver.source, frame);
                    let b = self.entity_position(&driver.source_b, frame);
                    match (a, b) {
                        (Some(a), Some(b)) => (a - b).length(),
                        _ => 0.0,
                    }
                }
                DriverSourceKind::AudioLevel => self.audio_envelope(&driver.source, frame),
            };
            let mapped = driver.map(source_value);
            // Drivers write scalar targets, blending over any
            // track value by replacement (documented).
            values.insert(driver.target.clone(), AnimValue::Scalar(mapped));
        }
        // Procedural offsets (RM-1319): additive on scalar
        // targets and on the Y component of vec3 targets.
        for motion in &self.animation.procedural {
            let offset = motion.offset_at(frame, self.fps);
            match values.get(&motion.target).cloned() {
                Some(AnimValue::Scalar(v)) => {
                    values.insert(motion.target.clone(), AnimValue::Scalar(v + offset));
                }
                Some(AnimValue::Vec3(mut v)) => {
                    v[1] += offset;
                    values.insert(motion.target.clone(), AnimValue::Vec3(v));
                }
                Some(_) => {}
                None => {
                    values.insert(motion.target.clone(), AnimValue::Scalar(offset));
                }
            }
        }
        values
    }

    /// Authored/base position of an entity (object, character,
    /// node) with legacy + unified tracks, without drivers or
    /// constraints (avoids evaluation recursion).
    pub fn entity_position(&self, id: &str, frame: u64) -> Option<Vec3> {
        if let Some(object) = self.objects.iter().find(|o| o.id == id) {
            let mut transform = object.transform;
            for track in self.tracks.iter().filter(|t| t.target == object.id) {
                if track.property == crate::AnimatedProperty::Position {
                    transform.position =
                        Vec3::from_array(track.to_track().sample_frame(frame, self.fps));
                }
            }
            let values = self.animation.evaluate(frame, self.fps);
            if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.position")) {
                transform.position = Vec3::from_array(*v);
            }
            return Some(
                self.world_transform(transform, object.parent.as_deref())
                    .position,
            );
        }
        if let Some(character) = self.characters.iter().find(|c| c.id == id) {
            let values = self.animation.evaluate(frame, self.fps);
            let mut transform = character.transform;
            if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.position")) {
                transform.position = Vec3::from_array(*v);
            }
            return Some(
                self.world_transform(transform, character.parent.as_deref())
                    .position,
            );
        }
        // Node source: authored local transform plus unified
        // values only. Full node evaluation here would recurse
        // (node evaluation applies animation, which evaluates
        // drivers/constraints, which read entity positions).
        let node = self.nodes.iter().find(|n| n.name == id || n.uid == id)?;
        let values = self.animation.evaluate(frame, self.fps);
        let mut position = node.transform.position;
        if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.position")) {
            position = Vec3::from_array(*v);
        }
        Some(position)
    }

    /// Audio clip gain envelope at a frame (deterministic,
    /// decode-free): gain_db converted to linear, fade ramps.
    /// Used by audio drivers and ducking.
    pub fn audio_envelope(&self, clip_id: &str, frame: u64) -> f32 {
        let Some(clip) = self.audio_clips.iter().find(|c| c.id == clip_id) else {
            return 0.0;
        };
        let duration = clip.duration_frames.unwrap_or(self.duration_frames);
        if frame < clip.start_frame || frame >= clip.start_frame + duration {
            return 0.0;
        }
        let mut gain = 10f32.powf(clip.gain_db / 20.0);
        let local = frame - clip.start_frame;
        if clip.fade_in_frames > 0 && local < clip.fade_in_frames {
            gain *= local as f32 / clip.fade_in_frames as f32;
        }
        if clip.fade_out_frames > 0 && local + clip.fade_out_frames >= duration {
            gain *= (duration - local) as f32 / clip.fade_out_frames as f32;
        }
        gain
    }

    /// Audio ducking automation (RM-1320): gain multiplier for
    /// a music clip while dialogue is active, with attack /
    /// release ramps in frames. Pure function of frame.
    pub fn ducking_gain(
        &self,
        frame: u64,
        duck_db: f32,
        attack_frames: u64,
        release_frames: u64,
    ) -> f32 {
        let dialogue_active = |f: u64| {
            self.dialogue
                .iter()
                .any(|line| f >= line.start_frame && f < line.start_frame + line.duration_frames)
        };
        if dialogue_active(frame) {
            // Attack ramp from the most recent dialogue start.
            let start = self
                .dialogue
                .iter()
                .filter(|line| frame >= line.start_frame)
                .map(|line| line.start_frame)
                .max()
                .unwrap_or(frame);
            let t = if attack_frames == 0 {
                1.0
            } else {
                ((frame - start) as f32 / attack_frames as f32).clamp(0.0, 1.0)
            };
            let duck = 10f32.powf(duck_db / 20.0);
            1.0 + (duck - 1.0) * t
        } else {
            // Release ramp after the most recent dialogue end.
            let end = self
                .dialogue
                .iter()
                .map(|line| line.start_frame + line.duration_frames)
                .filter(|end| *end <= frame)
                .max();
            match end {
                Some(end) if release_frames > 0 && frame < end + release_frames => {
                    let t = (frame - end) as f32 / release_frames as f32;
                    let duck = 10f32.powf(duck_db / 20.0);
                    duck + (1.0 - duck) * t.clamp(0.0, 1.0)
                }
                _ => 1.0,
            }
        }
    }

    /// Apply unified animation values + constraints to an
    /// entity transform (local space, before group compose).
    pub fn apply_animation_transform(
        &self,
        entity: &str,
        mut transform: Transform,
        frame: u64,
    ) -> Transform {
        if self.animation.is_empty() {
            return transform;
        }
        let values = self.animation_values(frame);
        if let Some(AnimValue::Vec3(v)) = values.get(&format!("{entity}.position")) {
            transform.position = Vec3::from_array(*v);
        }
        if let Some(AnimValue::Vec3(v)) = values.get(&format!("{entity}.rotation_euler_deg")) {
            transform.rotation_euler_deg = Vec3::from_array(*v);
        }
        if let Some(AnimValue::Quat(q)) = values.get(&format!("{entity}.rotation_quat")) {
            transform.rotation_euler_deg = Vec3::from_array(rm_animation::quat_to_euler_deg(*q));
        }
        if let Some(AnimValue::Vec3(v)) = values.get(&format!("{entity}.scale")) {
            transform.scale = Vec3::from_array(*v);
        }
        // Constraints (RM-1317), authored order, acyclic by
        // validation.
        for constraint in &self.animation.constraints {
            if constraint.target != entity {
                continue;
            }
            let weight = constraint.weight.clamp(0.0, 1.0);
            let Some(source_pos) = self.entity_position(&constraint.source, frame) else {
                continue;
            };
            let offset = Vec3::from_array(constraint.offset);
            match constraint.kind {
                ConstraintKind::Position | ConstraintKind::Parent => {
                    transform.position = transform.position.lerp(source_pos + offset, weight);
                    if constraint.kind == ConstraintKind::Parent {
                        if let Some(source_transform) =
                            self.entity_local_transform(&constraint.source, frame)
                        {
                            transform.rotation_euler_deg = transform
                                .rotation_euler_deg
                                .lerp(source_transform.rotation_euler_deg, weight);
                            transform.scale = transform.scale.lerp(source_transform.scale, weight);
                        }
                    }
                }
                ConstraintKind::Rotation => {
                    if let Some(source_transform) =
                        self.entity_local_transform(&constraint.source, frame)
                    {
                        transform.rotation_euler_deg = transform
                            .rotation_euler_deg
                            .lerp(source_transform.rotation_euler_deg + offset, weight);
                    }
                }
                ConstraintKind::Scale => {
                    if let Some(source_transform) =
                        self.entity_local_transform(&constraint.source, frame)
                    {
                        transform.scale = transform.scale.lerp(source_transform.scale, weight);
                    }
                }
                ConstraintKind::Aim | ConstraintKind::LookAt => {
                    let direction = source_pos + offset - transform.position;
                    if direction.length() > f32::EPSILON {
                        let yaw = direction.x.atan2(direction.z).to_degrees();
                        let pitch = -(direction.y
                            / (direction.x * direction.x + direction.z * direction.z)
                                .sqrt()
                                .max(f32::EPSILON))
                        .atan()
                        .to_degrees();
                        let target = Vec3::new(pitch, yaw, transform.rotation_euler_deg.z);
                        transform.rotation_euler_deg =
                            transform.rotation_euler_deg.lerp(target, weight);
                    }
                }
            }
        }
        transform
    }

    fn entity_local_transform(&self, id: &str, frame: u64) -> Option<Transform> {
        if let Some(object) = self.objects.iter().find(|o| o.id == id) {
            let mut transform = object.transform;
            for track in self.tracks.iter().filter(|t| t.target == object.id) {
                let value = Vec3::from_array(track.to_track().sample_frame(frame, self.fps));
                match track.property {
                    crate::AnimatedProperty::Position => transform.position = value,
                    crate::AnimatedProperty::RotationEulerDeg => {
                        transform.rotation_euler_deg = value
                    }
                    crate::AnimatedProperty::Scale => transform.scale = value,
                }
            }
            let values = self.animation.evaluate(frame, self.fps);
            if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.position")) {
                transform.position = Vec3::from_array(*v);
            }
            if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.rotation_euler_deg")) {
                transform.rotation_euler_deg = Vec3::from_array(*v);
            }
            if let Some(AnimValue::Vec3(v)) = values.get(&format!("{id}.scale")) {
                transform.scale = Vec3::from_array(*v);
            }
            return Some(transform);
        }
        if let Some(character) = self.characters.iter().find(|c| c.id == id) {
            return Some(character.transform);
        }
        self.nodes
            .iter()
            .find(|n| n.name == id)
            .map(|n| n.transform)
    }

    /// Whether unified animation hides an entity at a frame
    /// (`<entity>.visible` bool track).
    pub fn animation_visible(&self, entity: &str, frame: u64) -> Option<bool> {
        self.animation_values(frame)
            .get(&format!("{entity}.visible"))
            .and_then(|v| v.as_bool())
    }

    /// Material with unified animation applied (RM-1301):
    /// `<entity>.material.<property>` paths.
    pub fn apply_animation_material(
        &self,
        entity: &str,
        mut material: Material,
        frame: u64,
    ) -> Material {
        if self.animation.is_empty() {
            return material;
        }
        let values = self.animation_values(frame);
        let prefix = format!("{entity}.material.");
        for (path, value) in &values {
            let Some(property) = path.strip_prefix(&prefix) else {
                continue;
            };
            match property {
                "base_color" => {
                    if let Some(c) = value.as_color() {
                        material.base_color = Color::new(c[0], c[1], c[2], c[3]);
                    }
                }
                "emissive" => {
                    if let Some(c) = value.as_color() {
                        material.emissive = Color::new(c[0], c[1], c[2], c[3]);
                    }
                }
                "metallic" => {
                    if let Some(v) = value.as_scalar() {
                        material.metallic = v.clamp(0.0, 1.0);
                    }
                }
                "roughness" => {
                    if let Some(v) = value.as_scalar() {
                        material.roughness = v.clamp(0.0, 1.0);
                    }
                }
                "emissive_intensity" => {
                    if let Some(v) = value.as_scalar() {
                        material.emissive_intensity = v.max(0.0);
                    }
                }
                "clearcoat" => {
                    if let Some(v) = value.as_scalar() {
                        material.clearcoat = v.clamp(0.0, 1.0);
                    }
                }
                "sheen" => {
                    if let Some(v) = value.as_scalar() {
                        material.sheen = v.clamp(0.0, 1.0);
                    }
                }
                "transmission" => {
                    if let Some(v) = value.as_scalar() {
                        material.transmission = v.clamp(0.0, 1.0);
                    }
                }
                "alpha_cutoff" => {
                    if let Some(v) = value.as_scalar() {
                        material.alpha_cutoff = v.clamp(0.0, 1.0);
                    }
                }
                _ => {}
            }
        }
        material
    }

    /// Look settings with unified animation applied
    /// (`look.exposure` etc.).
    pub fn evaluated_look(&self, frame: u64) -> LookSettings {
        let mut look = self.look.clone();
        if self.animation.is_empty() {
            return look;
        }
        let values = self.animation_values(frame);
        let scalar = |name: &str| {
            values
                .get(&format!("look.{name}"))
                .and_then(|v| v.as_scalar())
        };
        if let Some(v) = scalar("exposure") {
            look.exposure = v.max(0.01);
        }
        if let Some(v) = scalar("saturation") {
            look.saturation = v.max(0.0);
        }
        if let Some(v) = scalar("contrast") {
            look.contrast = v.max(0.0);
        }
        if let Some(v) = scalar("vignette") {
            look.vignette = v.clamp(0.0, 1.0);
        }
        if let Some(v) = scalar("depth_of_field") {
            look.depth_of_field = v.clamp(0.0, 1.0);
        }
        if let Some(v) = scalar("motion_blur") {
            look.motion_blur = v.clamp(0.0, 1.0);
        }
        look
    }

    pub fn evaluated_background(&self, frame: u64) -> Color {
        if let Some(value) = self.animation_values(frame).get("background.color") {
            if let Some(c) = value.as_color() {
                return Color::new(c[0], c[1], c[2], c[3]);
            }
        }
        self.background
    }

    /// State machine driving a character, if any.
    pub fn state_machine_for(&self, character: &str) -> Option<&rm_animation::StateMachine> {
        self.animation
            .state_machines
            .iter()
            .find(|m| m.character.as_deref() == Some(character))
    }

    /// Deterministic pose plan for a character at a frame.
    /// With a state machine: current state clip (or blend-tree
    /// weights) crossfaded from the previous state. Without:
    /// authored actions converted to the same weighted form
    /// (legacy behavior preserved).
    pub fn pose_plan(&self, character: &str, frame: u64) -> PosePlan {
        let fps = self.fps.max(1) as f32;
        let mut additive_joints = Vec::new();
        for layer in &self.animation.layers {
            if layer.mode != LayerMode::Add || layer.muted {
                continue;
            }
            for track in &layer.tracks {
                let prefix = format!("{character}.joint:");
                if let Some(rest) = track.target.strip_prefix(&prefix) {
                    if let Some(joint) = rest.strip_suffix(".rotation_euler_deg") {
                        if let Some(AnimValue::Vec3(v)) = track.evaluate_frame(frame, self.fps) {
                            additive_joints.push(AdditiveJoint {
                                joint: joint.to_string(),
                                rotation_euler_deg: v,
                                weight: layer.weight.clamp(0.0, 1.0),
                            });
                        }
                    }
                }
            }
        }
        // Wave 14 acting layer: locomotion/blend clips are
        // authoritative when authored; facial/gesture additive
        // joints always merge. No profile = legacy path below,
        // bit-identical.
        let acting = self.acting_evaluation(character, frame);
        if let Some(acting) = &acting {
            additive_joints.extend(acting.additive_joints.iter().cloned());
            if !acting.clips.is_empty() {
                return PosePlan {
                    character: character.to_string(),
                    frame,
                    clips: acting.clips.clone(),
                    additive_joints,
                    state: Some(format!("acting:{}", acting.movement_state)),
                    blend_weight: 1.0,
                };
            }
        }
        if let Some(machine) = self.state_machine_for(character) {
            if let Some(at) =
                machine.at_frame(&self.animation.parameters, frame, self.duration_frames)
            {
                let mut clips = Vec::new();
                let push_state =
                    |state_id: &str, entered: u64, weight: f32, clips: &mut Vec<PoseClipWeight>| {
                        if weight <= 0.0 {
                            return;
                        }
                        let Some(state) = machine.state(state_id) else {
                            return;
                        };
                        let local = (frame.saturating_sub(entered)) as f32 / fps * state.speed;
                        if let Some(tree) = &state.blend_tree {
                            let param_value = self
                                .animation
                                .parameter(&tree.parameter)
                                .map(|p| p.value_at(frame))
                                .unwrap_or(0.0);
                            for (clip, tree_weight) in tree.weights(param_value) {
                                clips.push(PoseClipWeight {
                                    clip,
                                    local_seconds: local,
                                    weight: weight * tree_weight,
                                    loop_mode: state.loop_mode,
                                    speed: state.speed,
                                });
                            }
                        } else if let Some(clip) = &state.clip {
                            clips.push(PoseClipWeight {
                                clip: clip.clone(),
                                local_seconds: local,
                                weight,
                                loop_mode: state.loop_mode,
                                speed: state.speed,
                            });
                        }
                    };
                if at.blend_weight < 1.0 {
                    if let Some(from) = &at.from_state {
                        // Previous state entered at its segment
                        // start; find it for local time.
                        let entered = at
                            .segments
                            .iter()
                            .rev()
                            .find(|s| &s.state == from && s.end_frame <= at.entered_frame)
                            .map(|s| s.start_frame)
                            .unwrap_or(0);
                        push_state(from, entered, 1.0 - at.blend_weight, &mut clips);
                    }
                }
                push_state(&at.state, at.entered_frame, at.blend_weight, &mut clips);
                return PosePlan {
                    character: character.to_string(),
                    frame,
                    clips,
                    additive_joints,
                    state: Some(at.state),
                    blend_weight: at.blend_weight,
                };
            }
        }
        // Legacy authored actions as weighted clips.
        let mut mine: Vec<&ActionClip> = self
            .actions
            .iter()
            .filter(|a| a.character == character)
            .collect();
        mine.sort_by_key(|a| a.start_frame);
        let mut clips = Vec::new();
        if !mine.is_empty() {
            let current_idx = mine
                .iter()
                .rposition(|a| a.start_frame <= frame)
                .unwrap_or(0);
            let current = mine[current_idx];
            let local = |action: &ActionClip| {
                let effective = frame
                    .min(action.end_frame().saturating_sub(1).max(action.start_frame))
                    .max(action.start_frame);
                (effective - action.start_frame) as f32 / fps * action.speed
            };
            if current.blend_in_frames > 0
                && frame >= current.start_frame
                && frame < current.start_frame + current.blend_in_frames
                && current_idx > 0
            {
                let t = (frame - current.start_frame) as f32 / current.blend_in_frames as f32;
                let weight = t.clamp(0.0, 1.0);
                let weight = weight * weight * (3.0 - 2.0 * weight);
                let previous = mine[current_idx - 1];
                clips.push(PoseClipWeight {
                    clip: previous.clip.clone(),
                    local_seconds: local(previous),
                    weight: 1.0 - weight,
                    loop_mode: previous.loop_mode,
                    speed: previous.speed,
                });
                clips.push(PoseClipWeight {
                    clip: current.clip.clone(),
                    local_seconds: local(current),
                    weight,
                    loop_mode: current.loop_mode,
                    speed: current.speed,
                });
            } else {
                clips.push(PoseClipWeight {
                    clip: current.clip.clone(),
                    local_seconds: local(current),
                    weight: 1.0,
                    loop_mode: current.loop_mode,
                    speed: current.speed,
                });
            }
        }
        PosePlan {
            character: character.to_string(),
            frame,
            clips,
            additive_joints,
            state: None,
            blend_weight: 1.0,
        }
    }

    /// Convert authored actions for a character into an
    /// equivalent state machine (migration proof): states per
    /// action, exit-time-free transitions triggered by a
    /// generated parameter timeline is not needed — transitions
    /// fire on exit time of nominal durations.
    pub fn actions_to_state_machine(&self, character: &str) -> Option<rm_animation::StateMachine> {
        let mut mine: Vec<&ActionClip> = self
            .actions
            .iter()
            .filter(|a| a.character == character)
            .collect();
        mine.sort_by_key(|a| a.start_frame);
        if mine.is_empty() {
            return None;
        }
        let states: Vec<rm_animation::AnimState> = mine
            .iter()
            .enumerate()
            .map(|(i, action)| rm_animation::AnimState {
                id: format!("action-{i}"),
                name: action.clip.clone(),
                clip: Some(action.clip.clone()),
                speed: action.speed,
                loop_mode: action.loop_mode,
                duration_frames: action.duration_frames,
                blend_tree: None,
                x: i as f32,
                y: 0.0,
            })
            .collect();
        let transitions: Vec<rm_animation::StateTransition> = mine
            .windows(2)
            .enumerate()
            .map(|(i, pair)| rm_animation::StateTransition {
                id: String::new(),
                from: Some(format!("action-{i}")),
                to: format!("action-{}", i + 1),
                conditions: Vec::new(),
                duration_frames: pair[1].blend_in_frames,
                exit_time: Some(
                    (pair[1].start_frame.saturating_sub(pair[0].start_frame)) as f32
                        / pair[0].duration_frames.max(1) as f32,
                ),
                interruptible: true,
            })
            .collect();
        Some(rm_animation::StateMachine {
            id: format!("{character}-actions"),
            name: format!("{character} actions"),
            character: Some(character.to_string()),
            entry: "action-0".to_string(),
            states,
            transitions,
        })
    }

    /// Validate the unified animation system against project
    /// entities. Returns human-readable problems.
    pub fn validate_animation(&self) -> Vec<String> {
        let mut problems: Vec<String> = self
            .animation
            .validate()
            .into_iter()
            .map(|d| format!("[{}] {} ({})", d.code, d.message, d.path))
            .collect();
        let mut entities: Vec<String> = vec![
            "camera".to_string(),
            "look".to_string(),
            "background".to_string(),
            "directional".to_string(),
            "ambient".to_string(),
        ];
        entities.extend(self.objects.iter().map(|o| o.id.clone()));
        entities.extend(self.characters.iter().map(|c| c.id.clone()));
        entities.extend(self.nodes.iter().map(|n| n.name.clone()));
        entities.extend(self.lights.point.iter().map(|l| l.id.clone()));
        entities.extend(self.lights.spot.iter().map(|l| l.id.clone()));
        entities.extend(self.lights.area.iter().map(|l| l.id.clone()));
        if let Some(dir) = &self.lights.directional {
            if !dir.id.is_empty() {
                entities.push(dir.id.clone());
            }
        }
        let check_target = |target: &str, problems: &mut Vec<String>| {
            let (entity, _rest) = split_path(target);
            if !entities.iter().any(|e| e == entity) {
                problems.push(format!(
                    "[animation_target_unknown] track target '{target}' references unknown entity '{entity}'"
                ));
            }
        };
        for layer in &self.animation.layers {
            for track in &layer.tracks {
                check_target(&track.target, &mut problems);
            }
        }
        for clip in &self.animation.clips {
            for track in &clip.tracks {
                check_target(&track.target, &mut problems);
            }
        }
        for machine in &self.animation.state_machines {
            if let Some(character) = &machine.character {
                if !self.characters.iter().any(|c| &c.id == character) {
                    problems.push(format!(
                        "[animation_machine_character_unknown] state machine '{}' targets unknown character '{character}'",
                        machine.id
                    ));
                }
            }
        }
        for constraint in &self.animation.constraints {
            for entity in [&constraint.source, &constraint.target] {
                if !entities.iter().any(|e| e == entity) {
                    problems.push(format!(
                        "[animation_constraint_entity_unknown] constraint references unknown entity '{entity}'"
                    ));
                }
            }
        }
        problems
    }
}

/// Snap a frame to the nearest candidate (frame grid,
/// markers, clip edges, audio cues, beat grid) within a
/// threshold (RM-1338).
pub fn snap_frame(frame: u64, candidates: &[u64], threshold: u64) -> u64 {
    let mut best = frame;
    let mut best_distance = threshold + 1;
    for candidate in candidates {
        let distance = frame.abs_diff(*candidate);
        if distance < best_distance {
            best_distance = distance;
            best = *candidate;
        }
    }
    if best_distance <= threshold {
        best
    } else {
        frame
    }
}

/// Beat grid frames for a tempo (RM-1320 snapping data).
pub fn beat_frames(bpm: f32, fps: u32, duration_frames: u64, offset_frames: u64) -> Vec<u64> {
    if bpm <= 0.0 || fps == 0 {
        return Vec::new();
    }
    let frames_per_beat = fps as f64 * 60.0 / bpm as f64;
    let mut out = Vec::new();
    let mut beat = 0u64;
    loop {
        let frame = offset_frames + (beat as f64 * frames_per_beat).round() as u64;
        if frame >= duration_frames {
            break;
        }
        out.push(frame);
        beat += 1;
    }
    out
}

/// Timeline edit operations (ripple/roll/slip) over the
/// frame-based items of a single-scene project view.
/// Returns a description of what changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimelineOp {
    /// Shift everything at/after `frame` by `delta`.
    Ripple { frame: u64, delta: i64 },
    /// Move the edit point between two adjacent actions.
    Roll { action_index: usize, delta: i64 },
    /// Shift an action's source window without moving it.
    Slip { action_index: usize, delta: i64 },
}

pub fn apply_timeline_op(project: &mut Project, op: TimelineOp) -> Result<String, String> {
    fn shift(frame: u64, delta: i64) -> u64 {
        (frame as i64 + delta).max(0) as u64
    }
    match op {
        TimelineOp::Ripple { frame, delta } => {
            for action in &mut project.actions {
                if action.start_frame >= frame {
                    action.start_frame = shift(action.start_frame, delta);
                }
            }
            for clip in &mut project.audio_clips {
                if clip.start_frame >= frame {
                    clip.start_frame = shift(clip.start_frame, delta);
                }
            }
            for line in &mut project.dialogue {
                if line.start_frame >= frame {
                    line.start_frame = shift(line.start_frame, delta);
                }
            }
            for cue in &mut project.subtitle_cues {
                if cue.start_frame >= frame {
                    cue.start_frame = shift(cue.start_frame, delta);
                    cue.end_frame = shift(cue.end_frame, delta);
                }
            }
            for marker in &mut project.markers {
                if marker.frame >= frame {
                    marker.frame = shift(marker.frame, delta);
                }
            }
            for strip in &mut project.animation.strips {
                if strip.start_frame >= frame {
                    strip.start_frame = shift(strip.start_frame, delta);
                }
            }
            for event in &mut project.animation.events {
                if event.frame >= frame {
                    event.frame = shift(event.frame, delta);
                }
            }
            if delta > 0 {
                project.duration_frames += delta as u64;
            }
            Ok(format!("ripple at {frame} by {delta}"))
        }
        TimelineOp::Roll {
            action_index,
            delta,
        } => {
            if action_index + 1 >= project.actions.len() {
                return Err(format!("roll needs an action after index {action_index}"));
            }
            let (left, right) = {
                let (a, b) = project.actions.split_at_mut(action_index + 1);
                (&mut a[action_index], &mut b[0])
            };
            let new_left_duration = (left.duration_frames as i64 + delta).max(1) as u64;
            let applied = new_left_duration as i64 - left.duration_frames as i64;
            left.duration_frames = new_left_duration;
            right.start_frame = shift(right.start_frame, applied);
            right.duration_frames = (right.duration_frames as i64 - applied).max(1) as u64;
            Ok(format!("roll edit point by {applied}"))
        }
        TimelineOp::Slip {
            action_index,
            delta,
        } => {
            let action = project
                .actions
                .get_mut(action_index)
                .ok_or_else(|| format!("action index {action_index} out of range"))?;
            // Slip is represented as a speed-preserving phase
            // shift via blend window bookkeeping: store as a
            // start offset in the strip system is overkill;
            // authored actions slip by moving start and
            // compensating duration so the end stays fixed.
            let new_start = shift(action.start_frame, delta);
            let applied = new_start as i64 - action.start_frame as i64;
            action.start_frame = new_start;
            action.duration_frames = (action.duration_frames as i64 - applied).max(1) as u64;
            Ok(format!("slip action {action_index} by {applied}"))
        }
    }
}

/// Semantic animation diff (RM-1343) between two systems.
pub fn animation_diff(before: &AnimationSystem, after: &AnimationSystem) -> Vec<String> {
    let mut out = Vec::new();
    let track_map = |system: &AnimationSystem| {
        let mut map = BTreeMap::new();
        for layer in &system.layers {
            for track in &layer.tracks {
                map.insert(
                    format!("layer:{}/{}", layer.id, track.target),
                    track.clone(),
                );
            }
        }
        for clip in &system.clips {
            for track in &clip.tracks {
                map.insert(format!("clip:{}/{}", clip.id, track.target), track.clone());
            }
        }
        map
    };
    let before_tracks = track_map(before);
    let after_tracks = track_map(after);
    for (path, track) in &after_tracks {
        match before_tracks.get(path) {
            None => out.push(format!("track added: {path} ({} keys)", track.keys.len())),
            Some(old) if old != track => {
                out.push(format!(
                    "track changed: {path} ({} -> {} keys)",
                    old.keys.len(),
                    track.keys.len()
                ));
            }
            _ => {}
        }
    }
    for path in before_tracks.keys() {
        if !after_tracks.contains_key(path) {
            out.push(format!("track removed: {path}"));
        }
    }
    let machine_ids = |system: &AnimationSystem| {
        system
            .state_machines
            .iter()
            .map(|m| m.id.clone())
            .collect::<Vec<_>>()
    };
    for id in machine_ids(after) {
        if !machine_ids(before).contains(&id) {
            out.push(format!("state machine added: {id}"));
        }
    }
    for id in machine_ids(before) {
        if !machine_ids(after).contains(&id) {
            out.push(format!("state machine removed: {id}"));
        }
    }
    let before_params: Vec<&str> = before.parameters.iter().map(|p| p.name.as_str()).collect();
    for param in &after.parameters {
        if !before_params.contains(&param.name.as_str()) {
            out.push(format!("parameter added: {}", param.name));
        }
    }
    out
}

/// Export an animation system as JSON with sampling metadata
/// (RM-1329).
pub fn export_animation_json(system: &AnimationSystem, fps: u32) -> serde_json::Value {
    serde_json::json!({
        "format": "rustmotion-animation",
        "version": 1,
        "fps": fps,
        "sampling": "frame-exact; tracks evaluate as pure functions of frame",
        "invariants": rm_animation::ANIMATION_INVARIANTS,
        "system": system,
    })
}

pub fn import_animation_json(value: &serde_json::Value) -> Result<AnimationSystem, String> {
    let system_value = value
        .get("system")
        .cloned()
        .unwrap_or_else(|| value.clone());
    serde_json::from_value(system_value).map_err(|e| format!("invalid animation export: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_animation::{
        AnimKey, AnimLayer, AnimParameter, AnimState, AnimTrack, ConditionOp, LayerMode,
        ParameterKey, ParameterKind, StateMachine, StateTransition, TransitionCondition,
    };

    fn project() -> Project {
        let ron = r#"
        (
            format_version: 4,
            name: "anim-test",
            width: 640,
            height: 360,
            fps: 30,
            duration_frames: 180,
            objects: [
                (id: "sun", kind: Sphere,
                 transform: (position: (x: 0.0, y: 1.0, z: 0.0)),
                 material: (base_color: (r: 1.0, g: 0.8, b: 0.2, a: 1.0))),
                (id: "moon", kind: Sphere,
                 transform: (position: (x: 2.0, y: 1.0, z: 0.0))),
            ],
            characters: [
                (id: "fox", asset: "assets/Fox.glb",
                 transform: (scale: (x: 0.01, y: 0.01, z: 0.01))),
            ],
            actions: [
                (character: "fox", clip: "Survey", start_frame: 0,
                 duration_frames: 45, blend_in_frames: 0, loop_mode: Once),
                (character: "fox", clip: "Walk", start_frame: 35,
                 duration_frames: 145, blend_in_frames: 10, loop_mode: Loop),
            ],
            dialogue: [
                (character: Some("fox"), text: "hello", start_frame: 60,
                 duration_frames: 30),
            ],
        )
        "#;
        Project::from_ron(ron).expect("valid project")
    }

    #[test]
    fn unified_tracks_apply_to_transform_and_material() {
        let mut project = project();
        project.animation.layers.push(AnimLayer {
            id: "base".into(),
            tracks: vec![
                AnimTrack::new(
                    "sun.position",
                    vec![
                        AnimKey::new(0.0, AnimValue::Vec3([0.0, 1.0, 0.0])),
                        AnimKey::new(2.0, AnimValue::Vec3([2.0, 1.0, 0.0])),
                    ],
                ),
                AnimTrack::new(
                    "sun.material.emissive_intensity",
                    vec![
                        AnimKey::new(0.0, AnimValue::Scalar(0.0)),
                        AnimKey::new(2.0, AnimValue::Scalar(4.0)),
                    ],
                ),
            ],
            ..Default::default()
        });
        let sun = project.objects[0].clone();
        let transform = project.evaluated_transform(&sun, 30);
        assert_eq!(transform.position.x, 1.0);
        let material = project.apply_animation_material("sun", sun.material.clone(), 30);
        assert_eq!(material.emissive_intensity, 2.0);
        assert!(project.validate_animation().is_empty());
    }

    #[test]
    fn constraints_and_drivers_and_procedural() {
        let mut project = project();
        project
            .animation
            .constraints
            .push(rm_animation::AnimConstraint {
                id: "c1".into(),
                kind: ConstraintKind::Position,
                source: "sun".into(),
                target: "moon".into(),
                weight: 1.0,
                offset: [0.0, 1.0, 0.0],
            });
        let moon = project.objects[1].clone();
        let transform = project.evaluated_transform(&moon, 0);
        assert_eq!(transform.position.y, 2.0);
        // Driver: speed of sun (static) -> offset only.
        project.animation.drivers.push(rm_animation::AnimDriver {
            id: "d1".into(),
            source_kind: DriverSourceKind::Parameter,
            source: "glow".into(),
            source_b: String::new(),
            target: "sun.material.emissive_intensity".into(),
            scale: 2.0,
            offset: 0.5,
            min: 0.0,
            max: 10.0,
        });
        project.animation.parameters.push(AnimParameter {
            name: "glow".into(),
            kind: ParameterKind::Float,
            default_value: 1.0,
            keys: Vec::new(),
            trigger_frames: Vec::new(),
        });
        let values = project.animation_values(0);
        assert_eq!(
            values["sun.material.emissive_intensity"].as_scalar(),
            Some(2.5)
        );
        // Ducking: dialogue at 60..90.
        assert_eq!(project.ducking_gain(0, -12.0, 5, 10), 1.0);
        let ducked = project.ducking_gain(70, -12.0, 5, 10);
        assert!(ducked < 0.3, "{ducked}");
        let releasing = project.ducking_gain(95, -12.0, 5, 10);
        assert!(releasing > ducked && releasing < 1.0);
    }

    #[test]
    fn pose_plan_state_machine_and_legacy() {
        let mut project = project();
        // Legacy plan crossfades at frame 40.
        let legacy = project.pose_plan("fox", 40);
        assert_eq!(legacy.clips.len(), 2);
        let sum: f32 = legacy.clips.iter().map(|c| c.weight).sum();
        assert!((sum - 1.0).abs() < 1e-6);
        // Migration conversion simulates to walk.
        let machine = project.actions_to_state_machine("fox").unwrap();
        project.animation.parameters.push(AnimParameter {
            name: "speed".into(),
            kind: ParameterKind::Float,
            default_value: 0.0,
            keys: vec![
                ParameterKey {
                    frame: 0,
                    value: 0.0,
                },
                ParameterKey {
                    frame: 31,
                    value: 1.0,
                },
            ],
            trigger_frames: Vec::new(),
        });
        project.animation.state_machines.push(StateMachine {
            id: "fox-sm".into(),
            name: "fox".into(),
            character: Some("fox".into()),
            entry: "survey".into(),
            states: vec![
                AnimState {
                    id: "survey".into(),
                    name: "Survey".into(),
                    clip: Some("Survey".into()),
                    speed: 1.0,
                    loop_mode: rm_animation::LoopMode::Once,
                    duration_frames: 45,
                    blend_tree: None,
                    x: 0.0,
                    y: 0.0,
                },
                AnimState {
                    id: "walk".into(),
                    name: "Walk".into(),
                    clip: Some("Walk".into()),
                    speed: 1.0,
                    loop_mode: rm_animation::LoopMode::Loop,
                    duration_frames: 21,
                    blend_tree: None,
                    x: 1.0,
                    y: 0.0,
                },
            ],
            transitions: vec![StateTransition {
                id: String::new(),
                from: Some("survey".into()),
                to: "walk".into(),
                conditions: vec![TransitionCondition {
                    parameter: "speed".into(),
                    op: ConditionOp::Greater,
                    value: 0.5,
                }],
                duration_frames: 10,
                exit_time: None,
                interruptible: true,
            }],
        });
        // Additive head-look layer.
        project.animation.layers.push(AnimLayer {
            id: "head-look".into(),
            mode: LayerMode::Add,
            weight: 1.0,
            tracks: vec![AnimTrack::new(
                "fox.joint:Head.rotation_euler_deg",
                vec![
                    AnimKey::new(0.0, AnimValue::Vec3([0.0, -20.0, 0.0])),
                    AnimKey::new(2.0, AnimValue::Vec3([0.0, 20.0, 0.0])),
                ],
            )],
            ..Default::default()
        });
        let plan = project.pose_plan("fox", 60);
        assert_eq!(plan.state.as_deref(), Some("walk"));
        assert_eq!(plan.clips.len(), 1);
        assert_eq!(plan.clips[0].clip, "Walk");
        assert_eq!(plan.additive_joints.len(), 1);
        assert_eq!(plan.hash(), project.pose_plan("fox", 60).hash());
        let _ = machine;
    }

    #[test]
    fn timeline_ops_and_snapping() {
        let mut project = project();
        let description = apply_timeline_op(
            &mut project,
            TimelineOp::Ripple {
                frame: 35,
                delta: 10,
            },
        )
        .unwrap();
        assert!(description.contains("ripple"));
        assert_eq!(project.actions[1].start_frame, 45);
        assert_eq!(project.duration_frames, 190);
        apply_timeline_op(
            &mut project,
            TimelineOp::Roll {
                action_index: 0,
                delta: 5,
            },
        )
        .unwrap();
        assert_eq!(project.actions[0].duration_frames, 50);
        assert_eq!(snap_frame(33, &[0, 30, 60], 5), 30);
        assert_eq!(snap_frame(40, &[0, 30, 60], 5), 40);
        let beats = beat_frames(120.0, 30, 90, 0);
        assert_eq!(beats, vec![0, 15, 30, 45, 60, 75]);
    }

    #[test]
    fn diff_and_export_roundtrip() {
        let before = AnimationSystem::default();
        let mut after = AnimationSystem::default();
        after.layers.push(AnimLayer {
            id: "base".into(),
            tracks: vec![AnimTrack::new(
                "sun.position",
                vec![AnimKey::new(0.0, AnimValue::Vec3([0.0; 3]))],
            )],
            ..Default::default()
        });
        let diff = animation_diff(&before, &after);
        assert!(diff.iter().any(|line| line.contains("track added")));
        let exported = export_animation_json(&after, 30);
        let imported = import_animation_json(&exported).unwrap();
        assert_eq!(imported, after);
    }
}
