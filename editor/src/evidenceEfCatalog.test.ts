import { describe, expect, it } from "vitest";
import {
  EVIDENCE_DIMENSIONS,
  WORKSTREAM_EVIDENCE,
  cellFor,
  evidenceByDomain,
  evidenceCoverage,
  evidenceFor,
  expectedRangeStart,
  renderEvidenceMarkdown,
  validateEvidenceCatalog,
} from "./evidenceEfCatalog";

describe("E+F evidence catalog", () => {
  it("covers all 40 workstreams with no structural issues", () => {
    expect(WORKSTREAM_EVIDENCE).toHaveLength(40);
    expect(evidenceByDomain("E")).toHaveLength(20);
    expect(evidenceByDomain("F")).toHaveLength(20);
    expect(validateEvidenceCatalog()).toEqual([]);
  });

  it("evidences exactly the eight assigned dimensions", () => {
    expect(EVIDENCE_DIMENSIONS.map((d) => d.id)).toEqual([
      "D01",
      "D02",
      "D06",
      "D17",
      "D26",
      "D27",
      "D30",
      "D50",
    ]);
    expect(evidenceCoverage()).toEqual({
      workstreams: 40,
      dimensionsPerWorkstream: 8,
      evidenceCells: 320,
      firstCell: 6001,
      lastCell: 8000,
    });
  });

  it("maps workstream x dimension to plan cells", () => {
    expect(cellFor("E01", "D01")).toBe(6001);
    expect(cellFor("E01", "D06")).toBe(6006);
    expect(cellFor("E20", "D50")).toBe(7000);
    expect(cellFor("F01", "D01")).toBe(7001);
    expect(cellFor("F20", "D50")).toBe(8000);
    expect(cellFor("G01", "D01")).toBeUndefined();
    expect(expectedRangeStart("E21")).toBeUndefined();
    expect(expectedRangeStart("x01")).toBeUndefined();
  });

  it("every entry is concrete on all eight dimensions", () => {
    for (const entry of WORKSTREAM_EVIDENCE) {
      expect(entry.outcome.length, entry.id).toBeGreaterThan(20);
      expect(entry.nonGoal.length, entry.id).toBeGreaterThan(15);
      expect(entry.schema, entry.id).toMatch(/v1|v2/);
      expect(entry.invariants.length, entry.id).toBeGreaterThanOrEqual(2);
      expect(entry.surface.length, entry.id).toBeGreaterThan(20);
      expect(entry.a11y.length, entry.id).toBeGreaterThan(20);
      expect(entry.doc, entry.id).toMatch(/^docs\/[A-Z_]+\.md$/);
      expect(entry.tutorial.length, entry.id).toBeGreaterThanOrEqual(2);
      expect(entry.web.length, entry.id).toBeGreaterThan(20);
      expect(entry.ownerRole.length, entry.id).toBeGreaterThan(5);
      expect(entry.runbook.length, entry.id).toBeGreaterThan(20);
    }
  });

  it("spot-checks known workstreams", () => {
    expect(evidenceFor("E19")?.title).toBe("Plugin UI");
    expect(evidenceFor("E19")?.runbook).toContain("enabled boolean");
    expect(evidenceFor("F16")?.web).toContain("no device claim");
    expect(evidenceFor("F02")?.nonGoal).toContain("WebGPU pixel");
    expect(evidenceFor("E99")).toBeUndefined();
  });

  it("validation catches duplicates, gaps and thin entries", () => {
    const broken = WORKSTREAM_EVIDENCE.slice(1).map((e) => ({ ...e }));
    broken[0] = { ...broken[0], id: "E03", outcome: "x" };
    const issues = validateEvidenceCatalog(broken);
    expect(issues.some((i) => i.includes("expected 40"))).toBe(true);
    expect(issues.some((i) => i.includes("E01: missing"))).toBe(true);
    expect(issues.some((i) => i.includes("outcome"))).toBe(true);
  });

  it("renders one markdown section per workstream", () => {
    const md = renderEvidenceMarkdown();
    expect(md.match(/^### [EF]\d\d /gm)).toHaveLength(40);
    expect(md).toContain("### E01 Viewport (RM-6001..6050)");
    expect(md).toContain("### F20 Web deployment");
    expect(md).toContain("- D50 ownership/runbook:");
  });
});
