import { describe, expect, it } from "vitest";
import { EDITOR_PROFILES, cellForE, hashE } from "./writeECatalog";
import {
  ciGateSpec, compareGolden, evaluateCiGate, evaluateIntegration,
  goldenManifest, integrationScenario, judgePerf, nativeDecision,
  proofManifest, suggestTier, tierPlan, verifyProofManifest,
} from "./writeEProof";

describe("writeE proof D12/D22/D23/D25/D31/D35/D49", () => {
  it("D12 perf judge: model/unmeasured is undecidable, never pass", () => {
    for (const p of EDITOR_PROFILES) {
      expect(judgePerf(p.id, [1, 2], false).verdict).toBe("undecidable");
      expect(judgePerf(p.id, [], true).verdict).toBe("undecidable");
      expect(judgePerf(p.id, [1, 2, 3], true).verdict).toBe("pass");
      const slow = judgePerf(p.id, Array(20).fill(p.budgetMs * 3), true);
      expect(slow.verdict).toBe("fail");
      expect(slow.overBudget).toBe(20);
    }
  });

  it("D22 integration scenario path + evaluation", () => {
    for (const p of EDITOR_PROFILES) {
      const s = integrationScenario(p.id);
      expect(s.path).toContain(p.command);
      expect(s.requires.length).toBeGreaterThan(0);
      expect(evaluateIntegration(p.id, s.path.map(() => true)).pass).toBe(true);
      expect(evaluateIntegration(p.id, [true]).pass).toBe(false);
    }
  });

  it("D23 golden hash compare; image goldens need human verdict", () => {
    for (const p of EDITOR_PROFILES) {
      const state = { [p.fields[0]]: 1 };
      const g = goldenManifest(p.id, state);
      expect(compareGolden(g, state).match).toBe(true);
      expect(compareGolden(g, { [p.fields[0]]: 2 }).match).toBe(false);
      expect(goldenManifest(p.id, state, "image").humanVerdictRequired).toBe(true);
      expect(g.humanVerdictRequired).toBe(false);
    }
  });

  it("D25 CI gate spec blocks merge until all jobs green", () => {
    for (const p of EDITOR_PROFILES) {
      const spec = ciGateSpec(p.id);
      expect(spec.blocksMerge).toBe(true);
      const green: Record<string, boolean> = {};
      for (const j of spec.jobs) green[j] = true;
      expect(evaluateCiGate(p.id, green).pass).toBe(true);
      expect(evaluateCiGate(p.id, {}).pass).toBe(false);
    }
  });

  it("D31 native decision + D35 tiers with named losses", () => {
    for (const p of EDITOR_PROFILES) {
      expect(nativeDecision(p.id, { tauri: true, gpu: true, display: true }).host).toBe("tauri");
      expect(nativeDecision(p.id, { tauri: false, gpu: false, display: true }).host).toBe("browser");
      const headless = nativeDecision(p.id, { tauri: false, gpu: false, display: false });
      expect(headless.editable).toBe(false);
      expect(tierPlan(p.id, "preview").losses.length).toBeGreaterThan(0);
      expect(tierPlan(p.id, "final").losses).toEqual([]);
      expect(suggestTier(p.id, p.budgetMs)).toBe("final");
      expect(suggestTier(p.id, p.budgetMs * 10)).toBe("preview");
    }
  });

  it("D49 proof manifest chain verifies; tamper/dup detected; unsigned", () => {
    const entries = EDITOR_PROFILES.map((p) => ({
      cell: cellForE(p.id, "D49") ?? 0, ws: p.id, dim: "D49",
      evidenceHash: hashE(p.id),
    }));
    const m = proofManifest(entries);
    expect(m.signed).toBe(false);
    expect(verifyProofManifest(m)).toEqual([]);
    expect(verifyProofManifest({ ...m, chainHash: "deadbeef" })).not.toEqual([]);
    expect(verifyProofManifest(proofManifest([...entries, entries[0]]))).not.toEqual([]);
  });
});
