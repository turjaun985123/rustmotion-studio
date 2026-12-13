import { applyEasing } from "./curves";
import type {
  AnimClip,
  AnimEvent,
  AnimKey,
  AnimLayer,
  AnimParameter,
  AnimState,
  AnimTrack,
  AnimValue,
  AnimationSystem,
  BlendTree,
  ClipStrip,
  CurveAsset,
  InfinityMode,
  KeyInterpolation,
  Shot,
  StateMachine,
  StateTransition,
  TangentMode,
  TransitionCondition,
} from "./types";

// Wave 12 unified animation: pure editor-side math mirroring the
// core AnimationSystem semantics. Track key times are seconds;
// clips/strips/shots/events/parameters are frame-based.
//
// Evaluation conventions (must match core):
// - A segment uses its starting key's interpolation mode.
// - Cubic is Hermite with tangent slopes: Flat = 0, Auto =
//   Catmull-Rom (next - prev) / (t_next - t_prev) (one-sided at
//   the ends), Broken = handle offset / handle time (zero handle
//   time guards to slope 0), Aligned = average of the in/out
//   broken slopes on both sides.
// - Bezier is a cubic Bezier in (time, value) space: control
//   points are key + out handle and next key - in handle.
// - Bool/Discrete values are stepped regardless of mode.
// - Infinity modes apply outside [first, last] key time,
//   independently for pre (before) and post (after).

export function emptyAnimationSystem(): AnimationSystem {
  return {
    layers: [],
    clips: [],
    strips: [],
    state_machines: [],
    parameters: [],
    events: [],
    constraints: [],
    drivers: [],
    procedural: [],
    sequences: [],
    shots: [],
    curve_assets: [],
  };
}

/** True when the system carries anything worth showing. */
export function hasAnimationData(
  system: AnimationSystem | undefined | null,
): boolean {
  if (!system) return false;
  // Core serde skips empty arrays, so any field may be absent.
  const any = (list: unknown[] | undefined) => (list?.length ?? 0) > 0;
  return (
    any(system.layers) ||
    any(system.clips) ||
    any(system.strips) ||
    any(system.state_machines) ||
    any(system.parameters) ||
    any(system.events) ||
    any(system.constraints) ||
    any(system.drivers) ||
    any(system.procedural) ||
    any(system.sequences) ||
    any(system.shots) ||
    any(system.curve_assets)
  );
}

// Core serde skips empty arrays/strings and zero handles, so
// project JSON may omit many fields. normalizeAnimationSystem
// fills the editor view with core defaults (like normalizeLights
// / normalizeNode elsewhere); it never mutates its input.
function pad4(values: number[] | undefined): [number, number, number, number] {
  return [values?.[0] ?? 0, values?.[1] ?? 0, values?.[2] ?? 0, values?.[3] ?? 0];
}

export function normalizeAnimKey(key: Partial<AnimKey>): AnimKey {
  return {
    id: key.id ?? "",
    time: key.time ?? 0,
    value: key.value ?? { Scalar: 0 },
    interpolation: key.interpolation ?? "Linear",
    tangent_mode: key.tangent_mode ?? "Auto",
    in_handle: pad4(key.in_handle),
    out_handle: pad4(key.out_handle),
    in_handle_time: key.in_handle_time ?? 0.33,
    out_handle_time: key.out_handle_time ?? 0.33,
  };
}

export function normalizeAnimTrack(track: Partial<AnimTrack>): AnimTrack {
  return {
    id: track.id ?? "",
    name: track.name ?? "",
    target: track.target ?? "",
    keys: (track.keys ?? []).map(normalizeAnimKey),
    pre_infinity: track.pre_infinity ?? "Constant",
    post_infinity: track.post_infinity ?? "Constant",
    muted: track.muted ?? false,
  };
}

function normalizeAnimEvent(event: Partial<AnimEvent>): AnimEvent {
  return {
    id: event.id ?? "",
    frame: event.frame ?? 0,
    kind: event.kind ?? "",
    name: event.name ?? "",
    payload: event.payload ?? "",
  };
}

export function normalizeAnimationSystem(
  system: Partial<AnimationSystem> | undefined | null,
): AnimationSystem {
  const input = system ?? {};
  const layers: AnimLayer[] = (input.layers ?? []).map((layer) => ({
    id: layer.id ?? "",
    name: layer.name ?? "",
    mode: layer.mode ?? "Replace",
    weight: layer.weight ?? 1,
    muted: layer.muted ?? false,
    solo: layer.solo ?? false,
    mask: layer.mask ?? [],
    tracks: (layer.tracks ?? []).map(normalizeAnimTrack),
  }));
  const clips: AnimClip[] = (input.clips ?? []).map((clip) => ({
    id: clip.id ?? "",
    name: clip.name ?? "",
    owner: clip.owner ?? "",
    start_frame: clip.start_frame ?? 0,
    end_frame: clip.end_frame ?? 0,
    loop_mode: clip.loop_mode ?? "Once",
    tracks: (clip.tracks ?? []).map(normalizeAnimTrack),
    events: (clip.events ?? []).map(normalizeAnimEvent),
  }));
  const strips: ClipStrip[] = (input.strips ?? []).map((strip) => ({
    id: strip.id ?? "",
    clip_id: strip.clip_id ?? "",
    start_frame: strip.start_frame ?? 0,
    duration_frames: strip.duration_frames ?? 0,
    offset_frames: strip.offset_frames ?? 0,
    speed: strip.speed ?? 1,
    reverse: strip.reverse ?? false,
    blend_in_frames: strip.blend_in_frames ?? 0,
    blend_out_frames: strip.blend_out_frames ?? 0,
    mode: strip.mode ?? "Replace",
    weight: strip.weight ?? 1,
    muted: strip.muted ?? false,
  }));
  const stateMachines: StateMachine[] = (input.state_machines ?? []).map(
    (machine) => ({
      id: machine.id ?? "",
      name: machine.name ?? "",
      character: machine.character ?? null,
      entry: machine.entry ?? "",
      states: (machine.states ?? []).map(
        (state): AnimState => ({
          id: state.id ?? "",
          name: state.name ?? "",
          clip: state.clip ?? null,
          speed: state.speed ?? 1,
          loop_mode: state.loop_mode ?? "Once",
          blend_tree: state.blend_tree
            ? {
                parameter: state.blend_tree.parameter ?? "",
                children: (state.blend_tree.children ?? []).map((child) => ({
                  clip: child.clip ?? "",
                  threshold: child.threshold ?? 0,
                })),
              }
            : null,
          duration_frames: state.duration_frames ?? 0,
          x: state.x ?? 0,
          y: state.y ?? 0,
        }),
      ),
      transitions: (machine.transitions ?? []).map(
        (transition): StateTransition => ({
          id: transition.id ?? "",
          from: transition.from ?? null,
          to: transition.to ?? "",
          conditions: (transition.conditions ?? []).map((condition) => ({
            parameter: condition.parameter ?? "",
            op: condition.op ?? "Greater",
            value: condition.value ?? 0,
          })),
          duration_frames: transition.duration_frames ?? 0,
          exit_time: transition.exit_time ?? null,
          interruptible: transition.interruptible ?? true,
        }),
      ),
    }),
  );
  const parameters: AnimParameter[] = (input.parameters ?? []).map(
    (parameter) => ({
      name: parameter.name ?? "",
      kind: parameter.kind ?? "Float",
      default_value: parameter.default_value ?? 0,
      keys: parameter.keys ?? [],
      trigger_frames: parameter.trigger_frames ?? [],
    }),
  );
  const shots: Shot[] = (input.shots ?? []).map((shot) => ({
    id: shot.id ?? "",
    name: shot.name ?? "",
    start_frame: shot.start_frame ?? 0,
    end_frame: shot.end_frame ?? 0,
    camera: shot.camera ?? "",
    transition: shot.transition ?? "Cut",
    transition_frames: shot.transition_frames ?? 0,
  }));
  return {
    layers,
    clips,
    strips,
    state_machines: stateMachines,
    parameters,
    events: (input.events ?? []).map(normalizeAnimEvent),
    constraints: input.constraints ?? [],
    drivers: input.drivers ?? [],
    procedural: input.procedural ?? [],
    sequences: input.sequences ?? [],
    shots,
    curve_assets: input.curve_assets ?? [],
    root_motion: input.root_motion,
  };
}

/** All layer tracks, flattened with their owning layer id/name. */
export function flattenLayerTracks(
  system: AnimationSystem,
): { layerId: string; layerName: string; track: AnimTrack }[] {
  return system.layers.flatMap((layer) =>
    layer.tracks.map((track) => ({
      layerId: layer.id,
      layerName: layer.name,
      track,
    })),
  );
}

// ---- AnimValue helpers -------------------------------------------

export type AnimValueKind =
  | "Scalar"
  | "Vec3"
  | "Quat"
  | "Color"
  | "Bool"
  | "Discrete";

export function valueKind(value: AnimValue): AnimValueKind {
  if ("Scalar" in value) return "Scalar";
  if ("Vec3" in value) return "Vec3";
  if ("Quat" in value) return "Quat";
  if ("Color" in value) return "Color";
  if ("Bool" in value) return "Bool";
  return "Discrete";
}

/** Numeric components (Bool -> [0|1], Discrete -> []). */
export function valueComponents(value: AnimValue): number[] {
  if ("Scalar" in value) return [value.Scalar];
  if ("Vec3" in value) return [...value.Vec3];
  if ("Quat" in value) return [...value.Quat];
  if ("Color" in value) return [...value.Color];
  if ("Bool" in value) return [value.Bool ? 1 : 0];
  return [];
}

export function isNumericValue(value: AnimValue): boolean {
  const kind = valueKind(value);
  return kind !== "Bool" && kind !== "Discrete";
}

/** Rebuild a value of `template`'s kind from numeric components. */
export function componentsToValue(
  template: AnimValue,
  components: number[],
): AnimValue {
  const c = (i: number) => components[i] ?? 0;
  if ("Scalar" in template) return { Scalar: c(0) };
  if ("Vec3" in template) return { Vec3: [c(0), c(1), c(2)] };
  if ("Quat" in template) {
    const q = [c(0), c(1), c(2), c(3)];
    const len = Math.hypot(q[0], q[1], q[2], q[3]);
    return {
      Quat:
        len <= Number.EPSILON
          ? [0, 0, 0, 1]
          : [q[0] / len, q[1] / len, q[2] / len, q[3] / len],
    };
  }
  if ("Color" in template) return { Color: [c(0), c(1), c(2), c(3)] };
  if ("Bool" in template) return { Bool: c(0) >= 0.5 };
  return template;
}

/** Component-wise a + (b - a) * t; Bool/Discrete hold `a` until t=1. */
export function lerpValue(a: AnimValue, b: AnimValue, t: number): AnimValue {
  if (!isNumericValue(a) || !isNumericValue(b)) return t >= 1 ? b : a;
  if ("Quat" in a && "Quat" in b) {
    // Shortest-arc slerp, mirroring core AnimValue::lerp.
    const qa = valueComponents(componentsToValue(a, [...a.Quat]));
    let qb = valueComponents(componentsToValue(b, [...b.Quat]));
    let dot = qa.reduce((sum, v, i) => sum + v * qb[i], 0);
    if (dot < 0) {
      dot = -dot;
      qb = qb.map((v) => -v);
    }
    if (dot > 0.9995) {
      return componentsToValue(a, qa.map((v, i) => v + (qb[i] - v) * t));
    }
    const theta = Math.acos(Math.max(-1, Math.min(1, dot)));
    const sinTheta = Math.sin(theta);
    const wa = Math.sin((1 - t) * theta) / sinTheta;
    const wb = Math.sin(t * theta) / sinTheta;
    return componentsToValue(a, qa.map((v, i) => wa * v + wb * qb[i]));
  }
  const ac = valueComponents(a);
  const bc = valueComponents(b);
  return componentsToValue(
    a,
    ac.map((v, i) => v + ((bc[i] ?? v) - v) * t),
  );
}

/** Add a per-component delta (missing components count as 0). */
export function offsetValue(value: AnimValue, delta: number[]): AnimValue {
  if (!isNumericValue(value)) return value;
  return componentsToValue(
    value,
    valueComponents(value).map((v, i) => v + (delta[i] ?? 0)),
  );
}

// ---- Track evaluation --------------------------------------------

export function sortAnimKeys(keys: AnimKey[]): AnimKey[] {
  return [...keys].sort((a, b) => a.time - b.time);
}

function handleSlope(offset: number, handleTime: number): number {
  return handleTime === 0 ? 0 : offset / handleTime;
}

/**
 * Tangent slopes (value per second, per component) on both sides
 * of keys[index]. `keys` must be sorted by time.
 */
function autoTangentSlope(
  keys: AnimKey[],
  index: number,
  components: number[],
): number[] {
  const key = keys[index];
  const prev = keys[index - 1];
  const next = keys[index + 1];
  return components.map((value, i) => {
    if (prev && next) {
      const dt = next.time - prev.time;
      if (dt === 0) return 0;
      return (
        ((valueComponents(next.value)[i] ?? value) -
          (valueComponents(prev.value)[i] ?? value)) /
        dt
      );
    }
    if (next) {
      const dt = next.time - key.time;
      return dt === 0
        ? 0
        : ((valueComponents(next.value)[i] ?? value) - value) / dt;
    }
    if (prev) {
      const dt = key.time - prev.time;
      return dt === 0
        ? 0
        : (value - (valueComponents(prev.value)[i] ?? value)) / dt;
    }
    return 0;
  });
}

export function keyTangentSlopes(
  keys: AnimKey[],
  index: number,
): { in: number[]; out: number[] } {
  const key = keys[index];
  const components = valueComponents(key.value);
  const zeros = components.map(() => 0);
  if (!isNumericValue(key.value)) return { in: zeros, out: [...zeros] };
  // Core serde omits zero handles; tolerate their absence.
  const brokenIn = components.map((_, i) =>
    handleSlope(key.in_handle?.[i] ?? 0, key.in_handle_time ?? 0.33),
  );
  const brokenOut = components.map((_, i) =>
    handleSlope(key.out_handle?.[i] ?? 0, key.out_handle_time ?? 0.33),
  );
  switch (key.tangent_mode) {
    case "Flat":
      return { in: zeros, out: [...zeros] };
    case "Broken":
      return { in: brokenIn, out: brokenOut };
    case "Aligned": {
      // Core: aligned with both handle slopes zero falls back to
      // the Auto (Catmull-Rom) slope.
      if (brokenIn.every((v) => v === 0) && brokenOut.every((v) => v === 0)) {
        const slope = autoTangentSlope(keys, index, components);
        return { in: slope, out: [...slope] };
      }
      const avg = components.map((_, i) => (brokenIn[i] + brokenOut[i]) / 2);
      return { in: avg, out: [...avg] };
    }
    case "Auto": {
      const slope = autoTangentSlope(keys, index, components);
      return { in: slope, out: [...slope] };
    }
  }
}

function hermite(
  p0: number,
  p1: number,
  m0: number,
  m1: number,
  dt: number,
  u: number,
): number {
  const u2 = u * u;
  const u3 = u2 * u;
  return (
    (2 * u3 - 3 * u2 + 1) * p0 +
    (u3 - 2 * u2 + u) * dt * m0 +
    (-2 * u3 + 3 * u2) * p1 +
    (u3 - u2) * dt * m1
  );
}

function cubicAt(u: number, a: number, b: number, c: number, d: number): number {
  const v = 1 - u;
  return v * v * v * a + 3 * v * v * u * b + 3 * v * u * u * c + u * u * u * d;
}

/** Evaluate one segment; keys sorted, a = keys[index], b = next. */
function evaluateSegment(keys: AnimKey[], index: number, time: number): AnimValue {
  const a = keys[index];
  const b = keys[index + 1];
  if (!b || time <= a.time) return a.value;
  if (time >= b.time) return b.value;
  if (!isNumericValue(a.value) || a.interpolation === "Stepped") return a.value;
  const dt = b.time - a.time;
  if (dt <= 0) return b.value;
  const u = (time - a.time) / dt;
  const ac = valueComponents(a.value);
  const bc = valueComponents(b.value);
  switch (a.interpolation) {
    case "Linear":
      return lerpValue(a.value, b.value, u);
    case "Cubic": {
      const m0 = keyTangentSlopes(keys, index).out;
      const m1 = keyTangentSlopes(keys, index + 1).in;
      return componentsToValue(
        a.value,
        ac.map((p0, i) => hermite(p0, bc[i] ?? p0, m0[i] ?? 0, m1[i] ?? 0, dt, u)),
      );
    }
    case "Bezier": {
      // Control times clamped into the segment so x(u) stays
      // monotonic and bisection is sound (core eval_segment).
      let x1 = Math.min(b.time, a.time + Math.abs(a.out_handle_time ?? 0.33));
      let x2 = Math.max(a.time, b.time - Math.abs(b.in_handle_time ?? 0.33));
      if (x1 > x2) {
        x1 = a.time + dt / 3;
        x2 = a.time + (2 * dt) / 3;
      }
      let lo = 0;
      let hi = 1;
      for (let i = 0; i < 40; i += 1) {
        const mid = (lo + hi) / 2;
        if (cubicAt(mid, a.time, x1, x2, b.time) < time) lo = mid;
        else hi = mid;
      }
      const s = (lo + hi) / 2;
      return componentsToValue(
        a.value,
        ac.map((p0, i) =>
          cubicAt(
            s,
            p0,
            p0 + (a.out_handle?.[i] ?? 0),
            (bc[i] ?? p0) - (b.in_handle?.[i] ?? 0),
            bc[i] ?? p0,
          ),
        ),
      );
    }
    default:
      return a.value;
  }
}

/** Evaluate inside [first, last] key time (keys sorted, non-empty). */
function evaluateInRange(keys: AnimKey[], time: number): AnimValue {
  const first = keys[0];
  const last = keys[keys.length - 1];
  if (time <= first.time) return first.value;
  if (time >= last.time) return last.value;
  let index = keys.findIndex((k) => k.time > time) - 1;
  if (index < 0) index = 0;
  if (index > keys.length - 2) index = keys.length - 2;
  return evaluateSegment(keys, index, time);
}

function mod(n: number, m: number): number {
  return ((n % m) + m) % m;
}

/**
 * Evaluate a track at `time` seconds, applying pre/post infinity
 * modes outside the keyed range. Returns null for an empty track.
 */
export function evaluateAnimTrack(
  track: AnimTrack,
  time: number,
): AnimValue | null {
  const keys = sortAnimKeys(track.keys);
  if (keys.length === 0) return null;
  const first = keys[0];
  const last = keys[keys.length - 1];
  if (time >= first.time && time <= last.time) {
    return evaluateInRange(keys, time);
  }
  const before = time < first.time;
  const mode: InfinityMode = before ? track.pre_infinity : track.post_infinity;
  const duration = last.time - first.time;
  if (duration <= 0) return first.value;
  switch (mode) {
    case "Constant":
      return before ? first.value : last.value;
    case "Linear": {
      if (!isNumericValue(first.value)) return before ? first.value : last.value;
      const endpoint = before ? first : last;
      const slopes = before
        ? keyTangentSlopes(keys, 0).in
        : keyTangentSlopes(keys, keys.length - 1).out;
      return offsetValue(
        endpoint.value,
        slopes.map((s) => s * (time - endpoint.time)),
      );
    }
    case "Cycle":
      return evaluateInRange(keys, first.time + mod(time - first.time, duration));
    case "CycleOffset": {
      const cycles = Math.floor((time - first.time) / duration);
      const wrapped = time - cycles * duration;
      const base = evaluateInRange(keys, wrapped);
      const delta = valueComponents(last.value).map(
        (v, i) => (v - (valueComponents(first.value)[i] ?? v)) * cycles,
      );
      return offsetValue(base, delta);
    }
    case "Oscillate": {
      const phase = mod(time - first.time, 2 * duration);
      const t =
        phase <= duration
          ? first.time + phase
          : first.time + 2 * duration - phase;
      return evaluateInRange(keys, t);
    }
  }
}

/** One numeric component of a track at `time` (null if none). */
export function evaluateAnimTrackComponent(
  track: AnimTrack,
  time: number,
  component = 0,
): number | null {
  const value = evaluateAnimTrack(track, time);
  if (!value) return null;
  const components = valueComponents(value);
  return components[component] ?? null;
}

/** Polyline samples of one component, for SVG curve rendering. */
export function sampleAnimTrack(
  track: AnimTrack,
  fromTime: number,
  toTime: number,
  steps: number,
  component = 0,
): { time: number; value: number }[] {
  const out: { time: number; value: number }[] = [];
  const n = Math.max(2, steps);
  for (let i = 0; i < n; i += 1) {
    const time = fromTime + ((toTime - fromTime) * i) / (n - 1);
    const value = evaluateAnimTrackComponent(track, time, component);
    if (value !== null) out.push({ time, value });
  }
  return out;
}

// ---- Curve editor model ------------------------------------------

/** Multi-track key selection: trackId -> selected key ids. */
export type CurveSelection = Record<string, string[]>;

export function emptyCurveSelection(): CurveSelection {
  return {};
}

export function isKeySelected(
  selection: CurveSelection,
  trackId: string,
  keyId: string,
): boolean {
  return (selection[trackId] ?? []).includes(keyId);
}

export function selectionCount(selection: CurveSelection): number {
  return Object.values(selection).reduce((sum, ids) => sum + ids.length, 0);
}

/**
 * Toggle one key. Non-additive selection replaces the whole
 * selection with just this key (or clears it when it was the
 * only selected key).
 */
export function toggleKeySelection(
  selection: CurveSelection,
  trackId: string,
  keyId: string,
  additive: boolean,
): CurveSelection {
  const selected = isKeySelected(selection, trackId, keyId);
  if (!additive) {
    return selected && selectionCount(selection) === 1
      ? {}
      : { [trackId]: [keyId] };
  }
  const ids = selection[trackId] ?? [];
  const nextIds = selected ? ids.filter((id) => id !== keyId) : [...ids, keyId];
  const next = { ...selection };
  if (nextIds.length === 0) delete next[trackId];
  else next[trackId] = nextIds;
  return next;
}

export function selectAllTrackKeys(
  selection: CurveSelection,
  track: AnimTrack,
): CurveSelection {
  return { ...selection, [track.id]: track.keys.map((k) => k.id) };
}

export function selectedKeys(
  tracks: AnimTrack[],
  selection: CurveSelection,
): { track: AnimTrack; key: AnimKey }[] {
  const out: { track: AnimTrack; key: AnimKey }[] = [];
  for (const track of tracks) {
    const ids = new Set(selection[track.id] ?? []);
    for (const key of track.keys) {
      if (ids.has(key.id)) out.push({ track, key });
    }
  }
  return out;
}

/**
 * Padded value range across tracks' keys. With `component`, only
 * that component counts; otherwise every numeric component does
 * (the shared axis for multi-track normalized display).
 */
export function animValueRange(
  tracks: AnimTrack[],
  component?: number,
): { min: number; max: number } {
  let min = Infinity;
  let max = -Infinity;
  for (const track of tracks) {
    for (const key of track.keys) {
      const components = valueComponents(key.value);
      const used =
        component === undefined ? components : components.slice(component, component + 1);
      for (const v of used) {
        if (Number.isFinite(v)) {
          min = Math.min(min, v);
          max = Math.max(max, v);
        }
      }
    }
  }
  if (!Number.isFinite(min)) return { min: -1, max: 1 };
  if (max - min < 1e-6) return { min: min - 0.5, max: max + 0.5 };
  const pad = (max - min) * 0.15;
  return { min: min - pad, max: max + pad };
}

/** Map a value into [0, 1] of a range (for normalized display). */
export function normalizeValue(
  value: number,
  range: { min: number; max: number },
): number {
  const span = range.max - range.min;
  return span === 0 ? 0.5 : (value - range.min) / span;
}

export function denormalizeValue(
  normalized: number,
  range: { min: number; max: number },
): number {
  return range.min + normalized * (range.max - range.min);
}

/**
 * Zoom-independent curve viewport: a time/value window mapped
 * onto a pixel box. All transforms are pure functions of the
 * view, so zoom/pan never touch key data.
 */
export interface CurveView {
  timeStart: number;
  timeEnd: number;
  valueMin: number;
  valueMax: number;
  width: number;
  height: number;
}

export function curveTimeToX(view: CurveView, time: number): number {
  const span = view.timeEnd - view.timeStart;
  return span === 0 ? 0 : ((time - view.timeStart) / span) * view.width;
}
export function curveXToTime(view: CurveView, x: number): number {
  return view.timeStart + (x / Math.max(1, view.width)) * (view.timeEnd - view.timeStart);
}
export function curveValueToY(view: CurveView, value: number): number {
  const span = view.valueMax - view.valueMin;
  return span === 0
    ? view.height / 2
    : view.height - ((value - view.valueMin) / span) * view.height;
}
export function curveYToValue(view: CurveView, y: number): number {
  return (
    view.valueMin +
    ((view.height - y) / Math.max(1, view.height)) * (view.valueMax - view.valueMin)
  );
}
export function curvePointToPixel(
  view: CurveView,
  time: number,
  value: number,
): { x: number; y: number } {
  return { x: curveTimeToX(view, time), y: curveValueToY(view, value) };
}
export function curvePixelToPoint(
  view: CurveView,
  x: number,
  y: number,
): { time: number; value: number } {
  return { time: curveXToTime(view, x), value: curveYToValue(view, y) };
}

/** View fitting all tracks (time from 0 or first key) into a box. */
export function fitCurveView(
  tracks: AnimTrack[],
  width: number,
  height: number,
  opts: { durationSec?: number; component?: number } = {},
): CurveView {
  let lastKey = 0;
  for (const track of tracks) {
    for (const key of track.keys) lastKey = Math.max(lastKey, key.time);
  }
  const timeEnd = Math.max(0.1, opts.durationSec ?? 0, lastKey);
  const range = animValueRange(tracks, opts.component);
  return {
    timeStart: 0,
    timeEnd,
    valueMin: range.min,
    valueMax: range.max,
    width,
    height,
  };
}

/** Scale the time/value spans by 1/factor around a center point. */
export function zoomCurveView(
  view: CurveView,
  factor: number,
  centerTime?: number,
  centerValue?: number,
): CurveView {
  const f = Math.max(0.05, Math.min(20, factor));
  const ct = centerTime ?? (view.timeStart + view.timeEnd) / 2;
  const cv = centerValue ?? (view.valueMin + view.valueMax) / 2;
  const timeSpan = Math.max(1e-4, (view.timeEnd - view.timeStart) / f);
  const valueSpan = Math.max(1e-6, (view.valueMax - view.valueMin) / f);
  const timeFrac =
    view.timeEnd === view.timeStart
      ? 0.5
      : (ct - view.timeStart) / (view.timeEnd - view.timeStart);
  const valueFrac =
    view.valueMax === view.valueMin
      ? 0.5
      : (cv - view.valueMin) / (view.valueMax - view.valueMin);
  const timeStart = ct - timeFrac * timeSpan;
  const valueMin = cv - valueFrac * valueSpan;
  return {
    ...view,
    timeStart,
    timeEnd: timeStart + timeSpan,
    valueMin,
    valueMax: valueMin + valueSpan,
  };
}

export function panCurveView(
  view: CurveView,
  deltaTime: number,
  deltaValue: number,
): CurveView {
  return {
    ...view,
    timeStart: view.timeStart + deltaTime,
    timeEnd: view.timeEnd + deltaTime,
    valueMin: view.valueMin + deltaValue,
    valueMax: view.valueMax + deltaValue,
  };
}

/**
 * Apply a tangent-handle drag: set one side's handle time/offset.
 * Aligned keys mirror the slope onto the other side (keeping its
 * handle time, or adopting this one when it was zero); Broken
 * keys move only the dragged side; Auto/Flat keys become Broken
 * (a manual handle is an explicit tangent).
 */
export function dragTangentHandle(
  key: AnimKey,
  side: "in" | "out",
  handleTime: number,
  handleOffset: number[],
): AnimKey {
  const time = Math.max(0, handleTime);
  const offset: [number, number, number, number] = [
    handleOffset[0] ?? 0,
    handleOffset[1] ?? 0,
    handleOffset[2] ?? 0,
    handleOffset[3] ?? 0,
  ];
  const next: AnimKey = {
    ...key,
    in_handle: [...(key.in_handle ?? [0, 0, 0, 0])] as AnimKey["in_handle"],
    out_handle: [...(key.out_handle ?? [0, 0, 0, 0])] as AnimKey["out_handle"],
    tangent_mode: key.tangent_mode === "Aligned" ? "Aligned" : "Broken",
  };
  if (side === "in") {
    next.in_handle = offset;
    next.in_handle_time = time;
  } else {
    next.out_handle = offset;
    next.out_handle_time = time;
  }
  if (next.tangent_mode === "Aligned") {
    const otherTime =
      side === "in" ? next.out_handle_time : next.in_handle_time;
    const mirroredTime = otherTime === 0 ? time : otherTime;
    const mirrored = offset.map((v) =>
      time === 0 ? 0 : (v / time) * mirroredTime,
    ) as [number, number, number, number];
    if (side === "in") {
      next.out_handle = mirrored;
      next.out_handle_time = mirroredTime;
    } else {
      next.in_handle = mirrored;
      next.in_handle_time = mirroredTime;
    }
  }
  return next;
}

// ---- Batch key edits (immutable; untouched tracks keep identity) --

function mapSelectedKeys(
  tracks: AnimTrack[],
  selection: CurveSelection,
  fn: (key: AnimKey) => AnimKey | null,
): AnimTrack[] {
  return tracks.map((track) => {
    const ids = selection[track.id];
    if (!ids || ids.length === 0) return track;
    const idSet = new Set(ids);
    const keys: AnimKey[] = [];
    for (const key of track.keys) {
      if (!idSet.has(key.id)) {
        keys.push(key);
      } else {
        const mapped = fn(key);
        if (mapped) keys.push(mapped);
      }
    }
    return { ...track, keys: sortAnimKeys(keys) };
  });
}

/**
 * Move selected keys by dt seconds and a value delta. `dv` as a
 * number applies to every numeric component; as an array it is
 * per-component. Key times clamp at 0.
 */
export function moveSelectedKeys(
  tracks: AnimTrack[],
  selection: CurveSelection,
  dt: number,
  dv: number | number[],
): AnimTrack[] {
  const delta = typeof dv === "number" ? [dv, dv, dv, dv] : dv;
  return mapSelectedKeys(tracks, selection, (key) => ({
    ...key,
    time: Math.max(0, key.time + dt),
    value: offsetValue(key.value, delta),
  }));
}

export function deleteSelectedKeys(
  tracks: AnimTrack[],
  selection: CurveSelection,
): AnimTrack[] {
  return mapSelectedKeys(tracks, selection, () => null);
}

export function setSelectedInterpolation(
  tracks: AnimTrack[],
  selection: CurveSelection,
  interpolation: KeyInterpolation,
): AnimTrack[] {
  return mapSelectedKeys(tracks, selection, (key) => ({ ...key, interpolation }));
}

export function setSelectedTangentMode(
  tracks: AnimTrack[],
  selection: CurveSelection,
  tangentMode: TangentMode,
): AnimTrack[] {
  return mapSelectedKeys(tracks, selection, (key) => ({
    ...key,
    tangent_mode: tangentMode,
  }));
}

// ---- Snapping ------------------------------------------------------

export type SnapKind = "frame" | "marker" | "clip-edge" | "audio-cue";

export interface SnapSources {
  /** Enables the frame grid and frame->second conversion. */
  fps?: number;
  /** Marker frames. */
  markers?: number[];
  /** Clip start/end frames. */
  clipEdges?: number[];
  /** Audio cue (dialogue/word) frames. */
  audioCues?: number[];
}

export interface SnapResult {
  time: number;
  frame: number | null;
  kind: SnapKind | null;
}

/**
 * Snap a time (seconds) to the nearest candidate within
 * `thresholdSeconds`: frame grid, markers, clip edges, audio
 * cues. Ties prefer the more specific source (marker > clip
 * edge > audio cue > frame grid). Frame-based sources need
 * `fps`; without it only the input time is returned.
 */
export function snapTime(
  time: number,
  sources: SnapSources,
  thresholdSeconds: number,
): SnapResult {
  const fps = sources.fps;
  if (!fps || fps <= 0) return { time, frame: null, kind: null };
  const candidates: { frame: number; kind: SnapKind }[] = [
    ...(sources.markers ?? []).map((frame) => ({ frame, kind: "marker" as const })),
    ...(sources.clipEdges ?? []).map((frame) => ({
      frame,
      kind: "clip-edge" as const,
    })),
    ...(sources.audioCues ?? []).map((frame) => ({
      frame,
      kind: "audio-cue" as const,
    })),
    { frame: Math.round(time * fps), kind: "frame" as const },
  ];
  let best: { frame: number; kind: SnapKind; distance: number } | null = null;
  for (const candidate of candidates) {
    const distance = Math.abs(candidate.frame / fps - time);
    if (distance <= thresholdSeconds && (!best || distance < best.distance)) {
      best = { ...candidate, distance };
    }
  }
  if (!best) return { time, frame: null, kind: null };
  return { time: best.frame / fps, frame: best.frame, kind: best.kind };
}

/** Frame-domain snapping (threshold in frames). */
export function snapFrameToSources(
  frame: number,
  sources: Omit<SnapSources, "fps"> & { gridStep?: number },
  thresholdFrames: number,
): { frame: number; kind: SnapKind | null } {
  const step = sources.gridStep ?? 1;
  const grid = Math.round(frame / step) * step;
  const candidates: { frame: number; kind: SnapKind }[] = [
    ...(sources.markers ?? []).map((f) => ({ frame: f, kind: "marker" as const })),
    ...(sources.clipEdges ?? []).map((f) => ({ frame: f, kind: "clip-edge" as const })),
    ...(sources.audioCues ?? []).map((f) => ({ frame: f, kind: "audio-cue" as const })),
    { frame: grid, kind: "frame" as const },
  ];
  let best: { frame: number; kind: SnapKind; distance: number } | null = null;
  for (const candidate of candidates) {
    const distance = Math.abs(candidate.frame - frame);
    if (distance <= thresholdFrames && (!best || distance < best.distance)) {
      best = { ...candidate, distance };
    }
  }
  return best ? { frame: best.frame, kind: best.kind } : { frame, kind: null };
}

// ---- Timeline zoom / follow ----------------------------------------

/** pxPerFrame that fits `totalFrames` into a viewport width. */
export function fitZoomPxPerFrame(
  totalFrames: number,
  viewportWidthPx: number,
  opts: { min?: number; max?: number; paddingPx?: number } = {},
): number {
  const min = opts.min ?? 0.1;
  const max = opts.max ?? 32;
  const usable = Math.max(1, viewportWidthPx - (opts.paddingPx ?? 0));
  const fit = usable / Math.max(1, totalFrames);
  return Math.max(min, Math.min(max, fit));
}

/** Zoom + scroll that fits a frame range into a viewport. */
export function zoomToFrameRange(
  startFrame: number,
  endFrame: number,
  viewportWidthPx: number,
  opts: { min?: number; max?: number; paddingPx?: number } = {},
): { pxPerFrame: number; scrollLeftPx: number } {
  const pxPerFrame = fitZoomPxPerFrame(
    Math.max(1, endFrame - startFrame),
    viewportWidthPx,
    opts,
  );
  return {
    pxPerFrame,
    scrollLeftPx: Math.max(0, startFrame * pxPerFrame - (opts.paddingPx ?? 0) / 2),
  };
}

/**
 * Playhead-follow: keep the current scroll while the playhead is
 * comfortably inside the viewport; page so it lands at the left
 * margin when it leaves either side.
 */
export function playheadFollowScroll(opts: {
  playheadFrame: number;
  pxPerFrame: number;
  viewportWidthPx: number;
  scrollLeftPx: number;
  marginPx?: number;
}): number {
  const margin = opts.marginPx ?? 48;
  const x = opts.playheadFrame * opts.pxPerFrame;
  const left = opts.scrollLeftPx + margin;
  const right = opts.scrollLeftPx + Math.max(margin, opts.viewportWidthPx - margin);
  if (x >= left && x <= right) return opts.scrollLeftPx;
  return Math.max(0, x - margin);
}

// ---- Shots -----------------------------------------------------------

/**
 * Shot active at `frame` (start inclusive, end exclusive).
 * Overlapping shots resolve to the last one in the list.
 */
export function activeShotAtFrame(shots: Shot[], frame: number): Shot | null {
  let active: Shot | null = null;
  for (const shot of shots) {
    if (frame >= shot.start_frame && frame < shot.end_frame) active = shot;
  }
  return active;
}

/** 0..1 progress through a shot at `frame` (clamped). */
export function shotProgress(shot: Shot, frame: number): number {
  const span = shot.end_frame - shot.start_frame;
  if (span <= 0) return 0;
  return Math.max(0, Math.min(1, (frame - shot.start_frame) / span));
}

// ---- Parameters ------------------------------------------------------

/**
 * Parameter value at a frame (core AnimParameter::value_at).
 * Float keys interpolate linearly (first value before the first
 * key, last value held after, default only with no keys); Bool
 * keys step from the default (0/1); Trigger is 1 only on its
 * trigger frames.
 */
export function parameterValueAtFrame(
  parameter: AnimParameter,
  frame: number,
): number {
  if (parameter.kind === "Trigger") {
    return parameter.trigger_frames.includes(frame) ? 1 : 0;
  }
  const keys = [...parameter.keys].sort((a, b) => a.frame - b.frame);
  if (parameter.kind === "Bool") {
    // Step from the default through every key at or before frame.
    let value = parameter.default_value;
    for (const key of keys) {
      if (key.frame <= frame) value = key.value;
    }
    return value !== 0 ? 1 : 0;
  }
  if (keys.length === 0) return parameter.default_value;
  // Core: before the first float key, its value already applies.
  if (frame <= keys[0].frame) return keys[0].value;
  if (frame >= keys[keys.length - 1].frame) return keys[keys.length - 1].value;
  let index = keys.findIndex((k) => k.frame > frame) - 1;
  if (index < 0) index = 0;
  const a = keys[index];
  const b = keys[index + 1];
  if (!b) return a.value;
  const span = b.frame - a.frame;
  if (span <= 0) return b.value;
  return a.value + (b.value - a.value) * ((frame - a.frame) / span);
}

// ---- Blend trees -----------------------------------------------------

/**
 * 1D threshold blend weights at a parameter value: the two
 * neighbouring children split linearly, outside the threshold
 * range the nearest child takes all weight. Weights sum to 1
 * (empty tree -> no weights). Returned in threshold order.
 */
export function blendTreeWeights(
  tree: BlendTree,
  value: number,
): { clip: string; threshold: number; weight: number }[] {
  const children = [...tree.children].sort((a, b) => a.threshold - b.threshold);
  if (children.length === 0) return [];
  const weights = children.map((child) => ({
    clip: child.clip,
    threshold: child.threshold,
    weight: 0,
  }));
  if (value <= children[0].threshold) {
    weights[0].weight = 1;
    return weights;
  }
  const last = children.length - 1;
  if (value >= children[last].threshold) {
    weights[last].weight = 1;
    return weights;
  }
  for (let i = 0; i < last; i += 1) {
    const a = children[i];
    const b = children[i + 1];
    if (value >= a.threshold && value <= b.threshold) {
      const span = b.threshold - a.threshold;
      const t = span === 0 ? 1 : (value - a.threshold) / span;
      weights[i].weight = 1 - t;
      weights[i + 1].weight = t;
      return weights;
    }
  }
  weights[last].weight = 1;
  return weights;
}

// ---- State machine graph ---------------------------------------------

export function conditionLabel(condition: TransitionCondition): string {
  const value = Number.isInteger(condition.value)
    ? String(condition.value)
    : condition.value.toFixed(2);
  switch (condition.op) {
    case "Greater":
      return `${condition.parameter} > ${value}`;
    case "Less":
      return `${condition.parameter} < ${value}`;
    case "Equal":
      return `${condition.parameter} == ${value}`;
    case "NotEqual":
      return `${condition.parameter} != ${value}`;
    case "True":
      return `${condition.parameter} == true`;
    case "False":
      return `${condition.parameter} == false`;
    case "Triggered":
      return `${condition.parameter} (trigger)`;
  }
}

export function transitionLabel(transition: StateTransition): string {
  const parts = transition.conditions.map(conditionLabel);
  if (transition.exit_time !== null) {
    parts.push(`exit ≥ ${transition.exit_time.toFixed(2)}`);
  }
  return parts.length > 0 ? parts.join(" && ") : "always";
}

export interface StateGraphNode {
  id: string;
  name: string;
  clip: string | null;
  x: number;
  y: number;
  isEntry: boolean;
}
export interface StateGraphEdge {
  id: string;
  /** Source state id; null = any-state. */
  from: string | null;
  to: string;
  label: string;
  isAnyState: boolean;
}
export interface StateGraph {
  nodes: StateGraphNode[];
  edges: StateGraphEdge[];
  /** Pseudo-node position for any-state transitions, if any. */
  anyState: { x: number; y: number } | null;
  bounds: { minX: number; minY: number; width: number; height: number };
}

/**
 * Graph layout for a state machine. Authored x/y positions win
 * when any state carries one; an all-(0,0) machine gets a BFS
 * auto-layout from the entry state (depth = column).
 */
export function stateMachineGraph(machine: StateMachine): StateGraph {
  const authored = machine.states.some((s) => s.x !== 0 || s.y !== 0);
  const positions = new Map<string, { x: number; y: number }>();
  if (authored) {
    for (const state of machine.states) {
      positions.set(state.id, { x: state.x, y: state.y });
    }
  } else {
    const depth = new Map<string, number>();
    const queue: string[] = [];
    if (machine.states.some((s) => s.id === machine.entry)) {
      depth.set(machine.entry, 0);
      queue.push(machine.entry);
    }
    while (queue.length > 0) {
      const current = queue.shift() as string;
      for (const transition of machine.transitions) {
        if (transition.from === current && !depth.has(transition.to)) {
          depth.set(transition.to, (depth.get(current) ?? 0) + 1);
          queue.push(transition.to);
        }
      }
    }
    let maxDepth = 0;
    for (const d of depth.values()) maxDepth = Math.max(maxDepth, d);
    const rowInColumn = new Map<number, number>();
    for (const state of machine.states) {
      const column = depth.get(state.id) ?? maxDepth + 1;
      const row = rowInColumn.get(column) ?? 0;
      rowInColumn.set(column, row + 1);
      positions.set(state.id, { x: column * 190, y: row * 96 });
    }
  }
  const nodes: StateGraphNode[] = machine.states.map((state) => ({
    id: state.id,
    name: state.name,
    clip: state.clip,
    x: positions.get(state.id)?.x ?? 0,
    y: positions.get(state.id)?.y ?? 0,
    isEntry: state.id === machine.entry,
  }));
  const edges: StateGraphEdge[] = machine.transitions.map((transition) => ({
    id: transition.id,
    from: transition.from,
    to: transition.to,
    label: transitionLabel(transition),
    isAnyState: transition.from === null,
  }));
  const minX = Math.min(0, ...nodes.map((n) => n.x));
  const minY = Math.min(0, ...nodes.map((n) => n.y));
  // Any-state pseudo-node sits above the leftmost state so the
  // graph stays narrow enough for the bottom panel.
  const anyState = edges.some((e) => e.isAnyState)
    ? { x: minX, y: minY - 84 }
    : null;
  const allX = [...nodes.map((n) => n.x), ...(anyState ? [anyState.x] : [])];
  const allY = [...nodes.map((n) => n.y), ...(anyState ? [anyState.y] : [])];
  const boundsMinX = Math.min(0, ...allX);
  const boundsMinY = Math.min(0, ...allY);
  return {
    nodes,
    edges,
    anyState,
    bounds: {
      minX: boundsMinX,
      minY: boundsMinY,
      width: Math.max(1, Math.max(0, ...allX) - boundsMinX),
      height: Math.max(1, Math.max(0, ...allY) - boundsMinY),
    },
  };
}

// ---- Easing presets ----------------------------------------------------

export interface EasingPreset {
  name: string;
  /** Cubic bezier control points [x1, y1, x2, y2]. */
  bezier: [number, number, number, number];
}

/** Common CSS / easings.net presets (single-cubic-bezier only). */
export const EASING_PRESETS: EasingPreset[] = [
  { name: "linear", bezier: [0, 0, 1, 1] },
  { name: "ease", bezier: [0.25, 0.1, 0.25, 1] },
  { name: "ease-in", bezier: [0.42, 0, 1, 1] },
  { name: "ease-out", bezier: [0, 0, 0.58, 1] },
  { name: "ease-in-out", bezier: [0.42, 0, 0.58, 1] },
  { name: "ease-in-quad", bezier: [0.11, 0, 0.5, 0] },
  { name: "ease-out-quad", bezier: [0.5, 1, 0.89, 1] },
  { name: "ease-in-out-quad", bezier: [0.45, 0, 0.55, 1] },
  { name: "ease-in-cubic", bezier: [0.32, 0, 0.67, 0] },
  { name: "ease-out-cubic", bezier: [0.33, 1, 0.68, 1] },
  { name: "ease-in-out-cubic", bezier: [0.65, 0, 0.35, 1] },
  { name: "ease-in-quart", bezier: [0.5, 0, 0.75, 0] },
  { name: "ease-out-quart", bezier: [0.25, 1, 0.5, 1] },
  { name: "ease-in-out-quart", bezier: [0.76, 0, 0.24, 1] },
  { name: "ease-in-back", bezier: [0.36, 0, 0.66, -0.56] },
  { name: "ease-out-back", bezier: [0.34, 1.56, 0.64, 1] },
  { name: "ease-in-out-back", bezier: [0.68, -0.6, 0.32, 1.6] },
];

export function easingPresetByName(name: string): EasingPreset | undefined {
  return EASING_PRESETS.find((preset) => preset.name === name);
}

/** Apply a curve asset / bezier easing at t in [0, 1]. */
export function applyCurveEasing(
  easing: CurveAsset["easing"] | EasingPreset,
  t: number,
): number {
  const [x1, y1, x2, y2] = Array.isArray(easing) ? easing : easing.bezier;
  return applyEasing({ Bezier: { x1, y1, x2, y2 } }, t);
}
