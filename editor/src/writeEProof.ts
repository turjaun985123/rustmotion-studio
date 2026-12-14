// Write-all domain E: D12 performance budget, D22 integration
// tests, D23 golden fixtures, D25 CI gate, D31 native runtime,
// D35 quality tiers, D49 proof artifact, for E01..E20.
// Pure judges/specs over injected evidence; measured numbers,
// produced goldens, CI green and real-display verdicts stay
// owed and are labelled as such. Code-exists, unverified.

import { hashE, requireProfile, stableJson } from "./writeECatalog";

// ---- D12: performance budget judge ----

export interface PerfVerdict {
  ws: string; budgetMs: number; sampleCount: number;
  p95Ms: number | null; overBudget: number;
  verdict: "pass" | "fail" | "undecidable";
  measured: boolean; // false = model only, never claimed measured
}

export function judgePerf(
  ws: string, samplesMs: readonly number[], measured: boolean,
): PerfVerdict {
  const p = requireProfile(ws);
  if (samplesMs.length === 0 || !measured)
    return { ws: p.id, budgetMs: p.budgetMs, sampleCount: samplesMs.length, p95Ms: null, overBudget: 0, verdict: "undecidable", measured: false };
  const sorted = [...samplesMs].sort((a, b) => a - b);
  const p95 = sorted[Math.min(sorted.length - 1, Math.floor(0.95 * sorted.length))];
  return {
    ws: p.id, budgetMs: p.budgetMs, sampleCount: sorted.length,
    p95Ms: p95, overBudget: sorted.filter((s) => s > p.budgetMs).length,
    verdict: p95 <= p.budgetMs ? "pass" : "fail", measured: true,
  };
}

// ---- D22: integration test scenario ----

export interface IntegrationScenario {
  ws: string; name: string; path: string[];
  requires: string[]; // real-path prerequisites, honestly named
}

export function integrationScenario(ws: string): IntegrationScenario {
  const p = requireProfile(ws);
  return {
    ws: p.id, name: `${p.slug}-session-roundtrip`,
    path: ["open session", p.inspectCommand, p.command, "undo", p.inspectCommand],
    requires: ["live rm-session", "editor host (Tauri or browser)", "demo project fixture"],
  };
}

export function evaluateIntegration(
  ws: string, stepResults: readonly boolean[],
): { pass: boolean; failedSteps: string[] } {
  const s = integrationScenario(ws);
  const failedSteps = s.path.filter((_, i) => stepResults[i] !== true);
  return { pass: failedSteps.length === 0, failedSteps };
}

// ---- D23: golden fixtures ----

export interface GoldenManifest {
  ws: string; fixture: string; hash: string; kind: "state" | "image";
  humanVerdictRequired: boolean;
}

export function goldenManifest(
  ws: string, state: Record<string, unknown>, kind: "state" | "image" = "state",
): GoldenManifest {
  const p = requireProfile(ws);
  return {
    ws: p.id, fixture: `${p.slug}-golden-v1`,
    hash: hashE(stableJson(state)), kind,
    humanVerdictRequired: kind === "image",
  };
}

export function compareGolden(
  golden: GoldenManifest, state: Record<string, unknown>,
): { match: boolean; detail: string } {
  const h = hashE(stableJson(state));
  return h === golden.hash
    ? { match: true, detail: "hash equal" }
    : { match: false, detail: `hash ${h} != golden ${golden.hash}` };
}

// ---- D25: CI gate ----

export interface CiGateSpec { ws: string; jobs: string[]; blocksMerge: boolean }

export function ciGateSpec(ws: string): CiGateSpec {
  const p = requireProfile(ws);
  return {
    ws: p.id, blocksMerge: true,
    jobs: ["editor typecheck (tsc --noEmit)", "editor vitest", `writeE tests for ${p.id}`],
  };
}

export function evaluateCiGate(
  ws: string, jobResults: Record<string, boolean>,
): { pass: boolean; missingOrFailed: string[] } {
  const spec = ciGateSpec(ws);
  const missingOrFailed = spec.jobs.filter((j) => jobResults[j] !== true);
  return { pass: missingOrFailed.length === 0, missingOrFailed };
}

// ---- D31: native runtime surface ----

export interface NativeDecision {
  ws: string; host: "tauri" | "browser" | "headless";
  editable: boolean; assumptions: string[]; fallback: string;
}

export function nativeDecision(
  ws: string, env: { tauri: boolean; gpu: boolean; display: boolean },
): NativeDecision {
  const p = requireProfile(ws);
  if (env.tauri && env.display)
    return { ws: p.id, host: "tauri", editable: true, assumptions: ["real display (user verdict)", env.gpu ? "GPU present" : "software rendering"], fallback: "browser surface (D30)" };
  if (env.display)
    return { ws: p.id, host: "browser", editable: true, assumptions: ["browser session connected"], fallback: "readonly embed" };
  return { ws: p.id, host: "headless", editable: false, assumptions: ["no display; logic only"], fallback: "CLI surface (D29)" };
}

// ---- D35: quality tiers ----

export type QualityTier = "preview" | "review" | "final" | "archival";
export interface TierPlan { ws: string; tier: QualityTier; scale: number; losses: string[] }

export function tierPlan(ws: string, tier: QualityTier): TierPlan {
  const p = requireProfile(ws);
  const table: Record<QualityTier, { scale: number; losses: string[] }> = {
    preview: { scale: 0.5, losses: [`${p.title} preview at half rate/resolution`] },
    review: { scale: 0.75, losses: ["reduced preview quality, full state"] },
    final: { scale: 1, losses: [] },
    archival: { scale: 1, losses: [] },
  };
  return { ws: p.id, tier, ...table[tier] };
}

export function suggestTier(ws: string, frameMs: number): QualityTier {
  const p = requireProfile(ws);
  if (frameMs <= p.budgetMs) return "final";
  if (frameMs <= p.budgetMs * 2) return "review";
  return "preview";
}

// ---- D49: proof artifact (hash-chained manifest) ----

export interface ProofEntry { cell: number; ws: string; dim: string; evidenceHash: string }
export interface ProofManifest { entries: ProofEntry[]; chainHash: string; signed: boolean }

export function proofManifest(entries: readonly ProofEntry[]): ProofManifest {
  const sorted = [...entries].sort((a, b) => a.cell - b.cell);
  let chain = "genesis";
  for (const e of sorted) chain = hashE(`${chain}:${e.cell}:${e.evidenceHash}`);
  // Signing needs a key/host step; never faked here.
  return { entries: sorted, chainHash: chain, signed: false };
}

export function verifyProofManifest(m: ProofManifest): string[] {
  const issues: string[] = [];
  const rebuilt = proofManifest(m.entries);
  if (rebuilt.chainHash !== m.chainHash) issues.push("chain hash mismatch (tamper/reorder)");
  const cells = new Set(m.entries.map((e) => e.cell));
  if (cells.size !== m.entries.length) issues.push("duplicate cell in proof manifest");
  for (const e of m.entries)
    if (e.cell < 6001 || e.cell > 7000) issues.push(`cell ${e.cell} outside domain E`);
  return issues;
}
