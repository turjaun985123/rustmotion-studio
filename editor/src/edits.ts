import { validateKeys } from "./curves";
import { hasScenes, totalDuration } from "./scenes";
import { componentKindName, identityTransform, nodeKindName } from "./nodes";
import {
  normalizeLights,
  normalizeLook,
  normalizeMaterial,
  type Edit,
  type Lights,
  type LookSettings,
  type NodeComponent,
  type PrefabDef,
  type Project,
  type Scene,
  type SceneNode,
  type WordTiming,
} from "./types";

// Demo-mode edit application: mirrors rm-editor-bridge::apply_edit
// operation for operation, in-memory. The Tauri app never uses
// this — it sends the same Edit JSON to Rust, which validates.
// Demo mode applies the same structural rules it can check cheaply
// (index range, split inside clip, non-empty dialogue text) and
// throws with the same style of message.

function clone(project: Project): Project {
  return JSON.parse(JSON.stringify(project)) as Project;
}

function checkIndex(len: number, index: number, what: string): void {
  if (index < 0 || index >= len) {
    throw new Error(`${what} index ${index} out of range (${len} items)`);
  }
}

function shiftWords(words: WordTiming[], delta: number): void {
  for (const word of words) {
    word.start_frame = Math.max(0, word.start_frame + delta);
    word.end_frame = Math.max(0, word.end_frame + delta);
  }
}

function uniqueId(base: string, project: Project): string {
  const taken = (id: string) =>
    project.audio_clips.some((c) => c.id === id) ||
    project.layers.some((l) => l.id === id) ||
    project.objects.some((o) => o.id === id) ||
    project.characters.some((c) => c.id === id);
  if (!taken(base)) return base;
  for (let n = 2; ; n += 1) {
    const candidate = `${base}-${n}`;
    if (!taken(candidate)) return candidate;
  }
}

// ---- Format v4: scenes, uids ------------------------------------
//
// Entity edits inside a scene are wrapped in `inScene` (scene-
// local index/id addressing) or `byUid` (stable entity ID; the
// inner index is rewritten to the entity with that uid). Scene
// edits on a v3 project first wrap the top-level content as
// scene 1.
// After any v4 edit the top-level arrays mirror scene 0 and
// `duration_frames` mirrors the computed sequence total.

type SceneEdit = Extract<
  Edit,
  {
    type:
      | "addScene"
      | "removeScene"
      | "reorderScene"
      | "duplicateScene"
      | "renameScene"
      | "setSceneDuration"
      | "setSequenceTransition";
  }
>;

function isSceneEdit(edit: Edit): edit is SceneEdit {
  return (
    edit.type === "addScene" ||
    edit.type === "removeScene" ||
    edit.type === "reorderScene" ||
    edit.type === "duplicateScene" ||
    edit.type === "renameScene" ||
    edit.type === "setSceneDuration" ||
    edit.type === "setSequenceTransition"
  );
}

function collectUids(value: unknown, into: Set<string>): void {
  if (Array.isArray(value)) {
    for (const item of value) collectUids(item, into);
  } else if (value !== null && typeof value === "object") {
    const record = value as Record<string, unknown>;
    if (typeof record.uid === "string") into.add(record.uid);
    for (const item of Object.values(record)) collectUids(item, into);
  }
}

function freshUid(base: string, taken: Set<string>): string {
  if (!taken.has(base)) return base;
  for (let n = 2; ; n += 1) {
    const candidate = `${base}-${n}`;
    if (!taken.has(candidate)) return candidate;
  }
}

function newUid(project: Project, base: string): string {
  const taken = new Set<string>();
  collectUids(project, taken);
  return freshUid(base, taken);
}

/**
 * Give every `uid` inside a copied subtree a fresh value (used by
 * duplicate/split so copies never share identity with the
 * original) and rewrite `parent` references that pointed at a
 * copied group/entity uid.
 */
function refreshUids<T>(copy: T, project: Project): T {
  const taken = new Set<string>();
  collectUids(project, taken);
  const remap = new Map<string, string>();
  const assign = (value: unknown): void => {
    if (Array.isArray(value)) {
      value.forEach(assign);
    } else if (value !== null && typeof value === "object") {
      const record = value as Record<string, unknown>;
      if (typeof record.uid === "string") {
        const fresh = freshUid(`${record.uid}-copy`, taken);
        taken.add(fresh);
        remap.set(record.uid, fresh);
        record.uid = fresh;
      }
      Object.values(record).forEach(assign);
    }
  };
  assign(copy);
  const fixParents = (value: unknown): void => {
    if (Array.isArray(value)) {
      value.forEach(fixParents);
    } else if (value !== null && typeof value === "object") {
      const record = value as Record<string, unknown>;
      if (typeof record.parent === "string" && remap.has(record.parent)) {
        record.parent = remap.get(record.parent);
      }
      Object.values(record).forEach(fixParents);
    }
  };
  fixParents(copy);
  return copy;
}

function uniqueSceneId(project: Project, base: string): string {
  const taken = new Set((project.scenes ?? []).map((scene) => scene.id));
  if (!taken.has(base)) return base;
  for (let n = 2; ; n += 1) {
    const candidate = `${base}-${n}`;
    if (!taken.has(candidate)) return candidate;
  }
}

/** Wrap v3 top-level content as scene 1 (migration to v4). */
function ensureScenes(next: Project): Scene[] {
  if (hasScenes(next)) return next.scenes as Scene[];
  const scene: Scene = {
    uid: newUid(next, "scene"),
    id: uniqueSceneId(next, "scene-1"),
    name: "Scene 1",
    duration_frames: next.duration_frames,
    background: next.background,
    camera: next.camera,
    lights: next.lights,
    objects: next.objects,
    tracks: next.tracks,
    characters: next.characters,
    actions: next.actions,
    camera_track: next.camera_track,
    audio_clips: next.audio_clips,
    dialogue: next.dialogue,
    subtitle_cues: next.subtitle_cues,
    layers: next.layers,
    transitions: next.transitions,
    groups: [],
    nodes: next.nodes ?? [],
    active_layers: next.active_layers ?? [],
    look: next.look,
  };
  next.scenes = [scene];
  next.sequence_transitions = next.sequence_transitions ?? [];
  next.assets = next.assets ?? [];
  if (next.format_version < 4) next.format_version = 4;
  return next.scenes;
}

/** Top-level arrays mirror scene 0; duration mirrors the total. */
function syncMirror(next: Project): void {
  if (!hasScenes(next)) return;
  const first = (next.scenes as Scene[])[0];
  next.background = first.background;
  next.camera = first.camera;
  next.lights = first.lights;
  next.objects = first.objects;
  next.tracks = first.tracks;
  next.characters = first.characters;
  next.actions = first.actions;
  next.camera_track = first.camera_track;
  next.audio_clips = first.audio_clips;
  next.dialogue = first.dialogue;
  next.subtitle_cues = first.subtitle_cues;
  next.layers = first.layers;
  next.transitions = first.transitions;
  next.nodes = first.nodes ?? [];
  next.active_layers = first.active_layers ?? [];
  next.look = first.look;
  next.duration_frames = totalDuration(next);
  if (next.format_version < 4) next.format_version = 4;
}

function resolveSceneIndex(next: Project, edit: { index: number }): number {
  const scenes = next.scenes as Scene[];
  checkIndex(scenes.length, edit.index, "scene");
  return edit.index;
}

function applySceneEdit(next: Project, edit: SceneEdit): void {
  const scenes = ensureScenes(next);
  switch (edit.type) {
    case "addScene": {
      if (scenes.some((scene) => scene.id === edit.id)) {
        throw new Error(`scene id '${edit.id}' already exists`);
      }
      const duration = Math.round(edit.duration_frames);
      if (duration < 1) throw new Error("scene duration must be at least 1 frame");
      const source = scenes[scenes.length - 1];
      const scene: Scene = {
        uid: newUid(next, "scene"),
        id: edit.id,
        name: `Scene ${scenes.length + 1}`,
        duration_frames: duration,
        // Inherit look/camera from the previous scene.
        background: JSON.parse(JSON.stringify(source.background)) as Scene["background"],
        camera: JSON.parse(JSON.stringify(source.camera)) as Scene["camera"],
        lights: JSON.parse(JSON.stringify(source.lights ?? {})) as Scene["lights"],
        objects: [],
        tracks: [],
        characters: [],
        actions: [],
        camera_track: null,
        audio_clips: [],
        dialogue: [],
        subtitle_cues: [],
        layers: [],
        transitions: [],
        groups: [],
        nodes: [],
        active_layers: [],
        look: JSON.parse(JSON.stringify(source.look ?? normalizeLook())) as Scene["look"],
      };
      scenes.push(scene);
      break;
    }
    case "removeScene": {
      const index = resolveSceneIndex(next, edit);
      if (scenes.length <= 1) throw new Error("cannot delete the only scene");
      scenes.splice(index, 1);
      // Transitions touching the removed scene are dropped;
      // later indices shift down (mirrors the Rust bridge).
      next.sequence_transitions = (next.sequence_transitions ?? []).flatMap(
        (t) => {
          if (t.after_scene === index || t.after_scene + 1 === index) return [];
          return [t.after_scene > index ? { ...t, after_scene: t.after_scene - 1 } : t];
        },
      );
      break;
    }
    case "reorderScene": {
      checkIndex(scenes.length, edit.from, "scene");
      checkIndex(scenes.length, edit.to, "scene");
      // Transitions survive only if the same scene pair stays
      // adjacent in the same order (mirrors the Rust bridge).
      const pairs = (next.sequence_transitions ?? [])
        .filter((t) => t.after_scene + 1 < scenes.length)
        .map((t) => ({
          a: scenes[t.after_scene].id,
          b: scenes[t.after_scene + 1].id,
          t,
        }));
      const [moved] = scenes.splice(edit.from, 1);
      scenes.splice(edit.to, 0, moved);
      next.sequence_transitions = pairs.flatMap(({ a, b, t }) => {
        const pos = scenes.findIndex((scene) => scene.id === a);
        return pos >= 0 && scenes[pos + 1]?.id === b
          ? [{ ...t, after_scene: pos }]
          : [];
      });
      break;
    }
    case "duplicateScene": {
      const index = resolveSceneIndex(next, edit);
      const copy = refreshUids(
        JSON.parse(JSON.stringify(scenes[index])) as Scene,
        next,
      );
      copy.id = uniqueSceneId(next, `${scenes[index].id}-copy`);
      copy.name = `${scenes[index].name} copy`;
      if (scenes.some((scene) => scene.name === copy.name)) {
        let n = 2;
        while (scenes.some((scene) => scene.name === `${copy.name} ${n}`)) n += 1;
        copy.name = `${copy.name} ${n}`;
      }
      scenes.splice(index + 1, 0, copy);
      next.sequence_transitions = (next.sequence_transitions ?? []).map((t) =>
        t.after_scene > index ? { ...t, after_scene: t.after_scene + 1 } : t,
      );
      break;
    }
    case "renameScene": {
      const index = resolveSceneIndex(next, edit);
      const name = edit.name.trim();
      if (name.length === 0) throw new Error("scene name must not be empty");
      scenes[index].name = name;
      break;
    }
    case "setSceneDuration": {
      const index = resolveSceneIndex(next, edit);
      const duration = Math.round(edit.duration_frames);
      if (duration < 1) throw new Error("scene duration must be at least 1 frame");
      scenes[index].duration_frames = duration;
      break;
    }
    case "setSequenceTransition": {
      checkIndex(scenes.length, edit.after_scene, "scene");
      const kept = (next.sequence_transitions ?? []).filter(
        (t) => t.after_scene !== edit.after_scene,
      );
      if (edit.kind !== null) {
        if (edit.duration_frames < 1) {
          throw new Error("transition duration must be at least 1 frame");
        }
        kept.push({
          uid: newUid(next, "transition"),
          after_scene: edit.after_scene,
          kind: edit.kind,
          duration_frames: edit.duration_frames,
          direction: edit.direction,
        });
        kept.sort((a, b) => a.after_scene - b.after_scene);
      }
      next.sequence_transitions = kept;
      break;
    }
  }
}

/**
 * Resolve a `byUid` edit: find the entity with that uid across
 * scenes (or the top level of a v3 project) and rewrite the
 * inner edit's index/id to address it, scene-locally.
 */
function resolveByUid(
  next: Project,
  uid: string,
  inner: Edit,
): { scene: number; edit: Edit } {
  const views: { scene: number; view: Project | Scene }[] = hasScenes(next)
    ? (next.scenes as Scene[]).map((scene, i) => ({ scene: i, view: scene }))
    : [{ scene: 0, view: next }];
  const lists = (view: Project | Scene) =>
    ({
      Action: view.actions,
      Audio: view.audio_clips,
      Dialogue: view.dialogue,
      Cue: view.subtitle_cues,
      Layer: view.layers,
    }) as Record<string, { uid?: string }[]>;
  const e = inner as { type: string };
  for (const { scene, view } of views) {
    for (const [suffix, list] of Object.entries(lists(view))) {
      if (e.type.endsWith(suffix)) {
        const index = list.findIndex((item) => item.uid === uid);
        if (index >= 0) return { scene, edit: { ...inner, index } as Edit };
      }
    }
    if (
      e.type === "setObjectTransform" ||
      e.type === "setObjectColor" ||
      e.type === "setObjectMaterial" ||
      e.type === "setObjectMaterialFull" ||
      e.type === "setObjectMaterialInstance"
    ) {
      const object = view.objects.find((o) => o.uid === uid);
      if (object) return { scene, edit: { ...inner, id: object.id } as Edit };
    }
    if (e.type === "setCharacterTransform") {
      const character = view.characters.find((c) => c.uid === uid);
      if (character) return { scene, edit: { ...inner, id: character.id } as Edit };
    }
    if (
      e.type === "deleteNode" ||
      e.type === "duplicateNode" ||
      e.type === "setNodeTransform" ||
      e.type === "reparentNode" ||
      e.type === "ungroupNode" ||
      e.type === "setNodeFlags" ||
      e.type === "tagNode" ||
      e.type === "setNodeLayers" ||
      e.type === "setNodeMetadata" ||
      e.type === "renameNode" ||
      e.type === "setNodeComponent" ||
      e.type === "removeNodeComponent"
    ) {
      const node = (view.nodes ?? []).find((n) => n.uid === uid);
      if (node) return { scene, edit: { ...inner, uid } as Edit };
    }
  }
  if (inner.type === "deletePrefab") {
    const prefab = (next.prefabs ?? []).find((p) => p.uid === uid);
    if (prefab) return { scene: 0, edit: { ...inner, id: prefab.id } };
  }
  throw new Error(`unknown entity uid '${uid}'`);
}

// Wave 3 range checks, mirroring rm-core Project::validate so
// demo mode rejects what the Rust bridge would reject.
function checkUnit(value: number, what: string): void {
  if (!Number.isFinite(value) || value < 0 || value > 1) {
    throw new Error(`${what} must be in [0, 1]`);
  }
}
function checkColor(color: { r: number; g: number; b: number; a: number }, what: string): void {
  for (const c of [color.r, color.g, color.b, color.a]) checkUnit(c, what);
}
function validateLook(look: LookSettings): void {
  const bad = () => {
    throw new Error("look settings out of range (exposure/saturation/contrast/gamma/vignette/bloom)");
  };
  if (!Number.isFinite(look.exposure) || look.exposure <= 0) bad();
  if (!Number.isFinite(look.saturation) || look.saturation < 0) bad();
  if (!Number.isFinite(look.contrast) || look.contrast < 0) bad();
  for (const v of [look.lift, look.gain]) {
    if (![v.x, v.y, v.z].every(Number.isFinite)) bad();
  }
  if (![look.gamma.x, look.gamma.y, look.gamma.z].every((c) => Number.isFinite(c) && c > 0)) bad();
  checkUnit(look.vignette, "vignette");
  if (!Number.isFinite(look.bloom.threshold) || look.bloom.threshold < 0) bad();
  if (!Number.isFinite(look.bloom.intensity) || look.bloom.intensity < 0) bad();
  if (!Number.isFinite(look.bloom.radius) || look.bloom.radius < 0.5 || look.bloom.radius > 8) bad();
  if (look.fog) {
    checkColor(look.fog.color, "fog color");
    if (
      !Number.isFinite(look.fog.near) ||
      !Number.isFinite(look.fog.far) ||
      look.fog.near < 0 ||
      look.fog.far <= look.fog.near ||
      !Number.isFinite(look.fog.density) ||
      look.fog.density < 0
    ) {
      throw new Error("fog settings invalid (need 0 <= near < far, density >= 0)");
    }
  }
  // Wave 11 post ranges (mirror rm-core validate_look_and_lights).
  const range = (value: number, lo: number, hi: number, what: string) => {
    if (!Number.isFinite(value) || value < lo || value > hi) {
      throw new Error(`${what} must be in [${lo}, ${hi}]`);
    }
  };
  range(look.temperature, -1, 1, "temperature");
  range(look.tint, -1, 1, "tint");
  range(look.highlight_rolloff, 0, 2, "highlight_rolloff");
  if (!Number.isFinite(look.white_point) || look.white_point < 0) bad();
  if (look.environment) {
    range(look.environment.intensity ?? 1, 0, 16, "environment intensity");
    range(look.environment.irradiance_strength ?? 1, 0, 4, "irradiance_strength");
  }
  if (look.dof.enabled) {
    if (!(look.dof.focus_distance > 0)) throw new Error("dof focus_distance must be > 0");
    range(look.dof.aperture, 0.7, 22, "dof aperture");
    range(look.dof.max_blur, 0, 1, "dof max_blur");
  }
  if (look.motion_blur_settings.enabled) {
    range(look.motion_blur_settings.shutter_angle, 1, 360, "shutter_angle");
    range(look.motion_blur_settings.samples, 2, 16, "motion blur samples");
  }
  if (look.ssao.enabled && ![4, 8, 16, 32].includes(look.ssao.samples)) {
    throw new Error("ssao samples must be 4, 8, 16 or 32");
  }
  range(look.lens.grain_amount, 0, 1, "grain_amount");
  range(look.lens.chromatic_aberration, 0, 1, "chromatic_aberration");
  range(look.lens.distortion, -1, 1, "distortion");
  range(look.shadow.contact_strength, 0, 1, "contact_strength");
  range(look.shadow.pcf_radius, 0, 3, "pcf_radius");
  const seen = new Set<string>();
  for (const entry of look.post_stack) {
    if (seen.has(entry.effect)) {
      throw new Error(`[post_stack_duplicate] post stack lists ${entry.effect} twice`);
    }
    seen.add(entry.effect);
  }
}

function validateMaterialV2(material: ReturnType<typeof normalizeMaterial>): void {
  const range = (value: number, lo: number, hi: number, what: string) => {
    if (!Number.isFinite(value) || value < lo || value > hi) {
      throw new Error(`[material_value_out_of_range] ${what} must be in [${lo}, ${hi}]`);
    }
  };
  range(material.metallic, 0, 1, "metallic");
  range(material.roughness, 0, 1, "roughness");
  range(material.clearcoat, 0, 1, "clearcoat");
  range(material.clearcoat_roughness, 0, 1, "clearcoat_roughness");
  range(material.sheen, 0, 1, "sheen");
  range(material.anisotropy, 0, 1, "anisotropy");
  range(material.transmission, 0, 1, "transmission");
  range(material.ior, 1, 2.5, "ior");
  range(material.subsurface, 0, 1, "subsurface");
  range(material.iridescence, 0, 1, "iridescence");
  range(material.normal_scale, 0, 4, "normal_scale");
  range(material.ao_strength, 0, 1, "ao_strength");
  if (material.transmission > 0 && material.alpha_mode === "Mask") {
    throw new Error("[material_unsupported_combination] transmission with Mask alpha is unsupported");
  }
  if (material.transmission > 0 && material.metallic > 0) {
    throw new Error("[material_unsupported_combination] transmission with metallic > 0 is unsupported");
  }
  if (material.premultiplied && material.alpha_mode === "Mask") {
    throw new Error("[material_unsupported_combination] premultiplied with Mask alpha is unsupported");
  }
}

// ---- Wave 4: markers/regions, lights, tracks, add* --------------

function checkFrame(frame: number, what: string): number {
  const rounded = Math.round(frame);
  if (!Number.isFinite(frame) || rounded < 0) {
    throw new Error(`${what} frame must be >= 0`);
  }
  return rounded;
}
function checkName(name: string, what: string): string {
  const trimmed = name.trim();
  if (trimmed.length === 0) throw new Error(`${what} name must not be empty`);
  return trimmed;
}

type MarkerRegionEdit = Extract<
  Edit,
  {
    type:
      | "addMarker"
      | "updateMarker"
      | "deleteMarker"
      | "addRegion"
      | "updateRegion"
      | "deleteRegion";
  }
>;

function isMarkerRegionEdit(edit: Edit): edit is MarkerRegionEdit {
  return (
    edit.type === "addMarker" ||
    edit.type === "updateMarker" ||
    edit.type === "deleteMarker" ||
    edit.type === "addRegion" ||
    edit.type === "updateRegion" ||
    edit.type === "deleteRegion"
  );
}

/** Markers/regions live on the project (global frames), never in a scene. */
function applyMarkerRegionEdit(next: Project, edit: MarkerRegionEdit): void {
  next.markers = next.markers ?? [];
  next.regions = next.regions ?? [];
  switch (edit.type) {
    case "addMarker":
      checkColor(edit.color, "marker color");
      next.markers.push({
        uid: newUid(next, "marker"),
        name: checkName(edit.name, "marker"),
        frame: checkFrame(edit.frame, "marker"),
        color: edit.color,
        note: "",
      });
      break;
    case "updateMarker": {
      checkIndex(next.markers.length, edit.index, "marker");
      checkColor(edit.color, "marker color");
      const marker = next.markers[edit.index];
      marker.name = checkName(edit.name, "marker");
      marker.frame = checkFrame(edit.frame, "marker");
      marker.color = edit.color;
      break;
    }
    case "deleteMarker":
      checkIndex(next.markers.length, edit.index, "marker");
      next.markers.splice(edit.index, 1);
      break;
    case "addRegion": {
      checkColor(edit.color, "region color");
      const start = checkFrame(edit.start_frame, "region start");
      const end = checkFrame(edit.end_frame, "region end");
      if (end <= start) throw new Error("region end_frame must be after start_frame");
      next.regions.push({
        uid: newUid(next, "region"),
        name: checkName(edit.name, "region"),
        start_frame: start,
        end_frame: end,
        color: edit.color,
      });
      break;
    }
    case "updateRegion": {
      checkIndex(next.regions.length, edit.index, "region");
      checkColor(edit.color, "region color");
      const start = checkFrame(edit.start_frame, "region start");
      const end = checkFrame(edit.end_frame, "region end");
      if (end <= start) throw new Error("region end_frame must be after start_frame");
      const region = next.regions[edit.index];
      region.name = checkName(edit.name, "region");
      region.start_frame = start;
      region.end_frame = end;
      region.color = edit.color;
      break;
    }
    case "deleteRegion":
      checkIndex(next.regions.length, edit.index, "region");
      next.regions.splice(edit.index, 1);
      break;
  }
}

/** Add an asset inventory entry if the path is not tracked yet. */
function ensureAssetInventory(next: Project, path: string, kind: string): void {
  next.assets = next.assets ?? [];
  if (next.assets.some((a) => a.path === path)) return;
  const base = path.split(/[\\/]/).pop() ?? path;
  const id = base.replace(/\.[^.]+$/, "").toLowerCase().replace(/[^a-z0-9]+/g, "-");
  next.assets.push({ uid: newUid(next, "asset"), id: id || "asset", path, kind });
}

function validateLights(lights: Lights): void {
  const checkIntensity = (value: number, what: string) => {
    if (!Number.isFinite(value) || value < 0) {
      throw new Error(`${what} intensity must be >= 0`);
    }
  };
  const checkVec = (v: { x: number; y: number; z: number }, what: string) => {
    if (![v.x, v.y, v.z].every(Number.isFinite)) {
      throw new Error(`${what} must be finite`);
    }
  };
  if (lights.directional) {
    checkVec(lights.directional.direction, "directional direction");
    checkColor(lights.directional.color, "directional color");
    checkIntensity(lights.directional.intensity, "directional");
    if (!Number.isFinite(lights.directional.shadow_extent) || lights.directional.shadow_extent <= 0) {
      throw new Error("shadow_extent must be > 0");
    }
    if (!Number.isFinite(lights.directional.shadow_bias)) {
      throw new Error("shadow_bias must be finite");
    }
  }
  checkColor(lights.ambient.color, "ambient color");
  checkIntensity(lights.ambient.intensity, "ambient");
  for (const point of lights.point) {
    checkVec(point.position, "point light position");
    checkColor(point.color, "point light color");
    checkIntensity(point.intensity, "point light");
    if (!Number.isFinite(point.range) || point.range < 0) {
      throw new Error("point light range must be >= 0");
    }
  }
  for (const spot of lights.spot) {
    checkVec(spot.position, "spot light position");
    checkVec(spot.direction, "spot light direction");
    checkColor(spot.color, "spot light color");
    checkIntensity(spot.intensity, "spot light");
    if (!Number.isFinite(spot.range) || spot.range < 0) {
      throw new Error("spot light range must be >= 0");
    }
    if (
      !(spot.inner_cone_degrees >= 0) ||
      !(spot.outer_cone_degrees >= spot.inner_cone_degrees) ||
      spot.outer_cone_degrees > 180
    ) {
      throw new Error("spot cone angles need 0 <= inner <= outer <= 180");
    }
  }
  if (lights.hemisphere) {
    checkColor(lights.hemisphere.sky_color, "hemisphere sky color");
    checkColor(lights.hemisphere.ground_color, "hemisphere ground color");
    checkIntensity(lights.hemisphere.intensity, "hemisphere");
  }
}

// ---- Wave 9: scene-graph node/prefab edits --------------------
// Demo mirror of rm-editor-bridge::world. Rust remains the
// authority for full validation (transform ranges, kind payloads,
// prefab dependency cycles); demo mode checks the structural rules
// the editor can hit interactively: unknown/duplicate names,
// locked nodes, reparent cycles, prefab instance references.

type WorldEdit = Extract<
  Edit,
  {
    type:
      | "addNode"
      | "deleteNode"
      | "duplicateNode"
      | "setNodeTransform"
      | "reparentNode"
      | "groupNodes"
      | "ungroupNode"
      | "setNodeFlags"
      | "tagNode"
      | "setNodeLayers"
      | "setNodeMetadata"
      | "renameNode"
      | "setNodeComponent"
      | "removeNodeComponent"
      | "instantiatePrefab"
      | "addSceneRefNode"
      | "addPrefab"
      | "deletePrefab"
      | "setActiveLayers";
  }
>;

function isWorldEdit(edit: Edit): edit is WorldEdit {
  return (
    edit.type === "addNode" ||
    edit.type === "deleteNode" ||
    edit.type === "duplicateNode" ||
    edit.type === "setNodeTransform" ||
    edit.type === "reparentNode" ||
    edit.type === "groupNodes" ||
    edit.type === "ungroupNode" ||
    edit.type === "setNodeFlags" ||
    edit.type === "tagNode" ||
    edit.type === "setNodeLayers" ||
    edit.type === "setNodeMetadata" ||
    edit.type === "renameNode" ||
    edit.type === "setNodeComponent" ||
    edit.type === "removeNodeComponent" ||
    edit.type === "instantiatePrefab" ||
    edit.type === "addSceneRefNode" ||
    edit.type === "addPrefab" ||
    edit.type === "deletePrefab" ||
    edit.type === "setActiveLayers"
  );
}

function nodeList(next: Project): SceneNode[] {
  next.nodes = next.nodes ?? [];
  return next.nodes;
}

function findNodeIndex(nodes: SceneNode[], uidOrName: string): number {
  return nodes.findIndex(
    (node) => (node.uid && node.uid === uidOrName) || node.name === uidOrName,
  );
}

function requireNode(nodes: SceneNode[], uidOrName: string): SceneNode {
  const index = findNodeIndex(nodes, uidOrName);
  if (index < 0) throw new Error(`unknown node '${uidOrName}'`);
  return nodes[index];
}

function ensureNodeUnlocked(node: SceneNode): void {
  if (node.locked) {
    throw new Error(`node '${node.name}' is locked; unlock it before editing`);
  }
}

function uniqueNodeName(nodes: SceneNode[], base: string): string {
  if (!nodes.some((node) => node.name === base)) return base;
  for (let n = 2; ; n += 1) {
    const candidate = `${base} ${n}`;
    if (!nodes.some((node) => node.name === candidate)) return candidate;
  }
}

function subtreeNodeIndices(nodes: SceneNode[], root: number): number[] {
  const identityToIndex = new Map<string, number>();
  nodes.forEach((node, index) => {
    identityToIndex.set(node.name, index);
    if (node.uid) identityToIndex.set(node.uid, index);
  });
  const children = new Map<number, number[]>();
  nodes.forEach((node, index) => {
    if (!node.parent) return;
    const parent = identityToIndex.get(node.parent);
    if (parent === undefined) return;
    const list = children.get(parent) ?? [];
    list.push(index);
    children.set(parent, list);
  });
  const out: number[] = [];
  const seen = new Set<number>();
  const stack = [root];
  while (stack.length > 0) {
    const current = stack.pop() as number;
    if (seen.has(current)) continue;
    seen.add(current);
    out.push(current);
    const kids = children.get(current) ?? [];
    for (let i = kids.length - 1; i >= 0; i -= 1) stack.push(kids[i]);
  }
  return out;
}

function normalizeNodeParent(
  nodes: SceneNode[],
  parent: string | null | undefined,
): string | null {
  if (!parent) return null;
  const node = requireNode(nodes, parent);
  return node.uid || node.name;
}

function checkStringList(values: string[], what: string): string[] {
  const seen = new Set<string>();
  for (const value of values) {
    if (!value.trim()) throw new Error(`${what} entries must not be empty`);
    if (seen.has(value)) throw new Error(`duplicate ${what} entry '${value}'`);
    seen.add(value);
  }
  return [...values];
}

function bumpV4(next: Project): void {
  if (next.format_version < 4) next.format_version = 4;
}

function applyWorldEdit(next: Project, edit: WorldEdit): void {
  const nodes = nodeList(next);
  switch (edit.type) {
    case "addNode": {
      const node = JSON.parse(JSON.stringify(edit.node)) as SceneNode;
      node.name = checkName(node.name, "node");
      if (nodes.some((candidate) => candidate.name === node.name)) {
        throw new Error(`duplicate node name '${node.name}'`);
      }
      node.parent = normalizeNodeParent(nodes, node.parent);
      const taken = new Set<string>();
      collectUids(next, taken);
      if (!node.uid || taken.has(node.uid)) {
        node.uid = freshUid(`node-${nodeKindName(node.kind)}-${node.name}`, taken);
      }
      node.transform = node.transform ?? identityTransform();
      node.tags = checkStringList(node.tags ?? [], "tag");
      node.layers = checkStringList(node.layers ?? [], "layer");
      node.metadata = node.metadata ?? {};
      node.components = node.components ?? [];
      bumpV4(next);
      nodes.push(node);
      break;
    }
    case "deleteNode": {
      const index = findNodeIndex(nodes, edit.uid);
      if (index < 0) throw new Error(`unknown node '${edit.uid}'`);
      ensureNodeUnlocked(nodes[index]);
      if (edit.cascade) {
        const doomed = new Set(subtreeNodeIndices(nodes, index));
        const kept = nodes.filter((_, i) => !doomed.has(i));
        nodes.length = 0;
        nodes.push(...kept);
      } else {
        const deleted = nodes[index];
        const parent = deleted.parent ?? null;
        for (const node of nodes) {
          if (node.parent === deleted.uid || node.parent === deleted.name) {
            node.parent = parent;
          }
        }
        nodes.splice(index, 1);
      }
      break;
    }
    case "duplicateNode": {
      const index = findNodeIndex(nodes, edit.uid);
      if (index < 0) throw new Error(`unknown node '${edit.uid}'`);
      const subtree = subtreeNodeIndices(nodes, index);
      const taken = new Set<string>();
      collectUids(next, taken);
      const remap = new Map<string, string>();
      const copies: SceneNode[] = [];
      for (const sourceIndex of subtree) {
        const copy = JSON.parse(JSON.stringify(nodes[sourceIndex])) as SceneNode;
        const uid = freshUid(`node-copy-${copy.name}`, taken);
        taken.add(uid);
        if (copy.uid) remap.set(copy.uid, uid);
        remap.set(copy.name, uid);
        copy.uid = uid;
        copies.push(copy);
      }
      copies.forEach((copy, offset) => {
        copy.name = uniqueNodeName(
          [...nodes, ...copies.slice(0, offset)],
          `${copy.name} copy`,
        );
        if (offset > 0 && copy.parent && remap.has(copy.parent)) {
          copy.parent = remap.get(copy.parent) as string;
        }
      });
      nodes.push(...copies);
      break;
    }
    case "setNodeTransform": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      node.transform = JSON.parse(JSON.stringify(edit.transform)) as SceneNode["transform"];
      if (edit.pivot) node.pivot = { ...edit.pivot };
      break;
    }
    case "reparentNode": {
      const index = findNodeIndex(nodes, edit.uid);
      if (index < 0) throw new Error(`unknown node '${edit.uid}'`);
      ensureNodeUnlocked(nodes[index]);
      const parent = normalizeNodeParent(nodes, edit.parent);
      if (parent) {
        const parentIndex = findNodeIndex(nodes, parent);
        if (subtreeNodeIndices(nodes, index).includes(parentIndex)) {
          throw new Error(
            `[world_cycle] reparenting '${nodes[index].name}' under '${parent}' would create a cycle`,
          );
        }
      }
      nodes[index].parent = parent;
      if (edit.order !== undefined && edit.order !== null) {
        nodes[index].order = Math.round(edit.order);
      }
      break;
    }
    case "groupNodes": {
      if (edit.uids.length === 0) {
        throw new Error("group_nodes needs at least one node");
      }
      const indices: number[] = [];
      for (const uid of edit.uids) {
        const index = findNodeIndex(nodes, uid);
        if (index < 0) throw new Error(`unknown node '${uid}'`);
        ensureNodeUnlocked(nodes[index]);
        if (!indices.includes(index)) indices.push(index);
      }
      for (const index of indices) {
        if (
          subtreeNodeIndices(nodes, index).some(
            (candidate) => candidate !== index && indices.includes(candidate),
          )
        ) {
          throw new Error(
            "cannot group a node together with its own descendant",
          );
        }
      }
      const name = uniqueNodeName(nodes, checkName(edit.name, "group"));
      const firstParent = nodes[indices[0]].parent ?? null;
      const commonParent = indices.every(
        (index) => (nodes[index].parent ?? null) === firstParent,
      )
        ? firstParent
        : null;
      bumpV4(next);
      const group: SceneNode = {
        uid: newUid(next, `node-group-${name}`),
        name,
        kind: "Group",
        parent: commonParent,
        order: 0,
        transform: identityTransform(),
        visible: true,
        selectable: true,
        locked: false,
        render_enabled: true,
        layers: [],
        tags: [],
        metadata: {},
        components: [],
      };
      nodes.push(group);
      for (const index of indices) nodes[index].parent = group.uid;
      break;
    }
    case "ungroupNode": {
      const index = findNodeIndex(nodes, edit.uid);
      if (index < 0) throw new Error(`unknown node '${edit.uid}'`);
      const group = nodes[index];
      ensureNodeUnlocked(group);
      if (group.kind !== "Group") {
        throw new Error(
          `node '${group.name}' is a ${nodeKindName(group.kind)}, not a group`,
        );
      }
      for (const node of nodes) {
        if (node.parent === group.uid || node.parent === group.name) {
          node.parent = group.parent ?? null;
        }
      }
      nodes.splice(index, 1);
      break;
    }
    case "setNodeFlags": {
      const node = requireNode(nodes, edit.uid);
      if (node.locked && edit.locked !== false) ensureNodeUnlocked(node);
      if (edit.visible !== undefined && edit.visible !== null) {
        node.visible = edit.visible;
      }
      if (edit.selectable !== undefined && edit.selectable !== null) {
        node.selectable = edit.selectable;
      }
      if (edit.locked !== undefined && edit.locked !== null) {
        node.locked = edit.locked;
      }
      if (edit.render_enabled !== undefined && edit.render_enabled !== null) {
        node.render_enabled = edit.render_enabled;
      }
      break;
    }
    case "tagNode": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      const tag = checkName(edit.tag, "tag");
      node.tags = node.tags ?? [];
      if (edit.present) {
        if (!node.tags.includes(tag)) node.tags.push(tag);
      } else {
        node.tags = node.tags.filter((candidate) => candidate !== tag);
      }
      break;
    }
    case "setNodeLayers": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      node.layers = checkStringList(edit.layers, "layer");
      break;
    }
    case "setNodeMetadata": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      const key = checkName(edit.key, "metadata key");
      node.metadata = node.metadata ?? {};
      if (edit.value === undefined || edit.value === null) {
        delete node.metadata[key];
      } else {
        node.metadata[key] = edit.value;
      }
      break;
    }
    case "renameNode": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      const name = checkName(edit.name, "node");
      if (nodes.some((candidate) => candidate !== node && candidate.name === name)) {
        throw new Error(`duplicate node name '${name}'`);
      }
      const old = node.name;
      node.name = name;
      for (const track of next.tracks) {
        if (track.target === old) track.target = name;
      }
      for (const candidate of nodes) {
        if (candidate.parent === old) candidate.parent = name;
      }
      break;
    }
    case "setNodeComponent": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      const component = JSON.parse(
        JSON.stringify(edit.component),
      ) as NodeComponent;
      const kind = componentKindName(component);
      node.components = (node.components ?? []).filter(
        (candidate) => componentKindName(candidate) !== kind,
      );
      node.components.push(component);
      break;
    }
    case "removeNodeComponent": {
      const node = requireNode(nodes, edit.uid);
      ensureNodeUnlocked(node);
      const before = (node.components ?? []).length;
      node.components = (node.components ?? []).filter(
        (candidate) => componentKindName(candidate) !== edit.component_kind,
      );
      if (node.components.length === before) {
        throw new Error(
          `node '${node.name}' has no '${edit.component_kind}' component`,
        );
      }
      break;
    }
    case "instantiatePrefab": {
      const prefab = (next.prefabs ?? []).find(
        (candidate) => candidate.id === edit.prefab || candidate.uid === edit.prefab,
      );
      if (!prefab) {
        throw new Error(
          `[world_broken_reference] unknown prefab '${edit.prefab}'`,
        );
      }
      const name = uniqueNodeName(nodes, checkName(edit.name, "prefab instance"));
      bumpV4(next);
      nodes.push({
        uid: newUid(next, `node-prefab-${name}`),
        name,
        kind: {
          PrefabInstance: {
            prefab: edit.prefab,
            overrides: JSON.parse(JSON.stringify(edit.overrides ?? [])),
          },
        },
        parent: normalizeNodeParent(nodes, edit.parent),
        order: 0,
        transform: edit.transform
          ? (JSON.parse(JSON.stringify(edit.transform)) as SceneNode["transform"])
          : identityTransform(),
        visible: true,
        selectable: true,
        locked: false,
        render_enabled: true,
        layers: [],
        tags: [],
        metadata: {},
        components: [],
      });
      break;
    }
    case "addSceneRefNode": {
      const target = checkName(edit.target_scene, "target scene");
      if (hasScenes(next)) {
        const known = (next.scenes as Scene[]).some(
          (scene) => scene.id === target || scene.uid === target,
        );
        if (!known) {
          throw new Error(
            `[world_broken_reference] unknown target scene '${target}'`,
          );
        }
      } else if (target !== "scene-1") {
        throw new Error(
          `[world_broken_reference] unknown target scene '${target}'`,
        );
      }
      const name = uniqueNodeName(nodes, checkName(edit.name, "scene ref"));
      bumpV4(next);
      nodes.push({
        uid: newUid(next, `node-scene-ref-${name}`),
        name,
        kind: {
          SceneRef: {
            target_scene: target,
            time_offset_frames: Math.round(edit.time_offset_frames ?? 0),
          },
        },
        parent: normalizeNodeParent(nodes, edit.parent),
        order: 0,
        transform: edit.transform
          ? (JSON.parse(JSON.stringify(edit.transform)) as SceneNode["transform"])
          : identityTransform(),
        visible: true,
        selectable: true,
        locked: false,
        render_enabled: true,
        layers: [],
        tags: [],
        metadata: {},
        components: [],
      });
      break;
    }
    case "addPrefab": {
      const prefab = JSON.parse(JSON.stringify(edit.prefab)) as PrefabDef;
      prefab.id = checkName(prefab.id, "prefab id");
      next.prefabs = next.prefabs ?? [];
      if (next.prefabs.some((candidate) => candidate.id === prefab.id)) {
        throw new Error(`duplicate prefab id '${prefab.id}'`);
      }
      bumpV4(next);
      const taken = new Set<string>();
      collectUids(next, taken);
      if (!prefab.uid || taken.has(prefab.uid)) {
        prefab.uid = freshUid(`prefab-${prefab.id}`, taken);
        taken.add(prefab.uid);
      }
      const remap = new Map<string, string>();
      for (const node of prefab.nodes) {
        if (!node.uid || taken.has(node.uid)) {
          const old = node.uid || node.name;
          const uid = freshUid(`node-prefab-${prefab.id}-${node.name}`, taken);
          taken.add(uid);
          remap.set(old, uid);
          remap.set(node.name, uid);
          node.uid = uid;
        } else {
          taken.add(node.uid);
        }
      }
      for (const node of prefab.nodes) {
        if (node.parent && remap.has(node.parent)) {
          node.parent = remap.get(node.parent) as string;
        }
      }
      next.prefabs.push(prefab);
      break;
    }
    case "deletePrefab": {
      next.prefabs = next.prefabs ?? [];
      const index = next.prefabs.findIndex(
        (candidate) => candidate.id === edit.id || candidate.uid === edit.id,
      );
      if (index < 0) throw new Error(`unknown prefab '${edit.id}'`);
      const prefab = next.prefabs[index];
      const referenced = (candidates: SceneNode[]) =>
        candidates.some(
          (node) =>
            typeof node.kind === "object" &&
            "PrefabInstance" in node.kind &&
            (node.kind.PrefabInstance.prefab === prefab.id ||
              (prefab.uid &&
                node.kind.PrefabInstance.prefab === prefab.uid)),
        );
      if (
        referenced(nodes) ||
        (next.scenes ?? []).some((scene) => referenced(scene.nodes ?? [])) ||
        next.prefabs.some(
          (candidate, candidateIndex) =>
            candidateIndex !== index && referenced(candidate.nodes),
        )
      ) {
        throw new Error(
          `prefab '${prefab.id}' still has instances; delete them first`,
        );
      }
      next.prefabs.splice(index, 1);
      break;
    }
    case "setActiveLayers": {
      bumpV4(next);
      next.active_layers = checkStringList(edit.layers, "active layer");
      break;
    }
  }
}

export function applyEditDemo(project: Project, editInput: Edit): Project {
  const next = clone(project);
  if (editInput.type === "setLights" && hasScenes(next)) {
    throw new Error(
      "setLights on a multi-scene project must be wrapped in inScene (each scene carries its own lights)",
    );
  }
  if (editInput.type === "setLook" && hasScenes(next)) {
    throw new Error(
      "setLook on a multi-scene project must be wrapped in inScene (each scene carries its own look)",
    );
  }
  if (isSceneEdit(editInput)) {
    applySceneEdit(next, editInput);
    syncMirror(next);
    return next;
  }
  const unwrapped = editInput.type === "inScene" ? editInput.edit : editInput;
  if (unwrapped.type === "addPrefab" || unwrapped.type === "deletePrefab") {
    // Prefab definitions are project-global, never scene content.
    applyWorldEdit(next, unwrapped);
    if (hasScenes(next)) syncMirror(next);
    return next;
  }
  if (isMarkerRegionEdit(unwrapped)) {
    applyMarkerRegionEdit(next, unwrapped);
    if (hasScenes(next)) syncMirror(next);
    return next;
  }
  // Route entity edits into the addressed scene: point the
  // top-level arrays at the scene's arrays so the switch below
  // (a mirror of the Rust bridge) mutates the scene in place.
  let sceneIndex: number | undefined;
  let inner: Edit = editInput;
  if (editInput.type === "inScene") {
    sceneIndex = editInput.scene;
    inner = editInput.edit;
  } else if (editInput.type === "byUid") {
    const resolved = resolveByUid(next, editInput.uid, editInput.edit);
    sceneIndex = resolved.scene;
    inner = resolved.edit;
  }
  let scene: Scene | undefined;
  if (hasScenes(next)) {
    scene = (next.scenes as Scene[])[sceneIndex ?? 0];
    if (!scene) {
      throw new Error(
        `scene index ${sceneIndex} out of range (${(next.scenes as Scene[]).length} items)`,
      );
    }
    next.background = scene.background;
    next.camera = scene.camera;
    next.lights = scene.lights;
    next.objects = scene.objects;
    next.tracks = scene.tracks;
    next.characters = scene.characters;
    next.actions = scene.actions;
    next.camera_track = scene.camera_track;
    next.audio_clips = scene.audio_clips;
    next.dialogue = scene.dialogue;
    next.subtitle_cues = scene.subtitle_cues;
    next.layers = scene.layers;
    next.transitions = scene.transitions;
    scene.nodes = scene.nodes ?? [];
    next.nodes = scene.nodes;
    scene.active_layers = scene.active_layers ?? [];
    next.active_layers = scene.active_layers;
    next.look = scene.look;
  } else if (sceneIndex !== undefined && sceneIndex !== 0) {
    throw new Error(`scene index ${sceneIndex} out of range (1 items)`);
  }
  const edit = inner;
  if (isWorldEdit(edit)) {
    applyWorldEdit(next, edit);
    if (scene) {
      scene.nodes = next.nodes ?? [];
      scene.active_layers = next.active_layers ?? [];
      syncMirror(next);
    }
    return next;
  }
  switch (edit.type) {
    case "moveAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions[edit.index].start_frame = edit.start_frame;
      break;
    case "trimAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions[edit.index].start_frame = edit.start_frame;
      next.actions[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setAction":
      checkIndex(next.actions.length, edit.index, "action");
      Object.assign(next.actions[edit.index], {
        clip: edit.clip,
        speed: edit.speed,
        blend_in_frames: edit.blend_in_frames,
        loop_mode: edit.loop_mode,
      });
      break;
    case "splitAction": {
      checkIndex(next.actions.length, edit.index, "action");
      const action = next.actions[edit.index];
      const end = action.start_frame + action.duration_frames;
      if (edit.at_frame <= action.start_frame || edit.at_frame >= end) {
        throw new Error(
          `split frame ${edit.at_frame} must be inside action ${action.start_frame}..${end}`,
        );
      }
      const second = refreshUids({ ...action, start_frame: edit.at_frame, duration_frames: end - edit.at_frame, blend_in_frames: 0 }, next);
      action.duration_frames = edit.at_frame - action.start_frame;
      next.actions.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateAction": {
      checkIndex(next.actions.length, edit.index, "action");
      const copy = refreshUids({ ...next.actions[edit.index] }, next);
      copy.start_frame += copy.duration_frames;
      copy.blend_in_frames = 0;
      next.actions.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions.splice(edit.index, 1);
      break;
    case "moveAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips[edit.index].start_frame = edit.start_frame;
      break;
    case "trimAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips[edit.index].start_frame = edit.start_frame;
      next.audio_clips[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      Object.assign(next.audio_clips[edit.index], {
        gain_db: edit.gain_db,
        fade_in_frames: edit.fade_in_frames,
        fade_out_frames: edit.fade_out_frames,
      });
      break;
    case "splitAudio": {
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      const clip = next.audio_clips[edit.index];
      if (clip.duration_frames === null) {
        throw new Error("cannot split an audio clip with implicit duration; set duration first");
      }
      const end = clip.start_frame + clip.duration_frames;
      if (edit.at_frame <= clip.start_frame || edit.at_frame >= end) {
        throw new Error(`split frame ${edit.at_frame} must be inside audio clip ${clip.start_frame}..${end}`);
      }
      const second = refreshUids({
        ...clip,
        id: uniqueId(`${clip.id}-b`, next),
        start_frame: edit.at_frame,
        duration_frames: end - edit.at_frame,
        trim_start_seconds:
          clip.trim_start_seconds + (edit.at_frame - clip.start_frame) / Math.max(next.fps, 1),
        fade_in_frames: 0,
      }, next);
      clip.duration_frames = edit.at_frame - clip.start_frame;
      clip.fade_out_frames = 0;
      next.audio_clips.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateAudio": {
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      const copy = refreshUids({ ...next.audio_clips[edit.index] }, next);
      copy.id = uniqueId(`${copy.id}-copy`, next);
      if (copy.duration_frames !== null) copy.start_frame += copy.duration_frames;
      next.audio_clips.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips.splice(edit.index, 1);
      break;
    case "moveDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const line = next.dialogue[edit.index];
      shiftWords(line.words, edit.start_frame - line.start_frame);
      line.start_frame = edit.start_frame;
      break;
    }
    case "trimDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const line = next.dialogue[edit.index];
      shiftWords(line.words, edit.start_frame - line.start_frame);
      line.start_frame = edit.start_frame;
      line.duration_frames = edit.duration_frames;
      const end = line.start_frame + line.duration_frames;
      line.words = line.words.filter((w) => w.start_frame >= line.start_frame && w.end_frame <= end);
      break;
    }
    case "editDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      if (edit.text.trim().length === 0) throw new Error("dialogue text must not be empty");
      Object.assign(next.dialogue[edit.index], {
        text: edit.text,
        language: edit.language,
        emotion: edit.emotion,
      });
      break;
    }
    case "duplicateDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const copy = refreshUids(JSON.parse(JSON.stringify(next.dialogue[edit.index])) as Project["dialogue"][number], next);
      shiftWords(copy.words, copy.duration_frames);
      copy.start_frame += copy.duration_frames;
      next.dialogue.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteDialogue":
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      next.dialogue.splice(edit.index, 1);
      break;
    case "moveCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const cue = next.subtitle_cues[edit.index];
      const delta = edit.start_frame - cue.start_frame;
      cue.start_frame = edit.start_frame;
      cue.end_frame = Math.max(0, cue.end_frame + delta);
      shiftWords(cue.words, delta);
      break;
    }
    case "trimCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const cue = next.subtitle_cues[edit.index];
      shiftWords(cue.words, edit.start_frame - cue.start_frame);
      cue.start_frame = edit.start_frame;
      cue.end_frame = edit.end_frame;
      break;
    }
    case "editCueText":
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      next.subtitle_cues[edit.index].text = edit.text;
      break;
    case "duplicateCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const copy = refreshUids(JSON.parse(JSON.stringify(next.subtitle_cues[edit.index])) as Project["subtitle_cues"][number], next);
      const delta = copy.end_frame - copy.start_frame;
      copy.start_frame = copy.end_frame;
      copy.end_frame += delta;
      shiftWords(copy.words, delta);
      next.subtitle_cues.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteCue":
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      next.subtitle_cues.splice(edit.index, 1);
      break;
    case "moveLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].start_frame = edit.start_frame;
      break;
    case "trimLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].start_frame = edit.start_frame;
      next.layers[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].opacity = edit.opacity;
      next.layers[edit.index].position = { x: edit.position_x, y: edit.position_y };
      break;
    case "splitLayer": {
      checkIndex(next.layers.length, edit.index, "layer");
      const layer = next.layers[edit.index];
      const end = layer.start_frame + layer.duration_frames;
      if (edit.at_frame <= layer.start_frame || edit.at_frame >= end) {
        throw new Error(`split frame ${edit.at_frame} must be inside layer ${layer.start_frame}..${end}`);
      }
      const second = refreshUids({
        ...JSON.parse(JSON.stringify(layer)),
        id: uniqueId(`${layer.id}-b`, next),
        start_frame: edit.at_frame,
        duration_frames: end - edit.at_frame,
        fade_in_frames: 0,
      }, next);
      layer.duration_frames = edit.at_frame - layer.start_frame;
      layer.fade_out_frames = 0;
      next.layers.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateLayer": {
      checkIndex(next.layers.length, edit.index, "layer");
      const copy = refreshUids(JSON.parse(JSON.stringify(next.layers[edit.index])) as Project["layers"][number], next);
      copy.id = uniqueId(`${copy.id}-copy`, next);
      copy.start_frame += copy.duration_frames;
      next.layers.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers.splice(edit.index, 1);
      break;
    case "setObjectTransform": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      object.transform = edit.transform;
      break;
    }
    case "setObjectColor": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      object.material.base_color = edit.color;
      break;
    }
    case "setObjectMaterial": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      checkUnit(edit.metallic, "metallic");
      checkUnit(edit.roughness, "roughness");
      checkUnit(edit.alpha_cutoff, "alpha_cutoff");
      checkColor(edit.emissive, "emissive");
      Object.assign(object.material, {
        metallic: edit.metallic,
        roughness: edit.roughness,
        emissive: edit.emissive,
        alpha_mode: edit.alpha_mode,
        alpha_cutoff: edit.alpha_cutoff,
        double_sided: edit.double_sided,
        cast_shadow: edit.cast_shadow,
        receive_shadow: edit.receive_shadow,
      });
      break;
    }
    case "setObjectMaterialFull": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      validateMaterialV2(normalizeMaterial(edit.material));
      object.material = edit.material;
      object.material_instance = edit.material_instance;
      break;
    }
    case "setObjectMaterialInstance": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      if (
        edit.material_instance !== null &&
        !(next.material_instances ?? []).some((i) => i.id === edit.material_instance)
      ) {
        throw new Error(
          `[material_instance_unknown] unknown material instance '${edit.material_instance}'`,
        );
      }
      object.material_instance = edit.material_instance;
      break;
    }
    case "setMaterialLibrary": {
      const textureIds = new Set<string>();
      for (const texture of edit.textures) {
        if (textureIds.has(texture.id)) {
          throw new Error(`[texture_duplicate_id] duplicate texture id '${texture.id}'`);
        }
        textureIds.add(texture.id);
      }
      for (const named of edit.materials) {
        validateMaterialV2(normalizeMaterial(named.material));
      }
      next.textures = edit.textures;
      next.materials = edit.materials;
      next.material_instances = edit.material_instances;
      break;
    }
    case "setSimulation": {
      if (scene) scene.simulation = edit.simulation;
      else next.simulation = edit.simulation;
      break;
    }
    case "upsertSimBody": {
      const system = { ...(next.simulation ?? {}) };
      const bodies = [...(system.bodies ?? [])];
      const at = bodies.findIndex((b) => b.id === edit.body.id);
      if (at >= 0) bodies[at] = edit.body;
      else bodies.push(edit.body);
      system.bodies = bodies;
      if (scene) scene.simulation = system;
      else next.simulation = system;
      break;
    }
    case "deleteSimBody": {
      const system = { ...(next.simulation ?? {}) };
      const bodies = (system.bodies ?? []).filter((b) => b.id !== edit.id);
      if (bodies.length === (system.bodies ?? []).length) {
        throw new Error(`unknown sim body '${edit.id}'`);
      }
      system.bodies = bodies;
      system.joints = (system.joints ?? []).filter(
        (j) => j.body_a !== edit.id && j.body_b !== edit.id,
      );
      if (scene) scene.simulation = system;
      else next.simulation = system;
      break;
    }
    case "upsertSimJoint": {
      const system = { ...(next.simulation ?? {}) };
      const joints = [...(system.joints ?? [])];
      const at = joints.findIndex((j) => j.id === edit.joint.id);
      if (at >= 0) joints[at] = edit.joint;
      else joints.push(edit.joint);
      system.joints = joints;
      if (scene) scene.simulation = system;
      else next.simulation = system;
      break;
    }
    case "upsertSimEmitter": {
      const system = { ...(next.simulation ?? {}) };
      const emitters = [...(system.emitters ?? [])];
      const at = emitters.findIndex((e) => e.id === edit.emitter.id);
      if (at >= 0) emitters[at] = edit.emitter;
      else emitters.push(edit.emitter);
      system.emitters = emitters;
      if (scene) scene.simulation = system;
      else next.simulation = system;
      break;
    }
    case "setLook": {
      const look = normalizeLook(edit.look);
      validateLook(look);
      next.look = look;
      if (scene) scene.look = look;
      break;
    }
    case "setCharacterTransform": {
      const character = next.characters.find((c) => c.id === edit.id);
      if (!character) throw new Error(`unknown character '${edit.id}'`);
      character.transform = edit.transform;
      character.root_motion = edit.root_motion;
      break;
    }
    case "setCamera":
      next.camera = edit.camera;
      if (scene) scene.camera = edit.camera;
      break;
    case "setSubtitleStyle":
      if (next.format_version < 3) next.format_version = 3;
      next.subtitle_style = edit.style;
      break;
    case "setProjectSettings":
      next.name = edit.name;
      next.width = edit.width;
      next.height = edit.height;
      next.fps = edit.fps;
      next.duration_frames = edit.duration_frames;
      break;
    case "setLights": {
      const lights = normalizeLights(edit.lights);
      validateLights(lights);
      next.lights = lights;
      if (scene) scene.lights = lights;
      break;
    }
    case "setTrackKeys": {
      if (
        !next.objects.some((o) => o.id === edit.target) &&
        !(next.nodes ?? []).some((node) => node.name === edit.target)
      ) {
        throw new Error(`unknown object '${edit.target}' for animation track`);
      }
      const existing = next.tracks.findIndex(
        (t) => t.target === edit.target && t.property === edit.property,
      );
      if (edit.keys.length === 0) {
        // Empty keys removes the track (mirrors the Rust bridge).
        if (existing >= 0) next.tracks.splice(existing, 1);
        if (scene) scene.tracks = next.tracks;
        break;
      }
      validateKeys(edit.keys);
      const track = {
        uid: existing >= 0 ? next.tracks[existing].uid : newUid(next, "track"),
        target: edit.target,
        property: edit.property,
        loop_mode: edit.loop_mode,
        keys: edit.keys,
      };
      if (existing >= 0) next.tracks[existing] = track;
      else next.tracks.push(track);
      if (scene) scene.tracks = next.tracks;
      break;
    }
    case "addCharacter": {
      const id = checkName(edit.id, "character id");
      if (!edit.asset.trim()) throw new Error("character asset must not be empty");
      if (
        next.characters.some((c) => c.id === id) ||
        next.objects.some((o) => o.id === id)
      ) {
        throw new Error(`duplicate id '${id}'`);
      }
      next.characters.push({
        uid: newUid(next, "char"),
        id,
        visible: true,
        locked: false,
        parent: null,
        asset: edit.asset,
        transform: {
          position: { x: 0, y: 0, z: 0 },
          rotation_euler_deg: { x: 0, y: 0, z: 0 },
          scale: { x: 1, y: 1, z: 1 },
        },
        root_motion: false,
      });
      ensureAssetInventory(next, edit.asset, "model");
      break;
    }
    case "addAudio": {
      const id = checkName(edit.id, "audio id");
      if (!edit.file.trim()) throw new Error("audio file must not be empty");
      if (next.audio_clips.some((c) => c.id === id)) {
        throw new Error(`audio id '${id}' already exists`);
      }
      next.audio_clips.push({
        uid: newUid(next, "audio"),
        id,
        file: edit.file,
        start_frame: checkFrame(edit.start_frame, "audio start"),
        trim_start_seconds: 0,
        duration_frames: null,
        gain_db: 0,
        fade_in_frames: 0,
        fade_out_frames: 0,
        loop: false,
      });
      ensureAssetInventory(next, edit.file, "audio");
      break;
    }
    case "addImageLayer": {
      const id = checkName(edit.id, "layer id");
      if (!edit.asset.trim()) throw new Error("image layer asset must not be empty");
      if (next.layers.some((l) => l.id === id)) {
        throw new Error(`layer id '${id}' already exists`);
      }
      const duration = Math.round(edit.duration_frames);
      if (duration < 1) throw new Error("image layer duration must be at least 1 frame");
      next.layers.push({
        uid: newUid(next, "layer"),
        id,
        start_frame: checkFrame(edit.start_frame, "layer start"),
        duration_frames: duration,
        position: { x: 0, y: 0 },
        size: { x: 1, y: 1 },
        opacity: 1,
        fade_in_frames: 0,
        fade_out_frames: 0,
        offset_keys: [],
        scale_keys: [],
        kind: { Image: { asset: edit.asset } },
      });
      ensureAssetInventory(next, edit.asset, "image");
      break;
    }
    default:
      // Marker/region edits are routed above; anything else here
      // is a programming error, not user input.
      throw new Error(`unhandled edit type '${(edit as Edit).type}'`);
  }
  // v4: scene arrays are authoritative; refresh the scene-0
  // mirror and the computed total (this also makes a v4
  // setProjectSettings duration_frames a no-op by design).
  if (scene) syncMirror(next);
  return next;
}

/** Undo/redo history for demo mode (Tauri mode keeps history in Rust). */
export class History {
  private undoStack: Project[] = [];
  private redoStack: Project[] = [];
  constructor(private cap = 100) {}

  push(previous: Project): void {
    this.undoStack.push(previous);
    if (this.undoStack.length > this.cap) this.undoStack.shift();
    this.redoStack = [];
  }
  undo(current: Project): Project | null {
    const previous = this.undoStack.pop();
    if (!previous) return null;
    this.redoStack.push(current);
    return previous;
  }
  redo(current: Project): Project | null {
    const next = this.redoStack.pop();
    if (!next) return null;
    this.undoStack.push(current);
    return next;
  }
  get canUndo(): boolean {
    return this.undoStack.length > 0;
  }
  get canRedo(): boolean {
    return this.redoStack.length > 0;
  }
  clear(): void {
    this.undoStack = [];
    this.redoStack = [];
  }
}
