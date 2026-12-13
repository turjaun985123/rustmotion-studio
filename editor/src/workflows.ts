// Wave 17 editor workflow cockpit: pure logic, no React.
//
// Everything here is deterministic data-in/data-out so the whole
// cockpit surface (command recents/favorites, shortcut bindings,
// dockable layout, themes, project search, batch planning,
// clipboard, prefab overrides, undo history, render queue, agent
// feed + approvals, health, structured errors, declarative plugin
// panels, onboarding, invariants, accessibility helpers) is
// unit-testable without a DOM. App/panels wire these models to
// the store; nothing here mutates a project or runs code.

import { fuzzyScore } from "./commands";
import type { Project, Selection } from "./types";

// ---- small helpers -------------------------------------------------

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parseJson(text: string | null | undefined): unknown {
  if (!text) return null;
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return null;
  }
}

function cleanIdList(value: unknown, cap: number): string[] {
  if (!Array.isArray(value)) return [];
  const out: string[] = [];
  for (const item of value) {
    if (typeof item === "string" && item.length > 0 && !out.includes(item)) {
      out.push(item);
      if (out.length >= cap) break;
    }
  }
  return out;
}

function stableStringify(value: unknown): string {
  if (value === null || typeof value !== "object") return JSON.stringify(value) ?? "null";
  if (Array.isArray(value)) return `[${value.map(stableStringify).join(",")}]`;
  const entries = Object.entries(value as Record<string, unknown>)
    .filter(([, v]) => v !== undefined)
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  return `{${entries.map(([k, v]) => `${JSON.stringify(k)}:${stableStringify(v)}`).join(",")}}`;
}

// ---- command recents / favorites ------------------------------------

export interface RecentUse {
  id: string;
  at: number;
  count: number;
}

export interface CommandUsage {
  favorites: string[];
  recents: RecentUse[];
}

export const RECENTS_CAP = 12;

export function emptyUsage(): CommandUsage {
  return { favorites: [], recents: [] };
}

export function recordCommandUse(
  usage: CommandUsage,
  id: string,
  at: number,
  cap = RECENTS_CAP,
): CommandUsage {
  if (!id) return usage;
  const existing = usage.recents.find((r) => r.id === id);
  const recents: RecentUse[] = [
    { id, at, count: (existing?.count ?? 0) + 1 },
    ...usage.recents.filter((r) => r.id !== id),
  ].slice(0, Math.max(1, cap));
  return { favorites: [...usage.favorites], recents };
}

export function toggleFavorite(usage: CommandUsage, id: string): CommandUsage {
  if (!id) return usage;
  const favorites = usage.favorites.includes(id)
    ? usage.favorites.filter((f) => f !== id)
    : [...usage.favorites, id];
  return { favorites, recents: [...usage.recents] };
}

export function isFavorite(usage: CommandUsage, id: string): boolean {
  return usage.favorites.includes(id);
}

/** Command ids worth surfacing for a selection kind / bottom tab.
 * Order matters: earlier = stronger suggestion. */
const CONTEXT_SUGGESTIONS: Record<string, string[]> = {
  action: ["split", "duplicate", "delete", "show-animation", "show-keyframes"],
  audio: ["split", "duplicate", "delete"],
  dialogue: ["split", "duplicate", "delete", "show-character", "show-script"],
  cue: ["split", "duplicate", "delete"],
  layer: ["split", "duplicate", "delete"],
  camera: ["show-viewport", "preview"],
  object: ["show-viewport", "duplicate", "delete", "look"],
  character: ["show-character", "show-rig", "duplicate", "delete"],
  node: ["show-viewport", "duplicate", "delete"],
  scene: ["add-scene", "add-marker"],
  marker: ["show-markers", "prev-marker", "next-marker", "toggle-loop"],
  region: ["show-markers", "toggle-loop"],
  look: ["look", "lights", "export"],
  lights: ["lights", "look", "preview"],
  viewport: ["show-viewport", "preview", "add-marker"],
  animation: ["show-animation", "show-keyframes", "play-pause"],
  keyframes: ["show-keyframes", "show-animation"],
  rig: ["show-rig", "show-character"],
  characterActing: ["show-character", "show-rig"],
  simulation: ["show-simulation", "preview"],
  comments: ["show-comments", "review-report", "toggle-review"],
  script: ["show-script", "validate"],
  cockpit: ["export", "validate", "shortcuts", "show-activity"],
};

export function contextSuggestions(
  selectionKind: string | null | undefined,
  tab: string | null | undefined,
): string[] {
  const out: string[] = [];
  for (const key of [selectionKind, tab]) {
    if (!key) continue;
    for (const id of CONTEXT_SUGGESTIONS[key] ?? []) {
      if (!out.includes(id)) out.push(id);
    }
  }
  return out;
}

export interface RankContext {
  selectionKind?: string | null;
  tab?: string | null;
}

/**
 * Ranked palette ordering for an empty query: favorites first
 * (in the order they were starred), then recents by recency,
 * then context suggestions for the current selection/tab, then
 * the registry order. Stable and total: every command appears
 * exactly once.
 */
export function rankCommands<T extends { id: string }>(
  commands: T[],
  usage: CommandUsage,
  context: RankContext = {},
): T[] {
  const suggestions = contextSuggestions(context.selectionKind, context.tab);
  const score = (id: string, index: number): number => {
    let s = -index; // registry order as the base tiebreak
    const fav = usage.favorites.indexOf(id);
    if (fav >= 0) s += 100_000 - fav * 100;
    const recent = usage.recents.findIndex((r) => r.id === id);
    if (recent >= 0) s += 10_000 - recent * 100;
    const suggestion = suggestions.indexOf(id);
    if (suggestion >= 0) s += 1_000 - suggestion * 10;
    return s;
  };
  return commands
    .map((command, index) => ({ command, score: score(command.id, index) }))
    .sort((a, b) => b.score - a.score)
    .map((entry) => entry.command);
}

export function serializeUsage(usage: CommandUsage): string {
  return JSON.stringify({ version: 1, favorites: usage.favorites, recents: usage.recents });
}

export function parseUsage(text: string | null | undefined): CommandUsage {
  const raw = parseJson(text);
  if (!isRecord(raw)) return emptyUsage();
  const favorites = cleanIdList(raw.favorites, 64);
  const recents: RecentUse[] = [];
  if (Array.isArray(raw.recents)) {
    for (const item of raw.recents) {
      if (!isRecord(item)) continue;
      if (typeof item.id !== "string" || item.id.length === 0) continue;
      if (recents.some((r) => r.id === item.id)) continue;
      recents.push({
        id: item.id,
        at: typeof item.at === "number" && Number.isFinite(item.at) ? item.at : 0,
        count:
          typeof item.count === "number" && Number.isFinite(item.count)
            ? Math.max(1, Math.floor(item.count))
            : 1,
      });
      if (recents.length >= RECENTS_CAP) break;
    }
  }
  return { favorites, recents };
}

// ---- shortcut bindings ------------------------------------------------

export interface ParsedBinding {
  modifiers: string[]; // canonical order: ctrl, alt, shift, meta
  key: string; // lower-case single key or named key
}

const MODIFIER_ORDER = ["ctrl", "alt", "shift", "meta"] as const;
const MODIFIER_ALIASES: Record<string, string> = {
  ctrl: "ctrl",
  control: "ctrl",
  alt: "alt",
  option: "alt",
  shift: "shift",
  meta: "meta",
  cmd: "meta",
  command: "meta",
  super: "meta",
  win: "meta",
};
const NAMED_KEYS = new Set([
  "space", "enter", "escape", "esc", "tab", "delete", "backspace",
  "arrowup", "arrowdown", "arrowleft", "arrowright", "home", "end",
  "pageup", "pagedown", "insert",
]);

/** Parse "Ctrl+Shift+Z" / "cmd+k" / "?" / "Delete" into canonical
 * form. Returns null for anything unusable (empty, modifier-only,
 * two non-modifier keys, unknown multi-char key). */
export function parseBinding(text: string): ParsedBinding | null {
  const parts = text
    .split("+")
    .map((p) => p.trim().toLowerCase())
    .filter((p) => p.length > 0);
  if (parts.length === 0) return null;
  const modifiers = new Set<string>();
  let key: string | null = null;
  for (const part of parts) {
    const modifier = MODIFIER_ALIASES[part];
    if (modifier) {
      modifiers.add(modifier);
      continue;
    }
    if (key !== null) return null; // two keys
    if (part.length === 1 || NAMED_KEYS.has(part) || /^f\d{1,2}$/.test(part)) {
      key = part === "esc" ? "escape" : part;
    } else {
      return null;
    }
  }
  if (key === null) return null;
  return {
    modifiers: MODIFIER_ORDER.filter((m) => modifiers.has(m)),
    key,
  };
}

export function formatBinding(binding: ParsedBinding): string {
  const label = (m: string) =>
    m === "ctrl" ? "Ctrl" : m === "alt" ? "Alt" : m === "shift" ? "Shift" : "Meta";
  const keyLabel =
    binding.key.length === 1
      ? binding.key.toUpperCase()
      : binding.key[0].toUpperCase() + binding.key.slice(1);
  return [...binding.modifiers.map(label), keyLabel].join("+");
}

export function normalizeBinding(text: string): string | null {
  const parsed = parseBinding(text);
  return parsed ? formatBinding(parsed) : null;
}

/** commandId -> binding string (as stored, not yet normalized). */
export type ShortcutBindings = Record<string, string>;

export interface ShortcutConflict {
  binding: string; // normalized
  commandIds: string[];
}

export function findShortcutConflicts(bindings: ShortcutBindings): ShortcutConflict[] {
  const byBinding = new Map<string, string[]>();
  for (const [id, raw] of Object.entries(bindings)) {
    const normalized = normalizeBinding(raw);
    if (!normalized) continue;
    const list = byBinding.get(normalized) ?? [];
    list.push(id);
    byBinding.set(normalized, list);
  }
  return [...byBinding.entries()]
    .filter(([, ids]) => ids.length > 1)
    .map(([binding, commandIds]) => ({ binding, commandIds: commandIds.sort() }))
    .sort((a, b) => (a.binding < b.binding ? -1 : 1));
}

export type RebindResult =
  | { ok: true; bindings: ShortcutBindings }
  | { ok: false; reason: "invalid" | "conflict"; conflictWith?: string; bindings: ShortcutBindings };

/** Rebind one command. Invalid bindings and conflicts with a
 * different command are rejected and the original map returned. */
export function rebindShortcut(
  bindings: ShortcutBindings,
  commandId: string,
  binding: string,
): RebindResult {
  const normalized = normalizeBinding(binding);
  if (!normalized) return { ok: false, reason: "invalid", bindings };
  for (const [id, raw] of Object.entries(bindings)) {
    if (id !== commandId && normalizeBinding(raw) === normalized) {
      return { ok: false, reason: "conflict", conflictWith: id, bindings };
    }
  }
  return { ok: true, bindings: { ...bindings, [commandId]: normalized } };
}

export interface CheatSheetRow {
  commandId: string;
  title: string;
  binding: string;
}

export function cheatSheetRows(
  commands: { id: string; title: string; shortcut?: string }[],
  bindings: ShortcutBindings = {},
): CheatSheetRow[] {
  const rows: CheatSheetRow[] = [];
  for (const command of commands) {
    const raw = bindings[command.id] ?? command.shortcut;
    if (!raw) continue;
    rows.push({
      commandId: command.id,
      title: command.title,
      binding: normalizeBinding(raw) ?? raw,
    });
  }
  return rows.sort((a, b) =>
    a.binding === b.binding
      ? a.title < b.title
        ? -1
        : 1
      : a.binding < b.binding
        ? -1
        : 1,
  );
}

export function cheatSheetMarkdown(rows: CheatSheetRow[]): string {
  const lines = ["| Shortcut | Command |", "| --- | --- |"];
  for (const row of rows) lines.push(`| ${row.binding} | ${row.title} |`);
  return lines.join("\n");
}

export function serializeBindings(bindings: ShortcutBindings): string {
  return JSON.stringify({ version: 1, bindings });
}

export function parseBindings(text: string | null | undefined): ShortcutBindings {
  const raw = parseJson(text);
  if (!isRecord(raw) || !isRecord(raw.bindings)) return {};
  const out: ShortcutBindings = {};
  for (const [id, value] of Object.entries(raw.bindings)) {
    if (typeof value !== "string") continue;
    const normalized = normalizeBinding(value);
    if (normalized) out[id] = normalized;
  }
  // Drop later duplicates of an already-claimed binding.
  const claimed = new Set<string>();
  for (const id of Object.keys(out).sort()) {
    if (claimed.has(out[id])) delete out[id];
    else claimed.add(out[id]);
  }
  return out;
}

// ---- dockable layout ---------------------------------------------------

export const PANEL_IDS = [
  "hierarchy", "assets", "inspector", "viewport", "timeline",
  "cockpit", "character", "simulation", "rig", "animation",
  "keyframes", "markers", "comments", "diff", "templates",
  "plugins", "script", "activity",
] as const;
export type PanelId = (typeof PANEL_IDS)[number];

export const DOCK_ZONES = ["left", "right", "bottom", "center"] as const;
export type DockZone = (typeof DOCK_ZONES)[number];

export type LayoutPresetName = "Edit" | "Animate" | "Review" | "Render";
export const LAYOUT_PRESETS: LayoutPresetName[] = ["Edit", "Animate", "Review", "Render"];

export interface LayoutState {
  preset: LayoutPresetName | "Custom";
  zones: Record<DockZone, PanelId[]>;
  bottomTab: string;
}

function layoutFor(
  preset: LayoutPresetName,
  zones: Record<DockZone, PanelId[]>,
  bottomTab: string,
): LayoutState {
  // Any panel a preset forgets lands in bottom, so a layout is
  // always a partition of PANEL_IDS.
  const seen = new Set<PanelId>();
  const deduped = {} as Record<DockZone, PanelId[]>;
  for (const zone of DOCK_ZONES) {
    deduped[zone] = zones[zone].filter((panel) => {
      if (seen.has(panel)) return false;
      seen.add(panel);
      return true;
    });
  }
  for (const panel of PANEL_IDS) if (!seen.has(panel)) deduped.bottom.push(panel);
  return { preset, zones: deduped, bottomTab };
}

export const PRESET_LAYOUTS: Record<LayoutPresetName, LayoutState> = {
  Edit: layoutFor(
    "Edit",
    {
      left: ["hierarchy", "assets"],
      right: ["inspector"],
      center: ["viewport", "timeline"],
      bottom: ["cockpit", "markers", "activity", "script"],
    },
    "cockpit",
  ),
  Animate: layoutFor(
    "Animate",
    {
      left: ["hierarchy"],
      right: ["inspector", "character", "rig"],
      center: ["viewport", "timeline"],
      bottom: ["animation", "keyframes", "simulation", "cockpit"],
    },
    "animation",
  ),
  Review: layoutFor(
    "Review",
    {
      left: ["hierarchy"],
      right: ["inspector"],
      center: ["viewport", "timeline"],
      bottom: ["comments", "diff", "cockpit", "activity"],
    },
    "comments",
  ),
  Render: layoutFor(
    "Render",
    {
      left: ["assets"],
      right: ["inspector"],
      center: ["viewport"],
      bottom: ["cockpit", "activity", "templates", "plugins"],
    },
    "cockpit",
  ),
};

export function defaultLayout(): LayoutState {
  return JSON.parse(JSON.stringify(PRESET_LAYOUTS.Edit)) as LayoutState;
}

export function applyLayoutPreset(name: LayoutPresetName): LayoutState {
  return JSON.parse(JSON.stringify(PRESET_LAYOUTS[name])) as LayoutState;
}

/** Move a panel to a zone (optionally at an index). Moving marks
 * the layout Custom; the panel still appears exactly once. */
export function movePanel(
  layout: LayoutState,
  panel: PanelId,
  zone: DockZone,
  index?: number,
): LayoutState {
  const zones = {} as Record<DockZone, PanelId[]>;
  for (const z of DOCK_ZONES) zones[z] = layout.zones[z].filter((p) => p !== panel);
  const target = zones[zone];
  const at = index === undefined ? target.length : Math.max(0, Math.min(index, target.length));
  target.splice(at, 0, panel);
  return { preset: "Custom", zones, bottomTab: layout.bottomTab };
}

export function panelZone(layout: LayoutState, panel: PanelId): DockZone | null {
  for (const zone of DOCK_ZONES) if (layout.zones[zone].includes(panel)) return zone;
  return null;
}

export function serializeLayout(layout: LayoutState): string {
  return JSON.stringify({ version: 1, ...layout });
}

export function parseLayout(text: string | null | undefined): LayoutState {
  const raw = parseJson(text);
  if (!isRecord(raw) || !isRecord(raw.zones)) return defaultLayout();
  const zones = { left: [], right: [], bottom: [], center: [] } as Record<DockZone, PanelId[]>;
  const seen = new Set<string>();
  for (const zone of DOCK_ZONES) {
    const list = (raw.zones as Record<string, unknown>)[zone];
    if (!Array.isArray(list)) continue;
    for (const item of list) {
      if (
        typeof item === "string" &&
        (PANEL_IDS as readonly string[]).includes(item) &&
        !seen.has(item)
      ) {
        seen.add(item);
        zones[zone].push(item as PanelId);
      }
    }
  }
  for (const panel of PANEL_IDS) if (!seen.has(panel)) zones.bottom.push(panel);
  const preset =
    raw.preset === "Custom" || LAYOUT_PRESETS.includes(raw.preset as LayoutPresetName)
      ? (raw.preset as LayoutState["preset"])
      : "Custom";
  const bottomTab = typeof raw.bottomTab === "string" && raw.bottomTab ? raw.bottomTab : "cockpit";
  return { preset, zones, bottomTab };
}

// ---- themes / appearance -----------------------------------------------

export type ThemeName = "dark" | "light" | "high-contrast";
export const THEME_NAMES: ThemeName[] = ["dark", "light", "high-contrast"];

export interface ThemeTokens {
  bg: string;
  surface: string;
  text: string;
  muted: string;
  accent: string;
  onAccent: string;
  border: string;
}

export const THEMES: Record<ThemeName, ThemeTokens> = {
  dark: {
    bg: "#0b0f16", surface: "#101826", text: "#e6edf7", muted: "#8fa3bd",
    accent: "#ffb35c", onAccent: "#1a1206", border: "#33445e",
  },
  light: {
    bg: "#f4f6fa", surface: "#ffffff", text: "#16202e", muted: "#4c5d73",
    accent: "#9a4d00", onAccent: "#ffffff", border: "#b9c6d8",
  },
  "high-contrast": {
    bg: "#000000", surface: "#0a0a0a", text: "#ffffff", muted: "#e8e8e8",
    accent: "#ffd400", onAccent: "#000000", border: "#ffffff",
  },
};

export const FONT_SCALES = [0.875, 1, 1.125, 1.25] as const;

export interface Appearance {
  theme: ThemeName;
  fontScale: number;
  reducedMotion: boolean;
  rtl: boolean;
}

export function defaultAppearance(): Appearance {
  return { theme: "dark", fontScale: 1, reducedMotion: false, rtl: false };
}

export function nearestFontScale(value: number): number {
  let best: number = FONT_SCALES[1];
  for (const scale of FONT_SCALES) {
    if (Math.abs(scale - value) < Math.abs(best - value)) best = scale;
  }
  return best;
}

export function stepFontScale(appearance: Appearance, direction: 1 | -1): Appearance {
  const index = FONT_SCALES.indexOf(nearestFontScale(appearance.fontScale) as never);
  const next = FONT_SCALES[Math.max(0, Math.min(FONT_SCALES.length - 1, index + direction))];
  return { ...appearance, fontScale: next };
}

export function directionFor(appearance: Appearance): "ltr" | "rtl" {
  return appearance.rtl ? "rtl" : "ltr";
}

export function serializeAppearance(appearance: Appearance): string {
  return JSON.stringify({ version: 1, ...appearance });
}

export function parseAppearance(text: string | null | undefined): Appearance {
  const raw = parseJson(text);
  if (!isRecord(raw)) return defaultAppearance();
  return {
    theme: THEME_NAMES.includes(raw.theme as ThemeName)
      ? (raw.theme as ThemeName)
      : "dark",
    fontScale:
      typeof raw.fontScale === "number" && Number.isFinite(raw.fontScale)
        ? nearestFontScale(raw.fontScale)
        : 1,
    reducedMotion: raw.reducedMotion === true,
    rtl: raw.rtl === true,
  };
}

function hexToRgb(hex: string): [number, number, number] | null {
  const match = /^#([0-9a-f]{6})$/i.exec(hex.trim());
  if (!match) return null;
  const n = parseInt(match[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function relativeLuminance([r, g, b]: [number, number, number]): number {
  const channel = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

/** WCAG contrast ratio between two #rrggbb colors (1..21). */
export function contrastRatio(foreground: string, background: string): number {
  const fg = hexToRgb(foreground);
  const bg = hexToRgb(background);
  if (!fg || !bg) return 1;
  const l1 = relativeLuminance(fg);
  const l2 = relativeLuminance(bg);
  const [hi, lo] = l1 >= l2 ? [l1, l2] : [l2, l1];
  return (hi + 0.05) / (lo + 0.05);
}

export interface ThemeIssue {
  pair: string;
  ratio: number;
  required: number;
}

/** Validate a token set: body text needs 4.5:1 on bg and surface,
 * muted/accent/on-accent need 3:1 (large/UI text). */
export function validateThemeTokens(tokens: ThemeTokens): ThemeIssue[] {
  const checks: [string, string, string, number][] = [
    ["text on bg", tokens.text, tokens.bg, 4.5],
    ["text on surface", tokens.text, tokens.surface, 4.5],
    ["muted on bg", tokens.muted, tokens.bg, 3],
    ["accent on bg", tokens.accent, tokens.bg, 3],
    ["onAccent on accent", tokens.onAccent, tokens.accent, 3],
  ];
  const issues: ThemeIssue[] = [];
  for (const [pair, fg, bg, required] of checks) {
    const ratio = contrastRatio(fg, bg);
    if (ratio < required) issues.push({ pair, ratio, required });
  }
  return issues;
}

export function themeCssVars(appearance: Appearance): Record<string, string> {
  const tokens = THEMES[appearance.theme];
  return {
    "--wf-bg": tokens.bg,
    "--wf-surface": tokens.surface,
    "--wf-text": tokens.text,
    "--wf-muted": tokens.muted,
    "--wf-accent": tokens.accent,
    "--wf-on-accent": tokens.onAccent,
    "--wf-border": tokens.border,
    "--wf-font-scale": String(appearance.fontScale),
  };
}

/** Whole-workspace reset: every persisted cockpit preference back
 * to its default in one descriptor. */
export interface WorkspacePrefs {
  usage: CommandUsage;
  layout: LayoutState;
  appearance: Appearance;
  bindings: ShortcutBindings;
}

export function resetWorkspace(): WorkspacePrefs {
  return {
    usage: emptyUsage(),
    layout: defaultLayout(),
    appearance: defaultAppearance(),
    bindings: {},
  };
}

// ---- project-wide search -----------------------------------------------

export type SearchKind =
  | "scene" | "object" | "character" | "node" | "dialogue"
  | "cue" | "marker" | "comment" | "action";

export interface SearchEntity {
  id: string;
  kind: SearchKind;
  title: string;
  detail: string;
  sceneIndex: number;
  /** Global frame to seek to, when the entity is timed. */
  frame?: number;
  selection?: Selection;
}

export interface SearchComment {
  id: string;
  author: string;
  body: string;
  frame?: number | null;
}

/**
 * Index every searchable entity in a project. Multi-scene (v4)
 * projects index each scene's entities with scene-local indices
 * (selection) plus global frames (seek); v3 indexes the top level
 * as scene 0. Comments are passed in (they live outside Project).
 */
export function buildSearchIndex(
  project: Project,
  comments: SearchComment[] = [],
): SearchEntity[] {
  const entities: SearchEntity[] = [];
  const scenes =
    project.scenes && project.scenes.length > 0
      ? project.scenes.map((scene) => ({
          name: scene.name,
          duration: scene.duration_frames,
          objects: scene.objects,
          characters: scene.characters,
          dialogue: scene.dialogue,
          cues: scene.subtitle_cues,
          nodes: scene.nodes ?? [],
          actions: scene.actions,
        }))
      : [
          {
            name: project.name,
            duration: project.duration_frames,
            objects: project.objects,
            characters: project.characters,
            dialogue: project.dialogue,
            cues: project.subtitle_cues,
            nodes: project.nodes ?? [],
            actions: project.actions,
          },
        ];
  let offset = 0;
  scenes.forEach((scene, sceneIndex) => {
    entities.push({
      id: `scene-${sceneIndex}`,
      kind: "scene",
      title: scene.name,
      detail: `scene ${sceneIndex + 1} · ${scene.duration}f`,
      sceneIndex,
      frame: offset,
      selection: { kind: "scene", index: sceneIndex },
    });
    for (const object of scene.objects) {
      entities.push({
        id: `object-${sceneIndex}-${object.id}`,
        kind: "object",
        title: object.id,
        detail: `${object.kind} object · ${scene.name}`,
        sceneIndex,
        selection: { kind: "object", id: object.id },
      });
    }
    for (const character of scene.characters) {
      entities.push({
        id: `character-${sceneIndex}-${character.id}`,
        kind: "character",
        title: character.id,
        detail: `${character.asset} · ${scene.name}`,
        sceneIndex,
        selection: { kind: "character", id: character.id },
      });
    }
    scene.dialogue.forEach((line, index) => {
      entities.push({
        id: `dialogue-${sceneIndex}-${index}`,
        kind: "dialogue",
        title: line.text,
        detail: `${line.character ?? "narrator"} · ${line.language} · frame ${offset + line.start_frame}`,
        sceneIndex,
        frame: offset + line.start_frame,
        selection: { kind: "dialogue", index },
      });
    });
    scene.cues.forEach((cue, index) => {
      entities.push({
        id: `cue-${sceneIndex}-${index}`,
        kind: "cue",
        title: cue.text,
        detail: `subtitle cue · ${cue.language} · frame ${offset + cue.start_frame}`,
        sceneIndex,
        frame: offset + cue.start_frame,
        selection: { kind: "cue", index },
      });
    });
    scene.actions.forEach((action, index) => {
      entities.push({
        id: `action-${sceneIndex}-${index}`,
        kind: "action",
        title: action.clip,
        detail: `${action.character} · frame ${offset + action.start_frame}`,
        sceneIndex,
        frame: offset + action.start_frame,
        selection: { kind: "action", index },
      });
    });
    const walkNodes = (nodes: typeof scene.nodes) => {
      for (const node of nodes) {
        entities.push({
          id: `node-${sceneIndex}-${node.uid ?? node.name}`,
          kind: "node",
          title: node.name,
          detail: `node · ${(node.tags ?? []).join(", ") || scene.name}`,
          sceneIndex,
          selection: node.uid ? { kind: "node", uid: node.uid } : undefined,
        });
      }
    };
    walkNodes(scene.nodes);
    offset += scene.duration;
  });
  (project.markers ?? []).forEach((marker, index) => {
    entities.push({
      id: `marker-${index}`,
      kind: "marker",
      title: marker.name,
      detail: `marker · frame ${marker.frame}${marker.note ? ` · ${marker.note}` : ""}`,
      sceneIndex: 0,
      frame: marker.frame,
      selection: { kind: "marker", index },
    });
  });
  for (const comment of comments) {
    entities.push({
      id: `comment-${comment.id}`,
      kind: "comment",
      title: comment.body,
      detail: `comment by ${comment.author}${comment.frame != null ? ` · frame ${comment.frame}` : ""}`,
      sceneIndex: 0,
      frame: comment.frame ?? undefined,
    });
  }
  return entities;
}

export interface SearchHit {
  entity: SearchEntity;
  score: number;
}

export function searchEntities(
  index: SearchEntity[],
  query: string,
  options: { kind?: SearchKind | "all"; limit?: number } = {},
): SearchHit[] {
  const limit = options.limit ?? 30;
  const pool =
    options.kind && options.kind !== "all"
      ? index.filter((e) => e.kind === options.kind)
      : index;
  const q = query.trim();
  if (!q) return pool.slice(0, limit).map((entity) => ({ entity, score: 0 }));
  const hits: SearchHit[] = [];
  for (const entity of pool) {
    const score = Math.max(
      fuzzyScore(q, entity.title) ?? -Infinity,
      fuzzyScore(q, `${entity.title} ${entity.detail} ${entity.kind}`) ?? -Infinity,
    );
    if (score > -Infinity) hits.push({ entity, score });
  }
  return hits.sort((a, b) => b.score - a.score).slice(0, limit);
}

export interface SavedFilter {
  id: string;
  name: string;
  query: string;
  kind: SearchKind | "all";
}

/** A smart collection is just a named saved filter evaluated
 * against the live index. */
export function applySavedFilter(index: SearchEntity[], filter: SavedFilter): SearchHit[] {
  return searchEntities(index, filter.query, { kind: filter.kind, limit: 200 });
}

export function upsertSavedFilter(filters: SavedFilter[], filter: SavedFilter): SavedFilter[] {
  const rest = filters.filter((f) => f.id !== filter.id);
  return [...rest, filter].sort((a, b) => (a.name < b.name ? -1 : 1));
}

export function removeSavedFilter(filters: SavedFilter[], id: string): SavedFilter[] {
  return filters.filter((f) => f.id !== id);
}

export function serializeSavedFilters(filters: SavedFilter[]): string {
  return JSON.stringify({ version: 1, filters });
}

export function parseSavedFilters(text: string | null | undefined): SavedFilter[] {
  const raw = parseJson(text);
  if (!isRecord(raw) || !Array.isArray(raw.filters)) return [];
  const kinds: string[] = [
    "scene", "object", "character", "node", "dialogue", "cue", "marker", "comment", "action", "all",
  ];
  const out: SavedFilter[] = [];
  for (const item of raw.filters) {
    if (!isRecord(item)) continue;
    if (typeof item.id !== "string" || typeof item.name !== "string") continue;
    out.push({
      id: item.id,
      name: item.name,
      query: typeof item.query === "string" ? item.query : "",
      kind: kinds.includes(item.kind as string) ? (item.kind as SavedFilter["kind"]) : "all",
    });
  }
  return out;
}

// ---- batch operations ----------------------------------------------------

export type BatchOperationKind =
  | "set-visible" | "set-locked" | "rename-prefix" | "tag" | "delete";

export interface BatchOperation {
  kind: BatchOperationKind;
  /** boolean for set-visible/set-locked, string for rename-prefix/tag. */
  value?: boolean | string;
}

export interface BatchEntity {
  id: string;
  kind: string;
  locked?: boolean;
  visible?: boolean;
}

export interface BatchPlan {
  operation: BatchOperation;
  requested: number;
  affectedIds: string[];
  skipped: { id: string; reason: string }[];
  warnings: string[];
  counts: { requested: number; affected: number; skipped: number };
  /** Atomic apply descriptor: one edit batch, all-or-nothing.
   * Planning only — applying is the caller's edit dispatch. */
  apply: { type: "batchEdit"; operation: BatchOperation; ids: string[]; atomic: true };
  dryRun: true;
}

/**
 * Plan a batch edit over selected entity ids. Locked entities are
 * skipped for destructive/renaming ops, unknown ids are skipped,
 * duplicates collapse. The plan is a dry-run summary plus the
 * atomic descriptor a caller would dispatch as a single batch.
 */
export function planBatchEdit(
  selectedIds: string[],
  entities: BatchEntity[],
  operation: BatchOperation,
): BatchPlan {
  const byId = new Map(entities.map((e) => [e.id, e]));
  const unique = [...new Set(selectedIds)];
  const affectedIds: string[] = [];
  const skipped: { id: string; reason: string }[] = [];
  const warnings: string[] = [];
  for (const id of unique) {
    const entity = byId.get(id);
    if (!entity) {
      skipped.push({ id, reason: "not found in current scene" });
      continue;
    }
    if (entity.locked && operation.kind !== "set-locked") {
      skipped.push({ id, reason: "locked" });
      continue;
    }
    if (operation.kind === "set-visible" && entity.visible === operation.value) {
      skipped.push({ id, reason: `already ${operation.value ? "visible" : "hidden"}` });
      continue;
    }
    affectedIds.push(id);
  }
  if (operation.kind === "delete" && affectedIds.length > 0) {
    warnings.push(
      `Delete is destructive: ${affectedIds.length} entit${affectedIds.length === 1 ? "y" : "ies"} will be removed (undo can restore).`,
    );
  }
  if (unique.length === 0) warnings.push("Nothing selected — select entities first.");
  if (skipped.length > 0) warnings.push(`${skipped.length} skipped (see reasons).`);
  return {
    operation,
    requested: unique.length,
    affectedIds,
    skipped,
    warnings,
    counts: { requested: unique.length, affected: affectedIds.length, skipped: skipped.length },
    apply: { type: "batchEdit", operation, ids: affectedIds, atomic: true },
    dryRun: true,
  };
}

// ---- clipboard: copy / paste / instance / replace -----------------------

export type ClipboardMode = "copy" | "instance" | "replace";

export interface ClipboardPayload {
  version: 1;
  mode: ClipboardMode;
  entityKind: string;
  sourceId: string;
  data: Record<string, unknown>;
}

export function makeClipboardPayload(
  mode: ClipboardMode,
  entityKind: string,
  sourceId: string,
  data: Record<string, unknown>,
): ClipboardPayload {
  return { version: 1, mode, entityKind, sourceId, data };
}

export function validateClipboardPayload(value: unknown): string[] {
  const issues: string[] = [];
  if (!isRecord(value)) return ["payload is not an object"];
  if (value.version !== 1) issues.push("unsupported clipboard version");
  if (!["copy", "instance", "replace"].includes(value.mode as string)) {
    issues.push("unknown clipboard mode");
  }
  if (typeof value.entityKind !== "string" || !value.entityKind) {
    issues.push("missing entity kind");
  }
  if (typeof value.sourceId !== "string" || !value.sourceId) issues.push("missing source id");
  if (!isRecord(value.data)) issues.push("payload data must be an object");
  return issues;
}

export function serializeClipboard(payload: ClipboardPayload): string {
  return JSON.stringify(payload);
}

export function parseClipboard(text: string | null | undefined): ClipboardPayload | null {
  const raw = parseJson(text);
  if (validateClipboardPayload(raw).length > 0) return null;
  return raw as ClipboardPayload;
}

export interface PastePlan {
  mode: ClipboardMode;
  entityKind: string;
  sourceId: string;
  targetId: string | null;
  warnings: string[];
  /** Instance keeps a live link to the source; copy is detached;
   * replace overwrites the target (destructive). */
  linked: boolean;
  destructive: boolean;
}

export function planPaste(
  payload: ClipboardPayload,
  targetId: string | null = null,
): PastePlan {
  const warnings: string[] = [];
  if (payload.mode === "replace" && !targetId) {
    warnings.push("Replace needs a target entity selected.");
  }
  if (payload.mode === "replace" && targetId === payload.sourceId) {
    warnings.push("Replacing an entity with itself is a no-op.");
  }
  if (payload.mode === "instance") {
    warnings.push("Instance stays linked: editing the source updates this instance.");
  }
  return {
    mode: payload.mode,
    entityKind: payload.entityKind,
    sourceId: payload.sourceId,
    targetId,
    warnings,
    linked: payload.mode === "instance",
    destructive: payload.mode === "replace",
  };
}

// ---- prefab override review ----------------------------------------------

export interface OverrideRow {
  path: string;
  kind: "changed" | "added" | "removed";
  defaultValue: unknown;
  overrideValue: unknown;
}

function flattenRecord(
  value: Record<string, unknown>,
  prefix: string,
  out: Map<string, unknown>,
): void {
  for (const [key, v] of Object.entries(value)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (isRecord(v) && Object.keys(v).length > 0) flattenRecord(v, path, out);
    else out.set(path, v);
  }
}

/** Diff instance overrides against prefab defaults, leaf by leaf. */
export function diffPrefabOverrides(
  defaults: Record<string, unknown>,
  overrides: Record<string, unknown>,
): { rows: OverrideRow[]; counts: { changed: number; added: number; removed: number; same: number } } {
  const flatDefaults = new Map<string, unknown>();
  const flatOverrides = new Map<string, unknown>();
  flattenRecord(defaults, "", flatDefaults);
  flattenRecord(overrides, "", flatOverrides);
  const rows: OverrideRow[] = [];
  let same = 0;
  const paths = [...new Set([...flatDefaults.keys(), ...flatOverrides.keys()])].sort();
  for (const path of paths) {
    const inDefault = flatDefaults.has(path);
    const inOverride = flatOverrides.has(path);
    if (inDefault && inOverride) {
      if (stableStringify(flatDefaults.get(path)) === stableStringify(flatOverrides.get(path))) {
        same += 1;
      } else {
        rows.push({
          path, kind: "changed",
          defaultValue: flatDefaults.get(path), overrideValue: flatOverrides.get(path),
        });
      }
    } else if (inOverride) {
      rows.push({ path, kind: "added", defaultValue: undefined, overrideValue: flatOverrides.get(path) });
    } else {
      rows.push({ path, kind: "removed", defaultValue: flatDefaults.get(path), overrideValue: undefined });
    }
  }
  return {
    rows,
    counts: {
      changed: rows.filter((r) => r.kind === "changed").length,
      added: rows.filter((r) => r.kind === "added").length,
      removed: rows.filter((r) => r.kind === "removed").length,
      same,
    },
  };
}

// ---- undo history model ----------------------------------------------------

export interface HistoryEntry {
  id: string;
  label: string;
  at: number;
}

export interface UndoHistory {
  entries: HistoryEntry[];
  /** Index of the current state; -1 = before the first entry. */
  cursor: number;
  /** Set when a new edit truncated a redo branch. */
  branchingNote: string | null;
}

export function emptyHistory(): UndoHistory {
  return { entries: [], cursor: -1, branchingNote: null };
}

export function recordHistory(
  history: UndoHistory,
  entry: HistoryEntry,
  cap = 100,
): UndoHistory {
  const truncated = history.entries.length - (history.cursor + 1);
  const entries = [...history.entries.slice(0, history.cursor + 1), entry].slice(-cap);
  return {
    entries,
    cursor: entries.length - 1,
    branchingNote:
      truncated > 0
        ? `New edit discarded ${truncated} redo step${truncated === 1 ? "" : "s"} (linear history, no branches kept).`
        : history.branchingNote,
  };
}

export interface JumpPlan {
  direction: "undo" | "redo" | "none";
  steps: number;
  labels: string[];
}

/** Plan the undo/redo steps to reach a history index. */
export function jumpPlan(history: UndoHistory, targetIndex: number): JumpPlan {
  const target = Math.max(-1, Math.min(history.entries.length - 1, targetIndex));
  if (target === history.cursor) return { direction: "none", steps: 0, labels: [] };
  if (target < history.cursor) {
    const labels = history.entries
      .slice(target + 1, history.cursor + 1)
      .map((e) => e.label)
      .reverse();
    return { direction: "undo", steps: history.cursor - target, labels };
  }
  const labels = history.entries.slice(history.cursor + 1, target + 1).map((e) => e.label);
  return { direction: "redo", steps: target - history.cursor, labels };
}

export function historyCanUndo(history: UndoHistory): boolean {
  return history.cursor >= 0;
}

export function historyCanRedo(history: UndoHistory): boolean {
  return history.cursor < history.entries.length - 1;
}

/** Derive the history model from store session events: edits push
 * entries, undo/redo move the cursor, a fresh edit after undo
 * truncates the redo branch (with a branching note). */
export function historyFromEvents(
  events: { seq: number; kind: string; summary: string; at: number }[],
): UndoHistory {
  let history = emptyHistory();
  for (const event of events) {
    if (event.kind === "edit") {
      history = recordHistory(history, {
        id: `event-${event.seq}`,
        label: event.summary,
        at: event.at,
      });
    } else if (event.kind === "undo" && history.cursor >= 0) {
      history = { ...history, cursor: history.cursor - 1 };
    } else if (event.kind === "redo" && history.cursor < history.entries.length - 1) {
      history = { ...history, cursor: history.cursor + 1 };
    }
  }
  return history;
}

// ---- render queue ------------------------------------------------------------

export type RenderJobStatus =
  | "queued" | "running" | "blocked" | "done" | "failed" | "cancelled";

export interface RenderJob {
  id: string;
  label: string;
  status: RenderJobStatus;
  /** 0..1 */
  progress: number;
  log: string[];
  createdAt: number;
  attempts: number;
  output?: string;
}

export interface RenderQueue {
  jobs: RenderJob[];
  historyCap: number;
}

export function emptyRenderQueue(historyCap = 20): RenderQueue {
  return { jobs: [], historyCap };
}

const FINISHED: RenderJobStatus[] = ["done", "failed", "cancelled"];

function capQueue(queue: RenderQueue): RenderQueue {
  const active = queue.jobs.filter((j) => !FINISHED.includes(j.status));
  const finished = queue.jobs.filter((j) => FINISHED.includes(j.status));
  const kept = finished.slice(-Math.max(0, queue.historyCap));
  const keptIds = new Set([...active, ...kept].map((j) => j.id));
  return { ...queue, jobs: queue.jobs.filter((j) => keptIds.has(j.id)) };
}

export function enqueueRenderJob(
  queue: RenderQueue,
  job: { id: string; label: string; output?: string },
  at: number,
): RenderQueue {
  if (queue.jobs.some((j) => j.id === job.id && !FINISHED.includes(j.status))) {
    return queue; // already active under this id
  }
  const next: RenderJob = {
    id: job.id,
    label: job.label,
    status: "queued",
    progress: 0,
    log: ["queued"],
    createdAt: at,
    attempts: 1,
    output: job.output,
  };
  return capQueue({ ...queue, jobs: [...queue.jobs.filter((j) => j.id !== job.id), next] });
}

export type RenderAction =
  | { type: "start" }
  | { type: "progress"; progress: number; message?: string }
  | { type: "complete"; message?: string }
  | { type: "fail"; message: string }
  | { type: "block"; message: string }
  | { type: "cancel" }
  | { type: "retry" };

/** Validated job transitions. Invalid transitions return the
 * queue unchanged (callers can diff to detect). */
export function transitionRenderJob(
  queue: RenderQueue,
  id: string,
  action: RenderAction,
): RenderQueue {
  const job = queue.jobs.find((j) => j.id === id);
  if (!job) return queue;
  const update = (patch: Partial<RenderJob>, logLine?: string): RenderQueue =>
    capQueue({
      ...queue,
      jobs: queue.jobs.map((j) =>
        j.id === id
          ? { ...j, ...patch, log: logLine ? [...j.log, logLine].slice(-50) : j.log }
          : j,
      ),
    });
  switch (action.type) {
    case "start":
      return job.status === "queued" || job.status === "blocked"
        ? update({ status: "running" }, "started")
        : queue;
    case "progress":
      return job.status === "running"
        ? update(
            { progress: Math.max(0, Math.min(1, action.progress)) },
            action.message,
          )
        : queue;
    case "complete":
      return job.status === "running" || job.status === "queued"
        ? update({ status: "done", progress: 1 }, action.message ?? "done")
        : queue;
    case "fail":
      return FINISHED.includes(job.status)
        ? queue
        : update({ status: "failed" }, `failed: ${action.message}`);
    case "block":
      return job.status === "queued" || job.status === "running"
        ? update({ status: "blocked" }, `blocked: ${action.message}`)
        : queue;
    case "cancel":
      return FINISHED.includes(job.status)
        ? queue
        : update({ status: "cancelled" }, "cancelled by user");
    case "retry":
      return job.status === "failed" || job.status === "cancelled" || job.status === "blocked"
        ? update(
            { status: "queued", progress: 0, attempts: job.attempts + 1 },
            `retry (attempt ${job.attempts + 1})`,
          )
        : queue;
  }
}

export function renderQueueSummary(queue: RenderQueue): Record<RenderJobStatus, number> {
  const summary: Record<RenderJobStatus, number> = {
    queued: 0, running: 0, blocked: 0, done: 0, failed: 0, cancelled: 0,
  };
  for (const job of queue.jobs) summary[job.status] += 1;
  return summary;
}

// ---- agent activity feed + approval queue -----------------------------------

export interface AgentEvent {
  id: string;
  at: number;
  actor: string;
  kind: string;
  summary: string;
}

export function appendAgentEvent(
  feed: AgentEvent[],
  event: AgentEvent,
  cap = 100,
): AgentEvent[] {
  return [...feed.filter((e) => e.id !== event.id), event].slice(-cap);
}

export type ApprovalStatus = "pending" | "approved" | "rejected" | "expired";

export interface ApprovalRequest {
  id: string;
  action: string;
  summary: string;
  destructive: boolean;
  status: ApprovalStatus;
  requestedAt: number;
  expiresAt: number;
  decidedAt?: number;
}

export function requestApproval(
  queue: ApprovalRequest[],
  request: { id: string; action: string; summary: string; destructive: boolean },
  at: number,
  ttlMs = 60_000,
): ApprovalRequest[] {
  if (queue.some((r) => r.id === request.id && r.status === "pending")) return queue;
  return [
    ...queue,
    {
      ...request,
      status: "pending" as const,
      requestedAt: at,
      expiresAt: at + ttlMs,
    },
  ].slice(-50);
}

export function expireApprovals(queue: ApprovalRequest[], now: number): ApprovalRequest[] {
  return queue.map((r) =>
    r.status === "pending" && now > r.expiresAt ? { ...r, status: "expired" as const } : r,
  );
}

export function decideApproval(
  queue: ApprovalRequest[],
  id: string,
  decision: "approved" | "rejected",
  now: number,
): { queue: ApprovalRequest[]; decided: ApprovalRequest | null } {
  const expired = expireApprovals(queue, now);
  const target = expired.find((r) => r.id === id);
  if (!target || target.status !== "pending") return { queue: expired, decided: null };
  const decided: ApprovalRequest = { ...target, status: decision, decidedAt: now };
  return {
    queue: expired.map((r) => (r.id === id ? decided : r)),
    decided,
  };
}

export function pendingApprovals(queue: ApprovalRequest[], now: number): ApprovalRequest[] {
  return expireApprovals(queue, now).filter((r) => r.status === "pending");
}

// ---- health view ---------------------------------------------------------------

export type DiagnosticSeverity = "error" | "warning" | "info";

export interface Diagnostic {
  source: string; // "script" | "rig" | "asset" | "simulation" | "validation" | ...
  severity: DiagnosticSeverity;
  message: string;
  entityId?: string;
}

export interface HealthSummary {
  status: "healthy" | "warning" | "error";
  score: number; // 100 = clean
  counts: Record<DiagnosticSeverity, number>;
  bySource: Record<string, Record<DiagnosticSeverity, number>>;
  topIssues: Diagnostic[];
}

export function aggregateHealth(diagnostics: Diagnostic[], topLimit = 8): HealthSummary {
  const counts: Record<DiagnosticSeverity, number> = { error: 0, warning: 0, info: 0 };
  const bySource: HealthSummary["bySource"] = {};
  for (const d of diagnostics) {
    counts[d.severity] += 1;
    bySource[d.source] ??= { error: 0, warning: 0, info: 0 };
    bySource[d.source][d.severity] += 1;
  }
  const rank: Record<DiagnosticSeverity, number> = { error: 0, warning: 1, info: 2 };
  const topIssues = [...diagnostics]
    .sort((a, b) => rank[a.severity] - rank[b.severity])
    .slice(0, topLimit);
  return {
    status: counts.error > 0 ? "error" : counts.warning > 0 ? "warning" : "healthy",
    score: Math.max(0, 100 - counts.error * 25 - counts.warning * 5 - counts.info),
    counts,
    bySource,
    topIssues,
  };
}

// ---- structured errors ------------------------------------------------------------

export interface StructuredError {
  code: string;
  message: string;
  hint: string;
  at: number;
  context?: string;
}

const ERROR_HINTS: Record<string, string> = {
  E_SAVE: "Check the project directory is writable, then save again.",
  E_OPEN: "Check the path points at a project directory with project.ron.",
  E_EXPORT: "Check FFmpeg is installed and the output path is writable.",
  E_PREVIEW: "Preview needs the Tauri app and a GPU adapter; the timeline still edits fine.",
  E_EDIT: "The edit was rejected; undo is unaffected. Check the selection and retry.",
  E_COLLAB: "Comments/templates/plugins need an open project in the Tauri app.",
  E_AUTOSAVE: "Autosave failed; save manually to be safe.",
  E_RECOVERY: "Recovery copy could not be read; the open project is unchanged.",
};

export function hintForErrorCode(code: string): string {
  return ERROR_HINTS[code] ?? "Copy the diagnostics below when reporting this.";
}

export function makeStructuredError(
  code: string,
  message: string,
  at: number,
  context?: string,
): StructuredError {
  return { code, message, hint: hintForErrorCode(code), at, context };
}

/** Copyable plain-text diagnostics block for bug reports. */
export function diagnosticsText(
  errors: StructuredError[],
  meta: Record<string, string> = {},
): string {
  const lines = ["RustMotion Studio diagnostics"];
  for (const [key, value] of Object.entries(meta).sort()) lines.push(`${key}: ${value}`);
  if (errors.length === 0) lines.push("errors: none");
  for (const error of errors) {
    lines.push(
      `[${new Date(error.at).toISOString()}] ${error.code}: ${error.message}`,
      `  hint: ${error.hint}`,
    );
    if (error.context) lines.push(`  context: ${error.context}`);
  }
  return lines.join("\n");
}

// ---- declarative plugin panels -----------------------------------------------------
// Honest scope: plugin panels are declarative descriptors rendered
// by the editor. There is NO arbitrary code execution here — a
// panel can only declare fields and named actions gated by
// capabilities the user grants.

export const PLUGIN_CAPABILITIES = [
  "read-project", "edit-project", "read-selection", "export", "network",
] as const;
export type PluginCapability = (typeof PLUGIN_CAPABILITIES)[number];

export interface PluginPanelField {
  id: string;
  label: string;
  kind: "text" | "number" | "toggle" | "select";
  options?: string[];
}

export interface PluginPanelAction {
  id: string;
  label: string;
  capability: PluginCapability;
}

export interface PluginPanelDescriptor {
  id: string;
  title: string;
  capabilities: PluginCapability[];
  fields: PluginPanelField[];
  actions: PluginPanelAction[];
}

export const PLUGIN_PANEL_EXAMPLE: PluginPanelDescriptor = {
  id: "example-subtitle-lint",
  title: "Subtitle lint (example, declarative)",
  capabilities: ["read-project"],
  fields: [
    { id: "max-chars", label: "Max characters per cue", kind: "number" },
    { id: "strict", label: "Strict mode", kind: "toggle" },
  ],
  actions: [{ id: "lint", label: "Lint subtitles", capability: "read-project" }],
};

export function validatePluginPanel(
  descriptor: PluginPanelDescriptor,
  granted: PluginCapability[],
): string[] {
  const issues: string[] = [];
  if (!descriptor.id || !/^[a-z0-9-]+$/.test(descriptor.id)) {
    issues.push("panel id must be lowercase letters, digits and dashes");
  }
  if (!descriptor.title) issues.push("panel title is required");
  for (const capability of descriptor.capabilities) {
    if (!(PLUGIN_CAPABILITIES as readonly string[]).includes(capability)) {
      issues.push(`unknown capability '${capability}'`);
    } else if (!granted.includes(capability)) {
      issues.push(`capability '${capability}' not granted`);
    }
  }
  const fieldIds = new Set<string>();
  for (const field of descriptor.fields) {
    if (fieldIds.has(field.id)) issues.push(`duplicate field id '${field.id}'`);
    fieldIds.add(field.id);
    if (field.kind === "select" && !(field.options && field.options.length > 0)) {
      issues.push(`select field '${field.id}' needs options`);
    }
  }
  for (const action of descriptor.actions) {
    if (!descriptor.capabilities.includes(action.capability)) {
      issues.push(
        `action '${action.id}' needs capability '${action.capability}' the panel did not declare`,
      );
    }
  }
  return issues;
}

export function registerPluginPanel(
  registry: PluginPanelDescriptor[],
  descriptor: PluginPanelDescriptor,
  granted: PluginCapability[],
): { registry: PluginPanelDescriptor[]; issues: string[] } {
  const issues = validatePluginPanel(descriptor, granted);
  if (registry.some((p) => p.id === descriptor.id)) {
    issues.push(`panel id '${descriptor.id}' already registered`);
  }
  if (issues.length > 0) return { registry, issues };
  return { registry: [...registry, descriptor], issues: [] };
}

// ---- onboarding / tour + daily-use audit -------------------------------------------

export interface TourStep {
  id: string;
  title: string;
  body: string;
  targetTestId: string;
}

export const TOUR_STEPS: TourStep[] = [
  {
    id: "palette",
    title: "Command palette",
    body: "Ctrl/Cmd+K opens every action. Star favorites; recents and context suggestions rank first.",
    targetTestId: "toolbar-palette",
  },
  {
    id: "cockpit",
    title: "Workflow cockpit",
    body: "Layout presets, themes, undo history, render queue, search and health live in the cockpit tab.",
    targetTestId: "cockpit-panel",
  },
  {
    id: "search",
    title: "Project search",
    body: "Search scenes, dialogue, cues, markers and comments; click a result to select and seek.",
    targetTestId: "cockpit-search",
  },
  {
    id: "export",
    title: "Export queue",
    body: "Exports enqueue as render jobs you can cancel or retry; progress lands in the queue log.",
    targetTestId: "toolbar-export",
  },
  {
    id: "shortcuts",
    title: "Shortcuts",
    body: "Rebind keys in the cockpit; conflicts are rejected and the cheat sheet updates live.",
    targetTestId: "cockpit-cheatsheet",
  },
];

export function tourProgress(completedIds: string[]): {
  done: number;
  total: number;
  percent: number;
  next: TourStep | null;
} {
  const done = TOUR_STEPS.filter((s) => completedIds.includes(s.id)).length;
  return {
    done,
    total: TOUR_STEPS.length,
    percent: TOUR_STEPS.length === 0 ? 100 : Math.round((done / TOUR_STEPS.length) * 100),
    next: TOUR_STEPS.find((s) => !completedIds.includes(s.id)) ?? null,
  };
}

export interface TaskTiming {
  task: string;
  startedAt: number;
  completedAt: number | null;
}

export function startTask(timings: TaskTiming[], task: string, at: number): TaskTiming[] {
  return [...timings, { task, startedAt: at, completedAt: null }];
}

export function completeTask(timings: TaskTiming[], task: string, at: number): TaskTiming[] {
  let completed = false;
  return timings.map((t) => {
    if (!completed && t.task === task && t.completedAt === null) {
      completed = true;
      return { ...t, completedAt: at };
    }
    return t;
  });
}

export interface AuditMetric {
  task: string;
  completions: number;
  averageMs: number;
  medianMs: number;
  fastestMs: number;
  /** True when the median beats the daily-use budget. */
  withinBudget: boolean;
}

export function auditMetrics(
  timings: TaskTiming[],
  budgetMs = 30_000,
): AuditMetric[] {
  const byTask = new Map<string, number[]>();
  for (const t of timings) {
    if (t.completedAt === null || t.completedAt < t.startedAt) continue;
    const list = byTask.get(t.task) ?? [];
    list.push(t.completedAt - t.startedAt);
    byTask.set(t.task, list);
  }
  return [...byTask.entries()]
    .map(([task, durations]) => {
      const sorted = [...durations].sort((a, b) => a - b);
      const median = sorted[Math.floor(sorted.length / 2)];
      return {
        task,
        completions: durations.length,
        averageMs: Math.round(durations.reduce((a, b) => a + b, 0) / durations.length),
        medianMs: median,
        fastestMs: sorted[0],
        withinBudget: median <= budgetMs,
      };
    })
    .sort((a, b) => (a.task < b.task ? -1 : 1));
}

// ---- editor invariants ---------------------------------------------------------------

export const MUTATING_COMMANDS = new Set([
  "edit", "undo", "redo", "resetProject", "adoptSession",
]);

export interface DispatchLogEntry {
  seq: number;
  type: string;
  via: "command" | "ui" | "agent" | "system";
}

export interface InvariantViolation {
  seq: number;
  type: string;
  reason: string;
}

/**
 * Audit a dispatch log: project mutations must flow through the
 * command layer (palette/shortcuts/agent), never straight from a
 * UI-only handler that bypasses it.
 */
export function auditDispatchLog(entries: DispatchLogEntry[]): InvariantViolation[] {
  const violations: InvariantViolation[] = [];
  for (const entry of entries) {
    if (MUTATING_COMMANDS.has(entry.type) && entry.via === "ui") {
      violations.push({
        seq: entry.seq,
        type: entry.type,
        reason: `mutating command '${entry.type}' dispatched UI-only, bypassing the command layer`,
      });
    }
    if (!entry.type) {
      violations.push({ seq: entry.seq, type: entry.type, reason: "dispatch with empty type" });
    }
  }
  return violations;
}

// ---- accessibility helpers --------------------------------------------------------------

export const TEST_IDS = {
  toolbarOpen: "toolbar-open",
  toolbarSave: "toolbar-save",
  toolbarExport: "toolbar-export",
  toolbarPalette: "toolbar-palette",
  cockpitPanel: "cockpit-panel",
  cockpitSearch: "cockpit-search",
  cockpitLayout: "cockpit-layout",
  cockpitTheme: "cockpit-theme",
  cockpitUndoHistory: "cockpit-undo-history",
  cockpitRenderQueue: "cockpit-render-queue",
  cockpitAgentFeed: "cockpit-agent-feed",
  cockpitCheatsheet: "cockpit-cheatsheet",
  contextMenu: "context-menu",
} as const;

export interface ControlDescriptor {
  id: string;
  label?: string;
  tabIndex?: number;
  disabled?: boolean;
  hidden?: boolean;
}

/** Keyboard focus order: positive tabIndex first (ascending),
 * then natural order; disabled/hidden/tabIndex=-1 excluded. */
export function focusOrder(controls: ControlDescriptor[]): string[] {
  const focusable = controls
    .map((control, index) => ({ control, index }))
    .filter(
      ({ control }) =>
        !control.disabled && !control.hidden && control.tabIndex !== -1,
    );
  const positive = focusable
    .filter(({ control }) => (control.tabIndex ?? 0) > 0)
    .sort(
      (a, b) =>
        (a.control.tabIndex ?? 0) - (b.control.tabIndex ?? 0) || a.index - b.index,
    );
  const natural = focusable.filter(({ control }) => (control.tabIndex ?? 0) <= 0);
  return [...positive, ...natural].map(({ control }) => control.id);
}

const VAGUE_LABELS = new Set(["button", "click", "click here", "link", "icon", "ok"]);

export function auditAriaLabels(controls: ControlDescriptor[]): string[] {
  const issues: string[] = [];
  const seen = new Map<string, string>();
  for (const control of controls) {
    const label = control.label?.trim() ?? "";
    if (!label) {
      issues.push(`control '${control.id}' has no aria label`);
      continue;
    }
    if (VAGUE_LABELS.has(label.toLowerCase())) {
      issues.push(`control '${control.id}' label '${label}' is too vague`);
    }
    const previous = seen.get(label.toLowerCase());
    if (previous && previous !== control.id) {
      issues.push(`controls '${previous}' and '${control.id}' share label '${label}'`);
    }
    seen.set(label.toLowerCase(), control.id);
  }
  return issues;
}
