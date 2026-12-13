import { describe, expect, it } from "vitest";
import {
  approvalNeeded, assetFilter, assetThumbState, batchApplyPreview,
  captionSafeGuide, clipboardOps, completionFilter, debugModePass,
  denseSceneBudget, dropKind, gizmoDragEnd, gizmoDragMove, gizmoDragStart,
  gizmoHitTest, gotoDefinition, graphAddEdge, graphLayout, healthSummary,
  inspectorFields, keyboardNavOrder, mergeResolve, pluginPanelMessage,
  prefabOverrideDiff, previewSource, progressLabel, quadLayout,
  recoveryDiff, redock, replHistory, screenshotGoldenDiff, searchAll,
  shortcutConflicts, shortcutFor, templateStarters, transportAck,
  transportResend, transportSend, type GraphNode,
} from "./partialEditor";

describe("gizmo drag wiring", () => {
  it("drag move snaps and end commits undoable", () => {
    let d = gizmoDragStart("x", { x: 0, y: 0 }, 1);
    d = gizmoDragMove(d, { x: 55, y: 0 }, 50, 0.5);
    expect(d.currentValue).toBe(2);
    expect(gizmoDragEnd(d, true)).toEqual({ value: 2, undoable: true });
    expect(gizmoDragEnd(d, false).value).toBe(1);
  });
  it("hit test picks nearest handle", () => {
    expect(gizmoHitTest({ x: 10, y: 0 }, [
      { id: "x", at: { x: 12, y: 0 }, radius: 8 },
      { id: "y", at: { x: 0, y: 20 }, radius: 8 },
    ])).toBe("x");
    expect(gizmoHitTest({ x: 99, y: 99 }, [])).toBeNull();
  });
});

describe("viewport partials", () => {
  it("debug modes, quad, golden, budget", () => {
    expect(debugModePass("wireframe")).toBe("debug_wireframe");
    expect(quadLayout(800, 600)).toHaveLength(4);
    expect(screenshotGoldenDiff([1, 2], [1, 3], 1).pass).toBe(true);
    expect(denseSceneBudget(9000, 10, 30)).toHaveLength(2);
  });
});

describe("store transport + shortcuts + inspector", () => {
  it("transport ack/resend", () => {
    let c = { seq: 0, pending: new Map<number, string>(), connected: true };
    const sent = transportSend(c, "edit"); c = sent.client;
    expect(transportResend(c)).toEqual([1]);
    expect(transportResend(transportAck(c, 1))).toEqual([]);
  });
  it("live shortcut handler + conflicts", () => {
    const b = { "ctrl+s": "save", "ctrl+shift+s": "save_as" };
    expect(shortcutFor(b, "s", true, false)).toBe("save");
    expect(shortcutConflicts({ "ctrl+s": "save", "ctrl+w": "save" })).toHaveLength(1);
  });
  it("schema inspector validates", () => {
    const fields = inspectorFields(
      [{ name: "roughness", type: "number", min: 0, max: 1 }],
      { roughness: 2 });
    expect(fields[0].error).toContain("above");
  });
});

describe("assets + material graph", () => {
  it("filter tags/favorites/thumbs", () => {
    const items = [
      { id: "1", name: "fox", tags: ["hero"], favorite: true, thumbHash: "abc" },
      { id: "2", name: "crate", tags: [], favorite: false, thumbHash: null },
    ];
    expect(assetFilter(items, "", "hero", false)).toHaveLength(1);
    expect(assetThumbState(items[1])).toBe("placeholder");
  });
  it("graph edge cycle guard + layout", () => {
    const nodes: GraphNode[] = [
      { id: "tex", kind: "texture", x: 0, y: 0, inputs: [] },
      { id: "out", kind: "output", x: 0, y: 0, inputs: [] },
    ];
    const ok = graphAddEdge(nodes, "tex", "out");
    expect(ok.error).toBeNull();
    expect(graphAddEdge(ok.nodes, "out", "tex").error).toBe("cycle");
    expect(graphLayout(ok.nodes).find((n) => n.id === "out")!.x).toBeGreaterThan(0);
  });
});

describe("workflows partials", () => {
  it("lsp/repl/recovery/search/batch", () => {
    expect(completionFilter(["move", "morph"], "mo")).toEqual(["morph", "move"]);
    expect(gotoDefinition([{ name: "move", line: 3 }], "move")).toBe(3);
    expect(replHistory([{ input: "a", output: "", ok: true }], 5)).toEqual(["a"]);
    expect(recoveryDiff({ a: "1" }, { a: "2", b: "3" })).toHaveLength(2);
    const hits = searchAll([
      { kind: "comment", id: "1", label: "fox note" },
      { kind: "parameter", id: "2", label: "fox_speed" },
    ], "fox");
    expect(hits[0].kind).toBe("parameter");
    expect(batchApplyPreview([1, 2], (n) => `set ${n}`).count).toBe(2);
  });
  it("drop/clipboard/prefab/dock/nav/plugin", () => {
    expect(dropKind("scene.ron")).toBe("scene");
    expect(dropKind("pack.usdz")).toBe("package");
    expect(clipboardOps()).toContain("paste_instance");
    expect(prefabOverrideDiff({ a: "1" }, { a: "2", b: "3" })).toEqual(["a", "b"]);
    expect(redock({}, "inspector", "left").inspector).toBe("left");
    expect(keyboardNavOrder(["a", "b"], "b", 1)).toBe("a");
    expect(pluginPanelMessage("p", "eval", null).ok).toBe(false);
  });
  it("approval/merge/progress/health/templates/preview/caption", () => {
    expect(approvalNeeded("render_frames_overwrite", false)).toBe(true);
    expect(mergeResolve("a", "b", "c").conflict).toBe(true);
    expect(progressLabel("import", 1, 4)).toContain("25%");
    expect(healthSummary([{ name: "script", issues: 2 }]).worst).toBe("script");
    expect(templateStarters()).toContain("rigging");
    expect(previewSource(true)).toBe("engine");
    expect(captionSafeGuide(1920, 1080, 0.05).w).toBeCloseTo(1728);
  });
});
