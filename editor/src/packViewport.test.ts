import { describe, expect, it } from "vitest";
import {
  angleAroundAxis, applyClick, axisDragParam, cameraBasis, cameraPosition,
  countNodes, dollyBy, emptySelection, fitDistance, flattenOutliner,
  frameBounds, groupByKind, invertSelection, isInSubtree, makeCamera,
  marqueeSelect, namedView, nodePath, normalizeRect, orbitBy,
  outlinerFilterIds, panBy, pickNearest, pixelToNdc, pruneSelection,
  rayAabb, rayFromNdc, rayGroundPlane, scaleFactorFromDrag, selectAll,
  snapAngleDeg, snapValue, softSnap, translateAlongAxis, unionAll, v3,
  type OutlinerNode,
} from "./packViewport";

describe("orbit camera", () => {
  it("yaw/pitch 0 puts camera on +Z", () => {
    const c = makeCamera({ yaw: 0, pitch: 0, distance: 10 });
    expect(cameraPosition(c)).toEqual(v3(0, 0, 10));
  });
  it("clamps pitch and distance", () => {
    const c = orbitBy(makeCamera({ distance: 1 }), 0, 99);
    expect(c.pitch).toBeLessThan(Math.PI / 2);
    expect(dollyBy(c, 1e9).distance).toBeLessThanOrEqual(10000);
    expect(dollyBy(c, -1)).toBe(c);
  });
  it("basis is orthonormal", () => {
    const { forward, right, up } = cameraBasis(makeCamera({ yaw: 0.7, pitch: 0.4 }));
    const dot = (a: typeof forward, b: typeof forward) => a.x * b.x + a.y * b.y + a.z * b.z;
    expect(dot(forward, right)).toBeCloseTo(0);
    expect(dot(forward, up)).toBeCloseTo(0);
    expect(Math.hypot(right.x, right.y, right.z)).toBeCloseTo(1);
  });
  it("pan moves target, named views set angles", () => {
    const c = makeCamera({ yaw: 0, pitch: 0, distance: 10 });
    expect(panBy(c, 100, 0, 1000).target.x).toBeLessThan(0);
    expect(namedView(c, "back").yaw).toBeCloseTo(Math.PI);
    expect(namedView(c, "top").pitch).toBeGreaterThan(1.5);
  });
  it("fitDistance grows for narrow aspect; frameBounds centres", () => {
    expect(fitDistance(2, 50, 0.5)).toBeGreaterThan(fitDistance(2, 50, 2));
    const framed = frameBounds(makeCamera(), { min: v3(-1, -1, -1), max: v3(1, 1, 1) }, 1.6);
    expect(framed.target).toEqual(v3(0, 0, 0));
    expect(framed.distance).toBeGreaterThan(1);
    expect(unionAll([])).toBeNull();
  });
});

describe("picking + gizmo math", () => {
  const cam = makeCamera({ yaw: 0, pitch: 0, distance: 10 });
  it("centre ray hits box ahead, misses box behind", () => {
    const ray = rayFromNdc(cam, { x: 0, y: 0 }, 1.6);
    expect(rayAabb(ray, { min: v3(-1, -1, -1), max: v3(1, 1, 1) })).toBeCloseTo(9);
    expect(rayAabb(ray, { min: v3(-1, -1, 20), max: v3(1, 1, 22) })).toBeNull();
    expect(pixelToNdc({ x: 50, y: 25 }, 100, 100)).toEqual({ x: 0, y: 0.5 });
  });
  it("pickNearest chooses closest; ground plane intersects", () => {
    const ray = rayFromNdc(cam, { x: 0, y: 0 }, 1);
    const hit = pickNearest(ray, [
      { id: "far", bounds: { min: v3(-1, -1, -6), max: v3(1, 1, -4) } },
      { id: "near", bounds: { min: v3(-1, -1, 2), max: v3(1, 1, 4) } },
    ]);
    expect(hit?.id).toBe("near");
    const down = { origin: v3(0, 5, 0), dir: v3(0, -1, 0) };
    expect(rayGroundPlane(down, 0)).toEqual(v3(0, 0, 0));
    expect(rayGroundPlane({ origin: v3(), dir: v3(1, 0, 0) })).toBeNull();
  });
  it("axis drag param + translate", () => {
    const ray = { origin: v3(3, 5, 0), dir: v3(0, -1, 0) };
    expect(axisDragParam(ray, v3(0, 0, 0), v3(1, 0, 0))).toBeCloseTo(3);
    expect(axisDragParam({ origin: v3(), dir: v3(1, 0, 0) }, v3(), v3(1, 0, 0))).toBeNull();
    expect(translateAlongAxis(v3(1, 2, 3), v3(0, 1, 0), 0, 2)).toEqual(v3(1, 4, 3));
  });
  it("angle around axis and scale factor", () => {
    const a = angleAroundAxis(v3(0, 0, -1), v3(), v3(0, 1, 0), v3(1, 0, 0));
    expect(Math.abs(a)).toBeCloseTo(Math.PI / 2);
    expect(scaleFactorFromDrag(2, 3)).toBeCloseTo(1.5);
    expect(scaleFactorFromDrag(0, 3)).toBe(1);
  });
  it("snapping", () => {
    expect(snapValue(1.26, 0.5)).toBe(1.5);
    expect(snapValue(1.26, 0.5, false)).toBe(1.26);
    expect(snapAngleDeg(47)).toBe(45);
    expect(softSnap(1.02, 1, 0.1)).toBe(1);
    expect(softSnap(1.4, 1, 0.1)).toBe(1.4);
  });
});

describe("selection + marquee", () => {
  const ids = ["a", "b", "c", "d"];
  it("click modes", () => {
    let sel = applyClick(emptySelection, ids, "b", "replace");
    sel = applyClick(sel, ids, "d", "range");
    expect(sel.ids).toEqual(["b", "c", "d"]);
    sel = applyClick(sel, ids, "c", "toggle");
    expect(sel.ids).toEqual(["b", "d"]);
    expect(applyClick(sel, ids, "zzz", "replace")).toBe(sel);
    expect(selectAll(ids).ids).toEqual(ids);
    expect(invertSelection(sel, ids).ids).toEqual(["a", "c"]);
    expect(pruneSelection(sel, new Set(["b"])).ids).toEqual(["b"]);
  });
  it("marquee", () => {
    const rect = normalizeRect({ x: 10, y: 10 }, { x: 0, y: 0 });
    const hits = marqueeSelect(
      [{ id: "in", screen: { x: 5, y: 5 } }, { id: "out", screen: { x: 50, y: 5 } }],
      rect,
    );
    expect(hits).toEqual(["in"]);
  });
});

describe("outliner", () => {
  const tree: OutlinerNode[] = [{
    id: "root", name: "Scene", kind: "group", children: [
      { id: "fox", name: "Fox", kind: "mesh", children: [
        { id: "tail", name: "Tail", kind: "mesh", locked: true, children: [] },
      ] },
      { id: "lamp", name: "Lamp", kind: "light", visible: false, children: [] },
    ],
  }];
  it("flatten honours expansion and cascades visible/locked", () => {
    const rows = flattenOutliner(tree, new Set(["root", "fox"]));
    expect(rows.map((r) => r.id)).toEqual(["root", "fox", "tail", "lamp"]);
    expect(rows.find((r) => r.id === "tail")?.effectivelyLocked).toBe(true);
    expect(rows.find((r) => r.id === "lamp")?.effectivelyVisible).toBe(false);
    expect(flattenOutliner(tree, new Set()).map((r) => r.id)).toEqual(["root"]);
  });
  it("filter keeps ancestors; path/subtree/count/group", () => {
    expect([...outlinerFilterIds(tree, "tail")].sort()).toEqual(["fox", "root", "tail"]);
    expect(nodePath(tree, "tail")).toEqual(["root", "fox", "tail"]);
    expect(isInSubtree(tree, "fox", "tail")).toBe(true);
    expect(isInSubtree(tree, "tail", "fox")).toBe(false);
    expect(countNodes(tree)).toBe(4);
    expect(groupByKind(flattenOutliner(tree, new Set(["root"]))).map((g) => g.kind))
      .toEqual(["group", "mesh", "light"]);
  });
});
