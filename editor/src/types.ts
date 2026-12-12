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
export interface SceneObject {
  uid?: string;
  id: string;
  visible?: boolean;
  locked?: boolean;
  /** uid (or id) of the containing Group, if any. */
  parent?: string | null;
  kind: "Cube" | "Plane" | "Sphere";
  transform: Transform;
  material: { base_color: Color };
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
}
export interface CameraTrack {
  uid?: string;
  start_frame: number;
  duration_frames: number | null;
  motion: Record<string, unknown>;
  shake: unknown;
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
export interface Scene {
  uid: string;
  id: string;
  name: string;
  duration_frames: number;
  background: Color;
  camera: Camera;
  lights: unknown;
  objects: SceneObject[];
  tracks: unknown[];
  characters: Character[];
  actions: ActionClip[];
  camera_track: CameraTrack | null;
  audio_clips: AudioClip[];
  dialogue: DialogueLine[];
  subtitle_cues: SubtitleCue[];
  layers: Layer[];
  transitions: Transition[];
  groups: Group[];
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
  lights: unknown;
  objects: SceneObject[];
  tracks: unknown[];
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
}
export interface SessionState {
  project: Project;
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
  | { kind: "scene"; index: number }
  | { kind: "subtitleStyle" }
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
  | { type: "inScene"; scene: number; edit: Edit }
  | { type: "byUid"; uid: string; edit: Edit };
