// Plan 3 Domain E pack — E04 Timeline + E05 Curve editor.
// Pure logic: frame/time conversion, ruler ticks, view window,
// clip trim/move/split/ripple, playhead snapping, keyframe
// editing, curve evaluation (step/linear/cubic-bezier/hermite),
// tangent handling and key simplification. Playback rendering
// stays with the app; nothing here reads a clock.

import { clamp, lerp } from "./packViewport";

// ----------------------------------------------------------------
// Time <-> frame
// ----------------------------------------------------------------

export const frameToSeconds = (frame: number, fps: number): number =>
  fps > 0 ? frame / fps : 0;
export const secondsToFrame = (seconds: number, fps: number): number =>
  fps > 0 ? Math.round(seconds * fps) : 0;

export function formatTimecode(frame: number, fps: number): string {
  const f = Math.max(0, Math.floor(frame));
  const rate = Math.max(1, Math.round(fps));
  const ff = f % rate;
  const totalSec = Math.floor(f / rate);
  const ss = totalSec % 60;
  const mm = Math.floor(totalSec / 60) % 60;
  const hh = Math.floor(totalSec / 3600);
  const pad = (n: number): string => String(n).padStart(2, "0");
  return `${pad(hh)}:${pad(mm)}:${pad(ss)}:${pad(ff)}`;
}

export function parseTimecode(text: string, fps: number): number | null {
  const m = /^(\d+):(\d{1,2}):(\d{1,2}):(\d{1,2})$/.exec(text.trim());
  if (!m) return null;
  const [, h, min, s, f] = m.map(Number) as unknown as [string, number, number, number, number];
  const rate = Math.max(1, Math.round(fps));
  if (min >= 60 || s >= 60 || f >= rate) return null;
  return ((h * 60 + min) * 60 + s) * rate + f;
}

// ----------------------------------------------------------------
// View window + ruler
// ----------------------------------------------------------------

export interface TimeWindow { startFrame: number; framesPerPixel: number }
export const frameToPixel = (w: TimeWindow, frame: number): number =>
  (frame - w.startFrame) / w.framesPerPixel;
export const pixelToFrame = (w: TimeWindow, px: number): number =>
  w.startFrame + px * w.framesPerPixel;

export function zoomWindow(
  w: TimeWindow, factor: number, anchorPx: number, minFpp = 0.01, maxFpp = 100,
): TimeWindow {
  if (factor <= 0 || !Number.isFinite(factor)) return w;
  const anchorFrame = pixelToFrame(w, anchorPx);
  const fpp = clamp(w.framesPerPixel / factor, minFpp, maxFpp);
  return { startFrame: anchorFrame - anchorPx * fpp, framesPerPixel: fpp };
}

export function panWindow(w: TimeWindow, dxPx: number): TimeWindow {
  return { ...w, startFrame: w.startFrame - dxPx * w.framesPerPixel };
}

export function fitWindow(totalFrames: number, widthPx: number): TimeWindow {
  if (widthPx <= 0 || totalFrames <= 0) return { startFrame: 0, framesPerPixel: 1 };
  return { startFrame: 0, framesPerPixel: totalFrames / widthPx };
}

const NICE_STEPS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 1200, 3600];
/** Smallest nice frame step that keeps ticks >= minPx apart. */
export function rulerStep(framesPerPixel: number, minPx = 64): number {
  for (const step of NICE_STEPS) {
    if (step / framesPerPixel >= minPx) return step;
  }
  return NICE_STEPS[NICE_STEPS.length - 1] as number;
}

export function rulerTicks(w: TimeWindow, widthPx: number, minPx = 64): number[] {
  const step = rulerStep(w.framesPerPixel, minPx);
  const first = Math.ceil(w.startFrame / step) * step;
  const last = pixelToFrame(w, widthPx);
  const ticks: number[] = [];
  for (let f = first; f <= last && ticks.length < 10000; f += step) ticks.push(f);
  return ticks;
}

// ----------------------------------------------------------------
// Clips
// ----------------------------------------------------------------

export interface Clip {
  id: string;
  trackId: string;
  start: number;      // first frame on the timeline
  duration: number;   // frames, >= 1
  sourceIn: number;   // offset into source media
  name?: string;
}
export const clipEnd = (c: Clip): number => c.start + c.duration;
export const clipsOverlap = (a: Clip, b: Clip): boolean =>
  a.trackId === b.trackId && a.start < clipEnd(b) && b.start < clipEnd(a);

export function findOverlaps(clips: readonly Clip[]): [string, string][] {
  const pairs: [string, string][] = [];
  for (let i = 0; i < clips.length; i++) {
    for (let j = i + 1; j < clips.length; j++) {
      const a = clips[i] as Clip;
      const b = clips[j] as Clip;
      if (clipsOverlap(a, b)) pairs.push([a.id, b.id]);
    }
  }
  return pairs;
}

export function moveClip(c: Clip, deltaFrames: number, minStart = 0): Clip {
  return { ...c, start: Math.max(minStart, Math.round(c.start + deltaFrames)) };
}

/** Trim head: start and sourceIn move together, duration shrinks. */
export function trimClipStart(c: Clip, newStart: number): Clip {
  const maxStart = clipEnd(c) - 1;
  const start = clamp(Math.round(newStart), c.start - c.sourceIn, maxStart);
  const delta = start - c.start;
  return { ...c, start, duration: c.duration - delta, sourceIn: c.sourceIn + delta };
}

export function trimClipEnd(c: Clip, newEnd: number, sourceLength?: number): Clip {
  let end = Math.max(c.start + 1, Math.round(newEnd));
  if (sourceLength !== undefined) end = Math.min(end, c.start + (sourceLength - c.sourceIn));
  end = Math.max(c.start + 1, end);
  return { ...c, duration: end - c.start };
}

/** Split at a frame strictly inside the clip; null otherwise. */
export function splitClip(c: Clip, atFrame: number, newId: string): [Clip, Clip] | null {
  const at = Math.round(atFrame);
  if (at <= c.start || at >= clipEnd(c)) return null;
  const left: Clip = { ...c, duration: at - c.start };
  const right: Clip = {
    ...c, id: newId, start: at,
    duration: clipEnd(c) - at, sourceIn: c.sourceIn + (at - c.start),
  };
  return [left, right];
}

/** Ripple delete: remove clip, shift later same-track clips left. */
export function rippleDelete(clips: readonly Clip[], id: string): Clip[] {
  const target = clips.find((c) => c.id === id);
  if (!target) return [...clips];
  return clips
    .filter((c) => c.id !== id)
    .map((c) =>
      c.trackId === target.trackId && c.start >= clipEnd(target)
        ? { ...c, start: c.start - target.duration }
        : c);
}

/** Insert with ripple: shift same-track clips at/after frame right. */
export function rippleInsert(clips: readonly Clip[], clip: Clip): Clip[] {
  const shifted = clips.map((c) =>
    c.trackId === clip.trackId && c.start >= clip.start
      ? { ...c, start: c.start + clip.duration }
      : c);
  return [...shifted, clip].sort((a, b) => a.start - b.start);
}

export interface Marker { id: string; frame: number; label: string; kind?: string }
export function markersInRange(markers: readonly Marker[], start: number, end: number): Marker[] {
  return markers.filter((m) => m.frame >= start && m.frame <= end)
    .sort((a, b) => a.frame - b.frame);
}
export function nextMarker(markers: readonly Marker[], frame: number): Marker | null {
  const after = markers.filter((m) => m.frame > frame).sort((a, b) => a.frame - b.frame);
  return after[0] ?? null;
}
export function prevMarker(markers: readonly Marker[], frame: number): Marker | null {
  const before = markers.filter((m) => m.frame < frame).sort((a, b) => b.frame - a.frame);
  return before[0] ?? null;
}

/** Snap a frame to the nearest candidate within threshold frames. */
export function snapFrame(frame: number, candidates: readonly number[], threshold: number): number {
  let best = frame;
  let bestDist = threshold;
  for (const cand of candidates) {
    const dist = Math.abs(cand - frame);
    if (dist <= bestDist) { best = cand; bestDist = dist; }
  }
  return best;
}

// ----------------------------------------------------------------
// Playback model
// ----------------------------------------------------------------

export interface Playback {
  frame: number;
  playing: boolean;
  loopStart: number | null;
  loopEnd: number | null;
  rate: number; // 1 = realtime, negative = reverse
}
export function advancePlayback(p: Playback, elapsedFrames: number, totalFrames: number): Playback {
  if (!p.playing) return p;
  let frame = p.frame + elapsedFrames * p.rate;
  const lo = p.loopStart ?? 0;
  const hi = p.loopEnd ?? Math.max(0, totalFrames - 1);
  if (p.loopStart !== null && p.loopEnd !== null && hi > lo && (frame > hi || frame < lo)) {
    const span = hi - lo + 1;
    frame = lo + (((frame - lo) % span) + span) % span;
    return { ...p, frame };
  }
  if (frame > hi) return { ...p, frame: hi, playing: false };
  if (frame < lo) return { ...p, frame: lo, playing: false };
  return { ...p, frame };
}

// ----------------------------------------------------------------
// Keyframes + curves (E05)
// ----------------------------------------------------------------

export type TangentMode = "step" | "linear" | "bezier" | "auto" | "flat";
export interface Keyframe {
  frame: number;
  value: number;
  mode: TangentMode;
  /** Bezier handle offsets (frames, value) relative to the key. */
  outHandle?: { dFrame: number; dValue: number };
  inHandle?: { dFrame: number; dValue: number };
}

export const sortKeys = (keys: readonly Keyframe[]): Keyframe[] =>
  [...keys].sort((a, b) => a.frame - b.frame);

/** Insert or replace the key at the same frame. */
export function upsertKey(keys: readonly Keyframe[], key: Keyframe): Keyframe[] {
  return sortKeys([...keys.filter((k) => k.frame !== key.frame), key]);
}
export function deleteKeys(keys: readonly Keyframe[], frames: ReadonlySet<number>): Keyframe[] {
  return keys.filter((k) => !frames.has(k.frame));
}
export function moveKeys(
  keys: readonly Keyframe[], frames: ReadonlySet<number>, dFrame: number, dValue: number,
): Keyframe[] {
  return sortKeys(keys.map((k) =>
    frames.has(k.frame) ? { ...k, frame: k.frame + dFrame, value: k.value + dValue } : k));
}
export function scaleKeys(
  keys: readonly Keyframe[], frames: ReadonlySet<number>, anchorFrame: number, factor: number,
): Keyframe[] {
  return sortKeys(keys.map((k) =>
    frames.has(k.frame)
      ? { ...k, frame: Math.round(anchorFrame + (k.frame - anchorFrame) * factor) }
      : k));
}

/** Cubic bezier value at x in [0,1] given control points; solves
 *  the x(t) inversion by bisection (monotonic when handles are
 *  frame-ordered, which upsert/validation should guarantee). */
export function cubicBezierY(
  x: number, p0: { x: number; y: number }, p1: { x: number; y: number },
  p2: { x: number; y: number }, p3: { x: number; y: number },
): number {
  const bez = (t: number, a: number, b: number, c: number, d: number): number => {
    const u = 1 - t;
    return u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d;
  };
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (bez(mid, p0.x, p1.x, p2.x, p3.x) < x) lo = mid; else hi = mid;
  }
  return bez((lo + hi) / 2, p0.y, p1.y, p2.y, p3.y);
}

function autoSlope(keys: readonly Keyframe[], index: number): number {
  const prev = keys[index - 1];
  const next = keys[index + 1];
  const cur = keys[index] as Keyframe;
  if (!prev && !next) return 0;
  if (!prev) return ((next as Keyframe).value - cur.value) / Math.max(1, (next as Keyframe).frame - cur.frame);
  if (!next) return (cur.value - prev.value) / Math.max(1, cur.frame - prev.frame);
  return (next.value - prev.value) / Math.max(1, next.frame - prev.frame);
}

/** Evaluate a channel at a frame; holds end values outside range. */
export function evaluateCurve(keysIn: readonly Keyframe[], frame: number): number {
  if (keysIn.length === 0) return 0;
  const keys = sortKeys(keysIn);
  const first = keys[0] as Keyframe;
  const last = keys[keys.length - 1] as Keyframe;
  if (frame <= first.frame) return first.value;
  if (frame >= last.frame) return last.value;
  let i = 0;
  while (i < keys.length - 2 && (keys[i + 1] as Keyframe).frame <= frame) i++;
  const a = keys[i] as Keyframe;
  const b = keys[i + 1] as Keyframe;
  const span = b.frame - a.frame;
  if (span <= 0) return b.value;
  const t = (frame - a.frame) / span;
  switch (a.mode) {
    case "step":
      return a.value;
    case "linear":
      return lerp(a.value, b.value, t);
    case "flat": {
      // Smoothstep between keys (zero slope at both ends).
      const s = t * t * (3 - 2 * t);
      return lerp(a.value, b.value, s);
    }
    case "auto": {
      const m0 = autoSlope(keys, i) * span;
      const m1 = autoSlope(keys, i + 1) * span;
      const t2 = t * t;
      const t3 = t2 * t;
      return (2 * t3 - 3 * t2 + 1) * a.value + (t3 - 2 * t2 + t) * m0
        + (-2 * t3 + 3 * t2) * b.value + (t3 - t2) * m1;
    }
    case "bezier": {
      const out = a.outHandle ?? { dFrame: span / 3, dValue: 0 };
      const inn = b.inHandle ?? { dFrame: -span / 3, dValue: 0 };
      return cubicBezierY(
        frame,
        { x: a.frame, y: a.value },
        { x: a.frame + out.dFrame, y: a.value + out.dValue },
        { x: b.frame + inn.dFrame, y: b.value + inn.dValue },
        { x: b.frame, y: b.value },
      );
    }
  }
}

/** Value range of a channel sampled at key frames (for fit-view). */
export function curveValueRange(keys: readonly Keyframe[]): { min: number; max: number } {
  if (keys.length === 0) return { min: 0, max: 1 };
  const values = keys.map((k) => k.value);
  const min = Math.min(...values);
  const max = Math.max(...values);
  return min === max ? { min: min - 0.5, max: max + 0.5 } : { min, max };
}

/**
 * Drop keys whose removal changes the curve by at most `epsilon`
 * at the dropped key's frame (greedy, ends always kept).
 */
export function simplifyKeys(keysIn: readonly Keyframe[], epsilon: number): Keyframe[] {
  const keys = sortKeys(keysIn);
  if (keys.length <= 2) return keys;
  const kept: Keyframe[] = [keys[0] as Keyframe];
  for (let i = 1; i < keys.length - 1; i++) {
    const key = keys[i] as Keyframe;
    const trial = [...kept, keys[i + 1] as Keyframe];
    if (Math.abs(evaluateCurve(trial, key.frame) - key.value) > epsilon) kept.push(key);
  }
  kept.push(keys[keys.length - 1] as Keyframe);
  return kept;
}

/** Bake a curve to per-frame values (for export / comparison). */
export function bakeCurve(keys: readonly Keyframe[], startFrame: number, endFrame: number): number[] {
  const out: number[] = [];
  for (let f = startFrame; f <= endFrame; f++) out.push(evaluateCurve(keys, f));
  return out;
}

export interface Channel { id: string; label: string; keys: Keyframe[]; color?: string }
/** Channels whose value at `frame` differs from their first key. */
export function activeChannels(channels: readonly Channel[], frame: number): string[] {
  return channels
    .filter((ch) => ch.keys.length > 0
      && Math.abs(evaluateCurve(ch.keys, frame) - (sortKeys(ch.keys)[0] as Keyframe).value) > 1e-9)
    .map((ch) => ch.id);
}
