import { test } from "node:test";
import assert from "node:assert/strict";

import {
  selectTierName,
  tierNameFromCode,
  decideFetch,
  cacheKey,
  planEviction,
  parseDeepLink,
  bytesToBase64,
  multiplyMat4,
  transformPoint,
  applyOrbit,
  CACHE_VERSION,
} from "../src/rustmotion.js";
import { validateMessageOrigin, formatTime, embedCode } from "../src/player.js";
import {
  detectCanvasCapabilities,
  planCanvasHost,
  bufferSize,
  canvasDescriptor,
  workerInitMessage,
  workerResizeMessage,
  acquireCanvasSurface,
  applyBufferSize,
} from "../src/canvas-host.js";
import {
  buildSceneTree,
  getNode,
  editableValues,
  applyEdit,
  createEditorSession,
} from "../src/editor.js";
import {
  resolveBudget,
  checkModuleBytes,
  createLimitedMemory,
  guardAllocation,
  instantiateWithBudget,
  WasmBudgetError,
} from "../src/wasm-budget.js";
import { loadWasmPlugin, resolvePluginManifest } from "../src/wasm-plugin-host.js";

const SELF = "https://example.com";

test("tier selection prefers webgpu, then webgl2, then canvas2d", () => {
  assert.equal(selectTierName(true, true), "webgpu");
  assert.equal(selectTierName(true, false), "webgpu");
  assert.equal(selectTierName(false, true), "webgl2");
  assert.equal(selectTierName(false, false), "canvas2d");
  assert.equal(tierNameFromCode(1), "webgpu");
  assert.equal(tierNameFromCode(2), "webgl2");
  assert.equal(tierNameFromCode(0), "canvas2d");
  assert.equal(tierNameFromCode(99), "canvas2d");
});

test("fetch policy: same-origin default", () => {
  assert.equal(decideFetch("https://example.com/a.ron", undefined, SELF).allowed, true);
  assert.equal(decideFetch("/a.ron", undefined, SELF).allowed, true);
  const blocked = decideFetch("https://cdn.other.com/a.ron", undefined, SELF);
  assert.equal(blocked.allowed, false);
  assert.equal(blocked.code, "FETCH_BLOCKED_ORIGIN");
  assert.equal(blocked.origin, "https://cdn.other.com");
});

test("fetch policy: allowlist admits listed origins only", () => {
  const policy = { mode: "allowlist", origins: ["https://cdn.other.com"] };
  assert.equal(decideFetch("https://cdn.other.com/a.png", policy, SELF).allowed, true);
  assert.equal(decideFetch("https://example.com/a.png", policy, SELF).allowed, true);
  assert.equal(decideFetch("https://evil.com/a.png", policy, SELF).allowed, false);
  // Origin match is exact: scheme and port matter.
  assert.equal(decideFetch("http://cdn.other.com/a.png", policy, SELF).allowed, false);
  assert.equal(decideFetch("https://cdn.other.com:8443/a.png", policy, SELF).allowed, false);
});

test("fetch policy: local URLs allowed, dangerous schemes blocked", () => {
  assert.equal(decideFetch("blob:https://example.com/123", undefined, SELF).allowed, true);
  assert.equal(decideFetch("data:text/plain,hi", undefined, SELF).allowed, true);
  assert.equal(decideFetch("javascript:alert(1)", undefined, SELF).code, "FETCH_BLOCKED_SCHEME");
  assert.equal(decideFetch("file:///etc/passwd", undefined, SELF).allowed, false);
});

test("cache keys are versioned", () => {
  assert.equal(cacheKey("https://example.com/a.png"), CACHE_VERSION + ":https://example.com/a.png");
});

test("cache eviction is LRU and respects the cap", () => {
  const entries = [
    { key: "new", size: 40, lastAccess: 300 },
    { key: "old", size: 40, lastAccess: 100 },
    { key: "mid", size: 40, lastAccess: 200 },
  ];
  // 120 used + 40 incoming over cap 120: evict oldest only.
  assert.deepEqual(planEviction(entries, 120, 40), { evict: ["old"], fits: true });
  // Fits already: evict nothing.
  assert.deepEqual(planEviction(entries, 1000, 40), { evict: [], fits: true });
  // Incoming larger than cap: evict all, still does not fit.
  const plan = planEviction(entries, 100, 200);
  assert.deepEqual(plan.evict, ["old", "mid", "new"]);
  assert.equal(plan.fits, false);
  // Empty cache.
  assert.deepEqual(planEviction([], 100, 50), { evict: [], fits: true });
});

test("deep link parsing", () => {
  assert.deepEqual(parseDeepLink("#frame=120&scene=intro"), { frame: 120, scene: "intro" });
  assert.deepEqual(parseDeepLink("#scene=outro"), { frame: null, scene: "outro" });
  assert.deepEqual(parseDeepLink("frame=7"), { frame: 7, scene: null });
  assert.deepEqual(parseDeepLink(""), { frame: null, scene: null });
  assert.deepEqual(parseDeepLink("#frame=-5"), { frame: null, scene: null });
  assert.deepEqual(parseDeepLink("#frame=abc"), { frame: null, scene: null });
  assert.deepEqual(parseDeepLink(null), { frame: null, scene: null });
});

test("postMessage origin validation", () => {
  assert.equal(validateMessageOrigin(SELF, undefined, SELF), true);
  assert.equal(validateMessageOrigin("https://evil.com", undefined, SELF), false);
  assert.equal(validateMessageOrigin("https://parent.com", ["https://parent.com"], SELF), true);
  assert.equal(validateMessageOrigin("https://evil.com", ["https://parent.com"], SELF), false);
  assert.equal(validateMessageOrigin("https://anything.com", ["*"], SELF), true);
  assert.equal(validateMessageOrigin("null", ["*"], SELF), false);
  assert.equal(validateMessageOrigin("", ["*"], SELF), false);
});

test("embed code escapes attributes and carries defaults", () => {
  const html = embedCode({ src: "https://example.com/player.html?p=1&q=2", title: 'A "quoted" <title>' });
  assert.ok(html.startsWith("<iframe "));
  assert.ok(html.includes('src="https://example.com/player.html?p=1&amp;q=2"'));
  assert.ok(html.includes('width="960"'));
  assert.ok(html.includes('height="540"'));
  assert.ok(html.includes("&quot;quoted&quot;"));
  assert.ok(!html.includes("<title>"));
  assert.ok(html.includes("allowfullscreen"));
  assert.throws(() => embedCode({}), /src/);
});

test("formatTime", () => {
  assert.equal(formatTime(0), "0:00");
  assert.equal(formatTime(65), "1:05");
  assert.equal(formatTime(600), "10:00");
  assert.equal(formatTime(3661), "1:01:01");
  assert.equal(formatTime(-3), "0:00");
});

test("bytesToBase64 matches known vectors", () => {
  const enc = (s) => bytesToBase64(new TextEncoder().encode(s));
  assert.equal(enc(""), "");
  assert.equal(enc("f"), "Zg==");
  assert.equal(enc("fo"), "Zm8=");
  assert.equal(enc("foo"), "Zm9v");
  assert.equal(enc("foobar"), "Zm9vYmFy");
  assert.equal(bytesToBase64(new Uint8Array([0xff, 0x00, 0xfe])), "/wD+");
});

test("matrix helpers: identity, translation, orbit", () => {
  const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  assert.deepEqual(transformPoint(identity, [1, 2, 3]), [1, 2, 3, 1]);
  const translate = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 10, 20, 30, 1];
  assert.deepEqual(transformPoint(translate, [1, 2, 3]), [11, 22, 33, 1]);
  assert.deepEqual(multiplyMat4(identity, translate), translate);
  assert.deepEqual(applyOrbit(identity, 0, 0), identity);
  // Yaw of PI/2 rotates +Z toward +X in view space.
  const orbited = applyOrbit(identity, Math.PI / 2, 0);
  const p = transformPoint(orbited, [0, 0, 1]);
  assert.ok(Math.abs(p[0] - 1) < 1e-9, "x ~ 1, got " + p[0]);
  assert.ok(Math.abs(p[2]) < 1e-9, "z ~ 0, got " + p[2]);
});

// ---------------------------------------------------------------------------
// Final product wave: canvas host (RM-1231), browser editor
// (RM-1667), WASM budgets (RM-1841), WASM plugins (RM-1909).
// Wasm fixtures are hand-built bytes; the same run/log
// fixtures are validated structurally in rm-plugin Rust tests.
// ---------------------------------------------------------------------------

// (module (func (export "run") (param i32) (result i32)
//   local.get 0 i32.const 1 i32.add))
const RUN_MODULE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x05, 0x01, 0x60, 0x01, 0x7f, 0x01, 0x7f,
  0x03, 0x02, 0x01, 0x00,
  0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00,
  0x0a, 0x09, 0x01, 0x07, 0x00, 0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b,
]);

// (module (import "env" "log" (func (param i32)))
//   (func (export "run") (param i32) (result i32)
//     local.get 0 call 0 local.get 0))
const LOG_MODULE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x00, 0x60, 0x01, 0x7f, 0x01, 0x7f,
  0x02, 0x0b, 0x01, 0x03, 0x65, 0x6e, 0x76, 0x03, 0x6c, 0x6f, 0x67, 0x00, 0x00,
  0x03, 0x02, 0x01, 0x01,
  0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x01,
  0x0a, 0x0a, 0x01, 0x08, 0x00, 0x20, 0x00, 0x10, 0x00, 0x20, 0x00, 0x0b,
]);

// (module (import "env" "memory" (memory 1))
//   (func (export "grow") (param i32) (result i32)
//     local.get 0 memory.grow)
//   (func (export "pages") (result i32) memory.size))
const MEMORY_MODULE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01, 0x7f,
  0x02, 0x0f, 0x01, 0x03, 0x65, 0x6e, 0x76, 0x06, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x02, 0x00, 0x01,
  0x03, 0x03, 0x02, 0x00, 0x01,
  0x07, 0x10, 0x02, 0x04, 0x67, 0x72, 0x6f, 0x77, 0x00, 0x00,
  0x05, 0x70, 0x61, 0x67, 0x65, 0x73, 0x00, 0x01,
  0x0a, 0x0d, 0x02, 0x06, 0x00, 0x20, 0x00, 0x40, 0x00, 0x0b,
  0x04, 0x00, 0x3f, 0x00, 0x0b,
]);

test("canvas host: capability detection and worker plan with fallback", () => {
  const canvas = { transferControlToOffscreen: () => ({ offscreen: true }) };
  const full = detectCanvasCapabilities(
    { OffscreenCanvas: function () {}, Worker: function () {}, navigator: {} },
    canvas
  );
  assert.equal(full.offscreenCanvas, true);
  assert.equal(full.transferControl, true);
  assert.equal(planCanvasHost(full).mode, "worker-offscreen");

  const bare = detectCanvasCapabilities({}, {});
  const plan = planCanvasHost(bare);
  assert.equal(plan.mode, "main-thread");
  assert.match(plan.reason, /OffscreenCanvas/);
  assert.equal(planCanvasHost(full, { prefer: "main" }).mode, "main-thread");
});

test("canvas host: buffer size mirrors the Rust CanvasDescriptor caps", () => {
  assert.deepEqual(bufferSize(640, 360, 1), { width: 640, height: 360 });
  assert.deepEqual(bufferSize(640, 360, 2), { width: 1280, height: 720 });
  assert.deepEqual(bufferSize(640, 360, 100), { width: 2560, height: 1440 });
  assert.deepEqual(bufferSize(10000, 10000, 4), { width: 7680, height: 4320 });
  const descriptor = canvasDescriptor({ width: 640, height: 360, offscreen: true });
  assert.deepEqual(workerInitMessage(descriptor, "webgpu"), {
    type: "init",
    canvas: descriptor,
    tier: "WebGpu",
  });
  assert.deepEqual(workerResizeMessage(800, 450), {
    type: "resize",
    width: 800,
    height: 450,
  });
});

test("canvas host: surface acquisition transfers or falls back honestly", () => {
  const offscreen = { width: 0, height: 0 };
  const canvas = { transferControlToOffscreen: () => offscreen };
  const got = acquireCanvasSurface(canvas, { mode: "worker-offscreen", reason: "ok" });
  assert.equal(got.surface, offscreen);
  assert.equal(got.offscreen, true);
  assert.equal(applyBufferSize(offscreen, { width: 640, height: 360 }), true);
  assert.equal(applyBufferSize(offscreen, { width: 640, height: 360 }), false);

  const broken = {
    transferControlToOffscreen: () => {
      throw new Error("already transferred");
    },
  };
  const fellBack = acquireCanvasSurface(broken, { mode: "worker-offscreen", reason: "ok" });
  assert.equal(fellBack.surface, broken);
  assert.equal(fellBack.mode, "main-thread");
  assert.match(fellBack.reason, /already transferred/);
});

const EDITOR_PROJECT = {
  format_version: 4,
  name: "editor-test",
  width: 640,
  height: 360,
  fps: 30,
  duration_frames: 60,
  objects: [
    {
      id: "hero",
      kind: "Cube",
      visible: true,
      transform: {
        position: { x: 0, y: 0.5, z: 0 },
        rotation_euler_deg: { x: 0, y: 0, z: 0 },
        scale: { x: 1, y: 1, z: 1 },
      },
      material: { base_color: { r: 0.8, g: 0.2, b: 0.1, a: 1 } },
    },
  ],
  scenes: [
    {
      id: "intro",
      name: "Intro",
      duration_frames: 30,
      objects: [{ id: "orb", kind: "Sphere", transform: { position: { x: 1, y: 1, z: 0 } } }],
      characters: [{ id: "fox" }],
    },
  ],
};

test("editor: scene tree paths cover single and multi-scene documents", () => {
  const tree = buildSceneTree(EDITOR_PROJECT);
  assert.equal(tree.length, 1);
  assert.equal(tree[0].kind, "scene");
  assert.deepEqual(
    tree[0].children.map((node) => node.path),
    ["scenes[0].objects[0]", "scenes[0].characters[0]"]
  );
  const single = buildSceneTree({ name: "x", objects: EDITOR_PROJECT.objects });
  assert.equal(single[0].children[0].path, "objects[0]");
  assert.equal(getNode(EDITOR_PROJECT, "scenes[0].objects[0]").id, "orb");
  assert.throws(() => getNode(EDITOR_PROJECT, "objects[9]"), /no node/);
  assert.throws(() => getNode(EDITOR_PROJECT, "../etc"), /unrecognized/);
});

test("editor: applyEdit is immutable and whitelisted", () => {
  const next = applyEdit(EDITOR_PROJECT, "objects[0]", "transform.position.x", 2.5);
  assert.equal(next.objects[0].transform.position.x, 2.5);
  assert.equal(EDITOR_PROJECT.objects[0].transform.position.x, 0);
  assert.equal(editableValues(next, "objects[0]")["transform.position.x"], 2.5);
  assert.throws(
    () => applyEdit(EDITOR_PROJECT, "objects[0]", "id", "hacked"),
    /not editable/
  );
  assert.throws(
    () => applyEdit(EDITOR_PROJECT, "objects[0]", "transform.position.x", NaN),
    /finite/
  );
  const hidden = applyEdit(EDITOR_PROJECT, "objects[0]", "visible", false);
  assert.equal(hidden.objects[0].visible, false);
});

test("editor: session edit reloads the runtime and re-renders the frame", async () => {
  const calls = [];
  const runtime = {
    loadProject: async (project) => {
      calls.push(["load", project.objects[0].transform.position.y]);
      return { name: project.name, duration_frames: 60, fps: 30 };
    },
    seek: async (frame) => {
      calls.push(["seek", frame]);
      return { frame };
    },
  };
  const session = createEditorSession({
    runtime,
    project: JSON.parse(JSON.stringify(EDITOR_PROJECT)),
    frame: 12,
  });
  await session.load();
  const values = session.select("objects[0]");
  assert.equal(values["transform.position.y"], 0.5);
  const after = await session.edit("transform.position.y", 1.25);
  assert.equal(after["transform.position.y"], 1.25);
  assert.deepEqual(calls, [
    ["load", 0.5],
    ["seek", 12],
    ["load", 1.25],
    ["seek", 12],
  ]);
});

test("wasm budget: invalid budgets and oversize modules are typed refusals", () => {
  assert.throws(() => resolveBudget({ maxStartupMs: 0 }), (e) => e.code === "WASM_BUDGET_INVALID");
  assert.throws(
    () => resolveBudget({ maxMemoryBytes: 1024 }),
    (e) => e.code === "WASM_BUDGET_INVALID"
  );
  const budget = resolveBudget({ maxModuleBytes: 16 });
  assert.throws(
    () => checkModuleBytes(RUN_MODULE, budget),
    (e) => e instanceof WasmBudgetError && e.code === "WASM_MODULE_TOO_LARGE"
  );
});

test("wasm budget: instantiate is timed and over-budget is a typed error", async () => {
  const ok = await instantiateWithBudget(RUN_MODULE, {});
  assert.equal(ok.instance.exports.run(41), 42);
  assert.ok(ok.startupMs >= 0);
  let tick = 0;
  const now = () => (tick += 5000);
  await assert.rejects(
    instantiateWithBudget(RUN_MODULE, { budget: { maxStartupMs: 100 }, now }),
    (e) => e.code === "WASM_STARTUP_BUDGET_EXCEEDED"
  );
});

test("wasm budget: memory maximum is enforced by the engine", async () => {
  const budget = resolveBudget({ maxMemoryBytes: 2 * 65536 });
  const memory = createLimitedMemory(budget, 1);
  const { instance } = await instantiateWithBudget(MEMORY_MODULE, {
    imports: { env: { memory } },
    budget,
  });
  assert.equal(instance.exports.pages(), 1);
  assert.equal(instance.exports.grow(1), 1);
  assert.equal(instance.exports.pages(), 2);
  // Past the maximum the engine refuses growth.
  assert.equal(instance.exports.grow(1), -1);
  assert.throws(
    () => guardAllocation(memory, 65536, budget),
    (e) => e.code === "WASM_MEMORY_LIMIT_EXCEEDED"
  );
});

test("wasm plugin: default format resolution and non-wasm refusal", () => {
  const resolved = resolvePluginManifest({ id: "acme.lint" });
  assert.equal(resolved.kind, "wasm");
  assert.deepEqual(resolved.entry, { type: "wasm", module: "plugin.wasm" });
  assert.throws(
    () => resolvePluginManifest({ kind: "native" }),
    (e) => e.code === "PLUGIN_NOT_WASM"
  );
});

test("wasm plugin: hand-built module executes through the host", async () => {
  const plugin = await loadWasmPlugin(RUN_MODULE, {
    manifest: { id: "acme.lint", name: "Lint" },
  });
  assert.equal(plugin.manifest.kind, "wasm");
  assert.equal(plugin.run(41), 42);
  assert.equal(plugin.run(-1), 0);
});

test("wasm plugin: imports are confined to granted capabilities", async () => {
  const granted = await loadWasmPlugin(LOG_MODULE, {
    manifest: { id: "acme.lint" },
    capabilities: ["log"],
  });
  assert.equal(granted.run(7), 7);
  assert.deepEqual(granted.logs, [7]);
  await assert.rejects(
    loadWasmPlugin(LOG_MODULE, { manifest: { id: "acme.lint" } }),
    (e) => e.code === "PLUGIN_INSTANTIATE_FAILED"
  );
  await assert.rejects(
    loadWasmPlugin(MEMORY_MODULE, { manifest: { id: "acme.lint" } }),
    (e) => e.code === "PLUGIN_MISSING_RUN_EXPORT"
  );
});
