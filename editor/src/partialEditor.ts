// Waves 4/16/17/18 editor partials, pure DOM-free logic (Phase A).
// Model half of: gizmo pointer-drag wiring, RM-1512..1517 debug
// modes, RM-1522 multi-view quad, RM-1540 screenshot golden,
// RM-1541 dense-scene budget, RM-1551 store transport client,
// RM-1554 live shortcut handler, RM-1556 schema inspector,
// RM-1557 asset thumbnails/tags/favorites, RM-1560 material
// graph editor, RM-1562 LSP completion/goto, RM-1563 REPL
// console, RM-1567 recovery side-by-side, RM-1568 search
// params/scripts, RM-1570 batch apply, RM-1572 drag/drop kinds,
// RM-1573 clipboard/instance/replace, RM-1574 prefab override
// diff, RM-1575 re-dock, RM-1577 keyboard navigation, RM-1580
// plugin panel messages, RM-1582 approval gating, RM-1584 diff
// merge, RM-1587 progress, RM-1588 health, RM-1589 templates,
// RM-1647 engine-rendered previews. Real display = user verdict.

export interface Vec2 { x: number; y: number }
export const clamp = (v: number, lo: number, hi: number): number =>
  Math.min(hi, Math.max(lo, v));

// --- Gizmo pointer-drag wiring state machine ---
export type GizmoHandle = "x" | "y" | "z" | "xy" | "yz" | "xz" | "uniform";
export interface GizmoDrag {
  handle: GizmoHandle; startPointer: Vec2; startValue: number;
  currentValue: number; active: boolean; cancelled: boolean;
}
export function gizmoDragStart(handle: GizmoHandle, pointer: Vec2, value: number): GizmoDrag {
  return { handle, startPointer: pointer, startValue: value, currentValue: value, active: true, cancelled: false };
}
export function gizmoDragMove(d: GizmoDrag, pointer: Vec2, pixelsPerUnit: number, snap: number): GizmoDrag {
  if (!d.active) return d;
  const axis = d.handle === "y" || d.handle === "yz" ? -(pointer.y - d.startPointer.y)
    : pointer.x - d.startPointer.x;
  let v = d.startValue + axis / Math.max(1, pixelsPerUnit);
  if (snap > 0) v = Math.round(v / snap) * snap;
  return { ...d, currentValue: v };
}
export function gizmoDragEnd(d: GizmoDrag, commit: boolean): { value: number; undoable: boolean } {
  return commit && d.active
    ? { value: d.currentValue, undoable: d.currentValue !== d.startValue }
    : { value: d.startValue, undoable: false };
}
export function gizmoHitTest(pointer: Vec2, handles: { id: GizmoHandle; at: Vec2; radius: number }[]): GizmoHandle | null {
  let best: GizmoHandle | null = null; let bestDist = Infinity;
  for (const h of handles) {
    const dist = Math.hypot(pointer.x - h.at.x, pointer.y - h.at.y);
    if (dist <= h.radius && dist < bestDist) { best = h.id; bestDist = dist; }
  }
  return best;
}

// --- RM-1512..1517 / 1522 / 1540 / 1541 viewport ---
export const DEBUG_MODES = ["lit", "wireframe", "normals", "depth", "overdraw", "uv", "lighting_only"] as const;
export type DebugMode = (typeof DEBUG_MODES)[number];
export function debugModePass(mode: DebugMode): string {
  return mode === "lit" ? "final" : `debug_${mode}`;
}
export interface QuadView { id: string; x: number; y: number; w: number; h: number; camera: string }
export function quadLayout(width: number, height: number): QuadView[] {
  const hw = Math.floor(width / 2); const hh = Math.floor(height / 2);
  return [
    { id: "persp", x: 0, y: 0, w: hw, h: hh, camera: "perspective" },
    { id: "top", x: hw, y: 0, w: width - hw, h: hh, camera: "top" },
    { id: "front", x: 0, y: hh, w: hw, h: height - hh, camera: "front" },
    { id: "side", x: hw, y: hh, w: width - hw, h: height - hh, camera: "side" },
  ];
}
export function screenshotGoldenDiff(a: number[], b: number[], tol: number): { pass: boolean; maxDelta: number } {
  if (a.length !== b.length) return { pass: false, maxDelta: Infinity };
  const maxDelta = a.reduce((m, v, i) => Math.max(m, Math.abs(v - b[i])), 0);
  return { pass: maxDelta <= tol, maxDelta };
}
export function denseSceneBudget(nodes: number, draws: number, frameMs: number): string[] {
  const issues: string[] = [];
  if (nodes > 5000) issues.push(`nodes ${nodes} over 5000 budget`);
  if (draws > 1000) issues.push(`draws ${draws} over 1000 budget`);
  if (frameMs > 16.7) issues.push(`frame ${frameMs.toFixed(1)}ms over 60fps budget`);
  return issues;
}

// --- RM-1551 store transport client ---
export interface TransportClient { seq: number; pending: Map<number, string>; connected: boolean }
export function transportSend(c: TransportClient, kind: string): { client: TransportClient; seq: number } {
  const seq = c.seq + 1;
  const pending = new Map(c.pending); pending.set(seq, kind);
  return { client: { ...c, seq, pending }, seq };
}
export function transportAck(c: TransportClient, seq: number): TransportClient {
  const pending = new Map(c.pending); pending.delete(seq);
  return { ...c, pending };
}
export function transportResend(c: TransportClient): number[] {
  return [...c.pending.keys()].sort((a, b) => a - b);
}

// --- RM-1554 live shortcut handler from rebind map ---
export function shortcutFor(bindings: Record<string, string>, key: string, ctrl: boolean, shift: boolean): string | null {
  const combo = `${ctrl ? "ctrl+" : ""}${shift ? "shift+" : ""}${key.toLowerCase()}`;
  return bindings[combo] ?? null;
}
export function shortcutConflicts(bindings: Record<string, string>): string[] {
  const seen = new Map<string, string>(); const out: string[] = [];
  for (const [combo, action] of Object.entries(bindings)) {
    const prev = seen.get(action);
    if (prev && prev !== combo) out.push(`${action}: ${prev} and ${combo}`);
    seen.set(action, combo);
  }
  return out;
}

// --- RM-1556 schema-generated inspector ---
export interface FieldSchema { name: string; type: "number" | "string" | "bool" | "color" | "enum"; min?: number; max?: number; options?: string[] }
export function inspectorFields(schema: FieldSchema[], values: Record<string, unknown>): { name: string; value: unknown; error: string | null }[] {
  return schema.map((f) => {
    const value = values[f.name];
    let error: string | null = null;
    if (f.type === "number" && typeof value === "number") {
      if (f.min !== undefined && value < f.min) error = `${f.name} below ${f.min}`;
      if (f.max !== undefined && value > f.max) error = `${f.name} above ${f.max}`;
    }
    if (f.type === "enum" && f.options && !f.options.includes(String(value))) error = `${f.name} not in options`;
    return { name: f.name, value, error };
  });
}

// --- RM-1557 asset browser ---
export interface AssetItem { id: string; name: string; tags: string[]; favorite: boolean; thumbHash: string | null }
export function assetFilter(items: AssetItem[], query: string, tag: string | null, favoritesOnly: boolean): AssetItem[] {
  const q = query.toLowerCase();
  return items.filter((a) => (!q || a.name.toLowerCase().includes(q))
    && (!tag || a.tags.includes(tag)) && (!favoritesOnly || a.favorite));
}
export function assetThumbState(a: AssetItem): "ready" | "placeholder" {
  return a.thumbHash ? "ready" : "placeholder";
}

// --- RM-1560 material graph editor model ---
export interface GraphNode { id: string; kind: string; x: number; y: number; inputs: string[] }
export function graphAddEdge(nodes: GraphNode[], from: string, to: string): { nodes: GraphNode[]; error: string | null } {
  if (from === to) return { nodes, error: "self edge" };
  const target = nodes.find((n) => n.id === to);
  if (!target || !nodes.some((n) => n.id === from)) return { nodes, error: "unknown node" };
  if (target.inputs.includes(from)) return { nodes, error: "duplicate edge" };
  // Cycle check: from must not (transitively) depend on to.
  const deps = (id: string, seen: Set<string>): boolean => {
    if (id === to) return true;
    if (seen.has(id)) return false;
    seen.add(id);
    const n = nodes.find((x) => x.id === id);
    return n ? n.inputs.some((i) => deps(i, seen)) : false;
  };
  if (deps(from, new Set())) return { nodes, error: "cycle" };
  return { nodes: nodes.map((n) => (n.id === to ? { ...n, inputs: [...n.inputs, from] } : n)), error: null };
}
export function graphLayout(nodes: GraphNode[]): GraphNode[] {
  const depth = (id: string, seen: Set<string>): number => {
    const n = nodes.find((x) => x.id === id);
    if (!n || n.inputs.length === 0 || seen.has(id)) return 0;
    seen.add(id);
    return 1 + Math.max(...n.inputs.map((i) => depth(i, seen)));
  };
  const perDepth = new Map<number, number>();
  return nodes.map((n) => {
    const d = depth(n.id, new Set());
    const row = perDepth.get(d) ?? 0; perDepth.set(d, row + 1);
    return { ...n, x: d * 220, y: row * 120 };
  });
}

// --- RM-1562/1563 LSP + REPL console ---
export function completionFilter(items: string[], prefix: string): string[] {
  const p = prefix.toLowerCase();
  return items.filter((i) => i.toLowerCase().startsWith(p)).sort();
}
export function gotoDefinition(symbols: { name: string; line: number }[], name: string): number | null {
  return symbols.find((s) => s.name === name)?.line ?? null;
}
export interface ReplLine { input: string; output: string; ok: boolean }
export function replHistory(lines: ReplLine[], max: number): string[] {
  return lines.slice(-max).map((l) => l.input);
}

// --- RM-1567 recovery side-by-side / 1568 search / 1570 batch ---
export function recoveryDiff(saved: Record<string, string>, recovered: Record<string, string>): { key: string; saved: string | null; recovered: string | null }[] {
  const keys = new Set([...Object.keys(saved), ...Object.keys(recovered)]);
  return [...keys].sort().filter((k) => saved[k] !== recovered[k])
    .map((k) => ({ key: k, saved: saved[k] ?? null, recovered: recovered[k] ?? null }));
}
export interface SearchHit { kind: string; id: string; label: string }
export function searchAll(index: SearchHit[], query: string): SearchHit[] {
  const q = query.toLowerCase();
  const rank: Record<string, number> = { entity: 0, parameter: 1, script: 2, asset: 3, comment: 4 };
  return index.filter((h) => h.label.toLowerCase().includes(q))
    .sort((a, b) => (rank[a.kind] ?? 9) - (rank[b.kind] ?? 9));
}
export function batchApplyPreview<T>(items: T[], apply: (item: T) => string): { changes: string[]; count: number } {
  const changes = items.map(apply);
  return { changes, count: changes.length };
}

// --- RM-1572/1573/1574 drag-drop, clipboard, prefab diff ---
export function dropKind(fileName: string): "asset" | "scene" | "preset" | "package" | "unknown" {
  const ext = fileName.split(".").pop()?.toLowerCase() ?? "";
  if (["glb", "gltf", "obj", "png", "jpg", "wav", "mp3"].includes(ext)) return "asset";
  if (["ron", "scene"].includes(ext)) return "scene";
  if (["preset", "material"].includes(ext)) return "preset";
  if (["tar", "usdz", "zip"].includes(ext)) return "package";
  return "unknown";
}
export function clipboardOps(): string[] { return ["copy", "cut", "paste", "paste_instance", "replace_with_clipboard"]; }
export function prefabOverrideDiff(base: Record<string, string>, instance: Record<string, string>): string[] {
  return Object.keys(instance).filter((k) => base[k] !== instance[k]).sort();
}

// --- RM-1575 re-dock / 1577 keyboard nav / 1580 plugin panels ---
export type DockZone = "left" | "right" | "bottom" | "center" | "floating";
export function redock(layout: Record<string, DockZone>, panel: string, zone: DockZone): Record<string, DockZone> {
  return { ...layout, [panel]: zone };
}
export function keyboardNavOrder(panels: string[], current: string, dir: 1 | -1): string {
  if (panels.length === 0) return current;
  const i = panels.indexOf(current);
  const next = i < 0 ? 0 : (i + dir + panels.length) % panels.length;
  return panels[next];
}
export function pluginPanelMessage(panelId: string, type: string, payload: unknown): { ok: boolean; reason: string } {
  if (!panelId || !type) return { ok: false, reason: "panel/type required" };
  if (type === "eval" || type === "exec") return { ok: false, reason: "code execution refused in declarative panels" };
  void payload;
  return { ok: true, reason: "declarative message accepted" };
}

// --- RM-1582/1584/1587/1588/1589/1647 ---
export function approvalNeeded(action: string, expensive: boolean): boolean {
  return expensive || ["project_save_as_overwrite", "render_frames_overwrite", "export_overwrite"].includes(action);
}
export function mergeResolve(base: string, ours: string, theirs: string): { value: string | null; conflict: boolean } {
  if (ours === theirs) return { value: ours, conflict: false };
  if (ours === base) return { value: theirs, conflict: false };
  if (theirs === base) return { value: ours, conflict: false };
  return { value: null, conflict: true };
}
export function progressLabel(kind: string, done: number, total: number): string {
  const pct = total > 0 ? Math.round((done / total) * 100) : 0;
  return `${kind}: ${done}/${total} (${pct}%)`;
}
export function healthSummary(sources: { name: string; issues: number }[]): { total: number; worst: string | null } {
  const total = sources.reduce((s, x) => s + x.issues, 0);
  const worst = sources.length ? [...sources].sort((a, b) => b.issues - a.issues)[0].name : null;
  return { total, worst: total > 0 ? worst : null };
}
export function templateStarters(): string[] {
  return ["blank", "dialogue", "product", "3d_scene", "rigging", "social_reels", "social_square"];
}
export function previewSource(engineRendered: boolean): "engine" | "placeholder" {
  return engineRendered ? "engine" : "placeholder";
}
export function captionSafeGuide(w: number, h: number, margin: number): { x: number; y: number; w: number; h: number } {
  const m = clamp(margin, 0, 0.25);
  return { x: w * m, y: h * m, w: w * (1 - 2 * m), h: h * (1 - 2 * m) };
}
