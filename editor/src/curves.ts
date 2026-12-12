import type { Easing, LoopMode, Vec3, Vec3Keyframe } from "./types";

// Keyframe curve math: a mirror of rm-animation's Easing::apply
// and Track::sample (same formulas, same bisection Bezier solve)
// so the editor curve shows exactly what the renderer evaluates.
// Key times are seconds; frames convert through the project fps.

export function applyEasing(easing: Easing | undefined, t: number): number {
  const x = Math.max(0, Math.min(1, t));
  if (easing === undefined || easing === "Linear") return x;
  if (easing === "Step") return x >= 1 ? 1 : 0;
  if (easing === "Smoothstep") return x * x * (3 - 2 * x);
  if (easing === "Cubic") {
    if (x < 0.5) return 4 * x * x * x;
    const u = -2 * x + 2;
    return 1 - (u * u * u) / 2;
  }
  const { x1, y1, x2, y2 } = easing.Bezier;
  return cubicBezierEase(x1, y1, x2, y2, x);
}

function cubicBezierEase(
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  t: number,
): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  const bez = (u: number, a: number, b: number) => {
    const v = 1 - u;
    return 3 * v * v * u * a + 3 * v * u * u * b + u * u * u;
  };
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 32; i += 1) {
    const mid = (lo + hi) / 2;
    if (bez(mid, x1, x2) < t) lo = mid;
    else hi = mid;
  }
  return bez((lo + hi) / 2, y1, y2);
}

export function frameToTime(frame: number, fps: number): number {
  return frame / Math.max(1, fps);
}
export function timeToFrame(time: number, fps: number): number {
  return Math.round(time * Math.max(1, fps));
}

export function sortKeys(keys: Vec3Keyframe[]): Vec3Keyframe[] {
  return [...keys].sort((a, b) => a.time - b.time);
}

/** Mirror of rm-animation Track::validate; throws with its messages. */
export function validateKeys(keys: Vec3Keyframe[]): void {
  if (keys.length === 0) throw new Error("track has no keyframes");
  keys.forEach((key, index) => {
    if (!Number.isFinite(key.time) || key.time < 0) {
      throw new Error(`keyframe time must be finite and >= 0 (key ${index} at ${key.time}s)`);
    }
    if (index > 0 && key.time <= keys[index - 1].time) {
      throw new Error(
        `keyframe times must be strictly increasing (key ${index} at ${key.time}s)`,
      );
    }
    if (![key.value.x, key.value.y, key.value.z].every(Number.isFinite)) {
      throw new Error(`keyframe value must be finite (key ${index})`);
    }
    if (key.easing && typeof key.easing === "object") {
      const { x1, x2 } = key.easing.Bezier;
      if (!(x1 >= 0 && x1 <= 1) || !(x2 >= 0 && x2 <= 1)) {
        throw new Error(`bezier easing x components must be in [0, 1] (key ${index})`);
      }
    }
  });
}

function mapTime(keys: Vec3Keyframe[], time: number, loopMode: LoopMode): number {
  const first = keys[0].time;
  const last = keys[keys.length - 1].time;
  const duration = last - first;
  if (duration <= 0) return first;
  if (loopMode === "Loop") {
    return first + (((time - first) % duration) + duration) % duration;
  }
  if (loopMode === "PingPong") {
    const cycle = (((time - first) % (2 * duration)) + 2 * duration) % (2 * duration);
    return cycle <= duration ? first + cycle : first + 2 * duration - cycle;
  }
  return Math.max(first, Math.min(last, time));
}

/** Sample a Vec3 track at `time` seconds (rm-animation semantics). */
export function sampleTrack(
  keys: Vec3Keyframe[],
  time: number,
  loopMode: LoopMode = "Once",
): Vec3 {
  if (keys.length === 0) return { x: 0, y: 0, z: 0 };
  if (keys.length === 1) return { ...keys[0].value };
  const t = mapTime(keys, time, loopMode);
  if (t <= keys[0].time) return { ...keys[0].value };
  const last = keys[keys.length - 1];
  if (t >= last.time) return { ...last.value };
  let idx = keys.findIndex((k) => k.time > t);
  if (idx < 1) idx = keys.length - 1;
  const a = keys[idx - 1];
  const b = keys[idx];
  const progress = (t - a.time) / (b.time - a.time);
  const e = applyEasing(a.easing, progress);
  return {
    x: a.value.x + (b.value.x - a.value.x) * e,
    y: a.value.y + (b.value.y - a.value.y) * e,
    z: a.value.z + (b.value.z - a.value.z) * e,
  };
}

export type Axis = "x" | "y" | "z";

/** Polyline samples of one axis for SVG rendering. */
export function sampleCurve(
  keys: Vec3Keyframe[],
  axis: Axis,
  fromTime: number,
  toTime: number,
  steps: number,
  loopMode: LoopMode = "Once",
): { time: number; value: number }[] {
  const out: { time: number; value: number }[] = [];
  const n = Math.max(2, steps);
  for (let i = 0; i < n; i += 1) {
    const time = fromTime + ((toTime - fromTime) * i) / (n - 1);
    out.push({ time, value: sampleTrack(keys, time, loopMode)[axis] });
  }
  return out;
}

/** Value range across keys (padded), for curve Y scaling. */
export function valueRange(keys: Vec3Keyframe[]): { min: number; max: number } {
  let min = Infinity;
  let max = -Infinity;
  for (const key of keys) {
    for (const axis of ["x", "y", "z"] as Axis[]) {
      min = Math.min(min, key.value[axis]);
      max = Math.max(max, key.value[axis]);
    }
  }
  if (!Number.isFinite(min)) return { min: -1, max: 1 };
  if (max - min < 1e-6) return { min: min - 0.5, max: max + 0.5 };
  const pad = (max - min) * 0.15;
  return { min: min - pad, max: max + pad };
}

// ---- Key list editing (pure; each returns a new sorted list) ----

/**
 * Insert a key, replacing any key at (nearly) the same time so
 * times stay strictly increasing.
 */
export function addKey(keys: Vec3Keyframe[], key: Vec3Keyframe): Vec3Keyframe[] {
  const kept = keys.filter((k) => Math.abs(k.time - key.time) > 1e-9);
  return sortKeys([...kept, key]);
}

export function moveKey(
  keys: Vec3Keyframe[],
  index: number,
  time: number,
  value: Vec3,
): Vec3Keyframe[] {
  if (index < 0 || index >= keys.length) return keys;
  const moved = keys.map((k, i) =>
    i === index ? { ...k, time: Math.max(0, time), value } : k,
  );
  // A drag onto another key's time would break strict increase;
  // nudge the moved key just past its neighbour instead.
  const sorted = sortKeys(moved);
  for (let i = 1; i < sorted.length; i += 1) {
    if (sorted[i].time <= sorted[i - 1].time) {
      sorted[i] = { ...sorted[i], time: sorted[i - 1].time + 1e-4 };
    }
  }
  return sorted;
}

export function deleteKey(keys: Vec3Keyframe[], index: number): Vec3Keyframe[] {
  return keys.filter((_, i) => i !== index);
}

export function setKeyEasing(
  keys: Vec3Keyframe[],
  index: number,
  easing: Easing,
): Vec3Keyframe[] {
  return keys.map((k, i) => (i === index ? { ...k, easing } : k));
}

export function easingName(easing: Easing | undefined): string {
  if (easing === undefined) return "Linear";
  return typeof easing === "string" ? easing : "Bezier";
}
