// Adoption Wave 2, Domain F D45: the shipped
// @rustmotion/web API surface executed per workstream.
// Each test pins one real exported name by executing it;
// names that exist only in the rm-web pack inventory
// (runtime.enterXr, runtime.streamPreview) are asserted
// absent from the shipped declarations, which is why
// F16/F18 D45 stay zero. Counting:
// docs/mega/adopt-f-wave2.md.
//
// Coordinator wiring: CI's web-wasm job runs an explicit
// `node --test` file list (no glob discovery), so this
// file must be added to that list in
// .github/workflows/ci.yml or it does not execute in CI.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import {
  ABI_VERSION,
  CACHE_VERSION,
  DEFAULT_CACHE_CAP_BYTES,
  RustMotionError,
  createRuntime,
  selectTierName,
  tierNameFromCode,
  decideFetch,
  cacheKey,
  planEviction,
  parseDeepLink,
  multiplyMat4,
  transformPoint,
  applyOrbit,
  workerSupported,
  workerSource,
} from "../src/rustmotion.js";
import {
  createPlayer,
  validateMessageOrigin,
  formatTime,
  embedCode,
} from "../src/player.js";

const SELF = "https://example.com";

test("F01 RM-7045 WASM core: ABI_VERSION pin", () => {
  assert.equal(ABI_VERSION, 2);
});

test("F02 RM-7095 WebGPU: tier selection prefers webgpu", () => {
  assert.equal(selectTierName(true, true), "webgpu");
  assert.equal(tierNameFromCode(1), "webgpu");
});

test("F03 RM-7145 WebGL2: fallback tier when no WebGPU", () => {
  assert.equal(selectTierName(false, true), "webgl2");
  assert.equal(tierNameFromCode(2), "webgl2");
  assert.equal(selectTierName(false, false), "canvas2d");
});

test("F04 RM-7195 JS/TS API: error type + createRuntime guard", async () => {
  const err = new RustMotionError("NO_CANVAS", "needs canvas");
  assert.ok(err instanceof Error);
  assert.equal(err.code, "NO_CANVAS");
  await assert.rejects(() => createRuntime({}), /canvas/i);
});

test("F05 RM-7245 Embed/player: embedCode escapes + defaults", () => {
  const html = embedCode({ src: "https://example.com/p.html?a=1&b=2", title: 'A "quoted" title' });
  assert.ok(html.startsWith("<iframe "));
  assert.ok(html.includes('width="960"'));
  assert.ok(html.includes("&quot;quoted&quot;"));
  assert.throws(() => embedCode({}), /src/);
});

test("F06 RM-7295 Browser editor: deep-link state parse", () => {
  assert.deepEqual(parseDeepLink("#frame=120&scene=intro"), { frame: 120, scene: "intro" });
  assert.deepEqual(parseDeepLink(""), { frame: null, scene: null });
  assert.deepEqual(parseDeepLink("#frame=-5"), { frame: null, scene: null });
});

test("F07 RM-7345 Asset delivery: fetch policy same-origin/allowlist", () => {
  assert.equal(decideFetch("https://example.com/a.ron", undefined, SELF).allowed, true);
  const blocked = decideFetch("https://cdn.other.com/a.ron", undefined, SELF);
  assert.equal(blocked.allowed, false);
  assert.equal(blocked.code, "FETCH_BLOCKED_ORIGIN");
  assert.equal(
    decideFetch("https://cdn.other.com/a.ron", { mode: "allowlist", origins: ["https://cdn.other.com"] }, SELF).allowed,
    true
  );
});

test("F08 RM-7395 Storage/caching: versioned keys + LRU eviction plan", () => {
  assert.equal(cacheKey("https://example.com/a.png"), CACHE_VERSION + ":https://example.com/a.png");
  const plan = planEviction(
    [
      { key: "new", size: 40, lastAccess: 300 },
      { key: "old", size: 40, lastAccess: 100 },
      { key: "mid", size: 40, lastAccess: 200 },
    ],
    120,
    40
  );
  assert.deepEqual(plan, { evict: ["old"], fits: true });
});

test("F09 RM-7445 Web workers: support probe + worker source", () => {
  assert.equal(workerSupported(null), false);
  const source = workerSource("https://example.com/rustmotion.js");
  assert.ok(source.includes("runWorker"));
  assert.ok(source.includes("https://example.com/rustmotion.js"));
});

test("F10 RM-7495 Mobile performance: shipped cache cap default", () => {
  // The bounded default a mobile embed inherits; budget
  // data, not a measured device claim.
  assert.equal(DEFAULT_CACHE_CAP_BYTES, 64 * 1024 * 1024);
});

test("F11 RM-7545 Web accessibility: caption/aria time format", () => {
  assert.equal(formatTime(0), "0:00");
  assert.equal(formatTime(65), "1:05");
  assert.equal(formatTime(3661), "1:01:01");
});

test("F12 RM-7595 Security/CSP: postMessage origin + scheme policy", () => {
  assert.equal(validateMessageOrigin(SELF, undefined, SELF), true);
  assert.equal(validateMessageOrigin("https://evil.com", undefined, SELF), false);
  assert.equal(validateMessageOrigin("null", ["*"], SELF), false);
  assert.equal(decideFetch("javascript:alert(1)", undefined, SELF).code, "FETCH_BLOCKED_SCHEME");
});

test("F14 RM-7695 Framework adapters: createPlayer export shape", () => {
  assert.equal(typeof createPlayer, "function");
});

test("F15 RM-7745 Real-time interaction: orbit/transform math", () => {
  const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  assert.deepEqual(transformPoint(identity, [1, 2, 3]), [1, 2, 3, 1]);
  assert.deepEqual(multiplyMat4(identity, identity), identity);
  assert.deepEqual(applyOrbit(identity, 0, 0), identity);
  const orbited = applyOrbit(identity, Math.PI / 2, 0);
  const p = transformPoint(orbited, [0, 0, 1]);
  assert.ok(Math.abs(p[0] - 1) < 1e-9, "orbit yaw x ~ 1, got " + p[0]);
});

test("F20 RM-7995 Deployment: cache version pin", () => {
  assert.equal(CACHE_VERSION, "rm-web-cache-v1");
});

test("F16/F18 D45 zero: enterXr/streamPreview not shipped surface", () => {
  const dts = readFileSync(new URL("../src/rustmotion.d.ts", import.meta.url), "utf8");
  assert.ok(!dts.includes("enterXr"), "enterXr must not be pinned as shipped API");
  assert.ok(!dts.includes("streamPreview"), "streamPreview must not be pinned as shipped API");
});
