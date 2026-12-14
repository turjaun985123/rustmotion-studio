// Write-all domain E: D18 undo/recovery, D19 collaboration/
// diff, D27 tutorial, D39 backup/recovery, D40 concurrency,
// D48 acceptance demo, for E01..E20. Pure logic over
// writeECatalog profiles; code-exists, unverified.

import { hashE, requireProfile, stableJson } from "./writeECatalog";

// ---- D18: undo and recovery (journal replay) ----

export interface JournalEntry {
  seq: number; ws: string; targetId: string;
  patch: Record<string, unknown>;
  inverse: Record<string, unknown>;
}

export function replayJournal(
  ws: string, entries: readonly JournalEntry[], uptoSeq: number,
  initial: Record<string, unknown> = {},
): Record<string, unknown> {
  requireProfile(ws);
  const state = { ...initial };
  for (const e of [...entries].sort((a, b) => a.seq - b.seq)) {
    if (e.ws !== ws || e.seq > uptoSeq) continue;
    Object.assign(state, e.patch);
  }
  return state;
}

/** Undo = apply inverses in reverse order; exact restoration. */
export function undoJournal(
  ws: string, entries: readonly JournalEntry[],
  current: Record<string, unknown>,
): Record<string, unknown> {
  requireProfile(ws);
  const state = { ...current };
  for (const e of [...entries].sort((a, b) => b.seq - a.seq)) {
    if (e.ws !== ws) continue;
    Object.assign(state, e.inverse);
  }
  return state;
}

export function verifyRecovery(
  ws: string, entries: readonly JournalEntry[],
  initial: Record<string, unknown>, expected: Record<string, unknown>,
): string[] {
  const replayed = replayJournal(ws, entries, Number.MAX_SAFE_INTEGER, initial);
  return stableJson(replayed) === stableJson(expected)
    ? [] : [`${ws} replay does not reproduce expected state`];
}

// ---- D19: collaboration diff + three-way merge ----

export interface FieldDiff { field: string; from: unknown; to: unknown }

export function semanticDiff(
  ws: string, a: Record<string, unknown>, b: Record<string, unknown>,
): FieldDiff[] {
  const p = requireProfile(ws);
  return p.fields
    .filter((f) => stableJson(a[f]) !== stableJson(b[f]))
    .map((f) => ({ field: f, from: a[f] ?? null, to: b[f] ?? null }));
}

export function threeWayMerge(
  ws: string,
  base: Record<string, unknown>,
  ours: Record<string, unknown>,
  theirs: Record<string, unknown>,
): { merged: Record<string, unknown>; conflicts: string[] } {
  const p = requireProfile(ws);
  const merged: Record<string, unknown> = {};
  const conflicts: string[] = [];
  for (const f of p.fields) {
    const b = stableJson(base[f]), o = stableJson(ours[f]), t = stableJson(theirs[f]);
    if (o === t) merged[f] = ours[f] ?? null;
    else if (o === b) merged[f] = theirs[f] ?? null;
    else if (t === b) merged[f] = ours[f] ?? null;
    else { conflicts.push(f); merged[f] = ours[f] ?? null; }
  }
  return { merged, conflicts };
}

// ---- D27: tutorial / example step runner ----

export interface TutorialStep { id: string; action: string; expect: string }
export interface Tutorial { ws: string; name: string; steps: TutorialStep[] }

export function tutorialFor(ws: string): Tutorial {
  const p = requireProfile(ws);
  return {
    ws: p.id, name: p.tutorial,
    steps: [
      { id: "open", action: `open ${p.title} panel`, expect: "panel mounted, labelled" },
      { id: "inspect", action: `run ${p.inspectCommand} on demo ${p.entity}`, expect: "read-only state shown" },
      { id: "apply", action: `run ${p.command} with a sample patch`, expect: "version bumps, inverse recorded" },
      { id: "undo", action: "undo the sample patch", expect: "prior state restored exactly" },
    ],
  };
}

export function runTutorial(
  ws: string, completed: readonly string[],
): { done: boolean; next: string | null; issues: string[] } {
  const t = tutorialFor(ws);
  const issues: string[] = [];
  const known = new Set(t.steps.map((s) => s.id));
  for (const c of completed) if (!known.has(c)) issues.push(`unknown step ${c}`);
  // Steps must complete in order; a gap blocks progress.
  let next: string | null = null;
  for (const s of t.steps) {
    if (!completed.includes(s.id)) { next = s.id; break; }
  }
  if (next !== null) {
    const idx = t.steps.findIndex((s) => s.id === next);
    for (const s of t.steps.slice(idx + 1))
      if (completed.includes(s.id)) issues.push(`step ${s.id} done before ${next}`);
  }
  return { done: next === null && issues.length === 0, next, issues };
}

// ---- D39: backup and recovery ----

export interface SnapshotManifest {
  ws: string; version: number; entries: { name: string; hash: string; bytes: number }[];
  manifestHash: string;
}

export function snapshotManifest(
  ws: string, version: number,
  files: readonly { name: string; content: string }[],
): SnapshotManifest {
  requireProfile(ws);
  const entries = files
    .map((f) => ({ name: f.name, hash: hashE(f.content), bytes: f.content.length }))
    .sort((a, b) => a.name.localeCompare(b.name));
  return { ws, version, entries, manifestHash: hashE(stableJson(entries)) };
}

export function verifyRestore(
  manifest: SnapshotManifest,
  restored: readonly { name: string; content: string }[],
): string[] {
  const issues: string[] = [];
  const byName = new Map(restored.map((f) => [f.name, f.content]));
  for (const e of manifest.entries) {
    const content = byName.get(e.name);
    if (content === undefined) issues.push(`missing ${e.name}`);
    else if (hashE(content) !== e.hash) issues.push(`corrupt ${e.name}: hash mismatch`);
  }
  for (const f of restored)
    if (!manifest.entries.some((e) => e.name === f.name))
      issues.push(`unexpected file ${f.name}`);
  return issues;
}

// ---- D40: concurrency (version vectors, stale rejection) ----

export type VersionVector = Record<string, number>;

export function dominates(a: VersionVector, b: VersionVector): boolean {
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  let strict = false;
  for (const k of keys) {
    if ((a[k] ?? 0) < (b[k] ?? 0)) return false;
    if ((a[k] ?? 0) > (b[k] ?? 0)) strict = true;
  }
  return strict;
}

export function concurrent(a: VersionVector, b: VersionVector): boolean {
  return !dominates(a, b) && !dominates(b, a) &&
    stableJson(a) !== stableJson(b);
}

export function acceptWrite(
  ws: string, current: VersionVector, incoming: VersionVector,
): { accepted: boolean; reason: string } {
  requireProfile(ws);
  if (dominates(incoming, current)) return { accepted: true, reason: "incoming dominates" };
  if (stableJson(incoming) === stableJson(current))
    return { accepted: false, reason: "duplicate write (same version vector)" };
  if (dominates(current, incoming))
    return { accepted: false, reason: "stale write rejected" };
  return { accepted: false, reason: "concurrent write needs merge (D19)" };
}

export function mergeVectors(a: VersionVector, b: VersionVector): VersionVector {
  const out: VersionVector = { ...a };
  for (const k of Object.keys(b)) out[k] = Math.max(out[k] ?? 0, b[k]);
  return out;
}

// ---- D48: acceptance demo ----

export interface AcceptanceScenario {
  ws: string; name: string; steps: string[]; passCriteria: string[];
}

export function acceptanceScenario(ws: string): AcceptanceScenario {
  const p = requireProfile(ws);
  const t = tutorialFor(ws);
  return {
    ws: p.id, name: `${p.tutorial}-acceptance`,
    steps: t.steps.map((s) => s.action),
    passCriteria: [
      `${p.inspectCommand} returns demo ${p.entity}`,
      `${p.command} bumps version and records inverse`,
      "undo restores exact prior state",
      "no console errors; panel labelled EN/BN",
    ],
  };
}

export function evaluateAcceptance(
  ws: string, results: readonly boolean[],
): { pass: boolean; failed: string[] } {
  const s = acceptanceScenario(ws);
  const failed = s.passCriteria.filter((_, i) => results[i] !== true);
  return { pass: failed.length === 0 && results.length >= s.passCriteria.length, failed };
}
