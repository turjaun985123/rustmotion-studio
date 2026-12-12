// Project model mirror of rm-core's serde JSON shape. The Tauri
// bridge returns exactly this; demo mode bundles the same shape.
//
// Format v4 (Wave 2) adds multi-scene sequencing: `scenes`,
// `sequence_transitions` and `assets` on the project, a stable
// `uid` on every entity, and grouping/visibility fields. All v4
// fields are optional here so a v3 project (no scenes, top-level
// entity arrays only) still type-checks and renders unchanged.
// In a v4 project the scene arrays are authoritative; the
// top-level entity arrays mirror scene 0 for legacy readers, and
// `duration_frames` mirrors the computed sequence total
// (see scenes.ts totalDuration).

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}
export interface Vec2 {
  x: number;
  y: number;
}
export interface Color {
  r: number;
  g: number;
  b: number;
  a: number;
}
export interface SrgbColor {
  r: number;
  g: number;
  b: number;
  a: number;
}
export interface Transform {
  position: Vec3;
  rotation_euler_deg: Vec3;
  scale: Vec3;
}
export type MaterialAlphaMode = "Opaque" | "Mask" | "Blend";
/**
 * Wave 3 material. In project JSON every field but `base_color`
 * may be absent (rm-core skips serializing defaults); use
 * normalizeMaterial() before reading/editing.
 */
export interface Material {
  base_color: Color;
  metallic?: number;
  roughness?: number;
  emissive?: Color;
  alpha_mode?: MaterialAlphaMode;
  alpha_cutoff?: number;
  double_sided?: boolean;
  cast_shadow?: boolean;
  receive_shadow?: boolean;
  premultiplied?: boolean;
}
export type FullMaterial = Required<Material>;
export function normalizeMaterial(material: Material): FullMaterial {
  return {
    base_color: material.base_color,
    metallic: material.metallic ?? 0,
    roughness: material.roughness ?? 0.85,
    emissive: material.emissive ?? { r: 0, g: 0, b: 0, a: 1 },
    alpha_mode: material.alpha_mode ?? "Opaque",
    alpha_cutoff: material.alpha_cutoff ?? 0.5,
    double_sided: material.double_sided ?? false,
    cast_shadow: material.cast_shadow ?? true,
    receive_shadow: material.receive_shadow ?? true,
    premultiplied: material.premultiplied ?? false,
  };
}
export type ToneMapping = "None" | "Aces" | "Reinhard";
export type RenderProfile = "Preview" | "Standard" | "Film";
export type FogMode = "Linear" | "Exponential";
export interface BloomSettings {
  enabled: boolean;
  threshold: number;
  intensity: number;
  radius: number;
}
export interface Fog {
  mode: FogMode;
  color: Color;
  near: number;
  far: number;
  density: number;
}
export function defaultFog(): Fog {
  return { mode: "Linear", color: { r: 0.5, g: 0.6, b: 0.7, a: 1 }, near: 8, far: 40, density: 0.03 };
}
/**
 * Wave 3 look (PBR / tone mapping / grading / bloom / vignette /
 * fog / render profile). This is the full shape setLook edits
 * carry; in project JSON `pbr_enabled`/`fog` (and bloom.enabled)
 * may be absent when default, and pre-Wave-3 projects have no
 * `look` at all — normalizeLook() fills the rm-core defaults,
 * which reproduce the legacy image.
 */
export interface LookSettings {
  pbr_enabled: boolean;
  tone_mapping: ToneMapping;
  exposure: number;
  saturation: number;
  contrast: number;
  lift: Vec3;
  gamma: Vec3;
  gain: Vec3;
  bloom: BloomSettings;
  vignette: number;
  fog: Fog | null;
  render_profile: RenderProfile;
  // Wave 10 renderer quality (serde defaults in rm-core).
  msaa_samples: number;
  shadow_cascades: number;
  culling_distance: number;
  depth_of_field: number;
  motion_blur: number;
}
export type LookSettingsInput = Partial<Omit<LookSettings, "bloom">> & {
  bloom?: Partial<BloomSettings>;
};
export function defaultLook(): LookSettings {
  return {
    pbr_enabled: false,
    tone_mapping: "None",
    exposure: 1,
    saturation: 1,
    contrast: 1,
    lift: { x: 0, y: 0, z: 0 },
    gamma: { x: 1, y: 1, z: 1 },
    gain: { x: 1, y: 1, z: 1 },
    bloom: { enabled: false, threshold: 0.8, intensity: 0.6, radius: 3 },
    vignette: 0,
    fog: null,
    render_profile: "Standard",
    msaa_samples: 0,
    shadow_cascades: 1,
    culling_distance: 0,
    depth_of_field: 0,
    motion_blur: 0,
  };
}
export function normalizeLook(look?: LookSettingsInput | null): LookSettings {
  const d = defaultLook();
  if (!look) return d;
  return {
    ...d,
    ...look,
    lift: { ...d.lift, ...look.lift },
    gamma: { ...d.gamma, ...look.gamma },
    gain: { ...d.gain, ...look.gain },
    bloom: { ...d.bloom, ...look.bloom },
    fog: look.fog ? { ...defaultFog(), ...look.fog } : null,
  };
}
export interface SceneObject {
  uid?: string;
  id: string;
  visible?: boolean;
  locked?: boolean;
  /** uid (or id) of the containing Group, if any. */
  parent?: string | null;
  kind: "Cube" | "Plane" | "Sphere";
  transform: Transform;
  material: Material;
}
export interface Character {
  uid?: string;
  id: string;
  visible?: boolean;
  locked?: boolean;
  /** uid (or id) of the containing Group, if any. */
  parent?: string | null;
  asset: string;
  transform: Transform;
  root_motion: boolean;
}
export interface ActionClip {
  uid?: string;
  character: string;
  clip: string;
  start_frame: number;
  duration_frames: number;
  speed: number;
  blend_in_frames: number;
  loop_mode: string;
}
export interface AudioClip {
  uid?: string;
  id: string;
  file: string;
  start_frame: number;
  trim_start_seconds: number;
  duration_frames: number | null;
  gain_db: number;
  fade_in_frames: number;
  fade_out_frames: number;
  loop: boolean;
}
export interface WordTiming {
  text: string;
  start_frame: number;
  end_frame: number;
}
export interface DialogueLine {
  uid?: string;
  character: string | null;
  text: string;
  subtitle_text: string | null;
  audio: string | null;
  gain_db: number;
  start_frame: number;
  duration_frames: number;
  language: string;
  emotion: string | null;
  words: WordTiming[];
}
export interface SubtitleCue {
  uid?: string;
  start_frame: number;
  end_frame: number;
  text: string;
  language: string;
  words: WordTiming[];
}
export interface SubtitleStyle {
  font_size_px: number;
  color: SrgbColor;
  bold: boolean;
  outline_color: SrgbColor;
  outline_width_px: number;
  shadow_color: SrgbColor;
  shadow_offset_px: Vec2;
  background: SrgbColor;
  padding_px: number;
  position: "Bottom" | "Top";
  margin_px: number;
  align: "Left" | "Center" | "Right";
  max_width_fraction: number;
  highlight_color: SrgbColor;
  font_file: string | null;
}
export type LayerKind =
  | { Text: { text: string; font_size_px: number; color: SrgbColor; bold: boolean; align: string } }
  | { Rect: { color: SrgbColor } }
  | { Image: { asset: string } }
  | {
      LowerThird: {
        title: string;
        subtitle: string | null;
        accent: SrgbColor;
        background: SrgbColor;
        text_color: SrgbColor;
        font_size_px: number;
      };
    };
export interface Layer {
  uid?: string;
  id: string;
  start_frame: number;
  duration_frames: number;
  position: Vec2;
  size: Vec2 | null;
  opacity: number;
  fade_in_frames: number;
  fade_out_frames: number;
  offset_keys: unknown[];
  scale_keys: unknown[];
  kind: LayerKind;
}
export interface Transition {
  uid?: string;
  kind: string;
  start_frame: number;
  duration_frames: number;
  color: SrgbColor;
  direction: string;
}
export interface Camera {
  position: Vec3;
  look_at: Vec3;
  fov_degrees: number;
  near: number;
  far: number;
  projection?: "Perspective" | "Orthographic";
  ortho_half_height?: number;
}
export interface CameraTrack {
  uid?: string;
  start_frame: number;
  duration_frames: number | null;
  motion: Record<string, unknown>;
  shake: unknown;
}
// ---- Wave 4: lights, animation tracks, markers/regions --------
// Mirrors rm-core Lights/AnimationTrack and rm-animation
// Easing/LoopMode serde shapes exactly. In project JSON fields
// with serde defaults may be absent; normalizeLights() fills the
// rm-core defaults (Color default is 0.8 grey, ambient 0.25).

export interface DirectionalLight {
  direction: Vec3;
  color?: Color;
  intensity?: number;
  cast_shadow?: boolean;
  shadow_bias?: number;
  shadow_extent?: number;
}
export interface AmbientLight {
  color?: Color;
  intensity?: number;
}
export interface PointLight {
  uid?: string;
  id?: string;
  position: Vec3;
  color?: Color;
  intensity?: number;
  range?: number;
}
export interface SpotLight {
  uid?: string;
  id?: string;
  position: Vec3;
  direction: Vec3;
  color?: Color;
  intensity?: number;
  range?: number;
  inner_cone_degrees?: number;
  outer_cone_degrees?: number;
}
export interface HemisphereLight {
  sky_color?: Color;
  ground_color?: Color;
  intensity?: number;
}
/** Lights as stored in project JSON (serde defaults may omit). */
export interface LightsInput {
  directional?: DirectionalLight | null;
  ambient?: AmbientLight;
  point?: PointLight[];
  spot?: SpotLight[];
  hemisphere?: HemisphereLight | null;
}
/** Fully-populated lights: the shape setLights edits carry. */
export interface Lights {
  directional: Required<DirectionalLight> | null;
  ambient: Required<AmbientLight>;
  point: Required<PointLight>[];
  spot: Required<SpotLight>[];
  hemisphere: Required<HemisphereLight> | null;
}
export function defaultLightColor(): Color {
  return { r: 0.8, g: 0.8, b: 0.8, a: 1 };
}
export function defaultLights(): Lights {
  return {
    directional: null,
    ambient: { color: defaultLightColor(), intensity: 0.25 },
    point: [],
    spot: [],
    hemisphere: null,
  };
}
export function normalizeLights(input?: LightsInput | null): Lights {
  const d = defaultLights();
  if (!input) return d;
  return {
    directional: input.directional
      ? {
          direction: input.directional.direction,
          color: input.directional.color ?? defaultLightColor(),
          intensity: input.directional.intensity ?? 1,
          cast_shadow: input.directional.cast_shadow ?? false,
          shadow_bias: input.directional.shadow_bias ?? 0.0005,
          shadow_extent: input.directional.shadow_extent ?? 8,
        }
      : null,
    ambient: {
      color: input.ambient?.color ?? d.ambient.color,
      intensity: input.ambient?.intensity ?? d.ambient.intensity,
    },
    point: (input.point ?? []).map((p) => ({
      uid: p.uid ?? "",
      id: p.id ?? "",
      position: p.position,
      color: p.color ?? defaultLightColor(),
      intensity: p.intensity ?? 1,
      range: p.range ?? 0,
    })),
    spot: (input.spot ?? []).map((s) => ({
      uid: s.uid ?? "",
      id: s.id ?? "",
      position: s.position,
      direction: s.direction,
      color: s.color ?? defaultLightColor(),
      intensity: s.intensity ?? 1,
      range: s.range ?? 0,
      inner_cone_degrees: s.inner_cone_degrees ?? 20,
      outer_cone_degrees: s.outer_cone_degrees ?? 35,
    })),
    hemisphere: input.hemisphere
      ? {
          sky_color: input.hemisphere.sky_color ?? defaultLightColor(),
          ground_color: input.hemisphere.ground_color ?? defaultLightColor(),
          intensity: input.hemisphere.intensity ?? 0.25,
        }
      : null,
  };
}

export type Easing =
  | "Linear"
  | "Step"
  | "Smoothstep"
  | "Cubic"
  | { Bezier: { x1: number; y1: number; x2: number; y2: number } };
export type LoopMode = "Once" | "Loop" | "PingPong";
export type AnimatedProperty = "Position" | "RotationEulerDeg" | "Scale";
export interface Vec3Keyframe {
  /** Time in seconds (scene-local). */
  time: number;
  value: Vec3;
  easing?: Easing;
}
export interface AnimationTrack {
  uid?: string;
  /** Id of the target object. */
  target: string;
  property: AnimatedProperty;
  loop_mode?: LoopMode;
  keys: Vec3Keyframe[];
}

/** Project-level timeline marker (global frame). */
export interface Marker {
  uid?: string;
  name: string;
  frame: number;
  color: Color;
  note?: string;
}
/** Project-level timeline region (global frames, end exclusive). */
export interface Region {
  uid?: string;
  name: string;
  start_frame: number;
  end_frame: number;
  color: Color;
}

export interface Group {
  uid: string;
  id: string;
  /** uid (or id) of the parent Group, if nested. */
  parent?: string | null;
  visible: boolean;
  locked: boolean;
  transform: Transform;
}
export interface AssetRef {
  uid: string;
  id: string;
  path: string;
  sha256?: string | null;
  /** Free-form kind tag: "model", "audio", "image", "font", ... */
  kind?: string;
}
/**
 * Overlap transition between consecutive scenes: the transition
 * whose `after_scene` is i overlaps the last
 * `duration_frames` of scene i with the first frames of scene
 * i+1, so the sequence total is sum(scene durations) minus
 * sum(transition durations).
 */
export interface SequenceTransition {
  uid: string;
  after_scene: number;
  kind: string;
  duration_frames: number;
  direction: string;
}
// ---- Wave 9: scene graph / world model -----------------------
// Mirrors rm-core::world serde JSON. Most SceneNode fields have
// serde defaults and may be absent in project JSON; normalizeNode
// in nodes.ts fills the editor view. Sibling order is
// (order, name, uid); parent is a UID (unique name accepted on
// load and normalized by Rust on save).
export type LightNodeKind = "Directional" | "Point" | "Spot" | "Area" | "Ambient";
export type PhysicsBodyKind = "Static" | "Dynamic" | "Kinematic";
export type ColliderKind = "Box" | "Sphere" | "Capsule" | "None";
export interface PrefabOverride {
  target: string;
  transform?: Transform | null;
  visible?: boolean | null;
  render_enabled?: boolean | null;
  color?: Color | null;
  tags_add?: string[];
}
export type NodeKind =
  | "Group"
  | { Mesh: { geometry?: "Cube" | "Plane" | "Sphere"; material?: Material; skin?: string | null; morph_weights?: number[]; lod?: Array<{ max_distance: number; geometry: "Cube" | "Plane" | "Sphere" }> } }
  | { InstancedMesh: { geometry?: "Cube" | "Plane" | "Sphere"; material?: Material; instances?: Array<{ position?: Vec3; rotation_euler_deg?: Vec3; scale?: Vec3; color?: Color }> } }
  | { Camera: { fov_degrees?: number; near?: number; far?: number; exposure?: number; active?: boolean; look_at?: Vec3 | null; shot?: string; projection?: "Perspective" | "Orthographic"; ortho_half_height?: number } }
  | { Light: { light?: LightNodeKind; color?: Color; intensity?: number; range?: number; direction?: Vec3; inner_cone_degrees?: number; outer_cone_degrees?: number; cast_shadow?: boolean; area_size?: Vec3 } }
  | { Rig: { skeleton_asset?: string | null; character?: string | null; ik_targets?: string[] } }
  | { Character: { asset: string; clip?: string | null } }
  | { Particle: { seed?: number; count?: number; lifetime_seconds?: number; spread?: number } }
  | { Audio: { clip?: string | null; gain_db?: number; spatial?: boolean; range?: number } }
  | { Overlay: { layer?: string | null } }
  | { Text: { text: string; font_size_px?: number; color?: Color } }
  | { Sprite: { asset: string; billboard?: boolean } }
  | { Curve: { points: Vec3[]; closed?: boolean } }
  | { Environment: { sky_color?: Color; fog_density?: number; wind?: Vec3 } }
  | { Terrain: { size?: Vec3; material?: Material } }
  | { Physics: { body?: PhysicsBodyKind; mass?: number; collider?: ColliderKind } }
  | { SceneRef: { target_scene: string; time_offset_frames?: number } }
  | { PrefabInstance: { prefab: string; overrides?: PrefabOverride[] } };
export type NodeComponent =
  | { Renderable: { geometry?: "Cube" | "Plane" | "Sphere"; material?: Material } }
  | { Animatable: { clip?: string | null; speed?: number } }
  | { Physics: { body?: PhysicsBodyKind; mass?: number; collider?: ColliderKind; friction?: number; restitution?: number } }
  | { Audio: { clip?: string | null; gain_db?: number; spatial?: boolean; range?: number } }
  | { Script: { script: string; entry?: string } };
export interface Aabb {
  min: Vec3;
  max: Vec3;
}
export interface SceneNode {
  uid?: string;
  name: string;
  kind: NodeKind;
  parent?: string | null;
  order?: number;
  transform?: Transform;
  pivot?: Vec3;
  visible?: boolean;
  selectable?: boolean;
  locked?: boolean;
  render_enabled?: boolean;
  layers?: string[];
  tags?: string[];
  metadata?: Record<string, string>;
  components?: NodeComponent[];
  local_bounds?: Aabb | null;
}
export interface PrefabDef {
  uid?: string;
  id: string;
  name?: string;
  nodes: SceneNode[];
  dependencies?: string[];
  description?: string;
}

export interface Scene {
  uid: string;
  id: string;
  name: string;
  duration_frames: number;
  background: Color;
  camera: Camera;
  lights: LightsInput;
  objects: SceneObject[];
  tracks: AnimationTrack[];
  characters: Character[];
  actions: ActionClip[];
  camera_track: CameraTrack | null;
  audio_clips: AudioClip[];
  dialogue: DialogueLine[];
  subtitle_cues: SubtitleCue[];
  layers: Layer[];
  transitions: Transition[];
  groups: Group[];
  /** Wave 9 scene-graph nodes for this scene. */
  nodes?: SceneNode[];
  /** Wave 9 active scene layers; empty/absent means all render. */
  active_layers?: string[];
  /** Wave 3 look for this scene. */
  look?: LookSettingsInput;
}
export interface Project {
  format_version: number;
  name: string;
  width: number;
  height: number;
  fps: number;
  duration_frames: number;
  background: Color;
  camera: Camera;
  lights: LightsInput;
  objects: SceneObject[];
  tracks: AnimationTrack[];
  characters: Character[];
  actions: ActionClip[];
  camera_track: CameraTrack | null;
  audio_clips: AudioClip[];
  dialogue: DialogueLine[];
  subtitle_cues: SubtitleCue[];
  subtitle_style: SubtitleStyle | null;
  layers: Layer[];
  transitions: Transition[];
  /** Format v4: ordered scenes; absent/empty means v3 single-scene. */
  scenes?: Scene[];
  sequence_transitions?: SequenceTransition[];
  assets?: AssetRef[];
  /** Wave 4: project-level markers/regions (global frames). */
  markers?: Marker[];
  regions?: Region[];
  /** Wave 9 single-scene nodes (multi-scene: per scene). */
  nodes?: SceneNode[];
  /** Wave 9 project-global prefab definitions. */
  prefabs?: PrefabDef[];
  /** Wave 9 single-scene active layers. */
  active_layers?: string[];
  /** Wave 3 look (single-scene form; multi-scene: per scene). */
  look?: LookSettingsInput;
}

export interface ValidationReport {
  valid: boolean;
  errors: string[];
  warnings: string[];
  objects: number;
  characters: number;
  actions: number;
  audio_clips: number;
  dialogue_lines: number;
  subtitle_cues: number;
  layers: number;
  scenes?: number;
  nodes?: number;
  prefabs?: number;
}
export interface RecoveryInfo {
  autosave_path: string;
  saved_at_unix: number;
  project_name: string;
}
export interface SessionState {
  project: Project;
  /** Wave 4: present when an autosave newer than the last save exists. */
  recovery?: RecoveryInfo | null;
  project_dir: string;
  project_file: string;
  dirty: boolean;
  can_undo: boolean;
  can_redo: boolean;
  validation: ValidationReport;
}
export interface PreviewFrame {
  frame: number;
  width: number;
  height: number;
  png_base64: string;
  adapter: { name: string; backend: string; device_type: string };
}
export interface InspectReport {
  nodes: number;
  joints: string[];
  meshes: number;
  materials: string[];
  textures: { width: number; height: number }[];
  vertices: number;
  triangles: number;
  clips: { name: string; duration_seconds: number; channels: number }[];
  rest_bounds: { min: number[]; max: number[] } | null;
}

export type Selection =
  | { kind: "action"; index: number }
  | { kind: "audio"; index: number }
  | { kind: "dialogue"; index: number }
  | { kind: "cue"; index: number }
  | { kind: "layer"; index: number }
  | { kind: "camera" }
  | { kind: "object"; id: string }
  | { kind: "character"; id: string }
  | { kind: "node"; uid: string }
  | { kind: "scene"; index: number }
  | { kind: "subtitleStyle" }
  | { kind: "look" }
  | { kind: "lights" }
  | { kind: "marker"; index: number }
  | { kind: "region"; index: number }
  | { kind: "project" }
  | null;

// Edit operations: identical JSON shape to rm-editor-bridge::Edit.
export type Edit =
  | { type: "moveAction"; index: number; start_frame: number }
  | { type: "trimAction"; index: number; start_frame: number; duration_frames: number }
  | { type: "setAction"; index: number; clip: string; speed: number; blend_in_frames: number; loop_mode: string }
  | { type: "splitAction"; index: number; at_frame: number }
  | { type: "duplicateAction"; index: number; uid?: string }
  | { type: "deleteAction"; index: number; uid?: string }
  | { type: "moveAudio"; index: number; start_frame: number }
  | { type: "trimAudio"; index: number; start_frame: number; duration_frames: number | null }
  | { type: "setAudio"; index: number; gain_db: number; fade_in_frames: number; fade_out_frames: number }
  | { type: "splitAudio"; index: number; at_frame: number }
  | { type: "duplicateAudio"; index: number; uid?: string }
  | { type: "deleteAudio"; index: number; uid?: string }
  | { type: "moveDialogue"; index: number; start_frame: number }
  | { type: "trimDialogue"; index: number; start_frame: number; duration_frames: number }
  | { type: "editDialogue"; index: number; text: string; language: string; emotion: string | null }
  | { type: "duplicateDialogue"; index: number; uid?: string }
  | { type: "deleteDialogue"; index: number; uid?: string }
  | { type: "moveCue"; index: number; start_frame: number }
  | { type: "trimCue"; index: number; start_frame: number; end_frame: number }
  | { type: "editCueText"; index: number; text: string }
  | { type: "duplicateCue"; index: number; uid?: string }
  | { type: "deleteCue"; index: number; uid?: string }
  | { type: "moveLayer"; index: number; start_frame: number }
  | { type: "trimLayer"; index: number; start_frame: number; duration_frames: number }
  | { type: "setLayer"; index: number; opacity: number; position_x: number; position_y: number }
  | { type: "splitLayer"; index: number; at_frame: number }
  | { type: "duplicateLayer"; index: number; uid?: string }
  | { type: "deleteLayer"; index: number; uid?: string }
  | { type: "setObjectTransform"; id: string; transform: Transform }
  | { type: "setObjectColor"; id: string; color: Color }
  // Wave 3: PBR material fields (base color keeps setObjectColor)
  // and the whole-struct look edit. setLook targets Project.look
  // on single-scene projects; multi-scene projects wrap it in
  // inScene (bare setLook is rejected there, mirroring Rust).
  | {
      type: "setObjectMaterial";
      id: string;
      metallic: number;
      roughness: number;
      emissive: Color;
      alpha_mode: MaterialAlphaMode;
      alpha_cutoff: number;
      double_sided: boolean;
      cast_shadow: boolean;
      receive_shadow: boolean;
    }
  | { type: "setLook"; look: LookSettings }
  | { type: "setCharacterTransform"; id: string; transform: Transform; root_motion: boolean }
  | { type: "setCamera"; camera: Camera }
  | { type: "setSubtitleStyle"; style: SubtitleStyle }
  | {
      type: "setProjectSettings";
      name: string;
      width: number;
      height: number;
      fps: number;
      duration_frames: number;
    }
  // Scene edits (format v4), identical JSON to rm-editor-bridge.
  // Applying one to a v3 project first wraps the top-level content
  // as scene 1 (migration), except removeScene, which refuses to
  // delete the only scene. Entity edits inside a scene are wrapped
  // in inScene (scene-local addressing) or byUid (stable ID).
  | { type: "addScene"; id: string; duration_frames: number }
  | { type: "removeScene"; index: number }
  | { type: "reorderScene"; from: number; to: number }
  | { type: "duplicateScene"; index: number }
  | { type: "renameScene"; index: number; name: string }
  | { type: "setSceneDuration"; index: number; duration_frames: number }
  | { type: "setSequenceTransition"; after_scene: number; kind: string | null; duration_frames: number; direction: string }
  // Wave 4 edits. Markers/regions are project-level (global
  // frames, never wrapped); setLights/setTrackKeys/add* are
  // scene content and take the inScene wrapper in multi-scene
  // projects, like the other entity edits.
  | { type: "addMarker"; name: string; frame: number; color: Color }
  | { type: "updateMarker"; index: number; name: string; frame: number; color: Color }
  | { type: "deleteMarker"; index: number }
  | { type: "addRegion"; name: string; start_frame: number; end_frame: number; color: Color }
  | { type: "updateRegion"; index: number; name: string; start_frame: number; end_frame: number; color: Color }
  | { type: "deleteRegion"; index: number }
  | { type: "setLights"; lights: Lights }
  | {
      type: "setTrackKeys";
      target: string;
      property: AnimatedProperty;
      keys: Vec3Keyframe[];
      loop_mode: LoopMode;
    }
  | { type: "addCharacter"; id: string; asset: string }
  | { type: "addAudio"; id: string; file: string; start_frame: number }
  | {
      type: "addImageLayer";
      id: string;
      asset: string;
      start_frame: number;
      duration_frames: number;
    }
  // Wave 9 scene-graph edits. Node edits are scene content
  // (inScene-wrapped in multi-scene projects); prefab add/delete
  // are project-global and pass through unwrapped.
  | { type: "addNode"; node: SceneNode }
  | { type: "deleteNode"; uid: string; cascade?: boolean }
  | { type: "duplicateNode"; uid: string }
  | { type: "setNodeTransform"; uid: string; transform: Transform; pivot?: Vec3 | null }
  | { type: "reparentNode"; uid: string; parent?: string | null; order?: number | null }
  | { type: "groupNodes"; uids: string[]; name: string }
  | { type: "ungroupNode"; uid: string }
  | {
      type: "setNodeFlags";
      uid: string;
      visible?: boolean | null;
      selectable?: boolean | null;
      locked?: boolean | null;
      render_enabled?: boolean | null;
    }
  | { type: "tagNode"; uid: string; tag: string; present: boolean }
  | { type: "setNodeLayers"; uid: string; layers: string[] }
  | { type: "setNodeMetadata"; uid: string; key: string; value?: string | null }
  | { type: "renameNode"; uid: string; name: string }
  | { type: "setNodeComponent"; uid: string; component: NodeComponent }
  | { type: "removeNodeComponent"; uid: string; component_kind: string }
  | {
      type: "instantiatePrefab";
      prefab: string;
      name: string;
      parent?: string | null;
      transform?: Transform;
      overrides?: PrefabOverride[];
    }
  | {
      type: "addSceneRefNode";
      name: string;
      target_scene: string;
      parent?: string | null;
      transform?: Transform;
      time_offset_frames?: number;
    }
  | { type: "addPrefab"; prefab: PrefabDef }
  | { type: "deletePrefab"; id: string }
  | { type: "setActiveLayers"; layers: string[] }
  | { type: "inScene"; scene: number; edit: Edit }
  | { type: "byUid"; uid: string; edit: Edit };
