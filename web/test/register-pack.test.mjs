// Phase C registration mirror tests: TS catalog + typed
// request builders for the 25 pack_* bridge commands
// (web/src/register-pack-*.ts, Rust side in
// crates/rm-web/src/register_pack_*.rs). Node type-stripping
// imports the .ts sources directly, like pack-web.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";

import {
  PACK_COMMANDS,
  RUNTIME_COMMANDS,
  asPackResponse,
  buildPackRequest,
  isPackCommand,
  isPackError,
  lookupPackCommand,
  validatePackCommands,
} from "../src/register-pack-commands.ts";
import {
  avSyncRequest,
  captionAtRequest,
  contrastRequest,
  keyActionRequest,
  offlineMissingRequest,
  playerTransitionRequest,
  pwaMissingRequest,
  selectTierRequest,
} from "../src/register-pack-player.ts";

test("catalog is complete and self-consistent", () => {
  assert.equal(PACK_COMMANDS.length, 25);
  assert.deepEqual(validatePackCommands(), []);
  for (const entry of PACK_COMMANDS) {
    assert.ok(entry.name.startsWith("pack_"), entry.name);
    assert.equal(entry.mutating, false, entry.name);
    assert.ok(!RUNTIME_COMMANDS.includes(entry.name), entry.name);
    assert.equal(lookupPackCommand(entry.name), entry);
    assert.ok(isPackCommand(entry.name));
  }
  assert.equal(lookupPackCommand("evaluate"), null);
  assert.equal(isPackCommand("evaluate"), false);
});

test("buildPackRequest validates command and fields", () => {
  assert.deepEqual(buildPackRequest("pack_public_api"), {
    cmd: "pack_public_api",
  });
  assert.deepEqual(
    buildPackRequest("pack_select_tier", { wasm: true, webgl2_context: true }),
    { cmd: "pack_select_tier", wasm: true, webgl2_context: true },
  );
  assert.throws(() => buildPackRequest("pack_nope"), /unknown pack command/);
  assert.throws(
    () => buildPackRequest("pack_public_api", { bogus: 1 }),
    /has no field 'bogus'/,
  );
});

test("typed player builders produce bridge requests", () => {
  assert.equal(
    playerTransitionRequest("ready", "play", 0, 1000).cmd,
    "pack_player_transition",
  );
  assert.equal(
    captionAtRequest(
      [{ start_ms: 0, end_ms: 1000, text: "hi", lang: "en" }],
      500,
    ).cmd,
    "pack_caption_at",
  );
  assert.equal(avSyncRequest(1000, 990).cmd, "pack_av_sync");
  assert.equal(keyActionRequest(" ").cmd, "pack_key_action");
  assert.equal(contrastRequest([0, 0, 0], [255, 255, 255]).cmd, "pack_contrast");
  assert.equal(
    selectTierRequest({
      wasm: true,
      webgpu_adapter: false,
      webgl2_context: true,
      canvas2d: true,
    }).cmd,
    "pack_select_tier",
  );
  assert.equal(
    pwaMissingRequest({
      https: true,
      has_manifest: true,
      has_name: true,
      has_start_url: true,
      has_display_standalone: true,
      has_icon_192: true,
      has_icon_512: true,
      has_service_worker: false,
    }).cmd,
    "pack_pwa_missing",
  );
  assert.equal(
    offlineMissingRequest(["a.wasm"], []).cmd,
    "pack_offline_missing",
  );
});

test("response narrowing", () => {
  const ok = asPackResponse({ ok: true, tier: "webgl2" });
  assert.ok(ok && !isPackError(ok));
  const err = asPackResponse({
    ok: false,
    error: { code: "invalid_tier", message: "bad tier" },
  });
  assert.ok(err && isPackError(err));
  assert.equal(asPackResponse(null), null);
  assert.equal(asPackResponse({ ok: false }), null);
  assert.equal(asPackResponse("nope"), null);
});
