// Plan 3 Domain E pack — E14 Workspace/layout, E13 Autosave/
// recovery decisions, E19 Plugin UI registration, E18 editor
// performance budgets, E20 opt-in telemetry sanitizing.
// Pure model code: persistence and rendering stay with the app.

import { clamp } from "./packViewport";

// ----------------------------------------------------------------
// Dock tree (E14)
// ----------------------------------------------------------------

export type DockNode =
  | { type: "tabs"; id: string; panels: readonly string[]; active: string }
  | { type: "split"; id: string; direction: "row" | "column"; ratio: number; a: DockNode; b: DockNode };

export const tabsNode = (id: string, panels: readonly string[], active?: string): DockNode =>
  ({ type: "tabs", id, panels, active: active ?? panels[0] ?? "" });

export function splitNode(
  id: string, direction: "row" | "column", ratio: number, a: DockNode, b: DockNode,
): DockNode {
  return { type: "split", id, direction, ratio: clamp(ratio, 0.05, 0.95), a, b };
}

export function collectPanels(node: DockNode): string[] {
  return node.type === "tabs" ? [...node.panels] : [...collectPanels(node.a), ...collectPanels(node.b)];
}

export function findTabs(node: DockNode, panelId: string): Extract<DockNode, { type: "tabs" }> | null {
  if (node.type === "tabs") return node.panels.includes(panelId) ? node : null;
  return findTabs(node.a, panelId) ?? findTabs(node.b, panelId);
}

/** Immutable map over the tree; return null to remove a node. */
function mapTree(node: DockNode, fn: (n: DockNode) => DockNode | null): DockNode | null {
  const mapped = fn(node);
  if (mapped === null) return null;
  if (mapped.type === "tabs") return mapped;
  const a = mapTree(mapped.a, fn);
  const b = mapTree(mapped.b, fn);
  if (a === null) return b;
  if (b === null) return a;
  return { ...mapped, a, b };
}

export function activatePanel(root: DockNode, panelId: string): DockNode {
  return mapTree(root, (n) =>
    n.type === "tabs" && n.panels.includes(panelId) ? { ...n, active: panelId } : n) ?? root;
}

export function removePanel(root: DockNode, panelId: string): DockNode | null {
  return mapTree(root, (n) => {
    if (n.type !== "tabs" || !n.panels.includes(panelId)) return n;
    const panels = n.panels.filter((p) => p !== panelId);
    if (panels.length === 0) return null;
    return { ...n, panels, active: n.active === panelId ? (panels[0] as string) : n.active };
  });
}

/** Move a panel into the tab group that currently holds `targetPanelId`. */
export function movePanelToTabs(root: DockNode, panelId: string, targetPanelId: string): DockNode {
  if (panelId === targetPanelId) return root;
  const without = removePanel(root, panelId);
  if (without === null) return root;
  if (!findTabs(without, targetPanelId)) return root;
  return mapTree(without, (n) =>
    n.type === "tabs" && n.panels.includes(targetPanelId)
      ? { ...n, panels: [...n.panels, panelId], active: panelId }
      : n) ?? root;
}

export function resizeSplit(root: DockNode, splitId: string, ratio: number): DockNode {
  return mapTree(root, (n) =>
    n.type === "split" && n.id === splitId ? { ...n, ratio: clamp(ratio, 0.05, 0.95) } : n) ?? root;
}

export interface LayoutIssue { code: string; message: string }
export function validateLayout(root: DockNode, knownPanels: ReadonlySet<string>): LayoutIssue[] {
  const issues: LayoutIssue[] = [];
  const seen = new Set<string>();
  for (const panel of collectPanels(root)) {
    if (seen.has(panel)) issues.push({ code: "duplicate-panel", message: `panel ${panel} appears twice` });
    seen.add(panel);
    if (!knownPanels.has(panel)) issues.push({ code: "unknown-panel", message: `unknown panel ${panel}` });
  }
  const walk = (n: DockNode): void => {
    if (n.type === "tabs") {
      if (n.panels.length === 0) issues.push({ code: "empty-tabs", message: `tab group ${n.id} is empty` });
      if (n.panels.length > 0 && !n.panels.includes(n.active)) {
        issues.push({ code: "bad-active", message: `active ${n.active} not in ${n.id}` });
      }
    } else {
      if (n.ratio < 0.05 || n.ratio > 0.95) {
        issues.push({ code: "bad-ratio", message: `split ${n.id} ratio ${n.ratio}` });
      }
      walk(n.a); walk(n.b);
    }
  };
  walk(root);
  return issues;
}

export function serializeLayout(root: DockNode): string {
  return JSON.stringify({ version: 1, root });
}

export function deserializeLayout(text: string): DockNode | null {
  try {
    const parsed = JSON.parse(text) as { version?: unknown; root?: unknown };
    if (parsed.version !== 1) return null;
    return isDockNode(parsed.root) ? parsed.root : null;
  } catch {
    return null;
  }
}

function isDockNode(value: unknown): value is DockNode {
  if (typeof value !== "object" || value === null) return false;
  const n = value as Record<string, unknown>;
  if (n.type === "tabs") {
    return typeof n.id === "string" && Array.isArray(n.panels)
      && n.panels.every((p) => typeof p === "string") && typeof n.active === "string";
  }
  if (n.type === "split") {
    return typeof n.id === "string"
      && (n.direction === "row" || n.direction === "column")
      && typeof n.ratio === "number" && isDockNode(n.a) && isDockNode(n.b);
  }
  return false;
}

/** Panels added/removed between two layouts (for preset diffs). */
export function layoutDiff(a: DockNode, b: DockNode): { added: string[]; removed: string[] } {
  const inA = new Set(collectPanels(a));
  const inB = new Set(collectPanels(b));
  return {
    added: [...inB].filter((p) => !inA.has(p)),
    removed: [...inA].filter((p) => !inB.has(p)),
  };
}

export type Breakpoint = "compact" | "medium" | "wide";
export function breakpointForWidth(widthPx: number): Breakpoint {
  if (widthPx < 720) return "compact";
  if (widthPx < 1280) return "medium";
  return "wide";
}
/** Panels to auto-hide at a breakpoint, lowest priority first. */
export function panelsToHide(
  panelsByPriority: readonly string[], breakpoint: Breakpoint,
): string[] {
  if (breakpoint === "wide") return [];
  const keep = breakpoint === "medium" ? 4 : 2;
  return panelsByPriority.slice(keep);
}

// ----------------------------------------------------------------
// Autosave + recovery (E13)
// ----------------------------------------------------------------

export interface AutosavePolicy {
  intervalMs: number;
  idleMs: number;      // save only after this much inactivity
  maxDirtyMs: number;  // but never wait longer than this
}
export const DEFAULT_AUTOSAVE: AutosavePolicy = {
  intervalMs: 30_000, idleMs: 2_000, maxDirtyMs: 120_000,
};

export function shouldAutosave(
  policy: AutosavePolicy,
  state: { dirtySinceMs: number | null; lastEditMs: number; lastSaveMs: number; nowMs: number },
): boolean {
  if (state.dirtySinceMs === null) return false;
  if (state.nowMs - state.lastSaveMs < policy.intervalMs
    && state.nowMs - state.dirtySinceMs < policy.maxDirtyMs) return false;
  const idle = state.nowMs - state.lastEditMs >= policy.idleMs;
  const overdue = state.nowMs - state.dirtySinceMs >= policy.maxDirtyMs;
  return idle || overdue;
}

export interface RecoveryCandidate {
  path: string;
  savedAtMs: number;
  bytes: number;
  hashOk: boolean;
  dirty: boolean;
}
/** Rank recovery candidates: valid hash first, then newest. */
export function rankRecovery(candidates: readonly RecoveryCandidate[]): RecoveryCandidate[] {
  return [...candidates]
    .filter((c) => c.bytes > 0)
    .sort((a, b) =>
      Number(b.hashOk) - Number(a.hashOk)
      || Number(b.dirty) - Number(a.dirty)
      || b.savedAtMs - a.savedAtMs);
}

export function recoveryPrompt(c: RecoveryCandidate, projectSavedAtMs: number): string {
  const newer = c.savedAtMs > projectSavedAtMs;
  return newer
    ? `Unsaved work from ${new Date(c.savedAtMs).toISOString()} is newer than the project file. Restore it?`
    : `A recovery copy from ${new Date(c.savedAtMs).toISOString()} exists. Restore it?`;
}

// ----------------------------------------------------------------
// Plugin UI registration (E19)
// ----------------------------------------------------------------

export interface PluginPanel {
  pluginId: string;
  panelId: string;
  title: string;
  capabilities: readonly string[];
  apiVersion: number;
}
export const PLUGIN_UI_API_VERSION = 1;
const ALLOWED_CAPABILITIES = new Set(["read-scene", "edit-scene", "render-preview", "network"]);

export function validatePluginPanel(
  panel: PluginPanel, existingPanelIds: ReadonlySet<string>,
): string[] {
  const errors: string[] = [];
  if (!/^[a-z0-9][a-z0-9-]*$/.test(panel.pluginId)) errors.push("pluginId must be kebab-case");
  if (!/^[a-z0-9][a-z0-9-]*$/.test(panel.panelId)) errors.push("panelId must be kebab-case");
  if (existingPanelIds.has(panel.panelId)) errors.push(`panel ${panel.panelId} already registered`);
  if (panel.title.trim() === "") errors.push("title is required");
  if (panel.apiVersion !== PLUGIN_UI_API_VERSION) {
    errors.push(`apiVersion ${panel.apiVersion} != supported ${PLUGIN_UI_API_VERSION}`);
  }
  for (const cap of panel.capabilities) {
    if (!ALLOWED_CAPABILITIES.has(cap)) errors.push(`unknown capability ${cap}`);
  }
  return errors;
}

// ----------------------------------------------------------------
// Performance budgets (E18)
// ----------------------------------------------------------------

export function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = clamp(Math.ceil((p / 100) * sorted.length) - 1, 0, sorted.length - 1);
  return sorted[idx] as number;
}

export interface FrameStats { count: number; meanMs: number; p50Ms: number; p95Ms: number; maxMs: number; overBudget: number }
export function frameStats(frameMs: readonly number[], budgetMs = 16.7): FrameStats {
  if (frameMs.length === 0) {
    return { count: 0, meanMs: 0, p50Ms: 0, p95Ms: 0, maxMs: 0, overBudget: 0 };
  }
  return {
    count: frameMs.length,
    meanMs: frameMs.reduce((s, v) => s + v, 0) / frameMs.length,
    p50Ms: percentile(frameMs, 50),
    p95Ms: percentile(frameMs, 95),
    maxMs: Math.max(...frameMs),
    overBudget: frameMs.filter((v) => v > budgetMs).length,
  };
}

/** Degrade preview quality when p95 stays over budget. */
export function suggestQualityTier(stats: FrameStats): "full" | "half" | "quarter" {
  if (stats.p95Ms <= 16.7) return "full";
  if (stats.p95Ms <= 33.4) return "half";
  return "quarter";
}

/** Bounded LRU for preview thumbnails etc. */
export class LruCache<K, V> {
  private map = new Map<K, V>();
  constructor(private capacity: number) {
    this.capacity = Math.max(1, capacity);
  }
  get(key: K): V | undefined {
    const value = this.map.get(key);
    if (value === undefined) return undefined;
    this.map.delete(key);
    this.map.set(key, value);
    return value;
  }
  set(key: K, value: V): void {
    this.map.delete(key);
    this.map.set(key, value);
    while (this.map.size > this.capacity) {
      const oldest = this.map.keys().next().value as K;
      this.map.delete(oldest);
    }
  }
  get size(): number { return this.map.size; }
  has(key: K): boolean { return this.map.has(key); }
  clear(): void { this.map.clear(); }
}

// ----------------------------------------------------------------
// Telemetry sanitizing (E20) — opt-in, no content leakage
// ----------------------------------------------------------------

export interface TelemetryEvent { name: string; props: Record<string, string | number | boolean> }
const SAFE_PROP = /^[a-z][a-z0-9_]*$/;
const CONTENT_KEYS = new Set(["path", "name", "title", "text", "project", "scene", "file", "user", "email"]);

/** Drop any prop that could carry user content; cap string length. */
export function sanitizeTelemetry(event: TelemetryEvent): TelemetryEvent {
  const props: Record<string, string | number | boolean> = {};
  for (const [key, value] of Object.entries(event.props)) {
    if (!SAFE_PROP.test(key) || CONTENT_KEYS.has(key)) continue;
    if (typeof value === "string") {
      if (value.length > 32 || /[/\\]/.test(value)) continue;
      props[key] = value;
    } else if (typeof value === "number" && Number.isFinite(value)) {
      props[key] = value;
    } else if (typeof value === "boolean") {
      props[key] = value;
    }
  }
  return { name: event.name.replace(/[^a-z0-9_.-]/gi, "_").slice(0, 64), props };
}

export function telemetryAllowed(optIn: boolean, event: TelemetryEvent): TelemetryEvent | null {
  return optIn ? sanitizeTelemetry(event) : null;
}
