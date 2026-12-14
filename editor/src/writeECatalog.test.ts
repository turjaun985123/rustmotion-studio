import { describe, expect, it } from "vitest";
import {
  EDITOR_PROFILES, PRIOR_COUNTED_E, WRITE_E_DIMENSIONS,
  auditWriteECatalog, cellForE, hashE, schemaFor,
  stableJson, validateSchemaRecord, writeECells,
} from "./writeECatalog";

describe("writeE catalog (domain E remaining cells)", () => {
  it("accounting: 32 dims x 20 WS = 640 unique cells in RM-6001..7000", () => {
    expect(auditWriteECatalog()).toEqual([]);
    expect(WRITE_E_DIMENSIONS).toHaveLength(32);
    expect(PRIOR_COUNTED_E).toHaveLength(18);
    const cells = writeECells();
    expect(cells).toHaveLength(640);
    expect(new Set(cells.map((c) => c.cell)).size).toBe(640);
    expect(cellForE("E01", "D01")).toBe(6001);
    expect(cellForE("E01", "D02")).toBe(6002);
    expect(cellForE("E20", "D50")).toBe(7000);
    expect(cellForE("E21", "D01")).toBeNull();
    expect(cellForE("E01", "D51")).toBeNull();
    for (const d of WRITE_E_DIMENSIONS) {
      expect(d.proof.length).toBeGreaterThan(10);
      expect(d.stillOwed.length).toBeGreaterThan(10);
    }
  });

  it("D02 schema descriptor + validator for every workstream", () => {
    for (const p of EDITOR_PROFILES) {
      const s = schemaFor(p.id);
      expect(s.version).toBeGreaterThanOrEqual(1);
      expect(s.invariants.length).toBeGreaterThanOrEqual(2);
      const good: Record<string, unknown> = { schemaVersion: s.version };
      for (const f of s.fields) good[f] = null;
      expect(validateSchemaRecord(p.id, good)).toEqual([]);
      expect(validateSchemaRecord(p.id, {})).not.toEqual([]);
      expect(validateSchemaRecord(p.id, { ...good, bogus: 1 })).not.toEqual([]);
      expect(validateSchemaRecord(p.id, { ...good, schemaVersion: 99 })).not.toEqual([]);
    }
  });

  it("hash/stableJson are deterministic and order-insensitive", () => {
    expect(hashE("viewport")).toBe(hashE("viewport"));
    expect(hashE("a")).not.toBe(hashE("b"));
    expect(stableJson({ b: 1, a: [2] })).toBe(stableJson({ a: [2], b: 1 }));
  });
});
