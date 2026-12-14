import { describe, expect, it } from "vitest";
import { WORKSTREAM_ROWS, cellFor } from "./evidence2EfCatalog";
import { resolveWorkspace } from "./evidence2EfSurface";
import {
  BoundedCache,
  CLAIMED_G_DIMENSIONS,
  PROFILES,
  UNCOUNTED_DIMENSIONS,
  auditRemaining,
  budgetAdmission,
  chainProvenance,
  claimedGCells,
  lowResourcePlan,
  migrateEvidenceV2toV3,
  privacyPlan,
  propertySweep,
  redactRecord,
  statusSnapshot,
  telemetryEvent,
  verifyProvenanceChain,
} from "./evidence3EfRemaining";

describe("Phase G E+F remaining-dimension tranche", () => {
  it("dimension accounting is 50 unique; claimed 320 unique cells", () => {
    expect(auditRemaining()).toEqual([]);
    expect(CLAIMED_G_DIMENSIONS.map((d) => d.id)).toEqual([
      "D13", "D15", "D16", "D20", "D24", "D34", "D36", "D44",
    ]);
    expect(UNCOUNTED_DIMENSIONS).toHaveLength(31);
    for (const d of UNCOUNTED_DIMENSIONS)
      expect(d.blocker.length).toBeGreaterThan(16);
    const cells = claimedGCells();
    expect(cells).toHaveLength(320);
    expect(new Set(cells.map((c) => c.cell)).size).toBe(320);
    expect(PROFILES).toHaveLength(40);
  });

  it("D13 bounded cache evicts LRU and rejects oversize", () => {
    const cache = new BoundedCache<string>(2, 100);
    expect(cache.put("a", "A", 40)).toBe(true);
    expect(cache.put("b", "B", 40)).toBe(true);
    expect(cache.get("a")).toBe("A");
    expect(cache.put("c", "C", 40)).toBe(true);
    expect(cache.get("b")).toBeUndefined();
    expect(cache.stats()).toEqual({
      entries: 2, bytes: 80, evictions: 1, rejections: 0,
    });
    expect(cache.put("huge", "H", 101)).toBe(false);
    expect(cache.stats().rejections).toBe(1);
    expect(budgetAdmission("E11", 512 * 1024).admitted).toBe(true);
    expect(budgetAdmission("E11", 512 * 1024 + 1).admitted).toBe(false);
    expect(budgetAdmission("X99", 1).admitted).toBe(false);
  });

  it("D15 provenance chain verifies and detects tamper/reorder", () => {
    const chain = chainProvenance(
      WORKSTREAM_ROWS.slice(0, 4).map((row) => ({
        ws: row.id,
        dim: "D15",
        actorRole: "editor-surface",
        inputHash: "abcd1234",
        refs: row.refs,
      })),
    );
    expect(verifyProvenanceChain(chain)).toEqual([]);
    const tampered = chain.map((r, i) =>
      i === 1 ? { ...r, actorRole: "someone-else" } : r,
    );
    expect(verifyProvenanceChain(tampered).join(" ")).toContain("tampered");
    const reordered = [chain[1], chain[0], chain[2], chain[3]] as typeof chain;
    expect(verifyProvenanceChain(reordered).length).toBeGreaterThan(0);
  });

  it("D16 status snapshot counts mounts, codes and domains", () => {
    const plans = resolveWorkspace(
      WORKSTREAM_ROWS.map((r) => r.id),
      { host: "browser", lang: "en" },
    );
    const snap = statusSnapshot(plans);
    expect(snap.total).toBe(40);
    expect(snap.byDomain).toEqual({ E: 20, F: 20 });
    expect(snap.blockedWorkstreams).toEqual(["F16"]);
    expect(snap.byCode["EF2_NO_SESSION"]).toBeGreaterThan(0);
    expect(
      (snap.byMount["panel"] ?? 0) +
        (snap.byMount["readonly"] ?? 0) +
        (snap.byMount["blocked"] ?? 0),
    ).toBe(40);
  });

  it("D20 migration preserves identity for all 40, rejects bad input", () => {
    for (const row of WORKSTREAM_ROWS) {
      const cell = cellFor(row.id, "D20") as number;
      const migrated = migrateEvidenceV2toV3({
        version: 2, ws: row.id, dim: "D20", cell,
      });
      expect(migrated.ok).toBe(true);
      if (migrated.ok) {
        expect(migrated.value.cell).toBe(cell);
        expect(migrated.value.proofKind).toBe("logic-proof");
      }
    }
    const surface = migrateEvidenceV2toV3({
      version: 2, ws: "E01", dim: "D06", cell: 6006,
    });
    expect(surface.ok && surface.value.proofKind).toBe("cell-grade");
    expect(
      migrateEvidenceV2toV3({ version: 2, ws: "E01", dim: "D20", cell: 9999 }).ok,
    ).toBe(false);
    expect(
      migrateEvidenceV2toV3({
        version: 9 as never, ws: "E01", dim: "D20", cell: 6020,
      }).ok,
    ).toBe(false);
  });

  it("D24 seeded property sweep: invariants hold, coverage counted", () => {
    const sweep = propertySweep(20261214, 4000);
    expect(sweep.failures).toEqual([]);
    expect(sweep.cases).toBe(4000);
    expect(sweep.minCoverage).toBeGreaterThan(0);
    expect(Object.keys(sweep.coverage)).toHaveLength(40);
    expect(propertySweep(20261214, 4000)).toEqual(sweep);
    expect(propertySweep(7, 2000).failures).toEqual([]);
  });

  it("D34 low-resource plan names its losses per workstream", () => {
    expect(lowResourcePlan("E01", { tier: "webgl2" }).mode).toBe("full");
    const reduced = lowResourcePlan("F10", {
      tier: "canvas2d", batteryLow: true, memoryPressure: true,
    });
    expect(reduced.mode).toBe("reduced");
    expect(reduced.losses.join(" ")).toContain("thermal/battery");
    expect(reduced.losses.join(" ")).toContain("2048 KiB");
    expect(reduced.fallback).toContain("ceilings");
    expect(lowResourcePlan("F16", { tier: "none" }).mode).toBe("fallback-only");
    expect(lowResourcePlan("X99", { tier: "none" }).fallback).toContain("E01");
  });

  it("D36 telemetry exists only with opt-in and carries no content", () => {
    expect(
      telemetryEvent("E01", { optIn: false, durationMs: 5, outcome: "ok" }),
    ).toBeNull();
    const event = telemetryEvent("E01", {
      optIn: true, durationMs: 250, outcome: "scene title leak",
    });
    expect(event).toEqual({
      event: "viewport-frame",
      ws: "E01",
      durationBucket: "lt1s",
      outcome: "error",
    });
    expect(telemetryEvent("X99", { optIn: true, durationMs: 1, outcome: "ok" }))
      .toBeNull();
  });

  it("D44 privacy plan and allowlist redaction", () => {
    expect(privacyPlan("E15")?.privacyClass).toBe("none");
    expect(privacyPlan("E15")?.retentionDays).toBe(0);
    expect(privacyPlan("E17")?.privacyClass).toBe("user-content");
    expect(
      redactRecord("E17", {
        ws: "E17", count: 3, comment: "secret text", path: "/home/user/x",
      }),
    ).toEqual({ ws: "E17", count: 3 });
    expect(redactRecord("X99", { ws: "X99" })).toEqual({});
    for (const profile of PROFILES) {
      const plan = privacyPlan(profile.ws);
      expect(plan?.retentionDays).toBe(profile.retentionDays);
    }
  });
});
