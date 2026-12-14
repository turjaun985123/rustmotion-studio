// Domain F fix phase: node tests for web/src/write-f-*.ts.
// Node type-stripping imports the .ts mirrors directly
// (erasable syntax only). These tests prove the pure logic
// executes; they claim no browser/GPU/XR host proof and no
// cell counting (docs/mega/fix-f-audit.md adjudicates).
import { test } from "node:test";
import assert from "node:assert/strict";

import {
  COUNTED_DIMS,
  REMAINING_DIMS,
  auditCatalog,
  cellId,
  redactRecord,
  remainingCells,
} from "../src/write-f-cells.ts";
import { abiCompatibility, deviceLostDecision } from "../src/write-f-core.ts";
import { signedUrlState } from "../src/write-f-player.ts";
import { originAllowed } from "../src/write-f-runtime.ts";
import { boundaryState } from "../src/write-f-interact.ts";
import { deploymentCacheHeader } from "../src/write-f-media.ts";

test("catalog partition: 12 prior + 38 written = 50 dims, 760 cells", () => {
  assert.deepEqual(auditCatalog(), []);
  assert.equal(COUNTED_DIMS.length, 12);
  assert.equal(REMAINING_DIMS.length, 38);
  // h-cdef F slice sits inside the written set, not on top.
  for (const dim of ["D13", "D15", "D20", "D36", "D44"])
    assert.ok(REMAINING_DIMS.includes(dim), dim);
  // D30/D34 prior-counted in Phase G: never in the written set.
  for (const dim of ["D30", "D34"])
    assert.ok(!REMAINING_DIMS.includes(dim), dim);
  const cells = remainingCells();
  assert.equal(cells.length, 760);
  assert.equal(new Set(cells.map((c) => c.cell)).size, 760);
  assert.equal(cellId("F01", "D13"), 7013);
  assert.equal(cellId("F20", "D44"), 7994);
  assert.equal(cellId("F20", "D51"), null);
});

test("redaction drops by name, never by value", () => {
  const { kept, dropped } = redactRecord(
    { event: "tier-select", scene_title: "secret project" },
    ["event", "tier"],
  );
  assert.deepEqual(kept, { event: "tier-select" });
  assert.deepEqual(dropped, ["scene_title"]);
});

test("core/player/runtime/interact/media mirrors execute", () => {
  assert.equal(abiCompatibility(2, 2), "wf_abi_exact");
  assert.equal(abiCompatibility(2, 5), "wf_abi_incompatible");
  assert.equal(deviceLostDecision(0, true), "recreate:1");
  assert.equal(deviceLostDecision(2, true), "fallback_webgl2");
  assert.equal(signedUrlState(10_000, 1_000, 0), "usable");
  assert.equal(signedUrlState(1_000, 2_000, 0), "expired_resign");
  assert.equal(originAllowed("https://app.example.com", ["https://*.example.com"]), true);
  assert.equal(originAllowed("https://evil.example.org", ["https://*.example.com"]), false);
  assert.equal(boundaryState(-0.1), "outside_pause");
  assert.equal(boundaryState(1), "inside");
  assert.equal(deploymentCacheHeader("/sw.js", true), "no-cache");
  assert.match(deploymentCacheHeader("/app.abc123.js", true), /immutable/);
});
