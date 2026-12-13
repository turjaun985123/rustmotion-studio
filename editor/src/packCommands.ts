// Plan 3 Domain E pack — E11 Command palette + E12 Undo/history,
// plus shortcut parsing/conflicts and macro recording.
// Pure logic only: commands are descriptors, execution stays with
// the app/session. Timestamps are always passed in by callers.

export interface Command {
  id: string;
  title: string;
  category: string;
  keywords?: readonly string[];
  shortcut?: string;
  /** Context tags where the command is relevant (e.g. "timeline"). */
  contexts?: readonly string[];
  destructive?: boolean;
  enabled?: boolean;
}

// ----------------------------------------------------------------
// Fuzzy search + palette ranking
// ----------------------------------------------------------------

/**
 * Subsequence fuzzy score: higher is better, null = no match.
 * Rewards consecutive runs, word starts and exact prefixes.
 */
export function fuzzyScore(query: string, text: string): number | null {
  const q = query.trim().toLowerCase();
  if (q === "") return 0;
  const t = text.toLowerCase();
  let score = 0;
  let ti = 0;
  let prevMatched = false;
  for (const ch of q) {
    if (ch === " ") { prevMatched = false; continue; }
    let found = -1;
    for (let i = ti; i < t.length; i++) {
      if (t[i] === ch) { found = i; break; }
    }
    if (found < 0) return null;
    score += 1;
    if (prevMatched && found === ti) score += 4;
    if (found === 0 || t[found - 1] === " " || t[found - 1] === "-" || t[found - 1] === "_") score += 3;
    score -= Math.min(3, (found - ti) * 0.1);
    ti = found + 1;
    prevMatched = true;
  }
  if (t.startsWith(q)) score += 10;
  if (t === q) score += 20;
  return score;
}

export interface PaletteState {
  recents: readonly string[];    // most recent first
  favorites: ReadonlySet<string>;
  usage: Readonly<Record<string, number>>;
  context: string | null;
}

export function rankCommands(
  commands: readonly Command[], query: string, state: PaletteState, limit = 20,
): Command[] {
  const scored: { cmd: Command; score: number }[] = [];
  for (const cmd of commands) {
    if (cmd.enabled === false) continue;
    const haystacks = [cmd.title, cmd.category, ...(cmd.keywords ?? [])];
    let best: number | null = null;
    for (const h of haystacks) {
      const s = fuzzyScore(query, h);
      if (s !== null && (best === null || s > best)) best = s;
    }
    if (best === null) continue;
    let score = best;
    if (state.favorites.has(cmd.id)) score += 6;
    const recentIdx = state.recents.indexOf(cmd.id);
    if (recentIdx >= 0) score += Math.max(0, 5 - recentIdx * 0.5);
    score += Math.min(4, Math.log1p(state.usage[cmd.id] ?? 0));
    if (state.context && cmd.contexts?.includes(state.context)) score += 4;
    scored.push({ cmd, score });
  }
  scored.sort((a, b) => b.score - a.score || a.cmd.title.localeCompare(b.cmd.title));
  return scored.slice(0, limit).map((s) => s.cmd);
}

export function recordRecent(recents: readonly string[], id: string, cap = 12): string[] {
  return [id, ...recents.filter((r) => r !== id)].slice(0, cap);
}

export function toggleFavorite(favorites: ReadonlySet<string>, id: string): Set<string> {
  const next = new Set(favorites);
  if (next.has(id)) next.delete(id); else next.add(id);
  return next;
}

/** Commands with no shortcut and no keywords are hard to discover. */
export function discoverabilityAudit(commands: readonly Command[]): {
  total: number; withShortcut: number; withKeywords: number; undiscoverable: string[];
} {
  const undiscoverable = commands
    .filter((c) => !c.shortcut && !(c.keywords && c.keywords.length > 0))
    .map((c) => c.id);
  return {
    total: commands.length,
    withShortcut: commands.filter((c) => c.shortcut).length,
    withKeywords: commands.filter((c) => c.keywords && c.keywords.length > 0).length,
    undiscoverable,
  };
}

// ----------------------------------------------------------------
// Shortcuts
// ----------------------------------------------------------------

export interface Shortcut { mods: readonly string[]; key: string }
const MOD_ORDER = ["ctrl", "alt", "shift", "meta"];
const MOD_ALIASES: Record<string, string> = {
  control: "ctrl", ctl: "ctrl", option: "alt", opt: "alt",
  cmd: "meta", command: "meta", win: "meta", super: "meta",
};

export function parseShortcut(text: string): Shortcut | null {
  const parts = text.split("+").map((p) => p.trim().toLowerCase()).filter(Boolean);
  if (parts.length === 0) return null;
  const mods: string[] = [];
  let key: string | null = null;
  for (const part of parts) {
    const mod = MOD_ALIASES[part] ?? (MOD_ORDER.includes(part) ? part : null);
    if (mod) {
      if (!mods.includes(mod)) mods.push(mod);
    } else if (key === null) {
      key = part;
    } else {
      return null; // two non-modifier keys
    }
  }
  if (key === null) return null;
  mods.sort((a, b) => MOD_ORDER.indexOf(a) - MOD_ORDER.indexOf(b));
  return { mods, key };
}

export function formatShortcut(s: Shortcut): string {
  return [...s.mods, s.key].join("+");
}

export function normalizeShortcut(text: string): string | null {
  const parsed = parseShortcut(text);
  return parsed ? formatShortcut(parsed) : null;
}

export interface KeyEventLike {
  key: string; ctrlKey?: boolean; altKey?: boolean; shiftKey?: boolean; metaKey?: boolean;
}
export function shortcutFromEvent(e: KeyEventLike): Shortcut {
  const mods: string[] = [];
  if (e.ctrlKey) mods.push("ctrl");
  if (e.altKey) mods.push("alt");
  if (e.shiftKey) mods.push("shift");
  if (e.metaKey) mods.push("meta");
  return { mods, key: e.key.toLowerCase() };
}
export const shortcutsEqual = (a: Shortcut, b: Shortcut): boolean =>
  a.key === b.key && a.mods.length === b.mods.length
  && a.mods.every((m, i) => m === b.mods[i]);

export interface ShortcutBinding { commandId: string; shortcut: string; context?: string }
export function findConflicts(bindings: readonly ShortcutBinding[]): {
  shortcut: string; context: string; commandIds: string[];
}[] {
  const groups = new Map<string, string[]>();
  for (const b of bindings) {
    const norm = normalizeShortcut(b.shortcut);
    if (!norm) continue;
    const groupKey = `${b.context ?? "global"}|${norm}`;
    const g = groups.get(groupKey);
    if (g) g.push(b.commandId); else groups.set(groupKey, [b.commandId]);
  }
  const conflicts: { shortcut: string; context: string; commandIds: string[] }[] = [];
  for (const [groupKey, ids] of groups) {
    if (ids.length > 1) {
      const [context, shortcut] = groupKey.split("|") as [string, string];
      conflicts.push({ shortcut, context, commandIds: ids });
    }
  }
  return conflicts.sort((a, b) => a.shortcut.localeCompare(b.shortcut));
}

/** Rebind with conflict rejection; returns error string or new list. */
export function rebindShortcut(
  bindings: readonly ShortcutBinding[], commandId: string, shortcut: string,
): { ok: true; bindings: ShortcutBinding[] } | { ok: false; error: string } {
  const norm = normalizeShortcut(shortcut);
  if (!norm) return { ok: false, error: `invalid shortcut: ${shortcut}` };
  const clash = bindings.find(
    (b) => b.commandId !== commandId && normalizeShortcut(b.shortcut) === norm,
  );
  if (clash) return { ok: false, error: `${norm} already bound to ${clash.commandId}` };
  const existing = bindings.find((b) => b.commandId === commandId);
  const next = existing
    ? bindings.map((b) => (b.commandId === commandId ? { ...b, shortcut: norm } : b))
    : [...bindings, { commandId, shortcut: norm }];
  return { ok: true, bindings: next };
}

/** Two-key chord matcher (e.g. "g" then "t"). */
export interface ChordState { pending: string | null; sinceMs: number }
export function advanceChord(
  state: ChordState, key: string, nowMs: number,
  chords: Readonly<Record<string, string>>, timeoutMs = 800,
): { state: ChordState; commandId: string | null } {
  const k = key.toLowerCase();
  if (state.pending && nowMs - state.sinceMs <= timeoutMs) {
    const commandId = chords[`${state.pending} ${k}`];
    if (commandId) return { state: { pending: null, sinceMs: nowMs }, commandId };
  }
  const isPrefix = Object.keys(chords).some((c) => c.startsWith(`${k} `));
  return {
    state: { pending: isPrefix ? k : null, sinceMs: nowMs },
    commandId: null,
  };
}

export function cheatSheet(bindings: readonly ShortcutBinding[], commands: readonly Command[]): string {
  const titles = new Map(commands.map((c) => [c.id, c.title]));
  const lines = bindings
    .map((b) => ({ shortcut: normalizeShortcut(b.shortcut) ?? b.shortcut, title: titles.get(b.commandId) ?? b.commandId }))
    .sort((a, b) => a.title.localeCompare(b.title))
    .map((r) => `${r.shortcut.padEnd(16)} ${r.title}`);
  return lines.join("\n");
}

// ----------------------------------------------------------------
// Undo history (E12)
// ----------------------------------------------------------------

export interface HistoryEntry {
  id: string;
  label: string;
  atMs: number;
  /** Entries with the same coalesceKey merge within the window. */
  coalesceKey?: string;
  checkpoint?: boolean;
}

export interface History {
  entries: readonly HistoryEntry[];
  /** Index of the last applied entry; -1 = nothing applied. */
  cursor: number;
  cap: number;
}

export const emptyHistory = (cap = 200): History => ({ entries: [], cursor: -1, cap });

export function pushHistory(
  h: History, entry: HistoryEntry, coalesceWindowMs = 500,
): History {
  const applied = h.entries.slice(0, h.cursor + 1); // drop redo tail
  const last = applied[applied.length - 1];
  if (
    entry.coalesceKey && last && last.coalesceKey === entry.coalesceKey
    && entry.atMs - last.atMs <= coalesceWindowMs && !last.checkpoint
  ) {
    const merged = [...applied.slice(0, -1), { ...entry, id: last.id }];
    return { ...h, entries: merged, cursor: merged.length - 1 };
  }
  let entries = [...applied, entry];
  let cursor = entries.length - 1;
  if (entries.length > h.cap) {
    const drop = entries.length - h.cap;
    entries = entries.slice(drop);
    cursor -= drop;
  }
  return { ...h, entries, cursor };
}

export const canUndo = (h: History): boolean => h.cursor >= 0;
export const canRedo = (h: History): boolean => h.cursor < h.entries.length - 1;
export function undoStep(h: History): { history: History; entry: HistoryEntry | null } {
  if (!canUndo(h)) return { history: h, entry: null };
  return {
    history: { ...h, cursor: h.cursor - 1 },
    entry: h.entries[h.cursor] as HistoryEntry,
  };
}
export function redoStep(h: History): { history: History; entry: HistoryEntry | null } {
  if (!canRedo(h)) return { history: h, entry: null };
  const next = h.cursor + 1;
  return { history: { ...h, cursor: next }, entry: h.entries[next] as HistoryEntry };
}

/** Plan a jump to an entry index: ordered undo/redo steps. */
export function jumpPlan(h: History, targetCursor: number): { direction: "undo" | "redo"; entryIds: string[] } {
  const target = Math.max(-1, Math.min(h.entries.length - 1, targetCursor));
  if (target === h.cursor) return { direction: "undo", entryIds: [] };
  if (target < h.cursor) {
    const ids: string[] = [];
    for (let i = h.cursor; i > target; i--) ids.push((h.entries[i] as HistoryEntry).id);
    return { direction: "undo", entryIds: ids };
  }
  const ids: string[] = [];
  for (let i = h.cursor + 1; i <= target; i++) ids.push((h.entries[i] as HistoryEntry).id);
  return { direction: "redo", entryIds: ids };
}

export function markCheckpoint(h: History, label: string, atMs: number): History {
  return pushHistory(h, { id: `checkpoint-${atMs}`, label, atMs, checkpoint: true });
}
export function checkpoints(h: History): { index: number; entry: HistoryEntry }[] {
  return h.entries
    .map((entry, index) => ({ index, entry }))
    .filter(({ entry }) => entry.checkpoint);
}

// ----------------------------------------------------------------
// Macro recording
// ----------------------------------------------------------------

export interface MacroStep { commandId: string; args?: Readonly<Record<string, unknown>> }
export interface Macro { id: string; name: string; steps: readonly MacroStep[] }

export function validateMacro(macro: Macro, knownCommandIds: ReadonlySet<string>): string[] {
  const errors: string[] = [];
  if (macro.steps.length === 0) errors.push("macro has no steps");
  macro.steps.forEach((step, i) => {
    if (!knownCommandIds.has(step.commandId)) {
      errors.push(`step ${i}: unknown command ${step.commandId}`);
    }
  });
  return errors;
}

/** Collapse consecutive duplicate steps (common while recording). */
export function compressMacro(macro: Macro): Macro {
  const steps: MacroStep[] = [];
  for (const step of macro.steps) {
    const prev = steps[steps.length - 1];
    if (!prev || prev.commandId !== step.commandId
      || JSON.stringify(prev.args ?? {}) !== JSON.stringify(step.args ?? {})) {
      steps.push(step);
    }
  }
  return { ...macro, steps };
}
