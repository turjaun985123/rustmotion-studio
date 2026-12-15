//! Editor backend for RustMotion Studio (Phase 4).
//!
//! This crate is the whole editor brain, deliberately independent
//! of Tauri: open a project into an editable model, apply typed
//! edits with undo/redo, save atomically back to RON, render a
//! preview frame through the same rm-render + rm-compositor path
//! the CLI uses (so preview pixels == export pixels), inspect
//! character assets, and export MP4 through rm-encoding.
//!
//! The Tauri shell in `editor/src-tauri` is a thin command wrapper
//! over [`EditorSession`]; the React frontend talks to it through
//! those commands, or runs the same edit operations in-memory in
//! browser demo mode. All edit validation goes through
//! `Project::validate`, so the editor can never save a project the
//! CLI would reject.
#![forbid(unsafe_code)]

mod collab;
mod world;

pub use collab::{
    template_instantiate, templates_list, CommentsView, ProjectDiffView, ReviewReportView,
};
pub use rm_collab::comments::{Approval, Comment};
pub use rm_collab::plugins::{PluginDiscovery, PluginRunOutcome};
pub use rm_collab::templates::{InstantiateOutcome, TemplateInfo};

use std::path::{Path, PathBuf};

use rm_character::Model;

/// Re-exported so the Tauri shell needs no direct rm-character
/// dependency for the inspect command's return type.
pub use rm_character::InspectReport;
use rm_compositor::{render_global_frame, subtitles, Compositor};
/// Re-exported so the Tauri shell can parse the preview profile
/// parameter without a direct rm-core dependency.
pub use rm_core::RenderProfile;
use rm_core::{
    canonical_asset_path, sha256_hex, ActionClip, AnimatedProperty, AnimationTrack, AssetRef,
    AudioClip, Camera, Character, Color, CrossTransitionKind, DialogueLine, Layer, LayerKind,
    Lights, LookSettings, Marker, Material, MaterialAlphaMode, MaterialInstance, NamedMaterial,
    NodeComponent, PrefabDef, PrefabOverride, PrimitiveKind, Project, ProjectError, Region, Scene,
    SceneNode, SceneObject, SequenceTransition, SlideDirection, SubtitleCue, SubtitleStyle,
    TextAlign, TextureAsset, Transform, Vec2, Vec3, Vec3Keyframe, CURRENT_FORMAT_VERSION,
    PROJECT_FILE_NAME,
};
use rm_render::{AdapterInfo, LoadedAssets, Renderer};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum EditorError {
    #[error("{0}")]
    Project(#[from] ProjectError),
    #[error("invalid edit: {0}")]
    Edit(String),
    #[error("no project is open")]
    NoProject,
    #[error("io error: {0}")]
    Io(String),
    #[error("preview render failed: {0}")]
    Render(String),
    #[error("export failed: {0}")]
    Export(String),
    #[error("asset error: {0}")]
    Asset(String),
    /// Wave 5 collaboration failure (comments/diff/templates/
    /// plugins); message carries the rm-collab error text.
    #[error("collaboration error: {0}")]
    Collab(String),
    /// Wave 7 RMScript failure; message carries kind + line/col
    /// span + snippet from rm-script.
    #[error("script error: {0}")]
    Script(String),
}

fn io_err(context: &str, e: std::io::Error) -> EditorError {
    EditorError::Io(format!("{context}: {e}"))
}

/// Result of opening/validating a project: structural validation
/// plus asset checks (GLB clips, overlay images/fonts, audio
/// decode). Asset problems are reported, not fatal to opening —
/// the editor must open a broken project so the user can fix it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub objects: usize,
    pub characters: usize,
    pub actions: usize,
    pub audio_clips: usize,
    pub dialogue_lines: usize,
    pub subtitle_cues: usize,
    pub layers: usize,
    /// Scene count (1 for single-scene projects).
    #[serde(default)]
    pub scenes: usize,
    /// Wave 9 scene-graph node count (authored, all scenes).
    #[serde(default)]
    pub nodes: usize,
    /// Wave 9 prefab definition count.
    #[serde(default)]
    pub prefabs: usize,
}

/// A crash-recovery autosave newer than the project file
/// (Wave 4). Present in [`SessionState`] when an autosave exists
/// and is newer than the project file (or the project file is
/// missing); the frontend offers restore/discard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryInfo {
    pub autosave_path: String,
    pub saved_at_unix: u64,
    pub project_name: String,
}

/// Everything the frontend needs to redraw after any operation.
#[derive(Debug, Clone, Serialize)]
pub struct SessionState {
    pub project: Project,
    pub project_dir: String,
    pub project_file: String,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub validation: ValidationReport,
    /// Crash-recovery autosave awaiting a restore/discard
    /// decision, when one exists (Wave 4).
    pub recovery: Option<RecoveryInfo>,
}

/// One preview frame as PNG bytes (base64 for the webview) plus
/// the adapter that rendered it — adapter honesty applies in the
/// editor too.
#[derive(Debug, Clone, Serialize)]
pub struct PreviewFrame {
    pub frame: u64,
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
    pub adapter: AdapterInfo,
}

/// Export progress, reported through a callback so the Tauri shell
/// can forward it as an event and tests can collect it.
#[derive(Debug, Clone, Serialize)]
pub struct ExportProgress {
    /// "audio" | "render" | "encode" | "validate" | "done"
    pub stage: String,
    pub frame: u64,
    pub total_frames: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportOutcome {
    pub output: String,
    pub quality: String,
    pub adapter: AdapterInfo,
    pub probe: rm_encoding::ProbeReport,
    pub validation_failures: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExampleProject {
    pub name: String,
    pub path: String,
}

/// One typed edit. Serialized as JSON with a `type` tag; the
/// frontend sends exactly this shape to the Tauri command, and the
/// demo-mode TypeScript implementation mirrors it operation for
/// operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Edit {
    MoveAction {
        index: usize,
        start_frame: u64,
    },
    TrimAction {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    SetAction {
        index: usize,
        clip: String,
        speed: f32,
        blend_in_frames: u64,
        loop_mode: rm_animation::LoopMode,
    },
    SplitAction {
        index: usize,
        at_frame: u64,
    },
    DuplicateAction {
        index: usize,
    },
    DeleteAction {
        index: usize,
    },
    MoveAudio {
        index: usize,
        start_frame: u64,
    },
    TrimAudio {
        index: usize,
        start_frame: u64,
        duration_frames: Option<u64>,
    },
    SetAudio {
        index: usize,
        gain_db: f32,
        fade_in_frames: u64,
        fade_out_frames: u64,
    },
    SplitAudio {
        index: usize,
        at_frame: u64,
    },
    DuplicateAudio {
        index: usize,
    },
    DeleteAudio {
        index: usize,
    },
    MoveDialogue {
        index: usize,
        start_frame: u64,
    },
    TrimDialogue {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    EditDialogue {
        index: usize,
        text: String,
        language: String,
        emotion: Option<String>,
    },
    DuplicateDialogue {
        index: usize,
    },
    DeleteDialogue {
        index: usize,
    },
    MoveCue {
        index: usize,
        start_frame: u64,
    },
    TrimCue {
        index: usize,
        start_frame: u64,
        end_frame: u64,
    },
    EditCueText {
        index: usize,
        text: String,
    },
    DuplicateCue {
        index: usize,
    },
    DeleteCue {
        index: usize,
    },
    MoveLayer {
        index: usize,
        start_frame: u64,
    },
    TrimLayer {
        index: usize,
        start_frame: u64,
        duration_frames: u64,
    },
    SetLayer {
        index: usize,
        opacity: f32,
        position_x: f32,
        position_y: f32,
    },
    SplitLayer {
        index: usize,
        at_frame: u64,
    },
    DuplicateLayer {
        index: usize,
    },
    DeleteLayer {
        index: usize,
    },
    SetObjectTransform {
        id: String,
        transform: Transform,
    },
    SetObjectColor {
        id: String,
        color: Color,
    },
    /// Wave 3 PBR material fields for one object (base color keeps
    /// its own SetObjectColor edit). Addressed by object id like
    /// SetObjectTransform/SetObjectColor, so InScene/ByUid wrap it
    /// for multi-scene projects. Range checks live in
    /// Project::validate (metallic/roughness/alpha_cutoff in
    /// [0, 1], emissive a valid color).
    SetObjectMaterial {
        id: String,
        metallic: f32,
        roughness: f32,
        emissive: Color,
        alpha_mode: MaterialAlphaMode,
        alpha_cutoff: f32,
        double_sided: bool,
        cast_shadow: bool,
        receive_shadow: bool,
    },
    /// Wave 11 full material schema v2 for one object plus its
    /// optional material-instance reference (RM-1251/1252).
    /// Whole-struct like SetLook; validation (ranges, texture
    /// color spaces, unsupported combinations) runs in
    /// Project::validate with typed material error codes.
    SetObjectMaterialFull {
        id: String,
        material: Material,
        material_instance: Option<String>,
    },
    /// Wave 11: set/clear one object's material-instance
    /// reference without touching its inline material.
    SetObjectMaterialInstance {
        id: String,
        material_instance: Option<String>,
    },
    /// Wave 11 project-global material library: texture asset
    /// registry, named materials, and material instances
    /// (RM-1252/1253). Whole-struct replacement; references
    /// from objects/nodes are validated on commit.
    SetMaterialLibrary {
        textures: Vec<TextureAsset>,
        materials: Vec<NamedMaterial>,
        material_instances: Vec<MaterialInstance>,
    },
    /// Wave 3 look (PBR, tone mapping, grading, bloom, vignette,
    /// fog, render profile) as one whole-struct edit, like
    /// SetCamera/SetSubtitleStyle. Single-scene projects: sets
    /// Project.look. Multi-scene projects: wrap in InScene to set
    /// that scene's look (a bare SetLook is rejected there rather
    /// than silently writing the ignored top-level look).
    SetLook {
        look: LookSettings,
    },
    SetCharacterTransform {
        id: String,
        transform: Transform,
        root_motion: bool,
    },
    SetCamera {
        camera: Camera,
    },
    SetSubtitleStyle {
        style: SubtitleStyle,
    },
    SetProjectSettings {
        name: String,
        width: u32,
        height: u32,
        fps: u32,
        duration_frames: u64,
        /// Optional background color (Three.js converter RMS);
        /// absent/null leaves the background untouched, so
        /// existing editor senders keep their behavior.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        background: Option<Color>,
    },
    /// Add a scene (migrates a single-scene project to v4 first).
    AddScene {
        id: String,
        duration_frames: u64,
    },
    RemoveScene {
        index: usize,
    },
    ReorderScene {
        from: usize,
        to: usize,
    },
    DuplicateScene {
        index: usize,
    },
    RenameScene {
        index: usize,
        name: String,
    },
    SetSceneDuration {
        index: usize,
        duration_frames: u64,
    },
    /// Set or clear (kind: None) the cross-scene transition after
    /// a scene.
    SetSequenceTransition {
        after_scene: usize,
        kind: Option<CrossTransitionKind>,
        duration_frames: u64,
        direction: SlideDirection,
    },
    /// Timeline markers (Wave 4), project-global frames.
    AddMarker {
        name: String,
        frame: u64,
        color: Color,
    },
    UpdateMarker {
        index: usize,
        name: String,
        frame: u64,
        color: Color,
    },
    DeleteMarker {
        index: usize,
    },
    /// Timeline regions (Wave 4), project-global frames.
    AddRegion {
        name: String,
        start_frame: u64,
        end_frame: u64,
        color: Color,
    },
    UpdateRegion {
        index: usize,
        name: String,
        start_frame: u64,
        end_frame: u64,
        color: Color,
    },
    DeleteRegion {
        index: usize,
    },
    /// Wave 4 lights (directional/ambient/point/spot/hemisphere)
    /// as one whole-struct edit, like SetLook: single-scene sets
    /// Project.lights; multi-scene must wrap in InScene (a bare
    /// SetLights is rejected there).
    SetLights {
        lights: Lights,
    },
    /// Create or replace the animation track for
    /// (target, property); empty `keys` removes the track. Key
    /// times must be strictly increasing and >= 0 (unsorted keys
    /// are rejected, never silently reordered).
    SetTrackKeys {
        target: String,
        property: AnimatedProperty,
        keys: Vec<Vec3Keyframe>,
        loop_mode: rm_animation::LoopMode,
    },
    /// Append a character with default transform; ensures an
    /// asset inventory entry for `asset`.
    AddCharacter {
        id: String,
        asset: String,
    },
    /// Append an audio clip with defaults; ensures an asset
    /// inventory entry for `file`.
    AddAudio {
        id: String,
        file: String,
        start_frame: u64,
    },
    /// Append a full-frame image layer; ensures an asset
    /// inventory entry for `asset`.
    AddImageLayer {
        id: String,
        asset: String,
        start_frame: u64,
        duration_frames: u64,
    },
    /// Wave 7 creation edits (RMScript scene construction; also
    /// available to MCP/editor clients). Duplicate ids refused.
    AddObject {
        id: String,
        kind: PrimitiveKind,
        transform: Transform,
        color: Color,
    },
    AddAction {
        character: String,
        clip: String,
        start_frame: u64,
        duration_frames: u64,
        speed: f32,
        blend_in_frames: u64,
        loop_mode: rm_animation::LoopMode,
    },
    AddDialogue {
        character: Option<String>,
        text: String,
        language: String,
        emotion: Option<String>,
        start_frame: u64,
        duration_frames: u64,
    },
    AddSubtitleCue {
        text: String,
        language: String,
        start_frame: u64,
        end_frame: u64,
    },
    AddTextLayer {
        id: String,
        text: String,
        start_frame: u64,
        duration_frames: u64,
        font_size_px: f32,
        bold: bool,
    },
    AddRectLayer {
        id: String,
        start_frame: u64,
        duration_frames: u64,
    },
    /// Wave 9 scene-graph edits. Nodes are addressed by stable
    /// UID or unique name; in multi-scene projects wrap in
    /// `InScene` (prefab add/delete are project-global).
    AddNode {
        node: Box<SceneNode>,
    },
    DeleteNode {
        uid: String,
        /// True deletes the subtree; false reparents children
        /// to the deleted node's parent.
        #[serde(default)]
        cascade: bool,
    },
    DuplicateNode {
        uid: String,
    },
    SetNodeTransform {
        uid: String,
        transform: Transform,
        #[serde(default)]
        pivot: Option<Vec3>,
    },
    ReparentNode {
        uid: String,
        #[serde(default)]
        parent: Option<String>,
        #[serde(default)]
        order: Option<i32>,
    },
    GroupNodes {
        uids: Vec<String>,
        name: String,
    },
    UngroupNode {
        uid: String,
    },
    SetNodeFlags {
        uid: String,
        #[serde(default)]
        visible: Option<bool>,
        #[serde(default)]
        selectable: Option<bool>,
        #[serde(default)]
        locked: Option<bool>,
        #[serde(default)]
        render_enabled: Option<bool>,
    },
    TagNode {
        uid: String,
        tag: String,
        present: bool,
    },
    SetNodeLayers {
        uid: String,
        layers: Vec<String>,
    },
    SetNodeMetadata {
        uid: String,
        key: String,
        #[serde(default)]
        value: Option<String>,
    },
    RenameNode {
        uid: String,
        name: String,
    },
    SetNodeComponent {
        uid: String,
        component: NodeComponent,
    },
    RemoveNodeComponent {
        uid: String,
        component_kind: String,
    },
    InstantiatePrefab {
        prefab: String,
        name: String,
        #[serde(default)]
        parent: Option<String>,
        #[serde(default)]
        transform: Transform,
        #[serde(default)]
        overrides: Vec<PrefabOverride>,
    },
    AddSceneRefNode {
        name: String,
        target_scene: String,
        #[serde(default)]
        parent: Option<String>,
        #[serde(default)]
        transform: Transform,
        #[serde(default)]
        time_offset_frames: i64,
    },
    AddPrefab {
        prefab: PrefabDef,
    },
    DeletePrefab {
        id: String,
    },
    SetActiveLayers {
        layers: Vec<String>,
    },
    /// Wave 12: replace the unified animation system
    /// (layers/clips/strips/state machines/parameters/...).
    /// Multi-scene projects: wrap in InScene per scene.
    SetAnimation {
        animation: rm_animation::AnimationSystem,
    },
    /// Wave 12: set a state-machine parameter value at a
    /// frame (inserts/replaces a parameter key).
    SetAnimParameter {
        name: String,
        frame: u64,
        value: f32,
    },
    /// Wave 12: upsert a track into a layer (created if absent).
    UpsertAnimTrack {
        layer: String,
        track: rm_animation::AnimTrack,
    },
    /// Wave 12: upsert a reusable animation clip.
    UpsertAnimClip {
        clip: rm_animation::AnimClip,
    },
    /// Wave 12: upsert an NLA clip strip.
    UpsertAnimStrip {
        strip: rm_animation::ClipStrip,
    },
    /// Wave 12: upsert a state machine (+ parameters).
    UpsertStateMachine {
        machine: rm_animation::StateMachine,
        parameters: Vec<rm_animation::AnimParameter>,
    },
    /// Wave 12: add an animation event/cue.
    AddAnimEvent {
        event: rm_animation::AnimEvent,
    },
    /// Wave 12: ripple/roll/slip timeline operation.
    TimelineOp {
        op: rm_core::animation::TimelineOp,
    },
    /// Wave 13: replace all rigs in the scene.
    SetRigs {
        rigs: Vec<rm_core::rig::Rig>,
    },
    /// Wave 13: upsert one rig by id.
    UpsertRig {
        rig: rm_core::rig::Rig,
    },
    /// Wave 13: delete a rig by id.
    DeleteRig {
        id: String,
    },
    /// Wave 14: replace the character acting system.
    SetActing {
        acting: Box<rm_core::acting::CharacterActingSystem>,
    },
    /// Wave 14: upsert one character profile by id.
    UpsertCharacterProfile {
        profile: Box<rm_core::acting::CharacterProfile>,
    },
    /// Wave 14: delete a character profile by id.
    DeleteCharacterProfile {
        id: String,
    },
    /// Wave 14: replace crowd groups.
    SetCrowdGroups {
        groups: Vec<rm_core::acting::CrowdGroup>,
    },
    /// Wave 14: add/replace an acting beat by id.
    UpsertActingBeat {
        beat: rm_core::acting::ActingBeat,
    },
    /// Wave 15: replace the simulation system.
    SetSimulation {
        simulation: Box<rm_core::sim::SimulationSystem>,
    },
    /// Wave 15: upsert one rigid body by id.
    UpsertSimBody {
        body: rm_core::sim::RigidBody,
    },
    /// Wave 15: delete a rigid body by id (joints referencing
    /// it are removed too).
    DeleteSimBody {
        id: String,
    },
    /// Wave 15: upsert one joint by id.
    UpsertSimJoint {
        joint: rm_core::sim::Joint,
    },
    /// Wave 15: upsert one particle emitter by id.
    UpsertSimEmitter {
        emitter: rm_core::sim::ParticleEmitter,
    },
    /// Apply an inner edit inside one scene of a multi-scene
    /// project. Inner index/id addressing is scene-local.
    InScene {
        scene: usize,
        edit: Box<Edit>,
    },
    /// Apply an inner edit to the entity with this stable UID,
    /// wherever it lives (any scene). The inner edit's index/id
    /// fields are rewritten to the resolved entity.
    ByUid {
        uid: String,
        edit: Box<Edit>,
    },
}

/// Result of an RMScript run (Wave 7): script output value, log
/// lines, and how many typed edits were collected/applied.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptOutcome {
    pub output: serde_json::Value,
    pub logs: Vec<String>,
    pub edits_applied: usize,
    pub dry_run: bool,
    /// Engine that ran the script ("vm" or "interpreter").
    #[serde(default)]
    pub engine: String,
    /// VM instructions executed (usage accounting for audit).
    #[serde(default)]
    pub instructions: u64,
    /// Estimated heap bytes allocated by script values.
    #[serde(default)]
    pub heap_bytes: usize,
    /// Execution profile when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<rm_script::Profile>,
    /// Collected edits (for debugger apply-on-finish).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<serde_json::Value>,
}

/// Read-query host for RMScript inside the editor bridge.
/// Queries answer from a project snapshot; scripts get no other
/// access.
struct BridgeScriptHost {
    project: Project,
    validation: ValidationReport,
    project_dir: std::path::PathBuf,
}

impl rm_script::ScriptHost for BridgeScriptHost {
    fn query(&mut self, name: &str) -> Result<serde_json::Value, String> {
        let project = &self.project;
        match name {
            "project_state" => Ok(serde_json::json!({
                "project_name": project.name,
                "format_version": project.format_version,
                "width": project.width,
                "height": project.height,
                "fps": project.fps,
                "duration_frames": project.duration_frames,
                "scenes": project.scenes.len(),
                "counts": {
                    "objects": project.objects.len(),
                    "characters": project.characters.len(),
                    "actions": project.actions.len(),
                    "dialogue_lines": project.dialogue.len(),
                    "layers": project.layers.len(),
                    "nodes": project.nodes.len()
                        + project.scenes.iter().map(|s| s.nodes.len()).sum::<usize>(),
                    "prefabs": project.prefabs.len(),
                },
            })),
            "scene_summary" => Ok(serde_json::json!({
                "scenes": project.scenes.iter().enumerate().map(|(i, s)| {
                    serde_json::json!({
                        "index": i, "id": s.id, "name": s.name,
                        "duration_frames": s.duration_frames,
                        "objects": s.objects.len(),
                        "characters": s.characters.len(),
                        "dialogue_lines": s.dialogue.len(),
                    })
                }).collect::<Vec<_>>(),
                "objects": project.objects.iter().map(|o| o.id.clone()).collect::<Vec<_>>(),
                "characters": project.characters.iter().map(|c| c.id.clone()).collect::<Vec<_>>(),
            })),
            "timeline_summary" => Ok(serde_json::json!({
                "duration_frames": project.duration_frames,
                "fps": project.fps,
                "actions": project.actions.len(),
                "audio_clips": project.audio_clips.len(),
                "dialogue_lines": project.dialogue.len(),
                "subtitle_cues": project.subtitle_cues.len(),
                "layers": project.layers.len(),
                "markers": project.markers.len(),
            })),
            "project_validate" => serde_json::to_value(&self.validation).map_err(|e| e.to_string()),
            "visual_validate" => {
                let mut errors = Vec::new();
                if let Err(e) = project.validate() {
                    errors.push(serde_json::json!({
                        "code": "project_invalid", "message": e.to_string()
                    }));
                }
                if let Err(e) = rm_core::materials::validate_look_and_lights(
                    &project.look,
                    &project.lights,
                    false,
                    false,
                ) {
                    errors.push(serde_json::json!({"code": e.code, "message": e.message}));
                }
                Ok(serde_json::json!({
                    "valid": errors.is_empty(),
                    "errors": errors,
                    "schema_version": rm_core::MATERIAL_SCHEMA_VERSION,
                }))
            }
            // Adoption Wave 8 D05: workstream subject
            // summaries. Live, the builtin summarises
            // the open project under the workstream
            // label (name minus `_summary`, uppercased).
            "b15_summary" | "b17_summary" | "c11_summary" | "c12_summary" | "c13_summary"
            | "d19_summary" | "e11_summary" | "e12_summary" | "e13_summary" | "f02_summary"
            | "f03_summary" | "f09_summary" | "f10_summary" | "f13_summary" | "f14_summary"
            | "g05_summary" | "g06_summary" | "g07_summary" | "g08_summary" | "g10_summary"
            | "g11_summary" | "g14_summary" | "h07_summary" | "h09_summary" | "h17_summary"
            | "h18_summary" | "h20_summary" => Ok(serde_json::json!({
                "workstream": name
                    .strip_suffix("_summary")
                    .unwrap_or(name)
                    .to_ascii_uppercase(),
                "kind": "project",
                "units": project.scenes.len()
                    + project.objects.len()
                    + project.characters.len(),
                "project_name": project.name,
            })),
            "scene_nodes" | "node_query" | "scene_stats" | "animation_state"
            | "animation_evaluate" | "rig_state" | "rig_health" | "character_state"
            | "character_inspect" | "character_health" | "character_lipsync" | "sim_state"
            | "sim_evaluate" | "sim_metrics" | "asset_report" => {
                self.query_with_args(name, &serde_json::json!({}))
            }
            other => Err(format!("unknown script query '{other}'")),
        }
    }

    fn query_with_args(
        &mut self,
        name: &str,
        args: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let project = &self.project;
        let frame = args.get("frame").and_then(|v| v.as_u64()).unwrap_or(0);
        let view = if project.is_multi_scene() {
            let index = args.get("scene").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            if index >= project.scenes.len() {
                return Err(format!("scene index {index} out of range"));
            }
            project.materialize_scene(index)
        } else {
            project.clone()
        };
        let evaluation = view.node_evaluation(frame);
        let node_json = |node: &rm_core::EvaluatedNode| {
            serde_json::json!({
                "uid": node.uid,
                "name": node.name,
                "kind": node.kind_str(),
                "parent_uid": node.parent_uid,
                "depth": node.depth,
                "visible": node.visible,
                "render_enabled": node.render_enabled,
                "tags": node.tags,
                "layers": node.layers,
                "world_position": {
                    "x": node.world_position().x,
                    "y": node.world_position().y,
                    "z": node.world_position().z,
                },
            })
        };
        match name {
            "asset_report" => Ok(serde_json::json!({
                "reports": rm_core::assets::asset_reports(project, &self.project_dir),
                "credits": rm_core::assets::credits_manifest(project),
                "matrix_rows": rm_core::assets::interchange_matrix()["rows"]
                    .as_array()
                    .map(|r| r.len())
                    .unwrap_or(0),
            })),
            "scene_nodes" => Ok(serde_json::json!({
                "frame": frame,
                "nodes": evaluation.nodes.iter().map(node_json).collect::<Vec<_>>(),
                "stats": serde_json::to_value(&evaluation.stats).map_err(|e| e.to_string())?,
            })),
            "node_query" => {
                let query = rm_core::NodeQuery {
                    tag: args.get("tag").and_then(|v| v.as_str()).map(str::to_string),
                    kind: args
                        .get("kind")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    name_contains: args
                        .get("name")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    layer: args
                        .get("layer")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    ..Default::default()
                };
                let matches: Vec<_> = evaluation
                    .query(&query)
                    .iter()
                    .map(|node| node_json(node))
                    .collect();
                Ok(serde_json::json!({"count": matches.len(), "nodes": matches}))
            }
            "scene_stats" => Ok(serde_json::json!({
                "frame": frame,
                "stats": serde_json::to_value(&evaluation.stats).map_err(|e| e.to_string())?,
            })),
            "animation_state" => Ok(serde_json::json!({
                "diagnostics": view.validate_animation(),
                "system": view.animation,
            })),
            "animation_evaluate" => Ok(serde_json::json!({
                "frame": frame,
                "values": view.animation_values(frame),
                "value_hash": format!("{:016x}", view.animation.value_hash(frame, view.fps)),
                "events": view.animation.events_in_range(frame, frame + 1, view.duration_frames),
                "shot": view.animation.shot_at(frame),
                "parameters": view.animation.parameters.iter().map(|p| serde_json::json!({
                    "name": p.name, "value": p.value_at(frame),
                })).collect::<Vec<_>>(),
            })),
            "rig_state" => Ok(serde_json::json!({
                "rigs": view.rigs.iter().map(|rig| serde_json::json!({
                    "id": rig.id,
                    "character": rig.character,
                    "profile": rig.profile,
                    "bones": rig.bones.len(),
                    "ik_chains": rig.ik_chains.len(),
                    "poses": rig.poses.len(),
                    "sockets": rig.sockets.len(),
                    "skinning_mode": format!("{:?}", rig.skinning_mode),
                })).collect::<Vec<_>>(),
                "diagnostics": view.validate_rigs(),
                "invariants": rm_core::rig::RIG_INVARIANTS,
            })),
            "rig_health" => Ok(serde_json::json!({
                "reports": view.rigs.iter().map(|rig| {
                    serde_json::to_value(rm_core::rig::rig_health(
                        rig,
                        None,
                        if rig.profile.is_empty() { "humanoid" } else { &rig.profile },
                    ))
                    .unwrap_or(serde_json::Value::Null)
                }).collect::<Vec<_>>(),
            })),
            "character_state" => Ok(serde_json::json!({
                "profiles": view.acting.profiles.iter().map(|profile| serde_json::json!({
                    "id": profile.id,
                    "character": profile.character,
                    "gestures": profile.gestures.len(),
                    "props": profile.props.len(),
                    "facial_channels": profile.facial.channels.len(),
                })).collect::<Vec<_>>(),
                "crowd_instances": view.acting.crowd_groups.iter().map(|g| g.count).sum::<u32>(),
                "clip_library": view.acting.clip_library.len(),
                "diagnostics": view.validate_acting(),
                "invariants": rm_core::acting::ACTING_INVARIANTS,
            })),
            "character_inspect" => {
                let character = args
                    .get("character")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .or_else(|| {
                        view.acting
                            .profiles
                            .first()
                            .map(|profile| profile.character.clone())
                    })
                    .ok_or_else(|| "no acting profiles".to_string())?;
                let evaluation = view
                    .acting_evaluation(&character, frame)
                    .ok_or_else(|| format!("no acting profile for '{character}'"))?;
                Ok(serde_json::json!({
                    "character": character,
                    "frame": frame,
                    "evaluation": evaluation,
                    "crowd": view.acting_crowd_instances(&character, frame),
                }))
            }
            "character_health" => Ok(view.acting_health()),
            "character_lipsync" => {
                let character = args
                    .get("character")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .or_else(|| {
                        view.acting
                            .profiles
                            .first()
                            .map(|profile| profile.character.clone())
                    })
                    .ok_or_else(|| "no acting profiles".to_string())?;
                let mut sequence: Vec<String> = Vec::new();
                let mut speaking = 0u64;
                for at in 0..view.duration_frames {
                    if let Some(evaluation) = view.acting_evaluation(&character, at) {
                        if evaluation.dialogue_state == "speaking" {
                            speaking += 1;
                            if sequence.last() != Some(&evaluation.viseme) {
                                sequence.push(evaluation.viseme);
                            }
                        }
                    }
                }
                Ok(serde_json::json!({
                    "character": character,
                    "speaking_frames": speaking,
                    "viseme_sequence": sequence,
                }))
            }
            "sim_state" => Ok(serde_json::json!({
                "bodies": view.simulation.bodies.len(),
                "joints": view.simulation.joints.len(),
                "emitters": view.simulation.emitters.len(),
                "cloths": view.simulation.cloths.len(),
                "ragdolls": view.simulation.ragdolls.len(),
                "cache_key": view.simulation_hash(),
                "diagnostics": view.simulation.validate(),
                "invariants": rm_core::sim::SIM_INVARIANTS,
            })),
            "sim_evaluate" => {
                let evaluation = view
                    .simulation_evaluation(frame)
                    .map_err(|e| e.to_string())?;
                Ok(serde_json::json!({
                    "frame": frame,
                    "evaluation": evaluation,
                }))
            }
            "sim_metrics" => {
                let metrics = view
                    .simulation
                    .preflight(view.duration_frames, view.fps, "standard")
                    .map_err(|e| e.to_string())?;
                Ok(serde_json::to_value(metrics).unwrap_or(serde_json::Value::Null))
            }
            other => Err(format!("unknown script query '{other}'")),
        }
    }
}

const HISTORY_CAP: usize = 100;

/// An open project plus edit history and render caches. Caches
/// (character models, compositor, renderer) are invalidated on
/// every edit so a preview never shows a stale scene; the renderer
/// itself is created lazily on first preview and reused.
pub struct EditorSession {
    project: Project,
    project_dir: PathBuf,
    project_file: PathBuf,
    dirty: bool,
    undo_stack: Vec<Project>,
    redo_stack: Vec<Project>,
    validation: ValidationReport,
    renderer: Option<Renderer>,
    force_fallback_adapter: bool,
    assets: Option<LoadedAssets>,
    compositor: Option<std::collections::HashMap<usize, Compositor>>,
}

/// RMScript numbers are f64; integral values must deserialize
/// into u32/i64 edit fields (crowd count, cloth cols, ...).
fn normalize_script_numbers(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f.fract() == 0.0 && f.abs() < 9.0e15 {
                    *value = serde_json::json!(f as i64);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(normalize_script_numbers),
        serde_json::Value::Object(map) => map.values_mut().for_each(normalize_script_numbers),
        _ => {}
    }
}

impl EditorSession {
    /// Open a project directory (or `.ron` file). Structural
    /// parse/validation errors are fatal; asset problems land in
    /// the validation report so the project still opens.
    pub fn open(path: &Path) -> Result<EditorSession, EditorError> {
        let (mut project, file) = Project::load(path)?;
        // Stable UIDs for every entity from the moment it is open;
        // deterministic, preserved on save.
        project.ensure_uids();
        let project_dir = file
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let validation = validate_assets(&project, &project_dir);
        record_recent(&project_dir, &project.name);
        Ok(EditorSession {
            project,
            project_dir,
            project_file: file,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            validation,
            renderer: None,
            force_fallback_adapter: false,
            assets: None,
            compositor: None,
        })
    }

    /// Create a new project (spinning-cube scaffold, same shape as
    /// `rustmotion new`) in `dir` and open it. Refuses a non-empty
    /// directory.
    pub fn create(dir: &Path, name: &str) -> Result<EditorSession, EditorError> {
        if dir.exists() {
            let mut entries = std::fs::read_dir(dir)
                .map_err(|e| io_err(&format!("cannot read {}", dir.display()), e))?;
            if entries.next().is_some() {
                return Err(EditorError::Edit(format!(
                    "{} already exists and is not empty",
                    dir.display()
                )));
            }
        }
        std::fs::create_dir_all(dir)
            .map_err(|e| io_err(&format!("cannot create {}", dir.display()), e))?;
        let project = scaffold_project(name);
        project.validate()?;
        let file = dir.join(PROJECT_FILE_NAME);
        atomic_write(&file, project.to_ron()?.as_bytes())?;
        EditorSession::open(dir)
    }

    pub fn state(&self) -> SessionState {
        SessionState {
            project: self.project.clone(),
            project_dir: self.project_dir.display().to_string(),
            project_file: self.project_file.display().to_string(),
            dirty: self.dirty,
            can_undo: !self.undo_stack.is_empty(),
            can_redo: !self.redo_stack.is_empty(),
            validation: self.validation.clone(),
            recovery: self.recovery_info(),
        }
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Re-run structural + asset validation on the current model.
    pub fn validate(&mut self) -> ValidationReport {
        self.validation = match self.project.validate() {
            Ok(()) => validate_assets(&self.project, &self.project_dir),
            Err(e) => {
                let mut report = validate_assets(&self.project, &self.project_dir);
                report.valid = false;
                report.errors.insert(0, e.to_string());
                report
            }
        };
        self.validation.clone()
    }

    /// Apply one edit. The edit is applied to a clone and only
    /// committed if the result passes `Project::validate`; a
    /// rejected edit leaves the session untouched.
    pub fn apply(&mut self, edit: &Edit) -> Result<SessionState, EditorError> {
        let mut next = self.project.clone();
        apply_edit(&mut next, edit)?;
        self.commit(next)
    }

    /// Validate-before-commit shared by edits and asset
    /// import/relink: the candidate model must pass
    /// `Project::validate`, then it becomes the current model as
    /// one undo step. A rejected candidate leaves the session
    /// untouched.
    fn commit(&mut self, next: Project) -> Result<SessionState, EditorError> {
        next.validate()
            .map_err(|e| EditorError::Edit(e.to_string()))?;
        self.undo_stack.push(self.project.clone());
        if self.undo_stack.len() > HISTORY_CAP {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.project = next;
        self.after_model_change();
        Ok(self.state())
    }

    /// Apply a batch of edits atomically: all edits land on a
    /// clone, the result is validated once, and only then is it
    /// committed as a single undo step. Any failure leaves the
    /// session untouched.
    /// Wave 18: commit a whole candidate model (asset
    /// import/replace inventory changes) as one undo step,
    /// validated before commit like edits.
    pub fn replace_project_model(&mut self, next: Project) -> Result<SessionState, EditorError> {
        self.commit(next)
    }

    pub fn apply_batch(&mut self, edits: &[Edit]) -> Result<SessionState, EditorError> {
        if edits.is_empty() {
            return Err(EditorError::Edit("edit batch is empty".into()));
        }
        let mut next = self.project.clone();
        for edit in edits {
            apply_edit(&mut next, edit)?;
        }
        self.commit(next)
    }

    /// Run an RMScript program against this session (Wave 7).
    /// Scene builtins collect typed edits, which are applied as
    /// one atomic batch (one undo step) unless `dry_run`. Query
    /// builtins read the current project. Script errors carry
    /// line/column spans in their Display text.
    pub fn run_script(
        &mut self,
        source: &str,
        dry_run: bool,
    ) -> Result<ScriptOutcome, EditorError> {
        self.run_script_with_options(source, dry_run, &rm_script::Options::default())
    }

    /// Run RMScript with explicit engine/capabilities/limits/
    /// modules/profiling (Wave 8).
    pub fn run_script_with_options(
        &mut self,
        source: &str,
        dry_run: bool,
        options: &rm_script::Options,
    ) -> Result<ScriptOutcome, EditorError> {
        let mut host = BridgeScriptHost {
            project: self.project.clone(),
            validation: self.validation.clone(),
            project_dir: self.project_dir.clone(),
        };
        let run = rm_script::run_with_options(source, &mut host, options)
            .map_err(|e| EditorError::Script(e.to_string()))?;
        let edits_applied = run.edits.len();
        if !dry_run && !run.edits.is_empty() {
            self.apply_script_edits(&run.edits)?;
        }
        Ok(ScriptOutcome {
            output: run.output,
            logs: run.logs,
            edits_applied,
            dry_run,
            engine: run.engine,
            instructions: run.instructions,
            heap_bytes: run.heap_bytes,
            profile: run.profile,
            edits: run.edits,
        })
    }

    /// Apply edits collected by a script/debug session as one
    /// atomic batch (one undo step).
    pub fn apply_script_edits(
        &mut self,
        script_edits: &[serde_json::Value],
    ) -> Result<usize, EditorError> {
        if script_edits.is_empty() {
            return Ok(0);
        }
        let edits: Vec<Edit> = script_edits
            .iter()
            .map(|edit| {
                let mut edit = edit.clone();
                normalize_script_numbers(&mut edit);
                serde_json::from_value(edit)
                    .map_err(|e| EditorError::Edit(format!("script produced an invalid edit: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let count = edits.len();
        self.apply_batch(&edits)?;
        Ok(count)
    }

    /// A read-query host over a snapshot of the current
    /// project, for debugger/REPL sessions (Wave 8). Queries
    /// see the snapshot taken here; collected edits apply
    /// through `apply_script_edits` when the caller decides.
    pub fn script_host(&self) -> Box<dyn rm_script::ScriptHost + Send> {
        Box::new(BridgeScriptHost {
            project: self.project.clone(),
            validation: self.validation.clone(),
            project_dir: self.project_dir.clone(),
        })
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn project_dir(&self) -> &Path {
        &self.project_dir
    }

    pub fn project_file(&self) -> &Path {
        &self.project_file
    }

    pub fn undo(&mut self) -> Result<SessionState, EditorError> {
        let Some(previous) = self.undo_stack.pop() else {
            return Err(EditorError::Edit("nothing to undo".into()));
        };
        self.redo_stack.push(self.project.clone());
        self.project = previous;
        self.after_model_change();
        Ok(self.state())
    }

    pub fn redo(&mut self) -> Result<SessionState, EditorError> {
        let Some(next) = self.redo_stack.pop() else {
            return Err(EditorError::Edit("nothing to redo".into()));
        };
        self.undo_stack.push(self.project.clone());
        self.project = next;
        self.after_model_change();
        Ok(self.state())
    }

    fn after_model_change(&mut self) {
        self.dirty = true;
        self.assets = None;
        self.compositor = None;
        self.validation = validate_assets(&self.project, &self.project_dir);
    }

    /// Save back to the opened project file, atomically (write to
    /// a sibling temp file, then rename over the original).
    /// Clears any crash-recovery autosave: the saved file is now
    /// the newest copy.
    pub fn save(&mut self) -> Result<SessionState, EditorError> {
        self.project.validate()?;
        let text = self.project.to_ron()?;
        atomic_write(&self.project_file, text.as_bytes())?;
        self.dirty = false;
        clear_autosave(&self.project_dir);
        Ok(self.state())
    }

    /// Save into another directory (created if needed) and switch
    /// the session to it. Every existing referenced/inventory
    /// asset file is copied to the new directory preserving its
    /// relative path (Wave 4); missing assets stay missing and
    /// are flagged by the validation report.
    pub fn save_as(&mut self, dir: &Path) -> Result<SessionState, EditorError> {
        std::fs::create_dir_all(dir)
            .map_err(|e| io_err(&format!("cannot create {}", dir.display()), e))?;
        self.project.validate()?;
        // Copy assets first: a copy failure leaves the session
        // pointing at the old location, untouched.
        let mut paths: Vec<String> = self
            .project
            .assets
            .iter()
            .map(|a| canonical_asset_path(&a.path))
            .collect();
        paths.extend(self.project.referenced_asset_paths());
        paths.sort();
        paths.dedup();
        for relative in &paths {
            let source = self.project_dir.join(relative);
            let dest = dir.join(relative);
            if !source.is_file() || same_file(&source, &dest) {
                continue;
            }
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| io_err(&format!("cannot create {}", parent.display()), e))?;
            }
            std::fs::copy(&source, &dest).map_err(|e| {
                io_err(
                    &format!(
                        "cannot copy asset {} to {}",
                        source.display(),
                        dest.display()
                    ),
                    e,
                )
            })?;
        }
        let file = dir.join(PROJECT_FILE_NAME);
        atomic_write(&file, self.project.to_ron()?.as_bytes())?;
        clear_autosave(&self.project_dir);
        self.project_dir = dir.to_path_buf();
        self.project_file = file;
        self.dirty = false;
        self.assets = None;
        self.compositor = None;
        self.validation = validate_assets(&self.project, &self.project_dir);
        clear_autosave(&self.project_dir);
        record_recent(&self.project_dir, &self.project.name);
        Ok(self.state())
    }

    /// Render one exact frame through rm-render + rm-compositor —
    /// the same path as `rustmotion preview`, so what the editor
    /// shows is what export produces.
    pub fn preview_frame(
        &mut self,
        frame: u64,
        force_fallback_adapter: bool,
    ) -> Result<PreviewFrame, EditorError> {
        self.preview_frame_with_profile(frame, force_fallback_adapter, None)
    }

    /// Preview with a render-profile override (Wave 3); the
    /// project itself is not mutated.
    pub fn preview_frame_with_profile(
        &mut self,
        frame: u64,
        force_fallback_adapter: bool,
        render_profile: Option<RenderProfile>,
    ) -> Result<PreviewFrame, EditorError> {
        if frame >= self.project.duration_frames {
            return Err(EditorError::Edit(format!(
                "frame {frame} is outside the project ({} frames)",
                self.project.duration_frames
            )));
        }
        if self.renderer.is_none() || self.force_fallback_adapter != force_fallback_adapter {
            self.renderer = Some(
                Renderer::new(force_fallback_adapter)
                    .map_err(|e| EditorError::Render(e.to_string()))?,
            );
            self.force_fallback_adapter = force_fallback_adapter;
        }
        if self.assets.is_none() {
            self.assets = Some(
                LoadedAssets::load(&self.project, &self.project_dir)
                    .map_err(|e| EditorError::Asset(e.to_string()))?,
            );
        }
        if self.compositor.is_none() {
            self.compositor = Some(std::collections::HashMap::new());
        }
        let renderer = self
            .renderer
            .as_ref()
            .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?;
        let assets = self
            .assets
            .as_ref()
            .ok_or_else(|| EditorError::Asset("assets unavailable".into()))?;
        let compositors = self
            .compositor
            .as_mut()
            .ok_or_else(|| EditorError::Render("compositor unavailable".into()))?;
        let mut project = self.project.clone();
        if let Some(profile) = render_profile {
            project.look.render_profile = profile;
            for scene in &mut project.scenes {
                scene.look.render_profile = profile;
            }
        }
        let rendered = render_global_frame(
            renderer,
            assets,
            compositors,
            &project,
            &self.project_dir,
            frame,
            project.width,
            project.height,
        )
        .map_err(EditorError::Render)?;
        let png = encode_png(&rendered.rgba, rendered.width, rendered.height)?;
        Ok(PreviewFrame {
            frame,
            width: rendered.width,
            height: rendered.height,
            png_base64: base64_encode(&png),
            adapter: renderer.adapter_info().clone(),
        })
    }

    /// Export the whole project to MP4: mix audio first (missing
    /// voice files fail before rendering), render every frame to a
    /// temp directory, encode + ffprobe-validate via rm-encoding.
    pub fn export_mp4(
        &mut self,
        output: &Path,
        quality: &str,
        force_fallback_adapter: bool,
        progress: &mut dyn FnMut(ExportProgress),
    ) -> Result<ExportOutcome, EditorError> {
        let quality =
            rm_encoding::Quality::parse(quality).map_err(|e| EditorError::Export(e.to_string()))?;
        rm_encoding::ffmpeg_version().map_err(|e| EditorError::Export(e.to_string()))?;
        let total = self.project.duration_frames;
        let report = |stage: &str, frame: u64, message: String| ExportProgress {
            stage: stage.to_string(),
            frame,
            total_frames: total,
            message,
        };

        let frames_dir = std::env::temp_dir().join(format!(
            "rustmotion-editor-export-{}-{}",
            std::process::id(),
            self.project
                .name
                .replace(|c: char| !c.is_ascii_alphanumeric(), "-")
        ));
        std::fs::create_dir_all(&frames_dir)
            .map_err(|e| io_err(&format!("cannot create {}", frames_dir.display()), e))?;
        let result = self.export_inner(
            output,
            quality,
            force_fallback_adapter,
            &frames_dir,
            progress,
            &report,
        );
        let _ = std::fs::remove_dir_all(&frames_dir);
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn export_inner(
        &mut self,
        output: &Path,
        quality: rm_encoding::Quality,
        force_fallback_adapter: bool,
        frames_dir: &Path,
        progress: &mut dyn FnMut(ExportProgress),
        report: &dyn Fn(&str, u64, String) -> ExportProgress,
    ) -> Result<ExportOutcome, EditorError> {
        progress(report("audio", 0, "mixing audio".into()));
        let mix = rm_audio::mix_project(&self.project, &self.project_dir)
            .map_err(|e| EditorError::Export(e.to_string()))?;
        let mix_path = frames_dir.join("mix.wav");
        rm_audio::write_wav(
            &mix_path,
            &mix.samples,
            rm_audio::MIX_SAMPLE_RATE,
            rm_audio::MIX_CHANNELS,
        )
        .map_err(|e| EditorError::Export(e.to_string()))?;

        let cues = subtitles::cues_from_project(&self.project);
        let srt_path = if cues.is_empty() {
            None
        } else {
            let path = frames_dir.join("subtitles.srt");
            std::fs::write(&path, subtitles::to_srt(&cues))
                .map_err(|e| io_err("cannot write subtitles.srt", e))?;
            Some(path)
        };

        if self.assets.is_none() {
            self.assets = Some(
                LoadedAssets::load(&self.project, &self.project_dir)
                    .map_err(|e| EditorError::Asset(e.to_string()))?,
            );
        }
        if self.compositor.is_none() {
            self.compositor = Some(std::collections::HashMap::new());
        }
        if self.renderer.is_none() || self.force_fallback_adapter != force_fallback_adapter {
            self.renderer = Some(
                Renderer::new(force_fallback_adapter)
                    .map_err(|e| EditorError::Render(e.to_string()))?,
            );
            self.force_fallback_adapter = force_fallback_adapter;
        }
        let adapter = self
            .renderer
            .as_ref()
            .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?
            .adapter_info()
            .clone();

        for frame in 0..self.project.duration_frames {
            progress(report(
                "render",
                frame,
                format!(
                    "rendering frame {frame} of {}",
                    self.project.duration_frames
                ),
            ));
            let renderer = self
                .renderer
                .as_ref()
                .ok_or_else(|| EditorError::Render("renderer unavailable".into()))?;
            let assets = self
                .assets
                .as_ref()
                .ok_or_else(|| EditorError::Asset("assets unavailable".into()))?;
            let compositors = self
                .compositor
                .as_mut()
                .ok_or_else(|| EditorError::Render("compositor unavailable".into()))?;
            let rendered = render_global_frame(
                renderer,
                assets,
                compositors,
                &self.project,
                &self.project_dir,
                frame,
                self.project.width,
                self.project.height,
            )
            .map_err(EditorError::Render)?;
            rendered
                .save_png(&frames_dir.join(format!("frame_{frame:06}.png")))
                .map_err(|e| EditorError::Export(e.to_string()))?;
        }

        progress(report(
            "encode",
            self.project.duration_frames,
            "encoding MP4".into(),
        ));
        if let Some(parent) = output.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| io_err(&format!("cannot create {}", parent.display()), e))?;
            }
        }
        let probe = rm_encoding::encode_mp4(&rm_encoding::EncodeRequest {
            frames_dir: frames_dir.to_path_buf(),
            start_frame: 0,
            frame_count: self.project.duration_frames,
            fps: self.project.fps,
            audio_wav: Some(mix_path),
            subtitles_srt: srt_path,
            output: output.to_path_buf(),
            quality,
            chapters: self
                .project
                .chapters()
                .into_iter()
                .map(|(start_seconds, title)| rm_encoding::Chapter {
                    start_seconds,
                    title,
                })
                .collect(),
            threads: 4,
            ..Default::default()
        })
        .map_err(|e| EditorError::Export(e.to_string()))?;

        progress(report(
            "validate",
            self.project.duration_frames,
            "validating MP4".into(),
        ));
        let expected_duration = self.project.duration_frames as f64 / self.project.fps as f64;
        let validation_failures = rm_encoding::validate_report(
            &probe,
            self.project.width,
            self.project.height,
            self.project.fps,
            expected_duration,
            true,
        );
        progress(report(
            "done",
            self.project.duration_frames,
            "export complete".into(),
        ));
        Ok(ExportOutcome {
            output: output.display().to_string(),
            quality: format!("{quality:?}"),
            adapter,
            probe,
            validation_failures,
        })
    }
}

/// Inspect a GLB/glTF asset (joints, clips, meshes) — the same
/// manifest as `rustmotion inspect`.
pub fn inspect_asset(path: &Path) -> Result<InspectReport, EditorError> {
    let model = Model::load(path).map_err(|e| EditorError::Asset(e.to_string()))?;
    Ok(model.inspect())
}

/// List example projects under a root directory (subdirectories
/// containing `project.ron`), sorted by name.
pub fn list_examples(root: &Path) -> Result<Vec<ExampleProject>, EditorError> {
    let mut examples = Vec::new();
    let entries = std::fs::read_dir(root)
        .map_err(|e| io_err(&format!("cannot read {}", root.display()), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| io_err("cannot read directory entry", e))?;
        let path = entry.path();
        if path.is_dir() && path.join(PROJECT_FILE_NAME).is_file() {
            examples.push(ExampleProject {
                name: entry.file_name().to_string_lossy().into_owned(),
                path: path.display().to_string(),
            });
        }
    }
    examples.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(examples)
}

fn validate_assets(project: &Project, project_dir: &Path) -> ValidationReport {
    let scene_views: Vec<Project> = if project.is_multi_scene() {
        (0..project.scenes.len())
            .map(|i| project.materialize_scene(i))
            .collect()
    } else {
        vec![project.clone()]
    };
    let sum = |f: &dyn Fn(&Project) -> usize| scene_views.iter().map(f).sum::<usize>();
    let mut report = ValidationReport {
        valid: true,
        errors: Vec::new(),
        warnings: Vec::new(),
        objects: sum(&|p| p.objects.len()),
        characters: sum(&|p| p.characters.len()),
        actions: sum(&|p| p.actions.len()),
        audio_clips: sum(&|p| p.audio_clips.len()),
        dialogue_lines: sum(&|p| p.dialogue.len()),
        subtitle_cues: subtitles::cues_from_project(project).len(),
        layers: sum(&|p| p.layers.len()),
        scenes: scene_views.len(),
        nodes: sum(&|p| p.nodes.len()),
        prefabs: project.prefabs.len(),
    };
    for problem in project.verify_assets(project_dir) {
        report.valid = false;
        report.errors.push(problem);
    }
    if let Err(e) = LoadedAssets::load(project, project_dir) {
        report.valid = false;
        report.errors.push(e.to_string());
    }
    for scene in &scene_views {
        if Compositor::has_overlays(scene) {
            if let Err(e) = Compositor::new(scene, project_dir) {
                report.valid = false;
                report.errors.push(e.to_string());
            }
        }
    }
    if let Err(e) = rm_audio::prepare_project_mix(project, project_dir) {
        report.valid = false;
        report.errors.push(e.to_string());
    }
    report
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), EditorError> {
    let mut tmp_name = path.as_os_str().to_owned();
    tmp_name.push(".tmp");
    let tmp = PathBuf::from(tmp_name);
    std::fs::write(&tmp, bytes)
        .map_err(|e| io_err(&format!("cannot write {}", tmp.display()), e))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| io_err(&format!("cannot replace {}", path.display()), e))?;
    Ok(())
}

/// True when both paths resolve to the same file (canonical
/// comparison; false when either cannot be canonicalized).
fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, EditorError> {
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| EditorError::Render("preview buffer size mismatch".into()))?;
    let mut bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Png,
    )
    .map_err(|e| EditorError::Render(format!("cannot encode preview PNG: {e}")))?;
    Ok(bytes)
}

/// Standard base64 (RFC 4648, padded). Small enough to own rather
/// than add a dependency for one webview data URL.
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn scaffold_project(name: &str) -> Project {
    use rm_animation::{Easing, LoopMode};
    use rm_core::{
        AnimatedProperty, AnimationTrack, Camera, Color, Lights, Material, PrimitiveKind,
        SceneObject, Transform, Vec3, Vec3Keyframe,
    };
    Project {
        format_version: CURRENT_FORMAT_VERSION,
        name: if name.trim().is_empty() {
            "my-film".to_string()
        } else {
            name.to_string()
        },
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 60,
        background: Color::new(0.015, 0.025, 0.06, 1.0),
        camera: Camera {
            position: Vec3::new(0.0, 1.4, 4.2),
            look_at: Vec3::new(0.0, 0.1, 0.0),
            ..Camera::default()
        },
        lights: Lights::default(),
        objects: vec![
            SceneObject {
                uid: String::new(),
                parent: None,
                visible: true,
                locked: false,
                id: "ground".into(),
                kind: PrimitiveKind::Plane,
                transform: Transform {
                    position: Vec3::new(0.0, -0.75, 0.0),
                    rotation_euler_deg: Vec3::ZERO,
                    scale: Vec3::new(14.0, 1.0, 14.0),
                },
                material: Material {
                    base_color: Color::new(0.10, 0.14, 0.12, 1.0),
                    ..Material::default()
                },
                material_instance: None,
            },
            SceneObject {
                uid: String::new(),
                parent: None,
                visible: true,
                locked: false,
                id: "cube".into(),
                kind: PrimitiveKind::Cube,
                transform: Transform {
                    position: Vec3::ZERO,
                    rotation_euler_deg: Vec3::new(18.0, 0.0, 0.0),
                    scale: Vec3::new(1.25, 1.25, 1.25),
                },
                material: Material {
                    base_color: Color::new(0.85, 0.30, 0.05, 1.0),
                    ..Material::default()
                },
                material_instance: None,
            },
        ],
        tracks: vec![AnimationTrack {
            uid: String::new(),
            target: "cube".into(),
            property: AnimatedProperty::RotationEulerDeg,
            loop_mode: LoopMode::Once,
            keys: vec![
                Vec3Keyframe {
                    time: 0.0,
                    value: Vec3::new(18.0, 0.0, 0.0),
                    easing: Easing::Linear,
                },
                Vec3Keyframe {
                    time: 2.0,
                    value: Vec3::new(18.0, 360.0, 0.0),
                    easing: Easing::Linear,
                },
            ],
        }],
        characters: Vec::new(),
        actions: Vec::new(),
        camera_track: None,
        audio_clips: Vec::new(),
        dialogue: Vec::new(),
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
        acting: Default::default(),
        simulation: Default::default(),
    }
}

fn get_mut<'a, T>(items: &'a mut [T], index: usize, what: &str) -> Result<&'a mut T, EditorError> {
    let len = items.len();
    items.get_mut(index).ok_or_else(|| {
        EditorError::Edit(format!("{what} index {index} out of range ({len} items)"))
    })
}

fn check_index(len: usize, index: usize, what: &str) -> Result<(), EditorError> {
    if index >= len {
        return Err(EditorError::Edit(format!(
            "{what} index {index} out of range ({len} items)"
        )));
    }
    Ok(())
}

/// Shift word timings by a frame delta, saturating at 0. Moving a
/// dialogue line moves its karaoke words with it.
fn shift_words(words: &mut [rm_core::WordTiming], delta: i64) {
    for word in words.iter_mut() {
        word.start_frame = (word.start_frame as i64 + delta).max(0) as u64;
        word.end_frame = (word.end_frame as i64 + delta).max(0) as u64;
    }
}

/// A stable UID for a newly created entity that cannot collide
/// with an existing one (delete-then-re-add of an identical
/// marker/track would otherwise regenerate the same seed UID).
fn fresh_uid(project: &Project, kind: &str, seed: &str) -> String {
    let taken: std::collections::HashSet<&str> = project.all_uids().into_iter().collect();
    let base = rm_core::stable_uid(kind, seed);
    if !taken.contains(base.as_str()) {
        return base;
    }
    for n in 2.. {
        let candidate = rm_core::stable_uid(kind, &format!("{seed}#{n}"));
        if !taken.contains(candidate.as_str()) {
            return candidate;
        }
    }
    unreachable!("infinite uid space")
}

/// An edit inside a materialized scene only sees that scene's
/// UIDs, so `fresh_uid` can mint a UID another scene already
/// owns (e.g. character "fox" added to every scene by a script).
/// After write-back, regenerate any UID in this scene that
/// collides with the rest of the project.
fn dedupe_scene_uids(project: &mut Project, scene_index: usize) {
    // UIDs owned outside this scene.
    let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (i, scene) in project.scenes.iter().enumerate() {
        if i == scene_index {
            if !scene.uid.is_empty() {
                taken.insert(scene.uid.clone());
            }
            continue;
        }
        for uid in scene_entity_uids(scene) {
            taken.insert(uid.to_string());
        }
        if !scene.uid.is_empty() {
            taken.insert(scene.uid.clone());
        }
    }
    for t in &project.sequence_transitions {
        if !t.uid.is_empty() {
            taken.insert(t.uid.clone());
        }
    }
    for m in &project.markers {
        if !m.uid.is_empty() {
            taken.insert(m.uid.clone());
        }
    }
    for r in &project.regions {
        if !r.uid.is_empty() {
            taken.insert(r.uid.clone());
        }
    }
    for a in &project.assets {
        if !a.uid.is_empty() {
            taken.insert(a.uid.clone());
        }
    }
    for prefab in &project.prefabs {
        if !prefab.uid.is_empty() {
            taken.insert(prefab.uid.clone());
        }
        for node in &prefab.nodes {
            if !node.uid.is_empty() {
                taken.insert(node.uid.clone());
            }
        }
    }
    let scene = &mut project.scenes[scene_index];
    let mut uids: Vec<&mut String> = Vec::new();
    for e in &mut scene.objects {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.tracks {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.characters {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.actions {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.audio_clips {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.dialogue {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.subtitle_cues {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.layers {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.transitions {
        uids.push(&mut e.uid);
    }
    for e in &mut scene.groups {
        uids.push(&mut e.uid);
    }
    for uid in uids {
        if uid.is_empty() {
            continue;
        }
        if taken.contains(uid.as_str()) {
            let base = uid.clone();
            for n in 2.. {
                let candidate = rm_core::stable_uid("entity", &format!("{base}#{n}"));
                if !taken.contains(&candidate) {
                    *uid = candidate;
                    break;
                }
            }
        }
        taken.insert(uid.clone());
    }
    // Node UIDs dedupe separately so parent references remap.
    let mut remap: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for node in &mut scene.nodes {
        if node.uid.is_empty() {
            continue;
        }
        if taken.contains(node.uid.as_str()) {
            let base = node.uid.clone();
            for n in 2.. {
                let candidate = rm_core::stable_uid("node", &format!("{base}#{n}"));
                if !taken.contains(&candidate) {
                    remap.insert(base.clone(), candidate.clone());
                    node.uid = candidate;
                    break;
                }
            }
        }
        taken.insert(node.uid.clone());
    }
    if !remap.is_empty() {
        for node in &mut scene.nodes {
            if let Some(parent) = &node.parent {
                if let Some(new_parent) = remap.get(parent) {
                    node.parent = Some(new_parent.clone());
                }
            }
        }
    }
}

fn scene_entity_uids(scene: &Scene) -> Vec<&str> {
    let mut out = Vec::new();
    for e in &scene.objects {
        out.push(e.uid.as_str());
    }
    for e in &scene.tracks {
        out.push(e.uid.as_str());
    }
    for e in &scene.characters {
        out.push(e.uid.as_str());
    }
    for e in &scene.actions {
        out.push(e.uid.as_str());
    }
    for e in &scene.audio_clips {
        out.push(e.uid.as_str());
    }
    for e in &scene.dialogue {
        out.push(e.uid.as_str());
    }
    for e in &scene.subtitle_cues {
        out.push(e.uid.as_str());
    }
    for e in &scene.layers {
        out.push(e.uid.as_str());
    }
    for e in &scene.transitions {
        out.push(e.uid.as_str());
    }
    for e in &scene.groups {
        out.push(e.uid.as_str());
    }
    for e in &scene.nodes {
        out.push(e.uid.as_str());
    }
    out.into_iter().filter(|uid| !uid.is_empty()).collect()
}

/// Guess an asset kind tag from a path extension.
fn guess_asset_kind(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "glb" | "gltf" => "model",
        "wav" | "mp3" | "ogg" | "flac" => "audio",
        "png" | "jpg" | "jpeg" | "webp" => "image",
        "ttf" | "otf" => "font",
        _ => "file",
    }
}

/// Ensure the asset inventory has an entry for `path` (canonical
/// form). Adding an entry to a pre-v4 project bumps the format
/// version to 4, since the inventory is a v4 feature (the same
/// precedent as SetSubtitleStyle bumping to v3).
fn ensure_asset_inventory(project: &mut Project, path: &str, kind: &str) {
    let canonical = canonical_asset_path(path);
    if let Some(entry) = project
        .assets
        .iter_mut()
        .find(|a| canonical_asset_path(&a.path) == canonical)
    {
        if entry.kind.is_empty() {
            entry.kind = kind.to_string();
        }
        return;
    }
    if project.format_version < CURRENT_FORMAT_VERSION {
        project.format_version = CURRENT_FORMAT_VERSION;
    }
    let base_id = canonical
        .rsplit('/')
        .next()
        .unwrap_or(&canonical)
        .to_string();
    let mut id = base_id.clone();
    for n in 2.. {
        if !project.assets.iter().any(|a| a.id == id) {
            break;
        }
        id = format!("{base_id}-{n}");
    }
    let uid = fresh_uid(project, "asset", &canonical);
    project.assets.push(AssetRef {
        uid,
        id,
        path: canonical,
        sha256: None,
        kind: kind.to_string(),
        metadata: None,
    });
}

fn apply_edit(project: &mut Project, edit: &Edit) -> Result<(), EditorError> {
    if let Some(result) = world::apply_world_edit(project, edit) {
        result?;
        project.ensure_uids();
        return Ok(());
    }
    match edit {
        Edit::MoveAction { index, start_frame } => {
            get_mut(&mut project.actions, *index, "action")?.start_frame = *start_frame;
        }
        Edit::TrimAction {
            index,
            start_frame,
            duration_frames,
        } => {
            let action = get_mut(&mut project.actions, *index, "action")?;
            action.start_frame = *start_frame;
            action.duration_frames = *duration_frames;
        }
        Edit::SetAction {
            index,
            clip,
            speed,
            blend_in_frames,
            loop_mode,
        } => {
            let action = get_mut(&mut project.actions, *index, "action")?;
            action.clip = clip.clone();
            action.speed = *speed;
            action.blend_in_frames = *blend_in_frames;
            action.loop_mode = *loop_mode;
        }
        Edit::SplitAction { index, at_frame } => {
            check_index(project.actions.len(), *index, "action")?;
            let action = project.actions[*index].clone();
            if *at_frame <= action.start_frame || *at_frame >= action.end_frame() {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside action {}..{}",
                    action.start_frame,
                    action.end_frame()
                )));
            }
            let mut second = action.clone();
            second.uid.clear();
            second.start_frame = *at_frame;
            second.duration_frames = action.end_frame() - at_frame;
            second.blend_in_frames = 0;
            project.actions[*index].duration_frames = at_frame - action.start_frame;
            project.actions.insert(index + 1, second);
        }
        Edit::DuplicateAction { index } => {
            check_index(project.actions.len(), *index, "action")?;
            let mut copy = project.actions[*index].clone();
            copy.uid.clear();
            copy.start_frame = copy.end_frame();
            copy.blend_in_frames = 0;
            project.actions.insert(index + 1, copy);
        }
        Edit::DeleteAction { index } => {
            check_index(project.actions.len(), *index, "action")?;
            project.actions.remove(*index);
        }
        Edit::MoveAudio { index, start_frame } => {
            get_mut(&mut project.audio_clips, *index, "audio clip")?.start_frame = *start_frame;
        }
        Edit::TrimAudio {
            index,
            start_frame,
            duration_frames,
        } => {
            let clip = get_mut(&mut project.audio_clips, *index, "audio clip")?;
            clip.start_frame = *start_frame;
            clip.duration_frames = *duration_frames;
        }
        Edit::SetAudio {
            index,
            gain_db,
            fade_in_frames,
            fade_out_frames,
        } => {
            let clip = get_mut(&mut project.audio_clips, *index, "audio clip")?;
            clip.gain_db = *gain_db;
            clip.fade_in_frames = *fade_in_frames;
            clip.fade_out_frames = *fade_out_frames;
        }
        Edit::SplitAudio { index, at_frame } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            let clip = project.audio_clips[*index].clone();
            let duration = clip.duration_frames.ok_or_else(|| {
                EditorError::Edit(
                    "cannot split an audio clip with implicit duration; set duration first".into(),
                )
            })?;
            let end = clip.start_frame + duration;
            if *at_frame <= clip.start_frame || *at_frame >= end {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside audio clip {}..{end}",
                    clip.start_frame
                )));
            }
            let mut second = clip.clone();
            second.uid.clear();
            second.id = unique_id(&format!("{}-b", clip.id), project);
            second.start_frame = *at_frame;
            second.duration_frames = Some(end - at_frame);
            second.trim_start_seconds +=
                (*at_frame - clip.start_frame) as f64 / project.fps.max(1) as f64;
            second.fade_in_frames = 0;
            project.audio_clips[*index].duration_frames = Some(at_frame - clip.start_frame);
            project.audio_clips[*index].fade_out_frames = 0;
            project.audio_clips.insert(index + 1, second);
        }
        Edit::DuplicateAudio { index } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            let mut copy = project.audio_clips[*index].clone();
            copy.uid.clear();
            copy.id = unique_id(&format!("{}-copy", copy.id), project);
            if let Some(duration) = copy.duration_frames {
                copy.start_frame += duration;
            }
            project.audio_clips.insert(index + 1, copy);
        }
        Edit::DeleteAudio { index } => {
            check_index(project.audio_clips.len(), *index, "audio clip")?;
            project.audio_clips.remove(*index);
        }
        Edit::MoveDialogue { index, start_frame } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            let delta = *start_frame as i64 - line.start_frame as i64;
            line.start_frame = *start_frame;
            shift_words(&mut line.words, delta);
        }
        Edit::TrimDialogue {
            index,
            start_frame,
            duration_frames,
        } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            let delta = *start_frame as i64 - line.start_frame as i64;
            line.start_frame = *start_frame;
            line.duration_frames = *duration_frames;
            shift_words(&mut line.words, delta);
            let end = line.end_frame();
            line.words
                .retain(|w| w.start_frame >= line.start_frame && w.end_frame <= end);
        }
        Edit::EditDialogue {
            index,
            text,
            language,
            emotion,
        } => {
            let line = get_mut(&mut project.dialogue, *index, "dialogue line")?;
            line.text = text.clone();
            line.language = language.clone();
            line.emotion = emotion.clone();
        }
        Edit::DuplicateDialogue { index } => {
            check_index(project.dialogue.len(), *index, "dialogue line")?;
            let mut copy = project.dialogue[*index].clone();
            copy.uid.clear();
            let delta = copy.duration_frames as i64;
            copy.start_frame += copy.duration_frames;
            shift_words(&mut copy.words, delta);
            project.dialogue.insert(index + 1, copy);
        }
        Edit::DeleteDialogue { index } => {
            check_index(project.dialogue.len(), *index, "dialogue line")?;
            project.dialogue.remove(*index);
        }
        Edit::MoveCue { index, start_frame } => {
            let cue = get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?;
            let delta = *start_frame as i64 - cue.start_frame as i64;
            cue.start_frame = *start_frame;
            cue.end_frame = (cue.end_frame as i64 + delta).max(0) as u64;
            shift_words(&mut cue.words, delta);
        }
        Edit::TrimCue {
            index,
            start_frame,
            end_frame,
        } => {
            let cue = get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?;
            let delta = *start_frame as i64 - cue.start_frame as i64;
            cue.start_frame = *start_frame;
            cue.end_frame = *end_frame;
            shift_words(&mut cue.words, delta);
        }
        Edit::EditCueText { index, text } => {
            get_mut(&mut project.subtitle_cues, *index, "subtitle cue")?.text = text.clone();
        }
        Edit::DuplicateCue { index } => {
            check_index(project.subtitle_cues.len(), *index, "subtitle cue")?;
            let mut copy = project.subtitle_cues[*index].clone();
            copy.uid.clear();
            let delta = (copy.end_frame - copy.start_frame) as i64;
            copy.start_frame = copy.end_frame;
            copy.end_frame = (copy.end_frame as i64 + delta).max(0) as u64;
            shift_words(&mut copy.words, delta);
            project.subtitle_cues.insert(index + 1, copy);
        }
        Edit::DeleteCue { index } => {
            check_index(project.subtitle_cues.len(), *index, "subtitle cue")?;
            project.subtitle_cues.remove(*index);
        }
        Edit::MoveLayer { index, start_frame } => {
            get_mut(&mut project.layers, *index, "layer")?.start_frame = *start_frame;
        }
        Edit::TrimLayer {
            index,
            start_frame,
            duration_frames,
        } => {
            let layer = get_mut(&mut project.layers, *index, "layer")?;
            layer.start_frame = *start_frame;
            layer.duration_frames = *duration_frames;
        }
        Edit::SetLayer {
            index,
            opacity,
            position_x,
            position_y,
        } => {
            let layer = get_mut(&mut project.layers, *index, "layer")?;
            layer.opacity = *opacity;
            layer.position = rm_core::Vec2::new(*position_x, *position_y);
        }
        Edit::SplitLayer { index, at_frame } => {
            check_index(project.layers.len(), *index, "layer")?;
            let layer = project.layers[*index].clone();
            if *at_frame <= layer.start_frame || *at_frame >= layer.end_frame() {
                return Err(EditorError::Edit(format!(
                    "split frame {at_frame} must be inside layer {}..{}",
                    layer.start_frame,
                    layer.end_frame()
                )));
            }
            let mut second = layer.clone();
            second.uid.clear();
            second.id = unique_id(&format!("{}-b", layer.id), project);
            second.start_frame = *at_frame;
            second.duration_frames = layer.end_frame() - at_frame;
            second.fade_in_frames = 0;
            project.layers[*index].duration_frames = at_frame - layer.start_frame;
            project.layers[*index].fade_out_frames = 0;
            project.layers.insert(index + 1, second);
        }
        Edit::DuplicateLayer { index } => {
            check_index(project.layers.len(), *index, "layer")?;
            let mut copy = project.layers[*index].clone();
            copy.uid.clear();
            copy.id = unique_id(&format!("{}-copy", copy.id), project);
            copy.start_frame = copy.end_frame();
            project.layers.insert(index + 1, copy);
        }
        Edit::DeleteLayer { index } => {
            check_index(project.layers.len(), *index, "layer")?;
            project.layers.remove(*index);
        }
        Edit::SetObjectTransform { id, transform } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.transform = *transform;
        }
        Edit::SetObjectColor { id, color } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.material.base_color = *color;
        }
        Edit::SetObjectMaterial {
            id,
            metallic,
            roughness,
            emissive,
            alpha_mode,
            alpha_cutoff,
            double_sided,
            cast_shadow,
            receive_shadow,
        } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.material.metallic = *metallic;
            object.material.roughness = *roughness;
            object.material.emissive = *emissive;
            object.material.alpha_mode = *alpha_mode;
            object.material.alpha_cutoff = *alpha_cutoff;
            object.material.double_sided = *double_sided;
            object.material.cast_shadow = *cast_shadow;
            object.material.receive_shadow = *receive_shadow;
        }
        Edit::SetObjectMaterialFull {
            id,
            material,
            material_instance,
        } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.material = material.clone();
            object.material_instance = material_instance.clone();
        }
        Edit::SetObjectMaterialInstance {
            id,
            material_instance,
        } => {
            let object = project
                .objects
                .iter_mut()
                .find(|o| &o.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown object '{id}'")))?;
            object.material_instance = material_instance.clone();
        }
        Edit::SetMaterialLibrary {
            textures,
            materials,
            material_instances,
        } => {
            project.textures = textures.clone();
            project.materials = materials.clone();
            project.material_instances = material_instances.clone();
        }
        Edit::SetLook { look } => {
            if project.is_multi_scene() {
                return Err(EditorError::Edit(
                    "setLook on a multi-scene project must be wrapped in inScene (each scene carries its own look)"
                        .into(),
                ));
            }
            project.look = look.clone();
        }
        Edit::SetCharacterTransform {
            id,
            transform,
            root_motion,
        } => {
            let character = project
                .characters
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditorError::Edit(format!("unknown character '{id}'")))?;
            character.transform = *transform;
            character.root_motion = *root_motion;
        }
        Edit::SetCamera { camera } => {
            project.camera = camera.clone();
        }
        Edit::SetSubtitleStyle { style } => {
            if project.format_version < 3 {
                project.format_version = 3;
            }
            project.subtitle_style = Some(style.clone());
        }
        Edit::SetProjectSettings {
            name,
            width,
            height,
            fps,
            duration_frames,
            background,
        } => {
            if let Some(background) = background {
                project.background = *background;
            }
            project.name = name.clone();
            project.width = *width;
            project.height = *height;
            project.fps = *fps;
            project.duration_frames = *duration_frames;
            if project.is_multi_scene() {
                // Sequence total is computed, not authored.
                project.duration_frames = project.computed_duration_frames();
            }
        }
        Edit::AddScene {
            id,
            duration_frames,
        } => {
            ensure_multi_scene(project)?;
            if project.scenes.iter().any(|s| &s.id == id) {
                return Err(EditorError::Edit(format!("scene id '{id}' already exists")));
            }
            project.scenes.push(Scene::new(id, *duration_frames));
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::RemoveScene { index } => {
            ensure_multi_scene(project)?;
            check_index(project.scenes.len(), *index, "scene")?;
            if project.scenes.len() <= 1 {
                return Err(EditorError::Edit("cannot remove the only scene".into()));
            }
            project.scenes.remove(*index);
            // Transitions touching the removed scene are dropped;
            // later indices shift down.
            project.sequence_transitions.retain_mut(|t| {
                if t.after_scene == *index || t.after_scene + 1 == *index {
                    false
                } else {
                    if t.after_scene > *index {
                        t.after_scene -= 1;
                    }
                    true
                }
            });
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::ReorderScene { from, to } => {
            ensure_multi_scene(project)?;
            check_index(project.scenes.len(), *from, "scene")?;
            check_index(project.scenes.len(), *to, "scene")?;
            // Remember which scene pairs transitions join, by id.
            let pairs: Vec<(String, String, SequenceTransition)> = project
                .sequence_transitions
                .iter()
                .filter(|t| t.after_scene + 1 < project.scenes.len())
                .map(|t| {
                    (
                        project.scenes[t.after_scene].id.clone(),
                        project.scenes[t.after_scene + 1].id.clone(),
                        t.clone(),
                    )
                })
                .collect();
            let scene = project.scenes.remove(*from);
            project.scenes.insert(*to, scene);
            project.sequence_transitions = pairs
                .into_iter()
                .filter_map(|(a, b, mut t)| {
                    let pos = project.scenes.iter().position(|s| s.id == a)?;
                    if pos + 1 < project.scenes.len() && project.scenes[pos + 1].id == b {
                        t.after_scene = pos;
                        Some(t)
                    } else {
                        None
                    }
                })
                .collect();
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::DuplicateScene { index } => {
            ensure_multi_scene(project)?;
            check_index(project.scenes.len(), *index, "scene")?;
            let mut copy = project.scenes[*index].clone();
            copy.id = unique_scene_id(&format!("{}-copy", copy.id), project);
            copy.name = format!("{} copy", copy.name);
            copy.uid = rm_core::stable_uid("scene", &copy.id);
            // Fresh UIDs for every entity in the copy.
            clear_scene_uids(&mut copy);
            project.scenes.insert(index + 1, copy);
            for t in &mut project.sequence_transitions {
                if t.after_scene > *index {
                    t.after_scene += 1;
                }
            }
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::RenameScene { index, name } => {
            ensure_multi_scene(project)?;
            let scene = get_mut(&mut project.scenes, *index, "scene")?;
            scene.name = name.clone();
        }
        Edit::SetSceneDuration {
            index,
            duration_frames,
        } => {
            ensure_multi_scene(project)?;
            get_mut(&mut project.scenes, *index, "scene")?.duration_frames = *duration_frames;
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::SetSequenceTransition {
            after_scene,
            kind,
            duration_frames,
            direction,
        } => {
            ensure_multi_scene(project)?;
            project
                .sequence_transitions
                .retain(|t| t.after_scene != *after_scene);
            if let Some(kind) = kind {
                project.sequence_transitions.push(SequenceTransition {
                    uid: rm_core::stable_uid("seqtransition", &format!("after-{after_scene}")),
                    after_scene: *after_scene,
                    kind: *kind,
                    duration_frames: *duration_frames,
                    direction: *direction,
                });
                project.sequence_transitions.sort_by_key(|t| t.after_scene);
            }
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::AddMarker { name, frame, color } => {
            let uid = fresh_uid(project, "marker", &format!("{name}@{frame}"));
            project.markers.push(Marker {
                uid,
                name: name.clone(),
                frame: *frame,
                color: *color,
                note: String::new(),
            });
        }
        Edit::UpdateMarker {
            index,
            name,
            frame,
            color,
        } => {
            let marker = get_mut(&mut project.markers, *index, "marker")?;
            marker.name = name.clone();
            marker.frame = *frame;
            marker.color = *color;
        }
        Edit::DeleteMarker { index } => {
            check_index(project.markers.len(), *index, "marker")?;
            project.markers.remove(*index);
        }
        Edit::AddRegion {
            name,
            start_frame,
            end_frame,
            color,
        } => {
            let uid = fresh_uid(
                project,
                "region",
                &format!("{name}@{start_frame}..{end_frame}"),
            );
            project.regions.push(Region {
                uid,
                name: name.clone(),
                start_frame: *start_frame,
                end_frame: *end_frame,
                color: *color,
            });
        }
        Edit::UpdateRegion {
            index,
            name,
            start_frame,
            end_frame,
            color,
        } => {
            let region = get_mut(&mut project.regions, *index, "region")?;
            region.name = name.clone();
            region.start_frame = *start_frame;
            region.end_frame = *end_frame;
            region.color = *color;
        }
        Edit::DeleteRegion { index } => {
            check_index(project.regions.len(), *index, "region")?;
            project.regions.remove(*index);
        }
        Edit::SetLights { lights } => {
            if project.is_multi_scene() {
                return Err(EditorError::Edit(
                    "setLights on a multi-scene project must be wrapped in inScene (each scene carries its own lights)"
                        .into(),
                ));
            }
            project.lights = lights.clone();
        }
        Edit::SetTrackKeys {
            target,
            property,
            keys,
            loop_mode,
        } => {
            // Tracks target legacy objects or scene-graph nodes
            // (node_evaluation applies tracks by node name; the
            // Three.js converter emits node tracks).
            if !project.objects.iter().any(|o| &o.id == target)
                && !project.nodes.iter().any(|n| &n.name == target)
            {
                return Err(EditorError::Edit(format!(
                    "animation track targets unknown object/node '{target}'"
                )));
            }
            let existing = project
                .tracks
                .iter()
                .position(|t| &t.target == target && t.property == *property);
            if keys.is_empty() {
                if let Some(index) = existing {
                    project.tracks.remove(index);
                }
            } else {
                // Reject unsorted/duplicate/negative times and
                // out-of-range bezier x with a clear error rather
                // than silently reordering authored keys.
                for pair in keys.windows(2) {
                    if pair[1].time <= pair[0].time {
                        return Err(EditorError::Edit(format!(
                            "track keys for '{target}' must be sorted by strictly increasing time ({}s follows {}s)",
                            pair[1].time, pair[0].time
                        )));
                    }
                }
                let track = AnimationTrack {
                    uid: String::new(),
                    target: target.clone(),
                    property: *property,
                    loop_mode: *loop_mode,
                    keys: keys.clone(),
                };
                track
                    .to_track()
                    .validate()
                    .map_err(|e| EditorError::Edit(format!("track keys for '{target}': {e}")))?;
                if keys.iter().any(|k| !k.value.is_finite()) {
                    return Err(EditorError::Edit(format!(
                        "track keys for '{target}' have a non-finite value"
                    )));
                }
                match existing {
                    Some(index) => {
                        let uid = project.tracks[index].uid.clone();
                        project.tracks[index] = AnimationTrack { uid, ..track };
                    }
                    None => {
                        let uid = fresh_uid(project, "track", &format!("{target}/{property:?}"));
                        project.tracks.push(AnimationTrack { uid, ..track });
                    }
                }
            }
        }
        Edit::AddCharacter { id, asset } => {
            if project.objects.iter().any(|o| &o.id == id)
                || project.characters.iter().any(|c| &c.id == id)
            {
                return Err(EditorError::Edit(format!("duplicate id '{id}'")));
            }
            let uid = fresh_uid(project, "character", id);
            project.characters.push(Character {
                uid,
                id: id.clone(),
                parent: None,
                visible: true,
                locked: false,
                asset: asset.clone(),
                transform: Transform::default(),
                root_motion: false,
            });
            ensure_asset_inventory(project, asset, "model");
        }
        Edit::AddAudio {
            id,
            file,
            start_frame,
        } => {
            if project.audio_clips.iter().any(|c| &c.id == id) {
                return Err(EditorError::Edit(format!("duplicate audio clip id '{id}'")));
            }
            let uid = fresh_uid(project, "audio", id);
            project.audio_clips.push(AudioClip {
                uid,
                id: id.clone(),
                file: file.clone(),
                start_frame: *start_frame,
                trim_start_seconds: 0.0,
                duration_frames: None,
                gain_db: 0.0,
                fade_in_frames: 0,
                fade_out_frames: 0,
                loop_clip: false,
                role: None,
            });
            ensure_asset_inventory(project, file, "audio");
        }
        Edit::AddImageLayer {
            id,
            asset,
            start_frame,
            duration_frames,
        } => {
            if project.layers.iter().any(|l| &l.id == id) {
                return Err(EditorError::Edit(format!("duplicate layer id '{id}'")));
            }
            let uid = fresh_uid(project, "layer", id);
            project.layers.push(Layer {
                uid,
                id: id.clone(),
                start_frame: *start_frame,
                duration_frames: *duration_frames,
                position: Vec2::new(0.0, 0.0),
                size: Some(Vec2::new(1.0, 1.0)),
                opacity: 1.0,
                fade_in_frames: 0,
                fade_out_frames: 0,
                offset_keys: Vec::new(),
                scale_keys: Vec::new(),
                kind: LayerKind::Image {
                    asset: asset.clone(),
                },
            });
            ensure_asset_inventory(project, asset, "image");
        }
        Edit::AddObject {
            id,
            kind,
            transform,
            color,
        } => {
            if project.objects.iter().any(|o| &o.id == id)
                || project.characters.iter().any(|c| &c.id == id)
            {
                return Err(EditorError::Edit(format!("duplicate id '{id}'")));
            }
            let uid = fresh_uid(project, "object", id);
            project.objects.push(SceneObject {
                uid,
                id: id.clone(),
                parent: None,
                visible: true,
                locked: false,
                kind: *kind,
                transform: *transform,
                material: Material {
                    base_color: *color,
                    ..Material::default()
                },
                material_instance: None,
            });
        }
        Edit::AddAction {
            character,
            clip,
            start_frame,
            duration_frames,
            speed,
            blend_in_frames,
            loop_mode,
        } => {
            if !project.characters.iter().any(|c| &c.id == character) {
                return Err(EditorError::Edit(format!(
                    "action references unknown character '{character}'"
                )));
            }
            let uid = fresh_uid(
                project,
                "action",
                &format!("{character}/{clip}/{start_frame}"),
            );
            project.actions.push(ActionClip {
                uid,
                character: character.clone(),
                clip: clip.clone(),
                start_frame: *start_frame,
                duration_frames: *duration_frames,
                speed: *speed,
                blend_in_frames: *blend_in_frames,
                loop_mode: *loop_mode,
            });
        }
        Edit::AddDialogue {
            character,
            text,
            language,
            emotion,
            start_frame,
            duration_frames,
        } => {
            if let Some(character) = character {
                if !project.characters.iter().any(|c| &c.id == character) {
                    return Err(EditorError::Edit(format!(
                        "dialogue references unknown character '{character}'"
                    )));
                }
            }
            let uid = fresh_uid(project, "dialogue", &format!("{start_frame}/{text}"));
            project.dialogue.push(DialogueLine {
                uid,
                character: character.clone(),
                text: text.clone(),
                subtitle_text: None,
                audio: None,
                gain_db: 0.0,
                start_frame: *start_frame,
                duration_frames: *duration_frames,
                language: language.clone(),
                emotion: emotion.clone(),
                words: Vec::new(),
            });
        }
        Edit::AddSubtitleCue {
            text,
            language,
            start_frame,
            end_frame,
        } => {
            if end_frame <= start_frame {
                return Err(EditorError::Edit(format!(
                    "subtitle cue end_frame {end_frame} must exceed start_frame {start_frame}"
                )));
            }
            let uid = fresh_uid(project, "cue", &format!("{start_frame}/{text}"));
            project.subtitle_cues.push(SubtitleCue {
                uid,
                start_frame: *start_frame,
                end_frame: *end_frame,
                text: text.clone(),
                language: language.clone(),
                words: Vec::new(),
            });
        }
        Edit::AddTextLayer {
            id,
            text,
            start_frame,
            duration_frames,
            font_size_px,
            bold,
        } => {
            if project.layers.iter().any(|l| &l.id == id) {
                return Err(EditorError::Edit(format!("duplicate layer id '{id}'")));
            }
            let uid = fresh_uid(project, "layer", id);
            project.layers.push(Layer {
                uid,
                id: id.clone(),
                start_frame: *start_frame,
                duration_frames: *duration_frames,
                position: Vec2::new(0.0, 0.0),
                size: Some(Vec2::new(1.0, 1.0)),
                opacity: 1.0,
                fade_in_frames: 0,
                fade_out_frames: 0,
                offset_keys: Vec::new(),
                scale_keys: Vec::new(),
                kind: LayerKind::Text {
                    text: text.clone(),
                    font_size_px: *font_size_px,
                    color: Default::default(),
                    bold: *bold,
                    align: TextAlign::Center,
                },
            });
        }
        Edit::AddRectLayer {
            id,
            start_frame,
            duration_frames,
        } => {
            if project.layers.iter().any(|l| &l.id == id) {
                return Err(EditorError::Edit(format!("duplicate layer id '{id}'")));
            }
            let uid = fresh_uid(project, "layer", id);
            project.layers.push(Layer {
                uid,
                id: id.clone(),
                start_frame: *start_frame,
                duration_frames: *duration_frames,
                position: Vec2::new(0.0, 0.0),
                size: Some(Vec2::new(1.0, 1.0)),
                opacity: 1.0,
                fade_in_frames: 0,
                fade_out_frames: 0,
                offset_keys: Vec::new(),
                scale_keys: Vec::new(),
                kind: LayerKind::Rect {
                    color: Default::default(),
                },
            });
        }
        Edit::SetAnimation { animation } => {
            project.animation = animation.clone();
        }
        Edit::SetAnimParameter { name, frame, value } => {
            let parameter = project
                .animation
                .parameters
                .iter_mut()
                .find(|p| &p.name == name)
                .ok_or_else(|| {
                    EditorError::Edit(format!("unknown animation parameter '{name}'"))
                })?;
            if parameter.kind == rm_animation::ParameterKind::Trigger {
                if *value != 0.0 && !parameter.trigger_frames.contains(frame) {
                    parameter.trigger_frames.push(*frame);
                    parameter.trigger_frames.sort_unstable();
                }
            } else if let Some(key) = parameter.keys.iter_mut().find(|k| k.frame == *frame) {
                key.value = *value;
            } else {
                parameter.keys.push(rm_animation::ParameterKey {
                    frame: *frame,
                    value: *value,
                });
                parameter.keys.sort_by_key(|k| k.frame);
            }
        }
        Edit::UpsertAnimTrack { layer, track } => {
            let system = &mut project.animation;
            let layer = match system.layers.iter_mut().find(|l| &l.id == layer) {
                Some(layer) => layer,
                None => {
                    system.layers.push(rm_animation::AnimLayer {
                        id: layer.clone(),
                        name: layer.clone(),
                        ..Default::default()
                    });
                    system.layers.last_mut().expect("just pushed")
                }
            };
            match layer
                .tracks
                .iter_mut()
                .find(|t| t.target == track.target && (track.id.is_empty() || t.id == track.id))
            {
                Some(existing) => *existing = track.clone(),
                None => layer.tracks.push(track.clone()),
            }
        }
        Edit::UpsertAnimClip { clip } => {
            match project.animation.clips.iter_mut().find(|c| c.id == clip.id) {
                Some(existing) => *existing = clip.clone(),
                None => project.animation.clips.push(clip.clone()),
            }
        }
        Edit::UpsertAnimStrip { strip } => {
            match project
                .animation
                .strips
                .iter_mut()
                .find(|s| s.id == strip.id)
            {
                Some(existing) => *existing = strip.clone(),
                None => project.animation.strips.push(strip.clone()),
            }
        }
        Edit::UpsertStateMachine {
            machine,
            parameters,
        } => {
            match project
                .animation
                .state_machines
                .iter_mut()
                .find(|m| m.id == machine.id)
            {
                Some(existing) => *existing = machine.clone(),
                None => project.animation.state_machines.push(machine.clone()),
            }
            for parameter in parameters {
                match project
                    .animation
                    .parameters
                    .iter_mut()
                    .find(|p| p.name == parameter.name)
                {
                    Some(existing) => *existing = parameter.clone(),
                    None => project.animation.parameters.push(parameter.clone()),
                }
            }
        }
        Edit::AddAnimEvent { event } => {
            project.animation.events.push(event.clone());
            project.animation.events.sort_by_key(|e| e.frame);
        }
        Edit::TimelineOp { op } => {
            rm_core::animation::apply_timeline_op(project, *op).map_err(EditorError::Edit)?;
        }
        Edit::SetRigs { rigs } => {
            project.rigs = rigs.clone();
        }
        Edit::UpsertRig { rig } => match project.rigs.iter_mut().find(|r| r.id == rig.id) {
            Some(existing) => *existing = rig.clone(),
            None => project.rigs.push(rig.clone()),
        },
        Edit::DeleteRig { id } => {
            let before = project.rigs.len();
            project.rigs.retain(|r| &r.id != id);
            if project.rigs.len() == before {
                return Err(EditorError::Edit(format!("unknown rig '{id}'")));
            }
        }
        Edit::SetActing { acting } => {
            project.acting = (**acting).clone();
        }
        Edit::UpsertCharacterProfile { profile } => {
            match project
                .acting
                .profiles
                .iter_mut()
                .find(|p| p.id == profile.id)
            {
                Some(existing) => *existing = (**profile).clone(),
                None => project.acting.profiles.push((**profile).clone()),
            }
        }
        Edit::DeleteCharacterProfile { id } => {
            let before = project.acting.profiles.len();
            project.acting.profiles.retain(|p| &p.id != id);
            if project.acting.profiles.len() == before {
                return Err(EditorError::Edit(format!(
                    "unknown character profile '{id}'"
                )));
            }
        }
        Edit::SetCrowdGroups { groups } => {
            project.acting.crowd_groups = groups.clone();
        }
        Edit::UpsertActingBeat { beat } => {
            match project
                .acting
                .acting_beats
                .iter_mut()
                .find(|b| b.id == beat.id)
            {
                Some(existing) => *existing = beat.clone(),
                None => project.acting.acting_beats.push(beat.clone()),
            }
        }
        Edit::SetSimulation { simulation } => {
            project.simulation = (**simulation).clone();
        }
        Edit::UpsertSimBody { body } => {
            match project
                .simulation
                .bodies
                .iter_mut()
                .find(|b| b.id == body.id)
            {
                Some(existing) => *existing = body.clone(),
                None => project.simulation.bodies.push(body.clone()),
            }
        }
        Edit::DeleteSimBody { id } => {
            let before = project.simulation.bodies.len();
            project.simulation.bodies.retain(|b| &b.id != id);
            if project.simulation.bodies.len() == before {
                return Err(EditorError::Edit(format!("unknown sim body '{id}'")));
            }
            project
                .simulation
                .joints
                .retain(|j| &j.body_a != id && &j.body_b != id);
        }
        Edit::UpsertSimJoint { joint } => {
            match project
                .simulation
                .joints
                .iter_mut()
                .find(|j| j.id == joint.id)
            {
                Some(existing) => *existing = joint.clone(),
                None => project.simulation.joints.push(joint.clone()),
            }
        }
        Edit::UpsertSimEmitter { emitter } => {
            match project
                .simulation
                .emitters
                .iter_mut()
                .find(|e| e.id == emitter.id)
            {
                Some(existing) => *existing = emitter.clone(),
                None => project.simulation.emitters.push(emitter.clone()),
            }
        }
        Edit::InScene { scene, edit } => {
            ensure_multi_scene(project)?;
            check_index(project.scenes.len(), *scene, "scene")?;
            let mut scene_project = project.materialize_scene(*scene);
            apply_edit(&mut scene_project, edit)?;
            write_back_scene(project, *scene, scene_project);
            dedupe_scene_uids(project, *scene);
            project.duration_frames = project.computed_duration_frames();
        }
        Edit::ByUid { uid, edit } => {
            let resolved = resolve_uid_edit(project, uid, edit)?;
            apply_edit(project, &resolved)?;
        }
        // World edits are dispatched to `world::apply_world_edit`
        // above; reaching here means that dispatch missed one.
        _ => {
            return Err(EditorError::Edit(
                "world edit was not handled by the world edit dispatch".to_string(),
            ));
        }
    }
    project.ensure_uids();
    Ok(())
}

/// Convert a single-scene project to the v4 multi-scene form in
/// place (migration), so scene edits always have scenes to edit.
fn ensure_multi_scene(project: &mut Project) -> Result<(), EditorError> {
    if project.scenes.is_empty() {
        *project = project
            .migrate_to_v4(None)
            .map_err(|e| EditorError::Edit(e.to_string()))?;
    }
    Ok(())
}

fn unique_scene_id(base: &str, project: &Project) -> String {
    if !project.scenes.iter().any(|s| s.id == base) {
        return base.to_string();
    }
    for n in 2.. {
        let candidate = format!("{base}-{n}");
        if !project.scenes.iter().any(|s| s.id == candidate) {
            return candidate;
        }
    }
    unreachable!("infinite id space")
}

fn clear_scene_uids(scene: &mut Scene) {
    for e in &mut scene.objects {
        e.uid.clear();
    }
    for e in &mut scene.tracks {
        e.uid.clear();
    }
    for e in &mut scene.characters {
        e.uid.clear();
    }
    for e in &mut scene.actions {
        e.uid.clear();
    }
    for e in &mut scene.audio_clips {
        e.uid.clear();
    }
    for e in &mut scene.dialogue {
        e.uid.clear();
    }
    for e in &mut scene.subtitle_cues {
        e.uid.clear();
    }
    for e in &mut scene.layers {
        e.uid.clear();
    }
    for e in &mut scene.transitions {
        e.uid.clear();
    }
    for e in &mut scene.groups {
        e.uid.clear();
    }
    // Nodes keep working parent links: fresh UIDs with remap
    // instead of clearing (parents address nodes by UID).
    let mut remap: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for node in &mut scene.nodes {
        let fresh = rm_core::stable_uid(
            "node",
            &format!("{}/{}:{}", scene.id, node.kind.as_str(), node.name),
        );
        if !node.uid.is_empty() {
            remap.insert(node.uid.clone(), fresh.clone());
        }
        remap.insert(node.name.clone(), fresh.clone());
        node.uid = fresh;
    }
    for node in &mut scene.nodes {
        if let Some(parent) = &node.parent {
            if let Some(new_parent) = remap.get(parent) {
                node.parent = Some(new_parent.clone());
            }
        }
    }
}

/// Write a materialized scene project back into its scene slot.
fn write_back_scene(project: &mut Project, index: usize, scene_project: Project) {
    let scene = &mut project.scenes[index];
    scene.duration_frames = scene_project.duration_frames;
    scene.background = scene_project.background;
    scene.camera = scene_project.camera;
    scene.lights = scene_project.lights;
    scene.objects = scene_project.objects;
    scene.tracks = scene_project.tracks;
    scene.characters = scene_project.characters;
    scene.actions = scene_project.actions;
    scene.camera_track = scene_project.camera_track;
    scene.audio_clips = scene_project.audio_clips;
    scene.dialogue = scene_project.dialogue;
    scene.subtitle_cues = scene_project.subtitle_cues;
    scene.layers = scene_project.layers;
    scene.transitions = scene_project.transitions;
    scene.groups = scene_project.groups;
    scene.nodes = scene_project.nodes;
    scene.active_layers = scene_project.active_layers;
    scene.look = scene_project.look;
    scene.animation = scene_project.animation;
    scene.rigs = scene_project.rigs;
    scene.acting = scene_project.acting;
    scene.simulation = scene_project.simulation;
    if scene_project.subtitle_style.is_some() {
        project.subtitle_style = scene_project.subtitle_style;
    }
    // Project-global data the materialized view carries: asset
    // inventory (AddCharacter/AddAudio/AddImageLayer inside a
    // scene ensure entries) and markers/regions.
    project.assets = scene_project.assets;
    project.prefabs = scene_project.prefabs;
    project.markers = scene_project.markers;
    project.regions = scene_project.regions;
    if scene_project.format_version > project.format_version {
        project.format_version = scene_project.format_version;
    }
}

/// Resolve a ByUid edit: find the entity, rewrite the inner edit's
/// index/id to point at it, and wrap in InScene when needed.
fn resolve_uid_edit(project: &Project, uid: &str, edit: &Edit) -> Result<Edit, EditorError> {
    // Search single-scene fields, then each scene.
    let mut views: Vec<(Option<usize>, Project)> = Vec::new();
    if project.is_multi_scene() {
        for i in 0..project.scenes.len() {
            views.push((Some(i), project.materialize_scene(i)));
        }
    } else {
        views.push((None, project.clone()));
    }
    for (scene_index, view) in &views {
        let found = find_uid(view, uid);
        if let Some((kind, index, id, property)) = found {
            let rewritten = rewrite_edit_index(edit, kind, index, &id, property)?;
            return Ok(match scene_index {
                Some(scene) => Edit::InScene {
                    scene: *scene,
                    edit: Box::new(rewritten),
                },
                None => rewritten,
            });
        }
    }
    Err(EditorError::Edit(format!("unknown entity uid '{uid}'")))
}

fn find_uid(
    project: &Project,
    uid: &str,
) -> Option<(&'static str, usize, String, Option<AnimatedProperty>)> {
    for (i, e) in project.actions.iter().enumerate() {
        if e.uid == uid {
            return Some(("action", i, String::new(), None));
        }
    }
    for (i, e) in project.audio_clips.iter().enumerate() {
        if e.uid == uid {
            return Some(("audio", i, e.id.clone(), None));
        }
    }
    for (i, e) in project.dialogue.iter().enumerate() {
        if e.uid == uid {
            return Some(("dialogue", i, String::new(), None));
        }
    }
    for (i, e) in project.subtitle_cues.iter().enumerate() {
        if e.uid == uid {
            return Some(("cue", i, String::new(), None));
        }
    }
    for (i, e) in project.layers.iter().enumerate() {
        if e.uid == uid {
            return Some(("layer", i, e.id.clone(), None));
        }
    }
    for (i, e) in project.objects.iter().enumerate() {
        if e.uid == uid {
            return Some(("object", i, e.id.clone(), None));
        }
    }
    for (i, e) in project.characters.iter().enumerate() {
        if e.uid == uid {
            return Some(("character", i, e.id.clone(), None));
        }
    }
    for (i, e) in project.tracks.iter().enumerate() {
        if e.uid == uid {
            return Some(("track", i, e.target.clone(), Some(e.property)));
        }
    }
    for (i, e) in project.markers.iter().enumerate() {
        if e.uid == uid {
            return Some(("marker", i, e.name.clone(), None));
        }
    }
    for (i, e) in project.regions.iter().enumerate() {
        if e.uid == uid {
            return Some(("region", i, e.name.clone(), None));
        }
    }
    for (i, e) in project.nodes.iter().enumerate() {
        if e.uid == uid {
            return Some(("node", i, e.uid.clone(), None));
        }
    }
    for (i, e) in project.prefabs.iter().enumerate() {
        if e.uid == uid {
            return Some(("prefab", i, e.id.clone(), None));
        }
    }
    None
}

fn rewrite_edit_index(
    edit: &Edit,
    kind: &str,
    index: usize,
    id: &str,
    property: Option<AnimatedProperty>,
) -> Result<Edit, EditorError> {
    let mut edit = edit.clone();
    match &mut edit {
        Edit::MoveAction { index: i, .. }
        | Edit::TrimAction { index: i, .. }
        | Edit::SetAction { index: i, .. }
        | Edit::SplitAction { index: i, .. }
        | Edit::DuplicateAction { index: i }
        | Edit::DeleteAction { index: i } => {
            if kind != "action" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not an action"
                )));
            }
            *i = index;
        }
        Edit::MoveAudio { index: i, .. }
        | Edit::TrimAudio { index: i, .. }
        | Edit::SetAudio { index: i, .. }
        | Edit::SplitAudio { index: i, .. }
        | Edit::DuplicateAudio { index: i }
        | Edit::DeleteAudio { index: i } => {
            if kind != "audio" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not an audio clip"
                )));
            }
            *i = index;
        }
        Edit::MoveDialogue { index: i, .. }
        | Edit::TrimDialogue { index: i, .. }
        | Edit::EditDialogue { index: i, .. }
        | Edit::DuplicateDialogue { index: i }
        | Edit::DeleteDialogue { index: i } => {
            if kind != "dialogue" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a dialogue line"
                )));
            }
            *i = index;
        }
        Edit::MoveCue { index: i, .. }
        | Edit::TrimCue { index: i, .. }
        | Edit::EditCueText { index: i, .. }
        | Edit::DuplicateCue { index: i }
        | Edit::DeleteCue { index: i } => {
            if kind != "cue" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a subtitle cue"
                )));
            }
            *i = index;
        }
        Edit::MoveLayer { index: i, .. }
        | Edit::TrimLayer { index: i, .. }
        | Edit::SetLayer { index: i, .. }
        | Edit::SplitLayer { index: i, .. }
        | Edit::DuplicateLayer { index: i }
        | Edit::DeleteLayer { index: i } => {
            if kind != "layer" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a layer"
                )));
            }
            *i = index;
        }
        Edit::SetObjectTransform { id: target, .. }
        | Edit::SetObjectColor { id: target, .. }
        | Edit::SetObjectMaterial { id: target, .. }
        | Edit::SetObjectMaterialFull { id: target, .. }
        | Edit::SetObjectMaterialInstance { id: target, .. } => {
            if kind != "object" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not an object"
                )));
            }
            *target = id.to_string();
        }
        Edit::SetCharacterTransform { id: target, .. } => {
            if kind != "character" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a character"
                )));
            }
            *target = id.to_string();
        }
        Edit::UpdateMarker { index: i, .. } | Edit::DeleteMarker { index: i } => {
            if kind != "marker" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a marker"
                )));
            }
            *i = index;
        }
        Edit::UpdateRegion { index: i, .. } | Edit::DeleteRegion { index: i } => {
            if kind != "region" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a region"
                )));
            }
            *i = index;
        }
        Edit::SetTrackKeys {
            target,
            property: edit_property,
            ..
        } => {
            if kind != "track" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not an animation track"
                )));
            }
            *target = id.to_string();
            if let Some(resolved) = property {
                *edit_property = resolved;
            }
        }
        Edit::DeleteNode { uid: target, .. }
        | Edit::DuplicateNode { uid: target }
        | Edit::SetNodeTransform { uid: target, .. }
        | Edit::ReparentNode { uid: target, .. }
        | Edit::UngroupNode { uid: target }
        | Edit::SetNodeFlags { uid: target, .. }
        | Edit::TagNode { uid: target, .. }
        | Edit::SetNodeLayers { uid: target, .. }
        | Edit::SetNodeMetadata { uid: target, .. }
        | Edit::RenameNode { uid: target, .. }
        | Edit::SetNodeComponent { uid: target, .. }
        | Edit::RemoveNodeComponent { uid: target, .. } => {
            if kind != "node" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a node"
                )));
            }
            *target = id.to_string();
        }
        Edit::DeletePrefab { id: target } => {
            if kind != "prefab" {
                return Err(EditorError::Edit(format!(
                    "uid addresses a {kind}, not a prefab"
                )));
            }
            *target = id.to_string();
        }
        _ => {
            return Err(EditorError::Edit(
                "this edit cannot be addressed by uid".into(),
            ))
        }
    }
    Ok(edit)
}

fn unique_id(base: &str, project: &Project) -> String {
    let taken = |id: &str| {
        project.audio_clips.iter().any(|c| c.id == id)
            || project.layers.iter().any(|l| l.id == id)
            || project.objects.iter().any(|o| o.id == id)
            || project.characters.iter().any(|c| c.id == id)
    };
    if !taken(base) {
        return base.to_string();
    }
    for n in 2.. {
        let candidate = format!("{base}-{n}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    unreachable!("infinite id space")
}

/// One asset as the editor's asset panel sees it (Wave 4):
/// inventory entries merged with referenced paths that have no
/// inventory entry yet. `status` is one of "ok" (present, hash
/// matches), "missing", "modified" (present, hash differs from
/// the inventory), or "unhashed" (present, no recorded hash).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetInfo {
    pub uid: String,
    pub id: String,
    /// Canonical project-relative path.
    pub path: String,
    pub kind: String,
    pub exists: bool,
    pub size_bytes: u64,
    /// Actual SHA-256 of the file on disk, when present.
    pub sha256: Option<String>,
    /// SHA-256 recorded in the inventory, when any.
    pub expected_sha256: Option<String>,
    pub status: String,
}

/// Result of importing or relinking an asset: the new session
/// state plus the asset's info.
#[derive(Debug, Clone, Serialize)]
pub struct ImportOutcome {
    pub state: SessionState,
    pub asset: AssetInfo,
}

/// One entry of the recent-projects list (Wave 4).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProject {
    pub path: String,
    pub name: String,
    pub last_opened_unix: u64,
    /// Computed when listing; not authoritative in the store.
    #[serde(default)]
    pub exists: bool,
}

const AUTOSAVE_FILE_NAME: &str = ".rustmotion-autosave.ron";
const AUTOSAVE_META_NAME: &str = ".rustmotion-autosave.json";
const RECENT_CAP: usize = 12;

#[derive(Debug, Serialize, Deserialize)]
struct AutosaveMeta {
    saved_at_unix: u64,
    // Recorded for humans/debugging; recovery detection itself
    // uses file mtimes.
    #[allow(dead_code)]
    project_file: String,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn clear_autosave(project_dir: &Path) {
    let _ = std::fs::remove_file(project_dir.join(AUTOSAVE_FILE_NAME));
    let _ = std::fs::remove_file(project_dir.join(AUTOSAVE_META_NAME));
}

/// Rewrite every entity reference from one canonical asset path
/// to another (characters, audio, dialogue voice, image layers,
/// subtitle font; top level and every scene).
fn rewrite_asset_references(project: &mut Project, old: &str, new: &str) {
    fn rewrite(path: &mut String, old: &str, new: &str) {
        if canonical_asset_path(path) == old {
            *path = new.to_string();
        }
    }
    fn scene_refs(
        characters: &mut [Character],
        audio: &mut [AudioClip],
        dialogue: &mut [rm_core::DialogueLine],
        layers: &mut [Layer],
        old: &str,
        new: &str,
    ) {
        for character in characters {
            rewrite(&mut character.asset, old, new);
        }
        for clip in audio {
            rewrite(&mut clip.file, old, new);
        }
        for line in dialogue {
            if let Some(audio) = &mut line.audio {
                rewrite(audio, old, new);
            }
        }
        for layer in layers {
            if let LayerKind::Image { asset } = &mut layer.kind {
                rewrite(asset, old, new);
            }
        }
    }
    scene_refs(
        &mut project.characters,
        &mut project.audio_clips,
        &mut project.dialogue,
        &mut project.layers,
        old,
        new,
    );
    for scene in &mut project.scenes {
        scene_refs(
            &mut scene.characters,
            &mut scene.audio_clips,
            &mut scene.dialogue,
            &mut scene.layers,
            old,
            new,
        );
    }
    if let Some(font) = project
        .subtitle_style
        .as_mut()
        .and_then(|style| style.font_file.as_mut())
    {
        rewrite(font, old, new);
    }
}

/// Upsert the inventory entry for `path` with a known content
/// hash (import/relink).
fn upsert_asset_hash(project: &mut Project, path: &str, sha256: &str, kind: &str) {
    ensure_asset_inventory(project, path, kind);
    let canonical = canonical_asset_path(path);
    if let Some(entry) = project
        .assets
        .iter_mut()
        .find(|a| canonical_asset_path(&a.path) == canonical)
    {
        entry.sha256 = Some(sha256.to_string());
        if entry.kind.is_empty() {
            entry.kind = kind.to_string();
        }
    }
}

impl EditorSession {
    /// All assets: inventory merged with referenced paths not in
    /// the inventory, sorted by path, with on-disk status.
    pub fn list_assets(&self) -> Vec<AssetInfo> {
        let mut by_path: std::collections::BTreeMap<String, AssetInfo> =
            std::collections::BTreeMap::new();
        for entry in &self.project.assets {
            let path = canonical_asset_path(&entry.path);
            by_path.insert(
                path.clone(),
                AssetInfo {
                    uid: if entry.uid.is_empty() {
                        rm_core::stable_uid("asset", &path)
                    } else {
                        entry.uid.clone()
                    },
                    id: entry.id.clone(),
                    kind: if entry.kind.is_empty() {
                        guess_asset_kind(&path).to_string()
                    } else {
                        entry.kind.clone()
                    },
                    path,
                    exists: false,
                    size_bytes: 0,
                    sha256: None,
                    expected_sha256: entry.sha256.clone(),
                    status: "missing".to_string(),
                },
            );
        }
        for path in self.project.referenced_asset_paths() {
            by_path.entry(path.clone()).or_insert_with(|| AssetInfo {
                uid: rm_core::stable_uid("asset", &path),
                id: path.rsplit('/').next().unwrap_or(&path).to_string(),
                kind: guess_asset_kind(&path).to_string(),
                path,
                exists: false,
                size_bytes: 0,
                sha256: None,
                expected_sha256: None,
                status: "missing".to_string(),
            });
        }
        for info in by_path.values_mut() {
            let file = self.project_dir.join(&info.path);
            match std::fs::read(&file) {
                Ok(bytes) => {
                    info.exists = true;
                    info.size_bytes = bytes.len() as u64;
                    let actual = sha256_hex(&bytes);
                    info.status = match &info.expected_sha256 {
                        Some(expected) if expected == &actual => "ok".to_string(),
                        Some(_) => "modified".to_string(),
                        None => "unhashed".to_string(),
                    };
                    info.sha256 = Some(actual);
                }
                Err(_) => {
                    info.exists = false;
                    info.size_bytes = 0;
                    info.sha256 = None;
                    info.status = "missing".to_string();
                }
            }
        }
        by_path.into_values().collect()
    }

    /// Copy `source` into `project_dir/assets/`. A name collision
    /// with different content gets a `-2`, `-3`, ... suffix; a
    /// collision with identical content reuses the existing
    /// file. Returns (project-relative path, SHA-256).
    fn copy_into_assets(&self, source: &Path) -> Result<(String, String), EditorError> {
        if !source.is_file() {
            return Err(EditorError::Asset(format!(
                "cannot import {}: not a file",
                source.display()
            )));
        }
        let bytes = std::fs::read(source)
            .map_err(|e| io_err(&format!("cannot read {}", source.display()), e))?;
        let hash = sha256_hex(&bytes);
        let file_name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                EditorError::Asset(format!("cannot import {}: no file name", source.display()))
            })?;
        let assets_dir = self.project_dir.join("assets");
        std::fs::create_dir_all(&assets_dir)
            .map_err(|e| io_err(&format!("cannot create {}", assets_dir.display()), e))?;
        let (stem, extension) = match file_name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
                (stem.to_string(), Some(ext.to_string()))
            }
            _ => (file_name.clone(), None),
        };
        for n in 1.. {
            let candidate = if n == 1 {
                file_name.clone()
            } else {
                match &extension {
                    Some(ext) => format!("{stem}-{n}.{ext}"),
                    None => format!("{stem}-{n}"),
                }
            };
            let dest = assets_dir.join(&candidate);
            if dest.exists() {
                let existing = std::fs::read(&dest)
                    .map_err(|e| io_err(&format!("cannot read {}", dest.display()), e))?;
                if sha256_hex(&existing) == hash {
                    return Ok((format!("assets/{candidate}"), hash));
                }
                continue;
            }
            std::fs::write(&dest, &bytes)
                .map_err(|e| io_err(&format!("cannot write {}", dest.display()), e))?;
            return Ok((format!("assets/{candidate}"), hash));
        }
        unreachable!("infinite candidate names")
    }

    /// Import an external file into the project's `assets/`
    /// directory and inventory (with content hash). Undoable as
    /// a model change; note the copied file itself is NOT
    /// deleted on undo — it stays in `assets/` as an unreferenced
    /// file, which is harmless and avoids destroying data.
    pub fn import_asset(&mut self, source: &Path) -> Result<ImportOutcome, EditorError> {
        let (relative, hash) = self.copy_into_assets(source)?;
        let kind = guess_asset_kind(&relative).to_string();
        let mut next = self.project.clone();
        upsert_asset_hash(&mut next, &relative, &hash, &kind);
        let state = self.commit(next)?;
        let asset = self
            .list_assets()
            .into_iter()
            .find(|info| info.path == relative)
            .ok_or_else(|| EditorError::Asset(format!("imported asset {relative} not listed")))?;
        Ok(ImportOutcome { state, asset })
    }

    /// Relink a (usually missing/modified) asset to a new source
    /// file: the source is copied into `assets/` (same collision
    /// rules as import), every reference and the inventory entry
    /// are rewritten to the new relative path, and the hash is
    /// updated. Undoable as a model change (the copied file is
    /// not deleted on undo, as with import).
    pub fn relink_asset(
        &mut self,
        asset_path: &str,
        source: &Path,
    ) -> Result<ImportOutcome, EditorError> {
        let old = canonical_asset_path(asset_path);
        let known = self
            .project
            .assets
            .iter()
            .any(|a| canonical_asset_path(&a.path) == old)
            || self.project.referenced_asset_paths().contains(&old);
        if !known {
            return Err(EditorError::Asset(format!(
                "unknown asset path '{asset_path}'"
            )));
        }
        let (relative, hash) = self.copy_into_assets(source)?;
        let kind = guess_asset_kind(&relative).to_string();
        let mut next = self.project.clone();
        rewrite_asset_references(&mut next, &old, &relative);
        if old != relative {
            // Merge inventory: drop the old entry when a new-path
            // entry already exists, else rename it in place.
            let has_new = next
                .assets
                .iter()
                .any(|a| canonical_asset_path(&a.path) == relative);
            if has_new {
                next.assets.retain(|a| canonical_asset_path(&a.path) != old);
            } else if let Some(entry) = next
                .assets
                .iter_mut()
                .find(|a| canonical_asset_path(&a.path) == old)
            {
                entry.path = relative.clone();
            }
        }
        upsert_asset_hash(&mut next, &relative, &hash, &kind);
        let state = self.commit(next)?;
        let asset = self
            .list_assets()
            .into_iter()
            .find(|info| info.path == relative)
            .ok_or_else(|| EditorError::Asset(format!("relinked asset {relative} not listed")))?;
        Ok(ImportOutcome { state, asset })
    }

    fn autosave_path(&self) -> PathBuf {
        self.project_dir.join(AUTOSAVE_FILE_NAME)
    }

    /// Write the crash-recovery autosave (project RON + meta
    /// JSON), atomically. Meaningful when dirty, but allowed
    /// always. Returns the autosave file path.
    pub fn write_autosave(&mut self) -> Result<String, EditorError> {
        let path = self.autosave_path();
        atomic_write(&path, self.project.to_ron()?.as_bytes())?;
        let meta = AutosaveMeta {
            saved_at_unix: unix_now(),
            project_file: self.project_file.display().to_string(),
        };
        let meta_text = serde_json::to_string(&meta)
            .map_err(|e| EditorError::Io(format!("cannot serialize autosave meta: {e}")))?;
        atomic_write(
            &self.project_dir.join(AUTOSAVE_META_NAME),
            meta_text.as_bytes(),
        )?;
        Ok(path.display().to_string())
    }

    /// Recovery info when an autosave exists and is newer than
    /// the project file (or the project file is missing).
    fn recovery_info(&self) -> Option<RecoveryInfo> {
        let autosave = self.autosave_path();
        let autosave_mtime = std::fs::metadata(&autosave).ok()?.modified().ok()?;
        let newer = match std::fs::metadata(&self.project_file).and_then(|meta| meta.modified()) {
            Ok(project_mtime) => autosave_mtime > project_mtime,
            Err(_) => true,
        };
        if !newer {
            return None;
        }
        let saved_at_unix = std::fs::read_to_string(self.project_dir.join(AUTOSAVE_META_NAME))
            .ok()
            .and_then(|text| serde_json::from_str::<AutosaveMeta>(&text).ok())
            .map(|meta| meta.saved_at_unix)
            .unwrap_or_else(|| {
                autosave_mtime
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            });
        let project_name = std::fs::read_to_string(&autosave)
            .ok()
            .and_then(|text| Project::from_ron(&text).ok())
            .map(|project| project.name)
            .unwrap_or_else(|| self.project.name.clone());
        Some(RecoveryInfo {
            autosave_path: autosave.display().to_string(),
            saved_at_unix,
            project_name,
        })
    }

    /// Load the autosave into the session as the working copy:
    /// dirty, history and caches cleared, autosave files removed
    /// (the next autosave/save supersedes them).
    pub fn restore_recovery(&mut self) -> Result<SessionState, EditorError> {
        let autosave = self.autosave_path();
        let text = std::fs::read_to_string(&autosave).map_err(|e| {
            EditorError::Edit(format!(
                "no autosave recovery available at {}: {e}",
                autosave.display()
            ))
        })?;
        let mut project = Project::from_ron(&text)?;
        project.ensure_uids();
        self.project = project;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.assets = None;
        self.compositor = None;
        self.dirty = true;
        self.validation = validate_assets(&self.project, &self.project_dir);
        clear_autosave(&self.project_dir);
        Ok(self.state())
    }

    /// Delete the autosave files, keeping the current model.
    pub fn discard_recovery(&mut self) -> Result<SessionState, EditorError> {
        clear_autosave(&self.project_dir);
        Ok(self.state())
    }
}

/// Recent-projects store file: `$RUSTMOTION_RECENT_FILE`, else
/// `$XDG_CONFIG_HOME/rustmotion-studio/recent.json`, else
/// `~/.config/rustmotion-studio/recent.json`.
fn recent_file_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("RUSTMOTION_RECENT_FILE") {
        if !path.trim().is_empty() {
            return Some(PathBuf::from(path));
        }
    }
    if let Ok(config) = std::env::var("XDG_CONFIG_HOME") {
        if !config.trim().is_empty() {
            return Some(PathBuf::from(config).join("rustmotion-studio/recent.json"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|home| !home.trim().is_empty())
        .map(|home| PathBuf::from(home).join(".config/rustmotion-studio/recent.json"))
}

fn list_recent_from(file: &Path) -> Vec<RecentProject> {
    let mut recent: Vec<RecentProject> = std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    recent.truncate(RECENT_CAP);
    for entry in &mut recent {
        entry.exists = Path::new(&entry.path).exists();
    }
    recent
}

fn record_recent_to(file: &Path, path: &Path, name: &str) {
    let stored = std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string();
    let mut recent = list_recent_from(file);
    recent.retain(|entry| entry.path != stored);
    recent.insert(
        0,
        RecentProject {
            path: stored,
            name: name.to_string(),
            last_opened_unix: unix_now(),
            exists: true,
        },
    );
    recent.truncate(RECENT_CAP);
    if let Some(parent) = file.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    if let Ok(text) = serde_json::to_string_pretty(&recent) {
        let _ = std::fs::write(file, text);
    }
}

/// Recent projects, newest first (max 12). A missing or corrupt
/// store yields an empty list, never an error.
pub fn list_recent() -> Vec<RecentProject> {
    recent_file_path()
        .map(|file| list_recent_from(&file))
        .unwrap_or_default()
}

/// Record a project in the recent list (deduplicated by path,
/// newest first, capped at 12). Best-effort: all errors are
/// ignored, this must never block opening a project.
pub fn record_recent(path: &Path, name: &str) {
    if let Some(file) = recent_file_path() {
        record_recent_to(&file, path, name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn examples_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../projects/examples")
    }

    fn open_fox() -> EditorSession {
        EditorSession::open(&examples_root().join("fox-dialogue"))
            .expect("fox-dialogue example opens")
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rustmotion-bridge-test-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn open_fox_dialogue_reports_valid() {
        let session = open_fox();
        let state = session.state();
        assert_eq!(state.project.name, "fox-dialogue");
        assert!(state.validation.valid, "{:?}", state.validation.errors);
        assert_eq!(state.validation.dialogue_lines, 4);
        assert_eq!(state.validation.actions, 4);
        assert!(!state.dirty);
        assert!(!state.can_undo);
    }

    #[test]
    fn edit_save_reopen_roundtrip_preserves_everything_else() {
        let mut session = open_fox();
        let before = session.project().clone();
        session
            .apply(&Edit::MoveDialogue {
                index: 0,
                start_frame: 30,
            })
            .expect("move dialogue");
        session
            .apply(&Edit::EditDialogue {
                index: 1,
                text: "ক্ষমা করো, দেরি হয়ে গেল।".into(),
                language: "bn".into(),
                emotion: Some("apologetic".into()),
            })
            .expect("edit dialogue text");
        session
            .apply(&Edit::TrimAction {
                index: 3,
                start_frame: 280,
                duration_frames: 70,
            })
            .expect("trim action");
        assert!(session.is_dirty());

        let dir = temp_dir("roundtrip");
        session.save_as(&dir).expect("save as");
        assert!(!session.is_dirty());

        let reopened = EditorSession::open(&dir).expect("reopen saved project");
        let after = reopened.project();
        // Edits landed.
        assert_eq!(after.dialogue[0].start_frame, 30);
        // Karaoke words shifted with the line (+6 frames).
        assert_eq!(after.dialogue[0].words[0].start_frame, 30);
        assert_eq!(after.dialogue[1].text, "ক্ষমা করো, দেরি হয়ে গেল।");
        assert_eq!(after.actions[3].duration_frames, 70);
        // Everything else preserved.
        assert_eq!(after.characters, before.characters);
        assert_eq!(after.objects, before.objects);
        assert_eq!(after.audio_clips, before.audio_clips);
        assert_eq!(after.layers, before.layers);
        assert_eq!(after.camera_track, before.camera_track);
        assert_eq!(after.subtitle_style, before.subtitle_style);
        assert_eq!(after.dialogue[2], before.dialogue[2]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn undo_redo_walk_the_history() {
        let mut session = open_fox();
        let original_start = session.project().dialogue[0].start_frame;
        session
            .apply(&Edit::MoveDialogue {
                index: 0,
                start_frame: original_start + 12,
            })
            .expect("move");
        assert!(session.state().can_undo);
        session.undo().expect("undo");
        assert_eq!(session.project().dialogue[0].start_frame, original_start);
        assert!(session.state().can_redo);
        session.redo().expect("redo");
        assert_eq!(
            session.project().dialogue[0].start_frame,
            original_start + 12
        );
        session.undo().expect("undo again");
        assert!(session.undo().is_err(), "history exhausted");
    }

    #[test]
    fn invalid_edits_are_rejected_without_touching_the_model() {
        let mut session = open_fox();
        let before = session.project().clone();
        // Overlap Walk into Survey beyond its blend: validation rejects.
        assert!(session
            .apply(&Edit::MoveAction {
                index: 1,
                start_frame: 5,
            })
            .is_err());
        // Empty dialogue text rejected.
        assert!(session
            .apply(&Edit::EditDialogue {
                index: 0,
                text: String::new(),
                language: "bn".into(),
                emotion: None,
            })
            .is_err());
        // Out-of-range index rejected.
        assert!(session.apply(&Edit::DeleteAction { index: 99 }).is_err());
        assert_eq!(session.project(), &before);
        assert!(!session.is_dirty());
    }

    #[test]
    fn split_duplicate_delete_actions() {
        let mut session = open_fox();
        // Walk action is 35..200; split at 100.
        session
            .apply(&Edit::SplitAction {
                index: 1,
                at_frame: 100,
            })
            .expect("split walk");
        assert_eq!(session.project().actions.len(), 5);
        assert_eq!(session.project().actions[1].duration_frames, 65);
        assert_eq!(session.project().actions[2].start_frame, 100);
        assert_eq!(session.project().actions[2].duration_frames, 100);
        session
            .apply(&Edit::DeleteAction { index: 2 })
            .expect("delete split half");
        assert_eq!(session.project().actions.len(), 4);
        // Split outside the clip is an error.
        assert!(session
            .apply(&Edit::SplitAction {
                index: 0,
                at_frame: 300,
            })
            .is_err());
    }

    #[test]
    fn create_scaffold_opens_and_validates() {
        let dir = temp_dir("create").join("my-film");
        let session = EditorSession::create(&dir, "my-film").expect("create");
        assert_eq!(session.project().name, "my-film");
        assert!(session.state().validation.valid);
        assert!(EditorSession::create(&dir, "again").is_err());
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn list_examples_finds_the_twelve_projects() {
        let examples = list_examples(&examples_root()).expect("list examples");
        let names: Vec<&str> = examples.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "animation-showcase",
                "character-showcase",
                "character-walk",
                "fox-dialogue",
                "material-studio",
                "render-quality-showcase",
                "rig-showcase",
                "scene-graph-showcase",
                "sim-showcase",
                "spinning-cube",
                "three-scene-story",
                "web-showcase"
            ]
        );
    }

    #[test]
    fn inspect_fox_asset() {
        let report = inspect_asset(&examples_root().join("fox-dialogue/assets/Fox.glb"))
            .expect("inspect fox");
        assert_eq!(report.joints.len(), 24);
        assert!(report.clips.iter().any(|c| c.name == "Walk"));
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn edit_json_shape_matches_frontend_contract() {
        let edit: Edit =
            serde_json::from_str(r#"{"type":"moveDialogue","index":0,"start_frame":30}"#)
                .expect("frontend edit JSON parses");
        assert!(matches!(
            edit,
            Edit::MoveDialogue {
                index: 0,
                start_frame: 30
            }
        ));
    }

    #[test]
    fn scene_edits_undo_redo_and_uid_addressing() {
        let mut session = EditorSession::open(&examples_root().join("three-scene-story"))
            .expect("three-scene example opens");
        let state = session.state();
        assert!(state.validation.valid, "{:?}", state.validation.errors);
        assert_eq!(state.validation.scenes, 3);
        assert_eq!(state.project.duration_frames, 330);
        assert_eq!(state.project.scenes.len(), 3);

        // Rename + resize scene 2; total recomputes (330 + 30).
        session
            .apply(&Edit::RenameScene {
                index: 1,
                name: "Deep Forest".into(),
            })
            .expect("rename scene");
        session
            .apply(&Edit::SetSceneDuration {
                index: 1,
                duration_frames: 150,
            })
            .expect("resize scene");
        assert_eq!(session.project().duration_frames, 360);

        // InScene edit: move scene 3's dialogue (scene-local index).
        session
            .apply(&Edit::InScene {
                scene: 2,
                edit: Box::new(Edit::MoveDialogue {
                    index: 0,
                    start_frame: 40,
                }),
            })
            .expect("in-scene dialogue move");
        assert_eq!(session.project().scenes[2].dialogue[0].start_frame, 40);
        assert_eq!(session.project().scenes[0].dialogue[0].start_frame, 18);

        // ByUid edit: stale inner index is rewritten from the uid.
        let uid = session.project().scenes[1].dialogue[1].uid.clone();
        assert!(!uid.is_empty());
        session
            .apply(&Edit::ByUid {
                uid,
                edit: Box::new(Edit::MoveDialogue {
                    index: 99,
                    start_frame: 66,
                }),
            })
            .expect("by-uid dialogue move");
        assert_eq!(session.project().scenes[1].dialogue[1].start_frame, 66);
        assert!(session
            .apply(&Edit::ByUid {
                uid: "rm-nope".into(),
                edit: Box::new(Edit::MoveDialogue {
                    index: 0,
                    start_frame: 0,
                }),
            })
            .is_err());

        // Add, duplicate, reorder, remove scenes.
        session
            .apply(&Edit::AddScene {
                id: "epilogue".into(),
                duration_frames: 60,
            })
            .expect("add scene");
        assert_eq!(session.project().scenes.len(), 4);
        assert_eq!(session.project().duration_frames, 420);
        session
            .apply(&Edit::DuplicateScene { index: 0 })
            .expect("duplicate scene");
        assert_eq!(session.project().scenes.len(), 5);
        let uids = session.project().all_uids();
        let unique: std::collections::HashSet<_> = uids.iter().collect();
        assert_eq!(uids.len(), unique.len(), "duplicate scene uids fresh");
        session
            .apply(&Edit::ReorderScene { from: 4, to: 0 })
            .expect("reorder scene");
        assert_eq!(session.project().scenes[0].id, "epilogue");
        session
            .apply(&Edit::RemoveScene { index: 0 })
            .expect("remove scene");
        assert_eq!(session.project().scenes.len(), 4);
        session.project().validate().expect("still valid");

        // Undo walks back across scene edits; redo replays.
        session.undo().expect("undo remove");
        assert_eq!(session.project().scenes.len(), 5);
        session.undo().expect("undo reorder");
        assert_eq!(session.project().scenes[4].id, "epilogue");
        session.redo().expect("redo reorder");
        assert_eq!(session.project().scenes[0].id, "epilogue");

        // Sequence transition set/clear recomputes the total.
        let before = session.project().duration_frames;
        session
            .apply(&Edit::SetSequenceTransition {
                after_scene: 0,
                kind: None,
                duration_frames: 0,
                direction: rm_core::SlideDirection::Left,
            })
            .expect("clear transition");
        assert!(session.project().duration_frames >= before);
        session.project().validate().expect("valid after clear");
    }

    #[test]
    fn scene_edit_on_single_scene_migrates_and_last_scene_refused() {
        let mut session = open_fox();
        assert!(!session.project().is_multi_scene());
        session
            .apply(&Edit::AddScene {
                id: "second".into(),
                duration_frames: 90,
            })
            .expect("add scene migrates v3");
        assert!(session.project().is_multi_scene());
        assert_eq!(session.project().format_version, 4);
        assert_eq!(session.project().scenes.len(), 2);
        assert_eq!(session.project().scenes[0].dialogue.len(), 4);
        assert_eq!(session.project().duration_frames, 450);
        session
            .apply(&Edit::RemoveScene { index: 1 })
            .expect("remove second");
        assert!(session.apply(&Edit::RemoveScene { index: 0 }).is_err());
        // Edit JSON shapes for the new variants (frontend contract).
        let edit: Edit = serde_json::from_str(
            r#"{"type":"inScene","scene":1,"edit":{"type":"moveDialogue","index":0,"start_frame":5}}"#,
        )
        .expect("inScene JSON parses");
        assert!(matches!(edit, Edit::InScene { scene: 1, .. }));
        let edit: Edit = serde_json::from_str(r#"{"type":"reorderScene","from":2,"to":0}"#)
            .expect("reorderScene JSON parses");
        assert!(matches!(edit, Edit::ReorderScene { from: 2, to: 0 }));
    }

    #[test]
    fn material_and_look_edits_apply_undo_and_reject_invalid() {
        use rm_core::{BloomSettings, Fog, RenderProfile, ToneMapping};
        let dir = temp_dir("material-look").join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create scaffold");
        let material_edit = Edit::SetObjectMaterial {
            id: "cube".into(),
            metallic: 0.9,
            roughness: 0.25,
            emissive: Color::new(0.1, 0.2, 0.3, 1.0),
            alpha_mode: MaterialAlphaMode::Blend,
            alpha_cutoff: 0.4,
            double_sided: true,
            cast_shadow: false,
            receive_shadow: true,
        };
        session.apply(&material_edit).expect("material edit");
        let cube = &session.project().objects[1];
        assert_eq!(cube.id, "cube");
        assert_eq!(cube.material.metallic, 0.9);
        assert_eq!(cube.material.roughness, 0.25);
        assert_eq!(cube.material.emissive, Color::new(0.1, 0.2, 0.3, 1.0));
        assert_eq!(cube.material.alpha_mode, MaterialAlphaMode::Blend);
        assert_eq!(cube.material.alpha_cutoff, 0.4);
        assert!(cube.material.double_sided);
        assert!(!cube.material.cast_shadow);
        assert!(cube.material.receive_shadow);
        // Base color is not part of this edit and survives.
        assert_eq!(cube.material.base_color, Color::new(0.85, 0.30, 0.05, 1.0));

        let look = LookSettings {
            pbr_enabled: true,
            tone_mapping: ToneMapping::Aces,
            exposure: 1.4,
            saturation: 1.2,
            contrast: 1.1,
            vignette: 0.35,
            bloom: BloomSettings {
                enabled: true,
                threshold: 0.7,
                intensity: 0.9,
                radius: 4.0,
                ..BloomSettings::default()
            },
            fog: Some(Fog::default()),
            render_profile: RenderProfile::Film,
            ..LookSettings::default()
        };
        session
            .apply(&Edit::SetLook { look: look.clone() })
            .expect("look edit");
        assert_eq!(session.project().look, look);

        // Undo walks both edits back; redo replays the material.
        session.undo().expect("undo look");
        assert_eq!(session.project().look, LookSettings::default());
        session.undo().expect("undo material");
        assert_eq!(session.project().objects[1].material.metallic, 0.0);
        assert_eq!(
            session.project().objects[1].material.alpha_mode,
            MaterialAlphaMode::Opaque
        );
        session.redo().expect("redo material");
        assert_eq!(session.project().objects[1].material.metallic, 0.9);

        // Invalid values are rejected by Project::validate and
        // leave the model untouched.
        let before = session.project().clone();
        let mut bad_material = material_edit.clone();
        if let Edit::SetObjectMaterial { metallic, .. } = &mut bad_material {
            *metallic = 1.5;
        }
        assert!(session.apply(&bad_material).is_err(), "metallic > 1");
        assert!(session
            .apply(&Edit::SetObjectMaterial {
                id: "nope".into(),
                metallic: 0.0,
                roughness: 0.5,
                emissive: Color::new(0.0, 0.0, 0.0, 1.0),
                alpha_mode: MaterialAlphaMode::Opaque,
                alpha_cutoff: 0.5,
                double_sided: false,
                cast_shadow: true,
                receive_shadow: true,
            })
            .is_err());
        for bad_look in [
            LookSettings {
                exposure: 0.0,
                ..LookSettings::default()
            },
            LookSettings {
                vignette: 1.5,
                ..LookSettings::default()
            },
            LookSettings {
                fog: Some(Fog {
                    near: 10.0,
                    far: 5.0,
                    ..Fog::default()
                }),
                ..LookSettings::default()
            },
        ] {
            assert!(session.apply(&Edit::SetLook { look: bad_look }).is_err());
        }
        assert_eq!(session.project(), &before);

        // Frontend JSON shapes for the new variants.
        let edit: Edit = serde_json::from_str(
            r#"{"type":"setObjectMaterial","id":"cube","metallic":0.9,"roughness":0.25,"emissive":{"r":0.1,"g":0.2,"b":0.3,"a":1.0},"alpha_mode":"Blend","alpha_cutoff":0.4,"double_sided":true,"cast_shadow":false,"receive_shadow":true}"#,
        )
        .expect("setObjectMaterial JSON parses");
        assert!(matches!(edit, Edit::SetObjectMaterial { .. }));
        let edit: Edit = serde_json::from_str(
            r#"{"type":"setLook","look":{"pbr_enabled":true,"tone_mapping":"Aces","exposure":1.4,"saturation":1.0,"contrast":1.0,"lift":{"x":0.0,"y":0.0,"z":0.0},"gamma":{"x":1.0,"y":1.0,"z":1.0},"gain":{"x":1.0,"y":1.0,"z":1.0},"bloom":{"enabled":true,"threshold":0.8,"intensity":0.6,"radius":3.0},"vignette":0.2,"fog":null,"render_profile":"Film"}}"#,
        )
        .expect("setLook JSON parses");
        assert!(matches!(edit, Edit::SetLook { .. }));
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn look_and_material_edits_target_scenes() {
        let mut session = EditorSession::open(&examples_root().join("three-scene-story"))
            .expect("three-scene example opens");
        // Bare SetLook on a multi-scene project is rejected, not a
        // silent write to the ignored top-level look.
        assert!(session
            .apply(&Edit::SetLook {
                look: LookSettings::default()
            })
            .is_err());
        // InScene sets only that scene's look.
        let look = LookSettings {
            pbr_enabled: true,
            exposure: 1.25,
            ..LookSettings::default()
        };
        session
            .apply(&Edit::InScene {
                scene: 1,
                edit: Box::new(Edit::SetLook { look: look.clone() }),
            })
            .expect("in-scene look edit");
        assert_eq!(session.project().scenes[1].look, look);
        assert_eq!(session.project().scenes[0].look, LookSettings::default());
        session.undo().expect("undo in-scene look");
        assert_eq!(session.project().scenes[1].look, LookSettings::default());

        // ByUid material edit lands on the addressed object.
        let (scene_index, uid) = session
            .project()
            .scenes
            .iter()
            .enumerate()
            .find_map(|(i, scene)| scene.objects.first().map(|object| (i, object.uid.clone())))
            .expect("some scene has an object");
        assert!(!uid.is_empty());
        session
            .apply(&Edit::ByUid {
                uid,
                edit: Box::new(Edit::SetObjectMaterial {
                    id: "stale".into(),
                    metallic: 0.5,
                    roughness: 0.5,
                    emissive: Color::new(0.0, 0.0, 0.0, 1.0),
                    alpha_mode: MaterialAlphaMode::Mask,
                    alpha_cutoff: 0.5,
                    double_sided: false,
                    cast_shadow: true,
                    receive_shadow: true,
                }),
            })
            .expect("by-uid material edit");
        assert_eq!(
            session.project().scenes[scene_index].objects[0]
                .material
                .metallic,
            0.5
        );
    }

    #[test]
    fn marker_region_edits_validation_and_undo() {
        let dir = temp_dir("markers").join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        // Scaffold is 60 frames.
        session
            .apply(&Edit::AddMarker {
                name: "Intro".into(),
                frame: 0,
                color: Color::new(1.0, 0.2, 0.2, 1.0),
            })
            .expect("add marker");
        session
            .apply(&Edit::AddRegion {
                name: "Act 1".into(),
                start_frame: 0,
                end_frame: 60,
                color: Color::default(),
            })
            .expect("add region");
        assert_eq!(session.project().markers.len(), 1);
        assert!(!session.project().markers[0].uid.is_empty());
        assert!(!session.project().regions[0].uid.is_empty());
        let marker_uid = session.project().markers[0].uid.clone();
        session
            .apply(&Edit::UpdateMarker {
                index: 0,
                name: "Cold open".into(),
                frame: 10,
                color: Color::default(),
            })
            .expect("update marker");
        assert_eq!(session.project().markers[0].name, "Cold open");
        assert_eq!(session.project().markers[0].uid, marker_uid, "uid stable");
        session
            .apply(&Edit::UpdateRegion {
                index: 0,
                name: "Act One".into(),
                start_frame: 5,
                end_frame: 55,
                color: Color::default(),
            })
            .expect("update region");
        // Invalid edits rejected, model untouched.
        let before = session.project().clone();
        for edit in [
            Edit::AddMarker {
                name: "End".into(),
                frame: 60,
                color: Color::default(),
            },
            Edit::AddMarker {
                name: " ".into(),
                frame: 1,
                color: Color::default(),
            },
            Edit::AddRegion {
                name: "Too far".into(),
                start_frame: 0,
                end_frame: 61,
                color: Color::default(),
            },
            Edit::AddRegion {
                name: "Empty".into(),
                start_frame: 10,
                end_frame: 10,
                color: Color::default(),
            },
            Edit::DeleteMarker { index: 9 },
            Edit::DeleteRegion { index: 9 },
        ] {
            assert!(session.apply(&edit).is_err(), "{edit:?} should reject");
        }
        assert_eq!(session.project(), &before);
        // ByUid update resolves the marker.
        session
            .apply(&Edit::ByUid {
                uid: marker_uid,
                edit: Box::new(Edit::UpdateMarker {
                    index: 99,
                    name: "Opening".into(),
                    frame: 12,
                    color: Color::default(),
                }),
            })
            .expect("by-uid marker update");
        assert_eq!(session.project().markers[0].frame, 12);
        session
            .apply(&Edit::DeleteRegion { index: 0 })
            .expect("delete region");
        assert!(session.project().regions.is_empty());
        session.undo().expect("undo delete region");
        assert_eq!(session.project().regions.len(), 1);
        session
            .apply(&Edit::DeleteMarker { index: 0 })
            .expect("delete marker");
        assert!(session.project().markers.is_empty());
        session.undo().expect("undo delete marker");
        assert_eq!(session.project().markers.len(), 1);
        // Frontend JSON shapes.
        let edit: Edit = serde_json::from_str(
            r#"{"type":"addMarker","name":"Intro","frame":0,"color":{"r":1.0,"g":0.2,"b":0.2,"a":1.0}}"#,
        )
        .expect("addMarker JSON parses");
        assert!(matches!(edit, Edit::AddMarker { frame: 0, .. }));
        let edit: Edit = serde_json::from_str(
            r#"{"type":"addRegion","name":"Act 1","start_frame":0,"end_frame":60,"color":{"r":0.8,"g":0.8,"b":0.8,"a":1.0}}"#,
        )
        .expect("addRegion JSON parses");
        assert!(matches!(edit, Edit::AddRegion { end_frame: 60, .. }));
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn set_lights_single_scene_and_multi_scene_rules() {
        use rm_core::{
            AmbientLight, DirectionalLight, HemisphereLight, Lights, PointLight, SpotLight, Vec3,
        };
        let lights = Lights {
            directional: Some(DirectionalLight {
                direction: Vec3::new(0.0, 1.0, 0.5),
                color: Color::default(),
                intensity: 1.2,
                cast_shadow: true,
                shadow_bias: 0.001,
                shadow_extent: 10.0,
                ..DirectionalLight::default()
            }),
            ambient: AmbientLight {
                color: Color::default(),
                intensity: 0.3,
                ..AmbientLight::default()
            },
            point: vec![PointLight {
                uid: String::new(),
                id: "lamp".into(),
                position: Vec3::new(1.0, 2.0, 0.0),
                color: Color::default(),
                intensity: 5.0,
                range: 6.0,
                ..PointLight::default()
            }],
            spot: vec![SpotLight {
                uid: String::new(),
                id: "key".into(),
                position: Vec3::new(0.0, 3.0, 2.0),
                direction: Vec3::new(0.0, -1.0, 0.0),
                color: Color::default(),
                intensity: 8.0,
                range: 0.0,
                inner_cone_degrees: 15.0,
                outer_cone_degrees: 30.0,
                ..SpotLight::default()
            }],
            hemisphere: Some(HemisphereLight {
                sky_color: Color::default(),
                ground_color: Color::default(),
                intensity: 0.4,
                ..HemisphereLight::default()
            }),
            ..Lights::default()
        };
        let dir = temp_dir("lights").join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        session
            .apply(&Edit::SetLights {
                lights: lights.clone(),
            })
            .expect("set lights");
        assert_eq!(session.project().lights.point.len(), 1);
        assert!(!session.project().lights.point[0].uid.is_empty());
        assert!(!session.project().lights.spot[0].uid.is_empty());
        assert!(session.project().lights.hemisphere.is_some());
        session.undo().expect("undo lights");
        assert!(session.project().lights.point.is_empty());
        // Invalid lights rejected by validation.
        let mut bad = lights.clone();
        bad.point[0].intensity = -1.0;
        assert!(session.apply(&Edit::SetLights { lights: bad }).is_err());

        // Multi-scene: bare rejected, InScene targets one scene.
        let mut multi = EditorSession::open(&examples_root().join("three-scene-story"))
            .expect("three-scene opens");
        assert!(multi
            .apply(&Edit::SetLights {
                lights: lights.clone()
            })
            .is_err());
        multi
            .apply(&Edit::InScene {
                scene: 1,
                edit: Box::new(Edit::SetLights {
                    lights: lights.clone(),
                }),
            })
            .expect("in-scene lights");
        assert_eq!(multi.project().scenes[1].lights.point.len(), 1);
        assert!(multi.project().scenes[0].lights.point.is_empty());
        multi.undo().expect("undo in-scene lights");
        assert!(multi.project().scenes[1].lights.point.is_empty());
        // Frontend JSON shape.
        let edit: Edit =
            serde_json::from_str(r#"{"type":"setLights","lights":{"ambient":{"intensity":0.3}}}"#)
                .expect("setLights JSON parses");
        assert!(matches!(edit, Edit::SetLights { .. }));
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn set_track_keys_create_replace_delete_and_reject() {
        use rm_animation::{Easing, LoopMode};
        use rm_core::{AnimatedProperty, Vec3, Vec3Keyframe};
        let key = |time: f64, x: f32| Vec3Keyframe {
            time,
            value: Vec3::new(x, 0.0, 0.0),
            easing: Easing::Linear,
        };
        let dir = temp_dir("tracks").join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        // Scaffold has one RotationEulerDeg track for cube.
        assert_eq!(session.project().tracks.len(), 1);
        session
            .apply(&Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(0.0, 0.0), key(1.0, 2.0)],
                loop_mode: LoopMode::PingPong,
            })
            .expect("create position track");
        assert_eq!(session.project().tracks.len(), 2);
        let track_uid = session.project().tracks[1].uid.clone();
        assert!(!track_uid.is_empty());
        // Replace keeps the uid.
        session
            .apply(&Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(0.0, 1.0), key(0.5, 3.0), key(2.0, 1.0)],
                loop_mode: LoopMode::Once,
            })
            .expect("replace track keys");
        assert_eq!(session.project().tracks.len(), 2);
        assert_eq!(session.project().tracks[1].keys.len(), 3);
        assert_eq!(session.project().tracks[1].uid, track_uid);
        // Invalid: unknown target, unsorted, duplicate time,
        // negative time, bezier x out of [0, 1].
        let before = session.project().clone();
        for edit in [
            Edit::SetTrackKeys {
                target: "ghost".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(0.0, 0.0)],
                loop_mode: LoopMode::Once,
            },
            Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(1.0, 0.0), key(0.0, 1.0)],
                loop_mode: LoopMode::Once,
            },
            Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(0.5, 0.0), key(0.5, 1.0)],
                loop_mode: LoopMode::Once,
            },
            Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![key(-1.0, 0.0)],
                loop_mode: LoopMode::Once,
            },
            Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: vec![Vec3Keyframe {
                    time: 0.0,
                    value: Vec3::ZERO,
                    easing: Easing::Bezier {
                        x1: 1.5,
                        y1: 0.0,
                        x2: 0.5,
                        y2: 1.0,
                    },
                }],
                loop_mode: LoopMode::Once,
            },
        ] {
            assert!(session.apply(&edit).is_err(), "{edit:?} should reject");
        }
        assert_eq!(session.project(), &before);
        // ByUid replaces the addressed track (target/property
        // rewritten from the uid).
        session
            .apply(&Edit::ByUid {
                uid: track_uid,
                edit: Box::new(Edit::SetTrackKeys {
                    target: "stale".into(),
                    property: AnimatedProperty::Scale,
                    keys: vec![key(0.0, 5.0)],
                    loop_mode: LoopMode::Loop,
                }),
            })
            .expect("by-uid track keys");
        assert_eq!(session.project().tracks[1].keys.len(), 1);
        assert_eq!(
            session.project().tracks[1].property,
            AnimatedProperty::Position
        );
        // Empty keys delete the track; undo restores it.
        session
            .apply(&Edit::SetTrackKeys {
                target: "cube".into(),
                property: AnimatedProperty::Position,
                keys: Vec::new(),
                loop_mode: LoopMode::Once,
            })
            .expect("delete track via empty keys");
        assert_eq!(session.project().tracks.len(), 1);
        session.undo().expect("undo track delete");
        assert_eq!(session.project().tracks.len(), 2);
        // InScene works on a multi-scene project.
        let mut multi = EditorSession::open(&examples_root().join("three-scene-story"))
            .expect("three-scene opens");
        multi
            .apply(&Edit::InScene {
                scene: 0,
                edit: Box::new(Edit::SetTrackKeys {
                    target: "tree-left".into(),
                    property: AnimatedProperty::Position,
                    keys: vec![key(0.0, 0.0), key(1.0, 1.0)],
                    loop_mode: LoopMode::Once,
                }),
            })
            .expect("in-scene track keys");
        assert!(multi.project().scenes[0]
            .tracks
            .iter()
            .any(|t| t.target == "tree-left"));
        // Frontend JSON shape.
        let edit: Edit = serde_json::from_str(
            r#"{"type":"setTrackKeys","target":"cube","property":"Position","keys":[{"time":0.0,"value":{"x":0.0,"y":0.0,"z":0.0},"easing":"Linear"}],"loop_mode":"Once"}"#,
        )
        .expect("setTrackKeys JSON parses");
        assert!(matches!(edit, Edit::SetTrackKeys { .. }));
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn add_character_audio_image_layer_and_duplicates() {
        let dir = temp_dir("add-entities").join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        session
            .apply(&Edit::AddCharacter {
                id: "hero".into(),
                asset: "assets/Hero.glb".into(),
            })
            .expect("add character");
        session
            .apply(&Edit::AddAudio {
                id: "music".into(),
                file: "audio/music.wav".into(),
                start_frame: 5,
            })
            .expect("add audio");
        session
            .apply(&Edit::AddImageLayer {
                id: "logo".into(),
                asset: "assets/logo.png".into(),
                start_frame: 0,
                duration_frames: 30,
            })
            .expect("add image layer");
        let project = session.project();
        assert_eq!(project.characters.len(), 1);
        assert_eq!(project.audio_clips[0].start_frame, 5);
        assert_eq!(project.layers.len(), 1);
        assert!(matches!(
            project.layers[0].kind,
            rm_core::LayerKind::Image { .. }
        ));
        // Inventory entries ensured with kinds.
        let kinds: Vec<(&str, &str)> = project
            .assets
            .iter()
            .map(|a| (a.path.as_str(), a.kind.as_str()))
            .collect();
        assert!(kinds.contains(&("assets/Hero.glb", "model")), "{kinds:?}");
        assert!(kinds.contains(&("audio/music.wav", "audio")), "{kinds:?}");
        assert!(kinds.contains(&("assets/logo.png", "image")), "{kinds:?}");
        // Duplicate ids rejected (including character vs object).
        for edit in [
            Edit::AddCharacter {
                id: "hero".into(),
                asset: "assets/Other.glb".into(),
            },
            Edit::AddCharacter {
                id: "cube".into(),
                asset: "assets/Other.glb".into(),
            },
            Edit::AddAudio {
                id: "music".into(),
                file: "audio/other.wav".into(),
                start_frame: 0,
            },
            Edit::AddImageLayer {
                id: "logo".into(),
                asset: "assets/other.png".into(),
                start_frame: 0,
                duration_frames: 10,
            },
            Edit::AddAudio {
                id: "late".into(),
                file: "audio/late.wav".into(),
                start_frame: 60,
            },
            Edit::AddImageLayer {
                id: "zero".into(),
                asset: "assets/zero.png".into(),
                start_frame: 0,
                duration_frames: 0,
            },
        ] {
            assert!(session.apply(&edit).is_err(), "{edit:?} should reject");
        }
        session.undo().expect("undo image layer");
        assert!(session.project().layers.is_empty());

        // Adding to a v3 project bumps it to v4 (inventory).
        let mut fox = open_fox();
        assert_eq!(fox.project().format_version, 3);
        fox.apply(&Edit::AddAudio {
            id: "sting".into(),
            file: "audio/sting.wav".into(),
            start_frame: 0,
        })
        .expect("add audio to v3 project");
        assert_eq!(fox.project().format_version, 4);
        assert!(fox
            .project()
            .assets
            .iter()
            .any(|a| a.path == "audio/sting.wav"));
        fox.project().validate().expect("bumped project validates");
        // Frontend JSON shapes.
        for json in [
            r#"{"type":"addCharacter","id":"hero","asset":"assets/Hero.glb"}"#,
            r#"{"type":"addAudio","id":"music","file":"audio/music.wav","start_frame":5}"#,
            r#"{"type":"addImageLayer","id":"logo","asset":"assets/logo.png","start_frame":0,"duration_frames":30}"#,
        ] {
            serde_json::from_str::<Edit>(json).expect("edit JSON parses");
        }
        let _ = std::fs::remove_dir_all(dir.parent().expect("parent"));
    }

    #[test]
    fn list_assets_reports_ok_missing_modified_unhashed() {
        let root = temp_dir("asset-status");
        let dir = root.join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        // Imported + hashed -> ok, then tampered -> modified.
        let source = root.join("hero.png");
        std::fs::write(&source, b"png-bytes").expect("write source");
        let outcome = session.import_asset(&source).expect("import");
        assert_eq!(outcome.asset.path, "assets/hero.png");
        assert_eq!(outcome.asset.status, "ok");
        assert_eq!(outcome.asset.kind, "image");
        assert!(outcome.asset.sha256.is_some());
        assert_eq!(outcome.asset.sha256, outcome.asset.expected_sha256);
        std::fs::write(dir.join("assets/hero.png"), b"tampered").expect("tamper");
        // Referenced + inventoried but absent -> missing.
        session
            .apply(&Edit::AddAudio {
                id: "gone".into(),
                file: "audio/gone.wav".into(),
                start_frame: 0,
            })
            .expect("add missing audio");
        // Present but unhashed -> unhashed.
        std::fs::create_dir_all(dir.join("assets")).expect("assets dir");
        std::fs::write(dir.join("assets/manual.png"), b"manual").expect("write manual");
        session
            .apply(&Edit::AddImageLayer {
                id: "manual".into(),
                asset: "assets/manual.png".into(),
                start_frame: 0,
                duration_frames: 10,
            })
            .expect("add manual layer");
        let assets = session.list_assets();
        let status = |path: &str| {
            assets
                .iter()
                .find(|a| a.path == path)
                .unwrap_or_else(|| panic!("{path} listed in {assets:?}"))
                .status
                .clone()
        };
        assert_eq!(status("assets/hero.png"), "modified");
        assert_eq!(status("audio/gone.wav"), "missing");
        assert_eq!(status("assets/manual.png"), "unhashed");
        let hero = assets
            .iter()
            .find(|a| a.path == "assets/hero.png")
            .expect("hero listed");
        assert!(hero.exists);
        assert_eq!(hero.size_bytes, 8);
        assert_ne!(hero.sha256, hero.expected_sha256);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn import_collision_suffix_and_identical_reuse() {
        let root = temp_dir("import-collision");
        let dir = root.join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        let first = root.join("a/hero.png");
        std::fs::create_dir_all(first.parent().expect("parent")).expect("mkdir a");
        std::fs::write(&first, b"one").expect("write first");
        let outcome = session.import_asset(&first).expect("import first");
        assert_eq!(outcome.asset.path, "assets/hero.png");
        // Identical content, same name: reused, no suffix, one
        // inventory entry.
        let outcome = session.import_asset(&first).expect("re-import identical");
        assert_eq!(outcome.asset.path, "assets/hero.png");
        assert_eq!(
            session
                .project()
                .assets
                .iter()
                .filter(|a| a.path == "assets/hero.png")
                .count(),
            1
        );
        // Same name, different content: suffixed.
        let second = root.join("b/hero.png");
        std::fs::create_dir_all(second.parent().expect("parent")).expect("mkdir b");
        std::fs::write(&second, b"two").expect("write second");
        let outcome = session.import_asset(&second).expect("import collision");
        assert_eq!(outcome.asset.path, "assets/hero-2.png");
        assert_eq!(outcome.asset.status, "ok");
        assert_eq!(
            std::fs::read(dir.join("assets/hero.png")).expect("read original"),
            b"one"
        );
        // Undo removes the inventory change; the copied file stays
        // (documented behavior).
        session.undo().expect("undo import");
        assert!(!session
            .project()
            .assets
            .iter()
            .any(|a| a.path == "assets/hero-2.png"));
        assert!(dir.join("assets/hero-2.png").is_file());
        // Importing a missing source is an error.
        assert!(session.import_asset(&root.join("nope.png")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn relink_rewrites_references_and_inventory() {
        let root = temp_dir("relink");
        let dir = root.join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        session
            .apply(&Edit::AddAudio {
                id: "music".into(),
                file: "audio/music.wav".into(),
                start_frame: 0,
            })
            .expect("add audio");
        session
            .apply(&Edit::AddCharacter {
                id: "hero".into(),
                asset: "assets/Gone.glb".into(),
            })
            .expect("add character");
        let song = root.join("song.wav");
        std::fs::write(&song, b"wav-bytes").expect("write song");
        let outcome = session
            .relink_asset("audio/music.wav", &song)
            .expect("relink audio");
        assert_eq!(outcome.asset.path, "assets/song.wav");
        assert_eq!(outcome.asset.status, "ok");
        assert_eq!(session.project().audio_clips[0].file, "assets/song.wav");
        assert!(session
            .project()
            .assets
            .iter()
            .any(|a| a.path == "assets/song.wav" && a.sha256.is_some()));
        assert!(!session
            .project()
            .assets
            .iter()
            .any(|a| a.path == "audio/music.wav"));
        // Undo restores the old reference.
        session.undo().expect("undo relink");
        assert_eq!(session.project().audio_clips[0].file, "audio/music.wav");
        session.redo().expect("redo relink");
        // Character relink.
        let model = root.join("Hero.glb");
        std::fs::write(&model, b"glb-bytes").expect("write model");
        session
            .relink_asset("assets/Gone.glb", &model)
            .expect("relink character");
        assert_eq!(session.project().characters[0].asset, "assets/Hero.glb");
        // Unknown asset path is an error.
        assert!(session.relink_asset("audio/unknown.wav", &song).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn autosave_recovery_detect_restore_discard_and_save_clears() {
        let root = temp_dir("autosave");
        let dir = root.join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        assert!(session.state().recovery.is_none());
        session
            .apply(&Edit::AddMarker {
                name: "Beat".into(),
                frame: 10,
                color: Color::default(),
            })
            .expect("add marker");
        // Ensure the autosave mtime is strictly newer than the
        // project file even on coarse-timestamp filesystems.
        std::thread::sleep(std::time::Duration::from_millis(10));
        let autosave = session.write_autosave().expect("write autosave");
        assert!(Path::new(&autosave).is_file());
        assert!(dir.join(AUTOSAVE_META_NAME).is_file());
        let recovery = session.state().recovery.expect("recovery detected");
        assert_eq!(recovery.project_name, "film");
        assert!(recovery.saved_at_unix > 0);
        // Discard removes the files and the recovery offer.
        let state = session.discard_recovery().expect("discard");
        assert!(state.recovery.is_none());
        assert!(!dir.join(AUTOSAVE_FILE_NAME).exists());
        // Reopen flow: autosave survives, saved file does not have
        // the marker, recovery is offered on open.
        std::thread::sleep(std::time::Duration::from_millis(10));
        session.write_autosave().expect("write autosave again");
        drop(session);
        let mut reopened = EditorSession::open(&dir).expect("reopen");
        assert!(reopened.project().markers.is_empty(), "not saved yet");
        assert!(reopened.state().recovery.is_some());
        let state = reopened.restore_recovery().expect("restore");
        assert_eq!(reopened.project().markers.len(), 1);
        assert!(state.dirty);
        assert!(state.recovery.is_none());
        assert!(!state.can_undo, "history cleared on restore");
        // Save clears any autosave.
        std::thread::sleep(std::time::Duration::from_millis(10));
        reopened.write_autosave().expect("autosave before save");
        assert!(dir.join(AUTOSAVE_FILE_NAME).exists());
        let state = reopened.save().expect("save");
        assert!(!state.dirty);
        assert!(state.recovery.is_none());
        assert!(!dir.join(AUTOSAVE_FILE_NAME).exists());
        assert!(!dir.join(AUTOSAVE_META_NAME).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn recent_projects_dedupe_cap_corrupt_and_env_override() {
        let root = temp_dir("recent");
        let store = root.join("recent.json");
        for i in 0..14 {
            record_recent_to(&store, &root.join(format!("proj-{i}")), &format!("P{i}"));
        }
        let recent = list_recent_from(&store);
        assert_eq!(recent.len(), RECENT_CAP);
        assert_eq!(recent[0].name, "P13", "newest first");
        // Re-recording dedupes and moves to front.
        record_recent_to(&store, &root.join("proj-5"), "P5 again");
        let recent = list_recent_from(&store);
        assert_eq!(recent.len(), RECENT_CAP);
        assert_eq!(recent[0].name, "P5 again");
        assert_eq!(
            recent.iter().filter(|r| r.name.starts_with("P5")).count(),
            1
        );
        // Exists flag reflects the filesystem.
        std::fs::create_dir_all(root.join("proj-5")).expect("mkdir proj");
        record_recent_to(&store, &root.join("proj-5"), "P5 again");
        let recent = list_recent_from(&store);
        assert!(recent[0].exists);
        assert!(!recent[1].exists);
        // Corrupt store -> empty list, never fatal.
        std::fs::write(&store, b"{not json").expect("corrupt store");
        assert!(list_recent_from(&store).is_empty());
        record_recent_to(&store, &root.join("proj-5"), "P5");
        assert_eq!(list_recent_from(&store).len(), 1);

        // Env override end-to-end (serialized: env is global).
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().expect("env lock");
        let env_store = root.join("env-recent.json");
        std::env::set_var("RUSTMOTION_RECENT_FILE", &env_store);
        record_recent(&root.join("proj-5"), "EnvProj");
        let listed = list_recent();
        std::env::remove_var("RUSTMOTION_RECENT_FILE");
        assert!(
            listed.iter().any(|r| r.name == "EnvProj"),
            "env store listed: {listed:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn save_as_copies_assets_and_missing_stay_missing() {
        let root = temp_dir("save-as-assets");
        let dir = root.join("film");
        let mut session = EditorSession::create(&dir, "film").expect("create");
        let source = root.join("logo.png");
        std::fs::write(&source, b"logo-bytes").expect("write logo");
        session.import_asset(&source).expect("import logo");
        session
            .apply(&Edit::AddImageLayer {
                id: "logo".into(),
                asset: "assets/logo.png".into(),
                start_frame: 0,
                duration_frames: 30,
            })
            .expect("add layer");
        session
            .apply(&Edit::AddAudio {
                id: "gone".into(),
                file: "audio/gone.wav".into(),
                start_frame: 0,
            })
            .expect("add missing audio");
        let dest = root.join("copy");
        session.save_as(&dest).expect("save as");
        assert_eq!(
            std::fs::read(dest.join("assets/logo.png")).expect("copied asset"),
            b"logo-bytes"
        );
        assert!(
            !dest.join("audio/gone.wav").exists(),
            "missing stays missing"
        );
        let reopened = EditorSession::open(&dest).expect("reopen copy");
        let assets = reopened.list_assets();
        let logo = assets
            .iter()
            .find(|a| a.path == "assets/logo.png")
            .expect("logo listed");
        assert_eq!(logo.status, "ok");
        let gone = assets
            .iter()
            .find(|a| a.path == "audio/gone.wav")
            .expect("gone listed");
        assert_eq!(gone.status, "missing");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Real preview render through wgpu. Ignored by default because
    /// it needs a Vulkan adapter; CI's editor job runs it with
    /// lavapipe installed (`-- --ignored`).
    #[test]
    #[ignore = "needs a Vulkan adapter; CI editor job runs it on lavapipe"]
    fn preview_frame_renders_real_png() {
        let mut session = open_fox();
        let preview = session
            .preview_frame(50, true)
            .expect("preview renders on software adapter");
        assert_eq!((preview.width, preview.height), (640, 360));
        // PNG magic, base64-encoded: iVBORw0KGgo
        assert!(preview.png_base64.starts_with("iVBORw0KGgo"));
        assert!(!preview.adapter.name.is_empty());
        assert!(session.preview_frame(10_000, true).is_err());
    }

    #[test]
    fn node_edits_group_prefab_lock_and_undo() {
        let dir = temp_dir("nodes");
        let mut session = EditorSession::create(&dir, "nodes").expect("create");
        let mesh = |name: &str| {
            let mut node = SceneNode::new(name, rm_core::NodeKind::parse("mesh").unwrap());
            node.tags = vec!["prop".into()];
            node
        };
        session
            .apply(&Edit::AddNode {
                node: Box::new(mesh("tower")),
            })
            .expect("add tower");
        session
            .apply(&Edit::AddNode {
                node: Box::new(mesh("orb")),
            })
            .expect("add orb");
        // Duplicate name refused, session untouched.
        assert!(session
            .apply(&Edit::AddNode {
                node: Box::new(mesh("orb")),
            })
            .is_err());
        assert_eq!(session.project().nodes.len(), 2);
        session
            .apply(&Edit::GroupNodes {
                uids: vec!["tower".into(), "orb".into()],
                name: "set".into(),
            })
            .expect("group");
        let set_uid = session
            .project()
            .nodes
            .iter()
            .find(|n| n.name == "set")
            .unwrap()
            .uid
            .clone();
        assert!(session
            .project()
            .nodes
            .iter()
            .filter(|n| n.name != "set")
            .all(|n| n.parent.as_deref() == Some(set_uid.as_str())));
        // Prefab + instance; deleting a referenced prefab refused.
        let mut bulb = mesh("bulb");
        bulb.parent = None;
        session
            .apply(&Edit::AddPrefab {
                prefab: PrefabDef {
                    uid: String::new(),
                    id: "lamp".into(),
                    name: String::new(),
                    nodes: vec![bulb],
                    dependencies: Vec::new(),
                    description: String::new(),
                },
            })
            .expect("add prefab");
        session
            .apply(&Edit::InstantiatePrefab {
                prefab: "lamp".into(),
                name: "lamp-1".into(),
                parent: Some("set".into()),
                transform: Transform::default(),
                overrides: Vec::new(),
            })
            .expect("instantiate");
        assert!(session
            .apply(&Edit::DeletePrefab { id: "lamp".into() })
            .is_err());
        // Lock refuses mutation; unlock re-enables.
        session
            .apply(&Edit::SetNodeFlags {
                uid: "tower".into(),
                visible: None,
                selectable: None,
                locked: Some(true),
                render_enabled: None,
            })
            .expect("lock");
        assert!(session
            .apply(&Edit::TagNode {
                uid: "tower".into(),
                tag: "x".into(),
                present: true,
            })
            .is_err());
        session
            .apply(&Edit::SetNodeFlags {
                uid: "tower".into(),
                visible: None,
                selectable: None,
                locked: Some(false),
                render_enabled: None,
            })
            .expect("unlock");
        // Ungroup + duplicate + delete cascade + undo.
        session
            .apply(&Edit::UngroupNode { uid: "set".into() })
            .expect("ungroup");
        session
            .apply(&Edit::DuplicateNode { uid: "orb".into() })
            .expect("duplicate");
        assert!(session.project().nodes.iter().any(|n| n.name == "orb copy"));
        let before = session.project().nodes.len();
        session
            .apply(&Edit::DeleteNode {
                uid: "orb copy".into(),
                cascade: true,
            })
            .expect("delete");
        assert_eq!(session.project().nodes.len(), before - 1);
        session.undo().expect("undo delete");
        assert_eq!(session.project().nodes.len(), before);
        // Validation report counts nodes/prefabs.
        let report = session.validate();
        assert_eq!(report.nodes, session.project().nodes.len());
        assert_eq!(report.prefabs, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn node_edit_inside_scene_of_multi_scene_project() {
        let dir = temp_dir("nodes-multi");
        let mut session = EditorSession::create(&dir, "multi").expect("create");
        session
            .apply(&Edit::AddScene {
                id: "second".into(),
                duration_frames: 60,
            })
            .expect("add scene");
        let node = SceneNode::new("hero", rm_core::NodeKind::parse("mesh").unwrap());
        session
            .apply(&Edit::InScene {
                scene: 1,
                edit: Box::new(Edit::AddNode {
                    node: Box::new(node),
                }),
            })
            .expect("add node in scene 1");
        assert_eq!(session.project().scenes[1].nodes.len(), 1);
        assert!(session.project().scenes[0].nodes.is_empty());
        // ByUid resolves the node across scenes.
        let uid = session.project().scenes[1].nodes[0].uid.clone();
        session
            .apply(&Edit::ByUid {
                uid,
                edit: Box::new(Edit::TagNode {
                    uid: String::new(),
                    tag: "hero".into(),
                    present: true,
                }),
            })
            .expect("by uid tag");
        assert_eq!(session.project().scenes[1].nodes[0].tags, ["hero"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wave8_summary_builtins_answer_from_open_project() {
        // Adoption Wave 8 D05 live path: summary
        // builtins execute through BridgeScriptHost
        // against the open project; state() warns,
        // project_state() does not (D46 B leg).
        let mut session = open_fox();
        let outcome = session
            .run_script(
                "let s = h20_summary(); \
                 [s.workstream, s.kind, s.project_name, s.units, b15_summary().workstream];",
                true,
            )
            .expect("wave8 summaries run");
        assert_eq!(outcome.output[0], "H20");
        assert_eq!(outcome.output[1], "project");
        assert_eq!(outcome.output[2], "fox-dialogue");
        assert!(
            outcome.output[3].as_f64().unwrap_or(0.0) > 0.0,
            "units measured from open project: {}",
            outcome.output
        );
        assert_eq!(outcome.output[4], "B15");
        assert!(outcome.logs.is_empty(), "no warning: {:?}", outcome.logs);

        let outcome = session
            .run_script(
                "let a = project_state(); let b = state(); [a.project_name, b.project_name];",
                true,
            )
            .expect("state alias runs");
        assert_eq!(
            outcome.output,
            serde_json::json!(["fox-dialogue", "fox-dialogue"])
        );
        assert_eq!(
            outcome.logs,
            vec!["state() is deprecated; use project_state()".to_string()]
        );
    }
}
