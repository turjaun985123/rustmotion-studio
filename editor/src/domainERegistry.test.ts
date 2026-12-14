import { describe, expect, it } from "vitest";
import {
  D02_CATALOG_ONLY_E,
  auditDomainEPartition,
  tierTemplateShapes,
} from "./domainERegistry";
import { cellForE } from "./writeECatalog";

describe("domain E partition", () => {
  it("240 prior-full + 100 h-cdef + 20 D16 + 640 w-e = 1000", () => {
    expect(auditDomainEPartition()).toEqual([]);
  });
  it("D02 catalog-only reconstruction is 6 E workstreams", () => {
    expect(D02_CATALOG_ONLY_E).toHaveLength(6);
    expect(cellForE("E04", "D02")).toBe(6152);
  });
  it("w-e D35 tiers are one template shape, not 20 plans", () => {
    expect(tierTemplateShapes()).toBe(1);
  });
});
