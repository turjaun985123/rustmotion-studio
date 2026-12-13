// Project model mirror of rm-core's serde JSON shape. The Tauri
// bridge returns exactly this; demo mode bundles the same shape.
//
// Format v4 (Wave 2) adds multi-scene sequencing: `scenes`,
// `sequence_transitions` and `assets` on the project, a stable
// `uid` on every entity, and grouping/visibility fields. All v4
// fields are optional here so a v3 project (no scenes, top-level
// entity arrays only) still type-checks and renders unchanged.
import type { Rig } from "./rig";

export type { Rig } from "./rig";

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
export type TextureColorSpace = "Srgb" | "Linear" | "Data";
export type AlphaSemantics = "Straight" | "Premultiplied" | "Opaque" | "Mask";
export type WrapMode = "Repeat" | "ClampToEdge" | "MirrorRepeat";
export type FilterMode = "Nearest" | "Linear";
export interface SamplerSettings {
  wrap_u?: WrapMode;
  wrap_v?: WrapMode;
  mag_filter?: FilterMode;
  min_filter?: FilterMode;
  mip_filter?: FilterMode;
  anisotropy?: number;
  comparison?: boolean;
}
export interface UvTransform {
  offset?: Vec2;
  tiling?: Vec2;
  rotation_degrees?: number;
  channel?: number;
}
export interface TextureAsset {
  id: string;
  path: string;
  color_space?: TextureColorSpace;
  alpha?: AlphaSemantics;
  sampler?: SamplerSettings;
  uv?: UvTransform;
}
export interface MaterialTextures {
  base_color?: string | null;
  metallic_roughness?: string | null;
  normal?: string | null;
  occlusion?: string | null;
  emissive?: string | null;
}
export interface MaterialGraph {
  nodes: Array<{ id: string; kind: unknown; inputs?: string[] }>;
}
/**
 * Wave 11 material schema v2. Every field but `base_color` may
 * be absent (rm-core skips serializing defaults); use
 * normalizeMaterial() before reading/editing.
 */
export interface Material {
  schema_version?: number;
  base_color: Color;
  metallic?: number;
  roughness?: number;
  emissive?: Color;
  emissive_intensity?: number;
  alpha_mode?: MaterialAlphaMode;
  alpha_cutoff?: number;
  double_sided?: boolean;
  cast_shadow?: boolean;
  receive_shadow?: boolean;
  premultiplied?: boolean;
  clearcoat?: number;
  clearcoat_roughness?: number;
  sheen?: number;
  sheen_color?: Color;
  anisotropy?: number;
  anisotropy_rotation?: number;
  transmission?: number;
  ior?: number;
  thickness?: number;
  attenuation_color?: Color;
  subsurface?: number;
  subsurface_color?: Color;
  iridescence?: number;
  normal_scale?: number;
  ao_strength?: number;
  textures?: MaterialTextures;
  graph?: MaterialGraph | null;
}
export interface NamedMaterial {
  id: string;
  material: Material;
}
export interface MaterialOverrides {
  base_color?: Color | null;
  metallic?: number | null;
  roughness?: number | null;
  emissive?: Color | null;
  clearcoat?: number | null;
  sheen?: number | null;
  transmission?: number | null;
  alpha_mode?: MaterialAlphaMode | null;
  double_sided?: boolean | null;
}
export interface MaterialInstance {
  id: string;
  base: string;
  overrides?: MaterialOverrides;
}
/** Mirror of rm-core MaterialPreset::material() (editor preset
 * picker; Rust remains authoritative on apply). */
export const MATERIAL_PRESET_VALUES: Record<string, Partial<Material>> = {
  metal: { base_color: { r: 0.83, g: 0.55, b: 0.12, a: 1 }, metallic: 1, roughness: 0.22 },
  "brushed-metal": {
    base_color: { r: 0.72, g: 0.74, b: 0.78, a: 1 },
    metallic: 1,
    roughness: 0.38,
    anisotropy: 0.8,
  },
  glass: {
    base_color: { r: 0.9, g: 0.97, b: 1, a: 0.18 },
    metallic: 0,
    roughness: 0.05,
    transmission: 1,
    ior: 1.5,
    thickness: 0.4,
    attenuation_color: { r: 0.75, g: 0.95, b: 0.9, a: 1 },
    alpha_mode: "Blend",
    double_sided: true,
    cast_shadow: false,
  },
  skin: {
    base_color: { r: 0.55, g: 0.32, b: 0.22, a: 1 },
    roughness: 0.55,
    subsurface: 0.6,
    subsurface_color: { r: 0.8, g: 0.25, b: 0.15, a: 1 },
    sheen: 0.15,
  },
  fabric: {
    base_color: { r: 0.25, g: 0.3, b: 0.55, a: 1 },
    roughness: 0.92,
    sheen: 0.9,
    sheen_color: { r: 0.6, g: 0.7, b: 1, a: 1 },
  },
  plastic: {
    base_color: { r: 0.65, g: 0.05, b: 0.04, a: 1 },
    roughness: 0.32,
    clearcoat: 0.25,
    clearcoat_roughness: 0.2,
  },
  emissive: {
    base_color: { r: 0.2, g: 0.08, b: 0.02, a: 1 },
    roughness: 0.4,
    emissive: { r: 1.6, g: 0.55, b: 0.1, a: 1 },
    emissive_intensity: 1,
  },
  "car-paint": {
    base_color: { r: 0.45, g: 0.02, b: 0.03, a: 1 },
    metallic: 0.35,
    roughness: 0.32,
    clearcoat: 1,
    clearcoat_roughness: 0.06,
    iridescence: 0.25,
  },
  ceramic: {
    base_color: { r: 0.92, g: 0.9, b: 0.86, a: 1 },
    roughness: 0.18,
    clearcoat: 0.6,
    clearcoat_roughness: 0.12,
  },
};
export const MATERIAL_PRESETS = [
  "metal",
  "brushed-metal",
  "glass",
  "skin",
  "fabric",
  "plastic",
  "emissive",
  "car-paint",
  "ceramic",
] as const;
export type FullMaterial = Required<Omit<Material, "graph">> & {
  graph: MaterialGraph | null;
};
const WHITE: Color = { r: 1, g: 1, b: 1, a: 1 };
export function normalizeMaterial(material: Material): FullMaterial {
  return {
    schema_version: material.schema_version ?? 1,
    base_color: material.base_color,
    metallic: material.metallic ?? 0,
    roughness: material.roughness ?? 0.85,
    emissive: material.emissive ?? { r: 0, g: 0, b: 0, a: 1 },
    emissive_intensity: material.emissive_intensity ?? 1,
    alpha_mode: material.alpha_mode ?? "Opaque",
    alpha_cutoff: material.alpha_cutoff ?? 0.5,
    double_sided: material.double_sided ?? false,
    cast_shadow: material.cast_shadow ?? true,
    receive_shadow: material.receive_shadow ?? true,
    premultiplied: material.premultiplied ?? false,
    clearcoat: material.clearcoat ?? 0,
    clearcoat_roughness: material.clearcoat_roughness ?? 0,
    sheen: material.sheen ?? 0,
    sheen_color: material.sheen_color ?? { ...WHITE },
    anisotropy: material.anisotropy ?? 0,
    anisotropy_rotation: material.anisotropy_rotation ?? 0,
    transmission: material.transmission ?? 0,
    ior: material.ior ?? 1.5,
    thickness: material.thickness ?? 0,
    attenuation_color: material.attenuation_color ?? { ...WHITE },
    subsurface: material.subsurface ?? 0,
    subsurface_color: material.subsurface_color ?? { ...WHITE },
    iridescence: material.iridescence ?? 0,
    normal_scale: material.normal_scale ?? 1,
    ao_strength: material.ao_strength ?? 1,
    textures: material.textures ?? {},
    graph: material.graph ?? null,
  };
}
export type ToneMapping = "None" | "Aces" | "Reinhard";
export type RenderProfile = "Preview" | "Standard" | "Film";
export type FogMode = "Linear" | "Exponential";
export type BloomQuality = "Low" | "Medium" | "High" | "Ultra";
export interface BloomSettings {
  enabled: boolean;
  threshold: number;
  intensity: number;
  radius: number;
  quality?: BloomQuality;
}
export type EnvironmentPreset = "Studio" | "Daylight" | "Night" | "Product" | "Stylized";
export interface EnvironmentSettings {
  preset: EnvironmentPreset;
  map_path?: string | null;
  intensity?: number;
  rotation_degrees?: number;
  show_background?: boolean;
  irradiance_strength?: number;
}
export interface AutoExposureSettings {
  enabled?: boolean;
  target_luminance?: number;
  min_exposure?: number;
  max_exposure?: number;
  locked?: boolean;
  locked_exposure?: number;
}
export interface LutSettings {
  path: string;
  intensity?: number;
}
export interface DofSettings {
  enabled?: boolean;
  focus_distance?: number;
  focus_distance_end?: number | null;
  aperture?: number;
  max_blur?: number;
  bokeh_blades?: number;
}
export interface MotionBlurSettings {
  enabled?: boolean;
  shutter_angle?: number;
  samples?: number;
}
export interface SsaoSettings {
  enabled?: boolean;
  radius?: number;
  intensity?: number;
  samples?: number;
  bias?: number;
}
export type SsrFallback = "Environment" | "None";
export interface SsrSettings {
  enabled?: boolean;
  intensity?: number;
  max_distance?: number;
  steps?: number;
  fallback?: SsrFallback;
}
export interface LensSettings {
  grain_amount?: number;
  grain_seed?: number;
  chromatic_aberration?: number;
  distortion?: number;
}
export interface ShadowSettings {
  map_size?: number;
  pcf_radius?: number;
  softness?: number;
  normal_bias?: number;
  contact_strength?: number;
}
export type PostEffectKind =
  | "Ssao"
  | "Ssr"
  | "MotionBlur"
  | "DepthOfField"
  | "Bloom"
  | "Grading"
  | "Lut"
  | "Lens";
export interface PostStackEntry {
  effect: PostEffectKind;
  enabled?: boolean;
  bypass?: boolean;
}
export type DebugView =
  | "None"
  | "Beauty"
  | "Normals"
  | "Uv"
  | "BaseColor"
  | "Metallic"
  | "Roughness"
  | "Lights"
  | "ShadowMask"
  | "Depth"
  | "Alpha"
  | "ObjectId"
  | "Velocity"
  | "Environment";
export interface LightProbe {
  id: string;
  position?: Vec3;
  coefficients?: Array<[number, number, number]>;
  intensity?: number;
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
  // Wave 11 materials/lighting/post (serde defaults in rm-core).
  environment: EnvironmentSettings | null;
  temperature: number;
  tint: number;
  white_point: number;
  highlight_rolloff: number;
  auto_exposure: Required<AutoExposureSettings>;
  lut: LutSettings | null;
  dof: Required<Omit<DofSettings, "focus_distance_end">> & {
    focus_distance_end: number | null;
  };
  motion_blur_settings: Required<MotionBlurSettings>;
  ssao: Required<SsaoSettings>;
  ssr: Required<SsrSettings>;
  lens: Required<LensSettings>;
  shadow: Required<ShadowSettings>;
  post_stack: PostStackEntry[];
  debug_view: DebugView;
  light_probes: LightProbe[];
}
export type LookSettingsInput = Partial<
  Omit<
    LookSettings,
    | "bloom"
    | "auto_exposure"
    | "dof"
    | "motion_blur_settings"
    | "ssao"
    | "ssr"
    | "lens"
    | "shadow"
  >
> & {
  bloom?: Partial<BloomSettings>;
  auto_exposure?: AutoExposureSettings;
  dof?: DofSettings;
  motion_blur_settings?: MotionBlurSettings;
  ssao?: SsaoSettings;
  ssr?: SsrSettings;
  lens?: LensSettings;
  shadow?: ShadowSettings;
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
    bloom: { enabled: false, threshold: 0.8, intensity: 0.6, radius: 3, quality: "Medium" },
    vignette: 0,
    fog: null,
    render_profile: "Standard",
    msaa_samples: 0,
    shadow_cascades: 1,
    culling_distance: 0,
    depth_of_field: 0,
    motion_blur: 0,
    environment: null,
    temperature: 0,
    tint: 0,
    white_point: 0,
    highlight_rolloff: 0,
    auto_exposure: {
      enabled: false,
      target_luminance: 0.18,
      min_exposure: 0.1,
      max_exposure: 8,
      locked: false,
      locked_exposure: 1,
    },
    lut: null,
    dof: {
      enabled: false,
      focus_distance: 6,
      focus_distance_end: null,
      aperture: 2.8,
      max_blur: 1,
      bokeh_blades: 0,
    },
    motion_blur_settings: { enabled: false, shutter_angle: 180, samples: 8 },
    ssao: { enabled: false, radius: 0.6, intensity: 1, samples: 16, bias: 0.025 },
    ssr: { enabled: false, intensity: 1, max_distance: 8, steps: 24, fallback: "Environment" },
    lens: { grain_amount: 0, grain_seed: 0, chromatic_aberration: 0, distortion: 0 },
    shadow: { map_size: 0, pcf_radius: 1, softness: 0, normal_bias: 0, contact_strength: 0 },
    post_stack: [],
    debug_view: "None",
    light_probes: [],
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
    environment: look.environment ?? null,
    auto_exposure: { ...d.auto_exposure, ...look.auto_exposure },
    lut: look.lut ?? null,
    dof: { ...d.dof, ...look.dof },
    motion_blur_settings: { ...d.motion_blur_settings, ...look.motion_blur_settings },
    ssao: { ...d.ssao, ...look.ssao },
    ssr: { ...d.ssr, ...look.ssr },
    lens: { ...d.lens, ...look.lens },
    shadow: { ...d.shadow, ...look.shadow },
    post_stack: look.post_stack ?? [],
    light_probes: look.light_probes ?? [],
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
  material_instance?: string | null;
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

export interface LightMixerFields {
  label?: string;
  group?: string;
  muted?: boolean;
  solo?: boolean;
  color_temperature_kelvin?: number | null;
}
export interface DirectionalLight extends LightMixerFields {
  uid?: string;
  id?: string;
  direction: Vec3;
  color?: Color;
  intensity?: number;
  cast_shadow?: boolean;
  shadow_bias?: number;
  shadow_extent?: number;
}
export interface AmbientLight extends LightMixerFields {
  color?: Color;
  intensity?: number;
}
export interface PointLight extends LightMixerFields {
  uid?: string;
  id?: string;
  position: Vec3;
  color?: Color;
  intensity?: number;
  range?: number;
  cast_shadow?: boolean;
}
export interface SpotLight extends LightMixerFields {
  uid?: string;
  id?: string;
  position: Vec3;
  direction: Vec3;
  color?: Color;
  intensity?: number;
  range?: number;
  inner_cone_degrees?: number;
  outer_cone_degrees?: number;
  cast_shadow?: boolean;
}
export interface AreaLight extends LightMixerFields {
  uid?: string;
  id?: string;
  position?: Vec3;
  direction?: Vec3;
  width?: number;
  height?: number;
  color?: Color;
  intensity?: number;
  range?: number;
  cast_shadow?: boolean;
}
export type LightUnits = "Legacy" | "Physical";
export interface HemisphereLight extends Omit<LightMixerFields, "color_temperature_kelvin"> {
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
  area?: AreaLight[];
  units?: LightUnits;
}
/** Fully-populated lights: the shape setLights edits carry. */
export interface Lights {
  directional: Required<DirectionalLight> | null;
  ambient: Required<AmbientLight>;
  point: Required<PointLight>[];
  spot: Required<SpotLight>[];
  hemisphere: Required<HemisphereLight> | null;
  area: Required<AreaLight>[];
  units: LightUnits;
}
export function defaultLightColor(): Color {
  return { r: 0.8, g: 0.8, b: 0.8, a: 1 };
}
export function defaultLights(): Lights {
  return {
    directional: null,
    ambient: {
      label: "",
      group: "",
      muted: false,
      solo: false,
      color_temperature_kelvin: null,
      color: defaultLightColor(),
      intensity: 0.25,
    },
    point: [],
    spot: [],
    hemisphere: null,
    area: [],
    units: "Legacy",
  };
}
function mixerDefaults(light: LightMixerFields) {
  return {
    label: light.label ?? "",
    group: light.group ?? "",
    muted: light.muted ?? false,
    solo: light.solo ?? false,
    color_temperature_kelvin: light.color_temperature_kelvin ?? null,
  };
}
export function normalizeLights(input?: LightsInput | null): Lights {
  const d = defaultLights();
  if (!input) return d;
  return {
    directional: input.directional
      ? {
          ...mixerDefaults(input.directional),
          uid: input.directional.uid ?? "",
          id: input.directional.id ?? "",
          direction: input.directional.direction,
          color: input.directional.color ?? defaultLightColor(),
          intensity: input.directional.intensity ?? 1,
          cast_shadow: input.directional.cast_shadow ?? false,
          shadow_bias: input.directional.shadow_bias ?? 0.0005,
          shadow_extent: input.directional.shadow_extent ?? 8,
        }
      : null,
    ambient: {
      ...mixerDefaults(input.ambient ?? {}),
      color: input.ambient?.color ?? d.ambient.color,
      intensity: input.ambient?.intensity ?? d.ambient.intensity,
    },
    point: (input.point ?? []).map((p) => ({
      ...mixerDefaults(p),
      uid: p.uid ?? "",
      id: p.id ?? "",
      position: p.position,
      color: p.color ?? defaultLightColor(),
      intensity: p.intensity ?? 1,
      range: p.range ?? 0,
      cast_shadow: p.cast_shadow ?? false,
    })),
    spot: (input.spot ?? []).map((s) => ({
      ...mixerDefaults(s),
      uid: s.uid ?? "",
      id: s.id ?? "",
      position: s.position,
      direction: s.direction,
      color: s.color ?? defaultLightColor(),
      intensity: s.intensity ?? 1,
      range: s.range ?? 0,
      inner_cone_degrees: s.inner_cone_degrees ?? 20,
      outer_cone_degrees: s.outer_cone_degrees ?? 35,
      cast_shadow: s.cast_shadow ?? false,
    })),
    hemisphere: input.hemisphere
      ? {
          label: input.hemisphere.label ?? "",
          group: input.hemisphere.group ?? "",
          muted: input.hemisphere.muted ?? false,
          solo: input.hemisphere.solo ?? false,
          sky_color: input.hemisphere.sky_color ?? defaultLightColor(),
          ground_color: input.hemisphere.ground_color ?? defaultLightColor(),
          intensity: input.hemisphere.intensity ?? 0.25,
        }
      : null,
    area: (input.area ?? []).map((a) => ({
      ...mixerDefaults(a),
      uid: a.uid ?? "",
      id: a.id ?? "",
      position: a.position ?? { x: 0, y: 0, z: 0 },
      direction: a.direction ?? { x: 0, y: -1, z: 0 },
      width: a.width ?? 1,
      height: a.height ?? 1,
      color: a.color ?? { r: 1, g: 1, b: 1, a: 1 },
      intensity: a.intensity ?? 1,
      range: a.range ?? 0,
      cast_shadow: a.cast_shadow ?? false,
    })),
    units: input.units ?? "Legacy",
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

// ---- Wave 12: unified animation system -----------------------
// Mirrors the core AnimationSystem serde JSON exactly (field
// names and enum spellings). Project and Scene gain an optional
// `animation` field; absent means the empty system. Track key
// times are seconds; clips/strips/shots/events/parameters are
// frame-based. Pure evaluation/editor math lives in
// animation.ts.
export type AnimLayerMode = "Replace" | "Add" | "Multiply" | "Mask";
export type InfinityMode =
  | "Constant"
  | "Linear"
  | "Cycle"
  | "CycleOffset"
  | "Oscillate";
export type KeyInterpolation = "Stepped" | "Linear" | "Cubic" | "Bezier";
export type TangentMode = "Auto" | "Aligned" | "Broken" | "Flat";
/** Externally-tagged animated value (core AnimValue). */
export type AnimValue =
  | { Scalar: number }
  | { Vec3: [number, number, number] }
  | { Quat: [number, number, number, number] }
  | { Color: [number, number, number, number] }
  | { Bool: boolean }
  | { Discrete: string };
export interface AnimKey {
  id: string;
  /** Key time in seconds. */
  time: number;
  value: AnimValue;
  interpolation: KeyInterpolation;
  tangent_mode: TangentMode;
  /**
   * Value offset of the in tangent handle from the key, per
   * component (unused components are 0). The handle point sits
   * at (time - in_handle_time, value - in_handle), so the in
   * slope is in_handle / in_handle_time.
   */
  in_handle: [number, number, number, number];
  /** Value offset of the out tangent handle from the key. */
  out_handle: [number, number, number, number];
  /** Seconds from the key back to the in handle point (>= 0). */
  in_handle_time: number;
  /** Seconds from the key forward to the out handle point. */
  out_handle_time: number;
}
export interface AnimTrack {
  id: string;
  name: string;
  /** Property path, e.g. "fox.position", "camera.fov_degrees". */
  target: string;
  keys: AnimKey[];
  pre_infinity: InfinityMode;
  post_infinity: InfinityMode;
  muted: boolean;
}
export interface AnimLayer {
  id: string;
  name: string;
  mode: AnimLayerMode;
  weight: number;
  muted: boolean;
  solo: boolean;
  /** Property paths this layer masks (Mask mode). */
  mask: string[];
  tracks: AnimTrack[];
}
export interface AnimEvent {
  id: string;
  frame: number;
  kind: string;
  name: string;
  payload: string;
}
export interface AnimClip {
  id: string;
  name: string;
  /** Owning character/object id. */
  owner: string;
  start_frame: number;
  end_frame: number;
  loop_mode: LoopMode;
  tracks: AnimTrack[];
  events: AnimEvent[];
}
export interface ClipStrip {
  id: string;
  clip_id: string;
  start_frame: number;
  duration_frames: number;
  offset_frames: number;
  speed: number;
  reverse: boolean;
  blend_in_frames: number;
  blend_out_frames: number;
  mode: AnimLayerMode;
  weight: number;
  muted: boolean;
}
export interface BlendTreeChild {
  clip: string;
  threshold: number;
}
export interface BlendTree {
  parameter: string;
  children: BlendTreeChild[];
}
export interface AnimState {
  id: string;
  name: string;
  clip: string | null;
  speed: number;
  loop_mode: LoopMode;
  blend_tree: BlendTree | null;
  /** Nominal state length for exit-time conditions. */
  duration_frames?: number;
  /** Graph layout position in the state machine editor. */
  x: number;
  y: number;
}
export type ConditionOp =
  | "Greater"
  | "Less"
  | "Equal"
  | "NotEqual"
  | "True"
  | "False"
  | "Triggered";
export interface TransitionCondition {
  parameter: string;
  op: ConditionOp;
  value: number;
}
export interface StateTransition {
  id: string;
  /** Source state id; null means any-state. */
  from: string | null;
  to: string;
  conditions: TransitionCondition[];
  duration_frames: number;
  /** Normalized exit time in [0, 1], or null for none. */
  exit_time: number | null;
  interruptible: boolean;
}
export interface StateMachine {
  id: string;
  name: string;
  character: string | null;
  /** Entry state id. */
  entry: string;
  states: AnimState[];
  transitions: StateTransition[];
}
export type AnimParameterKind = "Float" | "Bool" | "Trigger";
export interface AnimParameter {
  name: string;
  kind: AnimParameterKind;
  default_value: number;
  keys: { frame: number; value: number }[];
  trigger_frames: number[];
}
export interface AnimConstraint {
  id: string;
  kind: string;
  source: string;
  target: string;
  weight: number;
  offset: [number, number, number];
}
export interface AnimDriver {
  id: string;
  source_kind: string;
  source: string;
  target: string;
  scale: number;
  offset: number;
  min: number;
  max: number;
}
export interface ProceduralMotion {
  id: string;
  kind: string;
  target: string;
  amplitude: number;
  frequency_hz: number;
  seed: number;
  damping: number;
  stiffness: number;
}
export interface NestedSequence {
  id: string;
  name: string;
  start_frame: number;
  duration_frames: number;
  scene: string | null;
  offset_frames: number;
  speed: number;
  reverse: boolean;
}
export interface Shot {
  id: string;
  name: string;
  start_frame: number;
  /** End frame, exclusive. */
  end_frame: number;
  camera: string;
  transition: string;
  transition_frames: number;
}
export interface CurveAsset {
  id: string;
  name: string;
  /** Cubic bezier easing control points [x1, y1, x2, y2]. */
  easing: [number, number, number, number];
}
export interface RootMotionSettings {
  extract: boolean;
  apply_xz: boolean;
  apply_y: boolean;
  apply_rotation: boolean;
}
export interface AnimationSystem {
  layers: AnimLayer[];
  clips: AnimClip[];
  strips: ClipStrip[];
  state_machines: StateMachine[];
  parameters: AnimParameter[];
  events: AnimEvent[];
  constraints: AnimConstraint[];
  drivers: AnimDriver[];
  procedural: ProceduralMotion[];
  sequences: NestedSequence[];
  shots: Shot[];
  curve_assets: CurveAsset[];
  root_motion?: RootMotionSettings;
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

// ---- Wave 14: character acting system ------------------------
// Mirrors the core CharacterActingSystem serde JSON (field names
// and enum spellings exact). Project and Scene gain an optional
// `acting` field; absent/empty means no acting data (rm-core
// skip-serializes the empty system). Fields with serde defaults
// may be absent in project JSON, so most fields are optional
// here; normalizeActingSystem() in character.ts fills defaults
// for the editor view. A few sub-structs carry an index
// signature so extra core fields pass through untouched instead
// of failing type-checks.
export interface ActingScalarKey {
  frame: number;
  value: number;
}
export type RootMotionMode = "InPlace" | "WorldMotion" | "Extracted";
export interface LocomotionConfig {
  idle_clip?: string;
  walk_clip?: string;
  run_clip?: string;
  turn_clip?: string;
  stop_clip?: string;
  speed_keys?: ActingScalarKey[];
  direction_keys?: ActingScalarKey[];
  emotion_keys?: ActingScalarKey[];
  intensity_keys?: ActingScalarKey[];
  root_motion?: RootMotionMode;
  stride_scale?: number;
  walk_speed?: number;
  run_speed?: number;
  turn_threshold_deg?: number;
  slope_adaptation?: number;
  foot_planting?: boolean;
  foot_chains?: string[];
  ground_height_keys?: ActingScalarKey[];
}
export interface BlendSpaceSample {
  id: string;
  clip: string;
  x?: number;
  y?: number;
  speed?: number;
  direction?: number;
  emotion?: number;
  intensity?: number;
  playback_speed?: number;
}
export interface BlendSpace {
  id: string;
  dimensions?: number;
  samples?: BlendSpaceSample[];
}
export interface CharacterStateMachineConfig {
  movement_states?: string[];
  gesture_states?: string[];
  dialogue_states?: string[];
  interaction_states?: string[];
}
export interface GestureAssignment {
  id: string;
  kind: string;
  clip?: string | null;
  start_frame?: number;
  duration_frames?: number;
  weight?: number;
  bones?: string[];
  trigger?: string;
}
export interface InteractionAnchor {
  id: string;
  kind: string;
  position?: [number, number, number];
  target?: string | null;
  radius?: number;
}
export interface PropAttachment {
  id: string;
  object: string;
  socket: string;
  grip_pose?: string | null;
  attach_frame?: number;
  detach_frame?: number | null;
  grip_offset?: [number, number, number];
  grip_rotation_euler_deg?: [number, number, number];
  blend_frames?: number;
}
export interface ActingFacialChannel {
  name: string;
  kind?: string;
  min?: number;
  max?: number;
  default_value?: number;
  morph_target?: string | null;
  bone?: string | null;
  bone_axis?: [number, number, number];
  bone_range_deg?: number;
}
export interface ActingChannelValue {
  name: string;
  value: number;
}
export interface ExpressionPreset {
  id: string;
  name?: string;
  values?: ActingChannelValue[];
}
export interface VisemeKey {
  frame: number;
  viseme: string;
  weight?: number;
}
export interface LipSyncConfig {
  enabled?: boolean;
  source?: string;
  language?: string;
  smoothing?: number;
  jaw_scale?: number;
  confidence?: number;
  explicit_keys?: VisemeKey[];
  audio_energy_keys?: ActingScalarKey[];
}
export interface FaceObjectBinding {
  channel: string;
  object: string;
  axis?: string;
  scale?: number;
  offset?: number;
  follow_root?: boolean;
}
export interface FacialConfig {
  channels?: ActingFacialChannel[];
  expression_presets?: ExpressionPreset[];
  viseme_set?: string[];
  lip_sync?: LipSyncConfig;
  face_objects?: FaceObjectBinding[];
  jaw_bone?: string;
  head_bone?: string;
  eye_bones?: string[];
}
export interface EyeConfig {
  look_target?: string | null;
  look_at_camera?: boolean;
  head_weight?: number;
  eye_weight?: number;
  blink_interval_frames?: number;
  blink_duration_frames?: number;
  saccade_seed?: number;
  saccade_amplitude_deg?: number;
  blink_enabled?: boolean;
}
export interface EmotionLayer {
  id: string;
  emotion: string;
  start_frame?: number;
  duration_frames?: number;
  weight?: number;
  values?: ActingChannelValue[];
  micro_intensity?: number;
}
export interface DialogueActingConfig {
  auto_visemes?: boolean;
  auto_gestures?: boolean;
  gesture_kinds?: string[];
  emphasis_frames?: number[];
}
export interface CharacterLodConfig {
  level?: string;
  max_bones?: number;
  facial_enabled?: boolean;
  crowd?: boolean;
  distances?: [number, number, number];
}
export interface CharacterVariant {
  id?: string;
  material_tint?: Color;
  proportion_scale?: number;
  accessory_objects?: string[];
  [key: string]: unknown;
}
export interface SecondaryMotionHook {
  id?: string;
  kind?: string;
  bone?: string;
  object?: string | null;
  stiffness?: number;
  damping?: number;
  amplitude?: number;
  [key: string]: unknown;
}
export interface ContactShadowConfig {
  enabled?: boolean;
  radius?: number;
  opacity?: number;
  ground_height?: number;
  [key: string]: unknown;
}
export interface LocalizedVariant {
  language?: string;
  emotion?: string;
  gesture_kind?: string;
  subtitle_style?: string;
  [key: string]: unknown;
}
export interface CharacterProfile {
  id: string;
  character: string;
  rig?: string | null;
  locomotion?: LocomotionConfig | null;
  blend_space?: BlendSpace | null;
  state_machine?: CharacterStateMachineConfig;
  gestures?: GestureAssignment[];
  anchors?: InteractionAnchor[];
  props?: PropAttachment[];
  facial?: FacialConfig;
  eye?: EyeConfig;
  emotions?: EmotionLayer[];
  dialogue?: DialogueActingConfig;
  lod?: CharacterLodConfig;
  variant?: CharacterVariant | null;
  secondary_motion?: SecondaryMotionHook[];
  contact_shadow?: ContactShadowConfig;
  localized_variants?: LocalizedVariant[];
  notes?: string[];
}
export interface CrowdGroup {
  id: string;
  character: string;
  count?: number;
  spacing?: [number, number, number];
  origin?: [number, number, number];
  clip?: string;
  phase_step_frames?: number;
  speed_variation?: number;
  color_variation?: number;
  lod?: string;
  seed?: number;
  columns?: number;
}
export interface ClipLibraryEntry {
  id: string;
  name?: string;
  clip: string;
  character?: string | null;
  tags?: string[];
  duration_seconds?: number;
  source?: string;
  license?: string;
  preview_frame?: number;
  category?: string;
  rig_profile?: string;
}
export interface RetargetProfile {
  id?: string;
  category?: string;
  role_weights?: ActingChannelValue[];
  proportion_scaling?: boolean;
  root_motion?: boolean;
  in_place?: boolean;
  [key: string]: unknown;
}
export interface ActingBeat {
  id: string;
  kind: string;
  character: string;
  frame?: number;
  duration_frames?: number;
  label?: string;
  target?: string | null;
}
export interface ActingNote {
  id: string;
  character?: string | null;
  frame?: number;
  intent?: string;
  text?: string;
}
export interface CharacterActingSystem {
  schema_version?: number;
  profiles?: CharacterProfile[];
  crowd_groups?: CrowdGroup[];
  clip_library?: ClipLibraryEntry[];
  retarget_profiles?: RetargetProfile[];
  acting_beats?: ActingBeat[];
  notes?: ActingNote[];
}

// ---- Wave 15: deterministic simulation system ----------------
// Mirror of rm-core::sim (serde JSON). Absent/empty means no
// simulation; Rust remains authoritative for evaluation.

export type SimQuality = "Preview" | "Review" | "Final" | "LowResource";
export type SimBodyKind = "Dynamic" | "Kinematic" | "Static";

export type SimCollider =
  | { Sphere: { radius: number } }
  | { Box: { half_extents: Vec3 } }
  | { Capsule: { radius: number; half_height: number } }
  | { Plane: { normal: Vec3; offset: number } }
  | { Convex: { points: Vec3[] } }
  | { Mesh: { points: Vec3[] } };

export interface SimSettings {
  gravity?: Vec3;
  timestep?: number;
  substeps?: number;
  solver_iterations?: number;
  seed?: number;
  quality?: SimQuality;
  limits?: {
    max_bodies?: number;
    max_particles?: number;
    max_pairs?: number;
    max_steps?: number;
    max_memory_bytes?: number;
  };
  enabled?: boolean;
  debug_overlay?: boolean;
  sleep_speed?: number;
  sleep_time?: number;
}

export interface SimRigidBody {
  id: string;
  kind?: SimBodyKind;
  target?: string | null;
  position?: Vec3;
  rotation_euler_deg?: Vec3;
  velocity?: Vec3;
  angular_velocity?: Vec3;
  mass?: number;
  friction?: number;
  restitution?: number;
  linear_damping?: number;
  angular_damping?: number;
  gravity_scale?: number;
  collider?: SimCollider;
  layer?: number;
  mask?: number;
  ccd?: boolean;
  allow_sleep?: boolean;
  start_frame?: number;
  impulse?: Vec3;
  angular_impulse?: Vec3;
}

export interface SimJoint {
  id: string;
  kind: "Fixed" | "Hinge" | "Ball" | "Spring" | "Distance" | "Angular";
  body_a: string;
  body_b: string;
  anchor_a?: Vec3;
  anchor_b?: Vec3;
  axis?: Vec3;
  min_angle_deg?: number;
  max_angle_deg?: number;
  rest_length?: number;
  stiffness?: number;
  damping?: number;
  break_force?: number;
}

export interface SimForceField {
  id: string;
  kind: "Wind" | "Turbulence" | "Attractor" | "Vortex";
  center?: Vec3;
  direction?: Vec3;
  strength?: number;
  radius?: number;
  seed?: number;
  affects_soft?: boolean;
}

export interface SimTrigger {
  id: string;
  center?: Vec3;
  half_extents?: Vec3;
  event?: string;
}

export interface SimCloth {
  id: string;
  cols?: number;
  rows?: number;
  spacing?: number;
  origin?: Vec3;
  u_axis?: Vec3;
  v_axis?: Vec3;
  pins?: [number, number][];
  iterations?: number;
  damping?: number;
  wind_scale?: number;
  self_collision?: boolean;
  color?: Color;
  start_frame?: number;
}

export interface SimHair {
  id: string;
  roots?: Vec3[];
  segments?: number;
  segment_length?: number;
  direction?: Vec3;
  damping?: number;
  stiffness?: number;
  color?: Color;
  start_frame?: number;
}

export interface SimSoftBody {
  id: string;
  target?: string | null;
  position?: Vec3;
  velocity?: Vec3;
  radius?: number;
  stiffness?: number;
  damping?: number;
  squash?: number;
  color?: Color;
  start_frame?: number;
}

export interface SimEmitter {
  id: string;
  position?: Vec3;
  direction?: Vec3;
  spread_deg?: number;
  rate?: number;
  burst?: number;
  lifetime?: number;
  speed?: number;
  size?: number;
  end_size?: number;
  color?: Color;
  end_color?: Color;
  gravity_scale?: number;
  drag?: number;
  bounce?: number;
  collide?: boolean;
  seed?: number;
  start_frame?: number;
  duration_frames?: number;
  emissive?: number;
}

export interface SimDestruction {
  id: string;
  chunks?: string[];
  trigger_frame?: number;
  center?: Vec3;
  impulse?: number;
  seed?: number;
}

export interface SimTerrain {
  id: string;
  origin?: Vec3;
  cell_size?: number;
  cols?: number;
  rows?: number;
  heights?: number[];
}

export interface SimRagdollBone {
  body: string;
  bone: string;
  animated_position?: Vec3;
  animated_rotation_euler_deg?: Vec3;
  size?: Vec3;
  color?: Color;
}

export interface SimRagdoll {
  id: string;
  character?: string | null;
  bones?: SimRagdollBone[];
  start_frame?: number;
  recover_frame?: number;
  recover_duration_frames?: number;
}

export interface SimulationSystem {
  schema_version?: number;
  settings?: SimSettings;
  bodies?: SimRigidBody[];
  joints?: SimJoint[];
  force_fields?: SimForceField[];
  triggers?: SimTrigger[];
  cloths?: SimCloth[];
  hairs?: SimHair[];
  soft_bodies?: SimSoftBody[];
  emitters?: SimEmitter[];
  destruction?: SimDestruction[];
  terrains?: SimTerrain[];
  ragdolls?: SimRagdoll[];
  cache?: { key: string; frames: number; path: string } | null;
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
  /** Wave 12 unified animation system for this scene. */
  animation?: AnimationSystem;
  /** Wave 13 rigs for this scene. */
  rigs?: Rig[];
  /** Wave 14 character acting system for this scene. */
  acting?: CharacterActingSystem;
  /** Wave 15 simulation system for this scene. */
  simulation?: SimulationSystem;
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
  /** Wave 11 project-global material library. */
  textures?: TextureAsset[];
  materials?: NamedMaterial[];
  material_instances?: MaterialInstance[];
  /** Wave 12 unified animation (single-scene form; multi-scene: per scene). */
  animation?: AnimationSystem;
  /** Wave 13 rigs (single-scene form; multi-scene: per scene). */
  rigs?: Rig[];
  /** Wave 14 character acting (single-scene form; multi-scene: per scene). */
  acting?: CharacterActingSystem;
  /** Wave 15 simulation (single-scene form; multi-scene: per scene). */
  simulation?: SimulationSystem;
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
  | {
      type: "setObjectMaterialFull";
      id: string;
      material: Material;
      material_instance: string | null;
    }
  | { type: "setObjectMaterialInstance"; id: string; material_instance: string | null }
  | {
      type: "setMaterialLibrary";
      textures: TextureAsset[];
      materials: NamedMaterial[];
      material_instances: MaterialInstance[];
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
  // Wave 15: simulation edits (scene content; inScene-wrapped
  // on multi-scene projects, mirroring Rust).
  | { type: "setSimulation"; simulation: SimulationSystem }
  | { type: "upsertSimBody"; body: SimRigidBody }
  | { type: "deleteSimBody"; id: string }
  | { type: "upsertSimJoint"; joint: SimJoint }
  | { type: "upsertSimEmitter"; emitter: SimEmitter }
  | { type: "inScene"; scene: number; edit: Edit }
  | { type: "byUid"; uid: string; edit: Edit };
