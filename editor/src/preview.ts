import type { RenderProfile } from "./types";

// Preview viewport logic: LRU frame cache, request supersession
// (stale responses dropped), and playback fps / dropped-frame
// measurement. Pure and clock-injected so it is unit-testable;
// App wires it to the Tauri bridge.

export function previewCacheKey(
  frame: number,
  profile: RenderProfile,
  revision: number,
): string {
  return `${frame}:${profile}:${revision}`;
}

/** Bounded LRU cache; `get` refreshes recency. */
export class PreviewCache<V> {
  private map = new Map<string, V>();
  constructor(private capacity = 48) {}

  get(key: string): V | undefined {
    const value = this.map.get(key);
    if (value === undefined) return undefined;
    this.map.delete(key);
    this.map.set(key, value);
    return value;
  }
  has(key: string): boolean {
    return this.map.has(key);
  }
  set(key: string, value: V): void {
    if (this.map.has(key)) this.map.delete(key);
    this.map.set(key, value);
    while (this.map.size > this.capacity) {
      const oldest = this.map.keys().next().value;
      if (oldest === undefined) break;
      this.map.delete(oldest);
    }
  }
  clear(): void {
    this.map.clear();
  }
  get size(): number {
    return this.map.size;
  }
}

/**
 * Coalescing / supersession for preview requests: only the most
 * recent request's result is delivered as fresh; earlier ones
 * resolve as stale so the UI never shows an out-of-date frame
 * after a newer one was asked for. Identical in-flight keys
 * share one fetch.
 */
export class PreviewScheduler<V> {
  private seq = 0;
  private inFlight = new Map<string, Promise<V>>();

  async request(
    key: string,
    fetch: () => Promise<V>,
  ): Promise<{ value: V; stale: boolean }> {
    const mySeq = ++this.seq;
    let pending = this.inFlight.get(key);
    if (!pending) {
      pending = fetch().finally(() => {
        if (this.inFlight.get(key) === pending) this.inFlight.delete(key);
      });
      this.inFlight.set(key, pending);
    }
    const value = await pending;
    return { value, stale: mySeq !== this.seq };
  }

  /** Mark everything in flight stale (e.g. project switched). */
  supersedeAll(): void {
    this.seq += 1;
  }
}

export interface FpsStats {
  fps: number;
  dropped: number;
  frames: number;
}

/**
 * Measures achieved playback fps against a target rate and counts
 * dropped frames (intervals longer than 1.5x the target period).
 * Feed it timestamps from any clock (performance.now in the app,
 * a fake clock in tests).
 */
export class FpsMeter {
  private last: number | null = null;
  private windowStart: number | null = null;
  private windowFrames = 0;
  private dropped = 0;
  private frames = 0;
  private fps = 0;

  constructor(private targetFps: number) {}

  setTargetFps(fps: number): void {
    this.targetFps = Math.max(1, fps);
  }

  reset(): void {
    this.last = null;
    this.windowStart = null;
    this.windowFrames = 0;
    this.dropped = 0;
    this.frames = 0;
    this.fps = 0;
  }

  frame(nowMs: number): FpsStats {
    const period = 1000 / Math.max(1, this.targetFps);
    if (this.last !== null) {
      const interval = nowMs - this.last;
      if (interval > period * 1.5) {
        this.dropped += Math.max(0, Math.round(interval / period) - 1);
      }
    } else {
      this.windowStart = nowMs;
    }
    this.last = nowMs;
    this.frames += 1;
    this.windowFrames += 1;
    if (this.windowStart !== null && nowMs - this.windowStart >= 500) {
      this.fps = (this.windowFrames * 1000) / (nowMs - this.windowStart);
      this.windowStart = nowMs;
      this.windowFrames = 0;
    }
    return { fps: this.fps, dropped: this.dropped, frames: this.frames };
  }

  get stats(): FpsStats {
    return { fps: this.fps, dropped: this.dropped, frames: this.frames };
  }
}

/** Neighbour frames to prefetch around `frame`, clamped to range. */
export function prefetchFrames(frame: number, totalFrames: number): number[] {
  return [frame - 2, frame - 1, frame + 1, frame + 2].filter(
    (f) => f >= 0 && f < totalFrames && f !== frame,
  );
}
