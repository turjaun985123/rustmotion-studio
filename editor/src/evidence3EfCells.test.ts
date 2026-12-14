import { describe, expect, it } from "vitest";
import { WORKSTREAM_ROWS } from "./evidence2EfCatalog";
import {
  CELL_GRADE_DIMENSIONS,
  allCellEvidence,
  auditCellEvidence,
  cellEvidenceFor,
  matrixEnvs,
  promotionMath,
  tierMatrix,
} from "./evidence3EfCells";

describe("Phase G D06/D17/D30 cell-grade evidence", () => {
  it("120 records, 40 per dimension, unique cells, audit clean", () => {
    const records = allCellEvidence();
    expect(records).toHaveLength(120);
    for (const dim of CELL_GRADE_DIMENSIONS)
      expect(records.filter((r) => r.dim === dim)).toHaveLength(40);
    expect(new Set(records.map((r) => r.cell)).size).toBe(120);
    expect(auditCellEvidence(records)).toEqual([]);
  });

  it("cell math at corners and unknown workstream", () => {
    expect(cellEvidenceFor("E01", "D06")?.cell).toBe(6006);
    expect(cellEvidenceFor("E01", "D17")?.cell).toBe(6017);
    expect(cellEvidenceFor("F20", "D30")?.cell).toBe(7980);
    expect(cellEvidenceFor("X99", "D06")).toBeNull();
  });

  it("env matrix is 48 and counts match the resolver rules", () => {
    expect(matrixEnvs()).toHaveLength(48);
    const e01 = tierMatrix("E01");
    expect([e01.panel, e01.readonly, e01.blocked]).toEqual([22, 24, 2]);
    expect(e01.tauriPanel).toBe(16);
    const e10 = tierMatrix("E10");
    expect([e10.panel, e10.readonly, e10.blocked]).toEqual([40, 0, 8]);
    const f06 = tierMatrix("F06");
    expect([f06.panel, f06.readonly, f06.blocked]).toEqual([20, 26, 2]);
    const f16 = tierMatrix("F16");
    expect([f16.panel, f16.readonly, f16.blocked]).toEqual([24, 4, 20]);
    expect(f16.codes).toContain("EF2_XR_UNSUPPORTED");
    for (const row of WORKSTREAM_ROWS) {
      const m = tierMatrix(row.id);
      expect(m.panel + m.readonly + m.blocked).toBe(48);
      expect(m.tauriPanel).toBe(16);
    }
  });

  it("D06/D17/D30 proof is separated, not re-labelled text", () => {
    for (const row of WORKSTREAM_ROWS) {
      const proofs = CELL_GRADE_DIMENSIONS.map(
        (dim) => cellEvidenceFor(row.id, dim)?.proof.join("|"),
      );
      expect(new Set(proofs).size).toBe(3);
    }
    const d17 = cellEvidenceFor("E04", "D17");
    expect(d17?.proof.join(" ")).toContain("টাইমলাইন");
    expect(d17?.proof.join(" ")).toContain("ar=rtl");
    expect(d17?.proof.join(" ")).toContain("reduced=0");
    const d30 = cellEvidenceFor("F16", "D30");
    expect(d30?.proof.join(" ")).toContain("no device claim");
  });

  it("promotion replaces the 40 joint instances (net +80)", () => {
    const math = promotionMath();
    expect(math.priorJointInstances).toBe(40);
    expect(math.cellGradeCells).toBe(120);
    expect(math.netNewIfPromoted).toBe(80);
    expect(math.doubleCountGuard).toContain("net gain is +80");
  });

  it("audit catches tampered proof and missing records", () => {
    const records = allCellEvidence();
    const tampered = records.map((r, i) =>
      i === 0 ? { ...r, proof: [...r.proof, "extra"] } : r,
    );
    expect(auditCellEvidence(tampered).join(" ")).toContain("hash mismatch");
    expect(auditCellEvidence(records.slice(1)).join(" ")).toContain(
      "expected 120",
    );
  });
});
