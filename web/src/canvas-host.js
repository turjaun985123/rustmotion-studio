// HTML canvas + OffscreenCanvas host support (RM-1231).
//
// The presentation tiers themselves live in rustmotion.js
// (WebGPU / WebGL2 / Canvas2D over the wasm draw list, with
// createWorkerRuntime moving rendering into a worker via
// OffscreenCanvas). This module is the decision layer a host
// page uses before creating a runtime: probe capabilities
// without consuming the canvas context, plan worker-offscreen
// vs main-thread rendering with an honest fallback reason,
// size the drawing buffer exactly like the Rust
// CanvasDescriptor (crates/rm-web/src/lib.rs), and build the
// worker-protocol messages the Rust WorkerMessage enum
// defines. Pure logic + injected environment, so node tests
// cover it with mock canvases; real browser execution is
// proven by the existing headless-Chrome web-wasm CI job
// (which exercises the main-thread path; the worker path is
// capability-gated there, not claimed).

export const MAX_CANVAS_WIDTH = 7680;
export const MAX_CANVAS_HEIGHT = 4320;

/**
 * Probe what this environment can do. `env` defaults to the
 * global scope; tests inject fakes. WebGL2/WebGPU presence is
 * reported from constructor existence only — probing a real
 * context would consume the canvas's context type, which is
 * the runtime's decision, not the planner's.
 */
export function detectCanvasCapabilities(env = globalThis, canvas = null) {
  const has = (name) => typeof env[name] !== "undefined";
  return {
    offscreenCanvas: has("OffscreenCanvas"),
    transferControl:
      !!canvas && typeof canvas.transferControlToOffscreen === "function",
    worker: has("Worker"),
    webgpu: !!(env.navigator && env.navigator.gpu),
    webgl2: has("WebGL2RenderingContext"),
    canvas2d: true,
  };
}

/**
 * Decide where rendering runs. Preference order with
 * `prefer: "worker"` (default): worker + OffscreenCanvas,
 * else main thread with the exact missing capability named.
 * `prefer: "main"` always plans main-thread (debugging,
 * environments where transfer already happened).
 */
export function planCanvasHost(capabilities, opts = {}) {
  const prefer = opts.prefer || "worker";
  if (prefer === "main") {
    return {
      mode: "main-thread",
      offscreen: false,
      reason: "host requested main-thread rendering",
      fallbackChain: ["main-thread"],
    };
  }
  const missing = [];
  if (!capabilities.worker) missing.push("Worker");
  if (!capabilities.offscreenCanvas) missing.push("OffscreenCanvas");
  if (!capabilities.transferControl) missing.push("transferControlToOffscreen");
  if (missing.length === 0) {
    return {
      mode: "worker-offscreen",
      offscreen: true,
      reason: "worker + OffscreenCanvas available",
      fallbackChain: ["worker-offscreen", "main-thread"],
    };
  }
  return {
    mode: "main-thread",
    offscreen: false,
    reason: "missing " + missing.join(", ") + "; rendering on the main thread",
    fallbackChain: ["main-thread"],
  };
}

/**
 * Drawing-buffer size after DPR scaling. Mirrors
 * CanvasDescriptor::buffer_size in rm-web: DPR clamped to
 * 0.25..4, buffer capped at 7680x4320, at least 1x1.
 */
export function bufferSize(width, height, devicePixelRatio = 1) {
  const scale = Math.min(4, Math.max(0.25, devicePixelRatio || 1));
  return {
    width: Math.min(MAX_CANVAS_WIDTH, Math.max(1, Math.trunc(width * scale))),
    height: Math.min(MAX_CANVAS_HEIGHT, Math.max(1, Math.trunc(height * scale))),
  };
}

/** CanvasDescriptor JSON, same shape the Rust core defines. */
export function canvasDescriptor({ width, height, devicePixelRatio = 1, offscreen = false } = {}) {
  if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) {
    throw new TypeError("canvasDescriptor needs positive finite width/height");
  }
  return {
    width: Math.trunc(width),
    height: Math.trunc(height),
    device_pixel_ratio: devicePixelRatio,
    offscreen: !!offscreen,
    alpha_mode: "premultiplied",
    color_space: "srgb",
  };
}

// Worker protocol messages, matching the serde shapes of
// rm-web's WorkerMessage (tag "type", BackendTier variant
// names "WebGpu" / "WebGl2").
const TIER_NAMES = { webgpu: "WebGpu", webgl2: "WebGl2" };

export function workerInitMessage(descriptor, tier) {
  const name = TIER_NAMES[tier];
  if (!name) throw new TypeError("worker tier must be webgpu or webgl2, got " + tier);
  return { type: "init", canvas: descriptor, tier: name };
}

export function workerLoadProjectMessage(projectRon) {
  return { type: "load_project", project_ron: String(projectRon) };
}

export function workerRenderFrameMessage(frame) {
  return { type: "render_frame", frame: Math.max(0, Math.trunc(frame) || 0) };
}

export function workerResizeMessage(width, height) {
  return { type: "resize", width: Math.trunc(width), height: Math.trunc(height) };
}

export function workerShutdownMessage() {
  return { type: "shutdown" };
}

/**
 * Acquire the surface a runtime should render into, following
 * a plan from planCanvasHost. Worker mode transfers control
 * to an OffscreenCanvas; if transfer throws (already
 * transferred, unsupported), falls back to the canvas itself
 * and reports why — never a half-transferred state.
 * Returns { surface, mode, offscreen, reason }.
 */
export function acquireCanvasSurface(canvas, plan) {
  if (!canvas) throw new TypeError("acquireCanvasSurface needs a canvas");
  if (plan && plan.mode === "worker-offscreen") {
    try {
      const surface = canvas.transferControlToOffscreen();
      return {
        surface,
        mode: "worker-offscreen",
        offscreen: true,
        reason: plan.reason,
      };
    } catch (error) {
      return {
        surface: canvas,
        mode: "main-thread",
        offscreen: false,
        reason: "transferControlToOffscreen failed (" + error.message + "); main thread",
      };
    }
  }
  return {
    surface: canvas,
    mode: "main-thread",
    offscreen: false,
    reason: plan ? plan.reason : "no plan; main thread",
  };
}

/**
 * Apply a buffer size to a canvas/OffscreenCanvas-like
 * object. Returns true when the size actually changed (the
 * caller re-renders only then).
 */
export function applyBufferSize(surface, size) {
  if (surface.width === size.width && surface.height === size.height) return false;
  surface.width = size.width;
  surface.height = size.height;
  return true;
}
