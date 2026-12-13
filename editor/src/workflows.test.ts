// Wave 17 workflow cockpit pure-logic tests. Deterministic:
// every clock value is passed in, nothing reads Date.now().
import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import {
  PANEL_IDS,
  PLUGIN_PANEL_EXAMPLE,
  THEMES,
  aggregateHealth,
  appendAgentEvent,
  applyLayoutPreset,
  applySavedFilter,
  auditAriaLabels,
  auditDispatchLog,
  auditMetrics,
  buildSearchIndex,
  cheatSheetMarkdown,
  cheatSheetRows,
  completeTask,
  contrastRatio,
  contextSuggestions,
  decideApproval,
  defaultAppearance,
  defaultLayout,
  diagnosticsText,
  diffPrefabOverrides,
  directionFor,
  emptyHistory,
  emptyRenderQueue,
  emptyUsage,
  enqueueRenderJob,
  expireApprovals,
  findShortcutConflicts,
  focusOrder,
  historyCanRedo,
  historyCanUndo,
  historyFromEvents,
  isFavorite,
  jumpPlan,
  makeClipboardPayload,
  makeStructuredError,
  movePanel,
  nearestFontScale,
  normalizeBinding,
  panelZone,
  parseAppearance,
  parseBindings,
  parseBinding,
  parseClipboard,
  parseLayout,
  parseSavedFilters,
  parseUsage,
  pendingApprovals,
  planBatchEdit,
  planPaste,
  rankCommands,
  rebindShortcut,
  recordCommandUse,
  recordHistory,
  registerPluginPanel,
  removeSavedFilter,
  renderQueueSummary,
  requestApproval,
  resetWorkspace,
  searchEntities,
  serializeAppearance,
  serializeBindings,
  serializeClipboard,
  serializeLayout,
  serializeSavedFilters,
  serializeUsage,
  startTask,
  stepFontScale,
  themeCssVars,
  toggleFavorite,
  tourProgress,
  transitionRenderJob,
  upsertSavedFilter,
  validateClipboardPayload,
  validatePluginPanel,
  validateThemeTokens,
  type SavedFilter,
} from "./workflows";

const COMMANDS = [
  { id: "save", title: "Save project", shortcut: "Ctrl+S" },
  { id: "undo", title: "Undo", shortcut: "Ctrl+Z" },
  { id: "split", title: "Split selected clip" },
  { id: "export", title: "Export MP4" },
  { id: "validate", title: "Validate project" },
];

describe("command recents/favorites", () => {
  it("records use newest-first with counts and a cap", () => {
    let usage = emptyUsage();
    usage = recordCommandUse(usage, "save", 100);
    usage = recordCommandUse(usage, "undo", 200);
    usage = recordCommandUse(usage, "save", 300);
    expect(usage.recents.map((r) => r.id)).toEqual(["save", "undo"]);
    expect(usage.recents[0]).toEqual({ id: "save", at: 300, count: 2 });
    for (let i = 0; i < 20; i += 1) usage = recordCommandUse(usage, `cmd-${i}`, 400 + i);
    expect(usage.recents).toHaveLength(12);
    expect(usage.recents[0].id).toBe("cmd-19");
  });

  it("toggles favorites on and off", () => {
    let usage = toggleFavorite(emptyUsage(), "export");
    expect(isFavorite(usage, "export")).toBe(true);
    usage = toggleFavorite(usage, "export");
    expect(isFavorite(usage, "export")).toBe(false);
  });

  it("ranks favorites, then recents, then context, then registry order", () => {
    let usage = emptyUsage();
    usage = toggleFavorite(usage, "validate");
    usage = recordCommandUse(usage, "undo", 100);
    const ranked = rankCommands(COMMANDS, usage, { selectionKind: "action" });
    expect(ranked.map((c) => c.id)).toEqual([
      "validate", // favorite
      "undo", // recent
      "split", // context suggestion for an action selection
      "save",
      "export",
    ]);
  });

  it("context suggestions merge selection kind and tab without dupes", () => {
    const suggestions = contextSuggestions("dialogue", "cockpit");
    expect(suggestions[0]).toBe("split");
    expect(suggestions).toContain("export");
    expect(new Set(suggestions).size).toBe(suggestions.length);
    expect(contextSuggestions(null, null)).toEqual([]);
    expect(contextSuggestions("nope", "alsono")).toEqual([]);
  });

  it("usage serialize/parse round-trips and rejects garbage", () => {
    let usage = toggleFavorite(emptyUsage(), "save");
    usage = recordCommandUse(usage, "undo", 42);
    expect(parseUsage(serializeUsage(usage))).toEqual(usage);
    expect(parseUsage("not json")).toEqual(emptyUsage());
    expect(parseUsage(null)).toEqual(emptyUsage());
    expect(
      parseUsage('{"favorites":["a","a",7],"recents":[{"id":"x"},{"id":"x"},{"bad":1}]}'),
    ).toEqual({ favorites: ["a"], recents: [{ id: "x", at: 0, count: 1 }] });
  });
});

describe("shortcut bindings", () => {
  it("parses and normalizes modifier order and aliases", () => {
    expect(parseBinding("shift+ctrl+z")).toEqual({
      modifiers: ["ctrl", "shift"],
      key: "z",
    });
    expect(normalizeBinding("cmd+k")).toBe("Meta+K");
    expect(normalizeBinding("?")).toBe("?");
    expect(normalizeBinding("Delete")).toBe("Delete");
    expect(normalizeBinding("ctrl+shift")).toBeNull(); // modifier only
    expect(normalizeBinding("ctrl+a+b")).toBeNull(); // two keys
    expect(normalizeBinding("ctrl+banana")).toBeNull();
    expect(normalizeBinding("")).toBeNull();
  });

  it("detects conflicts after normalization", () => {
    const conflicts = findShortcutConflicts({
      save: "Ctrl+S",
      other: "ctrl+s",
      undo: "Ctrl+Z",
    });
    expect(conflicts).toEqual([{ binding: "Ctrl+S", commandIds: ["other", "save"] }]);
    expect(findShortcutConflicts({ save: "Ctrl+S" })).toEqual([]);
  });

  it("rebind rejects conflicts and invalid bindings, accepts free ones", () => {
    const bindings = { save: "Ctrl+S", undo: "Ctrl+Z" };
    const conflict = rebindShortcut(bindings, "undo", "ctrl+s");
    expect(conflict.ok).toBe(false);
    if (!conflict.ok) {
      expect(conflict.reason).toBe("conflict");
      expect(conflict.conflictWith).toBe("save");
      expect(conflict.bindings).toBe(bindings);
    }
    expect(rebindShortcut(bindings, "undo", "ctrl+banana").ok).toBe(false);
    const ok = rebindShortcut(bindings, "undo", "alt+u");
    expect(ok.ok).toBe(true);
    if (ok.ok) expect(ok.bindings.undo).toBe("Alt+U");
    // Rebinding to its own current binding is fine.
    expect(rebindShortcut(bindings, "undo", "Ctrl+Z").ok).toBe(true);
  });

  it("cheat sheet rows honor overrides and render markdown", () => {
    const rows = cheatSheetRows(COMMANDS, { undo: "Alt+U", split: "Ctrl+T" });
    expect(rows.map((r) => r.binding)).toEqual(["Alt+U", "Ctrl+S", "Ctrl+T"]);
    const md = cheatSheetMarkdown(rows);
    expect(md).toContain("| Shortcut | Command |");
    expect(md).toContain("| Ctrl+S | Save project |");
  });

  it("bindings serialize/parse drops invalid and duplicate claims", () => {
    const parsed = parseBindings(
      serializeBindings({ a: "Ctrl+A", b: "ctrl+a", c: "bogus+binding+x" }),
    );
    expect(parsed).toEqual({ a: "Ctrl+A" });
    expect(parseBindings("junk")).toEqual({});
  });
});

describe("dockable layout", () => {
  it("every preset partitions all panels exactly once", () => {
    for (const name of ["Edit", "Animate", "Review", "Render"] as const) {
      const layout = applyLayoutPreset(name);
      const all = [
        ...layout.zones.left, ...layout.zones.right,
        ...layout.zones.bottom, ...layout.zones.center,
      ];
      expect([...all].sort()).toEqual([...PANEL_IDS].sort());
      expect(layout.preset).toBe(name);
    }
    expect(applyLayoutPreset("Animate").bottomTab).toBe("animation");
    expect(applyLayoutPreset("Review").bottomTab).toBe("comments");
  });

  it("movePanel relocates once and marks Custom", () => {
    const layout = movePanel(defaultLayout(), "cockpit", "right", 0);
    expect(panelZone(layout, "cockpit")).toBe("right");
    expect(layout.zones.right[0]).toBe("cockpit");
    expect(layout.zones.bottom).not.toContain("cockpit");
    expect(layout.preset).toBe("Custom");
    const clamped = movePanel(layout, "cockpit", "left", 99);
    expect(clamped.zones.left.at(-1)).toBe("cockpit");
  });

  it("layout serialize/parse round-trips and repairs bad input", () => {
    const layout = movePanel(defaultLayout(), "script", "left");
    expect(parseLayout(serializeLayout(layout))).toEqual(layout);
    expect(parseLayout("junk")).toEqual(defaultLayout());
    const repaired = parseLayout(
      JSON.stringify({ preset: "Nope", zones: { left: ["cockpit", "cockpit", "bogus"] } }),
    );
    expect(repaired.zones.left).toEqual(["cockpit"]);
    expect(repaired.preset).toBe("Custom");
    const all = [
      ...repaired.zones.left, ...repaired.zones.right,
      ...repaired.zones.bottom, ...repaired.zones.center,
    ];
    expect([...all].sort()).toEqual([...PANEL_IDS].sort());
  });

  it("workspace reset returns every pref to default", () => {
    const prefs = resetWorkspace();
    expect(prefs.usage).toEqual(emptyUsage());
    expect(prefs.layout).toEqual(defaultLayout());
    expect(prefs.appearance).toEqual(defaultAppearance());
    expect(prefs.bindings).toEqual({});
  });
});

describe("themes and appearance", () => {
  it("contrast ratio matches WCAG anchors", () => {
    expect(contrastRatio("#000000", "#ffffff")).toBeCloseTo(21, 0);
    expect(contrastRatio("#ffffff", "#ffffff")).toBeCloseTo(1, 5);
    expect(contrastRatio("red", "#ffffff")).toBe(1); // unparseable
  });

  it("all shipped themes pass token validation", () => {
    for (const tokens of Object.values(THEMES)) {
      expect(validateThemeTokens(tokens)).toEqual([]);
    }
    const bad = { ...THEMES.dark, text: "#101826" };
    expect(validateThemeTokens(bad).map((i) => i.pair)).toContain("text on bg");
  });

  it("font scale steps clamp at both ends", () => {
    let appearance = defaultAppearance();
    appearance = stepFontScale(appearance, 1);
    expect(appearance.fontScale).toBe(1.125);
    appearance = stepFontScale(stepFontScale(appearance, 1), 1);
    expect(appearance.fontScale).toBe(1.25);
    appearance = stepFontScale(appearance, -1);
    expect(appearance.fontScale).toBe(1.125);
    expect(nearestFontScale(0.5)).toBe(0.875);
    expect(nearestFontScale(9)).toBe(1.25);
  });

  it("appearance parse validates, direction follows RTL flag", () => {
    const appearance = { theme: "light" as const, fontScale: 1.25, reducedMotion: true, rtl: true };
    expect(parseAppearance(serializeAppearance(appearance))).toEqual(appearance);
    expect(parseAppearance('{"theme":"neon","fontScale":"big"}')).toEqual(defaultAppearance());
    expect(directionFor(appearance)).toBe("rtl");
    expect(directionFor(defaultAppearance())).toBe("ltr");
    const vars = themeCssVars(appearance);
    expect(vars["--wf-bg"]).toBe(THEMES.light.bg);
    expect(vars["--wf-font-scale"]).toBe("1.25");
  });
});

describe("project search", () => {
  const index = buildSearchIndex(demoProject, [
    { id: "c1", author: "Reviewer", body: "Fix the lantern glow here", frame: 90 },
  ]);

  it("indexes scenes, objects, characters, nodes, dialogue, cues, markers, comments", () => {
    const kinds = new Set(index.map((e) => e.kind));
    for (const kind of ["scene", "object", "character", "node", "dialogue", "comment"]) {
      expect(kinds.has(kind as never)).toBe(true);
    }
    const comment = index.find((e) => e.kind === "comment");
    expect(comment?.frame).toBe(90);
    const dialogue = index.filter((e) => e.kind === "dialogue");
    expect(dialogue.length).toBeGreaterThan(0);
    expect(dialogue[0].selection?.kind).toBe("dialogue");
    expect(dialogue[0].frame).toBeGreaterThanOrEqual(0);
  });

  it("query ranks title matches and honors kind filter + limit", () => {
    const hits = searchEntities(index, "lantern");
    expect(hits.length).toBeGreaterThan(0);
    expect(hits[0].entity.title.toLowerCase()).toContain("lantern");
    const commentsOnly = searchEntities(index, "lantern", { kind: "comment" });
    expect(commentsOnly.every((h) => h.entity.kind === "comment")).toBe(true);
    expect(searchEntities(index, "", { limit: 3 })).toHaveLength(3);
    expect(searchEntities(index, "zzzzqqqq")).toEqual([]);
  });

  it("saved filters / smart collections round-trip and apply", () => {
    const filter: SavedFilter = { id: "f1", name: "Lantern bits", query: "lantern", kind: "all" };
    let filters = upsertSavedFilter([], filter);
    filters = upsertSavedFilter(filters, { ...filter, query: "fox" });
    expect(filters).toHaveLength(1);
    expect(parseSavedFilters(serializeSavedFilters(filters))).toEqual(filters);
    expect(parseSavedFilters("junk")).toEqual([]);
    expect(applySavedFilter(index, filters[0]).length).toBeGreaterThan(0);
    expect(removeSavedFilter(filters, "f1")).toEqual([]);
  });
});

describe("batch operations", () => {
  const entities = [
    { id: "a", kind: "node", visible: true },
    { id: "b", kind: "node", visible: false },
    { id: "c", kind: "node", locked: true, visible: true },
  ];

  it("dry-run plan counts affected/skipped with reasons", () => {
    const plan = planBatchEdit(["a", "b", "c", "ghost", "a"], entities, {
      kind: "set-visible",
      value: false,
    });
    expect(plan.dryRun).toBe(true);
    expect(plan.counts).toEqual({ requested: 4, affected: 1, skipped: 3 });
    expect(plan.affectedIds).toEqual(["a"]);
    expect(plan.skipped.map((s) => s.reason)).toContain("locked");
    expect(plan.skipped.map((s) => s.reason)).toContain("already hidden");
    expect(plan.apply).toEqual({
      type: "batchEdit",
      operation: { kind: "set-visible", value: false },
      ids: ["a"],
      atomic: true,
    });
  });

  it("delete warns destructively; empty selection warns too", () => {
    const plan = planBatchEdit(["a"], entities, { kind: "delete" });
    expect(plan.warnings.join(" ")).toMatch(/destructive/i);
    const empty = planBatchEdit([], entities, { kind: "tag", value: "hero" });
    expect(empty.counts.affected).toBe(0);
    expect(empty.warnings.join(" ")).toMatch(/nothing selected/i);
    // Unlocking a locked entity is allowed.
    expect(
      planBatchEdit(["c"], entities, { kind: "set-locked", value: false }).affectedIds,
    ).toEqual(["c"]);
  });
});

describe("clipboard model", () => {
  it("payload validates, serializes and parses", () => {
    const payload = makeClipboardPayload("instance", "node", "node-fox", { name: "Fox" });
    expect(validateClipboardPayload(payload)).toEqual([]);
    expect(parseClipboard(serializeClipboard(payload))).toEqual(payload);
    expect(parseClipboard('{"version":2}')).toBeNull();
    expect(validateClipboardPayload(null)).toEqual(["payload is not an object"]);
    expect(
      validateClipboardPayload({ version: 1, mode: "teleport", entityKind: "", sourceId: "", data: 3 }),
    ).toHaveLength(4);
  });

  it("paste plans flag linked instances and destructive replace", () => {
    const instance = planPaste(makeClipboardPayload("instance", "node", "n1", {}));
    expect(instance.linked).toBe(true);
    expect(instance.destructive).toBe(false);
    const replace = planPaste(makeClipboardPayload("replace", "node", "n1", {}), "n2");
    expect(replace.destructive).toBe(true);
    expect(replace.warnings).toEqual([]);
    const noTarget = planPaste(makeClipboardPayload("replace", "node", "n1", {}));
    expect(noTarget.warnings.join(" ")).toMatch(/needs a target/i);
    const copy = planPaste(makeClipboardPayload("copy", "node", "n1", {}));
    expect(copy.linked).toBe(false);
  });
});

describe("prefab override review", () => {
  it("diffs nested defaults vs overrides leaf by leaf", () => {
    const { rows, counts } = diffPrefabOverrides(
      { transform: { x: 0, y: 1 }, visible: true, name: "Lamp" },
      { transform: { x: 2, y: 1 }, visible: true, tint: "warm" },
    );
    expect(counts).toEqual({ changed: 1, added: 1, removed: 1, same: 2 });
    expect(rows.find((r) => r.path === "transform.x")).toMatchObject({
      kind: "changed", defaultValue: 0, overrideValue: 2,
    });
    expect(rows.find((r) => r.path === "tint")?.kind).toBe("added");
    expect(rows.find((r) => r.path === "name")?.kind).toBe("removed");
  });

  it("identical maps diff empty (key order irrelevant)", () => {
    const { rows, counts } = diffPrefabOverrides({ a: 1, b: { c: [1, 2] } }, { b: { c: [1, 2] }, a: 1 });
    expect(rows).toEqual([]);
    expect(counts.same).toBe(2);
  });
});

describe("undo history model", () => {
  it("records, jumps and reports step labels", () => {
    let history = emptyHistory();
    history = recordHistory(history, { id: "1", label: "Add marker", at: 1 });
    history = recordHistory(history, { id: "2", label: "Move node", at: 2 });
    history = recordHistory(history, { id: "3", label: "Delete cue", at: 3 });
    expect(historyCanUndo(history)).toBe(true);
    expect(historyCanRedo(history)).toBe(false);
    expect(jumpPlan(history, 0)).toEqual({
      direction: "undo", steps: 2, labels: ["Delete cue", "Move node"],
    });
    expect(jumpPlan(history, 2)).toEqual({ direction: "none", steps: 0, labels: [] });
    const undone = { ...history, cursor: 0 };
    expect(jumpPlan(undone, 2)).toEqual({
      direction: "redo", steps: 2, labels: ["Move node", "Delete cue"],
    });
    expect(jumpPlan(history, -99).steps).toBe(3); // clamped to before-first
  });

  it("new edit after undo truncates redo with a branching note", () => {
    let history = emptyHistory();
    history = recordHistory(history, { id: "1", label: "A", at: 1 });
    history = recordHistory(history, { id: "2", label: "B", at: 2 });
    history = { ...history, cursor: 0 };
    history = recordHistory(history, { id: "3", label: "C", at: 3 });
    expect(history.entries.map((e) => e.label)).toEqual(["A", "C"]);
    expect(history.branchingNote).toMatch(/discarded 1 redo step/);
  });

  it("derives from store events (edit/undo/redo)", () => {
    const history = historyFromEvents([
      { seq: 1, kind: "edit", summary: "Add marker", at: 1 },
      { seq: 2, kind: "edit", summary: "Move node", at: 2 },
      { seq: 3, kind: "undo", summary: "Undo", at: 3 },
      { seq: 4, kind: "info", summary: "ignored", at: 4 },
    ]);
    expect(history.entries.map((e) => e.label)).toEqual(["Add marker", "Move node"]);
    expect(history.cursor).toBe(0);
    expect(historyCanRedo(history)).toBe(true);
  });
});

describe("render queue", () => {
  it("enqueue dedupes active ids; lifecycle transitions validate", () => {
    let queue = emptyRenderQueue();
    queue = enqueueRenderJob(queue, { id: "j1", label: "Export MP4" }, 100);
    queue = enqueueRenderJob(queue, { id: "j1", label: "Export MP4 again" }, 200);
    expect(queue.jobs).toHaveLength(1);
    // Progress before start is invalid: unchanged.
    expect(transitionRenderJob(queue, "j1", { type: "progress", progress: 0.5 })).toBe(queue);
    queue = transitionRenderJob(queue, "j1", { type: "start" });
    queue = transitionRenderJob(queue, "j1", { type: "progress", progress: 1.7, message: "frame 90" });
    expect(queue.jobs[0].progress).toBe(1); // clamped
    expect(queue.jobs[0].log).toContain("frame 90");
    queue = transitionRenderJob(queue, "j1", { type: "complete" });
    expect(queue.jobs[0].status).toBe("done");
    expect(transitionRenderJob(queue, "j1", { type: "cancel" })).toBe(queue);
    expect(renderQueueSummary(queue).done).toBe(1);
  });

  it("cancel/retry/block and history cap", () => {
    let queue = emptyRenderQueue(2);
    queue = enqueueRenderJob(queue, { id: "a", label: "A" }, 1);
    queue = transitionRenderJob(queue, "a", { type: "block", message: "demo mode" });
    expect(queue.jobs[0].status).toBe("blocked");
    queue = transitionRenderJob(queue, "a", { type: "retry" });
    expect(queue.jobs[0]).toMatchObject({ status: "queued", attempts: 2 });
    queue = transitionRenderJob(queue, "a", { type: "cancel" });
    for (const id of ["b", "c", "d"]) {
      queue = enqueueRenderJob(queue, { id, label: id }, 2);
      queue = transitionRenderJob(queue, id, { type: "fail", message: "boom" });
    }
    // Finished history capped at 2; oldest finished dropped.
    expect(queue.jobs.map((j) => j.id)).toEqual(["c", "d"]);
    expect(renderQueueSummary(queue).failed).toBe(2);
  });
});

describe("agent feed and approvals", () => {
  it("feed appends with cap and dedupe", () => {
    let feed = appendAgentEvent([], { id: "1", at: 1, actor: "agent", kind: "edit", summary: "x" }, 2);
    feed = appendAgentEvent(feed, { id: "2", at: 2, actor: "agent", kind: "edit", summary: "y" }, 2);
    feed = appendAgentEvent(feed, { id: "3", at: 3, actor: "user", kind: "info", summary: "z" }, 2);
    expect(feed.map((e) => e.id)).toEqual(["2", "3"]);
  });

  it("destructive approval: request, approve before expiry", () => {
    let queue = requestApproval(
      [],
      { id: "r1", action: "delete-selection", summary: "Delete node fox", destructive: true },
      1000,
      60_000,
    );
    queue = requestApproval(
      queue,
      { id: "r1", action: "delete-selection", summary: "dupe", destructive: true },
      2000,
    );
    expect(queue).toHaveLength(1);
    expect(pendingApprovals(queue, 3000)).toHaveLength(1);
    const { queue: decided, decided: request } = decideApproval(queue, "r1", "approved", 4000);
    expect(request?.status).toBe("approved");
    expect(decided[0].decidedAt).toBe(4000);
    // Double-decide is a no-op.
    expect(decideApproval(decided, "r1", "rejected", 5000).decided).toBeNull();
  });

  it("expired approvals cannot be decided", () => {
    const queue = requestApproval(
      [],
      { id: "r2", action: "wipe", summary: "Wipe", destructive: true },
      0,
      1000,
    );
    expect(expireApprovals(queue, 2000)[0].status).toBe("expired");
    expect(pendingApprovals(queue, 2000)).toEqual([]);
    expect(decideApproval(queue, "r2", "approved", 2000).decided).toBeNull();
  });
});

describe("health and structured errors", () => {
  it("aggregates severity counts, sources, score and top issues", () => {
    const health = aggregateHealth([
      { source: "asset", severity: "error", message: "missing fox.glb" },
      { source: "rig", severity: "warning", message: "unmapped bone" },
      { source: "script", severity: "info", message: "2 edits" },
      { source: "asset", severity: "warning", message: "unhashed" },
    ]);
    expect(health.status).toBe("error");
    expect(health.counts).toEqual({ error: 1, warning: 2, info: 1 });
    expect(health.bySource.asset).toEqual({ error: 1, warning: 1, info: 0 });
    expect(health.score).toBe(100 - 25 - 10 - 1);
    expect(health.topIssues[0].severity).toBe("error");
    expect(aggregateHealth([])).toMatchObject({ status: "healthy", score: 100 });
  });

  it("structured errors carry hints; diagnostics text is copyable", () => {
    const error = makeStructuredError("E_SAVE", "disk full", 0, "project.ron");
    expect(error.hint).toMatch(/writable/);
    expect(makeStructuredError("E_WAT", "?", 0).hint).toMatch(/diagnostics/);
    const text = diagnosticsText([error], { project: "fox-dialogue", mode: "demo" });
    expect(text).toContain("project: fox-dialogue");
    expect(text).toContain("E_SAVE: disk full");
    expect(text).toContain("context: project.ron");
    expect(diagnosticsText([])).toContain("errors: none");
  });
});

describe("declarative plugin panels", () => {
  it("example panel validates against its granted capability", () => {
    expect(validatePluginPanel(PLUGIN_PANEL_EXAMPLE, ["read-project"])).toEqual([]);
    expect(validatePluginPanel(PLUGIN_PANEL_EXAMPLE, [])).toContain(
      "capability 'read-project' not granted",
    );
  });

  it("rejects undeclared action capabilities, dup fields, bad ids", () => {
    const issues = validatePluginPanel(
      {
        id: "Bad Id!",
        title: "",
        capabilities: ["read-project"],
        fields: [
          { id: "a", label: "A", kind: "select" },
          { id: "a", label: "A2", kind: "text" },
        ],
        actions: [{ id: "go", label: "Go", capability: "network" }],
      },
      ["read-project", "network"],
    );
    expect(issues.length).toBeGreaterThanOrEqual(4);
    expect(issues.join(" ")).toMatch(/did not declare/);
  });

  it("registry refuses duplicates and invalid panels", () => {
    const first = registerPluginPanel([], PLUGIN_PANEL_EXAMPLE, ["read-project"]);
    expect(first.issues).toEqual([]);
    expect(first.registry).toHaveLength(1);
    const dupe = registerPluginPanel(first.registry, PLUGIN_PANEL_EXAMPLE, ["read-project"]);
    expect(dupe.registry).toHaveLength(1);
    expect(dupe.issues.join(" ")).toMatch(/already registered/);
  });
});

describe("onboarding and daily-use audit", () => {
  it("tour progress tracks completion and next step", () => {
    expect(tourProgress([])).toMatchObject({ done: 0, percent: 0 });
    expect(tourProgress([]).next?.id).toBe("palette");
    const all = tourProgress(["palette", "cockpit", "search", "export", "shortcuts"]);
    expect(all.percent).toBe(100);
    expect(all.next).toBeNull();
  });

  it("time-to-task recorder feeds audit metrics", () => {
    let timings = startTask([], "open-palette", 0);
    timings = completeTask(timings, "open-palette", 2000);
    timings = startTask(timings, "open-palette", 10_000);
    timings = completeTask(timings, "open-palette", 14_000);
    timings = startTask(timings, "export", 0); // never completed: excluded
    const metrics = auditMetrics(timings, 3000);
    expect(metrics).toHaveLength(1);
    expect(metrics[0]).toMatchObject({
      task: "open-palette", completions: 2, averageMs: 3000, fastestMs: 2000,
    });
    expect(metrics[0].withinBudget).toBe(false); // median 4000 > 3000
    expect(auditMetrics(timings, 5000)[0].withinBudget).toBe(true);
  });
});

describe("invariants and accessibility", () => {
  it("flags UI-only mutations bypassing the command layer", () => {
    const violations = auditDispatchLog([
      { seq: 1, type: "edit", via: "command" },
      { seq: 2, type: "edit", via: "ui" },
      { seq: 3, type: "seek", via: "ui" },
      { seq: 4, type: "undo", via: "agent" },
      { seq: 5, type: "", via: "system" },
    ]);
    expect(violations.map((v) => v.seq)).toEqual([2, 5]);
    expect(auditDispatchLog([{ seq: 1, type: "edit", via: "command" }])).toEqual([]);
  });

  it("focus order: positive tabIndex first, disabled/hidden/-1 excluded", () => {
    expect(
      focusOrder([
        { id: "a" },
        { id: "b", tabIndex: 2 },
        { id: "c", tabIndex: 1 },
        { id: "d", disabled: true },
        { id: "e", tabIndex: -1 },
        { id: "f", hidden: true },
        { id: "g" },
      ]),
    ).toEqual(["c", "b", "a", "g"]);
  });

  it("aria audit catches missing, vague and duplicate labels", () => {
    const issues = auditAriaLabels([
      { id: "save", label: "Save project" },
      { id: "mystery" },
      { id: "vague", label: "button" },
      { id: "save2", label: "Save project" },
    ]);
    expect(issues).toHaveLength(3);
    expect(auditAriaLabels([{ id: "save", label: "Save project" }])).toEqual([]);
  });
});
