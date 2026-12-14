// Adoption Wave 4, Domain F: the shipped @rustmotion/web
// runtime/player helpers executed for the engine
// dimensions they genuinely serve. This is the JS leg of
// crates/rm-session/src/adopt_f_wave4.rs; counting and
// zeroed reasons are in docs/mega/adopt-f-wave4.md.
// D30 is prior-counted: the CI web-wasm job's headless
// Chrome proof over the exported bundle is supporting
// evidence here, never recounted. No XR/hardware claim.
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
  AssetCache,
  CACHE_VERSION,
  DEFAULT_CACHE_CAP_BYTES,
  RustMotionError,
  applyOrbit,
  bytesToBase64,
  cacheKey,
  decideFetch,
  multiplyMat4,
  parseDeepLink,
  planEviction,
  selectTierName,
  tierNameFromCode,
  transformPoint,
  workerSource,
  workerSupported,
} from "../src/rustmotion.js";
import {
  createPlayer,
  embedCode,
  formatTime,
  validateMessageOrigin,
} from "../src/player.js";

const SELF = "https://example.com";

test("F01 D08/D22 RM-7008/RM-7022 wasm core: base64 envelope round-trip", () => {
  // The ABI bridge encodes hash_bytes payloads as base64;
  // encode the shipped ABI descriptor and decode it back.
  const bytes = new TextEncoder().encode(
    JSON.stringify({ cmd: "capabilities", abi: ABI_VERSION })
  );
  const decoded = Buffer.from(bytesToBase64(bytes), "base64");
  assert.deepEqual(new Uint8Array(decoded), bytes);
  assert.equal(ABI_VERSION, 2);
});

test("F02/F03 D35 RM-7085/RM-7135 tier plans: selection ladder", () => {
  // Selection from probe flags only; no WebGPU/WebGL2
  // pixel claim (browser proof is prior-counted D30).
  assert.equal(selectTierName(true, true), "webgpu");
  assert.equal(selectTierName(false, true), "webgl2");
  assert.equal(selectTierName(false, false), "canvas2d");
  assert.equal(tierNameFromCode(1), "webgpu");
  assert.equal(tierNameFromCode(2), "webgl2");
  assert.equal(tierNameFromCode(0), "canvas2d");
});

test("F04 D14/D18 RM-7164/RM-7168 JS API: typed errors + deep-link state", () => {
  const err = new RustMotionError("NO_CANVAS", "needs canvas");
  assert.equal(err.code, "NO_CANVAS");
  const link = parseDeepLink("#frame=30&scene=main");
  assert.deepEqual(link, { frame: 30, scene: "main" });
  // Undo-shaped restore: clearing the hash restores nulls.
  assert.deepEqual(parseDeepLink(""), { frame: null, scene: null });
});

test("F05 D27/D48 RM-7227/RM-7248 embed player: embed code + time format", () => {
  const html = embedCode({ src: SELF + "/player.html", title: "Showcase" });
  assert.ok(html.includes('referrerpolicy="strict-origin-when-cross-origin"'));
  assert.equal(formatTime(65), "1:05");
  assert.throws(() => embedCode({}), /src/);
});

test("F07 D14/D33 RM-7314/RM-7333 asset delivery: fetch policy", () => {
  assert.equal(decideFetch(SELF + "/project.ron", undefined, SELF).allowed, true);
  assert.equal(
    decideFetch("https://cdn.other.com/a.ron", undefined, SELF).code,
    "FETCH_BLOCKED_ORIGIN"
  );
  assert.equal(decideFetch("javascript:alert(1)", undefined, SELF).allowed, false);
  assert.equal(
    decideFetch("data:text/plain,hi", undefined, SELF).allowed,
    true,
    "local data URLs are caller-supplied"
  );
});

test("F08 D33/D39 RM-7383/RM-7389 storage: AssetCache memory round-trip", async () => {
  const cache = new AssetCache({ capBytes: 1024, useIndexedDb: false });
  const bytes = new TextEncoder().encode("project-ron-bytes");
  assert.equal(await cache.put(SELF + "/project.ron", bytes, "abc"), true);
  const hit = await cache.get(SELF + "/project.ron");
  assert.deepEqual(new Uint8Array(hit.bytes), bytes);
  assert.equal(hit.sha256, "abc");
  assert.equal(await cache.get(SELF + "/missing.ron"), null);
  // Over-cap items are refused, never stored truncated.
  assert.equal(await cache.put(SELF + "/big.bin", new Uint8Array(2048)), false);
  await cache.clear();
  assert.equal(await cache.get(SELF + "/project.ron"), null);
  assert.equal(cacheKey(SELF + "/a.png"), CACHE_VERSION + ":" + SELF + "/a.png");
});

test("F08 D35 RM-7385 storage tiers: eviction plan under caps", () => {
  const entries = [
    { key: "old", size: 40, lastAccess: 100 },
    { key: "mid", size: 40, lastAccess: 200 },
    { key: "new", size: 40, lastAccess: 300 },
  ];
  assert.deepEqual(planEviction(entries, 120, 40), { evict: ["old"], fits: true });
  assert.deepEqual(planEviction(entries, 30, 40), {
    evict: ["old", "mid", "new"],
    fits: false,
  });
  assert.equal(DEFAULT_CACHE_CAP_BYTES, 64 * 1024 * 1024);
});

test("F09 D22 RM-7422 workers: support probe + worker source", () => {
  // Plan/probe only in Node: no worker dispatch is claimed.
  assert.equal(workerSupported(null), false);
  const source = workerSource(SELF + "/rustmotion.js");
  assert.ok(source.includes("runWorker"));
});

test("F11 D16 RM-7516 accessibility: caption time snapshot format", () => {
  assert.equal(formatTime(0), "0:00");
  assert.equal(formatTime(3661), "1:01:01");
});

test("F12 D14 RM-7564 security: postMessage origin policy", () => {
  assert.equal(validateMessageOrigin(SELF, undefined, SELF), true);
  assert.equal(validateMessageOrigin("https://evil.com", undefined, SELF), false);
  assert.equal(validateMessageOrigin("null", ["*"], SELF), false);
  assert.equal(validateMessageOrigin(SELF, ["*"], "https://other.com"), true);
});

test("F14 D22/D35 RM-7622/RM-7685 adapters: wrappers ship createPlayer+dispose", () => {
  for (const name of ["react.tsx", "Vue.vue", "Svelte.svelte"]) {
    const text = readFileSync(new URL("../examples/" + name, import.meta.url), "utf8");
    assert.ok(text.includes("createPlayer"), name + " createPlayer");
    assert.ok(text.includes("dispose"), name + " dispose on unmount");
  }
  assert.equal(typeof createPlayer, "function");
  const viewer = readFileSync(
    new URL("../examples/product-viewer.html", import.meta.url),
    "utf8"
  );
  assert.ok(viewer.includes('quality: "high"'), "example tier plan picks high");
});

test("F15 D18/D31 RM-7718/RM-7731 interaction: orbit edit + inverse", () => {
  const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  const orbited = applyOrbit(identity, Math.PI / 2, 0);
  const restored = applyOrbit(orbited, -Math.PI / 2, 0);
  const p = transformPoint(restored, [0, 0, 1]);
  assert.ok(Math.abs(p[0]) < 1e-9 && Math.abs(p[2] - 1) < 1e-9, "orbit inverse");
  assert.deepEqual(multiplyMat4(identity, identity), identity);
});

test("F20 D25/D33 RM-7975/RM-7933 deployment: cache version + examples", () => {
  assert.equal(CACHE_VERSION, "rm-web-cache-v1");
  const plain = readFileSync(new URL("../examples/plain.html", import.meta.url), "utf8");
  assert.ok(plain.includes("createRuntime"), "plain example uses shipped runtime");
  assert.ok(plain.includes("rm_web.wasm"), "example loads the wasm core");
});

test("F16/F18 zero: no XR/streaming surface in shipped declarations", () => {
  const dts = readFileSync(new URL("../src/rustmotion.d.ts", import.meta.url), "utf8");
  assert.ok(!dts.includes("enterXr"), "enterXr is not shipped API");
  assert.ok(!dts.includes("streamPreview"), "streamPreview is not shipped API");
  assert.ok(dts.includes("@deprecated Use getState() instead."), "D46: state() deprecation ships (Wave 8 wiring)");
});
