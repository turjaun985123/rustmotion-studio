// Phase G writer 3: E+F remaining-dimension tranche.
// Ledger state at main 0503e37 (2,615/10,000): E+F counted
// cells are D01/D03/D09/D10/D11/D21/D26 x40 + D02 x28 = 308,
// plus 40 joint D06/D17/D30 mounted instances. Uncounted:
// 1,692 cells. This slice claims, pending integrator wiring
// + CI green, the eight dimensions where the pure logic in
// this file is itself the concrete proof, per workstream:
// D13 memory budget, D15 audit/provenance, D16 observability,
// D20 versioning/migration, D24 fuzz/property, D34
// low-resource fallback, D36 opt-in telemetry, D44 data
// privacy (8 x 40 = 320 cells). Every other uncounted
// dimension is listed with its named blocker; nothing here
// claims measured performance, goldens, hardware, release,
// acceptance, named ownership, or click-tested tutorials.

import {
  WORKSTREAM_ROWS,
  cellFor,
  rowFor,
} from "./evidence2EfCatalog";
import {
  resolveSurface,
  type Host,
  type SurfacePlan,
  type WebTier,
} from "./evidence2EfSurface";
import { evidenceHash } from "./evidence3EfCells";

export interface DimensionClaim {
  id: string;
  name: string;
  proof: string;
}
export const CLAIMED_G_DIMENSIONS: readonly DimensionClaim[] = [
  { id: "D13", name: "Memory budget", proof: "per-WS surface-state budget (KiB) in PROFILES + BoundedCache cap/eviction/admission logic with tests" },
  { id: "D15", name: "Audit and provenance", proof: "hash-chained provenance records (ws/dim/actor role/input hash/refs) with tamper/reorder verification" },
  { id: "D16", name: "Observability", proof: "deterministic agent-readable status snapshot: counts by mount/code/domain over surface plans" },
  { id: "D20", name: "Versioning and migration", proof: "evidence schema v2->v3 migration preserving cell identity, future versions rejected, all-40 fixtures in tests" },
  { id: "D24", name: "Fuzz and property tests", proof: "seeded property sweep over ws/host/tier/session/XR/lang asserting surface invariants, per-WS coverage counted" },
  { id: "D34", name: "Low-resource fallback", proof: "per-WS explicit quality-loss plan under tier/battery/memory pressure; loss is named, never silent" },
  { id: "D36", name: "Opt-in telemetry", proof: "opt-in gate + content/path stripping + duration bucketing; no event exists without opt-in" },
  { id: "D44", name: "Data privacy", proof: "per-WS privacy class + retention days + allowlist redaction of records before they leave the surface" },
];

/** Dimensions already counted in full before Phase G. */
export const PRIOR_COUNTED_DIMENSIONS = [
  "D01", "D03", "D09", "D10", "D11", "D21", "D26",
] as const;
/** Counted 28/40 in Phase E; 12 catalog-only schema names
 * were excluded and stay uncounted until they are real code
 * symbols. */
export const PARTIAL_DIMENSION = "D02";
export const SURFACE_DIMENSIONS_G = ["D06", "D17", "D30"] as const;

export interface UncountedDimension {
  id: string;
  name: string;
  blocker: string;
}
/** Still uncounted after this tranche: 31 dims x 40 = 1,240
 * cells, plus D02's 12. Each blocker is the concrete proof
 * still owed, not a generic "later". */
export const UNCOUNTED_DIMENSIONS: readonly UncountedDimension[] = [
  { id: "D04", name: "Command and session API", blocker: "per-WS command coverage not audited against the live session registry for E+F" },
  { id: "D05", name: "RMScript API", blocker: "no per-WS RMScript binding proven; several workstreams correctly have none" },
  { id: "D07", name: "Agent and MCP tool", blocker: "tool schema + approval gate per workstream not proven" },
  { id: "D08", name: "Import and export", blocker: "round-trip fixtures with loss reporting not run per workstream" },
  { id: "D12", name: "Performance budget", blocker: "model-not-measured; frame/load numbers belong to user hardware and real browsers" },
  { id: "D14", name: "Security and capability", blocker: "capability enforcement in the served/host surface not proven per workstream" },
  { id: "D18", name: "Undo and recovery", blocker: "crash-safe restoration not exercised per workstream" },
  { id: "D19", name: "Collaboration and diff", blocker: "concurrent-edit transport and merge not proven per workstream" },
  { id: "D22", name: "Integration tests", blocker: "real session/renderer/browser path per workstream not run in this slice" },
  { id: "D23", name: "Golden fixtures", blocker: "goldens not produced and judged per workstream (image/frame goldens need human/hardware verdict)" },
  { id: "D25", name: "CI gate", blocker: "this branch is unverified until integrator declares Rust mods and CI is green" },
  { id: "D27", name: "Tutorial and example", blocker: "steps described in Phase E, not click-tested in the shipped UI for all 40" },
  { id: "D28", name: "Template and preset", blocker: "shipped preset/template per workstream not proven" },
  { id: "D29", name: "CLI surface", blocker: "machine-readable CLI per workstream not proven" },
  { id: "D31", name: "Native runtime surface", blocker: "real-display Tauri verdict is the user's" },
  { id: "D32", name: "Distributed worker surface", blocker: "worker-host execution (leases/retries/artifacts) not proven per workstream" },
  { id: "D33", name: "Cache and streaming", blocker: "real cache/CDN invalidation behaviour not proven (D13 bounds the local cache only)" },
  { id: "D35", name: "Quality tiers", blocker: "preview/review/final tier pixels not judged per workstream" },
  { id: "D37", name: "Cost controls", blocker: "estimate/budget/approval-threshold enforcement not proven" },
  { id: "D38", name: "Approval gates", blocker: "destructive/expensive/external gate not exercised end to end per workstream" },
  { id: "D39", name: "Backup and recovery", blocker: "snapshot/restore drill not run per workstream" },
  { id: "D40", name: "Concurrency", blocker: "concurrent execution and stale-state rejection not proven per workstream" },
  { id: "D41", name: "Plugin and extension boundary", blocker: "example plugin hosting proof owed (E19/F14 are the boundary owners)" },
  { id: "D42", name: "Interoperability and DCC", blocker: "converter fixtures and comparison renders owed" },
  { id: "D43", name: "Asset pipeline", blocker: "identity/hash/relink/license pipeline execution not proven per workstream" },
  { id: "D45", name: "API compatibility", blocker: "versioned-contract compatibility test suite per workstream owed" },
  { id: "D46", name: "Deprecation", blocker: "no deprecated E+F surface exercised through a migration window" },
  { id: "D47", name: "Release gate", blocker: "no release cut from this slice; gate checklist not run" },
  { id: "D48", name: "Acceptance demo", blocker: "end-to-end demo not executed/click-tested per workstream" },
  { id: "D49", name: "Proof artifact", blocker: "signed evidence bundle not produced" },
  { id: "D50", name: "Ownership and runbook", blocker: "owner is a named role, not a named person; assignment is the human's decision" },
];

export type PrivacyClass =
  | "none"
  | "operational"
  | "project"
  | "user-content";

export interface WorkstreamProfile {
  ws: string;
  /** D13 surface-state memory budget, KiB (not scene data). */
  memoryKiB: number;
  /** D44 retention of surface-local records, days (0 = none). */
  retentionDays: number;
  privacyClass: PrivacyClass;
  /** D36 opt-in event name (content-free by construction). */
  telemetryEvent: string;
  /** D34 named quality loss on the low-resource path. */
  lowResourceLoss: string;
}

/** Per-workstream concrete profile: the numbers and losses
 * differ because the surfaces differ. */
export const PROFILES: readonly WorkstreamProfile[] = [
  { ws: "E01", memoryKiB: 8192, retentionDays: 0, privacyClass: "project", telemetryEvent: "viewport-frame", lowResourceLoss: "frame-stream preview at half rate, gizmo math unchanged" },
  { ws: "E02", memoryKiB: 2048, retentionDays: 0, privacyClass: "project", telemetryEvent: "outliner-filter", lowResourceLoss: "flattened readonly tree, no drag-reparent" },
  { ws: "E03", memoryKiB: 1024, retentionDays: 0, privacyClass: "project", telemetryEvent: "inspector-commit", lowResourceLoss: "readonly values, commits disabled without session" },
  { ws: "E04", memoryKiB: 4096, retentionDays: 0, privacyClass: "project", telemetryEvent: "timeline-scrub", lowResourceLoss: "seek-only timeline, waveform lane dropped" },
  { ws: "E05", memoryKiB: 2048, retentionDays: 0, privacyClass: "project", telemetryEvent: "curve-edit", lowResourceLoss: "readonly curve values, tangent handles hidden" },
  { ws: "E06", memoryKiB: 4096, retentionDays: 0, privacyClass: "project", telemetryEvent: "material-graph-validate", lowResourceLoss: "WebGL2-safe subset only, dropped nodes reported" },
  { ws: "E07", memoryKiB: 2048, retentionDays: 0, privacyClass: "project", telemetryEvent: "rig-validate", lowResourceLoss: "inspection-only bone tree, weight paint disabled" },
  { ws: "E08", memoryKiB: 8192, retentionDays: 30, privacyClass: "project", telemetryEvent: "asset-query", lowResourceLoss: "manifest-hash list, thumbnails dropped" },
  { ws: "E09", memoryKiB: 4096, retentionDays: 0, privacyClass: "user-content", telemetryEvent: "script-diagnostic", lowResourceLoss: "diagnostics list only, no script engine" },
  { ws: "E10", memoryKiB: 1024, retentionDays: 7, privacyClass: "operational", telemetryEvent: "console-filter", lowResourceLoss: "bounded ring shrinks, oldest logs evicted first" },
  { ws: "E11", memoryKiB: 512, retentionDays: 30, privacyClass: "operational", telemetryEvent: "palette-open", lowResourceLoss: "only dispatchable commands listed" },
  { ws: "E12", memoryKiB: 4096, retentionDays: 0, privacyClass: "project", telemetryEvent: "history-jump", lowResourceLoss: "session inverse mirror, job history excluded" },
  { ws: "E13", memoryKiB: 1024, retentionDays: 14, privacyClass: "project", telemetryEvent: "recovery-prompt", lowResourceLoss: "recovery candidates capped, hash match still wins" },
  { ws: "E14", memoryKiB: 512, retentionDays: 90, privacyClass: "operational", telemetryEvent: "layout-preset", lowResourceLoss: "single-column layout below breakpoint" },
  { ws: "E15", memoryKiB: 512, retentionDays: 0, privacyClass: "none", telemetryEvent: "a11y-audit", lowResourceLoss: "contrast/label audit stays, live preview dropped" },
  { ws: "E16", memoryKiB: 1024, retentionDays: 90, privacyClass: "operational", telemetryEvent: "locale-switch", lowResourceLoss: "EN fallback for missing keys, key names never shown" },
  { ws: "E17", memoryKiB: 2048, retentionDays: 180, privacyClass: "user-content", telemetryEvent: "review-thread", lowResourceLoss: "thread list readonly, presence dropped" },
  { ws: "E18", memoryKiB: 512, retentionDays: 7, privacyClass: "operational", telemetryEvent: "perf-stats", lowResourceLoss: "stats as text table, charts dropped" },
  { ws: "E19", memoryKiB: 1024, retentionDays: 30, privacyClass: "operational", telemetryEvent: "plugin-toggle", lowResourceLoss: "declarative panels only, subprocess native-only" },
  { ws: "E20", memoryKiB: 512, retentionDays: 0, privacyClass: "none", telemetryEvent: "onboarding-step", lowResourceLoss: "tour text-only, telemetry stays opt-in" },
  { ws: "F01", memoryKiB: 16384, retentionDays: 0, privacyClass: "operational", telemetryEvent: "wasm-load", lowResourceLoss: "zero-import raw ABI host, memory budget hard-capped" },
  { ws: "F02", memoryKiB: 8192, retentionDays: 0, privacyClass: "operational", telemetryEvent: "tier-select", lowResourceLoss: "WebGPU>WebGL2>Canvas2D chain, pixels unproven" },
  { ws: "F03", memoryKiB: 4096, retentionDays: 0, privacyClass: "operational", telemetryEvent: "webgl2-fallback", lowResourceLoss: "reduced feature set listed as text" },
  { ws: "F04", memoryKiB: 1024, retentionDays: 0, privacyClass: "operational", telemetryEvent: "api-call", lowResourceLoss: "ES module over WASM ABI, examples still runnable" },
  { ws: "F05", memoryKiB: 4096, retentionDays: 0, privacyClass: "project", telemetryEvent: "player-seek", lowResourceLoss: "sandboxed embed, captions and keyboard stay" },
  { ws: "F06", memoryKiB: 8192, retentionDays: 0, privacyClass: "project", telemetryEvent: "browser-edit", lowResourceLoss: "heavy editing routes native, selection stays" },
  { ws: "F07", memoryKiB: 8192, retentionDays: 7, privacyClass: "operational", telemetryEvent: "asset-delivery", lowResourceLoss: "range streaming with bounded retry, progress announced" },
  { ws: "F08", memoryKiB: 16384, retentionDays: 30, privacyClass: "project", telemetryEvent: "cache-evict", lowResourceLoss: "OPFS>IndexedDB>memory, LRU eviction by bytes" },
  { ws: "F09", memoryKiB: 4096, retentionDays: 0, privacyClass: "operational", telemetryEvent: "worker-task", lowResourceLoss: "main-thread fallback, queue stays bounded" },
  { ws: "F10", memoryKiB: 2048, retentionDays: 0, privacyClass: "operational", telemetryEvent: "quality-adapt", lowResourceLoss: "thermal/battery ceilings hard-cap the tier" },
  { ws: "F11", memoryKiB: 512, retentionDays: 0, privacyClass: "none", telemetryEvent: "web-a11y-audit", lowResourceLoss: "DOM-first controls over canvas, autoplay off" },
  { ws: "F12", memoryKiB: 512, retentionDays: 30, privacyClass: "operational", telemetryEvent: "csp-notice", lowResourceLoss: "CSP baseline + sandbox tokens, notices plain text" },
  { ws: "F13", memoryKiB: 2048, retentionDays: 0, privacyClass: "project", telemetryEvent: "migration-report", lowResourceLoss: "report table only, converter targets WASM player" },
  { ws: "F14", memoryKiB: 1024, retentionDays: 0, privacyClass: "operational", telemetryEvent: "adapter-mount", lowResourceLoss: "thin wrappers over F04 API, focus restored" },
  { ws: "F15", memoryKiB: 2048, retentionDays: 0, privacyClass: "project", telemetryEvent: "pick", lowResourceLoss: "main-thread input, keyboard picking alternative" },
  { ws: "F16", memoryKiB: 8192, retentionDays: 0, privacyClass: "operational", telemetryEvent: "xr-session", lowResourceLoss: "non-XR player with identical content, no device claim" },
  { ws: "F17", memoryKiB: 4096, retentionDays: 0, privacyClass: "project", telemetryEvent: "caption-toggle", lowResourceLoss: "WebAudio clock master, codec matrix owed" },
  { ws: "F18", memoryKiB: 4096, retentionDays: 0, privacyClass: "operational", telemetryEvent: "stream-health", lowResourceLoss: "bitrate ladder drops first, latency shown as text" },
  { ws: "F19", memoryKiB: 1024, retentionDays: 30, privacyClass: "operational", telemetryEvent: "matrix-run", lowResourceLoss: "headless WebGL2 matrix, device matrix owed" },
  { ws: "F20", memoryKiB: 1024, retentionDays: 30, privacyClass: "operational", telemetryEvent: "deploy-check", lowResourceLoss: "static hosting + CDN, offline plan, plain-text errors" },
];

export function profileFor(ws: string): WorkstreamProfile | undefined {
  return PROFILES.find((p) => p.ws === ws);
}

/** Claimed Phase G cells: 8 dims x 40 workstreams = 320. */
export function claimedGCells(): { ws: string; dim: string; cell: number }[] {
  const out: { ws: string; dim: string; cell: number }[] = [];
  for (const row of WORKSTREAM_ROWS)
    for (const dim of CLAIMED_G_DIMENSIONS)
      out.push({ ws: row.id, dim: dim.id, cell: cellFor(row.id, dim.id) as number });
  return out;
}

export function auditRemaining(): string[] {
  const issues: string[] = [];
  const accounted = [
    ...PRIOR_COUNTED_DIMENSIONS,
    PARTIAL_DIMENSION,
    ...SURFACE_DIMENSIONS_G,
    ...CLAIMED_G_DIMENSIONS.map((d) => d.id),
    ...UNCOUNTED_DIMENSIONS.map((d) => d.id),
  ];
  if (accounted.length !== 50 || new Set(accounted).size !== 50)
    issues.push(`dimension accounting must be 50 unique, got ${accounted.length}`);
  for (let n = 1; n <= 50; n++) {
    const id = `D${String(n).padStart(2, "0")}`;
    if (!accounted.includes(id)) issues.push(`dimension ${id} unaccounted`);
  }
  if (PROFILES.length !== 40) issues.push(`expected 40 profiles, got ${PROFILES.length}`);
  const seen = new Set<string>();
  for (const p of PROFILES) {
    if (seen.has(p.ws)) issues.push(`duplicate profile ${p.ws}`);
    seen.add(p.ws);
    if (!rowFor(p.ws)) issues.push(`profile for unknown workstream ${p.ws}`);
    if (p.memoryKiB < 256 || p.memoryKiB > 16384)
      issues.push(`${p.ws} memoryKiB ${p.memoryKiB} outside 256..16384`);
    if (p.retentionDays < 0 || p.retentionDays > 365)
      issues.push(`${p.ws} retentionDays ${p.retentionDays} outside 0..365`);
    if (p.privacyClass === "none" && p.retentionDays !== 0)
      issues.push(`${p.ws} privacy none but retention ${p.retentionDays}d`);
    if (!/^[a-z0-9-]+$/.test(p.telemetryEvent))
      issues.push(`${p.ws} telemetry event not kebab-case`);
    if (p.lowResourceLoss.trim().length < 16)
      issues.push(`${p.ws} low-resource loss too thin`);
  }
  for (const row of WORKSTREAM_ROWS)
    if (!seen.has(row.id)) issues.push(`${row.id} missing profile`);
  for (const d of UNCOUNTED_DIMENSIONS)
    if (d.blocker.trim().length < 16) issues.push(`${d.id} blocker too thin`);
  const cells = claimedGCells().map((c) => c.cell);
  if (cells.length !== 320 || new Set(cells).size !== 320)
    issues.push("claimed G cells must be 320 unique");
  return issues.sort();
}

// ---- D13 memory budget: bounded cache with LRU eviction ----

export interface CacheStats {
  entries: number;
  bytes: number;
  evictions: number;
  rejections: number;
}

/** Bounded LRU cache: entry cap and byte cap both enforced;
 * oversize values are rejected, never stored unbounded. */
export class BoundedCache<V> {
  private map = new Map<string, { value: V; bytes: number }>();
  private bytes = 0;
  private evictions = 0;
  private rejections = 0;
  constructor(
    readonly capEntries: number,
    readonly capBytes: number,
  ) {}
  put(key: string, value: V, bytes: number): boolean {
    if (bytes < 0 || bytes > this.capBytes || this.capEntries < 1) {
      this.rejections++;
      return false;
    }
    const old = this.map.get(key);
    if (old) {
      this.bytes -= old.bytes;
      this.map.delete(key);
    }
    this.map.set(key, { value, bytes });
    this.bytes += bytes;
    while (this.map.size > this.capEntries || this.bytes > this.capBytes) {
      const oldest = this.map.keys().next().value as string;
      const entry = this.map.get(oldest) as { value: V; bytes: number };
      this.map.delete(oldest);
      this.bytes -= entry.bytes;
      this.evictions++;
    }
    return true;
  }
  get(key: string): V | undefined {
    const entry = this.map.get(key);
    if (!entry) return undefined;
    this.map.delete(key);
    this.map.set(key, entry);
    return entry.value;
  }
  stats(): CacheStats {
    return {
      entries: this.map.size,
      bytes: this.bytes,
      evictions: this.evictions,
      rejections: this.rejections,
    };
  }
}

/** D13 admission: a surface-state payload fits its budget. */
export function budgetAdmission(
  ws: string,
  payloadBytes: number,
): { admitted: boolean; budgetBytes: number; reason: string } {
  const profile = profileFor(ws);
  if (!profile)
    return { admitted: false, budgetBytes: 0, reason: `unknown workstream ${ws}` };
  const budgetBytes = profile.memoryKiB * 1024;
  const admitted = payloadBytes >= 0 && payloadBytes <= budgetBytes;
  return {
    admitted,
    budgetBytes,
    reason: admitted
      ? `${payloadBytes}B within ${ws} budget ${budgetBytes}B`
      : `${payloadBytes}B exceeds ${ws} budget ${budgetBytes}B`,
  };
}

// ---- D15 audit / provenance: hash-chained records ----

export interface ProvenanceInput {
  ws: string;
  dim: string;
  actorRole: string;
  inputHash: string;
  refs: readonly string[];
}
export interface ProvenanceRecord extends ProvenanceInput {
  index: number;
  prevHash: string;
  hash: string;
}

export function chainProvenance(
  inputs: readonly ProvenanceInput[],
): ProvenanceRecord[] {
  const out: ProvenanceRecord[] = [];
  let prevHash = "genesis";
  inputs.forEach((input, index) => {
    const hash = evidenceHash([
      prevHash,
      String(index),
      input.ws,
      input.dim,
      input.actorRole,
      input.inputHash,
      input.refs.join(","),
    ]);
    out.push({ ...input, index, prevHash, hash });
    prevHash = hash;
  });
  return out;
}

/** Returns sorted issues; empty means the chain is intact. */
export function verifyProvenanceChain(
  records: readonly ProvenanceRecord[],
): string[] {
  const issues: string[] = [];
  let prevHash = "genesis";
  records.forEach((r, i) => {
    if (r.index !== i) issues.push(`record ${i} index ${r.index} (reordered?)`);
    if (r.prevHash !== prevHash) issues.push(`record ${i} prevHash broken`);
    const expected = evidenceHash([
      r.prevHash,
      String(r.index),
      r.ws,
      r.dim,
      r.actorRole,
      r.inputHash,
      r.refs.join(","),
    ]);
    if (r.hash !== expected) issues.push(`record ${i} hash mismatch (tampered?)`);
    prevHash = r.hash;
  });
  return issues.sort();
}

// ---- D16 observability: agent-readable status snapshot ----

export interface StatusSnapshot {
  total: number;
  byMount: Record<string, number>;
  byCode: Record<string, number>;
  byDomain: Record<string, number>;
  blockedWorkstreams: string[];
}

export function statusSnapshot(
  plans: readonly SurfacePlan[],
): StatusSnapshot {
  const byMount: Record<string, number> = {};
  const byCode: Record<string, number> = {};
  const byDomain: Record<string, number> = {};
  const blockedWorkstreams: string[] = [];
  for (const p of plans) {
    byMount[p.mount] = (byMount[p.mount] ?? 0) + 1;
    if (p.code) byCode[p.code] = (byCode[p.code] ?? 0) + 1;
    const domain = p.ws.startsWith("F") ? "F" : "E";
    byDomain[domain] = (byDomain[domain] ?? 0) + 1;
    if (p.mount === "blocked") blockedWorkstreams.push(p.ws);
  }
  const sorted = (r: Record<string, number>) =>
    Object.fromEntries(Object.entries(r).sort(([a], [b]) => a.localeCompare(b)));
  return {
    total: plans.length,
    byMount: sorted(byMount),
    byCode: sorted(byCode),
    byDomain: sorted(byDomain),
    blockedWorkstreams: blockedWorkstreams.sort(),
  };
}

// ---- D20 versioning / migration: evidence schema v2 -> v3 ----

export interface EvidenceV2 {
  version: 2;
  ws: string;
  dim: string;
  cell: number;
}
export interface EvidenceV3 {
  version: 3;
  ws: string;
  dim: string;
  cell: number;
  proofKind: "cell-grade" | "logic-proof" | "described";
  hash: string;
}

export function migrateEvidenceV2toV3(
  v2: EvidenceV2,
): { ok: true; value: EvidenceV3 } | { ok: false; reason: string } {
  if ((v2 as { version: number }).version !== 2)
    return { ok: false, reason: `unsupported evidence version ${v2.version}` };
  if (!rowFor(v2.ws)) return { ok: false, reason: `unknown workstream ${v2.ws}` };
  const expected = cellFor(v2.ws, v2.dim);
  if (expected === null || expected !== v2.cell)
    return { ok: false, reason: `cell ${v2.cell} != catalog math ${expected}` };
  const proofKind = (SURFACE_DIMENSIONS_G as readonly string[]).includes(v2.dim)
    ? "cell-grade"
    : CLAIMED_G_DIMENSIONS.some((d) => d.id === v2.dim)
      ? "logic-proof"
      : "described";
  return {
    ok: true,
    value: {
      version: 3,
      ws: v2.ws,
      dim: v2.dim,
      cell: v2.cell,
      proofKind,
      hash: evidenceHash([v2.ws, v2.dim, String(v2.cell), proofKind]),
    },
  };
}

// ---- D24 fuzz / property: seeded invariant sweep ----

/** mulberry32: small deterministic PRNG, seed is the fixture. */
export function seededRandom(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export interface PropertySweep {
  seed: number;
  cases: number;
  failures: string[];
  coverage: Record<string, number>;
  minCoverage: number;
}

const SWEEP_HOSTS: readonly Host[] = ["tauri", "browser", "embed"];
const SWEEP_TIERS: readonly WebTier[] = ["webgpu", "webgl2", "canvas2d", "none"];
const SWEEP_LANGS = ["en", "bn", "ar-EG", "he", "ur-PK", "fr"] as const;
const RTL_LANGS = new Set(["ar", "he", "ur"]);

/** Property sweep: random environments must never drop a
 * surface, never hide a fallback/code, never break dir or
 * reduced-motion rules. Deterministic for a given seed. */
export function propertySweep(seed: number, cases: number): PropertySweep {
  const rand = seededRandom(seed);
  const pick = <T,>(xs: readonly T[]): T =>
    xs[Math.floor(rand() * xs.length)] as T;
  const failures: string[] = [];
  const coverage: Record<string, number> = {};
  for (const row of WORKSTREAM_ROWS) coverage[row.id] = 0;
  for (let i = 0; i < cases; i++) {
    const row = pick(WORKSTREAM_ROWS);
    const lang = pick(SWEEP_LANGS);
    const reducedMotion = rand() < 0.5;
    const plan = resolveSurface(row.id, {
      host: pick(SWEEP_HOSTS),
      tier: pick(SWEEP_TIERS),
      session: rand() < 0.5,
      xrSupported: rand() < 0.5,
      lang,
      reducedMotion,
    });
    coverage[row.id] = (coverage[row.id] ?? 0) + 1;
    const base = lang.split("-")[0] as string;
    if (!plan.aria.label.trim()) failures.push(`case ${i} ${row.id} empty label`);
    if (plan.mount !== "panel" && (!plan.code || !plan.fallback.trim()))
      failures.push(`case ${i} ${row.id} ${plan.mount} without code/fallback`);
    if (plan.mount === "panel" && plan.code !== null)
      failures.push(`case ${i} ${row.id} panel with code ${plan.code}`);
    if (plan.aria.dir !== (RTL_LANGS.has(base) ? "rtl" : "ltr"))
      failures.push(`case ${i} ${row.id} dir ${plan.aria.dir} for ${lang}`);
    if (plan.rtlMirrored !== (plan.aria.dir === "rtl"))
      failures.push(`case ${i} ${row.id} rtlMirrored mismatch`);
    if (plan.motionMs !== (reducedMotion ? 0 : 160))
      failures.push(`case ${i} ${row.id} motionMs ${plan.motionMs}`);
    if (plan.focusOrder.length === 0)
      failures.push(`case ${i} ${row.id} empty focus order`);
    if (base === "bn" && plan.aria.label !== row.labelBn)
      failures.push(`case ${i} ${row.id} BN label not used`);
  }
  return {
    seed,
    cases,
    failures: failures.sort(),
    coverage,
    minCoverage: Math.min(...Object.values(coverage)),
  };
}

// ---- D34 low-resource fallback ----

export interface LowResourceInput {
  tier: WebTier;
  batteryLow?: boolean;
  memoryPressure?: boolean;
}
export interface LowResourcePlan {
  ws: string;
  mode: "full" | "reduced" | "fallback-only";
  losses: string[];
  fallback: string;
}

export function lowResourcePlan(
  ws: string,
  input: LowResourceInput,
): LowResourcePlan {
  const row = rowFor(ws);
  const profile = profileFor(ws);
  if (!row || !profile)
    return { ws, mode: "fallback-only", losses: ["unknown workstream"], fallback: "Use E01..E20 or F01..F20" };
  const losses: string[] = [];
  if (input.tier === "none") losses.push("no render tier: poster/text only");
  if (input.tier === "canvas2d") losses.push(profile.lowResourceLoss);
  if (input.batteryLow) losses.push("animation and polling paused");
  if (input.memoryPressure)
    losses.push(`surface cache capped at ${profile.memoryKiB} KiB, LRU eviction`);
  const mode =
    input.tier === "none"
      ? "fallback-only"
      : losses.length > 0
        ? "reduced"
        : "full";
  return {
    ws,
    mode,
    losses,
    fallback: mode === "full" ? "" : row.webFallback,
  };
}

// ---- D36 opt-in telemetry ----

export interface TelemetryEvent {
  event: string;
  ws: string;
  durationBucket: "lt100ms" | "lt1s" | "lt10s" | "gte10s";
  outcome: string;
}

/** No opt-in, no event. With opt-in, only the profile event
 * name, workstream, a duration bucket and a coarse outcome
 * survive -- content, paths and free text are dropped. */
export function telemetryEvent(
  ws: string,
  input: { optIn: boolean; durationMs: number; outcome: string },
): TelemetryEvent | null {
  const profile = profileFor(ws);
  if (!input.optIn || !profile) return null;
  const durationBucket =
    input.durationMs < 100
      ? "lt100ms"
      : input.durationMs < 1000
        ? "lt1s"
        : input.durationMs < 10000
          ? "lt10s"
          : "gte10s";
  const outcome = ["ok", "readonly", "blocked", "error"].includes(input.outcome)
    ? input.outcome
    : "error";
  return { event: profile.telemetryEvent, ws, durationBucket, outcome };
}

// ---- D44 data privacy ----

export interface PrivacyPlan {
  ws: string;
  privacyClass: PrivacyClass;
  retentionDays: number;
  allowedKeys: string[];
  deletion: string;
}

const ALLOWED_KEYS: Record<PrivacyClass, string[]> = {
  none: ["ws", "count"],
  operational: ["ws", "count", "code", "durationBucket"],
  project: ["ws", "count", "code", "cell"],
  "user-content": ["ws", "count"],
};

export function privacyPlan(ws: string): PrivacyPlan | null {
  const profile = profileFor(ws);
  if (!profile) return null;
  return {
    ws,
    privacyClass: profile.privacyClass,
    retentionDays: profile.retentionDays,
    allowedKeys: [...(ALLOWED_KEYS[profile.privacyClass] as string[])],
    deletion:
      profile.retentionDays === 0
        ? "nothing retained; deletion is a no-op"
        : `surface-local records deleted after ${profile.retentionDays} days or on project close`,
  };
}

/** Allowlist redaction: keys outside the privacy plan never
 * leave the surface (scene text, paths, names, free text). */
export function redactRecord(
  ws: string,
  record: Record<string, unknown>,
): Record<string, unknown> {
  const plan = privacyPlan(ws);
  if (!plan) return {};
  const out: Record<string, unknown> = {};
  for (const key of plan.allowedKeys)
    if (key in record) out[key] = record[key];
  return out;
}
