// Mega pack tests for web/src/pack-*.ts (Plan 3 domain F).
// Node >= 22.6 type-stripping imports the .ts sources directly;
// erasable syntax only in those files. CI currently runs only
// web/test/web.test.mjs explicitly — Phase B wires this file in.
import { test } from "node:test";
import assert from "node:assert/strict";

import {
  selectTier,
  initialQuality,
  workerPlan,
  newAdaptive,
  onFrame,
  strategyFor,
  pwaMissing,
  offlineMissing,
} from "../src/pack-capability.ts";
import {
  newPlayer,
  applyCommand,
  loaded,
  tick,
  keyAction,
  validateEmbed,
  streamPlan,
  planEviction,
} from "../src/pack-player.ts";
import {
  quatSlerp,
  predictPose,
  decideXrSession,
  stickWithDeadzone,
  buttonEdges,
  streamHealth,
  adaptBitrate,
  IDENTITY_QUAT,
} from "../src/pack-xr.ts";

const probe = {
  wasm: true,
  webgpuAdapter: true,
  webgl2Context: true,
  canvas2d: true,
  offscreenCanvas: false,
  webWorker: true,
  deviceMemoryGib: 8,
  hardwareConcurrency: 8,
  coarsePointer: false,
};

test("tier selection and fallback chain", () => {
  const d = selectTier(probe);
  assert.equal(d.tier, "webgpu");
  assert.deepEqual(d.fallbackChain, ["webgl2", "canvas2d"]);
  assert.equal(selectTier({ ...probe, wasm: false }).tier, "unsupported");
  assert.equal(initialQuality(probe, "webgpu"), "ultra");
  assert.equal(initialQuality({ ...probe, deviceMemoryGib: 1 }, "webgl2"), "low");
  assert.equal(workerPlan(probe).renderOffThread, false);
  assert.equal(workerPlan({ ...probe, offscreenCanvas: true }).renderOffThread, true);
});

test("adaptive quality downgrades fast, upgrades slowly", () => {
  const q = newAdaptive("high", 60);
  let change = { kind: "none" };
  for (let i = 0; i < 200 && change.kind === "none"; i++) change = onFrame(q, 40);
  assert.deepEqual(change, { kind: "downgraded", tier: "medium" });
  const calm = newAdaptive("low", 60);
  let upgradedAt = -1;
  for (let i = 0; i < 2000; i++) {
    if (onFrame(calm, 4).kind === "upgraded") {
      upgradedAt = i;
      break;
    }
  }
  assert.ok(upgradedAt >= 600);
});

test("offline strategies and PWA criteria", () => {
  assert.equal(strategyFor("auth"), "network-only");
  assert.equal(strategyFor("wasm-core"), "cache-first");
  assert.equal(strategyFor("scene-manifest"), "stale-while-revalidate");
  assert.equal(pwaMissing({ https: true }).length, 7);
  assert.deepEqual(offlineMissing(["a", "b"], ["a"]), ["b"]);
});

test("player lifecycle, loop, invalid transition", () => {
  const p = newPlayer();
  assert.equal(applyCommand(p, "play"), null);
  assert.equal(applyCommand(p, "load"), "loading");
  assert.equal(loaded(p, 60000), true);
  assert.equal(applyCommand(p, "play"), "playing");
  tick(p, 30000);
  assert.equal(p.positionMs, 30000);
  tick(p, 40000);
  assert.equal(p.state, "ended");
  assert.equal(keyAction(" "), "toggle-play");
  assert.equal(keyAction("x"), null);
});

test("embed validation gates", () => {
  const policy = {
    allowedOrigins: ["https://host.example"],
    expectedNonce: "nonce-123456",
    allowAutoplayCommand: false,
  };
  const msg = { protocolMajor: 1, nonce: "nonce-123456", command: "pause" };
  assert.equal(validateEmbed(policy, "https://host.example", msg).accept, true);
  assert.equal(validateEmbed(policy, "https://evil.example", msg).code, "EMBED_ORIGIN_DENIED");
  assert.equal(
    validateEmbed(policy, "https://host.example", { ...msg, command: "play" }).code,
    "EMBED_AUTOPLAY_DENIED",
  );
});

test("stream plan and cache eviction", () => {
  const plan = streamPlan(1000, 256, 0);
  assert.equal(plan.length, 4);
  assert.deepEqual(plan[3], { start: 768, endInclusive: 999 });
  assert.deepEqual(streamPlan(1000, 256, 1000), []);
  const entries = [
    { key: "a", bytes: 400, version: 1, lastUsedMs: 10, pinned: false },
    { key: "b", bytes: 400, version: 1, lastUsedMs: 2, pinned: false },
  ];
  const evict = planEviction(entries, 1000, "c", 400);
  assert.deepEqual(evict.evictKeys, ["b"]);
  assert.equal(evict.fits, true);
});

test("xr math, decision honesty, input", () => {
  const half = quatSlerp(IDENTITY_QUAT, { x: 0, y: Math.SQRT1_2, z: 0, w: Math.SQRT1_2 }, 0.5);
  const norm = Math.sqrt(half.x ** 2 + half.y ** 2 + half.z ** 2 + half.w ** 2);
  assert.ok(Math.abs(norm - 1) < 0.001);
  const pose = (x, atMs) => ({
    position: { x, y: 1.6, z: 0 },
    orientation: IDENTITY_QUAT,
    atMs,
    tracked: true,
  });
  assert.ok(Math.abs(predictPose(pose(0, 0), pose(0.1, 100), 50, 3).position.x - 0.15) < 0.001);
  const none = decideXrSession(
    {
      webxrPresent: false,
      immersiveVr: false,
      immersiveAr: false,
      localFloor: false,
      boundedFloor: false,
      handTracking: false,
    },
    false,
  );
  assert.equal(none.mode, null);
  assert.deepEqual(stickWithDeadzone([0.05, 0], 0.1), [0, 0]);
  assert.deepEqual(buttonEdges(0b001, 0b110), { pressed: 0b110, released: 0b001 });
});

test("stream health and bitrate adaptation", () => {
  assert.equal(streamHealth(500, 2000, 300, 0, 100), "healthy");
  assert.equal(streamHealth(500, 2000, 3000, 0, 100), "over-budget");
  assert.equal(adaptBitrate(4000, "over-budget", 500, 8000), 2000);
  assert.equal(adaptBitrate(7900, "healthy", 500, 8000), 8000);
});
