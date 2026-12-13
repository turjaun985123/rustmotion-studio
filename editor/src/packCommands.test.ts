import { describe, expect, it } from "vitest";
import {
  advanceChord, canRedo, canUndo, cheatSheet, checkpoints, compressMacro,
  discoverabilityAudit, emptyHistory, findConflicts, fuzzyScore,
  jumpPlan, markCheckpoint, normalizeShortcut, parseShortcut, pushHistory,
  rankCommands, rebindShortcut, recordRecent, redoStep, shortcutFromEvent,
  toggleFavorite, undoStep, validateMacro, type Command,
} from "./packCommands";

const commands: Command[] = [
  { id: "render.start", title: "Start Render", category: "Render", keywords: ["export"], shortcut: "ctrl+r" },
  { id: "render.stop", title: "Stop Render", category: "Render" },
  { id: "scene.add", title: "Add Scene", category: "Scene", contexts: ["timeline"] },
  { id: "hidden", title: "Render Hidden", category: "Render", enabled: false },
];

describe("palette", () => {
  it("fuzzy scoring", () => {
    expect(fuzzyScore("sr", "Start Render")).not.toBeNull();
    expect(fuzzyScore("xyz", "Start Render")).toBeNull();
    expect(fuzzyScore("", "anything")).toBe(0);
    expect(fuzzyScore("render", "Render")).toBeGreaterThan(fuzzyScore("render", "Start Render") ?? 0);
  });
  it("ranking respects favorites/recents/context and hides disabled", () => {
    const ranked = rankCommands(commands, "render", {
      recents: ["render.stop"], favorites: new Set(), usage: {}, context: null,
    });
    expect(ranked.map((c) => c.id)).not.toContain("hidden");
    expect(ranked[0]?.id).toBeDefined();
    const fav = rankCommands(commands, "", {
      recents: [], favorites: new Set(["scene.add"]), usage: {}, context: "timeline",
    });
    expect(fav[0]?.id).toBe("scene.add");
  });
  it("recents/favorites/audit", () => {
    expect(recordRecent(["a", "b"], "b")).toEqual(["b", "a"]);
    expect(toggleFavorite(new Set(["a"]), "a").size).toBe(0);
    const audit = discoverabilityAudit(commands);
    expect(audit.withShortcut).toBe(1);
    expect(audit.undiscoverable).toContain("render.stop");
  });
});

describe("shortcuts", () => {
  it("parse/normalize/aliases", () => {
    expect(normalizeShortcut("Shift+Cmd+P")).toBe("shift+meta+p");
    expect(normalizeShortcut("control+alt+delete")).toBe("ctrl+alt+delete");
    expect(parseShortcut("ctrl+shift")).toBeNull();
    expect(parseShortcut("a+b")).toBeNull();
    expect(shortcutFromEvent({ key: "S", ctrlKey: true })).toEqual({ mods: ["ctrl"], key: "s" });
  });
  it("conflicts are per-context; rebind rejects clashes", () => {
    const bindings = [
      { commandId: "a", shortcut: "ctrl+s" },
      { commandId: "b", shortcut: "Control+S" },
      { commandId: "c", shortcut: "ctrl+s", context: "timeline" },
    ];
    const conflicts = findConflicts(bindings);
    expect(conflicts).toHaveLength(1);
    expect(conflicts[0]?.commandIds).toEqual(["a", "b"]);
    expect(rebindShortcut(bindings, "c", "ctrl+s").ok).toBe(false);
    const ok = rebindShortcut(bindings, "c", "ctrl+shift+s");
    expect(ok.ok).toBe(true);
    if (ok.ok) expect(ok.bindings.find((b) => b.commandId === "c")?.shortcut).toBe("ctrl+shift+s");
    expect(rebindShortcut(bindings, "c", "ctrl+shift").ok).toBe(false);
  });
  it("chords and cheat sheet", () => {
    const chords = { "g t": "go.timeline" };
    const first = advanceChord({ pending: null, sinceMs: 0 }, "g", 100, chords);
    expect(first.commandId).toBeNull();
    expect(advanceChord(first.state, "t", 300, chords).commandId).toBe("go.timeline");
    expect(advanceChord(first.state, "t", 5000, chords).commandId).toBeNull();
    expect(cheatSheet([{ commandId: "render.start", shortcut: "ctrl+r" }], commands))
      .toContain("Start Render");
  });
});

describe("history", () => {
  it("push/undo/redo, redo tail dropped on new edit", () => {
    let h = emptyHistory();
    h = pushHistory(h, { id: "1", label: "a", atMs: 0 });
    h = pushHistory(h, { id: "2", label: "b", atMs: 10 });
    expect(canUndo(h)).toBe(true);
    const undone = undoStep(h);
    expect(undone.entry?.id).toBe("2");
    expect(canRedo(undone.history)).toBe(true);
    expect(redoStep(undone.history).entry?.id).toBe("2");
    const branched = pushHistory(undone.history, { id: "3", label: "c", atMs: 20 });
    expect(branched.entries.map((e) => e.id)).toEqual(["1", "3"]);
    expect(canRedo(branched)).toBe(false);
  });
  it("coalescing merges rapid same-key entries", () => {
    let h = emptyHistory();
    h = pushHistory(h, { id: "1", label: "drag", atMs: 0, coalesceKey: "move" });
    h = pushHistory(h, { id: "2", label: "drag", atMs: 100, coalesceKey: "move" });
    expect(h.entries).toHaveLength(1);
    h = pushHistory(h, { id: "3", label: "drag", atMs: 5000, coalesceKey: "move" });
    expect(h.entries).toHaveLength(2);
  });
  it("cap, jump plan, checkpoints", () => {
    let h = emptyHistory(2);
    for (let i = 0; i < 4; i++) h = pushHistory(h, { id: String(i), label: "x", atMs: i });
    expect(h.entries.map((e) => e.id)).toEqual(["2", "3"]);
    expect(jumpPlan(h, -1)).toEqual({ direction: "undo", entryIds: ["3", "2"] });
    expect(jumpPlan(h, h.cursor).entryIds).toEqual([]);
    h = markCheckpoint(h, "before render", 100);
    expect(checkpoints(h)).toHaveLength(1);
  });
  it("macros validate and compress", () => {
    const macro = { id: "m", name: "M", steps: [
      { commandId: "a" }, { commandId: "a" }, { commandId: "nope" },
    ] };
    expect(validateMacro(macro, new Set(["a"]))).toHaveLength(1);
    expect(compressMacro(macro).steps).toHaveLength(2);
    expect(validateMacro({ id: "e", name: "E", steps: [] }, new Set())).toHaveLength(1);
  });
});
