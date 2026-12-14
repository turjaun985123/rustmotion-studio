import { describe, expect, it } from "vitest";
import { EDITOR_PROFILES } from "./writeECatalog";
import {
  acceptWrite, acceptanceScenario, concurrent, dominates,
  evaluateAcceptance, mergeVectors, replayJournal, runTutorial,
  semanticDiff, snapshotManifest, threeWayMerge, tutorialFor,
  undoJournal, verifyRecovery, verifyRestore, type JournalEntry,
} from "./writeERecovery";

describe("writeE recovery D18/D19/D27/D39/D40/D48", () => {
  it("D18 journal replay + undo restores exactly", () => {
    for (const p of EDITOR_PROFILES) {
      const f = p.fields[0];
      const entries: JournalEntry[] = [
        { seq: 1, ws: p.id, targetId: "t", patch: { [f]: "a" }, inverse: { [f]: null } },
        { seq: 2, ws: p.id, targetId: "t", patch: { [f]: "b" }, inverse: { [f]: "a" } },
      ];
      expect(replayJournal(p.id, entries, 1, { [f]: null })).toEqual({ [f]: "a" });
      const final = replayJournal(p.id, entries, 99, { [f]: null });
      expect(final).toEqual({ [f]: "b" });
      expect(undoJournal(p.id, entries, final)).toEqual({ [f]: null });
      expect(verifyRecovery(p.id, entries, { [f]: null }, final)).toEqual([]);
      expect(verifyRecovery(p.id, entries, { [f]: null }, { [f]: "x" })).not.toEqual([]);
    }
  });

  it("D19 diff + three-way merge conflicts only on true divergence", () => {
    for (const p of EDITOR_PROFILES) {
      const base: Record<string, unknown> = {};
      for (const f of p.fields) base[f] = 0;
      const ours = { ...base, [p.fields[0]]: 1 };
      const theirs = { ...base, [p.fields[1]]: 2 };
      expect(semanticDiff(p.id, base, ours)).toHaveLength(1);
      const clean = threeWayMerge(p.id, base, ours, theirs);
      expect(clean.conflicts).toEqual([]);
      expect(clean.merged[p.fields[0]]).toBe(1);
      expect(clean.merged[p.fields[1]]).toBe(2);
      const clash = threeWayMerge(p.id, base, ours, { ...base, [p.fields[0]]: 9 });
      expect(clash.conflicts).toEqual([p.fields[0]]);
    }
  });

  it("D27 tutorial steps in order; D48 acceptance criteria", () => {
    for (const p of EDITOR_PROFILES) {
      const t = tutorialFor(p.id);
      expect(runTutorial(p.id, []).next).toBe("open");
      expect(runTutorial(p.id, ["apply"]).issues).not.toEqual([]);
      expect(runTutorial(p.id, t.steps.map((s) => s.id)).done).toBe(true);
      const acc = acceptanceScenario(p.id);
      expect(evaluateAcceptance(p.id, acc.passCriteria.map(() => true)).pass).toBe(true);
      expect(evaluateAcceptance(p.id, [true, false, true, true]).pass).toBe(false);
    }
  });

  it("D39 snapshot manifest detects corruption/missing/extra", () => {
    for (const p of EDITOR_PROFILES) {
      const files = [{ name: "a.json", content: "{}" }, { name: "b.json", content: "[]" }];
      const m = snapshotManifest(p.id, 1, files);
      expect(verifyRestore(m, files)).toEqual([]);
      expect(verifyRestore(m, [{ name: "a.json", content: "x" }, files[1]])).not.toEqual([]);
      expect(verifyRestore(m, [files[0]])).not.toEqual([]);
      expect(verifyRestore(m, [...files, { name: "c", content: "" }])).not.toEqual([]);
    }
  });

  it("D40 version vectors: dominates/concurrent/stale/merge", () => {
    for (const p of EDITOR_PROFILES) {
      expect(dominates({ a: 2 }, { a: 1 })).toBe(true);
      expect(concurrent({ a: 2 }, { b: 1 })).toBe(true);
      expect(acceptWrite(p.id, { a: 1 }, { a: 2 }).accepted).toBe(true);
      expect(acceptWrite(p.id, { a: 2 }, { a: 1 }).accepted).toBe(false);
      expect(acceptWrite(p.id, { a: 1 }, { a: 1 }).reason).toContain("duplicate");
      expect(acceptWrite(p.id, { a: 2 }, { b: 1 }).reason).toContain("merge");
      expect(mergeVectors({ a: 2 }, { a: 1, b: 3 })).toEqual({ a: 2, b: 3 });
    }
  });
});
