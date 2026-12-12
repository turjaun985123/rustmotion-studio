// Project model mirror of rm-core's serde JSON shape. The Tauri
// bridge returns exactly this; demo mode bundles the same shape.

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
  id: string;
  kind: "Cube" | "Plane" | "Sphere";
  transform: Transform;
  material: { base_color: Color };
}
export interface Character {
  id: string;
  asset: string;
  transform: Transform;
  root_motion: boolean;
}
export interface ActionClip {
  character: string;
  clip: string;
  start_frame: number;
  duration_frames: number;
  speed: number;
  blend_in_frames: number;
  loop_mode: string;
}
export interface AudioClip {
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
  start_frame: number;
  duration_frames: number | null;
  motion: Record<string, unknown>;
  shake: unknown;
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
  | { kind: "subtitleStyle" }
  | { kind: "project" }
  | null;

// Edit operations: identical JSON shape to rm-editor-bridge::Edit.
export type Edit =
  | { type: "moveAction"; index: number; start_frame: number }
  | { type: "trimAction"; index: number; start_frame: number; duration_frames: number }
  | { type: "setAction"; index: number; clip: string; speed: number; blend_in_frames: number; loop_mode: string }
  | { type: "splitAction"; index: number; at_frame: number }
  | { type: "duplicateAction"; index: number }
  | { type: "deleteAction"; index: number }
  | { type: "moveAudio"; index: number; start_frame: number }
  | { type: "trimAudio"; index: number; start_frame: number; duration_frames: number | null }
  | { type: "setAudio"; index: number; gain_db: number; fade_in_frames: number; fade_out_frames: number }
  | { type: "splitAudio"; index: number; at_frame: number }
  | { type: "duplicateAudio"; index: number }
  | { type: "deleteAudio"; index: number }
  | { type: "moveDialogue"; index: number; start_frame: number }
  | { type: "trimDialogue"; index: number; start_frame: number; duration_frames: number }
  | { type: "editDialogue"; index: number; text: string; language: string; emotion: string | null }
  | { type: "duplicateDialogue"; index: number }
  | { type: "deleteDialogue"; index: number }
  | { type: "moveCue"; index: number; start_frame: number }
  | { type: "trimCue"; index: number; start_frame: number; end_frame: number }
  | { type: "editCueText"; index: number; text: string }
  | { type: "duplicateCue"; index: number }
  | { type: "deleteCue"; index: number }
  | { type: "moveLayer"; index: number; start_frame: number }
  | { type: "trimLayer"; index: number; start_frame: number; duration_frames: number }
  | { type: "setLayer"; index: number; opacity: number; position_x: number; position_y: number }
  | { type: "splitLayer"; index: number; at_frame: number }
  | { type: "duplicateLayer"; index: number }
  | { type: "deleteLayer"; index: number }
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
    };
