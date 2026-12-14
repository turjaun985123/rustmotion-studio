import { describe, expect, it } from "vitest";
import { EDITOR_PROFILES } from "./writeECatalog";
import {
  acceptChunkReport, assetPipelinePlan, cachePlan, dccLossReport,
  dccMappings, relinkCandidate, retryChunk, roundTripPlan,
  shouldInvalidate, streamBatches, validateAssetRecords,
  verifyRoundTrip, workerPlan,
} from "./writeEExchange";

describe("writeE exchange D08/D32/D33/D42/D43", () => {
  it("D08 round-trip preserves or reports loss; bad format rejected", () => {
    for (const p of EDITOR_PROFILES) {
      for (const f of p.formats) {
        const plan = roundTripPlan(p.id, f);
        expect(plan.ok).toBe(true);
        expect(plan.preserved.length + plan.losses.length).toBe(p.fields.length);
      }
      expect(roundTripPlan(p.id, "bogus-format").ok).toBe(false);
      const state: Record<string, unknown> = {};
      for (const f of p.fields) state[f] = f;
      expect(verifyRoundTrip(p.id, p.formats[0], state, { ...state })).toEqual([]);
      const changed = { ...state, [p.fields[0]]: "changed" };
      if (roundTripPlan(p.id, p.formats[0]).preserved.includes(p.fields[0]))
        expect(verifyRoundTrip(p.id, p.formats[0], state, changed)).not.toEqual([]);
    }
  });

  it("D32 chunks cover range once; retry fences stale reports", () => {
    for (const p of EDITOR_PROFILES) {
      const plan = workerPlan(p.id, 100, 30);
      expect(plan.chunks).toHaveLength(4);
      expect(plan.chunks[3]).toMatchObject({ start: 90, end: 100 });
      const retried = retryChunk(plan, 0, 1);
      expect(retried).toMatchObject({ generation: 2 });
      if (!("error" in retried)) {
        expect(acceptChunkReport(retried, 1)).toBe(false);
        expect(acceptChunkReport(retried, 2)).toBe(true);
      }
      expect(retryChunk(plan, 0, 99)).toHaveProperty("error");
      expect(workerPlan(p.id, 0, 10).chunks).toEqual([]);
    }
  });

  it("D33 cache invalidation + bounded streaming", () => {
    for (const p of EDITOR_PROFILES) {
      const plan = cachePlan(p.id, 1);
      expect(shouldInvalidate(plan, `${p.slug}.applied`)).toBe(true);
      expect(shouldInvalidate(plan, "unrelated.event")).toBe(false);
      const batches = streamBatches(plan, Array.from({ length: 130 }, (_, i) => i));
      expect(batches.map((b) => b.length)).toEqual([64, 64, 2]);
    }
  });

  it("D42 DCC mapping covers every field with loss class", () => {
    for (const p of EDITOR_PROFILES) {
      expect(dccMappings(p.id)).toHaveLength(p.fields.length);
      for (const line of dccLossReport(p.id)) expect(line).toContain(p.dccFormat);
    }
  });

  it("D43 asset validation + deterministic relink", () => {
    for (const p of EDITOR_PROFILES) {
      const plan = assetPipelinePlan(p.id);
      expect(plan.identityRule).toContain(p.slug);
      const rec = { id: "a1", hash: "0123abcd", license: "CC0" };
      expect(validateAssetRecords(p.id, [rec])).toEqual([]);
      expect(validateAssetRecords(p.id, [rec, rec])).not.toEqual([]);
      expect(validateAssetRecords(p.id, [{ id: "a2", hash: "zz" }])).not.toEqual([]);
      expect(relinkCandidate({ id: "m", hash: "0123abcd", missing: true }, [rec]))
        .toEqual({ id: "a1" });
      expect(relinkCandidate({ id: "m", hash: "ffffffff" }, [rec])).toHaveProperty("error");
      expect(relinkCandidate({ id: "m", hash: "0123abcd" }, [rec, { ...rec, id: "a9" }]))
        .toHaveProperty("error");
    }
  });
});
