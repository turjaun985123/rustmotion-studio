import { describe, expect, it } from "vitest";
import { WORKSTREAM_ROWS } from "./evidence2EfCatalog";
import { verifyProvenanceChain } from "./evidence3EfRemaining";
import {
  ENFORCED_DIMENSIONS,
  SurfaceGate,
  TELEMETRY_QUEUE_CAP,
  auditCdefEnforcement,
  claimedCdefCells,
  planCanonical,
  runEfTutorial,
} from "./proofCdefEnforce";

const tauri = {
  host: "tauri" as const,
  lang: "en",
  session: true,
  tier: "webgl2" as const,
};

describe("Phase H E+F real-surface enforcement", () => {
  it("audit: all 40 enforced in two hosts, 200 unique cells", () => {
    expect(auditCdefEnforcement()).toEqual([]);
    expect(ENFORCED_DIMENSIONS).toEqual([
      "D13",
      "D15",
      "D20",
      "D36",
      "D44",
    ]);
    const cells = claimedCdefCells();
    expect(cells).toHaveLength(200);
    expect(new Set(cells.map((c) => c.cell)).size).toBe(200);
    for (const dim of ENFORCED_DIMENSIONS)
      expect(cells.filter((c) => c.dim === dim)).toHaveLength(40);
  });

  it("plan canonical is the real per-workstream plan", () => {
    const e01 = planCanonical("E01", tauri);
    const f20 = planCanonical("F20", tauri);
    expect(e01?.canonical).toContain("Viewport");
    expect(e01?.canonical).toContain("packViewport");
    expect(f20?.canonical).toContain("Web deployment");
    expect(e01?.canonical).not.toBe(f20?.canonical);
    expect(planCanonical("Z99", tauri)).toBeNull();
  });

  it("over-budget denied without cache/telemetry side effects", () => {
    const gate = new SurfaceGate(true);
    const denied = gate.enforceSurface("E11", tauri, {
      actorRole: "test",
      extraStateBytes: 600 * 1024,
      durationMs: 10,
      rawRecord: {},
    });
    expect(denied.ok).toBe(false);
    if (!denied.ok)
      expect(denied.problems[0]).toContain("EF_H_BUDGET_EXCEEDED");
    expect(gate.cacheStats().entries).toBe(0);
    expect(gate.telemetryQueued()).toBe(0);
    expect(gate.deniedCount()).toBe(1);
    expect(gate.provenanceChain()).toHaveLength(1);
    expect(verifyProvenanceChain(gate.provenanceChain())).toEqual([]);
  });

  it("unknown workstream has no side effects", () => {
    const gate = new SurfaceGate(true);
    const denied = gate.enforceSurface("Z99", tauri, {
      actorRole: "t",
      extraStateBytes: 0,
      durationMs: 1,
      rawRecord: {},
    });
    expect(denied.ok).toBe(false);
    expect(gate.cacheStats().entries).toBe(0);
    expect(gate.provenanceChain()).toHaveLength(0);
    expect(gate.telemetryQueued()).toBe(0);
  });

  it("telemetry opt-in queue, flush retry, bound, opt-out", () => {
    const gate = new SurfaceGate(true);
    for (let i = 0; i < 3; i++)
      gate.enforceSurface("E01", tauri, {
        actorRole: "t",
        extraStateBytes: 0,
        durationMs: 5,
        rawRecord: {},
      });
    expect(gate.flushTelemetry(() => false)).toEqual({
      delivered: 0,
      retained: 3,
    });
    expect(gate.flushTelemetry(() => true)).toEqual({
      delivered: 3,
      retained: 0,
    });
    for (let i = 0; i < TELEMETRY_QUEUE_CAP + 5; i++)
      gate.enforceSurface("E01", tauri, {
        actorRole: "t",
        extraStateBytes: 0,
        durationMs: 5,
        rawRecord: {},
      });
    expect(gate.telemetryQueued()).toBe(TELEMETRY_QUEUE_CAP);
    expect(gate.telemetryDropped()).toBe(5);
    const quiet = new SurfaceGate(false);
    quiet.enforceSurface("E01", tauri, {
      actorRole: "t",
      extraStateBytes: 0,
      durationMs: 5,
      rawRecord: {},
    });
    expect(quiet.flushTelemetry(() => true).delivered).toBe(0);
  });

  it("redaction uses real values and drops secrets", () => {
    const gate = new SurfaceGate(false);
    const done = gate.enforceSurface("E09", tauri, {
      actorRole: "t",
      extraStateBytes: 0,
      durationMs: 5,
      rawRecord: {
        ws: "FORGED",
        code: "FORGED",
        cell: 1,
        scriptSource: "secret",
        path: "/home/x",
      },
    });
    expect(done.ok).toBe(true);
    if (done.ok) {
      expect(Object.values(done.value.exportRecord)).not.toContain(
        "FORGED",
      );
      expect(Object.values(done.value.exportRecord)).not.toContain(
        "secret",
      );
      expect(done.value.exportRecord.ws).toBe("E09");
    }
  });

  it("provenance tamper and reorder are detected", () => {
    const gate = new SurfaceGate(false);
    gate.enforceSurface("E01", tauri, {
      actorRole: "t",
      extraStateBytes: 0,
      durationMs: 5,
      rawRecord: {},
    });
    gate.enforceSurface("E02", tauri, {
      actorRole: "t",
      extraStateBytes: 0,
      durationMs: 5,
      rawRecord: {},
    });
    const chain = gate.provenanceChain();
    const tampered = chain.map((r, i) =>
      i === 0 ? { ...r, inputHash: "tampered" } : r,
    );
    expect(verifyProvenanceChain(tampered)).not.toEqual([]);
    const swapped = [chain[1], chain[0]] as typeof chain;
    expect(verifyProvenanceChain(swapped)).not.toEqual([]);
  });

  it("tutorial executed for all 40 workstreams", () => {
    for (const row of WORKSTREAM_ROWS) {
      const steps = runEfTutorial(row.id);
      expect(steps, row.id).toHaveLength(8);
      expect(
        steps.every((s) => s.ok),
        `${row.id}: ${JSON.stringify(steps)}`,
      ).toBe(true);
    }
    expect(() => runEfTutorial("Z99")).toThrow();
  });
});
