//! Wave 14 character acting layer (RM-1401..1450):
//! locomotion + blend spaces, character state, gestures,
//! interaction anchors, prop attachment, facial/viseme/
//! lip-sync, eye/head tracking, emotion layers, dialogue
//! timing, crowd variation, character LODs, animation
//! compression, retarget profiles, clip library, acting
//! beats/notes, variants/localization, health diagnostics.
//!
//! Evaluation is a pure function of (project, frame): no
//! wall clock, seeded procedural layers only. The system is
//! additive — projects without `acting` serialize and render
//! exactly as before (golden gate).

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::animation::{AdditiveJoint, PoseClipWeight};
use crate::rig::{scalar_at, ChannelValue, ScalarKey};
use crate::{Color, DialogueLine, Project, Transform, Vec3};

pub const ACTING_SCHEMA_VERSION: u32 = 1;

pub const ACTING_INVARIANTS: &[&str] = &[
    "acting evaluation is a pure function of project + frame",
    "blend-space and locomotion clip weights are finite and sum to 1 when clips exist",
    "facial channel values stay inside authored min/max ranges",
    "viseme weights are finite, non-negative, and deterministic for text + timing",
    "blink and saccade layers are seeded; no wall clock is read",
    "prop attachment windows are explicit; outside them the prop is authored/free",
    "crowd instances are deterministic in phase, speed, color, and LOD",
    "projects without acting data render bit-identically to before",
    "unknown characters, rigs, objects, sockets, and clips are validation errors, never silent",
    "compression reports its measured max error; lossy settings are never hidden",
];

fn one_f32() -> f32 {
    1.0
}
fn default_schema() -> u32 {
    ACTING_SCHEMA_VERSION
}
fn default_true() -> bool {
    true
}
fn default_blink_interval() -> u64 {
    96
}
fn default_blink_duration() -> u64 {
    7
}
fn default_walk_speed() -> f32 {
    1.0
}
fn default_run_speed() -> f32 {
    2.4
}
fn default_turn_threshold() -> f32 {
    55.0
}
fn default_language() -> String {
    "bn".to_string()
}
fn default_lod() -> String {
    "full".to_string()
}
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn envelope(frame: u64, start: u64, duration: u64) -> f32 {
    if duration == 0 || frame < start || frame >= start + duration {
        return 0.0;
    }
    let local = (frame - start) as f32 / duration as f32;
    let ramp = 0.18;
    if local < ramp {
        smoothstep(local / ramp)
    } else if local > 1.0 - ramp {
        smoothstep((1.0 - local) / ramp)
    } else {
        1.0
    }
}
fn hash01(seed: u64, index: u64) -> f32 {
    let mut z = seed
        .wrapping_add(index.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z = (z ^ (z >> 27)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RootMotionMode {
    #[default]
    InPlace,
    WorldMotion,
    Extracted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocomotionConfig {
    #[serde(default)]
    pub idle_clip: String,
    #[serde(default)]
    pub walk_clip: String,
    #[serde(default)]
    pub run_clip: String,
    #[serde(default)]
    pub turn_clip: String,
    #[serde(default)]
    pub stop_clip: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub speed_keys: Vec<ScalarKey>,
    /// Heading degrees; 0 = +X, positive rotates toward +Z in
    /// acting space (renderer adds it to authored yaw).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direction_keys: Vec<ScalarKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotion_keys: Vec<ScalarKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intensity_keys: Vec<ScalarKey>,
    #[serde(default)]
    pub root_motion: RootMotionMode,
    #[serde(default = "one_f32")]
    pub stride_scale: f32,
    #[serde(default = "default_walk_speed")]
    pub walk_speed: f32,
    #[serde(default = "default_run_speed")]
    pub run_speed: f32,
    #[serde(default = "default_turn_threshold")]
    pub turn_threshold_deg: f32,
    /// 0..1 foot-IK slope adaptation strength (consumed by
    /// rig foot-plant chains when authored).
    #[serde(default)]
    pub slope_adaptation: f32,
    #[serde(default)]
    pub foot_planting: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub foot_chains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ground_height_keys: Vec<ScalarKey>,
}
impl Default for LocomotionConfig {
    fn default() -> Self {
        Self {
            idle_clip: String::new(),
            walk_clip: String::new(),
            run_clip: String::new(),
            turn_clip: String::new(),
            stop_clip: String::new(),
            speed_keys: Vec::new(),
            direction_keys: Vec::new(),
            emotion_keys: Vec::new(),
            intensity_keys: Vec::new(),
            root_motion: RootMotionMode::InPlace,
            stride_scale: 1.0,
            walk_speed: default_walk_speed(),
            run_speed: default_run_speed(),
            turn_threshold_deg: default_turn_threshold(),
            slope_adaptation: 0.0,
            foot_planting: false,
            foot_chains: Vec::new(),
            ground_height_keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendSample {
    pub id: String,
    pub clip: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub speed: f32,
    #[serde(default)]
    pub direction: f32,
    #[serde(default)]
    pub emotion: f32,
    #[serde(default)]
    pub intensity: f32,
    #[serde(default = "one_f32")]
    pub playback_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlendSpace {
    pub id: String,
    #[serde(default = "one_f32")]
    pub dimensions: f32,
    #[serde(default)]
    pub samples: Vec<BlendSample>,
}

/// Inverse-distance blend weights in (x, y); normalized.
pub fn blend_space_weights(space: &BlendSpace, x: f32, y: f32) -> Vec<(String, f32)> {
    if space.samples.is_empty() {
        return Vec::new();
    }
    let mut raw: Vec<(String, f32)> = space
        .samples
        .iter()
        .map(|sample| {
            let dx = sample.x - x;
            let dy = if space.dimensions >= 2.0 {
                sample.y - y
            } else {
                0.0
            };
            let distance = (dx * dx + dy * dy).sqrt();
            (sample.clip.clone(), 1.0 / (0.05 + distance * distance))
        })
        .collect();
    let total: f32 = raw.iter().map(|(_, w)| *w).sum();
    if total > 0.0 {
        for (_, weight) in &mut raw {
            *weight /= total;
        }
    }
    raw.retain(|(_, weight)| *weight > 0.001);
    let kept: f32 = raw.iter().map(|(_, w)| *w).sum();
    if kept > 0.0 {
        for (_, weight) in &mut raw {
            *weight /= kept;
        }
    }
    raw
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CharacterStateMachineConfig {
    #[serde(default)]
    pub movement_states: Vec<String>,
    #[serde(default)]
    pub gesture_states: Vec<String>,
    #[serde(default)]
    pub dialogue_states: Vec<String>,
    #[serde(default)]
    pub interaction_states: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GestureAssignment {
    pub id: String,
    /// point | explain | wave | think | pickup | custom.
    #[serde(default)]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<String>,
    #[serde(default)]
    pub start_frame: u64,
    #[serde(default)]
    pub duration_frames: u64,
    #[serde(default = "one_f32")]
    pub weight: f32,
    /// Bones the procedural gesture drives (additive).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bones: Vec<String>,
    /// dialogue | event | manual | emphasis.
    #[serde(default)]
    pub trigger: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionAnchor {
    pub id: String,
    /// handshake | pickup | door | target | custom.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub position: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default = "one_f32")]
    pub radius: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropAttachment {
    pub id: String,
    pub object: String,
    pub socket: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grip_pose: Option<String>,
    #[serde(default)]
    pub attach_frame: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detach_frame: Option<u64>,
    #[serde(default)]
    pub grip_offset: [f32; 3],
    #[serde(default)]
    pub grip_rotation_euler_deg: [f32; 3],
    /// Parent-switch blend length at attach/detach.
    #[serde(default)]
    pub blend_frames: u64,
}
impl PropAttachment {
    pub fn weight_at(&self, frame: u64) -> f32 {
        if frame < self.attach_frame {
            return 0.0;
        }
        if let Some(detach) = self.detach_frame {
            if frame >= detach {
                return 0.0;
            }
        }
        if self.blend_frames == 0 {
            return 1.0;
        }
        let fade_in = smoothstep((frame - self.attach_frame) as f32 / self.blend_frames as f32);
        let fade_out = match self.detach_frame {
            Some(detach) if detach > frame && detach - frame < self.blend_frames => {
                smoothstep((detach - frame) as f32 / self.blend_frames as f32)
            }
            _ => 1.0,
        };
        fade_in.min(fade_out)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FacialChannelDef {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "one_f32")]
    pub max: f32,
    #[serde(default)]
    pub default_value: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub morph_target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
    #[serde(default)]
    pub bone_axis: [f32; 3],
    #[serde(default)]
    pub bone_range_deg: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpressionPreset {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub values: Vec<ChannelValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LipSyncConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// text | explicit | audio_energy | subtitle.
    #[serde(default)]
    pub source: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub smoothing: f32,
    #[serde(default = "one_f32")]
    pub jaw_scale: f32,
    /// Authored confidence for audio-driven layers (0..1).
    #[serde(default = "one_f32")]
    pub confidence: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub explicit_keys: Vec<VisemeKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_energy_keys: Vec<ScalarKey>,
}
impl Default for LipSyncConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            source: "text".to_string(),
            language: default_language(),
            smoothing: 0.35,
            jaw_scale: 1.0,
            confidence: 1.0,
            explicit_keys: Vec::new(),
            audio_energy_keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisemeKey {
    pub frame: u64,
    pub viseme: String,
    #[serde(default = "one_f32")]
    pub weight: f32,
}

/// Procedural face overlay binding: a scene object whose
/// transform is driven by a facial channel. This is how a
/// morph-less asset (the fox) still shows mouth/eye motion;
/// morph/bone driving remains the primary path when present.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceObjectBinding {
    pub channel: String,
    pub object: String,
    /// scale_x | scale_y | scale_z | offset_x | offset_y.
    #[serde(default)]
    pub axis: String,
    #[serde(default = "one_f32")]
    pub scale: f32,
    #[serde(default)]
    pub offset: f32,
    /// Follow the character root offset (default true).
    #[serde(default = "default_true")]
    pub follow_root: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FacialConfig {
    #[serde(default)]
    pub channels: Vec<FacialChannelDef>,
    #[serde(default)]
    pub expression_presets: Vec<ExpressionPreset>,
    #[serde(default)]
    pub viseme_set: Vec<String>,
    #[serde(default)]
    pub lip_sync: LipSyncConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_objects: Vec<FaceObjectBinding>,
    #[serde(default)]
    pub jaw_bone: String,
    #[serde(default)]
    pub head_bone: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eye_bones: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EyeConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look_target: Option<String>,
    #[serde(default)]
    pub look_at_camera: bool,
    #[serde(default)]
    pub head_weight: f32,
    #[serde(default = "one_f32")]
    pub eye_weight: f32,
    #[serde(default = "default_blink_interval")]
    pub blink_interval_frames: u64,
    #[serde(default = "default_blink_duration")]
    pub blink_duration_frames: u64,
    #[serde(default)]
    pub saccade_seed: u64,
    #[serde(default)]
    pub saccade_amplitude_deg: f32,
    #[serde(default = "default_true")]
    pub blink_enabled: bool,
}
impl Default for EyeConfig {
    fn default() -> Self {
        Self {
            look_target: None,
            look_at_camera: false,
            head_weight: 0.45,
            eye_weight: 1.0,
            blink_interval_frames: default_blink_interval(),
            blink_duration_frames: default_blink_duration(),
            saccade_seed: 14,
            saccade_amplitude_deg: 2.5,
            blink_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmotionLayer {
    pub id: String,
    pub emotion: String,
    #[serde(default)]
    pub start_frame: u64,
    #[serde(default)]
    pub duration_frames: u64,
    #[serde(default = "one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub values: Vec<ChannelValue>,
    /// Micro-expression intensity (seeded, deterministic).
    #[serde(default)]
    pub micro_intensity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogueActingConfig {
    #[serde(default = "default_true")]
    pub auto_visemes: bool,
    #[serde(default)]
    pub auto_gestures: bool,
    #[serde(default)]
    pub gesture_kinds: Vec<String>,
    #[serde(default)]
    pub emphasis_frames: Vec<u64>,
}
impl Default for DialogueActingConfig {
    fn default() -> Self {
        Self {
            auto_visemes: true,
            auto_gestures: false,
            gesture_kinds: vec!["explain".to_string()],
            emphasis_frames: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterLodConfig {
    #[serde(default = "default_lod")]
    pub level: String,
    #[serde(default)]
    pub max_bones: u32,
    #[serde(default = "default_true")]
    pub facial_enabled: bool,
    #[serde(default)]
    pub crowd: bool,
    /// Distance thresholds [full, medium, low] in world units.
    #[serde(default)]
    pub distances: [f32; 3],
}
impl Default for CharacterLodConfig {
    fn default() -> Self {
        Self {
            level: default_lod(),
            max_bones: 0,
            facial_enabled: true,
            crowd: false,
            distances: [6.0, 14.0, 30.0],
        }
    }
}
impl CharacterLodConfig {
    pub fn level_at_distance(&self, distance: f32) -> String {
        if distance <= self.distances[0] {
            "full".to_string()
        } else if distance <= self.distances[1] {
            "medium".to_string()
        } else if distance <= self.distances[2] {
            "low".to_string()
        } else {
            "culled".to_string()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterVariant {
    pub id: String,
    #[serde(default)]
    pub material_tint: Color,
    #[serde(default = "one_f32")]
    pub proportion_scale: f32,
    #[serde(default)]
    pub accessory_objects: Vec<String>,
}
impl Default for CharacterVariant {
    fn default() -> Self {
        Self {
            id: String::new(),
            material_tint: Color::new(1.0, 1.0, 1.0, 1.0),
            proportion_scale: 1.0,
            accessory_objects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecondaryMotionHook {
    pub id: String,
    /// hair | accessory | cloth | tail.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub bone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    #[serde(default)]
    pub stiffness: f32,
    #[serde(default)]
    pub damping: f32,
    #[serde(default)]
    pub amplitude: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContactShadowConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub opacity: f32,
    #[serde(default)]
    pub ground_height: f32,
}
impl Default for ContactShadowConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            radius: 0.55,
            opacity: 0.35,
            ground_height: 0.01,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalizedVariant {
    pub language: String,
    #[serde(default)]
    pub emotion: String,
    #[serde(default)]
    pub gesture_kind: String,
    #[serde(default)]
    pub subtitle_style: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterProfile {
    pub id: String,
    pub character: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rig: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locomotion: Option<LocomotionConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend_space: Option<BlendSpace>,
    #[serde(default)]
    pub state_machine: CharacterStateMachineConfig,
    #[serde(default)]
    pub gestures: Vec<GestureAssignment>,
    #[serde(default)]
    pub anchors: Vec<InteractionAnchor>,
    #[serde(default)]
    pub props: Vec<PropAttachment>,
    #[serde(default)]
    pub facial: FacialConfig,
    #[serde(default)]
    pub eye: EyeConfig,
    #[serde(default)]
    pub emotions: Vec<EmotionLayer>,
    #[serde(default)]
    pub dialogue: DialogueActingConfig,
    #[serde(default)]
    pub lod: CharacterLodConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<CharacterVariant>,
    #[serde(default)]
    pub secondary_motion: Vec<SecondaryMotionHook>,
    #[serde(default)]
    pub contact_shadow: ContactShadowConfig,
    #[serde(default)]
    pub localized_variants: Vec<LocalizedVariant>,
    #[serde(default)]
    pub notes: Vec<String>,
}
impl CharacterProfile {
    pub fn new(id: &str, character: &str) -> Self {
        Self {
            id: id.to_string(),
            character: character.to_string(),
            rig: None,
            locomotion: None,
            blend_space: None,
            state_machine: CharacterStateMachineConfig {
                movement_states: vec![
                    "idle".into(),
                    "walk".into(),
                    "run".into(),
                    "turn".into(),
                    "stop".into(),
                ],
                gesture_states: vec!["none".into(), "point".into(), "explain".into()],
                dialogue_states: vec!["silent".into(), "speaking".into()],
                interaction_states: vec!["free".into(), "pickup".into(), "holding".into()],
            },
            gestures: Vec::new(),
            anchors: Vec::new(),
            props: Vec::new(),
            facial: FacialConfig::default(),
            eye: EyeConfig::default(),
            emotions: Vec::new(),
            dialogue: DialogueActingConfig::default(),
            lod: CharacterLodConfig::default(),
            variant: None,
            secondary_motion: Vec::new(),
            contact_shadow: ContactShadowConfig::default(),
            localized_variants: Vec::new(),
            notes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrowdGroup {
    pub id: String,
    pub character: String,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub spacing: [f32; 3],
    #[serde(default)]
    pub origin: [f32; 3],
    #[serde(default)]
    pub clip: String,
    #[serde(default)]
    pub phase_step_frames: i64,
    #[serde(default)]
    pub speed_variation: f32,
    #[serde(default)]
    pub color_variation: f32,
    #[serde(default = "default_lod")]
    pub lod: String,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub columns: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClipLibraryEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub clip: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub duration_seconds: f32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub preview_frame: u64,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub rig_profile: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetargetProfile {
    pub id: String,
    /// locomotion | upper_body | gesture | facial.
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub role_weights: Vec<ChannelValue>,
    #[serde(default = "default_true")]
    pub proportion_scaling: bool,
    #[serde(default)]
    pub root_motion: bool,
    #[serde(default)]
    pub in_place: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActingBeat {
    pub id: String,
    /// entrance | exit | turn | emphasis | pickup | look.
    #[serde(default)]
    pub kind: String,
    pub character: String,
    #[serde(default)]
    pub frame: u64,
    #[serde(default)]
    pub duration_frames: u64,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActingNote {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(default)]
    pub frame: u64,
    #[serde(default)]
    pub intent: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterActingSystem {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub profiles: Vec<CharacterProfile>,
    #[serde(default)]
    pub crowd_groups: Vec<CrowdGroup>,
    #[serde(default)]
    pub clip_library: Vec<ClipLibraryEntry>,
    #[serde(default)]
    pub retarget_profiles: Vec<RetargetProfile>,
    #[serde(default)]
    pub acting_beats: Vec<ActingBeat>,
    #[serde(default)]
    pub notes: Vec<ActingNote>,
}
impl Default for CharacterActingSystem {
    fn default() -> Self {
        Self {
            schema_version: ACTING_SCHEMA_VERSION,
            profiles: Vec::new(),
            crowd_groups: Vec::new(),
            clip_library: Vec::new(),
            retarget_profiles: Vec::new(),
            acting_beats: Vec::new(),
            notes: Vec::new(),
        }
    }
}
impl CharacterActingSystem {
    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
            && self.crowd_groups.is_empty()
            && self.clip_library.is_empty()
            && self.retarget_profiles.is_empty()
            && self.acting_beats.is_empty()
            && self.notes.is_empty()
    }
    pub fn profile_for(&self, character: &str) -> Option<&CharacterProfile> {
        self.profiles.iter().find(|p| p.character == character)
    }
}

// ---------- visemes / lip-sync ----------

pub const VISEME_SET: &[&str] = &[
    "rest", "aa", "ee", "oo", "mbp", "fv", "s", "kg", "ch", "td", "l", "r", "w",
];

/// Segment text into speakable units: Bangla conjuncts stay
/// together (virama joins the next consonant; vowel signs and
/// combining marks attach to the previous unit).
pub fn speakable_units(text: &str) -> Vec<String> {
    let mut units: Vec<String> = Vec::new();
    let mut join_next = false;
    for ch in text.chars() {
        if ch.is_whitespace() || "।,.!?;:'\"()[]-–—".contains(ch) {
            join_next = false;
            continue;
        }
        let combining = matches!(ch,
            '\u{0981}'..='\u{0983}' | '\u{09bc}' | '\u{09be}'..='\u{09c4}'
            | '\u{09c7}'..='\u{09c8}' | '\u{09cb}'..='\u{09cd}' | '\u{09d7}'
            | '\u{09e2}'..='\u{09e3}' | '\u{09fe}' | '\u{0300}'..='\u{036f}');
        if (combining || join_next) && !units.is_empty() {
            units.last_mut().expect("checked").push(ch);
        } else {
            units.push(ch.to_string());
        }
        join_next = ch == '\u{09cd}'; // virama
    }
    units
}

/// Viseme for one speakable unit (Bangla + English).
pub fn viseme_for_unit(unit: &str) -> &'static str {
    // ড়/ঢ়/য় are base + nukta (two codepoints).
    if unit.starts_with("ড়") || unit.starts_with("ঢ়") {
        return "r";
    }
    if unit.starts_with("য়") {
        return "ee";
    }
    let first = unit.chars().next().unwrap_or(' ');
    match first {
        'অ' | 'আ' | 'া' => "aa",
        'ই' | 'ঈ' | 'এ' | 'ঐ' | 'য' => "ee",
        'উ' | 'ঊ' | 'ও' | 'ঔ' => "oo",
        'ম' | 'ব' | 'প' | 'ভ' => "mbp",
        'ফ' => "fv",
        'শ' | 'ষ' | 'স' | 'হ' => "s",
        'ক' | 'খ' | 'গ' | 'ঘ' | 'ঙ' => "kg",
        'চ' | 'ছ' | 'জ' | 'ঝ' | 'ঞ' => "ch",
        'ট' | 'ঠ' | 'ড' | 'ঢ' | 'ত' | 'থ' | 'দ' | 'ধ' | 'ণ' | 'ন' => "td",
        'ল' => "l",
        'র' => "r",
        _ => {
            let lower = unit.to_lowercase();
            if lower.starts_with("sh") || lower.starts_with("ch") || lower.starts_with("j") {
                "ch"
            } else {
                match lower.chars().next().unwrap_or(' ') {
                    'a' => "aa",
                    'e' | 'i' | 'y' => "ee",
                    'o' | 'u' => "oo",
                    'm' | 'b' | 'p' => "mbp",
                    'f' | 'v' => "fv",
                    's' | 'z' | 'x' => "s",
                    'k' | 'g' | 'q' | 'c' => "kg",
                    't' | 'd' | 'n' => "td",
                    'l' => "l",
                    'r' => "r",
                    'w' => "w",
                    'h' => "s",
                    _ => "aa",
                }
            }
        }
    }
}

pub fn jaw_for_viseme(viseme: &str) -> f32 {
    match viseme {
        "aa" => 0.85,
        "oo" => 0.5,
        "ee" => 0.28,
        "kg" => 0.45,
        "ch" => 0.38,
        "td" => 0.34,
        "s" => 0.2,
        "fv" => 0.16,
        "mbp" => 0.02,
        "l" | "r" => 0.3,
        "w" => 0.42,
        _ => 0.0,
    }
}

/// Viseme weights at a dialogue line + frame. Word timings,
/// when authored, localize progress inside the active word.
pub fn dialogue_visemes(
    line: &DialogueLine,
    frame: u64,
    smoothing: f32,
) -> (String, Vec<ChannelValue>) {
    if frame < line.start_frame || frame >= line.end_frame() || line.duration_frames == 0 {
        return (
            "rest".to_string(),
            vec![ChannelValue {
                name: "viseme_rest".into(),
                value: 1.0,
            }],
        );
    }
    let (text, progress) = if let Some(word) = line
        .words
        .iter()
        .find(|w| frame >= w.start_frame && frame < w.end_frame)
    {
        let span = (word.end_frame - word.start_frame).max(1) as f32;
        (word.text.clone(), (frame - word.start_frame) as f32 / span)
    } else {
        (
            line.text.clone(),
            (frame - line.start_frame) as f32 / line.duration_frames as f32,
        )
    };
    let units = speakable_units(&text);
    if units.is_empty() {
        return ("rest".to_string(), Vec::new());
    }
    let position = progress.clamp(0.0, 0.999) * units.len() as f32;
    let index = (position.floor() as usize).min(units.len() - 1);
    let frac = position - index as f32;
    let current = viseme_for_unit(&units[index]);
    let mut weights: BTreeMap<String, f32> = BTreeMap::new();
    let blend = (smoothing.clamp(0.0, 1.0) * 0.5) * smoothstep((frac - 0.5).max(0.0) * 2.0);
    *weights.entry(format!("viseme_{current}")).or_default() += 1.0 - blend;
    if blend > 0.0 && index + 1 < units.len() {
        let next = viseme_for_unit(&units[index + 1]);
        *weights.entry(format!("viseme_{next}")).or_default() += blend;
    }
    let jaw: f32 = weights
        .iter()
        .map(|(name, weight)| jaw_for_viseme(name.strip_prefix("viseme_").unwrap_or(name)) * weight)
        .sum();
    let mut out: Vec<ChannelValue> = weights
        .into_iter()
        .map(|(name, value)| ChannelValue { name, value })
        .collect();
    out.push(ChannelValue {
        name: "jaw_open".into(),
        value: jaw,
    });
    (current.to_string(), out)
}

pub fn blink_at(frame: u64, interval: u64, duration: u64, seed: u64) -> f32 {
    if interval == 0 || duration == 0 {
        return 0.0;
    }
    // Deterministic jitter per blink cycle.
    let cycle = frame / interval;
    let jitter = (hash01(seed, cycle) * (interval as f32 * 0.35)) as u64;
    let start = cycle * interval + jitter;
    if frame < start || frame >= start + duration {
        return 0.0;
    }
    let t = (frame - start) as f32 / duration as f32;
    (std::f32::consts::PI * t).sin().clamp(0.0, 1.0)
}

pub fn saccade_at(frame: u64, seed: u64, amplitude_deg: f32) -> [f32; 2] {
    let step = frame / 18;
    let x = (hash01(seed ^ 0x5acc, step) - 0.5) * 2.0 * amplitude_deg;
    let y = (hash01(seed ^ 0x5acd, step) - 0.5) * amplitude_deg;
    [x, y]
}

// ---------- evaluation ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropState {
    pub id: String,
    pub object: String,
    pub socket: String,
    pub weight: f32,
    pub attached: bool,
    pub grip_offset: [f32; 3],
    pub grip_rotation_euler_deg: [f32; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrowdInstance {
    pub group: String,
    pub index: u32,
    pub position: [f32; 3],
    pub heading_deg: f32,
    pub phase_frame: u64,
    pub speed: f32,
    pub color: [f32; 4],
    pub lod: String,
    pub clip: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActingEvaluation {
    pub character: String,
    pub frame: u64,
    pub movement_state: String,
    pub gesture_state: String,
    pub dialogue_state: String,
    pub interaction_state: String,
    pub speed: f32,
    pub direction_deg: f32,
    pub emotion: f32,
    pub intensity: f32,
    pub clips: Vec<PoseClipWeight>,
    pub additive_joints: Vec<AdditiveJoint>,
    pub root_offset: [f32; 3],
    pub heading_deg: f32,
    pub stride_scale: f32,
    pub facial: BTreeMap<String, f32>,
    pub viseme: String,
    pub jaw_open: f32,
    pub blink: f32,
    pub gaze_yaw_deg: f32,
    pub gaze_pitch_deg: f32,
    pub head_euler_deg: [f32; 3],
    pub eye_contact: bool,
    pub props: Vec<PropState>,
    pub events: Vec<String>,
    pub lod: String,
    pub hash: String,
}

fn gesture_joints(kind: &str, bones: &[String], phase: f32, weight: f32) -> Vec<AdditiveJoint> {
    let wave = (phase * std::f32::consts::TAU).sin();
    let lift = smoothstep((phase * 2.0).min(1.0)) * smoothstep(((1.0 - phase) * 2.0).min(1.0));
    let defaults: &[&str] = match kind {
        "point" => &["arm", "hand"],
        "wave" => &["arm", "forearm", "hand"],
        "think" => &["forearm", "head"],
        "pickup" => &["spine", "arm", "hand"],
        _ => &["arm", "forearm"],
    };
    let names: Vec<String> = if bones.is_empty() {
        defaults.iter().map(|s| s.to_string()).collect()
    } else {
        bones.to_vec()
    };
    names
        .iter()
        .enumerate()
        .map(|(index, bone)| {
            let rotation = match kind {
                "point" => [-55.0 * lift, 0.0, 12.0 * lift],
                "wave" => [-120.0 * lift, 0.0, 28.0 * wave * lift],
                "think" => {
                    if bone.to_lowercase().contains("head") {
                        [10.0 * lift, 14.0 * lift, 6.0 * lift]
                    } else {
                        [-70.0 * lift, 0.0, 35.0 * lift]
                    }
                }
                "pickup" => {
                    if bone.to_lowercase().contains("spine") {
                        [38.0 * lift, 0.0, 0.0]
                    } else {
                        [-62.0 * lift, 0.0, 8.0 * lift]
                    }
                }
                _ => [
                    (-34.0 - 16.0 * wave) * lift,
                    10.0 * wave * lift,
                    (18.0 + index as f32 * 9.0) * lift,
                ],
            };
            AdditiveJoint {
                joint: bone.clone(),
                rotation_euler_deg: rotation,
                weight: weight.clamp(0.0, 1.0),
            }
        })
        .collect()
}

impl Project {
    pub fn acting_profile(&self, character: &str) -> Option<&CharacterProfile> {
        self.acting.profile_for(character)
    }

    fn acting_param(&self, name: &str, frame: u64, keys: &[ScalarKey], fallback: f32) -> f32 {
        if !keys.is_empty() {
            return scalar_at(keys, frame, fallback);
        }
        self.animation
            .parameter(name)
            .map(|p| p.value_at(frame))
            .unwrap_or(fallback)
    }

    /// Full acting evaluation for one character at a frame.
    pub fn acting_evaluation(&self, character: &str, frame: u64) -> Option<ActingEvaluation> {
        let profile = self.acting_profile(character)?;
        let fps = self.fps.max(1) as f32;
        let loco = profile.locomotion.clone().unwrap_or_default();
        let speed = self
            .acting_param("speed", frame, &loco.speed_keys, 0.0)
            .max(0.0);
        let direction = self.acting_param("direction", frame, &loco.direction_keys, 0.0);
        let emotion_param = self.acting_param("emotion", frame, &loco.emotion_keys, 0.0);
        let intensity = self
            .acting_param("intensity", frame, &loco.intensity_keys, 1.0)
            .clamp(0.0, 2.0);
        let prev_speed = if frame > 0 {
            self.acting_param("speed", frame - 1, &loco.speed_keys, 0.0)
                .max(0.0)
        } else {
            speed
        };
        let prev_direction = if frame > 0 {
            self.acting_param("direction", frame - 1, &loco.direction_keys, 0.0)
        } else {
            direction
        };
        let turn_rate = (direction - prev_direction).abs() * fps;
        let movement_state = if speed > 0.05 && turn_rate > loco.turn_threshold_deg {
            "turn"
        } else if speed <= 0.05 && prev_speed > 0.35 {
            "stop"
        } else if speed >= loco.run_speed {
            "run"
        } else if speed >= 0.12 {
            "walk"
        } else {
            "idle"
        }
        .to_string();

        // Clip weights: blend space wins when authored, else
        // locomotion speed blend idle->walk->run.
        let mut clips: Vec<PoseClipWeight> = Vec::new();
        let local_seconds = frame as f32 / fps;
        if let Some(space) = &profile.blend_space {
            if !space.samples.is_empty() {
                let (x, y) = if space.dimensions >= 2.0 {
                    (speed, direction / 90.0 + emotion_param)
                } else {
                    (speed, 0.0)
                };
                for (clip, weight) in blend_space_weights(space, x, y) {
                    let playback = space
                        .samples
                        .iter()
                        .find(|s| s.clip == clip)
                        .map(|s| s.playback_speed)
                        .unwrap_or(1.0);
                    clips.push(PoseClipWeight {
                        clip,
                        local_seconds: local_seconds * playback * loco.stride_scale.max(0.05),
                        weight,
                        loop_mode: rm_animation::LoopMode::Loop,
                        speed: playback,
                    });
                }
            }
        }
        if clips.is_empty() && profile.locomotion.is_some() {
            let walk_t = smoothstep((speed / loco.walk_speed.max(0.01)).clamp(0.0, 1.0));
            let run_t = smoothstep(
                ((speed - loco.walk_speed) / (loco.run_speed - loco.walk_speed).max(0.01))
                    .clamp(0.0, 1.0),
            );
            let mut weighted: Vec<(&str, f32)> = vec![
                (loco.idle_clip.as_str(), (1.0 - walk_t) * (1.0 - run_t)),
                (loco.walk_clip.as_str(), walk_t * (1.0 - run_t)),
                (loco.run_clip.as_str(), run_t),
            ];
            if movement_state == "turn" && !loco.turn_clip.is_empty() {
                weighted = vec![
                    (loco.turn_clip.as_str(), 0.65),
                    (loco.walk_clip.as_str(), 0.35),
                ];
            }
            if movement_state == "stop" && !loco.stop_clip.is_empty() {
                weighted = vec![
                    (loco.stop_clip.as_str(), 0.7),
                    (loco.idle_clip.as_str(), 0.3),
                ];
            }
            let total: f32 = weighted
                .iter()
                .filter(|(clip, _)| !clip.is_empty())
                .map(|(_, w)| *w)
                .sum();
            if total > 0.0 {
                for (clip, weight) in weighted {
                    if clip.is_empty() || weight <= 0.001 {
                        continue;
                    }
                    clips.push(PoseClipWeight {
                        clip: clip.to_string(),
                        local_seconds: local_seconds * loco.stride_scale.max(0.05),
                        weight: weight / total,
                        loop_mode: rm_animation::LoopMode::Loop,
                        speed: 1.0,
                    });
                }
            }
        }

        // Root offset: integrate speed along heading.
        let mut root_offset = [0.0f32; 3];
        if loco.root_motion != RootMotionMode::InPlace {
            let steps = frame;
            for step in 0..steps {
                let s = self
                    .acting_param("speed", step, &loco.speed_keys, 0.0)
                    .max(0.0);
                let heading = self
                    .acting_param("direction", step, &loco.direction_keys, 0.0)
                    .to_radians();
                root_offset[0] += s * heading.cos() / fps;
                root_offset[2] += s * heading.sin() / fps;
            }
            if loco.foot_planting && !loco.ground_height_keys.is_empty() {
                root_offset[1] = scalar_at(&loco.ground_height_keys, frame, 0.0)
                    * loco.slope_adaptation.clamp(0.0, 1.0);
            }
        }

        // Dialogue / facial.
        let line = self
            .dialogue
            .iter()
            .find(|line| {
                line.character.as_deref() == Some(character)
                    && frame >= line.start_frame
                    && frame < line.end_frame()
            })
            .cloned();
        let mut facial: BTreeMap<String, f32> = BTreeMap::new();
        for channel in &profile.facial.channels {
            facial.insert(
                channel.name.clone(),
                channel.default_value.clamp(channel.min, channel.max),
            );
        }
        let localized = line.as_ref().and_then(|line| {
            profile
                .localized_variants
                .iter()
                .find(|v| v.language == line.language)
        });
        let emotion_name = localized
            .map(|v| v.emotion.clone())
            .filter(|e| !e.is_empty())
            .or_else(|| line.as_ref().and_then(|line| line.emotion.clone()))
            .unwrap_or_default();
        if let Some(preset) = profile
            .facial
            .expression_presets
            .iter()
            .find(|p| p.id == emotion_name || p.name == emotion_name)
        {
            for value in &preset.values {
                facial.insert(value.name.clone(), value.value);
            }
        }
        for layer in &profile.emotions {
            let weight = envelope(frame, layer.start_frame, layer.duration_frames)
                * layer.weight.clamp(0.0, 1.0);
            if weight <= 0.0 {
                continue;
            }
            for value in &layer.values {
                let entry = facial.entry(value.name.clone()).or_default();
                *entry += (value.value - *entry) * weight;
            }
            if layer.micro_intensity > 0.0 {
                let micro =
                    (hash01(0x14_2026, frame / 9) - 0.5) * 2.0 * layer.micro_intensity * weight;
                *facial.entry("brow_raise".into()).or_default() += micro;
                *facial.entry("smile".into()).or_default() += micro * 0.6;
            }
        }
        let lip = &profile.facial.lip_sync;
        let mut viseme = "rest".to_string();
        if lip.enabled && profile.dialogue.auto_visemes {
            match lip.source.as_str() {
                "explicit" => {
                    if let Some(key) = lip
                        .explicit_keys
                        .iter()
                        .rev()
                        .find(|key| key.frame <= frame)
                    {
                        viseme = key.viseme.clone();
                        facial.insert(format!("viseme_{viseme}"), key.weight.clamp(0.0, 1.0));
                        facial.insert(
                            "jaw_open".into(),
                            jaw_for_viseme(&viseme) * key.weight * lip.jaw_scale,
                        );
                    }
                }
                "audio_energy" => {
                    let energy = scalar_at(&lip.audio_energy_keys, frame, 0.0).clamp(0.0, 1.0)
                        * lip.confidence.clamp(0.0, 1.0);
                    viseme = if energy > 0.55 {
                        "aa"
                    } else if energy > 0.25 {
                        "ee"
                    } else {
                        "rest"
                    }
                    .to_string();
                    facial.insert(format!("viseme_{viseme}"), energy.max(0.05));
                    facial.insert("jaw_open".into(), energy * 0.85 * lip.jaw_scale);
                    // Audio-driven head/gesture confidence layer.
                    *facial.entry("head_nod".into()).or_default() += energy * 0.25;
                }
                _ => {
                    if let Some(line) = &line {
                        let (current, values) = dialogue_visemes(line, frame, lip.smoothing);
                        viseme = current;
                        for value in values {
                            let scaled = if value.name == "jaw_open" {
                                value.value * lip.jaw_scale
                            } else {
                                value.value
                            };
                            facial.insert(value.name, scaled);
                        }
                    }
                }
            }
        }
        // Blink + saccade + gaze.
        let blink = if profile.eye.blink_enabled && profile.lod.facial_enabled {
            blink_at(
                frame,
                profile.eye.blink_interval_frames,
                profile.eye.blink_duration_frames,
                profile.eye.saccade_seed,
            )
        } else {
            0.0
        };
        facial.insert("blink".into(), blink);
        facial.insert("lid_close".into(), blink);
        let character_transform = self
            .characters
            .iter()
            .find(|c| c.id == character)
            .map(|c| c.transform)
            .unwrap_or_default();
        let origin = Vec3::new(
            character_transform.position.x + root_offset[0],
            character_transform.position.y + 0.65,
            character_transform.position.z + root_offset[2],
        );
        let target_position = if profile.eye.look_at_camera {
            Some(self.evaluated_camera(frame).position)
        } else {
            profile
                .eye
                .look_target
                .as_deref()
                .and_then(|target| self.entity_position(target, frame))
        };
        let (mut gaze_yaw, mut gaze_pitch, eye_contact) = match target_position {
            Some(target) => {
                let delta = target - origin;
                let yaw = delta.z.atan2(delta.x).to_degrees() - direction;
                let horizontal = (delta.x * delta.x + delta.z * delta.z).sqrt().max(0.001);
                let pitch = (-delta.y).atan2(horizontal).to_degrees();
                let wrapped = ((yaw + 540.0) % 360.0) - 180.0;
                (
                    wrapped.clamp(-70.0, 70.0),
                    pitch.clamp(-35.0, 35.0),
                    // Eye contact = target inside combined
                    // head+eye aim range.
                    wrapped.abs() <= 70.0 && pitch.abs() <= 25.0,
                )
            }
            None => (0.0, 0.0, false),
        };
        let saccade = saccade_at(
            frame,
            profile.eye.saccade_seed,
            profile.eye.saccade_amplitude_deg,
        );
        gaze_yaw = (gaze_yaw + saccade[0]).clamp(-75.0, 75.0);
        gaze_pitch = (gaze_pitch + saccade[1]).clamp(-40.0, 40.0);
        facial.insert("eye_yaw".into(), gaze_yaw / 75.0);
        facial.insert("eye_pitch".into(), gaze_pitch / 40.0);
        let head_euler = [
            gaze_pitch * profile.eye.head_weight,
            gaze_yaw * profile.eye.head_weight,
            0.0,
        ];

        // Gestures: authored + dialogue-auto emphasis.
        let mut additive_joints: Vec<AdditiveJoint> = Vec::new();
        let mut gesture_state = "none".to_string();
        let mut gesture_assignments: Vec<GestureAssignment> = profile.gestures.clone();
        if profile.dialogue.auto_gestures {
            if let Some(line) = &line {
                let kind = localized
                    .map(|v| v.gesture_kind.clone())
                    .filter(|k| !k.is_empty())
                    .or_else(|| profile.dialogue.gesture_kinds.first().cloned())
                    .unwrap_or_else(|| "explain".to_string());
                gesture_assignments.push(GestureAssignment {
                    id: format!("auto-dialogue-{}", line.start_frame),
                    kind,
                    clip: None,
                    start_frame: line.start_frame,
                    duration_frames: line.duration_frames,
                    weight: 0.8,
                    bones: Vec::new(),
                    trigger: "dialogue".to_string(),
                });
            }
        }
        for gesture in &gesture_assignments {
            let weight = envelope(frame, gesture.start_frame, gesture.duration_frames)
                * gesture.weight.clamp(0.0, 1.0)
                * intensity;
            if weight <= 0.0 {
                continue;
            }
            gesture_state = gesture.kind.clone();
            let phase = if gesture.duration_frames > 0 {
                (frame - gesture.start_frame) as f32 / gesture.duration_frames as f32
            } else {
                0.0
            };
            additive_joints.extend(gesture_joints(&gesture.kind, &gesture.bones, phase, weight));
            if let Some(clip) = &gesture.clip {
                clips.push(PoseClipWeight {
                    clip: clip.clone(),
                    local_seconds: (frame - gesture.start_frame) as f32 / fps,
                    weight: weight * 0.45,
                    loop_mode: rm_animation::LoopMode::Once,
                    speed: 1.0,
                });
            }
        }
        // Head/eye/jaw additive joints (bone fallback).
        let head_bone = if profile.facial.head_bone.is_empty() {
            "head".to_string()
        } else {
            profile.facial.head_bone.clone()
        };
        additive_joints.push(AdditiveJoint {
            joint: head_bone,
            rotation_euler_deg: head_euler,
            weight: 1.0,
        });
        let jaw = facial
            .get("jaw_open")
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        if !profile.facial.jaw_bone.is_empty() {
            additive_joints.push(AdditiveJoint {
                joint: profile.facial.jaw_bone.clone(),
                rotation_euler_deg: [jaw * 24.0, 0.0, 0.0],
                weight: 1.0,
            });
        }
        for eye_bone in &profile.facial.eye_bones {
            additive_joints.push(AdditiveJoint {
                joint: eye_bone.clone(),
                rotation_euler_deg: [
                    gaze_pitch * profile.eye.eye_weight,
                    gaze_yaw * profile.eye.eye_weight,
                    0.0,
                ],
                weight: 1.0,
            });
        }
        // Secondary motion object sway is reported via facial
        // map keys `secondary:<id>` for renderer object hooks.
        for hook in &profile.secondary_motion {
            let sway = ((frame as f32 / fps) * (2.0 + hook.stiffness * 4.0)).sin()
                * hook.amplitude
                * (1.0 - hook.damping.clamp(0.0, 1.0) * 0.5);
            facial.insert(format!("secondary:{}", hook.id), sway);
        }
        // Clamp facial to authored ranges.
        for channel in &profile.facial.channels {
            if let Some(value) = facial.get_mut(&channel.name) {
                *value = value.clamp(channel.min, channel.max);
            }
        }
        let props: Vec<PropState> = profile
            .props
            .iter()
            .map(|prop| {
                let weight = prop.weight_at(frame);
                PropState {
                    id: prop.id.clone(),
                    object: prop.object.clone(),
                    socket: prop.socket.clone(),
                    weight,
                    attached: weight > 0.0,
                    grip_offset: prop.grip_offset,
                    grip_rotation_euler_deg: prop.grip_rotation_euler_deg,
                }
            })
            .collect();
        let interaction_state = if props.iter().any(|p| p.attached) {
            "holding"
        } else if profile.anchors.iter().any(|anchor| anchor.kind == "pickup") {
            "near_anchor"
        } else {
            "free"
        }
        .to_string();
        let mut events = Vec::new();
        for beat in &self.acting.acting_beats {
            if beat.character == character && beat.frame == frame {
                events.push(format!("beat:{}:{}", beat.kind, beat.id));
            }
        }
        for prop in &profile.props {
            if prop.attach_frame == frame {
                events.push(format!("prop_attach:{}", prop.id));
            }
            if prop.detach_frame == Some(frame) {
                events.push(format!("prop_detach:{}", prop.id));
            }
        }
        if line.as_ref().map(|line| line.start_frame) == Some(frame) {
            events.push("dialogue_start".to_string());
        }
        let camera_distance = (self.evaluated_camera(frame).position - origin).length();
        let lod = profile.lod.level_at_distance(camera_distance);
        let mut evaluation = ActingEvaluation {
            character: character.to_string(),
            frame,
            movement_state,
            gesture_state,
            dialogue_state: if line.is_some() {
                "speaking".into()
            } else {
                "silent".into()
            },
            interaction_state,
            speed,
            direction_deg: direction,
            emotion: emotion_param,
            intensity,
            clips,
            additive_joints,
            root_offset,
            heading_deg: direction,
            stride_scale: loco.stride_scale,
            facial,
            viseme,
            jaw_open: jaw,
            blink,
            gaze_yaw_deg: gaze_yaw,
            gaze_pitch_deg: gaze_pitch,
            head_euler_deg: head_euler,
            eye_contact,
            props,
            events,
            lod,
            hash: String::new(),
        };
        evaluation.hash = evaluation.compute_hash();
        Some(evaluation)
    }

    /// Acting transform: authored placement + root offset +
    /// heading + variant proportion.
    pub fn acting_transform(&self, character: &str, base: Transform, frame: u64) -> Transform {
        let Some(evaluation) = self.acting_evaluation(character, frame) else {
            return base;
        };
        let mut transform = base;
        transform.position.x += evaluation.root_offset[0];
        transform.position.y += evaluation.root_offset[1];
        transform.position.z += evaluation.root_offset[2];
        transform.rotation_euler_deg.y += evaluation.heading_deg;
        if let Some(variant) = self
            .acting_profile(character)
            .and_then(|profile| profile.variant.as_ref())
        {
            transform.scale = transform.scale.scale(variant.proportion_scale.max(0.01));
        }
        transform
    }

    /// Rig definition with acting facial values injected as
    /// single-frame channel keys and slope-adapted foot-IK
    /// ground heights. None when the character has no rig.
    pub fn rig_with_acting(&self, character: &str, frame: u64) -> Option<crate::rig::Rig> {
        let profile = self.acting_profile(character)?;
        let base = profile
            .rig
            .as_deref()
            .and_then(|id| self.rig(id))
            .or_else(|| self.rig_for_character(character))?;
        let evaluation = self.acting_evaluation(character, frame)?;
        let mut rig = base.clone();
        for channel in &profile.facial.channels {
            let value = evaluation
                .facial
                .get(&channel.name)
                .copied()
                .unwrap_or(channel.default_value);
            let injected = crate::rig::FacialChannel {
                name: channel.name.clone(),
                kind: channel.kind.clone(),
                min: channel.min,
                max: channel.max,
                default_value: channel.default_value,
                keys: vec![ScalarKey { frame, value }],
                morph_target: channel.morph_target.clone(),
                bone: channel.bone.clone(),
                bone_axis: channel.bone_axis,
                bone_range_deg: channel.bone_range_deg,
            };
            match rig
                .facial_channels
                .iter_mut()
                .find(|existing| existing.name == channel.name)
            {
                Some(existing) => *existing = injected,
                None => rig.facial_channels.push(injected),
            }
        }
        if let Some(loco) = &profile.locomotion {
            if loco.foot_planting && !loco.ground_height_keys.is_empty() {
                let ground = scalar_at(&loco.ground_height_keys, frame, 0.0)
                    * loco.slope_adaptation.clamp(0.0, 1.0);
                for chain in &mut rig.ik_chains {
                    if loco.foot_chains.iter().any(|id| id == &chain.id) {
                        chain.ground_height = Some(ground);
                    }
                }
            }
        }
        // Prop attachments claim their sockets while attached.
        for prop in &profile.props {
            if prop.weight_at(frame) > 0.0 {
                if let Some(socket) = rig
                    .sockets
                    .iter_mut()
                    .find(|socket| socket.id == prop.socket)
                {
                    socket.target = Some(prop.object.clone());
                }
            }
        }
        Some(rig)
    }

    pub fn acting_crowd_instances(&self, character: &str, frame: u64) -> Vec<CrowdInstance> {
        let mut out = Vec::new();
        for group in &self.acting.crowd_groups {
            if group.character != character {
                continue;
            }
            let columns = group.columns.max(1);
            for index in 0..group.count.min(4096) {
                let col = (index % columns) as f32;
                let row = (index / columns) as f32;
                let jitter_x = (hash01(group.seed, index as u64 * 2) - 0.5) * 0.35;
                let jitter_z = (hash01(group.seed, index as u64 * 2 + 1) - 0.5) * 0.35;
                let phase = (frame as i64 + group.phase_step_frames * index as i64)
                    .rem_euclid(self.duration_frames.max(1) as i64)
                    as u64;
                let speed = 1.0
                    + (hash01(group.seed ^ 0x51, index as u64) - 0.5) * 2.0 * group.speed_variation;
                let tint = 1.0
                    + (hash01(group.seed ^ 0x52, index as u64) - 0.5) * 2.0 * group.color_variation;
                out.push(CrowdInstance {
                    group: group.id.clone(),
                    index,
                    position: [
                        group.origin[0] + col * group.spacing[0] + jitter_x,
                        group.origin[1] + row * group.spacing[1],
                        group.origin[2] + row * group.spacing[2] + jitter_z,
                    ],
                    heading_deg: (hash01(group.seed ^ 0x53, index as u64) - 0.5) * 24.0,
                    phase_frame: phase,
                    speed,
                    color: [tint, tint * 0.96, tint * 1.04, 1.0],
                    lod: group.lod.clone(),
                    clip: group.clip.clone(),
                });
            }
        }
        out
    }

    pub fn validate_acting(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.acting.is_empty() {
            return problems;
        }
        if self.acting.schema_version != ACTING_SCHEMA_VERSION {
            problems.push(format!(
                "[acting_schema] unsupported acting schema_version {} (expected {})",
                self.acting.schema_version, ACTING_SCHEMA_VERSION
            ));
        }
        let character_ids: HashSet<&str> = self.characters.iter().map(|c| c.id.as_str()).collect();
        let object_ids: HashSet<&str> = self.objects.iter().map(|o| o.id.as_str()).collect();
        let mut profile_ids = HashSet::new();
        let mut profile_characters = HashSet::new();
        for profile in &self.acting.profiles {
            if profile.id.trim().is_empty() || !profile_ids.insert(profile.id.as_str()) {
                problems.push(format!(
                    "[acting_profile_id] duplicate or empty profile id '{}'",
                    profile.id
                ));
            }
            if !character_ids.contains(profile.character.as_str()) {
                problems.push(format!(
                    "[acting_character_unknown] profile '{}' targets unknown character '{}'",
                    profile.id, profile.character
                ));
            }
            if !profile_characters.insert(profile.character.as_str()) {
                problems.push(format!(
                    "[acting_profile_duplicate] multiple profiles for character '{}'",
                    profile.character
                ));
            }
            let rig = profile
                .rig
                .as_deref()
                .and_then(|id| self.rig(id))
                .or_else(|| self.rig_for_character(&profile.character));
            if let Some(rig_id) = &profile.rig {
                if self.rig(rig_id).is_none() {
                    problems.push(format!(
                        "[acting_rig_unknown] profile '{}' references unknown rig '{rig_id}'",
                        profile.id
                    ));
                }
            }
            if let Some(loco) = &profile.locomotion {
                for (label, clip) in [
                    ("idle", &loco.idle_clip),
                    ("walk", &loco.walk_clip),
                    ("run", &loco.run_clip),
                    ("turn", &loco.turn_clip),
                    ("stop", &loco.stop_clip),
                ] {
                    if clip.trim().is_empty() && label != "turn" && label != "stop" {
                        problems.push(format!(
                            "[acting_locomotion_clip] profile '{}' {label} clip is empty",
                            profile.id
                        ));
                    }
                }
                if !(loco.walk_speed > 0.0
                    && loco.run_speed > loco.walk_speed
                    && loco.stride_scale > 0.0
                    && loco.stride_scale.is_finite())
                {
                    problems.push(format!(
                        "[acting_locomotion_range] profile '{}' walk/run/stride values invalid",
                        profile.id
                    ));
                }
                for keys in [
                    &loco.speed_keys,
                    &loco.direction_keys,
                    &loco.emotion_keys,
                    &loco.intensity_keys,
                ] {
                    if keys.iter().any(|key| !key.value.is_finite()) {
                        problems.push(format!(
                            "[acting_key_finite] profile '{}' has a non-finite locomotion key",
                            profile.id
                        ));
                    }
                }
                if let Some(rig) = rig {
                    for chain in &loco.foot_chains {
                        if !rig.ik_chains.iter().any(|c| &c.id == chain) {
                            problems.push(format!(
                                "[acting_foot_chain_unknown] profile '{}' foot chain '{chain}' not on rig '{}'",
                                profile.id, rig.id
                            ));
                        }
                    }
                }
            }
            if let Some(space) = &profile.blend_space {
                if space.samples.is_empty() {
                    problems.push(format!(
                        "[acting_blend_empty] blend space '{}' has no samples",
                        space.id
                    ));
                }
                let mut sample_ids = HashSet::new();
                for sample in &space.samples {
                    if !sample_ids.insert(sample.id.as_str()) || sample.clip.trim().is_empty() {
                        problems.push(format!(
                            "[acting_blend_sample] blend space '{}' sample '{}' duplicate/empty clip",
                            space.id, sample.id
                        ));
                    }
                    if ![sample.x, sample.y, sample.speed, sample.direction]
                        .iter()
                        .all(|v| v.is_finite())
                    {
                        problems.push(format!(
                            "[acting_blend_finite] blend sample '{}' has non-finite coordinates",
                            sample.id
                        ));
                    }
                }
            }
            for gesture in &profile.gestures {
                if gesture.duration_frames == 0 || !(0.0..=1.0).contains(&gesture.weight) {
                    problems.push(format!(
                        "[acting_gesture_range] gesture '{}' duration/weight invalid",
                        gesture.id
                    ));
                }
            }
            for prop in &profile.props {
                if !object_ids.contains(prop.object.as_str()) {
                    problems.push(format!(
                        "[acting_prop_object_unknown] prop '{}' object '{}' unknown",
                        prop.id, prop.object
                    ));
                }
                if let Some(rig) = rig {
                    if !rig.sockets.iter().any(|socket| socket.id == prop.socket) {
                        problems.push(format!(
                            "[acting_prop_socket_unknown] prop '{}' socket '{}' not on rig '{}'",
                            prop.id, prop.socket, rig.id
                        ));
                    }
                    if let Some(grip) = &prop.grip_pose {
                        if !rig.poses.iter().any(|pose| &pose.id == grip) {
                            problems.push(format!(
                                "[acting_grip_unknown] prop '{}' grip pose '{grip}' unknown",
                                prop.id
                            ));
                        }
                    }
                }
                if prop
                    .detach_frame
                    .map(|detach| detach <= prop.attach_frame)
                    .unwrap_or(false)
                {
                    problems.push(format!(
                        "[acting_prop_window] prop '{}' detach must follow attach",
                        prop.id
                    ));
                }
            }
            let mut channel_names = HashSet::new();
            for channel in &profile.facial.channels {
                if !channel_names.insert(channel.name.as_str()) {
                    problems.push(format!(
                        "[acting_facial_duplicate] facial channel '{}' duplicated",
                        channel.name
                    ));
                }
                if channel.min > channel.max
                    || !(channel.min..=channel.max).contains(&channel.default_value)
                {
                    problems.push(format!(
                        "[acting_facial_range] facial channel '{}' range/default invalid",
                        channel.name
                    ));
                }
                if let (Some(rig), Some(bone)) = (rig, &channel.bone) {
                    if rig.bone(bone).is_none() {
                        problems.push(format!(
                            "[acting_facial_bone_unknown] facial channel '{}' bone '{bone}' unknown",
                            channel.name
                        ));
                    }
                }
            }
            for binding in &profile.facial.face_objects {
                if !object_ids.contains(binding.object.as_str()) {
                    problems.push(format!(
                        "[acting_face_object_unknown] face binding object '{}' unknown",
                        binding.object
                    ));
                }
            }
            if !(0.0..=1.0).contains(&profile.facial.lip_sync.confidence)
                || !(0.0..=1.0).contains(&profile.facial.lip_sync.smoothing)
            {
                problems.push(format!(
                    "[acting_lipsync_range] profile '{}' lip-sync confidence/smoothing out of range",
                    profile.id
                ));
            }
        }
        for group in &self.acting.crowd_groups {
            if !character_ids.contains(group.character.as_str()) {
                problems.push(format!(
                    "[acting_crowd_character_unknown] crowd '{}' character '{}' unknown",
                    group.id, group.character
                ));
            }
            if group.count > 4096 {
                problems.push(format!(
                    "[acting_crowd_bound] crowd '{}' count {} exceeds 4096",
                    group.id, group.count
                ));
            }
        }
        for beat in &self.acting.acting_beats {
            if !character_ids.contains(beat.character.as_str()) {
                problems.push(format!(
                    "[acting_beat_character_unknown] beat '{}' character '{}' unknown",
                    beat.id, beat.character
                ));
            }
        }
        problems
    }

    /// Preflight health: validation + viseme coverage +
    /// eye-contact/jaw diagnostics over dialogue frames.
    pub fn acting_health(&self) -> serde_json::Value {
        let problems = self.validate_acting();
        let mut characters = Vec::new();
        for profile in &self.acting.profiles {
            let mut visemes = HashSet::new();
            let mut eye_contact_frames = 0u64;
            let mut speaking_frames = 0u64;
            let mut jaw_max = 0.0f32;
            for line in self
                .dialogue
                .iter()
                .filter(|line| line.character.as_deref() == Some(profile.character.as_str()))
            {
                for frame in line.start_frame..line.end_frame().min(self.duration_frames) {
                    if let Some(evaluation) = self.acting_evaluation(&profile.character, frame) {
                        visemes.insert(evaluation.viseme.clone());
                        speaking_frames += 1;
                        if evaluation.eye_contact {
                            eye_contact_frames += 1;
                        }
                        jaw_max = jaw_max.max(evaluation.jaw_open);
                    }
                }
            }
            let mut visemes_seen: Vec<String> = visemes.into_iter().collect();
            visemes_seen.sort();
            characters.push(serde_json::json!({
                "profile": profile.id,
                "character": profile.character,
                "facial_channels": profile.facial.channels.len(),
                "visemes_seen": visemes_seen,
                "speaking_frames": speaking_frames,
                "eye_contact_frames": eye_contact_frames,
                "eye_contact_ratio": if speaking_frames > 0 {
                    eye_contact_frames as f32 / speaking_frames as f32
                } else { 0.0 },
                "jaw_max": jaw_max,
                "gestures": profile.gestures.len(),
                "props": profile.props.len(),
                "lod": profile.lod.level,
            }));
        }
        serde_json::json!({
            "valid": problems.is_empty(),
            "problems": problems,
            "characters": characters,
            "crowd_instances": self.acting.crowd_groups.iter().map(|g| g.count).sum::<u32>(),
            "clip_library": self.acting.clip_library.len(),
            "invariants": ACTING_INVARIANTS,
        })
    }
}

impl ActingEvaluation {
    pub fn compute_hash(&self) -> String {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |bytes: &[u8]| {
            for byte in bytes {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        mix(self.character.as_bytes());
        mix(&self.frame.to_le_bytes());
        mix(self.movement_state.as_bytes());
        mix(self.viseme.as_bytes());
        for clip in &self.clips {
            mix(clip.clip.as_bytes());
            mix(&clip.weight.to_bits().to_le_bytes());
            mix(&clip.local_seconds.to_bits().to_le_bytes());
        }
        for (name, value) in &self.facial {
            mix(name.as_bytes());
            mix(&value.to_bits().to_le_bytes());
        }
        for value in self.root_offset {
            mix(&value.to_bits().to_le_bytes());
        }
        format!("{hash:016x}")
    }
}

// ---------- compression / interchange / presets ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompressionReport {
    pub original_keys: usize,
    pub compressed_keys: usize,
    pub original_bytes: usize,
    pub compressed_bytes: usize,
    pub max_error: f32,
    pub tolerance: f32,
    pub quantization_bits: u32,
    pub deterministic: bool,
}

/// Key reduction (Ramer-Douglas-Peucker over frame/value)
/// plus value quantization, with measured max error.
pub fn compress_scalar_track(
    keys: &[(u64, f32)],
    tolerance: f32,
    quantization_bits: u32,
) -> (Vec<(u64, f32)>, CompressionReport) {
    if keys.is_empty() {
        return (
            Vec::new(),
            CompressionReport {
                original_keys: 0,
                compressed_keys: 0,
                original_bytes: 0,
                compressed_bytes: 0,
                max_error: 0.0,
                tolerance,
                quantization_bits,
                deterministic: true,
            },
        );
    }
    let mut keep = vec![false; keys.len()];
    keep[0] = true;
    keep[keys.len() - 1] = true;
    fn reduce(keys: &[(u64, f32)], start: usize, end: usize, tolerance: f32, keep: &mut [bool]) {
        if end <= start + 1 {
            return;
        }
        let (x0, y0) = (keys[start].0 as f32, keys[start].1);
        let (x1, y1) = (keys[end].0 as f32, keys[end].1);
        let mut worst = 0.0f32;
        let mut worst_index = start;
        for (index, key) in keys.iter().enumerate().take(end).skip(start + 1) {
            let t = if (x1 - x0).abs() <= f32::EPSILON {
                0.0
            } else {
                (key.0 as f32 - x0) / (x1 - x0)
            };
            let expected = y0 + (y1 - y0) * t;
            let error = (key.1 - expected).abs();
            if error > worst {
                worst = error;
                worst_index = index;
            }
        }
        if worst > tolerance {
            keep[worst_index] = true;
            reduce(keys, start, worst_index, tolerance, keep);
            reduce(keys, worst_index, end, tolerance, keep);
        }
    }
    reduce(keys, 0, keys.len() - 1, tolerance.max(0.0), &mut keep);
    let levels = if quantization_bits == 0 || quantization_bits >= 24 {
        0.0
    } else {
        (1u32 << quantization_bits) as f32
    };
    let quantize = |value: f32| {
        if levels > 0.0 {
            (value * levels).round() / levels
        } else {
            value
        }
    };
    let compressed: Vec<(u64, f32)> = keys
        .iter()
        .zip(keep.iter())
        .filter(|(_, kept)| **kept)
        .map(|((frame, value), _)| (*frame, quantize(*value)))
        .collect();
    let sample = |track: &[(u64, f32)], frame: u64| -> f32 {
        if frame <= track[0].0 {
            return track[0].1;
        }
        if frame >= track[track.len() - 1].0 {
            return track[track.len() - 1].1;
        }
        for pair in track.windows(2) {
            if frame >= pair[0].0 && frame <= pair[1].0 {
                let span = (pair[1].0 - pair[0].0).max(1) as f32;
                let t = (frame - pair[0].0) as f32 / span;
                return pair[0].1 + (pair[1].1 - pair[0].1) * t;
            }
        }
        track[track.len() - 1].1
    };
    let max_error = keys
        .iter()
        .map(|(frame, value)| (value - sample(&compressed, *frame)).abs())
        .fold(0.0f32, f32::max);
    let report = CompressionReport {
        original_keys: keys.len(),
        compressed_keys: compressed.len(),
        original_bytes: keys.len() * 12,
        compressed_bytes: compressed.len() * 12,
        max_error,
        tolerance,
        quantization_bits,
        deterministic: true,
    };
    (compressed, report)
}

/// Performance-capture cleanup: outlier clamp + smoothing +
/// resample, with a report (RM-1426 honest import path).
pub fn cleanup_performance_capture(
    samples: &[(u64, f32)],
    smoothing: f32,
) -> (Vec<(u64, f32)>, serde_json::Value) {
    if samples.is_empty() {
        return (Vec::new(), serde_json::json!({"samples": 0}));
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by_key(|(frame, _)| *frame);
    let mut cleaned = Vec::with_capacity(sorted.len());
    let mut outliers = 0usize;
    let alpha = smoothing.clamp(0.0, 0.95);
    let mut previous = sorted[0].1;
    for (index, (frame, value)) in sorted.iter().enumerate() {
        let mut value = *value;
        if index > 0 && (value - previous).abs() > 2.5 {
            value = previous + (value - previous).signum() * 2.5;
            outliers += 1;
        }
        let smoothed = if index == 0 {
            value
        } else {
            previous * alpha + value * (1.0 - alpha)
        };
        cleaned.push((*frame, smoothed));
        previous = smoothed;
    }
    (
        cleaned,
        serde_json::json!({
            "samples": sorted.len(),
            "outliers_clamped": outliers,
            "smoothing": alpha,
            "deterministic": true,
        }),
    )
}

pub fn export_acting_json(system: &CharacterActingSystem) -> serde_json::Value {
    serde_json::json!({
        "format": "rustmotion-acting",
        "version": ACTING_SCHEMA_VERSION,
        "invariants": ACTING_INVARIANTS,
        "system": system,
    })
}

pub fn import_acting_json(value: &serde_json::Value) -> Result<CharacterActingSystem, String> {
    let system_value = value
        .get("system")
        .cloned()
        .unwrap_or_else(|| value.clone());
    serde_json::from_value(system_value).map_err(|e| format!("invalid acting export: {e}"))
}

/// Social-media explainer preset (RM-1441): framing intent,
/// gesture set, subtitle style name, eye-to-lens.
pub fn social_preset(character: &str) -> CharacterProfile {
    let mut profile = CharacterProfile::new(&format!("{character}-social"), character);
    profile.eye.look_at_camera = true;
    profile.dialogue.auto_visemes = true;
    profile.dialogue.auto_gestures = true;
    profile.dialogue.gesture_kinds = vec!["explain".into(), "point".into(), "wave".into()];
    profile.contact_shadow.enabled = true;
    profile.notes = vec![
        "vertical explainer framing: character center, subtitles lower third".into(),
        "address the lens; gestures stay inside safe frame".into(),
    ];
    profile
}

/// Two-character dialogue template system (RM-1448).
pub fn dialogue_template_system(a: &str, b: &str) -> CharacterActingSystem {
    let mut system = CharacterActingSystem::default();
    for (character, other) in [(a, b), (b, a)] {
        let mut profile = CharacterProfile::new(&format!("{character}-acting"), character);
        profile.eye.look_target = Some(other.to_string());
        profile.dialogue.auto_visemes = true;
        profile.dialogue.auto_gestures = true;
        profile.facial.channels = default_facial_channels();
        profile.facial.expression_presets = default_expression_presets();
        system.profiles.push(profile);
    }
    system.acting_beats = vec![
        ActingBeat {
            id: "beat-open".into(),
            kind: "emphasis".into(),
            character: a.to_string(),
            frame: 0,
            duration_frames: 30,
            label: "open on A".into(),
            target: Some(b.to_string()),
        },
        ActingBeat {
            id: "beat-reverse".into(),
            kind: "look".into(),
            character: b.to_string(),
            frame: 90,
            duration_frames: 30,
            label: "reverse on B".into(),
            target: Some(a.to_string()),
        },
    ];
    system
}

pub fn default_facial_channels() -> Vec<FacialChannelDef> {
    [
        ("jaw_open", "jaw", 0.0, 1.0),
        ("viseme_aa", "viseme", 0.0, 1.0),
        ("viseme_ee", "viseme", 0.0, 1.0),
        ("viseme_oo", "viseme", 0.0, 1.0),
        ("viseme_mbp", "viseme", 0.0, 1.0),
        ("viseme_s", "viseme", 0.0, 1.0),
        ("blink", "lid", 0.0, 1.0),
        ("smile", "expression", -1.0, 1.0),
        ("brow_raise", "brow", -1.0, 1.0),
        ("eye_yaw", "eye", -1.0, 1.0),
        ("eye_pitch", "eye", -1.0, 1.0),
    ]
    .iter()
    .map(|(name, kind, min, max)| FacialChannelDef {
        name: name.to_string(),
        kind: kind.to_string(),
        min: *min,
        max: *max,
        default_value: 0.0,
        morph_target: Some(name.to_string()),
        bone: None,
        bone_axis: [1.0, 0.0, 0.0],
        bone_range_deg: 0.0,
    })
    .collect()
}

pub fn default_expression_presets() -> Vec<ExpressionPreset> {
    let preset = |id: &str, values: &[(&str, f32)]| ExpressionPreset {
        id: id.to_string(),
        name: id.to_string(),
        values: values
            .iter()
            .map(|(name, value)| ChannelValue {
                name: name.to_string(),
                value: *value,
            })
            .collect(),
    };
    vec![
        preset("excited", &[("smile", 0.85), ("brow_raise", 0.6)]),
        preset("happy", &[("smile", 0.65), ("brow_raise", 0.25)]),
        preset("apologetic", &[("smile", -0.25), ("brow_raise", 0.45)]),
        preset("thinking", &[("smile", -0.1), ("brow_raise", -0.35)]),
        preset(
            "surprised",
            &[("smile", 0.2), ("brow_raise", 1.0), ("jaw_open", 0.45)],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Character, DialogueLine, SceneObject, Transform};

    fn project_with_acting() -> Project {
        let mut project = Project {
            format_version: 4,
            name: "acting-test".into(),
            width: 640,
            height: 360,
            fps: 30,
            duration_frames: 300,
            background: Color::new(0.0, 0.0, 0.0, 1.0),
            camera: Default::default(),
            lights: Default::default(),
            objects: vec![SceneObject {
                uid: String::new(),
                id: "lantern".into(),
                parent: None,
                visible: true,
                locked: false,
                kind: crate::PrimitiveKind::Cube,
                transform: Transform::default(),
                material: Default::default(),
                material_instance: None,
            }],
            tracks: Vec::new(),
            characters: vec![Character {
                uid: String::new(),
                id: "fox".into(),
                parent: None,
                visible: true,
                locked: false,
                asset: "assets/Fox.glb".into(),
                transform: Transform::default(),
                root_motion: false,
            }],
            actions: Vec::new(),
            camera_track: None,
            audio_clips: Vec::new(),
            dialogue: vec![DialogueLine {
                uid: String::new(),
                character: Some("fox".into()),
                text: "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".into(),
                subtitle_text: None,
                audio: None,
                gain_db: 0.0,
                start_frame: 30,
                duration_frames: 90,
                language: "bn".into(),
                emotion: Some("excited".into()),
                words: Vec::new(),
            }],
            subtitle_cues: Vec::new(),
            subtitle_style: None,
            layers: Vec::new(),
            transitions: Vec::new(),
            groups: Vec::new(),
            nodes: Vec::new(),
            prefabs: Vec::new(),
            active_layers: Vec::new(),
            scenes: Vec::new(),
            sequence_transitions: Vec::new(),
            assets: Vec::new(),
            look: Default::default(),
            markers: Vec::new(),
            regions: Vec::new(),
            textures: Vec::new(),
            materials: Vec::new(),
            material_instances: Vec::new(),
            animation: Default::default(),
            rigs: Vec::new(),
            acting: CharacterActingSystem::default(),
            simulation: crate::sim::SimulationSystem::default(),
        };
        let mut profile = CharacterProfile::new("fox-acting", "fox");
        profile.locomotion = Some(LocomotionConfig {
            idle_clip: "Survey".into(),
            walk_clip: "Walk".into(),
            run_clip: "Run".into(),
            turn_clip: "Walk".into(),
            stop_clip: "Survey".into(),
            speed_keys: vec![
                ScalarKey {
                    frame: 0,
                    value: 0.0,
                },
                ScalarKey {
                    frame: 30,
                    value: 1.2,
                },
                ScalarKey {
                    frame: 120,
                    value: 2.8,
                },
                ScalarKey {
                    frame: 210,
                    value: 0.0,
                },
            ],
            root_motion: RootMotionMode::WorldMotion,
            ..Default::default()
        });
        profile.facial.channels = default_facial_channels();
        profile.facial.expression_presets = default_expression_presets();
        profile.eye.look_at_camera = true;
        profile.dialogue.auto_gestures = true;
        profile.props.push(PropAttachment {
            id: "lantern-prop".into(),
            object: "lantern".into(),
            socket: "paw".into(),
            grip_pose: None,
            attach_frame: 150,
            detach_frame: Some(260),
            grip_offset: [0.0; 3],
            grip_rotation_euler_deg: [0.0; 3],
            blend_frames: 10,
        });
        project.acting.profiles.push(profile);
        project.acting.crowd_groups.push(CrowdGroup {
            id: "crowd".into(),
            character: "fox".into(),
            count: 12,
            spacing: [0.8, 0.0, 0.7],
            origin: [-2.0, 0.0, -1.5],
            clip: "Walk".into(),
            phase_step_frames: 7,
            speed_variation: 0.15,
            color_variation: 0.2,
            lod: "low".into(),
            seed: 42,
            columns: 4,
        });
        project
    }

    #[test]
    fn locomotion_states_root_motion_and_determinism() {
        let project = project_with_acting();
        let idle = project.acting_evaluation("fox", 0).unwrap();
        assert_eq!(idle.movement_state, "idle");
        let walk = project.acting_evaluation("fox", 45).unwrap();
        assert!(walk.speed > 0.5);
        assert!(walk.root_offset[0] > 0.0);
        let run = project.acting_evaluation("fox", 120).unwrap();
        assert_eq!(run.movement_state, "run");
        assert!(run.clips.iter().any(|c| c.clip == "Run" && c.weight > 0.5));
        let again = project.acting_evaluation("fox", 120).unwrap();
        assert_eq!(run.hash, again.hash);
        let total: f32 = run.clips.iter().map(|c| c.weight).sum();
        assert!((total - 1.0).abs() < 0.05, "weights {total}");
    }

    #[test]
    fn bangla_visemes_and_dialogue_facial() {
        let units = speakable_units("স্কুলে বিশ্বাস ক্ষমা");
        assert!(units.iter().any(|u| u.starts_with('স')));
        assert_eq!(viseme_for_unit("আ"), "aa");
        assert_eq!(viseme_for_unit("ম"), "mbp");
        let project = project_with_acting();
        let speaking = project.acting_evaluation("fox", 60).unwrap();
        assert_eq!(speaking.dialogue_state, "speaking");
        assert_ne!(speaking.viseme, "rest");
        assert!(speaking.jaw_open > 0.0);
        assert!(speaking.facial.get("smile").copied().unwrap_or(0.0) > 0.5);
        assert_eq!(speaking.gesture_state, "explain");
        let silent = project.acting_evaluation("fox", 10).unwrap();
        assert_eq!(silent.viseme, "rest");
    }

    #[test]
    fn blink_saccade_blend_crowd_prop() {
        assert!(blink_at(50, 96, 7, 14) >= 0.0);
        let blinks: Vec<f32> = (0..300).map(|f| blink_at(f, 96, 7, 14)).collect();
        assert!(blinks.iter().any(|b| *b > 0.8));
        assert_eq!(saccade_at(36, 7, 2.5), saccade_at(36, 7, 2.5));
        let space = BlendSpace {
            id: "loco".into(),
            dimensions: 2.0,
            samples: vec![
                BlendSample {
                    id: "idle".into(),
                    clip: "Survey".into(),
                    x: 0.0,
                    y: 0.0,
                    speed: 0.0,
                    direction: 0.0,
                    emotion: 0.0,
                    intensity: 0.0,
                    playback_speed: 1.0,
                },
                BlendSample {
                    id: "walk".into(),
                    clip: "Walk".into(),
                    x: 1.0,
                    y: 0.0,
                    speed: 1.0,
                    direction: 0.0,
                    emotion: 0.0,
                    intensity: 0.0,
                    playback_speed: 1.0,
                },
                BlendSample {
                    id: "run".into(),
                    clip: "Run".into(),
                    x: 2.5,
                    y: 1.0,
                    speed: 2.5,
                    direction: 0.0,
                    emotion: 0.0,
                    intensity: 0.0,
                    playback_speed: 1.0,
                },
            ],
        };
        let weights = blend_space_weights(&space, 1.0, 0.0);
        let total: f32 = weights.iter().map(|(_, w)| *w).sum();
        assert!((total - 1.0).abs() < 1e-4);
        assert!(weights.iter().any(|(clip, w)| clip == "Walk" && *w > 0.5));
        let project = project_with_acting();
        let crowd = project.acting_crowd_instances("fox", 90);
        assert_eq!(crowd.len(), 12);
        assert_ne!(crowd[0].phase_frame, crowd[1].phase_frame);
        assert_eq!(crowd, project.acting_crowd_instances("fox", 90));
        let held = project.acting_evaluation("fox", 180).unwrap();
        assert_eq!(held.interaction_state, "holding");
        assert!(held.props[0].attached);
    }

    #[test]
    fn compression_cleanup_health_export() {
        let keys: Vec<(u64, f32)> = (0..120)
            .map(|frame| (frame, (frame as f32 / 18.0).sin()))
            .collect();
        let (compressed, report) = compress_scalar_track(&keys, 0.02, 12);
        assert!(compressed.len() < keys.len());
        assert!(report.max_error < 0.08, "error {}", report.max_error);
        let (cleaned, cleanup) =
            cleanup_performance_capture(&[(0, 0.0), (1, 0.1), (2, 9.0), (3, 0.2)], 0.4);
        assert_eq!(cleaned.len(), 4);
        assert_eq!(cleanup["outliers_clamped"], 1);
        let project = project_with_acting();
        let health = project.acting_health();
        assert_eq!(health["valid"], true);
        let exported = export_acting_json(&project.acting);
        let imported = import_acting_json(&exported).unwrap();
        assert_eq!(imported.profiles.len(), 1);
        let template = dialogue_template_system("a", "b");
        assert_eq!(template.profiles.len(), 2);
    }

    #[test]
    fn validation_catches_bad_references() {
        let mut project = project_with_acting();
        project.acting.profiles[0].character = "ghost".into();
        project.acting.profiles[0].facial.channels[0].min = 2.0;
        let problems = project.validate_acting();
        assert!(problems
            .iter()
            .any(|p| p.contains("acting_character_unknown")));
        assert!(problems.iter().any(|p| p.contains("acting_facial_range")));
    }

    #[test]
    fn crowd_performance_smoke() {
        let mut project = project_with_acting();
        project.acting.crowd_groups[0].count = 2000;
        let crowd = project.acting_crowd_instances("fox", 60);
        assert_eq!(crowd.len(), 2000);
    }
}
