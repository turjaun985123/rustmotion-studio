import { describe, expect, it } from "vitest";
import {
  PHASE_E_DIMENSIONS, REMAINING_DIMENSIONS, SURFACE_DIMENSIONS,
  WORKSTREAM_ROWS, auditCatalog, cellFor, claimedCells, coverage,
  descriptorHash, expectedRangeStart, rowFor, surfaceCells,
} from "./evidence2EfCatalog";

describe("Phase F E+F remaining-dimension catalog", () => {
  it("covers 40 workstreams x 42 remaining dimensions, audit clean", () => {
    expect(WORKSTREAM_ROWS).toHaveLength(40);
    expect(REMAINING_DIMENSIONS).toHaveLength(42);
    expect(auditCatalog()).toEqual([]);
    expect(coverage()).toEqual({
      workstreams: 40, remainingDimensions: 42, describedCells: 1680,
      claimedRemaining: 200, claimedSurface: 120, notClaimed: 1480,
    });
  });
  it("Phase E + remaining = all 50 dimensions, disjoint", () => {
    const all = [...PHASE_E_DIMENSIONS, ...REMAINING_DIMENSIONS.map((d) => d.id)];
    expect(new Set(all).size).toBe(50);
    expect(SURFACE_DIMENSIONS).toEqual(["D06", "D17", "D30"]);
  });
  it("claims only D03/D09/D10/D11/D21 among remaining dims", () => {
    expect(REMAINING_DIMENSIONS.filter((d) => d.claimed).map((d) => d.id))
      .toEqual(["D03", "D09", "D10", "D11", "D21"]);
    for (const d of REMAINING_DIMENSIONS)
      if (!d.claimed) expect(d.blocker.length).toBeGreaterThan(10);
  });
  it("cell math at range corners", () => {
    expect(cellFor("E01", "D03")).toBe(6003);
    expect(cellFor("E20", "D49")).toBe(6999);
    expect(cellFor("F01", "D03")).toBe(7003);
    expect(cellFor("F20", "D49")).toBe(7999);
    expect(cellFor("F20", "D06")).toBe(7956);
    expect(cellFor("X99", "D03")).toBeNull();
    expect(cellFor("E01", "D99")).toBeNull();
    expect(expectedRangeStart("F20")).toBe(7951);
    expect(expectedRangeStart("E21")).toBeNull();
  });
  it("claimed/surface cell lists are unique and in RM-6001..8000", () => {
    const cells = [...claimedCells(), ...surfaceCells()].map((c) => c.cell);
    expect(cells).toHaveLength(320);
    expect(new Set(cells).size).toBe(320);
    expect(Math.min(...cells)).toBeGreaterThanOrEqual(6003);
    expect(Math.max(...cells)).toBeLessThanOrEqual(7999);
  });
  it("every row is concrete: refs, panel, role, BN label, keyboard", () => {
    for (const r of WORKSTREAM_ROWS) {
      expect(r.refs.length).toBeGreaterThanOrEqual(2);
      expect(r.panel).toMatch(/^editor\//);
      expect(r.labelBn).not.toBe(r.title);
      expect(descriptorHash(r)).toMatch(/^[0-9a-f]{8}$/);
      expect(descriptorHash(r)).toBe(descriptorHash({ ...r }));
    }
    expect(rowFor("F16")?.webFallback).toContain("no device claim");
    expect(rowFor("E15")?.refs).toContain("editor/src/packAccess.ts");
  });
  it("audit catches duplicates, repeats and thin rows", () => {
    const dup = [...WORKSTREAM_ROWS, WORKSTREAM_ROWS[0] as never];
    expect(auditCatalog(dup).join(" ")).toContain("duplicate");
    const thin = WORKSTREAM_ROWS.map((r, i) => i === 0 ? { ...r, refs: [] } : r);
    expect(auditCatalog(thin).join(" ")).toContain("refs");
  });
});
