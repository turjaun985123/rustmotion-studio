import { describe, expect, it } from "vitest";
import { EDITOR_PROFILES } from "./writeECatalog";
import {
  approvalGate, checkCapability, classifyCompat, contractFor,
  costVerdict, deprecationVerdict, instantiatePreset,
  ownershipFor, releaseGate, validateHook, validatePreset,
} from "./writeEGovern";

describe("writeE govern D14/D28/D37/D38/D41/D45/D46/D47/D50", () => {
  it("D14 deny-by-default, scoped grant, inspect free", () => {
    for (const p of EDITOR_PROFILES) {
      expect(checkCapability(p.id, [], true).allowed).toBe(false);
      expect(checkCapability(p.id, [], false).allowed).toBe(true);
      expect(checkCapability(p.id, [p.capability], true).allowed).toBe(true);
      expect(checkCapability(p.id, ["editor.other.write"], true).allowed).toBe(false);
    }
  });

  it("D28 preset instantiates all schema fields", () => {
    for (const p of EDITOR_PROFILES) {
      const inst = instantiatePreset(p.id);
      expect(validatePreset(p.id, inst)).toEqual([]);
      expect(validatePreset(p.id, { ...inst, preset: "nope" })).not.toEqual([]);
    }
  });

  it("D37/D38 cost tiers and approval reasons", () => {
    for (const p of EDITOR_PROFILES) {
      expect(costVerdict(p.id, 0, 1).verdict).toBe("within-budget");
      expect(costVerdict(p.id, 100000, 100).verdict).toBe("over-cap");
      const mid = costVerdict(p.id, p.budgetMs * 2, 10);
      expect(mid.verdict).toBe("needs-approval");
      expect(approvalGate(p.id, { destructive: false, expensive: false, external: false, approved: false }).allowed).toBe(true);
      expect(approvalGate(p.id, { destructive: true, expensive: false, external: false, approved: false }).allowed).toBe(false);
      expect(approvalGate(p.id, { destructive: true, expensive: true, external: true, approved: true }).allowed).toBe(true);
    }
  });

  it("D41 hook boundary + D45 compat classification", () => {
    for (const p of EDITOR_PROFILES) {
      expect(validateHook(p.id, { ws: p.id, hookId: "my-hook", apiVersion: 1, capabilities: [p.capability] })).toEqual([]);
      expect(validateHook(p.id, { ws: p.id, hookId: "Bad Hook", apiVersion: 2, capabilities: ["fs.write"] })).not.toEqual([]);
      expect(contractFor(p.id).commands).toEqual([p.inspectCommand, p.command]);
    }
    expect(classifyCompat([{ kind: "added-field", name: "x" }]).majorBumpRequired).toBe(false);
    expect(classifyCompat([{ kind: "removed-field", name: "x" }]).majorBumpRequired).toBe(true);
  });

  it("D46 deprecation window, D47 release gate, D50 ownership", () => {
    for (const p of EDITOR_PROFILES) {
      expect(deprecationVerdict(p.id, "old", { deprecatedIn: 2, currentMajor: 1 }).state).toBe("active");
      expect(deprecationVerdict(p.id, "old", { deprecatedIn: 2, currentMajor: 2 }).state).toBe("deprecated");
      expect(deprecationVerdict(p.id, "old", { deprecatedIn: 2, currentMajor: 3 }).state).toBe("removable");
      expect(deprecationVerdict(p.id, "old", { deprecatedIn: 2, currentMajor: 3, removedIn: 3 }).state).toBe("removed");
      const all = { testsGreen: true, securityReviewed: true, docsUpdated: true, migrationChecked: true, rollbackReady: true };
      expect(releaseGate(p.id, all).pass).toBe(true);
      expect(releaseGate(p.id, { ...all, rollbackReady: false }).missing).toContain("rollback evidence");
      const own = ownershipFor(p.id);
      expect(own.ownerPerson).toBeNull(); // named person is human's call
      expect(own.runbook).toContain("docs/");
      expect(own.escalation).toContain(p.ownerRole);
    }
  });
});
