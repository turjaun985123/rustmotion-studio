import { describe, expect, it } from "vitest";
import {
  DEFAULT_AUTOSAVE, LruCache, activatePanel, breakpointForWidth,
  collectPanels, deserializeLayout, frameStats, layoutDiff, movePanelToTabs,
  panelsToHide, percentile, rankRecovery, recoveryPrompt, removePanel,
  resizeSplit, sanitizeTelemetry, serializeLayout, shouldAutosave,
  splitNode, suggestQualityTier, tabsNode, telemetryAllowed,
  validateLayout, validatePluginPanel,
} from "./packLayout";

const layout = splitNode("root", "row", 0.7,
  tabsNode("main", ["viewport", "timeline"], "viewport"),
  tabsNode("side", ["inspector"]));

describe("dock layout", () => {
  it("collect/activate/remove/move/resize", () => {
    expect(collectPanels(layout)).toEqual(["viewport", "timeline", "inspector"]);
    const activated = activatePanel(layout, "timeline");
    expect(JSON.stringify(activated)).toContain('"active":"timeline"');
    const removed = removePanel(layout, "inspector");
    expect(removed && collectPanels(removed)).toEqual(["viewport", "timeline"]);
    expect(removePanel(tabsNode("t", ["only"]), "only")).toBeNull();
    const moved = movePanelToTabs(layout, "inspector", "viewport");
    expect(collectPanels(moved).sort()).toEqual(["inspector", "timeline", "viewport"]);
    const resized = resizeSplit(layout, "root", 2);
    expect(resized.type === "split" && resized.ratio).toBe(0.95);
  });
  it("validate + serialize round trip + diff", () => {
    expect(validateLayout(layout, new Set(["viewport", "timeline", "inspector"]))).toEqual([]);
    const bad = tabsNode("t", ["viewport", "viewport", "ghost"], "nope");
    const codes = validateLayout(bad, new Set(["viewport"])).map((i) => i.code);
    expect(codes).toContain("duplicate-panel");
    expect(codes).toContain("unknown-panel");
    expect(codes).toContain("bad-active");
    expect(deserializeLayout(serializeLayout(layout))).toEqual(layout);
    expect(deserializeLayout("not json")).toBeNull();
    expect(deserializeLayout('{"version":2,"root":{}}')).toBeNull();
    const other = tabsNode("t", ["viewport", "console"]);
    expect(layoutDiff(layout, other)).toEqual({
      added: ["console"], removed: ["timeline", "inspector"],
    });
  });
  it("breakpoints hide low-priority panels", () => {
    expect(breakpointForWidth(500)).toBe("compact");
    expect(breakpointForWidth(1000)).toBe("medium");
    expect(breakpointForWidth(1920)).toBe("wide");
    expect(panelsToHide(["a", "b", "c"], "compact")).toEqual(["c"]);
    expect(panelsToHide(["a", "b", "c"], "wide")).toEqual([]);
  });
});

describe("autosave + recovery", () => {
  it("autosave decision", () => {
    const base = { dirtySinceMs: 0, lastEditMs: 0, lastSaveMs: -100000, nowMs: 40000 };
    expect(shouldAutosave(DEFAULT_AUTOSAVE, base)).toBe(true);
    expect(shouldAutosave(DEFAULT_AUTOSAVE, { ...base, dirtySinceMs: null })).toBe(false);
    expect(shouldAutosave(DEFAULT_AUTOSAVE, { ...base, lastEditMs: 39500 })).toBe(false);
    expect(shouldAutosave(DEFAULT_AUTOSAVE,
      { dirtySinceMs: 0, lastEditMs: 119000, lastSaveMs: 100000, nowMs: 120000 })).toBe(true);
  });
  it("recovery ranking prefers valid hash, then dirty, then newest", () => {
    const ranked = rankRecovery([
      { path: "a", savedAtMs: 300, bytes: 10, hashOk: false, dirty: true },
      { path: "b", savedAtMs: 100, bytes: 10, hashOk: true, dirty: false },
      { path: "c", savedAtMs: 200, bytes: 0, hashOk: true, dirty: true },
      { path: "d", savedAtMs: 50, bytes: 10, hashOk: true, dirty: true },
    ]);
    expect(ranked.map((c) => c.path)).toEqual(["d", "b", "a"]);
    expect(recoveryPrompt(ranked[0] as never, 0)).toContain("newer");
  });
});

describe("plugin UI + perf + telemetry", () => {
  it("plugin panel validation", () => {
    const ok = {
      pluginId: "my-plugin", panelId: "my-panel", title: "Mine",
      capabilities: ["read-scene"], apiVersion: 1,
    };
    expect(validatePluginPanel(ok, new Set())).toEqual([]);
    const bad = { ...ok, pluginId: "Bad Id", apiVersion: 2, capabilities: ["root"] };
    expect(validatePluginPanel(bad, new Set(["my-panel"])).length).toBeGreaterThanOrEqual(4);
  });
  it("frame stats + quality tier + percentile", () => {
    const stats = frameStats([10, 12, 40, 11]);
    expect(stats.count).toBe(4);
    expect(stats.maxMs).toBe(40);
    expect(stats.overBudget).toBe(1);
    expect(percentile([1, 2, 3, 4, 5], 50)).toBe(3);
    expect(suggestQualityTier(frameStats([10, 11]))).toBe("full");
    expect(suggestQualityTier(frameStats([50, 60]))).toBe("quarter");
    expect(frameStats([]).count).toBe(0);
  });
  it("LRU evicts oldest, get refreshes", () => {
    const cache = new LruCache<string, number>(2);
    cache.set("a", 1); cache.set("b", 2);
    expect(cache.get("a")).toBe(1);
    cache.set("c", 3);
    expect(cache.has("b")).toBe(false);
    expect(cache.has("a")).toBe(true);
    expect(cache.size).toBe(2);
  });
  it("telemetry sanitizer drops content, opt-in gate", () => {
    const event = {
      name: "render done!",
      props: { path: "/home/user/secret.ron", frames: 120, ok: true, mode: "final" },
    };
    const clean = sanitizeTelemetry(event);
    expect(clean.props).toEqual({ frames: 120, ok: true, mode: "final" });
    expect(clean.name).not.toContain(" ");
    expect(telemetryAllowed(false, event)).toBeNull();
    expect(telemetryAllowed(true, event)?.props.frames).toBe(120);
  });
});
