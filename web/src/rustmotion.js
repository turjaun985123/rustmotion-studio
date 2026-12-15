// @rustmotion/web — browser runtime for RustMotion Studio (Wave 19).
//
// No dependencies. Talks to the Rust core compiled to WebAssembly through a
// small JSON-over-linear-memory ABI (version 2):
//
//   memory                       exported linear memory
//   rm_web_abi_version() -> 2
//   rm_web_select_tier(webgpu, webgl2) -> 1 (webgpu) | 2 (webgl2) | 0 (canvas2d)
//   rm_alloc(len) -> ptr
//   rm_free(ptr, len)
//   rm_call(ptr, len) -> BigInt packed as (outPtr << 32) | outLen
//
// Requests and responses are UTF-8 JSON. JS allocates the request buffer,
// calls rm_call, reads the response, then frees both buffers.
//
// Rendering tiers, best first: WebGPU, WebGL2, Canvas2D (software
// projection with painter sorting). The tier actually used is reported via
// capabilities() and the "tier" event; a failed GPU tier falls back honestly
// to the next tier instead of pretending.

// Adoption Wave 8 D46 (F leg): warn-once deprecation
// for the legacy `state()` alias of `getState()`.
// Inlined (not imported from ./deprecation-wave8.js)
// because export-web ships this file verbatim as a
// standalone bundle file; warning text is exact and
// mirrored in web/src/deprecation-wave8.js.
let warnedDeprecatedState = false;
function warnDeprecatedState() {
  if (warnedDeprecatedState) return;
  warnedDeprecatedState = true;
  console.warn("state() is deprecated; use getState()");
}

export const ABI_VERSION = 2;
export const CACHE_VERSION = "rm-web-cache-v1";
export const DEFAULT_CACHE_CAP_BYTES = 64 * 1024 * 1024;

export class RustMotionError extends Error {
  constructor(code, message) {
    super(message);
    this.name = "RustMotionError";
    this.code = code;
  }
}

// ---------------------------------------------------------------------------
// Pure helpers (exported for tests and host apps; no DOM access)
// ---------------------------------------------------------------------------

/** Map capability booleans to a tier name. Mirrors rm_web_select_tier. */
export function selectTierName(webgpu, webgl2) {
  if (webgpu) return "webgpu";
  if (webgl2) return "webgl2";
  return "canvas2d";
}

/** Map the numeric tier code from rm_web_select_tier to a tier name. */
export function tierNameFromCode(code) {
  if (code === 1) return "webgpu";
  if (code === 2) return "webgl2";
  return "canvas2d";
}

/**
 * Decide whether a fetch is allowed by the fetch policy.
 *
 * policy: { mode: "same-origin" | "allowlist", origins: string[] }
 * - "same-origin": only URLs whose origin equals baseOrigin.
 * - "allowlist": same-origin URLs plus URLs whose origin is listed exactly
 *   in policy.origins (e.g. "https://cdn.example.com").
 * blob: and data: URLs are always allowed (they are local, caller-supplied).
 * Everything else (file:, javascript:, ...) is blocked.
 *
 * Returns { allowed, code, origin, reason }.
 */
export function decideFetch(url, policy, baseOrigin) {
  const mode = (policy && policy.mode) || "same-origin";
  const origins = (policy && policy.origins) || [];
  let parsed;
  try {
    parsed = new URL(String(url), baseOrigin ? baseOrigin + "/" : undefined);
  } catch {
    return {
      allowed: false,
      code: "FETCH_INVALID_URL",
      origin: null,
      reason: "URL could not be parsed: " + String(url),
    };
  }
  if (parsed.protocol === "blob:" || parsed.protocol === "data:") {
    return { allowed: true, code: "OK", origin: parsed.origin, reason: "local URL" };
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    return {
      allowed: false,
      code: "FETCH_BLOCKED_SCHEME",
      origin: parsed.origin,
      reason: "scheme " + parsed.protocol + " is not fetchable",
    };
  }
  if (baseOrigin && parsed.origin === baseOrigin) {
    return { allowed: true, code: "OK", origin: parsed.origin, reason: "same origin" };
  }
  if (mode === "allowlist" && origins.includes(parsed.origin)) {
    return { allowed: true, code: "OK", origin: parsed.origin, reason: "allowlisted origin" };
  }
  return {
    allowed: false,
    code: "FETCH_BLOCKED_ORIGIN",
    origin: parsed.origin,
    reason:
      mode === "allowlist"
        ? "origin " + parsed.origin + " is not in the fetch allowlist"
        : "origin " + parsed.origin + " is cross-origin and fetch policy is same-origin",
  };
}

/** Versioned cache key for an asset URL. */
export function cacheKey(url) {
  return CACHE_VERSION + ":" + String(url);
}

/**
 * Plan LRU eviction. entries: [{ key, size, lastAccess }] (any order).
 * Returns { evict: string[], fits: boolean } — keys to drop, oldest first,
 * so that existing bytes + incomingBytes fit within capBytes. If the
 * incoming item alone exceeds the cap, fits is false and everything is
 * evicted (the caller should then skip caching the item).
 */
export function planEviction(entries, capBytes, incomingBytes) {
  const sorted = [...entries].sort((a, b) => a.lastAccess - b.lastAccess);
  let total = sorted.reduce((sum, e) => sum + e.size, 0);
  const evict = [];
  for (const entry of sorted) {
    if (total + incomingBytes <= capBytes) break;
    evict.push(entry.key);
    total -= entry.size;
  }
  return { evict, fits: total + incomingBytes <= capBytes };
}

/**
 * Parse a deep-link hash such as "#frame=120&scene=intro".
 * Returns { frame: number|null, scene: string|null }.
 */
export function parseDeepLink(hash) {
  const result = { frame: null, scene: null };
  if (!hash || typeof hash !== "string") return result;
  const text = hash.startsWith("#") ? hash.slice(1) : hash;
  if (!text) return result;
  const params = new URLSearchParams(text);
  const frame = params.get("frame");
  if (frame !== null && frame !== "") {
    const n = Number(frame);
    if (Number.isFinite(n) && n >= 0) result.frame = Math.floor(n);
  }
  const scene = params.get("scene");
  if (scene) result.scene = scene;
  return result;
}

/** Encode bytes as base64 without relying on btoa/Buffer chunk limits. */
export function bytesToBase64(bytes) {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let out = "";
  for (let i = 0; i < bytes.length; i += 3) {
    const a = bytes[i];
    const b = i + 1 < bytes.length ? bytes[i + 1] : 0;
    const c = i + 2 < bytes.length ? bytes[i + 2] : 0;
    out += alphabet[a >> 2];
    out += alphabet[((a & 3) << 4) | (b >> 4)];
    out += i + 1 < bytes.length ? alphabet[((b & 15) << 2) | (c >> 6)] : "=";
    out += i + 2 < bytes.length ? alphabet[c & 63] : "=";
  }
  return out;
}

/** Column-major 4x4 multiply: returns a * b (apply b first, then a). */
export function multiplyMat4(a, b) {
  const out = new Array(16).fill(0);
  for (let col = 0; col < 4; col++) {
    for (let row = 0; row < 4; row++) {
      let sum = 0;
      for (let k = 0; k < 4; k++) sum += a[k * 4 + row] * b[col * 4 + k];
      out[col * 4 + row] = sum;
    }
  }
  return out;
}

/** Transform [x,y,z] by a column-major 4x4; returns [x,y,z,w]. */
export function transformPoint(m, v) {
  const [x, y, z] = v;
  return [
    m[0] * x + m[4] * y + m[8] * z + m[12],
    m[1] * x + m[5] * y + m[9] * z + m[13],
    m[2] * x + m[6] * y + m[10] * z + m[14],
    m[3] * x + m[7] * y + m[11] * z + m[15],
  ];
}

/**
 * Apply a JS-side orbit offset (yaw around Y, pitch around X, radians) to a
 * view matrix: view' = Rx(pitch) * Ry(yaw) * view. This rotates the world
 * relative to the camera, which reads as orbiting the scene.
 */
export function applyOrbit(view, yaw, pitch) {
  if (!yaw && !pitch) return view.slice();
  const cy = Math.cos(yaw);
  const sy = Math.sin(yaw);
  const cp = Math.cos(pitch);
  const sp = Math.sin(pitch);
  const ry = [cy, 0, -sy, 0, 0, 1, 0, 0, sy, 0, cy, 0, 0, 0, 0, 1];
  const rx = [1, 0, 0, 0, 0, cp, sp, 0, 0, -sp, cp, 0, 0, 0, 0, 1];
  return multiplyMat4(rx, multiplyMat4(ry, view));
}

function clamp01(v) {
  return Math.min(1, Math.max(0, v));
}

function rgbaCss(color, fallback) {
  if (!Array.isArray(color) || color.length < 3) return fallback;
  const a = color.length > 3 ? clamp01(color[3]) : 1;
  return (
    "rgba(" +
    Math.round(clamp01(color[0]) * 255) +
    "," +
    Math.round(clamp01(color[1]) * 255) +
    "," +
    Math.round(clamp01(color[2]) * 255) +
    "," +
    a +
    ")"
  );
}

function isDomCanvas(canvas) {
  return typeof HTMLCanvasElement !== "undefined" && canvas instanceof HTMLCanvasElement;
}

function baseOrigin() {
  return typeof location !== "undefined" ? location.origin : null;
}

// ---------------------------------------------------------------------------
// Asset cache: IndexedDB when available, memory otherwise. LRU + size cap.
// ---------------------------------------------------------------------------

export class AssetCache {
  constructor({ capBytes = DEFAULT_CACHE_CAP_BYTES, useIndexedDb = true } = {}) {
    this.capBytes = capBytes;
    this.memory = new Map(); // key -> { bytes, size, lastAccess, sha256 }
    this.dbPromise =
      useIndexedDb && typeof indexedDB !== "undefined" ? this._openDb() : null;
    if (this.dbPromise) this.dbPromise.catch(() => { this.dbPromise = null; });
  }

  _openDb() {
    return new Promise((resolve, reject) => {
      const request = indexedDB.open(CACHE_VERSION, 1);
      request.onupgradeneeded = () => {
        request.result.createObjectStore("assets", { keyPath: "key" });
      };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
  }

  async _db() {
    if (!this.dbPromise) return null;
    try {
      return await this.dbPromise;
    } catch {
      this.dbPromise = null;
      return null;
    }
  }

  _idb(db, mode, run) {
    return new Promise((resolve, reject) => {
      const tx = db.transaction("assets", mode);
      const request = run(tx.objectStore("assets"));
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
      tx.onerror = () => reject(tx.error);
    });
  }

  async get(url) {
    const key = cacheKey(url);
    const now = Date.now();
    const hit = this.memory.get(key);
    if (hit) {
      hit.lastAccess = now;
      return hit;
    }
    const db = await this._db();
    if (!db) return null;
    try {
      const record = await this._idb(db, "readonly", (store) => store.get(key));
      if (!record) return null;
      record.lastAccess = now;
      this.memory.set(key, record);
      this._idb(db, "readwrite", (store) => store.put(record)).catch(() => {});
      return record;
    } catch {
      return null;
    }
  }

  async put(url, bytes, sha256) {
    const key = cacheKey(url);
    const size = bytes.byteLength;
    const db = await this._db();
    let entries = [...this.memory.entries()].map(([k, v]) => ({
      key: k,
      size: v.size,
      lastAccess: v.lastAccess,
    }));
    if (db) {
      try {
        const all = await this._idb(db, "readonly", (store) => store.getAll());
        const seen = new Set(entries.map((e) => e.key));
        for (const record of all || []) {
          if (!seen.has(record.key)) {
            entries.push({ key: record.key, size: record.size, lastAccess: record.lastAccess });
          }
        }
      } catch {
        /* memory-only accounting still applies */
      }
    }
    entries = entries.filter((e) => e.key !== key);
    const plan = planEviction(entries, this.capBytes, size);
    for (const evictKey of plan.evict) {
      this.memory.delete(evictKey);
      if (db) this._idb(db, "readwrite", (store) => store.delete(evictKey)).catch(() => {});
    }
    if (!plan.fits) return false; // larger than the whole cache: do not store
    const record = { key, bytes, size, lastAccess: Date.now(), sha256: sha256 || null };
    this.memory.set(key, record);
    if (db) {
      try {
        await this._idb(db, "readwrite", (store) => store.put(record));
      } catch {
        /* quota or private-mode failure: memory copy still serves */
      }
    }
    return true;
  }

  async clear() {
    this.memory.clear();
    const db = await this._db();
    if (db) {
      try {
        await this._idb(db, "readwrite", (store) => store.clear());
      } catch {
        /* ignore */
      }
    }
  }
}

// ---------------------------------------------------------------------------
// WASM bridge
// ---------------------------------------------------------------------------

class WasmBridge {
  constructor(instance) {
    this.exports = instance.exports;
    for (const name of ["memory", "rm_web_abi_version", "rm_web_select_tier", "rm_alloc", "rm_free", "rm_call"]) {
      if (!this.exports[name]) {
        throw new RustMotionError("WASM_EXPORT_MISSING", "wasm module is missing export " + name);
      }
    }
    const abi = this.exports.rm_web_abi_version();
    if (abi !== ABI_VERSION) {
      throw new RustMotionError(
        "ABI_MISMATCH",
        "wasm ABI version " + abi + " does not match expected " + ABI_VERSION
      );
    }
  }

  selectTier(webgpu, webgl2) {
    return tierNameFromCode(this.exports.rm_web_select_tier(webgpu ? 1 : 0, webgl2 ? 1 : 0));
  }

  /** Send one JSON command object, return the parsed JSON response object. */
  call(command) {
    const request = new TextEncoder().encode(JSON.stringify(command));
    const inPtr = this.exports.rm_alloc(request.length);
    if (!inPtr) throw new RustMotionError("WASM_OOM", "rm_alloc returned null for request");
    let outPtr = 0;
    let outLen = 0;
    try {
      // Re-read memory.buffer on every access: rm_call may grow memory.
      new Uint8Array(this.exports.memory.buffer, inPtr, request.length).set(request);
      const packed = this.exports.rm_call(inPtr, request.length);
      const value = typeof packed === "bigint" ? packed : BigInt(packed);
      outPtr = Number(value >> 32n);
      outLen = Number(value & 0xffffffffn);
      if (!outPtr || !outLen) {
        throw new RustMotionError("WASM_EMPTY_RESPONSE", "rm_call returned an empty response");
      }
      const bytes = new Uint8Array(this.exports.memory.buffer, outPtr, outLen).slice();
      const response = JSON.parse(new TextDecoder().decode(bytes));
      if (!response || response.ok !== true) {
        const err = (response && response.error) || {};
        throw new RustMotionError(err.code || "WASM_ERROR", err.message || "wasm command failed");
      }
      return response;
    } finally {
      this.exports.rm_free(inPtr, request.length);
      if (outPtr && outLen) this.exports.rm_free(outPtr, outLen);
    }
  }
}

// ---------------------------------------------------------------------------
// Renderers. Each takes evaluate() output: flat world-space triangles
// [x,y,z,r,g,b,a, ...], column-major view/proj, background, overlays.
// ---------------------------------------------------------------------------

const VERTEX_FLOATS = 7;
const VERTEX_BYTES = VERTEX_FLOATS * 4;

function mvpOf(frame, orbit) {
  const view = applyOrbit(frame.view, orbit.yaw, orbit.pitch);
  return { view, mvp: multiplyMat4(frame.proj, view) };
}

class WebGpuRenderer {
  constructor(canvas) {
    this.canvas = canvas;
    this.device = null;
    this.context = null;
    this.format = null;
    this.pipeline = null;
    this.uniformBuffer = null;
    this.bindGroup = null;
    this.vertexBuffer = null;
    this.vertexCapacity = 0;
    this.depthTexture = null;
    this.depthSize = [0, 0];
  }

  static supported() {
    return typeof navigator !== "undefined" && !!navigator.gpu;
  }

  async init() {
    const adapter = await navigator.gpu.requestAdapter();
    if (!adapter) throw new RustMotionError("WEBGPU_NO_ADAPTER", "navigator.gpu returned no adapter");
    this.device = await adapter.requestDevice();
    this.context = this.canvas.getContext("webgpu");
    if (!this.context) throw new RustMotionError("WEBGPU_NO_CONTEXT", "canvas has no webgpu context");
    this.format = navigator.gpu.getPreferredCanvasFormat();
    this.context.configure({ device: this.device, format: this.format, alphaMode: "opaque" });
    const shader = this.device.createShaderModule({
      code: [
        "struct Uniforms { mvp: mat4x4<f32> };",
        "@group(0) @binding(0) var<uniform> uniforms: Uniforms;",
        "struct VsOut { @builtin(position) pos: vec4<f32>, @location(0) color: vec4<f32> };",
        "@vertex fn vs(@location(0) position: vec3<f32>, @location(1) color: vec4<f32>) -> VsOut {",
        "  var out: VsOut;",
        "  out.pos = uniforms.mvp * vec4<f32>(position, 1.0);",
        "  out.color = color;",
        "  return out;",
        "}",
        "@fragment fn fs(in: VsOut) -> @location(0) vec4<f32> { return in.color; }",
      ].join("\n"),
    });
    this.uniformBuffer = this.device.createBuffer({
      size: 64,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    this.pipeline = this.device.createRenderPipeline({
      layout: "auto",
      vertex: {
        module: shader,
        entryPoint: "vs",
        buffers: [
          {
            arrayStride: VERTEX_BYTES,
            attributes: [
              { shaderLocation: 0, offset: 0, format: "float32x3" },
              { shaderLocation: 1, offset: 12, format: "float32x4" },
            ],
          },
        ],
      },
      fragment: { module: shader, entryPoint: "fs", targets: [{ format: this.format }] },
      primitive: { topology: "triangle-list" },
      depthStencil: { format: "depth24plus", depthWriteEnabled: true, depthCompare: "less" },
    });
    this.bindGroup = this.device.createBindGroup({
      layout: this.pipeline.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: { buffer: this.uniformBuffer } }],
    });
  }

  _depthView() {
    const w = Math.max(1, this.canvas.width);
    const h = Math.max(1, this.canvas.height);
    if (!this.depthTexture || this.depthSize[0] !== w || this.depthSize[1] !== h) {
      if (this.depthTexture) this.depthTexture.destroy();
      this.depthTexture = this.device.createTexture({
        size: [w, h],
        format: "depth24plus",
        usage: GPUTextureUsage.RENDER_ATTACHMENT,
      });
      this.depthSize = [w, h];
    }
    return this.depthTexture.createView();
  }

  draw(frame, orbit) {
    const { mvp } = mvpOf(frame, orbit);
    const vertices = new Float32Array(frame.vertices);
    const byteLength = Math.max(VERTEX_BYTES, vertices.byteLength);
    if (!this.vertexBuffer || this.vertexCapacity < byteLength) {
      if (this.vertexBuffer) this.vertexBuffer.destroy();
      this.vertexCapacity = byteLength * 2;
      this.vertexBuffer = this.device.createBuffer({
        size: this.vertexCapacity,
        usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
      });
    }
    this.device.queue.writeBuffer(this.uniformBuffer, 0, new Float32Array(mvp));
    if (vertices.byteLength > 0) this.device.queue.writeBuffer(this.vertexBuffer, 0, vertices);
    const bg = frame.background || [0, 0, 0, 1];
    const encoder = this.device.createCommandEncoder();
    const pass = encoder.beginRenderPass({
      colorAttachments: [
        {
          view: this.context.getCurrentTexture().createView(),
          clearValue: { r: clamp01(bg[0]), g: clamp01(bg[1]), b: clamp01(bg[2]), a: 1 },
          loadOp: "clear",
          storeOp: "store",
        },
      ],
      depthStencilAttachment: {
        view: this._depthView(),
        depthClearValue: 1,
        depthLoadOp: "clear",
        depthStoreOp: "store",
      },
    });
    pass.setPipeline(this.pipeline);
    pass.setBindGroup(0, this.bindGroup);
    pass.setVertexBuffer(0, this.vertexBuffer);
    pass.draw(frame.vertex_count || vertices.length / VERTEX_FLOATS);
    pass.end();
    this.device.queue.submit([encoder.finish()]);
  }

  dispose() {
    if (this.vertexBuffer) this.vertexBuffer.destroy();
    if (this.uniformBuffer) this.uniformBuffer.destroy();
    if (this.depthTexture) this.depthTexture.destroy();
    if (this.device) this.device.destroy();
  }
}

class WebGl2Renderer {
  constructor(canvas) {
    this.canvas = canvas;
    this.gl = null;
    this.program = null;
    this.buffer = null;
    this.mvpLocation = null;
  }

  static supported(canvas) {
    try {
      return !!canvas.getContext("webgl2");
    } catch {
      return false;
    }
  }

  init() {
    const gl = this.canvas.getContext("webgl2", {
      antialias: true,
      alpha: false,
      // Snapshot/screenshot correctness: without this the
      // drawing buffer may composite as black between frames.
      preserveDrawingBuffer: true,
    });
    if (!gl) throw new RustMotionError("WEBGL2_NO_CONTEXT", "canvas has no webgl2 context");
    this.gl = gl;
    const compile = (type, source) => {
      const shader = gl.createShader(type);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
        throw new RustMotionError("WEBGL2_SHADER", gl.getShaderInfoLog(shader) || "shader compile failed");
      }
      return shader;
    };
    const vs = compile(
      gl.VERTEX_SHADER,
      [
        "#version 300 es",
        "layout(location=0) in vec3 position;",
        "layout(location=1) in vec4 color;",
        "uniform mat4 mvp;",
        "out vec4 vColor;",
        "void main() { vColor = color; gl_Position = mvp * vec4(position, 1.0); }",
      ].join("\n")
    );
    const fs = compile(
      gl.FRAGMENT_SHADER,
      [
        "#version 300 es",
        "precision mediump float;",
        "in vec4 vColor;",
        "out vec4 outColor;",
        "void main() { outColor = vColor; }",
      ].join("\n")
    );
    const program = gl.createProgram();
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      throw new RustMotionError("WEBGL2_LINK", gl.getProgramInfoLog(program) || "program link failed");
    }
    this.program = program;
    this.mvpLocation = gl.getUniformLocation(program, "mvp");
    this.buffer = gl.createBuffer();
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
  }

  draw(frame, orbit) {
    const gl = this.gl;
    const { mvp } = mvpOf(frame, orbit);
    const bg = frame.background || [0, 0, 0, 1];
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(clamp01(bg[0]), clamp01(bg[1]), clamp01(bg[2]), 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const vertices = new Float32Array(frame.vertices);
    if (vertices.length === 0) return;
    gl.useProgram(this.program);
    gl.uniformMatrix4fv(this.mvpLocation, false, new Float32Array(mvp));
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, VERTEX_BYTES, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, VERTEX_BYTES, 12);
    gl.drawArrays(gl.TRIANGLES, 0, frame.vertex_count || vertices.length / VERTEX_FLOATS);
  }

  dispose() {
    if (!this.gl) return;
    this.gl.deleteBuffer(this.buffer);
    this.gl.deleteProgram(this.program);
    const lose = this.gl.getExtension("WEBGL_lose_context");
    if (lose) lose.loseContext();
  }
}

class Canvas2dRenderer {
  constructor(canvas) {
    this.canvas = canvas;
    this.ctx = canvas.getContext("2d");
    if (!this.ctx) throw new RustMotionError("CANVAS2D_NO_CONTEXT", "canvas has no 2d context");
  }

  draw(frame, orbit) {
    const ctx = this.ctx;
    const w = this.canvas.width;
    const h = this.canvas.height;
    const bg = frame.background || [0, 0, 0, 1];
    ctx.fillStyle = rgbaCss(bg, "#000");
    ctx.fillRect(0, 0, w, h);
    const { view, mvp } = mvpOf(frame, orbit);
    const v = frame.vertices;
    const triangles = [];
    for (let i = 0; i + VERTEX_FLOATS * 3 <= v.length; i += VERTEX_FLOATS * 3) {
      const points = [];
      let depth = 0;
      let behind = false;
      for (let k = 0; k < 3; k++) {
        const o = i + k * VERTEX_FLOATS;
        const clip = transformPoint(mvp, [v[o], v[o + 1], v[o + 2]]);
        const viewPos = transformPoint(view, [v[o], v[o + 1], v[o + 2]]);
        depth += -viewPos[2];
        if (clip[3] <= 0) behind = true;
        points.push(clip);
      }
      if (behind) continue; // no near-plane clipping in the software tier
      const o = i;
      triangles.push({
        depth: depth / 3,
        points,
        color: [
          (v[o + 3] + v[o + 10] + v[o + 17]) / 3,
          (v[o + 4] + v[o + 11] + v[o + 18]) / 3,
          (v[o + 5] + v[o + 12] + v[o + 19]) / 3,
          (v[o + 6] + v[o + 13] + v[o + 20]) / 3,
        ],
      });
    }
    triangles.sort((a, b) => b.depth - a.depth); // painter: far first
    for (const tri of triangles) {
      ctx.beginPath();
      tri.points.forEach((clip, index) => {
        const x = ((clip[0] / clip[3]) * 0.5 + 0.5) * w;
        const y = (0.5 - (clip[1] / clip[3]) * 0.5) * h;
        if (index === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      });
      ctx.closePath();
      ctx.fillStyle = rgbaCss(tri.color, "#888");
      ctx.fill();
    }
  }

  dispose() {}
}

/** Draw evaluate() overlays + subtitle onto a 2D context sized w x h. */
function drawOverlays(ctx, frame, w, h, captionsEnabled) {
  ctx.clearRect(0, 0, w, h);
  for (const overlay of frame.overlays || []) {
    if (overlay.kind === "rect") {
      ctx.fillStyle = rgbaCss(overlay.color, "rgba(0,0,0,0.5)");
      ctx.fillRect(overlay.x * w, overlay.y * h, overlay.w * w, overlay.h * h);
    } else if (overlay.kind === "text") {
      const size = Math.max(10, (overlay.size || 0.04) * h);
      ctx.font = size + "px 'Noto Sans Bengali', system-ui, sans-serif";
      ctx.textAlign = overlay.align === "left" ? "left" : overlay.align === "right" ? "right" : "center";
      ctx.textBaseline = "middle";
      ctx.fillStyle = rgbaCss(overlay.color, "#fff");
      ctx.fillText(String(overlay.text || ""), overlay.x * w, overlay.y * h);
    }
  }
  if (captionsEnabled && frame.subtitle && frame.subtitle.text) {
    const size = Math.max(14, h * 0.035);
    ctx.font = "600 " + size + "px 'Noto Sans Bengali', system-ui, sans-serif";
    ctx.textAlign = "center";
    ctx.textBaseline = "bottom";
    const text = String(frame.subtitle.text);
    const textWidth = ctx.measureText(text).width;
    const pad = size * 0.5;
    ctx.fillStyle = "rgba(0,0,0,0.65)";
    ctx.fillRect(w / 2 - textWidth / 2 - pad, h - size * 2.1, textWidth + pad * 2, size * 1.6);
    ctx.fillStyle = "#fff";
    ctx.fillText(text, w / 2, h - size * 0.65);
  }
}

// ---------------------------------------------------------------------------
// Runtime
// ---------------------------------------------------------------------------

const QUALITY_DPR = { low: 1, medium: 1.5, high: 2, auto: 2 };

async function fetchWithPolicy(url, opts, init) {
  const decision = decideFetch(url, opts.fetchPolicy, baseOrigin());
  if (!decision.allowed) {
    throw new RustMotionError(decision.code, decision.reason + " (" + url + ")");
  }
  const headers = new Headers((init && init.headers) || {});
  if (opts.authToken && !headers.has("Authorization")) {
    // Only ever sent to origins the fetch policy already approved.
    headers.set("Authorization", "Bearer " + opts.authToken);
  }
  let response;
  try {
    response = await fetch(url, {
      ...init,
      headers,
      credentials:
        (opts.fetchPolicy && opts.fetchPolicy.credentials) ||
        (decision.origin === baseOrigin() ? "same-origin" : "omit"),
    });
  } catch (cause) {
    throw new RustMotionError(
      "FETCH_CORS_OR_NETWORK",
      "fetch failed for " + url + " (origin " + decision.origin + "). " +
        "This is usually a CORS rejection (the server must send " +
        "Access-Control-Allow-Origin for this page) or a network failure. " +
        "Original error: " + (cause && cause.message ? cause.message : cause)
    );
  }
  if (!response.ok) {
    throw new RustMotionError(
      "FETCH_HTTP_" + response.status,
      "fetch failed for " + url + ": HTTP " + response.status + " " + response.statusText
    );
  }
  return response;
}

function looksLikeUrl(text) {
  return /^(https?:)?\/\//i.test(text) || /^(\.\/|\.\.\/|\/)/.test(text) || /\.(ron|json)(\?.*)?$/i.test(text);
}

/**
 * Create a runtime bound to a canvas (HTMLCanvasElement or OffscreenCanvas).
 *
 * opts: {
 *   canvas, wasmUrl | wasmBytes, assetBaseUrl,
 *   fetchPolicy: { mode, origins, credentials },
 *   quality: "auto"|"low"|"medium"|"high", captions: boolean,
 *   authToken, telemetry: { enabled, endpoint }, onEvent(event, data),
 *   loop, deepLink, debug, hotReload, hotReloadIntervalMs,
 *   cacheCapBytes, strictAssets, forceTier
 * }
 */
export async function createRuntime(opts = {}) {
  const canvas = opts.canvas;
  if (!canvas) throw new RustMotionError("NO_CANVAS", "createRuntime requires opts.canvas");
  if (!opts.wasmUrl && !opts.wasmBytes) {
    throw new RustMotionError("NO_WASM", "createRuntime requires opts.wasmUrl or opts.wasmBytes");
  }

  const listeners = new Map();
  const emit = (event, data) => {
    if (typeof opts.onEvent === "function") {
      try { opts.onEvent(event, data); } catch { /* host callback errors must not break playback */ }
    }
    const set = listeners.get(event);
    if (set) for (const cb of [...set]) { try { cb(data); } catch { /* same */ } }
    sendTelemetry(event, data);
  };
  const sendTelemetry = (event, data) => {
    const telemetry = opts.telemetry;
    if (!telemetry || !telemetry.enabled || !telemetry.endpoint) return;
    if (!["tier", "loaded", "error", "ended"].includes(event)) return;
    // Privacy: event name + tier + timestamp only. Never project content,
    // asset URLs, parameters, or auth tokens.
    const body = JSON.stringify({ event, tier: state.tier, ts: Date.now() });
    try {
      if (typeof navigator !== "undefined" && navigator.sendBeacon) {
        navigator.sendBeacon(telemetry.endpoint, new Blob([body], { type: "application/json" }));
      } else {
        fetch(telemetry.endpoint, { method: "POST", body, keepalive: true }).catch(() => {});
      }
    } catch { /* telemetry must never break playback */ }
    void data;
  };

  const state = {
    tier: null,
    renderer: null,
    overlayCanvas: null,
    overlayCtx: null,
    project: null,
    projectUrl: null,
    frame: 0,
    playing: false,
    wasPlayingBeforeHidden: false,
    raf: 0,
    lastTick: 0,
    frameAccumulator: 0,
    lastFrameData: null,
    parameters: {},
    captions: opts.captions !== false,
    // Host opt-out (player DOM captions) is sticky: forwarding
    // captions.enabled to the core must not re-enable burn-in.
    burnCaptionsAllowed: opts.captions !== false,
    quality: opts.quality || "auto",
    orbit: { yaw: 0, pitch: 0 },
    disposed: false,
    hotReloadTimer: 0,
    hotReloadStamp: null,
    capabilities: null,
  };
  const cache = new AssetCache({ capBytes: opts.cacheCapBytes || DEFAULT_CACHE_CAP_BYTES });

  // --- wasm ---------------------------------------------------------------
  let wasmBytes = opts.wasmBytes;
  if (!wasmBytes) {
    const response = await fetchWithPolicy(opts.wasmUrl, opts);
    wasmBytes = await response.arrayBuffer();
  }
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const bridge = new WasmBridge(instance);

  // --- tier selection -------------------------------------------------------
  const hasWebGpu = WebGpuRenderer.supported();
  // Probing webgl2 consumes the canvas context type, so only probe when we
  // might use it: if WebGPU is present we try it first and probe on failure.
  let preferred = opts.forceTier || bridge.selectTier(hasWebGpu, hasWebGpu ? true : WebGl2Renderer.supported(canvas));
  if (opts.forceTier) preferred = opts.forceTier;

  async function initRenderer(tier) {
    if (tier === "webgpu") {
      const renderer = new WebGpuRenderer(canvas);
      await renderer.init();
      return renderer;
    }
    if (tier === "webgl2") {
      const renderer = new WebGl2Renderer(canvas);
      renderer.init();
      return renderer;
    }
    return new Canvas2dRenderer(canvas);
  }

  const tierOrder = ["webgpu", "webgl2", "canvas2d"];
  let tierIndex = Math.max(0, tierOrder.indexOf(preferred));
  let lastTierError = null;
  while (tierIndex < tierOrder.length) {
    const candidate = tierOrder[tierIndex];
    try {
      state.renderer = await initRenderer(candidate);
      state.tier = candidate;
      break;
    } catch (error) {
      lastTierError = error;
      emit("fallback", { from: candidate, reason: error.message, code: error.code });
      tierIndex++;
    }
  }
  if (!state.renderer) {
    throw new RustMotionError(
      "NO_RENDERER",
      "no rendering tier could be initialised: " + (lastTierError ? lastTierError.message : "unknown")
    );
  }
  emit("tier", { tier: state.tier, preferred });

  // Overlay canvas for text/rect overlays + subtitles on GPU tiers. The
  // Canvas2D tier draws them on the main canvas instead.
  if (state.tier !== "canvas2d" && isDomCanvas(canvas) && canvas.parentNode) {
    const overlay = document.createElement("canvas");
    overlay.setAttribute("aria-hidden", "true");
    overlay.style.position = "absolute";
    overlay.style.pointerEvents = "none";
    canvas.parentNode.insertBefore(overlay, canvas.nextSibling);
    state.overlayCanvas = overlay;
    state.overlayCtx = overlay.getContext("2d");
  }

  // --- sizing ---------------------------------------------------------------
  function resize() {
    if (state.disposed) return;
    let cssWidth = canvas.clientWidth || canvas.width || 960;
    let cssHeight = canvas.clientHeight || canvas.height || 540;
    if (isDomCanvas(canvas) && (!canvas.clientWidth || !canvas.clientHeight)) {
      const rect = canvas.getBoundingClientRect();
      cssWidth = rect.width || cssWidth;
      cssHeight = rect.height || cssHeight;
    }
    const dprCap = QUALITY_DPR[state.quality] || 2;
    const dpr = Math.min(typeof devicePixelRatio !== "undefined" ? devicePixelRatio : 1, dprCap);
    const width = Math.max(1, Math.round(cssWidth * dpr));
    const height = Math.max(1, Math.round(cssHeight * dpr));
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    if (state.overlayCanvas) {
      state.overlayCanvas.width = width;
      state.overlayCanvas.height = height;
      state.overlayCanvas.style.width = cssWidth + "px";
      state.overlayCanvas.style.height = cssHeight + "px";
      state.overlayCanvas.style.left = canvas.offsetLeft + "px";
      state.overlayCanvas.style.top = canvas.offsetTop + "px";
    }
    if (state.lastFrameData) draw(state.lastFrameData);
  }

  let resizeObserver = null;
  if (isDomCanvas(canvas) && typeof ResizeObserver !== "undefined") {
    resizeObserver = new ResizeObserver(resize);
    resizeObserver.observe(canvas);
  }
  resize();

  // --- drawing ----------------------------------------------------------------
  function draw(frameData) {
    state.lastFrameData = frameData;
    state.renderer.draw(frameData, state.orbit);
    if (state.tier === "canvas2d") {
      drawOverlays(state.renderer.ctx, frameData, canvas.width, canvas.height, state.captions);
    } else if (state.overlayCtx) {
      drawOverlays(state.overlayCtx, frameData, canvas.width, canvas.height, state.captions);
    }
  }

  function evaluateAndDraw(frame) {
    const data = bridge.call({ cmd: "evaluate", frame });
    state.frame = data.frame;
    draw(data);
    return data;
  }

  // --- playback ---------------------------------------------------------------
  const raf =
    typeof requestAnimationFrame !== "undefined"
      ? requestAnimationFrame
      : (cb) => setTimeout(() => cb(Date.now()), 16);
  const cancelRaf =
    typeof cancelAnimationFrame !== "undefined" ? cancelAnimationFrame : clearTimeout;

  function tick(now) {
    if (!state.playing || state.disposed) return;
    const fps = (state.project && state.project.fps) || 30;
    const duration = (state.project && state.project.duration_frames) || 0;
    if (state.lastTick) {
      state.frameAccumulator += ((now - state.lastTick) / 1000) * fps;
      const advance = Math.floor(state.frameAccumulator);
      if (advance > 0) {
        state.frameAccumulator -= advance;
        let next = state.frame + advance;
        if (duration > 0 && next >= duration) {
          if (opts.loop) {
            next = next % duration;
          } else {
            next = duration - 1;
            evaluateAndDraw(next);
            emit("frame", { frame: next, data: state.lastFrameData });
            pause();
            emit("ended", { frame: next });
            return;
          }
        }
        const data = evaluateAndDraw(next);
        emit("frame", { frame: next, data });
      }
    }
    state.lastTick = now;
    state.raf = raf(tick);
  }

  function play() {
    if (state.disposed || state.playing || !state.project) return;
    const duration = state.project.duration_frames || 0;
    if (duration > 0 && state.frame >= duration - 1 && !opts.loop) {
      evaluateAndDraw(0); // replay from the start after ending
    }
    state.playing = true;
    state.lastTick = 0;
    state.frameAccumulator = 0;
    state.raf = raf(tick);
    emit("play", { frame: state.frame });
  }

  function pause() {
    if (!state.playing) return;
    state.playing = false;
    cancelRaf(state.raf);
    emit("pause", { frame: state.frame });
  }

  function seek(frame) {
    const duration = (state.project && state.project.duration_frames) || 0;
    let target = Math.max(0, Math.floor(frame));
    if (duration > 0) target = Math.min(target, duration - 1);
    const data = evaluateAndDraw(target);
    emit("seek", { frame: target, data });
    emit("frame", { frame: target, data });
    return data;
  }

  // --- assets -----------------------------------------------------------------
  async function loadAsset(asset) {
    const base = opts.assetBaseUrl || state.projectUrl || baseOrigin() + "/";
    const url = new URL(asset.path, base).href;
    const cached = await cache.get(url);
    if (cached && (!asset.sha256 || cached.sha256 === asset.sha256)) {
      emit("asset", { path: asset.path, url, source: "cache", bytes: cached.size });
      return cached.bytes;
    }
    const response = await fetchWithPolicy(url, opts);
    const bytes = await response.arrayBuffer();
    if (asset.sha256) {
      const check = bridge.call({
        cmd: "hash_bytes",
        data_base64: bytesToBase64(new Uint8Array(bytes)),
        sha256: asset.sha256,
      });
      if (!check.match) {
        throw new RustMotionError(
          "ASSET_HASH_MISMATCH",
          "asset " + asset.path + " sha256 mismatch: expected " + asset.sha256 + ", got " + check.actual
        );
      }
    }
    await cache.put(url, bytes, asset.sha256);
    emit("asset", { path: asset.path, url, source: "network", bytes: bytes.byteLength });
    return bytes;
  }

  // --- project loading ----------------------------------------------------------
  async function loadProject(source) {
    let command;
    state.projectUrl = null;
    if (source && typeof source === "object") {
      command = { cmd: "load_project", json: source };
    } else if (typeof source === "string") {
      const text = source.trim();
      if (text.startsWith("{")) {
        let parsed;
        try { parsed = JSON.parse(text); } catch { parsed = null; }
        command = parsed ? { cmd: "load_project", json: parsed } : { cmd: "load_project", ron: source };
      } else if (looksLikeUrl(text)) {
        const url = new URL(text, typeof location !== "undefined" ? location.href : undefined).href;
        state.projectUrl = url;
        const response = await fetchWithPolicy(url, opts);
        state.hotReloadStamp = response.headers.get("etag") || response.headers.get("last-modified");
        const body = await response.text();
        if (/\.json(\?.*)?$/i.test(url) || body.trim().startsWith("{")) {
          try {
            command = { cmd: "load_project", json: JSON.parse(body) };
          } catch {
            command = { cmd: "load_project", ron: body };
          }
        } else {
          command = { cmd: "load_project", ron: body };
        }
      } else {
        command = { cmd: "load_project", ron: source };
      }
    } else {
      throw new RustMotionError("BAD_PROJECT_SOURCE", "loadProject expects a URL, RON text, JSON text, or project object");
    }

    const info = bridge.call(command);
    state.project = info;
    state.frame = 0;
    emit("loaded", { project: info });

    // Preload + verify manifest assets into the cache. The wasm core does
    // not consume asset bytes over this ABI; caching here warms the host
    // page / future loads and verifies integrity up front.
    const failures = [];
    for (const asset of info.assets || []) {
      try {
        await loadAsset(asset);
      } catch (error) {
        failures.push(error);
        emit("error", { code: error.code || "ASSET_ERROR", message: error.message, path: asset.path });
      }
    }
    if (failures.length && opts.strictAssets) throw failures[0];

    let startFrame = 0;
    if (opts.deepLink && typeof location !== "undefined") {
      const link = parseDeepLink(location.hash);
      if (link.scene) {
        const scene = (info.scenes || []).find((s) => s.id === link.scene || s.name === link.scene);
        if (scene) startFrame = scene.start_frame;
      }
      if (link.frame !== null) startFrame = link.frame;
    }
    seek(startFrame);
    startHotReload();
    return info;
  }

  function startHotReload() {
    if (!opts.hotReload || !state.projectUrl || state.hotReloadTimer) return;
    const interval = opts.hotReloadIntervalMs || 2000;
    state.hotReloadTimer = setInterval(async () => {
      if (state.disposed) return;
      try {
        const response = await fetchWithPolicy(state.projectUrl, opts, { method: "HEAD" });
        const stamp = response.headers.get("etag") || response.headers.get("last-modified");
        if (stamp && state.hotReloadStamp && stamp !== state.hotReloadStamp) {
          const frame = state.frame;
          const wasPlaying = state.playing;
          pause();
          await loadProject(state.projectUrl);
          seek(frame);
          if (wasPlaying) play();
          emit("hot-reload", { url: state.projectUrl });
        } else if (stamp) {
          state.hotReloadStamp = stamp;
        }
      } catch (error) {
        emit("error", { code: error.code || "HOT_RELOAD_ERROR", message: error.message });
      }
    }, interval);
  }

  // --- DOM interaction ----------------------------------------------------------
  const disposers = [];
  if (isDomCanvas(canvas)) {
    if (!canvas.hasAttribute("tabindex")) canvas.tabIndex = 0;
    if (!canvas.hasAttribute("aria-label")) {
      canvas.setAttribute(
        "aria-label",
        "RustMotion animation. Press space to play or pause, arrow keys to seek, drag to orbit."
      );
    }
    if (!canvas.hasAttribute("role")) canvas.setAttribute("role", "application");
    canvas.style.touchAction = "none";

    const onKeyDown = (event) => {
      if (event.key === " " || event.key === "Spacebar") {
        event.preventDefault();
        if (state.playing) pause(); else play();
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        seek(state.frame + (event.shiftKey ? 10 : 1));
      } else if (event.key === "ArrowLeft") {
        event.preventDefault();
        seek(state.frame - (event.shiftKey ? 10 : 1));
      } else if (event.key === "Home") {
        event.preventDefault();
        seek(0);
      }
    };
    canvas.addEventListener("keydown", onKeyDown);
    disposers.push(() => canvas.removeEventListener("keydown", onKeyDown));

    let dragging = null;
    const onPointerDown = (event) => {
      dragging = { x: event.clientX, y: event.clientY };
      canvas.setPointerCapture(event.pointerId);
    };
    const onPointerMove = (event) => {
      if (!dragging) return;
      const dx = event.clientX - dragging.x;
      const dy = event.clientY - dragging.y;
      dragging = { x: event.clientX, y: event.clientY };
      state.orbit.yaw += dx * 0.005;
      state.orbit.pitch = Math.max(-1.4, Math.min(1.4, state.orbit.pitch + dy * 0.005));
      if (state.lastFrameData) draw(state.lastFrameData);
    };
    const onPointerUp = () => { dragging = null; };
    const onDoubleClick = () => {
      state.orbit = { yaw: 0, pitch: 0 };
      if (state.lastFrameData) draw(state.lastFrameData);
    };
    canvas.addEventListener("pointerdown", onPointerDown);
    canvas.addEventListener("pointermove", onPointerMove);
    canvas.addEventListener("pointerup", onPointerUp);
    canvas.addEventListener("pointercancel", onPointerUp);
    canvas.addEventListener("dblclick", onDoubleClick);
    disposers.push(() => {
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerUp);
      canvas.removeEventListener("pointercancel", onPointerUp);
      canvas.removeEventListener("dblclick", onDoubleClick);
    });

    if (typeof document !== "undefined") {
      const onVisibility = () => {
        if (document.hidden) {
          state.wasPlayingBeforeHidden = state.playing;
          pause();
        } else if (state.wasPlayingBeforeHidden) {
          state.wasPlayingBeforeHidden = false;
          play();
        }
      };
      document.addEventListener("visibilitychange", onVisibility);
      disposers.push(() => document.removeEventListener("visibilitychange", onVisibility));
    }
  }

  // --- public API -----------------------------------------------------------------
  const runtime = {
    canvas,

    get tier() { return state.tier; },
    get playing() { return state.playing; },
    get frame() { return state.frame; },
    get project() { return state.project; },

    loadProject,
    play,
    pause,
    seek,

    /** Evaluate a frame and return the raw draw-list response (also draws it). */
    evaluate(frame) {
      return evaluateAndDraw(Math.max(0, Math.floor(frame)));
    },

    seekSeconds(seconds) {
      const fps = (state.project && state.project.fps) || 30;
      return seek(Math.round(seconds * fps));
    },

    setParameter(name, value) {
      const response = bridge.call({ cmd: "set_parameter", name, value });
      state.parameters = response.parameters || state.parameters;
      if (name === "captions.enabled") {
        state.captions = state.burnCaptionsAllowed && !!value;
        if (state.lastFrameData) draw(state.lastFrameData);
      }
      if (name === "quality" && typeof value === "string") {
        state.quality = value;
        resize();
      }
      emit("parameter", { name, value, parameters: state.parameters });
      return state.parameters;
    },

    on(event, callback) {
      if (!listeners.has(event)) listeners.set(event, new Set());
      listeners.get(event).add(callback);
      return () => listeners.get(event).delete(callback);
    },

    async snapshot() {
      if (state.project) evaluateAndDraw(state.frame);
      let dataUrl = null;
      if (isDomCanvas(canvas)) {
        dataUrl = canvas.toDataURL("image/png");
      } else if (typeof canvas.convertToBlob === "function") {
        const blob = await canvas.convertToBlob({ type: "image/png" });
        dataUrl = "data:image/png;base64," + bytesToBase64(new Uint8Array(await blob.arrayBuffer()));
      }
      return {
        dataUrl,
        stats: state.lastFrameData ? state.lastFrameData.stats : null,
        hash: state.lastFrameData ? state.lastFrameData.hash : null,
        frame: state.frame,
        tier: state.tier,
        subtitle:
          state.lastFrameData && state.lastFrameData.subtitle
            ? state.lastFrameData.subtitle.text
            : null,
      };
    },

    getState() {
      const wasmState = bridge.call({ cmd: "get_state" });
      return {
        ...wasmState,
        playing: state.playing,
        tier: state.tier,
        orbit: { ...state.orbit },
        captions: state.captions,
        quality: state.quality,
      };
    },

    /** Alias of getState(). @deprecated Use getState() instead. */
    state() {
      warnDeprecatedState();
      return runtime.getState();
    },

    capabilities() {
      if (!state.capabilities) {
        const caps = bridge.call({
          cmd: "capabilities",
          webgpu: hasWebGpu,
          webgl2: state.tier !== "canvas2d" || WebGl2Renderer.supported(canvas),
          workers: typeof Worker !== "undefined",
          storage: typeof indexedDB !== "undefined",
        });
        state.capabilities = { ...caps, tier: state.tier, preferredTier: preferred };
      }
      return state.capabilities;
    },

    /**
     * Convert a Three.js scene JSON subset to RustMotion via
     * the core. Returns { ron, rmscript, report } where report
     * has converted/skipped/manual buckets.
     */
    convertThreeScene(scene) {
      return bridge.call({ cmd: "three_convert", scene });
    },

    /** Convert Three.js JS/TS source (documented subset). */
    convertThreeSource(source) {
      return bridge.call({ cmd: "three_convert", source });
    },

    /** Verify bytes against a sha256 hex digest via the core. */
    hashBytes(bytes, sha256) {
      return bridge.call({
        cmd: "hash_bytes",
        data_base64: bytesToBase64(bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes)),
        sha256,
      });
    },

    resetOrbit() {
      state.orbit = { yaw: 0, pitch: 0 };
      if (state.lastFrameData) draw(state.lastFrameData);
    },

    dispose() {
      if (state.disposed) return;
      pause();
      state.disposed = true;
      if (state.hotReloadTimer) clearInterval(state.hotReloadTimer);
      if (resizeObserver) resizeObserver.disconnect();
      for (const dispose of disposers) dispose();
      if (state.overlayCanvas && state.overlayCanvas.parentNode) {
        state.overlayCanvas.parentNode.removeChild(state.overlayCanvas);
      }
      try { bridge.call({ cmd: "dispose" }); } catch { /* core already gone */ }
      state.renderer.dispose();
      emit("dispose", {});
      listeners.clear();
      if (opts.debug && typeof window !== "undefined" && window.__rustmotion === runtime) {
        delete window.__rustmotion;
      }
    },
  };

  if (opts.quality) {
    try { runtime.setParameter("quality", opts.quality); } catch { /* pre-load quality is best-effort */ }
  }
  if (opts.debug && typeof window !== "undefined") {
    window.__rustmotion = runtime;
  }
  return runtime;
}

// ---------------------------------------------------------------------------
// Worker rendering (OffscreenCanvas). The worker runs this same module; the
// main thread keeps a proxy with the same async surface. If OffscreenCanvas
// or module workers are unavailable, this falls back honestly to a
// main-thread runtime and emits a "fallback" event via opts.onEvent.
// ---------------------------------------------------------------------------

export function workerSupported(canvas) {
  return (
    typeof Worker !== "undefined" &&
    typeof OffscreenCanvas !== "undefined" &&
    !!canvas &&
    typeof canvas.transferControlToOffscreen === "function"
  );
}

/** Source of the module worker, importing this module from moduleUrl. */
export function workerSource(moduleUrl) {
  return [
    "import { runWorker } from " + JSON.stringify(moduleUrl) + ";",
    "runWorker();",
  ].join("\n");
}

/** Entry point used by src/worker.js and by the Blob worker above. */
export function runWorker() {
  let runtime = null;
  const reply = (id, ok, payload) => {
    self.postMessage({ type: "rustmotion:result", id, ok, ...payload });
  };
  self.onmessage = async (event) => {
    const message = event.data || {};
    const { id, action } = message;
    try {
      if (action === "init") {
        runtime = await createRuntime({
          ...message.opts,
          canvas: message.canvas,
          onEvent: (name, data) => {
            // Frame payloads carry the full draw list; forward a light form.
            const light =
              name === "frame"
                ? { frame: data.frame, subtitle: data.data ? data.data.subtitle : null }
                : data;
            self.postMessage({ type: "rustmotion:event", event: name, data: light });
          },
        });
        reply(id, true, { result: { tier: runtime.tier } });
      } else if (!runtime) {
        throw new RustMotionError("WORKER_NOT_INITIALISED", "worker received " + action + " before init");
      } else if (action === "loadProject") {
        reply(id, true, { result: await runtime.loadProject(message.source) });
      } else if (action === "play") {
        runtime.play();
        reply(id, true, { result: null });
      } else if (action === "pause") {
        runtime.pause();
        reply(id, true, { result: null });
      } else if (action === "seek") {
        const data = runtime.seek(message.frame);
        reply(id, true, { result: { frame: data.frame, subtitle: data.subtitle, hash: data.hash } });
      } else if (action === "setParameter") {
        reply(id, true, { result: runtime.setParameter(message.name, message.value) });
      } else if (action === "snapshot") {
        reply(id, true, { result: await runtime.snapshot() });
      } else if (action === "getState") {
        reply(id, true, { result: runtime.getState() });
      } else if (action === "capabilities") {
        reply(id, true, { result: runtime.capabilities() });
      } else if (action === "resize") {
        runtime.canvas.width = message.width;
        runtime.canvas.height = message.height;
        runtime.seek(runtime.frame);
        reply(id, true, { result: null });
      } else if (action === "dispose") {
        runtime.dispose();
        runtime = null;
        reply(id, true, { result: null });
        self.close();
      } else {
        throw new RustMotionError("WORKER_UNKNOWN_ACTION", "unknown worker action " + action);
      }
    } catch (error) {
      reply(id, false, {
        error: { code: error.code || "WORKER_ERROR", message: error.message || String(error) },
      });
    }
  };
}

/**
 * Create a runtime rendering in a worker via OffscreenCanvas.
 * opts.workerUrl overrides the Blob worker; opts.moduleUrl overrides the
 * module URL the Blob worker imports (defaults to this module's URL).
 * Falls back to createRuntime (with a "fallback" event) when unsupported.
 */
export async function createWorkerRuntime(opts = {}) {
  const canvas = opts.canvas;
  if (!workerSupported(canvas)) {
    if (typeof opts.onEvent === "function") {
      opts.onEvent("fallback", {
        from: "worker",
        reason: "OffscreenCanvas or module workers are not supported in this browser",
        code: "WORKER_UNSUPPORTED",
      });
    }
    return createRuntime(opts);
  }
  const moduleUrl = opts.moduleUrl || new URL("./rustmotion.js", import.meta.url).href;
  const worker = opts.workerUrl
    ? new Worker(opts.workerUrl, { type: "module" })
    : new Worker(
        URL.createObjectURL(new Blob([workerSource(moduleUrl)], { type: "text/javascript" })),
        { type: "module" }
      );
  const listeners = new Map();
  const pending = new Map();
  let nextId = 1;
  let tier = null;
  let frame = 0;
  let disposed = false;

  worker.onmessage = (event) => {
    const message = event.data || {};
    if (message.type === "rustmotion:event") {
      if (message.event === "frame" && message.data) frame = message.data.frame;
      if (typeof opts.onEvent === "function") opts.onEvent(message.event, message.data);
      const set = listeners.get(message.event);
      if (set) for (const cb of [...set]) cb(message.data);
    } else if (message.type === "rustmotion:result") {
      const entry = pending.get(message.id);
      if (!entry) return;
      pending.delete(message.id);
      if (message.ok) entry.resolve(message.result);
      else entry.reject(new RustMotionError(message.error.code, message.error.message));
    }
  };
  worker.onerror = (event) => {
    const error = new RustMotionError("WORKER_ERROR", event.message || "worker error");
    for (const entry of pending.values()) entry.reject(error);
    pending.clear();
    if (typeof opts.onEvent === "function") opts.onEvent("error", { code: error.code, message: error.message });
  };

  const send = (action, payload = {}, transfer = []) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, action, ...payload }, transfer);
    });

  const offscreen = canvas.transferControlToOffscreen();
  const { canvas: _canvas, onEvent: _onEvent, workerUrl: _w, moduleUrl: _m, ...workerOpts } = opts;
  const init = await send("init", { canvas: offscreen, opts: workerOpts }, [offscreen]);
  tier = init.tier;

  // Keep the offscreen canvas sized to the element.
  let resizeObserver = null;
  if (typeof ResizeObserver !== "undefined") {
    resizeObserver = new ResizeObserver(() => {
      const dpr = Math.min(typeof devicePixelRatio !== "undefined" ? devicePixelRatio : 1, 2);
      const width = Math.max(1, Math.round((canvas.clientWidth || 960) * dpr));
      const height = Math.max(1, Math.round((canvas.clientHeight || 540) * dpr));
      send("resize", { width, height }).catch(() => {});
    });
    resizeObserver.observe(canvas);
  }

  const proxy = {
    canvas,
    worker: true,
    get tier() { return tier; },
    get frame() { return frame; },
    loadProject: (source) => send("loadProject", { source }),
    play: () => send("play"),
    pause: () => send("pause"),
    seek: async (target) => {
      const result = await send("seek", { frame: target });
      frame = result.frame;
      return result;
    },
    seekSeconds: async (seconds) => {
      const state = await send("getState");
      return proxy.seek(Math.round(seconds * (state.fps || 30)));
    },
    setParameter: (name, value) => send("setParameter", { name, value }),
    on(event, callback) {
      if (!listeners.has(event)) listeners.set(event, new Set());
      listeners.get(event).add(callback);
      return () => listeners.get(event).delete(callback);
    },
    snapshot: () => send("snapshot"),
    getState: () => send("getState"),
    state: () => send("getState"),
    capabilities: () => send("capabilities"),
    evaluate: async (target) => proxy.seek(target),
    dispose: async () => {
      if (disposed) return;
      disposed = true;
      if (resizeObserver) resizeObserver.disconnect();
      try { await send("dispose"); } catch { /* worker may already be gone */ }
      worker.terminate();
    },
  };
  return proxy;
}
