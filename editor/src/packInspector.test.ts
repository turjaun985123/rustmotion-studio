import { describe, expect, it } from "vitest";
import {
  LogBuffer, assetKindCounts, bestRelink, boneDepth, commentsAtFrame,
  diagnosticCounts, downstreamNodes, duplicateAssets, fieldsChanged,
  formatBytes, getPath, groupFields, mixedValue, normalizeWeights,
  openThreads, orphanedComments, parseNumericInput, portCompatible,
  queryAssets, relinkScore, resolveThread, setPath, sortDiagnostics,
  threadCounts, topoSortGraph, validateFieldValue, validateGraph,
  validateRig, type AssetItem, type FieldSchema, type GraphNode,
} from "./packInspector";

describe("inspector schema", () => {
  const opacity: FieldSchema = { key: "opacity", label: "Opacity", type: "number", min: 0, max: 1, group: "Look" };
  it("validates each field type", () => {
    expect(validateFieldValue(opacity, 0.5)).toEqual({ ok: true, value: 0.5 });
    expect(validateFieldValue(opacity, 2).ok).toBe(false);
    expect(validateFieldValue({ key: "n", label: "N", type: "integer" }, 2.6))
      .toEqual({ ok: true, value: 3 });
    expect(validateFieldValue({ key: "b", label: "B", type: "boolean" }, "yes").ok).toBe(false);
    expect(validateFieldValue(
      { key: "m", label: "M", type: "enum", options: ["a", "b"] }, "c").ok).toBe(false);
    expect(validateFieldValue({ key: "c", label: "C", type: "color" }, "#FF8800"))
      .toEqual({ ok: true, value: "#ff8800" });
    expect(validateFieldValue({ key: "v", label: "V", type: "vec3" }, { x: 1, y: 2, z: 3 }).ok).toBe(true);
    expect(validateFieldValue({ key: "v", label: "V", type: "vec3" }, { x: 1 }).ok).toBe(false);
  });
  it("numeric input, grouping, mixed values, paths, changed fields", () => {
    expect(parseNumericInput(opacity, "0.25")).toBe(0.25);
    expect(parseNumericInput(opacity, "abc")).toBeNull();
    expect(parseNumericInput(opacity, "")).toBeNull();
    expect(groupFields([opacity, { key: "x", label: "X", type: "number" }])
      .map((g) => g.group)).toEqual(["Look", "General"]);
    expect(mixedValue([1, 1])).toEqual({ mixed: false, value: 1 });
    expect(mixedValue([1, 2]).mixed).toBe(true);
    const obj = { transform: { position: { x: 1 } } };
    expect(getPath(obj, "transform.position.x")).toBe(1);
    const next = setPath(obj, "transform.position.x", 5);
    expect(getPath(next, "transform.position.x")).toBe(5);
    expect(getPath(obj, "transform.position.x")).toBe(1);
    expect(fieldsChanged([opacity], { opacity: 1 }, { opacity: 0.5 })).toEqual(["opacity"]);
  });
});

describe("asset browser", () => {
  const assets: AssetItem[] = [
    { id: "1", name: "fox.glb", kind: "mesh", bytes: 2048, modifiedMs: 10, tags: ["hero"], hash: "aaa" },
    { id: "2", name: "sky.png", kind: "texture", bytes: 512, modifiedMs: 20, hash: "bbb" },
    { id: "3", name: "fox-copy.glb", kind: "mesh", bytes: 2048, modifiedMs: 30, hash: "aaa" },
    { id: "4", name: "lost.wav", kind: "audio", bytes: 100, modifiedMs: 5, missing: true },
  ];
  it("query filters and sorts", () => {
    expect(queryAssets(assets, { kinds: new Set(["mesh"]) }).map((a) => a.id)).toEqual(["3", "1"]);
    expect(queryAssets(assets, { text: "hero" }).map((a) => a.id)).toEqual(["1"]);
    expect(queryAssets(assets, { onlyMissing: true }).map((a) => a.id)).toEqual(["4"]);
    expect(queryAssets(assets, { sortBy: "size", descending: true })[0]?.bytes).toBe(2048);
    expect(assetKindCounts(assets)).toEqual({ mesh: 2, texture: 1, audio: 1 });
  });
  it("formatBytes, relink, duplicates", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatBytes(5 * 1024 * 1024)).toBe("5.0 MB");
    const missing = assets[3] as AssetItem;
    expect(relinkScore(missing, { ...missing, id: "9", missing: false })).toBeGreaterThanOrEqual(80);
    expect(bestRelink(missing, assets)).toBeNull();
    expect(bestRelink(missing, [{ ...missing, id: "9", missing: false }])?.id).toBe("9");
    expect(duplicateAssets(assets)).toHaveLength(1);
  });
});

describe("material graph", () => {
  const nodes: GraphNode[] = [
    { id: "tex", kind: "texture", inputs: [], outputs: [{ name: "color", type: "color" }] },
    { id: "mix", kind: "mix", inputs: [{ name: "a", type: "vec3" }, { name: "t", type: "float" }],
      outputs: [{ name: "out", type: "vec3" }] },
    { id: "out", kind: "output", inputs: [{ name: "surface", type: "vec3" }], outputs: [] },
  ];
  const edges = [
    { fromNode: "tex", fromPort: "color", toNode: "mix", toPort: "a" },
    { fromNode: "mix", fromPort: "out", toNode: "out", toPort: "surface" },
  ];
  it("port compatibility + validation + topo + downstream", () => {
    expect(portCompatible("float", "vec3")).toBe(true);
    expect(portCompatible("texture", "float")).toBe(false);
    expect(validateGraph(nodes, edges)).toEqual([]);
    expect(topoSortGraph(nodes, edges)).toEqual(["tex", "mix", "out"]);
    expect([...downstreamNodes(edges, "tex")].sort()).toEqual(["mix", "out"]);
    const cyclic = [...edges, { fromNode: "out", fromPort: "x", toNode: "tex", toPort: "y" }];
    expect(topoSortGraph(nodes, cyclic)).toBeNull();
    expect(validateGraph(nodes, cyclic).join(" ")).toContain("cycle");
    const dup = [...edges, edges[0] as never];
    expect(validateGraph(nodes, dup).join(" ")).toContain("fed twice");
  });
});

describe("rig + diagnostics + console + review", () => {
  it("rig validation, depth, weights", () => {
    const bones = [
      { id: "hips", name: "Hips", parentId: null, length: 1 },
      { id: "spine", name: "Spine", parentId: "hips", length: 1 },
      { id: "head", name: "Head", parentId: "spine", length: 1 },
    ];
    expect(validateRig(bones)).toEqual([]);
    expect(boneDepth(bones, "head")).toBe(2);
    expect(validateRig([{ id: "a", name: "A", parentId: "ghost", length: -1 }]).length)
      .toBeGreaterThanOrEqual(2);
    const w = normalizeWeights({ a: 2, b: 1, c: 1, d: 0, e: 0.5 }, 2);
    expect(Object.keys(w).sort()).toEqual(["a", "b"]);
    expect(Object.values(w).reduce((s, v) => s + v, 0)).toBeCloseTo(1);
    expect(normalizeWeights({})).toEqual({});
  });
  it("diagnostics sort/count; log buffer ring + filter", () => {
    const diags = [
      { severity: "info" as const, message: "i", line: 1, column: 1 },
      { severity: "error" as const, message: "e", line: 5, column: 1 },
      { severity: "warning" as const, message: "w", line: 2, column: 1 },
    ];
    expect(sortDiagnostics(diags).map((d) => d.severity)).toEqual(["error", "warning", "info"]);
    expect(diagnosticCounts(diags)).toEqual({ error: 1, warning: 1, info: 1 });
    const log = new LogBuffer(2);
    log.push({ atMs: 0, level: "info", text: "hello" });
    log.push({ atMs: 1, level: "error", text: "boom" });
    log.push({ atMs: 2, level: "info", text: "world" });
    expect(log.size).toBe(2);
    expect(log.filter(new Set(["error"])).map((e) => e.text)).toEqual(["boom"]);
    expect(log.filter(new Set(["info", "error"]), "wor")).toHaveLength(1);
  });
  it("review threads", () => {
    const comments = [
      { id: "1", author: "a", text: "fix", atMs: 0, frame: 10, nodeId: "fox" },
      { id: "2", author: "b", text: "done", atMs: 1, frame: 20, nodeId: "gone", resolved: true },
    ];
    expect(openThreads(comments)).toHaveLength(1);
    expect(threadCounts(comments)).toEqual({ open: 1, resolved: 1, total: 2 });
    expect(commentsAtFrame(comments, 12, 5).map((c) => c.id)).toEqual(["1"]);
    expect(orphanedComments(comments, new Set(["fox"])).map((c) => c.id)).toEqual(["2"]);
    expect(resolveThread(comments, "1")[0]?.resolved).toBe(true);
  });
});
