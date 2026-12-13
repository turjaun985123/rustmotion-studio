// Wave 14 character acting — pure editor math over the
// CharacterActingSystem mirror in types.ts. Everything here is
// deterministic (no Date, no Math.random): blink/saccade/viseme
// previews must agree frame-for-frame between the panel, the
// tests and a re-render of the same project. Rust remains
// authoritative for acting evaluation; these helpers are the
// inspector preview (blend weights, lip-sync shape, envelopes).

import type {
  ActingBeat,
  ActingScalarKey,
  BlendSpaceSample,
  CharacterActingSystem,
  CharacterProfile,
  DialogueLine,
  EmotionLayer,
  GestureAssignment,
  Project,
  PropAttachment,
} from "./types";

/** Acting system with every list present (serde defaults filled). */
export interface NormalizedActingSystem {
  schema_version: number;
  profiles: CharacterProfile[];
  crowd_groups: NonNullable<CharacterActingSystem["crowd_groups"]>;
  clip_library: NonNullable<CharacterActingSystem["clip_library"]>;
  retarget_profiles: NonNullable<CharacterActingSystem["retarget_profiles"]>;
  acting_beats: ActingBeat[];
  notes: NonNullable<CharacterActingSystem["notes"]>;
}

export function normalizeActingSystem(
  input?: CharacterActingSystem | null,
): NormalizedActingSystem {
  return {
    schema_version: input?.schema_version ?? 1,
    profiles: input?.profiles ?? [],
    crowd_groups: input?.crowd_groups ?? [],
    clip_library: input?.clip_library ?? [],
    retarget_profiles: input?.retarget_profiles ?? [],
    acting_beats: input?.acting_beats ?? [],
    notes: input?.notes ?? [],
  };
}

/**
 * The acting system to show for a project view: the addressed
 * scene's system when the project is multi-scene and that scene
 * carries one, else the project-level (single-scene / mirrored)
 * system, else the first scene system found. Mirrors how
 * projectForScene falls back for look/animation.
 */
export function actingSystemForProject(
  project: Project,
  sceneIndex?: number,
): NormalizedActingSystem {
  const scenes = project.scenes ?? [];
  if (sceneIndex !== undefined && scenes[sceneIndex]?.acting) {
    return normalizeActingSystem(scenes[sceneIndex].acting);
  }
  if (project.acting) return normalizeActingSystem(project.acting);
  const sceneActing = scenes.find((scene) => scene.acting)?.acting;
  return normalizeActingSystem(sceneActing);
}

export function hasActingData(system: NormalizedActingSystem): boolean {
  return (
    system.profiles.length > 0 ||
    system.crowd_groups.length > 0 ||
    system.clip_library.length > 0 ||
    system.acting_beats.length > 0 ||
    system.notes.length > 0
  );
}

export interface CharacterSummary {
  profiles: number;
  crowdGroups: number;
  crowdMembers: number;
  clipLibrary: number;
  retargetProfiles: number;
  actingBeats: number;
  notes: number;
  gestures: number;
  props: number;
  facialChannels: number;
}

/** Counts across the whole acting system (panel summary line). */
export function characterSummary(
  project: Project,
  sceneIndex?: number,
): CharacterSummary {
  const system = actingSystemForProject(project, sceneIndex);
  return {
    profiles: system.profiles.length,
    crowdGroups: system.crowd_groups.length,
    crowdMembers: system.crowd_groups.reduce(
      (sum, group) => sum + Math.max(0, Math.round(group.count ?? 0)),
      0,
    ),
    clipLibrary: system.clip_library.length,
    retargetProfiles: system.retarget_profiles.length,
    actingBeats: system.acting_beats.length,
    notes: system.notes.length,
    gestures: system.profiles.reduce(
      (sum, profile) => sum + (profile.gestures?.length ?? 0),
      0,
    ),
    props: system.profiles.reduce(
      (sum, profile) => sum + (profile.props?.length ?? 0),
      0,
    ),
    facialChannels: system.profiles.reduce(
      (sum, profile) => sum + (profile.facial?.channels?.length ?? 0),
      0,
    ),
  };
}

function clamp01(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.min(1, Math.max(0, value));
}

/** Linear sample of frame-keyed scalars; clamps outside the keys. */
export function sampleActingKeys(
  keys: ActingScalarKey[] | undefined,
  frame: number,
  fallback = 0,
): number {
  if (!keys || keys.length === 0) return fallback;
  const sorted = [...keys].sort((a, b) => a.frame - b.frame);
  if (frame <= sorted[0].frame) return sorted[0].value;
  const last = sorted[sorted.length - 1];
  if (frame >= last.frame) return last.value;
  for (let i = 1; i < sorted.length; i += 1) {
    const a = sorted[i - 1];
    const b = sorted[i];
    if (frame <= b.frame) {
      const span = b.frame - a.frame;
      if (span <= 0) return b.value;
      const t = (frame - a.frame) / span;
      return a.value + (b.value - a.value) * t;
    }
  }
  return last.value;
}

export interface LocomotionState {
  speed: number;
  direction: number;
  emotion: number;
  intensity: number;
  /** Preview clip pick from speed (idle / walk / run bands). */
  clip: string;
}

/**
 * Locomotion readout at a frame. Clip bands mirror the core
 * movement-state thresholds (walk from 0.12, run from the
 * profile's run_speed, default 2.4); this is a preview label,
 * not the core blend evaluation.
 */
export function locomotionAt(
  profile: CharacterProfile,
  frame: number,
): LocomotionState {
  const loco = profile.locomotion ?? {};
  const speed = sampleActingKeys(loco.speed_keys, frame, 0);
  const clip =
    speed >= (loco.run_speed ?? 2.4)
      ? (loco.run_clip ?? loco.walk_clip ?? "")
      : speed >= 0.12
        ? (loco.walk_clip ?? "")
        : (loco.idle_clip ?? "");
  return {
    speed,
    direction: sampleActingKeys(loco.direction_keys, frame, 0),
    emotion: sampleActingKeys(loco.emotion_keys, frame, 0),
    intensity: sampleActingKeys(loco.intensity_keys, frame, 1),
    clip,
  };
}

/**
 * Blend-space query point, mirroring the core evaluation:
 * x = speed, y = direction / 90 + emotion (2D spaces).
 */
export function blendSpacePoint(
  profile: CharacterProfile,
  frame: number,
): { x: number; y: number } {
  const state = locomotionAt(profile, frame);
  return { x: state.speed, y: state.direction / 90 + state.emotion };
}

export interface BlendWeight {
  id: string;
  clip: string;
  weight: number;
}

/**
 * Inverse-distance blend-space weights (core formula above),
 * normalized to sum to 1. Empty input gives empty output; a
 * single sample always weighs 1.
 */
export function blendSpaceWeights(
  samples: BlendSpaceSample[],
  x: number,
  y: number,
): BlendWeight[] {
  if (samples.length === 0) return [];
  // Core formula: 1 / (0.05 + d^2), normalized, weights at or
  // below 0.001 dropped and the rest renormalized. Dropped
  // samples stay in the list with weight 0 so panel rows and
  // SVG dots keep their sample identity.
  const raw = samples.map((sample) => {
    const dx = (sample.x ?? sample.speed ?? 0) - x;
    const dy = (sample.y ?? sample.direction ?? 0) - y;
    return 1 / (0.05 + dx * dx + dy * dy);
  });
  const total = raw.reduce((sum, w) => sum + w, 0);
  const normalized = raw.map((w) => (total > 0 ? w / total : 0));
  const kept = normalized.map((w) => (w > 0.001 ? w : 0));
  const keptTotal = kept.reduce((sum, w) => sum + w, 0);
  return samples.map((sample, index) => ({
    id: sample.id,
    clip: sample.clip,
    weight: keptTotal > 0 ? kept[index] / keptTotal : 0,
  }));
}

export interface VisemeShape {
  viseme: string;
  /** Jaw opening in [0, 1]. */
  jaw: number;
}

// Viseme names and jaw openings mirror the core VISEME_SET /
// jaw_for_viseme table (rest aa ee oo mbp fv s kg ch td l r w).
const JAW_FOR_VISEME: Record<string, number> = {
  aa: 0.85,
  oo: 0.5,
  ee: 0.28,
  kg: 0.45,
  ch: 0.38,
  td: 0.34,
  s: 0.2,
  fv: 0.16,
  mbp: 0.02,
  l: 0.3,
  r: 0.3,
  w: 0.42,
  rest: 0,
};

const LATIN_VISEMES: Record<string, string> = {
  a: "aa",
  e: "ee",
  i: "ee",
  y: "ee",
  o: "oo",
  u: "oo",
  m: "mbp",
  b: "mbp",
  p: "mbp",
  f: "fv",
  v: "fv",
  s: "s",
  z: "s",
  x: "s",
  h: "s",
  k: "kg",
  g: "kg",
  q: "kg",
  c: "kg",
  j: "ch",
  t: "td",
  d: "td",
  n: "td",
  l: "l",
  r: "r",
  w: "w",
};

// Bangla letters by mouth shape, mirroring core viseme_for_unit.
const BANGLA_VISEMES: Record<string, string> = {
  "অ": "aa",
  "আ": "aa",
  "া": "aa",
  "ই": "ee",
  "ঈ": "ee",
  "এ": "ee",
  "ঐ": "ee",
  "য": "ee",
  "ি": "ee",
  "ী": "ee",
  "ে": "ee",
  "ৈ": "ee",
  "উ": "oo",
  "ঊ": "oo",
  "ও": "oo",
  "ঔ": "oo",
  "ু": "oo",
  "ূ": "oo",
  "ো": "oo",
  "ৌ": "oo",
  "ম": "mbp",
  "ব": "mbp",
  "প": "mbp",
  "ভ": "mbp",
  "ফ": "fv",
  "শ": "s",
  "ষ": "s",
  "স": "s",
  "হ": "s",
  "ক": "kg",
  "খ": "kg",
  "গ": "kg",
  "ঘ": "kg",
  "ঙ": "kg",
  "চ": "ch",
  "ছ": "ch",
  "জ": "ch",
  "ঝ": "ch",
  "ঞ": "ch",
  "ট": "td",
  "ঠ": "td",
  "ড": "td",
  "ঢ": "td",
  "ত": "td",
  "থ": "td",
  "দ": "td",
  "ধ": "td",
  "ণ": "td",
  "ন": "td",
  "ল": "l",
  "র": "r",
};

/**
 * Deterministic viseme preview for a dialogue line: the
 * speakable characters (letters and vowel signs, no spaces or
 * punctuation) are spread evenly over `progress` in [0, 1] and
 * the character under the playhead maps to a mouth shape.
 * `language` "bn" prefers the Bangla table, anything else the
 * Latin table; both tables are consulted so mixed lines work.
 * Empty/silent text is the rest shape.
 */
export function visemeAt(
  text: string,
  progress: number,
  language?: string,
): VisemeShape {
  const chars = [...text].filter((ch) => /[\p{L}\p{M}]/u.test(ch));
  if (chars.length === 0) return { viseme: "rest", jaw: 0 };
  const index = Math.min(
    chars.length - 1,
    Math.floor(clamp01(progress) * chars.length),
  );
  const ch = chars[index];
  const primary = language === "bn" ? BANGLA_VISEMES : LATIN_VISEMES;
  const secondary = language === "bn" ? LATIN_VISEMES : BANGLA_VISEMES;
  const viseme =
    primary[ch] ??
    primary[ch.toLowerCase()] ??
    secondary[ch] ??
    secondary[ch.toLowerCase()] ??
    "aa";
  return { viseme, jaw: JAW_FOR_VISEME[viseme] ?? 0 };
}

/**
 * Blink envelope in [0, 1]: a blink of `duration` frames starts
 * every `interval` frames (frame 0, interval, 2*interval, ...)
 * and follows a sine hump, so it is 0 at both ends and 1 in the
 * middle. Non-positive interval/duration disables blinking.
 */
export function blinkAt(
  frame: number,
  interval: number,
  duration: number,
): number {
  if (!(interval > 0) || !(duration > 0)) return 0;
  const phase = ((frame % interval) + interval) % interval;
  if (phase >= duration) return 0;
  return Math.sin((Math.PI * phase) / duration);
}

/**
 * Deterministic saccade offset in degrees: the gaze target
 * jumps to a new pseudo-random offset every 18 frames, hashed
 * from (seed, step) so the same frame always reads the same.
 */
export function saccadeAt(
  frame: number,
  seed: number,
  amplitudeDeg: number,
): { x: number; y: number } {
  if (!(amplitudeDeg > 0)) return { x: 0, y: 0 };
  const step = Math.floor(Math.max(0, frame) / 18);
  const hash = (salt: number) => {
    let h = (seed | 0) ^ Math.imul(step + 1, 0x9e3779b1) ^ salt;
    h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
    h ^= h >>> 13;
    return ((h >>> 0) / 0xffffffff) * 2 - 1;
  };
  return {
    x: hash(0x27d4eb2f) * amplitudeDeg,
    y: hash(0x165667b1) * amplitudeDeg * 0.5,
  };
}

export interface FacialSliderRow {
  name: string;
  kind: string;
  min: number;
  max: number;
  defaultValue: number;
  step: number;
  morphTarget: string | null;
  bone: string | null;
}

/** Slider rows for a profile's facial channels (defaults filled). */
export function facialSliderRows(profile: CharacterProfile): FacialSliderRow[] {
  return (profile.facial?.channels ?? []).map((channel) => {
    const min = channel.min ?? 0;
    const max = channel.max ?? 1;
    return {
      name: channel.name,
      kind: channel.kind ?? "",
      min,
      max,
      defaultValue: Math.min(
        max,
        Math.max(min, channel.default_value ?? min),
      ),
      step: Math.max(0.001, (max - min) / 100),
      morphTarget: channel.morph_target ?? null,
      bone: channel.bone ?? null,
    };
  });
}

export interface DialogueAtFrame {
  line: DialogueLine;
  /** Progress through the line in [0, 1]. */
  progress: number;
}

/** The dialogue line `character` speaks at `frame`, if any. */
export function dialogueAtFrame(
  dialogue: DialogueLine[],
  character: string,
  frame: number,
): DialogueAtFrame | null {
  const line = dialogue.find(
    (candidate) =>
      candidate.character === character &&
      frame >= candidate.start_frame &&
      frame < candidate.start_frame + Math.max(1, candidate.duration_frames),
  );
  if (!line) return null;
  return {
    line,
    progress: clamp01(
      (frame - line.start_frame) / Math.max(1, line.duration_frames),
    ),
  };
}

/** Smooth in/out envelope weight for a frame span in [0, 1]. */
export function spanEnvelope(
  frame: number,
  startFrame: number,
  durationFrames: number,
): number {
  if (!(durationFrames > 0)) return frame === startFrame ? 1 : 0;
  const local = (frame - startFrame) / durationFrames;
  if (local < 0 || local >= 1) return 0;
  const ramp = 0.18;
  const smooth = (t: number) => {
    const c = clamp01(t);
    return c * c * (3 - 2 * c);
  };
  if (local < ramp) return smooth(local / ramp);
  if (local > 1 - ramp) return smooth((1 - local) / ramp);
  return 1;
}

/** Gesture weight at a frame (authored weight x envelope). */
export function gestureWeightAt(
  gesture: GestureAssignment,
  frame: number,
): number {
  return (
    (gesture.weight ?? 1) *
    spanEnvelope(frame, gesture.start_frame ?? 0, gesture.duration_frames ?? 0)
  );
}

/** Emotion layer weight at a frame (authored weight x envelope). */
export function emotionWeightAt(layer: EmotionLayer, frame: number): number {
  return (
    (layer.weight ?? 1) *
    spanEnvelope(frame, layer.start_frame ?? 0, layer.duration_frames ?? 0)
  );
}

/** Whether a prop is attached at a frame (detach null = held on). */
export function propAttachedAt(prop: PropAttachment, frame: number): boolean {
  if (frame < (prop.attach_frame ?? 0)) return false;
  return prop.detach_frame == null || frame < prop.detach_frame;
}

/** Whether an acting beat covers a frame. */
export function beatActiveAt(beat: ActingBeat, frame: number): boolean {
  return spanEnvelope(frame, beat.frame ?? 0, beat.duration_frames ?? 0) > 0;
}
