// Mega pack (Plan 3 domain F): capability tiers, adaptive
// quality, offline/PWA models — TypeScript mirror of the Rust
// pack_capability/pack_quality logic. Pure functions, no DOM
// access: the host probes the browser and passes results in.
// Erasable type syntax only (Node type-stripping compatible).

export type BackendTier = "unsupported" | "canvas2d" | "webgl2" | "webgpu";
export type QualityTier = "low" | "medium" | "high" | "ultra";

export interface CapabilityProbe {
  wasm: boolean;
  webgpuAdapter: boolean;
  webgl2Context: boolean;
  canvas2d: boolean;
  offscreenCanvas: boolean;
  webWorker: boolean;
  deviceMemoryGib: number | null;
  hardwareConcurrency: number;
  coarsePointer: boolean;
}

export interface TierDecision {
  tier: BackendTier;
  reasons: string[];
  fallbackChain: BackendTier[];
}

export function selectTier(probe: CapabilityProbe): TierDecision {
  const reasons: string[] = [];
  if (!probe.wasm) {
    reasons.push("wasm unavailable: evaluation core cannot run");
    return { tier: "unsupported", reasons, fallbackChain: [] };
  }
  const chain: BackendTier[] = [];
  if (probe.webgpuAdapter) chain.push("webgpu");
  else reasons.push("no WebGPU adapter reported");
  if (probe.webgl2Context) chain.push("webgl2");
  else reasons.push("no WebGL2 context reported");
  if (probe.canvas2d) chain.push("canvas2d");
  if (chain.length === 0) {
    reasons.push("no presentation surface reported");
    return { tier: "unsupported", reasons, fallbackChain: [] };
  }
  reasons.push("selected " + chain[0]);
  return { tier: chain[0], reasons, fallbackChain: chain.slice(1) };
}

const QUALITY_ORDER: QualityTier[] = ["low", "medium", "high", "ultra"];

export function stepDown(q: QualityTier): QualityTier {
  return QUALITY_ORDER[Math.max(0, QUALITY_ORDER.indexOf(q) - 1)];
}

export function stepUp(q: QualityTier): QualityTier {
  return QUALITY_ORDER[Math.min(QUALITY_ORDER.length - 1, QUALITY_ORDER.indexOf(q) + 1)];
}

export function initialQuality(probe: CapabilityProbe, tier: BackendTier): QualityTier {
  if (tier === "unsupported" || tier === "canvas2d") return "low";
  const mem = probe.deviceMemoryGib ?? 4;
  if (mem <= 2 || probe.hardwareConcurrency <= 2) return "low";
  if (probe.coarsePointer && mem <= 4) return "medium";
  if (tier === "webgpu" && mem >= 8 && probe.hardwareConcurrency >= 8) return "ultra";
  return "high";
}

export interface WorkerPlan {
  parseOffThread: boolean;
  renderOffThread: boolean;
}

export function workerPlan(probe: CapabilityProbe): WorkerPlan {
  return {
    parseOffThread: probe.webWorker,
    renderOffThread: probe.webWorker && probe.offscreenCanvas,
  };
}

// Adaptive quality: downgrade fast, upgrade slowly (mirror of
// Rust AdaptiveQuality thresholds).
export interface AdaptiveState {
  current: QualityTier;
  targetFrameMs: number;
  emaFrameMs: number;
  slowStreak: number;
  calmStreak: number;
  framesSinceChange: number;
  changes: number;
  locked: boolean;
}

export function newAdaptive(start: QualityTier, targetFps: number): AdaptiveState {
  const target = 1000 / Math.max(1, targetFps);
  return {
    current: start,
    targetFrameMs: target,
    emaFrameMs: target,
    slowStreak: 0,
    calmStreak: 0,
    framesSinceChange: 0,
    changes: 0,
    locked: false,
  };
}

export type QualityChange =
  | { kind: "none" }
  | { kind: "downgraded"; tier: QualityTier }
  | { kind: "upgraded"; tier: QualityTier };

export function onFrame(state: AdaptiveState, frameMs: number): QualityChange {
  const clamped = Math.min(1000, Math.max(0.1, frameMs));
  state.emaFrameMs = state.emaFrameMs * 0.9 + clamped * 0.1;
  state.framesSinceChange += 1;
  if (state.locked) return { kind: "none" };
  if (state.emaFrameMs > state.targetFrameMs * 1.25) {
    state.slowStreak += 1;
    state.calmStreak = 0;
  } else if (state.emaFrameMs < state.targetFrameMs * 0.6) {
    state.calmStreak += 1;
    state.slowStreak = 0;
  } else {
    state.slowStreak = 0;
    state.calmStreak = 0;
  }
  if (state.slowStreak >= 30 && state.current !== "low") {
    state.current = stepDown(state.current);
    state.slowStreak = 0;
    state.framesSinceChange = 0;
    state.changes += 1;
    return { kind: "downgraded", tier: state.current };
  }
  if (state.calmStreak >= 600 && state.framesSinceChange >= 300 && state.current !== "ultra") {
    state.current = stepUp(state.current);
    state.calmStreak = 0;
    state.framesSinceChange = 0;
    state.changes += 1;
    return { kind: "upgraded", tier: state.current };
  }
  return { kind: "none" };
}

// Offline/PWA models.
export type RequestClass =
  | "app-shell"
  | "wasm-core"
  | "scene-manifest"
  | "asset"
  | "api"
  | "auth"
  | "telemetry";

export type CacheStrategy =
  | "cache-first"
  | "network-first"
  | "stale-while-revalidate"
  | "network-only"
  | "cache-only";

export function strategyFor(requestClass: RequestClass): CacheStrategy {
  switch (requestClass) {
    case "app-shell":
    case "wasm-core":
    case "asset":
      return "cache-first";
    case "scene-manifest":
      return "stale-while-revalidate";
    case "api":
      return "network-first";
    case "auth":
    case "telemetry":
      return "network-only";
  }
}

export interface PwaCriteria {
  https: boolean;
  hasManifest: boolean;
  hasName: boolean;
  hasStartUrl: boolean;
  hasDisplayStandalone: boolean;
  hasIcon192: boolean;
  hasIcon512: boolean;
  hasServiceWorker: boolean;
}

export function pwaMissing(c: PwaCriteria): string[] {
  const missing: string[] = [];
  if (!c.https) missing.push("https");
  if (!c.hasManifest) missing.push("manifest");
  if (!c.hasName) missing.push("name");
  if (!c.hasStartUrl) missing.push("start_url");
  if (!c.hasDisplayStandalone) missing.push("display");
  if (!c.hasIcon192) missing.push("icon_192");
  if (!c.hasIcon512) missing.push("icon_512");
  if (!c.hasServiceWorker) missing.push("service_worker");
  return missing;
}

export function offlineMissing(required: string[], cached: string[]): string[] {
  return required.filter((r) => !cached.includes(r));
}
