// Wave 13 rigging engine & skinning — editor mirror of the
// rm-core rig model (serde JSON field names and enum spellings
// match exactly). Rust is authoritative; this module carries
// the types plus pure inspector math (bone tree, search,
// weight colors, IK target/weight sampling, pose envelopes).

export type SkinningMode = "LinearBlend" | "DualQuaternion";
export type RotationOrder = "Xyz" | "Xzy" | "Yxz" | "Yzx" | "Zxy" | "Zyx";
export type IkKind = "TwoBone" | "Fabrik" | "Ccd" | "FootPlant" | "HandTarget";
export type RigConstraintKind = "Parent" | "Point" | "Orient" | "Aim" | "Scale";

export interface JointLimit {
  min_deg: [number, number, number];
  max_deg: [number, number, number];
  stiffness: number;
  enabled: boolean;
}

export interface Bone {
  id: string;
  name: string;
  parent?: string | null;
  rest_translation: [number, number, number];
  rest_rotation: [number, number, number, number];
  rest_scale: [number, number, number];
  bind_translation: [number, number, number];
  bind_rotation: [number, number, number, number];
  inverse_bind?: number[] | null;
  length: number;
  role?: string;
  limits?: JointLimit | null;
  rotation_order: RotationOrder;
  tags?: string[];
}

export interface SkinBinding {
  mesh: string;
  joints: string[];
  max_influences: number;
}

export interface Socket {
  id: string;
  bone: string;
  translation: [number, number, number];
  rotation_euler_deg: [number, number, number];
  scale: [number, number, number];
  kind: string;
  target?: string | null;
}

export interface RigConstraint {
  id: string;
  kind: RigConstraintKind;
  bone: string;
  source_bone?: string | null;
  target_position?: [number, number, number] | null;
  aim_axis: [number, number, number];
  weight: number;
  order: number;
}

export interface TargetKey {
  frame: number;
  position: [number, number, number];
}

export interface ScalarKey {
  frame: number;
  value: number;
}

export interface IkChain {
  id: string;
  kind: IkKind;
  bones: string[];
  target: [number, number, number];
  target_keys?: TargetKey[];
  pole?: [number, number, number] | null;
  weight: number;
  weight_keys?: ScalarKey[];
  stretch_limit: number;
  iterations: number;
  ground_height?: number | null;
  ground_normal: [number, number, number];
  foot_offset: number;
  grip_pose?: string | null;
}

export interface PoseBone {
  bone: string;
  translation?: [number, number, number] | null;
  rotation_euler_deg?: [number, number, number] | null;
  scale?: [number, number, number] | null;
}

export interface RigPose {
  id: string;
  name: string;
  bones: PoseBone[];
  facial?: { name: string; value: number }[];
  thumbnail_svg?: string | null;
}

export interface PoseBlend {
  id: string;
  pose: string;
  start_frame: number;
  duration_frames: number;
  weight: number;
  mode: "Replace" | "Add";
}

export interface FacialChannel {
  name: string;
  kind: string;
  min: number;
  max: number;
  default_value: number;
  keys?: ScalarKey[];
  morph_target?: string | null;
  bone?: string | null;
  bone_axis: [number, number, number];
  bone_range_deg: number;
}

export interface Corrective {
  id: string;
  bone: string;
  axis: [number, number, number];
  angle_range_deg: [number, number];
  morph_target: string;
  max_weight: number;
}

export interface SpringBone {
  bone: string;
  stiffness: number;
  damping: number;
  gravity: [number, number, number];
}

export interface Rig {
  schema_version: number;
  id: string;
  name: string;
  character?: string | null;
  profile: string;
  bones: Bone[];
  skins?: SkinBinding[];
  skinning_mode: SkinningMode;
  weight_view_bone?: string | null;
  sockets?: Socket[];
  constraints?: RigConstraint[];
  ik_chains?: IkChain[];
  poses?: RigPose[];
  pose_blends?: PoseBlend[];
  facial_channels?: FacialChannel[];
  correctives?: Corrective[];
  spring_bones?: SpringBone[];
  lods?: { name: string; keep_bones?: string[]; max_bones: number }[];
}

export function normalizeRig(rig: Partial<Rig> | undefined | null): Rig {
  const base = (rig ?? {}) as Rig;
  return {
    schema_version: base.schema_version ?? 1,
    id: base.id ?? "",
    name: base.name ?? "",
    character: base.character ?? null,
    profile: base.profile ?? "generic",
    bones: base.bones ?? [],
    skins: base.skins ?? [],
    skinning_mode: base.skinning_mode ?? "LinearBlend",
    weight_view_bone: base.weight_view_bone ?? null,
    sockets: base.sockets ?? [],
    constraints: base.constraints ?? [],
    ik_chains: base.ik_chains ?? [],
    poses: base.poses ?? [],
    pose_blends: base.pose_blends ?? [],
    facial_channels: base.facial_channels ?? [],
    correctives: base.correctives ?? [],
    spring_bones: base.spring_bones ?? [],
    lods: base.lods ?? [],
  };
}

export interface BoneTreeRow {
  bone: Bone;
  depth: number;
  hasChildren: boolean;
}

/** Depth-first bone tree rows in authored sibling order. */
export function boneTreeRows(rig: Rig): BoneTreeRow[] {
  const children = new Map<string, Bone[]>();
  const roots: Bone[] = [];
  const ids = new Set(rig.bones.map((b) => b.id));
  for (const bone of rig.bones) {
    if (bone.parent && ids.has(bone.parent)) {
      const list = children.get(bone.parent) ?? [];
      list.push(bone);
      children.set(bone.parent, list);
    } else {
      roots.push(bone);
    }
  }
  const rows: BoneTreeRow[] = [];
  const visit = (bone: Bone, depth: number) => {
    const kids = children.get(bone.id) ?? [];
    rows.push({ bone, depth, hasChildren: kids.length > 0 });
    for (const kid of kids) visit(kid, depth + 1);
  };
  for (const root of roots) visit(root, 0);
  return rows;
}

/** Case-insensitive bone search over id/name/role. */
export function filterBones(rows: BoneTreeRow[], query: string): BoneTreeRow[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return rows;
  return rows.filter(
    (row) =>
      row.bone.id.toLowerCase().includes(needle) ||
      row.bone.name.toLowerCase().includes(needle) ||
      (row.bone.role ?? "").toLowerCase().includes(needle),
  );
}

const ROLE_PATTERNS: [RegExp, string][] = [
  [/hips?|pelvis/, "hips"],
  [/spine02|chest/, "chest"],
  [/spine/, "spine"],
  [/neck/, "neck"],
  [/head/, "head"],
  [/upperarm|uparm/, "upper_arm"],
  [/forearm|lowerarm/, "forearm"],
  [/hand/, "hand"],
  [/leg01|upperleg|thigh|upleg/, "upper_leg"],
  [/leg02|lowerleg|shin|calf/, "lower_leg"],
  [/foot02|toe/, "toe"],
  [/foot/, "foot"],
  [/tail/, "tail"],
  [/jaw/, "jaw"],
  [/eye/, "eye"],
  [/wing/, "wing"],
  [/root/, "root"],
];

/** Mirror of the Rust role detection (display only). */
export function detectRole(name: string): string {
  const normalized = name
    .toLowerCase()
    .replace(/^(mixamorig:|b_|def-|bone_)/, "")
    .replace(/[_.\-]\d+$/, "");
  const side = normalized.includes("left")
    ? "left_"
    : normalized.includes("right")
      ? "right_"
      : "";
  for (const [pattern, role] of ROLE_PATTERNS) {
    if (pattern.test(normalized)) {
      const sided = [
        "upper_arm",
        "forearm",
        "hand",
        "upper_leg",
        "lower_leg",
        "foot",
        "toe",
        "eye",
        "wing",
      ].includes(role);
      return sided && side ? `${side}${role}` : role;
    }
  }
  return "";
}

/** Skin-weight heat color, matching rm-core `weight_color`. */
export function weightColor(weight: number): [number, number, number, number] {
  const w = Math.min(1, Math.max(0, weight));
  const stops: [number, number, number][] = [
    [0.05, 0.1, 0.55],
    [0.0, 0.75, 0.95],
    [0.1, 0.85, 0.25],
    [0.98, 0.85, 0.1],
    [0.95, 0.15, 0.1],
  ];
  const scaled = w * 4;
  const index = Math.min(3, Math.floor(scaled));
  const t = scaled - index;
  const a = stops[index];
  const b = stops[index + 1];
  return [
    a[0] + (b[0] - a[0]) * t,
    a[1] + (b[1] - a[1]) * t,
    a[2] + (b[2] - a[2]) * t,
    1,
  ];
}

export function weightColorCss(weight: number): string {
  const [r, g, b] = weightColor(weight);
  return `rgb(${Math.round(r * 255)}, ${Math.round(g * 255)}, ${Math.round(b * 255)})`;
}

function smoothstep(t: number): number {
  const clamped = Math.min(1, Math.max(0, t));
  return clamped * clamped * (3 - 2 * clamped);
}

export function scalarAt(keys: ScalarKey[] | undefined, frame: number, fallback: number): number {
  if (!keys || keys.length === 0) return fallback;
  const sorted = [...keys].sort((a, b) => a.frame - b.frame);
  if (frame <= sorted[0].frame) return sorted[0].value;
  if (frame >= sorted[sorted.length - 1].frame) return sorted[sorted.length - 1].value;
  for (let i = 0; i + 1 < sorted.length; i++) {
    const a = sorted[i];
    const b = sorted[i + 1];
    if (frame >= a.frame && frame <= b.frame) {
      const t = smoothstep((frame - a.frame) / Math.max(1, b.frame - a.frame));
      return a.value + (b.value - a.value) * t;
    }
  }
  return fallback;
}

export function ikTargetAt(
  chain: IkChain,
  frame: number,
): [number, number, number] {
  const keys = chain.target_keys ?? [];
  let target = chain.target;
  if (keys.length > 0) {
    const sorted = [...keys].sort((a, b) => a.frame - b.frame);
    if (frame <= sorted[0].frame) {
      target = sorted[0].position;
    } else if (frame >= sorted[sorted.length - 1].frame) {
      target = sorted[sorted.length - 1].position;
    } else {
      for (let i = 0; i + 1 < sorted.length; i++) {
        const a = sorted[i];
        const b = sorted[i + 1];
        if (frame >= a.frame && frame <= b.frame) {
          const t = smoothstep((frame - a.frame) / Math.max(1, b.frame - a.frame));
          target = [
            a.position[0] + (b.position[0] - a.position[0]) * t,
            a.position[1] + (b.position[1] - a.position[1]) * t,
            a.position[2] + (b.position[2] - a.position[2]) * t,
          ];
          break;
        }
      }
    }
  }
  if (chain.kind === "FootPlant" && chain.ground_height != null) {
    return [target[0], chain.ground_height + chain.foot_offset, target[2]];
  }
  return target;
}

export function ikWeightAt(chain: IkChain, frame: number): number {
  return Math.min(1, Math.max(0, scalarAt(chain.weight_keys, frame, chain.weight)));
}

export function poseBlendWeightAt(blend: PoseBlend, frame: number): number {
  if (
    blend.duration_frames === 0 ||
    frame < blend.start_frame ||
    frame >= blend.start_frame + blend.duration_frames
  ) {
    return 0;
  }
  const local = (frame - blend.start_frame) / blend.duration_frames;
  const ramp = 0.2;
  const envelope =
    local < ramp
      ? smoothstep(local / ramp)
      : local > 1 - ramp
        ? smoothstep((1 - local) / ramp)
        : 1;
  return Math.min(1, Math.max(0, blend.weight * envelope));
}

export function facialValueAt(channel: FacialChannel, frame: number): number {
  const value = scalarAt(channel.keys, frame, channel.default_value);
  return Math.min(channel.max, Math.max(channel.min, value));
}

export interface RigSummary {
  bones: number;
  roots: number;
  maxDepth: number;
  ikChains: number;
  poses: number;
  sockets: number;
  constraints: number;
  facialChannels: number;
  limitedBones: number;
  mappedRoles: number;
}

export function rigSummary(rig: Rig): RigSummary {
  const rows = boneTreeRows(rig);
  return {
    bones: rig.bones.length,
    roots: rows.filter((row) => row.depth === 0).length,
    maxDepth: rows.reduce((max, row) => Math.max(max, row.depth), 0),
    ikChains: (rig.ik_chains ?? []).length,
    poses: (rig.poses ?? []).length,
    sockets: (rig.sockets ?? []).length,
    constraints: (rig.constraints ?? []).length,
    facialChannels: (rig.facial_channels ?? []).length,
    limitedBones: rig.bones.filter((bone) => bone.limits?.enabled).length,
    mappedRoles: rig.bones.filter(
      (bone) => (bone.role ?? detectRole(bone.name)) !== "",
    ).length,
  };
}
