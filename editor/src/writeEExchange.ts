// Write-all domain E: D08 import/export, D32 distributed
// worker, D33 cache/streaming, D42 interoperability/DCC,
// D43 asset pipeline, for E01..E20. Pure plans/models over
// writeECatalog profiles; no IO. Code-exists, unverified.

import { hashE, requireProfile, stableJson } from "./writeECatalog";

// ---- D08: import/export round-trip with loss reporting ----

export interface LossEntry { field: string; kind: "dropped" | "approximated" | "renamed"; detail: string }
export interface RoundTrip {
  ws: string; format: string; ok: boolean;
  preserved: string[]; losses: LossEntry[]; issues: string[];
}

/** Fields a format cannot carry are reported, never silent. */
const FORMAT_DROPS: Record<string, readonly string[]> = {
  csv: ["tangents", "ports", "edges", "weights", "constraints", "splits", "plurals", "comments"],
  edl: ["markers", "loop"],
  log: ["cap", "level"],
  html: ["focusOrder"],
  po: ["plurals"],
  png: ["camera", "selection", "gizmoMode"],
};

export function roundTripPlan(ws: string, format: string): RoundTrip {
  const p = requireProfile(ws);
  if (!p.formats.includes(format))
    return { ws: p.id, format, ok: false, preserved: [], losses: [], issues: [`format ${format} not supported for ${p.id} (have ${p.formats.join(",")})`] };
  const drops = FORMAT_DROPS[format] ?? [];
  const losses: LossEntry[] = p.fields
    .filter((f) => drops.includes(f))
    .map((f) => ({ field: f, kind: "dropped" as const, detail: `${format} cannot carry ${f}` }));
  return {
    ws: p.id, format, ok: true,
    preserved: p.fields.filter((f) => !drops.includes(f)),
    losses, issues: [],
  };
}

export function verifyRoundTrip(
  ws: string, format: string,
  before: Record<string, unknown>, after: Record<string, unknown>,
): string[] {
  const plan = roundTripPlan(ws, format);
  if (!plan.ok) return plan.issues;
  const issues: string[] = [];
  for (const f of plan.preserved)
    if (stableJson(before[f]) !== stableJson(after[f]))
      issues.push(`round-trip changed preserved field ${f}`);
  return issues;
}

// ---- D32: distributed worker chunk/lease/retry plan ----

export interface WorkerChunk { index: number; start: number; end: number; generation: number }
export interface WorkerPlan {
  ws: string; chunks: WorkerChunk[]; leaseTtlMs: number;
  maxRetries: number; artifactHash: string;
}

export function workerPlan(ws: string, totalItems: number, chunkSize: number): WorkerPlan {
  const p = requireProfile(ws);
  if (totalItems < 0 || chunkSize <= 0) throw new Error("bad chunking inputs");
  const chunks: WorkerChunk[] = [];
  for (let start = 0, i = 0; start < totalItems; start += chunkSize, i++)
    chunks.push({ index: i, start, end: Math.min(totalItems, start + chunkSize), generation: 1 });
  return {
    ws: p.id, chunks, leaseTtlMs: 30_000, maxRetries: 3,
    artifactHash: hashE(`${p.id}:${totalItems}:${chunkSize}`),
  };
}

/** Retry bumps the fencing generation; stale reports refused. */
export function retryChunk(plan: WorkerPlan, index: number, attempt: number): WorkerChunk | { error: string } {
  const chunk = plan.chunks[index];
  if (!chunk) return { error: `no chunk ${index}` };
  if (attempt > plan.maxRetries) return { error: `chunk ${index} exceeded ${plan.maxRetries} retries` };
  return { ...chunk, generation: chunk.generation + attempt };
}

export function acceptChunkReport(chunk: WorkerChunk, reportGeneration: number): boolean {
  return reportGeneration === chunk.generation;
}

// ---- D33: cache invalidation + bounded streaming ----

export interface CachePlan {
  ws: string; key: string; maxBytes: number;
  invalidateOn: readonly string[]; streamWindow: number;
}

export function cachePlan(ws: string, version: number): CachePlan {
  const p = requireProfile(ws);
  return {
    ws: p.id,
    key: `${p.slug}:v${version}:${hashE(p.schemaName)}`,
    maxBytes: p.budgetMs * 1024 * 64,
    invalidateOn: [`${p.slug}.applied`, "project.closed", "schema.migrated"],
    streamWindow: 64,
  };
}

export function shouldInvalidate(plan: CachePlan, event: string): boolean {
  return plan.invalidateOn.includes(event);
}

/** Bounded streaming: at most streamWindow items in flight. */
export function streamBatches<T>(plan: CachePlan, items: readonly T[]): T[][] {
  const out: T[][] = [];
  for (let i = 0; i < items.length; i += plan.streamWindow)
    out.push(items.slice(i, i + plan.streamWindow));
  return out;
}

// ---- D42: interoperability / DCC mapping ----

export interface DccMapping { field: string; target: string; loss: "none" | "approximated" | "dropped" }

export function dccMappings(ws: string): DccMapping[] {
  const p = requireProfile(ws);
  const drops = FORMAT_DROPS[p.dccFormat] ?? [];
  return p.fields.map((f) => ({
    field: f,
    target: `${p.dccFormat}:${p.entity}.${f}`,
    loss: drops.includes(f) ? "dropped" : "none",
  }));
}

export function dccLossReport(ws: string): string[] {
  const p = requireProfile(ws);
  return dccMappings(ws)
    .filter((m) => m.loss !== "none")
    .map((m) => `${p.id} -> ${p.dccFormat}: ${m.field} ${m.loss}`);
}

// ---- D43: asset pipeline identity/hash/relink/license ----

export interface AssetPipelinePlan {
  ws: string; entity: string; identityRule: string;
  hashAlgo: string; relink: string; licenseRequired: boolean;
}

export function assetPipelinePlan(ws: string): AssetPipelinePlan {
  const p = requireProfile(ws);
  return {
    ws: p.id, entity: p.entity,
    identityRule: `${p.slug}:<stable-id> (never path-derived)`,
    hashAlgo: "fnv1a-32 content hash (model); sha256 at host",
    relink: "exact hash, then name+size, then manual pick; ambiguity blocks",
    licenseRequired: p.id === "E08" || p.id === "E19",
  };
}

export interface AssetRecord { id: string; hash: string; license?: string; missing?: boolean }

export function validateAssetRecords(ws: string, records: readonly AssetRecord[]): string[] {
  const plan = assetPipelinePlan(ws);
  const issues: string[] = [];
  const seen = new Set<string>();
  for (const r of records) {
    if (!r.id) issues.push("asset record missing id");
    if (seen.has(r.id)) issues.push(`duplicate asset id ${r.id}`);
    seen.add(r.id);
    if (!/^[0-9a-f]{8,64}$/.test(r.hash)) issues.push(`${r.id}: malformed hash`);
    if (plan.licenseRequired && !r.license) issues.push(`${r.id}: license metadata required`);
  }
  return issues;
}

/** Deterministic relink: exact hash wins; ties are ambiguous. */
export function relinkCandidate(
  missing: AssetRecord, candidates: readonly AssetRecord[],
): { id: string } | { error: string } {
  const exact = candidates.filter((c) => c.hash === missing.hash && !c.missing);
  if (exact.length === 1) return { id: exact[0].id };
  if (exact.length > 1) return { error: `ambiguous relink for ${missing.id}: ${exact.length} hash matches` };
  return { error: `no relink candidate for ${missing.id}` };
}
