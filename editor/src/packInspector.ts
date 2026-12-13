// Plan 3 Domain E pack — E03 Inspector schema, E06 Material
// graph model, E07 Rig editor model, E08 Asset browser model,
// E09 Script diagnostics, E10 Console, E17 Review threads.
// Pure logic; rendering, file IO and execution stay with the app.

// ----------------------------------------------------------------
// Inspector schema (E03)
// ----------------------------------------------------------------

export type FieldType = "number" | "integer" | "boolean" | "string" | "enum" | "color" | "vec3";
export interface FieldSchema {
  key: string;
  label: string;
  type: FieldType;
  min?: number;
  max?: number;
  step?: number;
  options?: readonly string[];
  readOnly?: boolean;
  group?: string;
}

export interface Vec3Value { x: number; y: number; z: number }

export function validateFieldValue(
  field: FieldSchema, value: unknown,
): { ok: true; value: unknown } | { ok: false; error: string } {
  switch (field.type) {
    case "number": case "integer": {
      if (typeof value !== "number" || !Number.isFinite(value)) {
        return { ok: false, error: `${field.key} must be a finite number` };
      }
      const v = field.type === "integer" ? Math.round(value) : value;
      if (field.min !== undefined && v < field.min) return { ok: false, error: `${field.key} < min ${field.min}` };
      if (field.max !== undefined && v > field.max) return { ok: false, error: `${field.key} > max ${field.max}` };
      return { ok: true, value: v };
    }
    case "boolean":
      return typeof value === "boolean"
        ? { ok: true, value }
        : { ok: false, error: `${field.key} must be boolean` };
    case "string":
      return typeof value === "string"
        ? { ok: true, value }
        : { ok: false, error: `${field.key} must be a string` };
    case "enum":
      return typeof value === "string" && (field.options ?? []).includes(value)
        ? { ok: true, value }
        : { ok: false, error: `${field.key} must be one of ${(field.options ?? []).join(", ")}` };
    case "color":
      return typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value)
        ? { ok: true, value: value.toLowerCase() }
        : { ok: false, error: `${field.key} must be #rrggbb` };
    case "vec3": {
      if (typeof value !== "object" || value === null) {
        return { ok: false, error: `${field.key} must be a vec3` };
      }
      const v = value as Partial<Vec3Value>;
      if (![v.x, v.y, v.z].every((n) => typeof n === "number" && Number.isFinite(n))) {
        return { ok: false, error: `${field.key} components must be finite numbers` };
      }
      return { ok: true, value: { x: v.x, y: v.y, z: v.z } };
    }
  }
}

/** Parse a text input for a numeric field, honouring step/min/max. */
export function parseNumericInput(field: FieldSchema, text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === "") return null;
  const value = Number(trimmed);
  if (!Number.isFinite(value)) return null;
  const result = validateFieldValue(field, value);
  return result.ok ? (result.value as number) : null;
}

export function groupFields(fields: readonly FieldSchema[]): { group: string; fields: FieldSchema[] }[] {
  const groups = new Map<string, FieldSchema[]>();
  for (const f of fields) {
    const name = f.group ?? "General";
    const g = groups.get(name);
    if (g) g.push(f); else groups.set(name, [f]);
  }
  return [...groups.entries()].map(([group, fs]) => ({ group, fields: fs }));
}

/** Multi-selection value: common value, or "mixed". */
export function mixedValue<T>(values: readonly T[]): { mixed: boolean; value: T | null } {
  if (values.length === 0) return { mixed: false, value: null };
  const first = values[0] as T;
  const allSame = values.every((v) => JSON.stringify(v) === JSON.stringify(first));
  return allSame ? { mixed: false, value: first } : { mixed: true, value: null };
}

export function getPath(obj: unknown, path: string): unknown {
  let cur: unknown = obj;
  for (const part of path.split(".")) {
    if (typeof cur !== "object" || cur === null) return undefined;
    cur = (cur as Record<string, unknown>)[part];
  }
  return cur;
}

/** Immutable set by dotted path; creates plain objects as needed. */
export function setPath<T extends Record<string, unknown>>(obj: T, path: string, value: unknown): T {
  const parts = path.split(".");
  const [head, ...rest] = parts as [string, ...string[]];
  if (rest.length === 0) return { ...obj, [head]: value };
  const child = obj[head];
  const childObj = typeof child === "object" && child !== null
    ? (child as Record<string, unknown>)
    : {};
  return { ...obj, [head]: setPath(childObj, rest.join("."), value) };
}

export function fieldsChanged(
  schema: readonly FieldSchema[],
  before: Readonly<Record<string, unknown>>,
  after: Readonly<Record<string, unknown>>,
): string[] {
  return schema
    .filter((f) => JSON.stringify(before[f.key]) !== JSON.stringify(after[f.key]))
    .map((f) => f.key);
}

// ----------------------------------------------------------------
// Asset browser (E08)
// ----------------------------------------------------------------

export interface AssetItem {
  id: string;
  name: string;
  kind: string; // mesh | texture | audio | font | script | ...
  bytes: number;
  modifiedMs: number;
  tags?: readonly string[];
  hash?: string;
  missing?: boolean;
}

export interface AssetQuery {
  text?: string;
  kinds?: ReadonlySet<string>;
  tag?: string;
  onlyMissing?: boolean;
  sortBy?: "name" | "size" | "modified" | "kind";
  descending?: boolean;
}

export function queryAssets(assets: readonly AssetItem[], query: AssetQuery): AssetItem[] {
  const text = (query.text ?? "").trim().toLowerCase();
  const filtered = assets.filter((a) => {
    if (query.kinds && query.kinds.size > 0 && !query.kinds.has(a.kind)) return false;
    if (query.tag && !(a.tags ?? []).includes(query.tag)) return false;
    if (query.onlyMissing && !a.missing) return false;
    if (text && !a.name.toLowerCase().includes(text)
      && !(a.tags ?? []).some((t) => t.toLowerCase().includes(text))) return false;
    return true;
  });
  const key = (a: AssetItem): string | number => {
    switch (query.sortBy ?? "name") {
      case "size": return a.bytes;
      case "modified": return a.modifiedMs;
      case "kind": return a.kind;
      default: return a.name.toLowerCase();
    }
  };
  const dir = query.descending ? -1 : 1;
  return filtered.sort((a, b) => {
    const ka = key(a);
    const kb = key(b);
    const cmp = typeof ka === "number" && typeof kb === "number"
      ? ka - kb
      : String(ka).localeCompare(String(kb));
    return cmp * dir || a.name.localeCompare(b.name);
  });
}

export function assetKindCounts(assets: readonly AssetItem[]): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const a of assets) counts[a.kind] = (counts[a.kind] ?? 0) + 1;
  return counts;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = units[0] as string;
  for (let i = 1; i < units.length && value >= 1024; i++) {
    value /= 1024;
    unit = units[i] as string;
  }
  return `${value >= 100 ? Math.round(value) : value.toFixed(1)} ${unit}`;
}

/** Score relink candidates for a missing asset (name/kind/size/hash). */
export function relinkScore(missing: AssetItem, candidate: AssetItem): number {
  let score = 0;
  if (missing.hash && candidate.hash && missing.hash === candidate.hash) score += 100;
  if (missing.name.toLowerCase() === candidate.name.toLowerCase()) score += 50;
  else if (candidate.name.toLowerCase().includes(missing.name.toLowerCase())) score += 15;
  if (missing.kind === candidate.kind) score += 20;
  if (missing.bytes > 0 && candidate.bytes === missing.bytes) score += 10;
  return score;
}
export function bestRelink(
  missing: AssetItem, candidates: readonly AssetItem[], minScore = 40,
): AssetItem | null {
  let best: AssetItem | null = null;
  let bestScore = minScore - 1;
  for (const c of candidates) {
    if (c.id === missing.id || c.missing) continue;
    const s = relinkScore(missing, c);
    if (s > bestScore) { best = c; bestScore = s; }
  }
  return best;
}

/** Duplicate groups by content hash. */
export function duplicateAssets(assets: readonly AssetItem[]): AssetItem[][] {
  const byHash = new Map<string, AssetItem[]>();
  for (const a of assets) {
    if (!a.hash) continue;
    const g = byHash.get(a.hash);
    if (g) g.push(a); else byHash.set(a.hash, [a]);
  }
  return [...byHash.values()].filter((g) => g.length > 1);
}

// ----------------------------------------------------------------
// Material graph model (E06)
// ----------------------------------------------------------------

export type PortType = "float" | "vec2" | "vec3" | "color" | "texture";
export interface GraphPort { name: string; type: PortType }
export interface GraphNode {
  id: string;
  kind: string;
  inputs: readonly GraphPort[];
  outputs: readonly GraphPort[];
}
export interface GraphEdge {
  fromNode: string; fromPort: string; toNode: string; toPort: string;
}

/** Widening rules: float can feed vec/color, color can feed vec3. */
export function portCompatible(from: PortType, to: PortType): boolean {
  if (from === to) return true;
  if (from === "float" && (to === "vec2" || to === "vec3" || to === "color")) return true;
  if (from === "color" && to === "vec3") return true;
  if (from === "vec3" && to === "color") return true;
  return false;
}

export function validateGraph(nodes: readonly GraphNode[], edges: readonly GraphEdge[]): string[] {
  const errors: string[] = [];
  const byId = new Map(nodes.map((n) => [n.id, n]));
  const fedInputs = new Set<string>();
  for (const e of edges) {
    const from = byId.get(e.fromNode);
    const to = byId.get(e.toNode);
    if (!from) { errors.push(`edge from unknown node ${e.fromNode}`); continue; }
    if (!to) { errors.push(`edge to unknown node ${e.toNode}`); continue; }
    const out = from.outputs.find((p) => p.name === e.fromPort);
    const inn = to.inputs.find((p) => p.name === e.toPort);
    if (!out) errors.push(`${e.fromNode} has no output ${e.fromPort}`);
    if (!inn) errors.push(`${e.toNode} has no input ${e.toPort}`);
    if (out && inn && !portCompatible(out.type, inn.type)) {
      errors.push(`type mismatch ${out.type} -> ${inn.type} at ${e.toNode}.${e.toPort}`);
    }
    const inputKey = `${e.toNode}.${e.toPort}`;
    if (fedInputs.has(inputKey)) errors.push(`input ${inputKey} fed twice`);
    fedInputs.add(inputKey);
  }
  if (topoSortGraph(nodes, edges) === null) errors.push("graph has a cycle");
  return errors;
}

/** Kahn topological order (dependencies first); null on cycle. */
export function topoSortGraph(
  nodes: readonly GraphNode[], edges: readonly GraphEdge[],
): string[] | null {
  const indegree = new Map(nodes.map((n) => [n.id, 0]));
  const outgoing = new Map<string, string[]>(nodes.map((n) => [n.id, []]));
  for (const e of edges) {
    if (!indegree.has(e.fromNode) || !indegree.has(e.toNode)) continue;
    indegree.set(e.toNode, (indegree.get(e.toNode) ?? 0) + 1);
    outgoing.get(e.fromNode)?.push(e.toNode);
  }
  const queue = nodes.filter((n) => indegree.get(n.id) === 0).map((n) => n.id).sort();
  const order: string[] = [];
  while (queue.length > 0) {
    const id = queue.shift() as string;
    order.push(id);
    for (const next of outgoing.get(id) ?? []) {
      const d = (indegree.get(next) ?? 0) - 1;
      indegree.set(next, d);
      if (d === 0) {
        queue.push(next);
        queue.sort();
      }
    }
  }
  return order.length === nodes.length ? order : null;
}

/** Nodes that must recompile when `changedId` changes (downstream). */
export function downstreamNodes(edges: readonly GraphEdge[], changedId: string): Set<string> {
  const result = new Set<string>();
  const stack = [changedId];
  while (stack.length > 0) {
    const id = stack.pop() as string;
    for (const e of edges) {
      if (e.fromNode === id && !result.has(e.toNode)) {
        result.add(e.toNode);
        stack.push(e.toNode);
      }
    }
  }
  return result;
}

// ----------------------------------------------------------------
// Rig editor model (E07)
// ----------------------------------------------------------------

export interface Bone {
  id: string;
  name: string;
  parentId: string | null;
  length: number;
}
export function boneChildren(bones: readonly Bone[], parentId: string | null): Bone[] {
  return bones.filter((b) => b.parentId === parentId);
}
export function boneDepth(bones: readonly Bone[], id: string): number {
  const byId = new Map(bones.map((b) => [b.id, b]));
  let depth = 0;
  let cur = byId.get(id);
  const seen = new Set<string>();
  while (cur && cur.parentId !== null && !seen.has(cur.id)) {
    seen.add(cur.id);
    depth++;
    cur = byId.get(cur.parentId);
  }
  return depth;
}
export function validateRig(bones: readonly Bone[]): string[] {
  const errors: string[] = [];
  const ids = new Set<string>();
  for (const b of bones) {
    if (ids.has(b.id)) errors.push(`duplicate bone ${b.id}`);
    ids.add(b.id);
    if (b.length < 0) errors.push(`bone ${b.id} has negative length`);
  }
  for (const b of bones) {
    if (b.parentId !== null && !ids.has(b.parentId)) {
      errors.push(`bone ${b.id} parent ${b.parentId} missing`);
    }
    if (b.parentId === b.id) errors.push(`bone ${b.id} is its own parent`);
  }
  // Cycle check via depth walk with visited set per bone.
  const byId = new Map(bones.map((b) => [b.id, b]));
  for (const b of bones) {
    const seen = new Set<string>();
    let cur: Bone | undefined = b;
    while (cur && cur.parentId !== null) {
      if (seen.has(cur.id)) { errors.push(`cycle through bone ${b.id}`); break; }
      seen.add(cur.id);
      cur = byId.get(cur.parentId);
    }
  }
  return errors;
}

/** Normalize skin weights to sum 1, dropping near-zero influences. */
export function normalizeWeights(
  weights: Readonly<Record<string, number>>, maxInfluences = 4,
): Record<string, number> {
  const entries = Object.entries(weights)
    .filter(([, w]) => w > 1e-6)
    .sort((a, b) => b[1] - a[1])
    .slice(0, Math.max(1, maxInfluences));
  const total = entries.reduce((s, [, w]) => s + w, 0);
  if (total <= 0) return {};
  const out: Record<string, number> = {};
  for (const [id, w] of entries) out[id] = w / total;
  return out;
}

// ----------------------------------------------------------------
// Script diagnostics + console (E09/E10)
// ----------------------------------------------------------------

export type Severity = "error" | "warning" | "info";
export interface Diagnostic {
  severity: Severity;
  message: string;
  line: number;
  column: number;
  code?: string;
}
const SEVERITY_RANK: Record<Severity, number> = { error: 0, warning: 1, info: 2 };
export function sortDiagnostics(diags: readonly Diagnostic[]): Diagnostic[] {
  return [...diags].sort((a, b) =>
    SEVERITY_RANK[a.severity] - SEVERITY_RANK[b.severity]
    || a.line - b.line || a.column - b.column);
}
export function diagnosticCounts(diags: readonly Diagnostic[]): Record<Severity, number> {
  const counts: Record<Severity, number> = { error: 0, warning: 0, info: 0 };
  for (const d of diags) counts[d.severity]++;
  return counts;
}

export interface LogEntry { atMs: number; level: Severity | "debug"; text: string; source?: string }
export class LogBuffer {
  private entries: LogEntry[] = [];
  constructor(private capacity = 500) {
    this.capacity = Math.max(1, capacity);
  }
  push(entry: LogEntry): void {
    this.entries.push(entry);
    if (this.entries.length > this.capacity) {
      this.entries.splice(0, this.entries.length - this.capacity);
    }
  }
  all(): LogEntry[] { return [...this.entries]; }
  filter(levels: ReadonlySet<string>, text = ""): LogEntry[] {
    const q = text.trim().toLowerCase();
    return this.entries.filter((e) =>
      levels.has(e.level) && (q === "" || e.text.toLowerCase().includes(q)));
  }
  clear(): void { this.entries = []; }
  get size(): number { return this.entries.length; }
}

// ----------------------------------------------------------------
// Review threads (E17)
// ----------------------------------------------------------------

export interface ReviewComment {
  id: string;
  author: string;
  text: string;
  atMs: number;
  frame?: number;
  nodeId?: string;
  resolved?: boolean;
  replies?: readonly ReviewComment[];
}
export function openThreads(comments: readonly ReviewComment[]): ReviewComment[] {
  return comments.filter((c) => !c.resolved);
}
export function threadCounts(comments: readonly ReviewComment[]): { open: number; resolved: number; total: number } {
  const resolved = comments.filter((c) => c.resolved).length;
  return { open: comments.length - resolved, resolved, total: comments.length };
}
export function commentsAtFrame(
  comments: readonly ReviewComment[], frame: number, tolerance = 0,
): ReviewComment[] {
  return comments.filter(
    (c) => c.frame !== undefined && Math.abs(c.frame - frame) <= tolerance,
  );
}
/** Comments whose anchor node was deleted — need re-anchoring. */
export function orphanedComments(
  comments: readonly ReviewComment[], existingNodeIds: ReadonlySet<string>,
): ReviewComment[] {
  return comments.filter((c) => c.nodeId !== undefined && !existingNodeIds.has(c.nodeId));
}
export function resolveThread(
  comments: readonly ReviewComment[], id: string, resolved = true,
): ReviewComment[] {
  return comments.map((c) => (c.id === id ? { ...c, resolved } : c));
}
