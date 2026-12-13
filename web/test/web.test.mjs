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
