// Write-all domain F (F13-F16): TypeScript mirror of
// crates/rm-web/src/write_f_interact.rs pure logic. Erasable
// type syntax only. Code-exists, unverified (write-only).
// XR parts are models only; no device claim.

export type MappingKind = "exact" | "approximated" | "unsupported";

export interface NodeMapping {
  threeType: string;
  rustmotionKind: string;
  mapping: MappingKind;
  loss: string;
}

export const THREE_NODE_MAPPINGS: NodeMapping[] = [
  { threeType: "Scene", rustmotionKind: "scene_root", mapping: "exact", loss: "" },
  { threeType: "Group", rustmotionKind: "group", mapping: "exact", loss: "" },
  { threeType: "Mesh", rustmotionKind: "mesh", mapping: "exact", loss: "" },
  { threeType: "SkinnedMesh", rustmotionKind: "skinned_mesh", mapping: "approximated", loss: "bind pose recomputed; morph targets capped" },
  { threeType: "InstancedMesh", rustmotionKind: "instanced_mesh", mapping: "exact", loss: "" },
  { threeType: "PerspectiveCamera", rustmotionKind: "camera", mapping: "exact", loss: "" },
  { threeType: "OrthographicCamera", rustmotionKind: "camera_ortho", mapping: "exact", loss: "" },
  { threeType: "DirectionalLight", rustmotionKind: "light_directional", mapping: "exact", loss: "" },
  { threeType: "PointLight", rustmotionKind: "light_point", mapping: "approximated", loss: "decay model differs; intensity rescaled" },
  { threeType: "SpotLight", rustmotionKind: "light_spot", mapping: "approximated", loss: "penumbra curve approximated" },
  { threeType: "AmbientLight", rustmotionKind: "light_ambient", mapping: "exact", loss: "" },
  { threeType: "HemisphereLight", rustmotionKind: "light_hemisphere", mapping: "approximated", loss: "ground colour folded into ambient term" },
  { threeType: "Sprite", rustmotionKind: "billboard", mapping: "exact", loss: "" },
  { threeType: "Line", rustmotionKind: "polyline", mapping: "approximated", loss: "line width is 1px on WebGL2 tier" },
  { threeType: "Points", rustmotionKind: "points", mapping: "exact", loss: "" },
  { threeType: "AudioListener", rustmotionKind: "unsupported", mapping: "unsupported", loss: "web audio graph is F17 scope; rewire manually" },
  { threeType: "LOD", rustmotionKind: "lod_group", mapping: "approximated", loss: "distance thresholds converted to screen-size" },
  { threeType: "Bone", rustmotionKind: "bone", mapping: "exact", loss: "" },
];

export function mapThreeNode(threeType: string): NodeMapping {
  return (
    THREE_NODE_MAPPINGS.find((m) => m.threeType === threeType) ?? {
      threeType: "unknown",
      rustmotionKind: "unsupported",
      mapping: "unsupported",
      loss: "unknown Three.js type; reported, not guessed",
    }
  );
}

export function mapThreeMaterial(
  material: string,
): { kind: string; mapping: MappingKind; loss: string } {
  switch (material) {
    case "MeshStandardMaterial":
      return { kind: "pbr_standard", mapping: "exact", loss: "" };
    case "MeshPhysicalMaterial":
      return { kind: "pbr_physical", mapping: "approximated", loss: "clearcoat/sheen approximated on WebGL2 tier" };
    case "MeshBasicMaterial":
      return { kind: "unlit", mapping: "exact", loss: "" };
    case "MeshLambertMaterial":
      return { kind: "pbr_standard", mapping: "approximated", loss: "per-vertex lighting becomes per-fragment" };
    case "MeshPhongMaterial":
      return { kind: "pbr_standard", mapping: "approximated", loss: "shininess converted to roughness" };
    case "MeshToonMaterial":
      return { kind: "toon", mapping: "approximated", loss: "gradient map steps preserved, outline separate" };
    case "ShaderMaterial":
    case "RawShaderMaterial":
      return { kind: "unsupported", mapping: "unsupported", loss: "custom GLSL must be ported to the material graph" };
    default:
      return { kind: "unsupported", mapping: "unsupported", loss: "unknown material type; reported, not guessed" };
  }
}

export function migrationSummary(mappings: MappingKind[]): {
  exact: number;
  approximated: number;
  unsupported: number;
  clean: boolean;
} {
  const summary = { exact: 0, approximated: 0, unsupported: 0, clean: false };
  for (const mapping of mappings) summary[mapping] += 1;
  summary.clean = summary.unsupported === 0;
  return summary;
}

export type AdapterPhase = "unmounted" | "mounting" | "mounted" | "updating" | "disposing" | "disposed";

export interface Adapter {
  phase: AdapterPhase;
  resources: string[];
  released: string[];
  mountCount: number;
}

export function newAdapter(): Adapter {
  return { phase: "unmounted", resources: [], released: [], mountCount: 0 };
}

export function adapterMount(adapter: Adapter, resources: string[]): string | null {
  if (adapter.phase === "mounted" || adapter.phase === "mounting") return null;
  if (adapter.phase === "disposed") return "wf_adapter_disposed_remount_new_instance";
  adapter.phase = "mounting";
  for (const resource of resources) {
    if (!adapter.resources.includes(resource)) adapter.resources.push(resource);
  }
  adapter.mountCount += 1;
  adapter.phase = "mounted";
  return null;
}

export function adapterDispose(adapter: Adapter): string[] {
  if (adapter.phase === "disposed") return [];
  adapter.phase = "disposing";
  const released = adapter.resources;
  adapter.resources = [];
  adapter.released.push(...released);
  adapter.phase = "disposed";
  return released;
}

export function diffProps(
  before: Record<string, string>,
  after: Record<string, string>,
): Array<{ key: string; reloadRequired: boolean }> {
  const keys = [...new Set([...Object.keys(before), ...Object.keys(after)])].sort();
  return keys
    .filter((key) => before[key] !== after[key])
    .map((key) => ({ key, reloadRequired: ["scene", "src", "tier"].includes(key) }));
}

export function hydrationPlan(wasm: boolean, tierSupported: boolean, reducedData: boolean): string[] {
  if (!wasm) return ["keep_poster", "reason_wasm_unavailable_named"];
  if (!tierSupported) return ["keep_poster", "reason_no_render_tier_named"];
  if (reducedData) return ["keep_poster_until_user_activates", "reason_save_data_named"];
  return ["load_wasm_core", "create_player_on_canvas", "swap_poster_for_canvas", "restore_focus_if_inside"];
}

export interface LatencyBudget {
  sampleToDispatchMs: number;
  dispatchToRenderMs: number;
  renderToPresentMs: number;
  budgetMs: number;
}

export function latencyTotal(budget: LatencyBudget): number {
  return budget.sampleToDispatchMs + budget.dispatchToRenderMs + budget.renderToPresentMs;
}

export function latencyOverBudgetStages(budget: LatencyBudget): string[] {
  const out: string[] = [];
  if (budget.sampleToDispatchMs * 4 > budget.budgetMs) out.push("sample_to_dispatch");
  if (budget.dispatchToRenderMs * 2 > budget.budgetMs) out.push("dispatch_to_render");
  if (budget.renderToPresentMs * 4 > budget.budgetMs) out.push("render_to_present");
  return out;
}

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface PickBox {
  id: string;
  min: Vec3;
  max: Vec3;
}

function rayAabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3): number | null {
  let tMin = 0;
  let tMax = Number.POSITIVE_INFINITY;
  const axes: Array<[number, number, number, number]> = [
    [origin.x, dir.x, min.x, max.x],
    [origin.y, dir.y, min.y, max.y],
    [origin.z, dir.z, min.z, max.z],
  ];
  for (const [o, d, lo, hi] of axes) {
    if (Math.abs(d) < 1e-8) {
      if (o < lo || o > hi) return null;
    } else {
      const inv = 1 / d;
      let t0 = (lo - o) * inv;
      let t1 = (hi - o) * inv;
      if (t0 > t1) [t0, t1] = [t1, t0];
      tMin = Math.max(tMin, t0);
      tMax = Math.min(tMax, t1);
      if (tMax < tMin) return null;
    }
  }
  return tMin;
}

export function pickBox(
  origin: Vec3,
  dir: Vec3,
  boxes: PickBox[],
): { id: string; distance: number } | null {
  let best: { id: string; distance: number } | null = null;
  for (const box of boxes) {
    const t = rayAabb(origin, dir, box.min, box.max);
    if (t !== null && (!best || t < best.distance)) best = { id: box.id, distance: t };
  }
  return best;
}

export function referenceSpaceChain(available: string[]): Array<[string, string]> {
  const chain: Array<[string, string]> = [
    ["bounded-floor", "room_scale_guardian"],
    ["local-floor", "floor_height_known_no_bounds"],
    ["local", "seated_origin_no_floor"],
    ["viewer", "head_locked_fallback_named"],
  ];
  return chain.filter(([name]) => available.includes(name));
}

export function comfortVignette(angularVelocityDegS: number, userStrength: number): number {
  const base = Math.min(1, Math.max(0, angularVelocityDegS / 90));
  return Math.min(0.85, Math.max(0, base * Math.min(1, Math.max(0, userStrength))));
}

export function boundaryState(distanceToEdgeM: number): string {
  if (distanceToEdgeM < 0) return "outside_pause";
  if (distanceToEdgeM < 0.35) return "near_edge";
  return "inside";
}

export function xrFramePlan(refreshHz: number, renderMs: number): { verdict: string; budgetMs: number } {
  const budgetMs = 1000 / Math.max(1, refreshHz);
  let verdict: string;
  if (renderMs <= budgetMs * 0.8) verdict = "within_budget";
  else if (renderMs <= budgetMs) verdict = "tight_reprojection_risk";
  else if (renderMs <= budgetMs * 2) verdict = "reproject_one_frame_drop_quality";
  else verdict = "missed_two_frames_pause_named";
  return { verdict, budgetMs };
}

export function xrFallbackGaps(sceneFeatures: string[]): string[] {
  const xrOnly: Array<[string, string]> = [
    ["hand_tracking", "pointer_and_keyboard_substitute"],
    ["room_scale", "orbit_camera_substitute"],
    ["passthrough", "background_plate_substitute"],
    ["eye_tracking", "gaze_feature_disabled_named"],
  ];
  return sceneFeatures
    .map((f) => xrOnly.find(([name]) => name === f)?.[1])
    .filter((gap): gap is string => gap !== undefined);
}
