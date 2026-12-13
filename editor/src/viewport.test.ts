import { describe, expect, it } from "vitest";
import type { Aabb, Transform, Vec3 } from "./types";
import {
  DEBUG_VIEWS,
  DEFAULT_SHORTCUTS,
  FIRST_RUN_TOUR,
  VIEWPORT_BUDGETS,
  VIEWPORT_INVARIANTS,
  abCompareDescriptor,
  addBookmark,
  addVec3,
  agentPresence,
  applyBookmark,
  applyFraming,
  applyShotBookmark,
  applyTransformDelta,
  axesOverlay,
  backingStoreSize,
  basisFromEulerDeg,
  basisFromQuaternion,
  blockingExercise,
  boundsMeasurement,
  boundsSize,
  cameraPosition,
  classifyGesture,
  clickSelect,
  compareSnapshots,
  createSnapshot,
  crossVec3,
  defaultCamera,
  defaultViewportState,
  defaultVisibility,
  deleteBookmark,
  deserializeViewportState,
  devicePixelsToNdc,
  dollyCamera,
  dotVec3,
  dragPlane,
  dragRotate,
  dragScale,
  dragTranslate,
  dropPlacement,
  eulerDegFromBasis,
  filteredSelect,
  formatTransform,
  frameAll,
  frameBounds,
  frameSelected,
  gizmoBasis,
  gizmoHandles,
  gridOverlay,
  groundSnapDelta,
  headroomCheck,
  hideNodes,
  isolateNodes,
  layoutViews,
  lengthVec3,
  lerpCamera,
  lockNodes,
  marqueeSelect,
  measureAngle,
  measureDistance,
  measurementOverlay,
  nextTourStep,
  normalizeVec3,
  orbitCamera,
  overlayDescriptor,
  panCamera,
  parseTransform,
  perfOverlayLines,
  pivotPoint,
  placementPoint,
  pointerToNdc,
  presetCamera,
  projectPoint,
  qualityDescriptor,
  rayFromNdc,
  rayHandleHit,
  rayPlaneIntersect,
  rebindShortcut,
  regionOfInterest,
  roiCropDescriptor,
  ruleOfThirdsPoints,
  safeAreaOverlays,
  safeAreaRect,
  scaleVec3,
  sceneStatsLines,
  scrubByPixels,
  frameAtTime,
  selectionAfterClick,
  selectionHighlight,
  serializeViewportState,
  setTransformComponent,
  showAllNodes,
  showNodes,
  snapAngle,
  snapFrame,
  snapGround,
  snapScalar,
  snapTimeToFrame,
  snapToPoints,
  snapToSurface,
  snapVec3,
  soloNode,
  stylusBrushScale,
  subVec3,
  toggleSelection,
  tourStep,
  unionBounds,
  unsupportedFeature,
  validateShortcuts,
  validateViewportState,
  viewBasis,
  viewportAppearance,
  viewportErrorState,
  visibleOverlays,
  worldBasis,
  zoomCamera,
  zoomToCursor,
  type BlockingNode,
  type SelectableNode,
  type ViewportCamera,
} from "./viewport";

function cam(partial: Partial<ViewportCamera> = {}): ViewportCamera {
  return {
    target: { x: 0, y: 0, z: 0 },
    yaw: 0,
    pitch: 0,
    distance: 10,
    fovDeg: 90,
    projection: "perspective",
    orthoHeight: 4,
    ...partial,
  };
}

function box(cx: number, cy: number, cz: number, size = 1): Aabb {
  const h = size / 2;
  return {
    min: { x: cx - h, y: cy - h, z: cz - h },
    max: { x: cx + h, y: cy + h, z: cz + h },
  };
}

function node(partial: Partial<SelectableNode> & { uid: string }): SelectableNode {
  return { bounds: box(0, 0, 0), ...partial };
}

function transformAt(position: Vec3): Transform {
  return {
    position,
    rotation_euler_deg: { x: 0, y: 0, z: 0 },
    scale: { x: 1, y: 1, z: 1 },
  };
}

describe("vec3 helpers", () => {
  it("adds, subtracts, scales, dots and crosses", () => {
    const a = { x: 1, y: 2, z: 3 };
    const b = { x: 4, y: -1, z: 0.5 };
    expect(addVec3(a, b)).toEqual({ x: 5, y: 1, z: 3.5 });
    expect(subVec3(a, b)).toEqual({ x: -3, y: 3, z: 2.5 });
    expect(scaleVec3(a, 2)).toEqual({ x: 2, y: 4, z: 6 });
    expect(dotVec3(a, b)).toBeCloseTo(3.5);
    expect(crossVec3({ x: 1, y: 0, z: 0 }, { x: 0, y: 1, z: 0 })).toEqual({
      x: 0,
      y: 0,
      z: 1,
    });
  });

  it("normalizes and guards the zero vector", () => {
    expect(lengthVec3(normalizeVec3({ x: 3, y: 4, z: 0 }))).toBeCloseTo(1);
    expect(normalizeVec3({ x: 0, y: 0, z: 0 })).toEqual({ x: 0, y: 0, z: 0 });
  });
});

describe("viewport camera", () => {
  it("places the front camera on +Z looking down -Z", () => {
    expect(cameraPosition(cam())).toEqual({ x: 0, y: 0, z: 10 });
    const basis = viewBasis(cam());
    expect(basis.forward).toEqual({ x: 0, y: 0, z: -1 });
    expect(basis.right).toEqual({ x: 1, y: 0, z: 0 });
    expect(basis.up).toEqual({ x: 0, y: 1, z: 0 });
  });

  it("orbits yaw/pitch, keeps target, clamps pitch at the pole", () => {
    const orbited = orbitCamera(cam(), 100, -50);
    expect(orbited.yaw).toBeCloseTo(-0.5);
    expect(orbited.pitch).toBeCloseTo(-0.25);
    expect(orbited.target).toEqual({ x: 0, y: 0, z: 0 });
    expect(orbitCamera(cam(), 0, 100000).pitch).toBe(
      VIEWPORT_BUDGETS.maxPitchRad,
    );
    expect(orbitCamera(cam(), 0, -100000).pitch).toBe(
      -VIEWPORT_BUDGETS.maxPitchRad,
    );
  });

  it("pans grab-the-world in perspective and orthographic", () => {
    // fov 90, distance 10, height 1000: 0.02 world units per px.
    const panned = panCamera(cam(), 100, 100, 1000);
    expect(panned.target.x).toBeCloseTo(-2);
    expect(panned.target.y).toBeCloseTo(2);
    const ortho = panCamera(
      cam({ projection: "orthographic", orthoHeight: 10 }),
      100,
      -50,
      1000,
    );
    expect(ortho.target.x).toBeCloseTo(-1);
    expect(ortho.target.y).toBeCloseTo(-0.5);
  });

  it("zooms by factor and clamps to budgets", () => {
    const zoomed = zoomCamera(cam(), 2);
    expect(zoomed.distance).toBeCloseTo(5);
    expect(zoomed.orthoHeight).toBeCloseTo(2);
    expect(zoomCamera(cam(), 1e9).distance).toBe(VIEWPORT_BUDGETS.minDistance);
    expect(zoomCamera(cam(), 0).distance).toBeCloseTo(10);
  });

  it("dollies target and camera together, distance unchanged", () => {
    const dollied = dollyCamera(cam(), 2);
    expect(dollied.target).toEqual({ x: 0, y: 0, z: -2 });
    expect(dollied.distance).toBe(10);
    expect(cameraPosition(dollied).z).toBeCloseTo(8);
  });

  it("zoom-to-cursor keeps the cursor world point fixed (perspective)", () => {
    const camera = cam({ fovDeg: 50 });
    const ndc = { x: 0.4, y: -0.3 };
    const ray = rayFromNdc(camera, ndc, 16 / 9);
    const point = rayPlaneIntersect(ray, camera.target, { x: 0, y: 0, z: -1 });
    expect(point).not.toBeNull();
    const zoomed = zoomToCursor(camera, ndc, 2, 16 / 9);
    expect(zoomed.distance).toBeCloseTo(5);
    const projected = projectPoint(point as Vec3, zoomed, 16 / 9);
    expect(projected.ndc.x).toBeCloseTo(ndc.x, 9);
    expect(projected.ndc.y).toBeCloseTo(ndc.y, 9);
  });

  it("zoom-to-cursor keeps the cursor world point fixed (orthographic)", () => {
    const camera = cam({ projection: "orthographic", orthoHeight: 8 });
    const ndc = { x: -0.25, y: 0.5 };
    const ray = rayFromNdc(camera, ndc, 1.5);
    const point = rayPlaneIntersect(ray, camera.target, { x: 0, y: 0, z: -1 });
    const zoomed = zoomToCursor(camera, ndc, 0.5, 1.5);
    expect(zoomed.orthoHeight).toBeCloseTo(16);
    const projected = projectPoint(point as Vec3, zoomed, 1.5);
    expect(projected.ndc.x).toBeCloseTo(ndc.x, 9);
    expect(projected.ndc.y).toBeCloseTo(ndc.y, 9);
  });

  it("provides front/side/top/perspective presets with matched ortho size", () => {
    const base = cam();
    const front = presetCamera("front", base);
    expect(front.projection).toBe("orthographic");
    expect(front.yaw).toBe(0);
    expect(front.orthoHeight).toBeCloseTo(20); // 2*10*tan(45)
    const side = presetCamera("side", base);
    expect(cameraPosition(side).x).toBeCloseTo(10);
    expect(cameraPosition(side).z).toBeCloseTo(0);
    const top = presetCamera("top", base);
    expect(cameraPosition(top).y).toBeGreaterThan(9.9);
    const perspective = presetCamera("perspective", front);
    expect(perspective.projection).toBe("perspective");
    expect(perspective.projectionBlend).toBe(0);
  });

  it("lerps cameras with shortest-arc yaw and projection blend", () => {
    const a = cam({ yaw: (350 * Math.PI) / 180, distance: 4 });
    const b = cam({
      yaw: (10 * Math.PI) / 180,
      distance: 16,
      projection: "orthographic",
    });
    const mid = lerpCamera(a, b, 0.5);
    expect(Math.abs(Math.sin(mid.yaw))).toBeLessThan(1e-9);
    expect(Math.cos(mid.yaw)).toBeCloseTo(1);
    expect(mid.distance).toBeCloseTo(8); // geometric midpoint
    expect(mid.projectionBlend).toBeCloseTo(0.5);
    expect(lerpCamera(a, b, 0).projection).toBe("perspective");
    expect(lerpCamera(a, b, 1).projection).toBe("orthographic");
    expect(lerpCamera(a, b, 2).distance).toBeCloseTo(16);
  });
});

describe("projection, rays and pointer mapping", () => {
  it("projects center, offset and behind points", () => {
    const center = projectPoint({ x: 0, y: 0, z: 0 }, cam(), 1);
    expect(center.ndc).toEqual({ x: 0, y: 0 });
    expect(center.depth).toBeCloseTo(10);
    expect(center.behind).toBe(false);
    const offset = projectPoint({ x: 5, y: -5, z: 0 }, cam(), 1);
    expect(offset.ndc.x).toBeCloseTo(0.5);
    expect(offset.ndc.y).toBeCloseTo(-0.5);
    const behind = projectPoint({ x: 0, y: 0, z: 20 }, cam(), 1);
    expect(behind.behind).toBe(true);
    expect(behind.depth).toBeLessThan(0);
  });

  it("orthographic projection ignores distance", () => {
    const camera = cam({ projection: "orthographic", orthoHeight: 4 });
    const near = projectPoint({ x: 2, y: 1, z: 0 }, camera, 2);
    const far = projectPoint({ x: 2, y: 1, z: -50 }, camera, 2);
    expect(near.ndc).toEqual({ x: 0.5, y: 0.5 });
    expect(far.ndc).toEqual(near.ndc);
    expect(far.depth).toBeGreaterThan(near.depth);
  });

  it("blends NDC during a smooth projection switch", () => {
    const point = { x: 2, y: 1, z: 0 };
    const persp = projectPoint(point, cam({ projectionBlend: 0 }), 1).ndc;
    const ortho = projectPoint(point, cam({ projectionBlend: 1 }), 1).ndc;
    const mid = projectPoint(point, cam({ projectionBlend: 0.5 }), 1).ndc;
    expect(mid.x).toBeCloseTo((persp.x + ortho.x) / 2);
    expect(mid.y).toBeCloseTo((persp.y + ortho.y) / 2);
  });

  it("rayFromNdc round-trips through projectPoint in both projections", () => {
    for (const projection of ["perspective", "orthographic"] as const) {
      const camera = cam({ projection, yaw: 0.4, pitch: 0.3, fovDeg: 55 });
      const ndc = { x: 0.3, y: -0.2 };
      const ray = rayFromNdc(camera, ndc, 16 / 9);
      const point = addVec3(ray.origin, scaleVec3(ray.dir, 7));
      const projected = projectPoint(point, camera, 16 / 9);
      expect(projected.ndc.x).toBeCloseTo(ndc.x, 9);
      expect(projected.ndc.y).toBeCloseTo(ndc.y, 9);
      expect(projected.behind).toBe(false);
    }
  });

  it("maps pointers to NDC identically at any device pixel ratio", () => {
    const rect = { left: 100, top: 50, width: 800, height: 600 };
    expect(pointerToNdc(500, 350, rect, 1)).toEqual({ x: 0, y: 0 });
    expect(pointerToNdc(500, 350, rect, 2)).toEqual({ x: 0, y: 0 });
    expect(pointerToNdc(100, 50, rect, 2)).toEqual({ x: -1, y: 1 });
    expect(pointerToNdc(900, 650, rect, 3)).toEqual({ x: 1, y: -1 });
    // Device-pixel offsets scale back through the ratio.
    expect(devicePixelsToNdc(800, 600, rect, 2)).toEqual({ x: 0, y: 0 });
    expect(backingStoreSize(rect, 2)).toEqual({ width: 1600, height: 1200 });
  });
});

describe("framing and pivots", () => {
  it("frames bounds so every corner projects inside the viewport", () => {
    const bounds = box(1, 2, 3, 2);
    const framing = frameBounds(bounds, 60, 16 / 9, 1.05);
    expect(framing.target).toEqual({ x: 1, y: 2, z: 3 });
    const camera = applyFraming(cam({ fovDeg: 60, yaw: 0.6, pitch: 0.4 }), framing);
    for (const x of [bounds.min.x, bounds.max.x]) {
      for (const y of [bounds.min.y, bounds.max.y]) {
        for (const z of [bounds.min.z, bounds.max.z]) {
          const projected = projectPoint({ x, y, z }, camera, 16 / 9);
          expect(Math.abs(projected.ndc.x)).toBeLessThanOrEqual(1.001);
          expect(Math.abs(projected.ndc.y)).toBeLessThanOrEqual(1.001);
        }
      }
    }
  });

  it("frameSelected/frameAll union bounds and reject empty input", () => {
    expect(frameSelected([], 45, 1)).toBeNull();
    const framing = frameAll([box(-2, 0, 0), box(2, 0, 0)], 45, 1);
    expect(framing?.target.x).toBeCloseTo(0);
    expect(unionBounds([box(0, 0, 0), box(4, 0, 0)])?.max.x).toBeCloseTo(4.5);
    expect(unionBounds([])).toBeNull();
  });

  it("resolves median, active, origin and cursor pivots", () => {
    const centers = [
      { x: 0, y: 0, z: 0 },
      { x: 2, y: 4, z: -2 },
      { x: 4, y: 4, z: 2 },
      { x: 10, y: 8, z: 6 },
    ];
    expect(pivotPoint("median", centers)).toEqual({ x: 3, y: 4, z: 1 });
    expect(pivotPoint("active", centers, centers[3])).toEqual(centers[3]);
    expect(pivotPoint("active", centers, null)).toEqual({ x: 3, y: 4, z: 1 });
    expect(pivotPoint("origin", centers)).toEqual({ x: 0, y: 0, z: 0 });
    expect(pivotPoint("cursor", centers, null, { x: 9, y: 9, z: 9 })).toEqual({
      x: 9,
      y: 9,
      z: 9,
    });
    expect(pivotPoint("median", [])).toEqual({ x: 0, y: 0, z: 0 });
  });
});

describe("gizmos", () => {
  it("builds bases from euler and quaternion, round-trips euler", () => {
    const yaw90 = basisFromEulerDeg({ x: 0, y: 90, z: 0 });
    expect(yaw90.x.x).toBeCloseTo(0);
    expect(yaw90.x.z).toBeCloseTo(-1);
    const s = Math.SQRT1_2;
    const quat = basisFromQuaternion({ x: 0, y: s, z: 0, w: s });
    expect(quat.x.z).toBeCloseTo(-1);
    expect(basisFromQuaternion({ x: 0, y: 0, z: 0, w: 0 })).toEqual(worldBasis());
    const euler = eulerDegFromBasis(basisFromEulerDeg({ x: 10, y: 20, z: 30 }));
    expect(euler.x).toBeCloseTo(10, 6);
    expect(euler.y).toBeCloseTo(20, 6);
    expect(euler.z).toBeCloseTo(30, 6);
  });

  it("resolves world/local/parent gizmo spaces with fallback", () => {
    const local = basisFromEulerDeg({ x: 0, y: 90, z: 0 });
    expect(gizmoBasis("local", local)).toBe(local);
    expect(gizmoBasis("parent", local, worldBasis())).toEqual(worldBasis());
    expect(gizmoBasis("local", null)).toEqual(worldBasis());
    expect(gizmoBasis("world", local)).toEqual(worldBasis());
  });

  it("exposes axis endpoints and plane handles", () => {
    const handles = gizmoHandles({ x: 1, y: 2, z: 3 }, worldBasis(), 2);
    expect(handles.axes.x.end).toEqual({ x: 3, y: 2, z: 3 });
    expect(handles.axes.y.end).toEqual({ x: 1, y: 4, z: 3 });
    expect(handles.planes.xy.center.x).toBeCloseTo(1.7);
    expect(handles.planes.xy.corners).toHaveLength(4);
  });

  it("hit-tests axis and plane handles, misses cleanly", () => {
    const handles = gizmoHandles({ x: 0, y: 0, z: 0 }, worldBasis(), 2);
    const axisRay = { origin: { x: 1, y: 0.05, z: 5 }, dir: { x: 0, y: 0, z: -1 } };
    const axisHit = rayHandleHit(axisRay, handles, 0.1);
    expect(axisHit?.kind).toBe("axis");
    expect(axisHit?.axis).toBe("x");
    expect(rayHandleHit(axisRay, handles, 0.01)).toBeNull();
    const planeRay = { origin: { x: 0.7, y: 0.7, z: 5 }, dir: { x: 0, y: 0, z: -1 } };
    const planeHit = rayHandleHit(planeRay, handles, 0.1);
    expect(planeHit?.kind).toBe("plane");
    expect(planeHit?.plane).toBe("xy");
  });

  it("drags translate, rotate, scale and plane with exact math", () => {
    const pivot = { x: 0, y: 0, z: 0 };
    const rayAt = (x: number, y: number) => ({
      origin: { x, y, z: 5 },
      dir: { x: 0, y: 0, z: -1 },
    });
    const translate = dragTranslate(rayAt(0, 0), rayAt(1.5, 0), { x: 1, y: 0, z: 0 }, pivot);
    expect(translate.amount).toBeCloseTo(1.5);
    expect(translate.vector).toEqual({ x: 1.5, y: 0, z: 0 });
    const rotate = dragRotate(rayAt(1, 0), rayAt(0, 1), { x: 0, y: 0, z: 1 }, pivot);
    expect(rotate.angleDeg).toBeCloseTo(90);
    const scale = dragScale(rayAt(1, 0), rayAt(2, 0), { x: 1, y: 0, z: 0 }, pivot);
    expect(scale.factor).toBeCloseTo(2);
    expect(dragScale(rayAt(0, 0), rayAt(2, 0), { x: 1, y: 0, z: 0 }, pivot).factor).toBe(1);
    const plane = dragPlane(rayAt(0, 0), rayAt(0.5, -0.25), { x: 0, y: 0, z: 1 }, pivot);
    expect(plane).toEqual({ x: 0.5, y: -0.25, z: 0 });
    const parallel = dragPlane(
      { origin: { x: 0, y: 0, z: 5 }, dir: { x: 1, y: 0, z: 0 } },
      rayAt(0, 0),
      { x: 0, y: 0, z: 1 },
      pivot,
    );
    expect(parallel).toBeNull();
  });

  it("applies multi-object translate/rotate/scale around a pivot", () => {
    const pivot = { x: 0, y: 0, z: 0 };
    const moved = applyTransformDelta(
      [transformAt({ x: 1, y: 0, z: 0 }), transformAt({ x: 0, y: 2, z: 0 })],
      "translate",
      { vector: { x: 0, y: 0, z: 3 } },
      pivot,
    );
    expect(moved[0].position).toEqual({ x: 1, y: 0, z: 3 });
    expect(moved[1].position).toEqual({ x: 0, y: 2, z: 3 });

    const rotated = applyTransformDelta(
      [transformAt({ x: 1, y: 0, z: 0 })],
      "rotate",
      { axis: { x: 0, y: 0, z: 1 }, angleDeg: 90 },
      pivot,
    )[0];
    expect(rotated.position.x).toBeCloseTo(0);
    expect(rotated.position.y).toBeCloseTo(1);
    expect(rotated.rotation_euler_deg.z).toBeCloseTo(90, 6);

    const scaled = applyTransformDelta(
      [transformAt({ x: 2, y: 1, z: 0 })],
      "scale",
      { factor: 2, scaleAxis: "x" },
      pivot,
    )[0];
    expect(scaled.position).toEqual({ x: 4, y: 1, z: 0 });
    expect(scaled.scale).toEqual({ x: 2, y: 1, z: 1 });

    const uniform = applyTransformDelta(
      [transformAt({ x: 1, y: 1, z: 1 })],
      "scale",
      { factor: 3 },
      pivot,
    )[0];
    expect(uniform.position).toEqual({ x: 3, y: 3, z: 3 });
    expect(uniform.scale).toEqual({ x: 3, y: 3, z: 3 });
  });

  it("applies deltas in local gizmo space", () => {
    const local = basisFromEulerDeg({ x: 0, y: 90, z: 0 });
    const moved = applyTransformDelta(
      [transformAt({ x: 0, y: 0, z: 0 })],
      "translate",
      { vector: { x: 1, y: 0, z: 0 } },
      { x: 0, y: 0, z: 0 },
      local,
    )[0];
    expect(moved.position.x).toBeCloseTo(0);
    expect(moved.position.z).toBeCloseTo(-1);
  });
});

describe("snapping and numeric entry", () => {
  it("snaps scalars, vectors, angles, ground and frames", () => {
    expect(snapScalar(1.13, 0.25)).toBeCloseTo(1.25);
    expect(snapScalar(1.13, 0)).toBe(1.13);
    expect(snapVec3({ x: 1.1, y: 2.6, z: -0.4 }, 0.5)).toEqual({
      x: 1,
      y: 2.5,
      z: -0.5,
    });
    expect(snapAngle(47, 15)).toBe(45);
    expect(snapGround({ x: 1, y: 5, z: 2 })).toEqual({ x: 1, y: 0, z: 2 });
    expect(groundSnapDelta(box(0, 2, 0, 2))).toEqual({ x: 0, y: -1, z: 0 });
    expect(snapFrame(13, 5)).toBe(15);
    expect(snapTimeToFrame(0.51, 24)).toBeCloseTo(12 / 24);
  });

  it("snaps to vertices and surfaces", () => {
    const hit = snapToPoints(
      { x: 0.1, y: 0, z: 0 },
      [{ x: 5, y: 0, z: 0 }, { x: 0, y: 0, z: 0 }],
      0.5,
    );
    expect(hit?.index).toBe(1);
    expect(snapToPoints({ x: 9, y: 9, z: 9 }, [{ x: 0, y: 0, z: 0 }], 0.5)).toBeNull();
    expect(
      snapToSurface({ x: 1, y: 3, z: 2 }, { x: 0, y: 1, z: 0 }, { x: 0, y: 1, z: 0 }),
    ).toEqual({ x: 1, y: 1, z: 2 });
  });

  it("round-trips transform copy/paste and rejects invalid input", () => {
    const original = transformAt({ x: 1, y: 2, z: 3 });
    expect(parseTransform(formatTransform(original))).toEqual(original);
    expect(parseTransform("not json")).toBeNull();
    expect(parseTransform('{"position":{"x":1}}')).toBeNull();
    expect(
      parseTransform(
        '{"position":{"x":1,"y":2,"z":3},"rotation_euler_deg":{"x":0,"y":0,"z":0},"scale":{"x":1,"y":1,"z":"big"}}',
      ),
    ).toBeNull();
  });

  it("validates exact numeric transform entry", () => {
    const original = transformAt({ x: 0, y: 0, z: 0 });
    const edited = setTransformComponent(original, "position", "x", 2.5);
    expect(edited.position.x).toBe(2.5);
    expect(original.position.x).toBe(0);
    expect(setTransformComponent(original, "scale", "x", 0)).toBe(original);
    expect(setTransformComponent(original, "position", "y", Number.NaN)).toBe(
      original,
    );
  });
});

describe("selection", () => {
  const scene: SelectableNode[] = [
    node({ uid: "left", bounds: box(-2, 0, 0), kind: "mesh", tags: ["prop"], layers: ["set"] }),
    node({ uid: "right", bounds: box(2, 0, 0), kind: "mesh", tags: ["hero"], layers: ["cast"] }),
    node({ uid: "locked", bounds: box(-2, 2, 0), kind: "light", locked: true }),
    node({ uid: "hidden", bounds: box(2, 2, 0), kind: "mesh", visible: false }),
  ];

  it("marquee-selects by projected bounds, excluding locked/hidden", () => {
    const leftHalf = { min: { x: -1, y: -1 }, max: { x: 0, y: 1 } };
    expect(marqueeSelect(scene, cam(), 1, leftHalf)).toEqual(["left"]);
    const whole = { min: { x: -1, y: -1 }, max: { x: 1, y: 1 } };
    expect(marqueeSelect(scene, cam(), 1, whole)).toEqual(["left", "right"]);
    // Reversed corners normalize.
    expect(
      marqueeSelect(scene, cam(), 1, { min: { x: 0, y: 1 }, max: { x: -1, y: -1 } }),
    ).toEqual(["left"]);
  });

  it("filters marquee and filtered selection by kind/tag/layer", () => {
    const whole = { min: { x: -1, y: -1 }, max: { x: 1, y: 1 } };
    expect(marqueeSelect(scene, cam(), 1, whole, { tag: "hero" })).toEqual(["right"]);
    expect(marqueeSelect(scene, cam(), 1, whole, { layer: "set" })).toEqual(["left"]);
    expect(filteredSelect(scene, { kind: "mesh" })).toEqual(["left", "right"]);
    expect(filteredSelect(scene, { kinds: ["light"] })).toEqual([]);
    expect(filteredSelect(scene)).toEqual(["left", "right"]);
  });

  it("click-picks the nearest projected center within radius", () => {
    const leftNdc = projectPoint({ x: -2, y: 0, z: 0 }, cam(), 1).ndc;
    expect(clickSelect(scene, cam(), 1, leftNdc)).toBe("left");
    expect(clickSelect(scene, cam(), 1, { x: 0, y: 0.9 })).toBeNull();
    // Locked node center is never picked.
    const lockedNdc = projectPoint({ x: -2, y: 2, z: 0 }, cam(), 1).ndc;
    expect(clickSelect(scene, cam(), 1, lockedNdc, 0.05)).toBeNull();
  });

  it("shift-click toggles, plain click replaces, empty click clears", () => {
    expect(toggleSelection(["a"], "b", true)).toEqual(["a", "b"]);
    expect(toggleSelection(["a", "b"], "a", true)).toEqual(["b"]);
    expect(toggleSelection(["a", "b"], "c", false)).toEqual(["c"]);
    expect(selectionAfterClick(["a"], null, false)).toEqual([]);
    expect(selectionAfterClick(["a"], null, true)).toEqual(["a"]);
    expect(selectionAfterClick(["a"], "b", true)).toEqual(["a", "b"]);
  });

  it("isolate/solo/hide/show/lock are pure visibility-map operations", () => {
    const base = defaultVisibility(["a", "b", "c"]);
    const isolated = isolateNodes(base, ["b"]);
    expect(isolated).toEqual({
      a: { visible: false, locked: false },
      b: { visible: true, locked: false },
      c: { visible: false, locked: false },
    });
    expect(base.a.visible).toBe(true); // input untouched
    expect(soloNode(base, "c").c.visible).toBe(true);
    expect(soloNode(base, "c").a.visible).toBe(false);
    expect(hideNodes(base, ["a"]).a.visible).toBe(false);
    expect(showNodes(isolated, ["a"]).a.visible).toBe(true);
    expect(showAllNodes(isolated).c.visible).toBe(true);
    const locked = lockNodes(base, ["a", "b"]);
    expect(locked.a.locked).toBe(true);
    expect(locked.c.locked).toBe(false);
    expect(lockNodes(locked, ["a"], false).a.locked).toBe(false);
  });

  it("describes selection highlighting incl. occluded alpha", () => {
    const highlight = selectionHighlight();
    expect(highlight.outlineWidthPx).toBe(2);
    expect(highlight.occludedAlpha).toBeLessThan(1);
    expect(highlight.drawThroughOcclusion).toBe(true);
    expect(selectionHighlight({ active: true }).outlineWidthPx).toBe(3);
    expect(selectionHighlight({ occluded: true }).fillAlpha).toBeLessThan(
      highlight.fillAlpha,
    );
  });
});

describe("modes, overlays and measurement", () => {
  it("lists every required debug view with a group", () => {
    for (const view of [
      "normals", "uv", "tangent", "channels", "bone", "ik",
      "skin-weight", "collider", "contact", "constraint",
      "particle", "light", "shadow", "probe", "depth",
      "alpha", "object-id", "motion",
    ]) {
      expect(DEBUG_VIEWS).toContain(view);
    }
  });

  it("describes grid and axes overlays", () => {
    expect(gridOverlay(1, 20).lineCount).toBe(41);
    expect(axesOverlay(2).axes.map((a) => a.axis)).toEqual(["x", "y", "z"]);
    expect(overlayDescriptor("grid").kind).toBe("grid");
    expect(overlayDescriptor("safe-area", 16 / 9).kind).toBe("safe-area");
  });

  it("computes safe-area rects for production aspect ratios", () => {
    // 9:16 inside a 16:9 viewport: full height, narrow width.
    const vertical = safeAreaRect(9 / 16, 16 / 9);
    expect(vertical.max.y).toBeCloseTo(1);
    expect(vertical.max.x).toBeCloseTo((9 / 16) / (16 / 9));
    // 16:9 inside 16:9 fills the frame.
    expect(safeAreaRect(16 / 9, 16 / 9)).toEqual({
      min: { x: -1, y: -1 },
      max: { x: 1, y: 1 },
    });
    // 16:9 inside a 9:16 viewport: full width, letterboxed.
    const wide = safeAreaRect(16 / 9, 9 / 16);
    expect(wide.max.x).toBeCloseTo(1);
    expect(wide.max.y).toBeCloseTo((9 / 16) / (16 / 9));
    const overlays = safeAreaOverlays(16 / 9);
    expect(overlays.map((o) => o.label)).toEqual(["16:9", "9:16", "1:1", "4:5"]);
    expect(overlays[0].innerRect.max.x).toBeCloseTo(0.9);
  });

  it("measures distance, angle and bounds", () => {
    expect(measureDistance({ x: 0, y: 0, z: 0 }, { x: 3, y: 4, z: 0 })).toBeCloseTo(5);
    expect(
      measureAngle({ x: 1, y: 0, z: 0 }, { x: 0, y: 0, z: 0 }, { x: 0, y: 1, z: 0 }),
    ).toBeCloseTo(90);
    expect(boundsSize(box(0, 0, 0, 2))).toEqual({ x: 2, y: 2, z: 2 });
    const overlay = measurementOverlay({ x: 0, y: 0, z: 0 }, { x: 0, y: 3, z: 4 });
    expect(overlay.distance).toBeCloseTo(5);
    expect(overlay.label).toBe("5.00 m");
    expect(boundsMeasurement(box(0, 0, 0, 2)).diagonal).toBeCloseTo(Math.sqrt(12));
  });
});

describe("viewport state", () => {
  it("has sane defaults and validates clean", () => {
    const state = defaultViewportState();
    expect(state.mode).toBe("shaded");
    expect(state.camera.projection).toBe("perspective");
    expect(validateViewportState(state)).toEqual([]);
    expect(viewportAppearance(state).gridVisible).toBe(true);
  });

  it("serializes and deserializes losslessly", () => {
    let state = defaultViewportState();
    state = addBookmark(state, "wide", "shot-1");
    state = { ...state, mode: "debug", debugView: "normals", layout: "quad" };
    const restored = deserializeViewportState(serializeViewportState(state));
    expect(restored).toEqual(state);
  });

  it("rejects invalid serialized state", () => {
    expect(deserializeViewportState("not json")).toBeNull();
    expect(deserializeViewportState('{"version":99,"state":{}}')).toBeNull();
    const state = defaultViewportState();
    const badMode = JSON.parse(serializeViewportState(state)) as {
      state: Record<string, unknown>;
    };
    badMode.state.mode = "photoreal";
    expect(deserializeViewportState(JSON.stringify(badMode))).toBeNull();
    const nanCamera = {
      version: 1,
      state: {
        ...state,
        camera: { ...state.camera, distance: Number.NaN },
      },
    };
    expect(deserializeViewportState(nanCamera)).toBeNull();
    const badBookmark = JSON.parse(serializeViewportState(state)) as {
      state: { bookmarks: unknown[] };
    };
    badBookmark.state.bookmarks = [{ name: "", camera: state.camera }];
    expect(deserializeViewportState(JSON.stringify(badBookmark))).toBeNull();
  });

  it("adds, replaces, applies and deletes bookmarks incl. by shot", () => {
    let state = defaultViewportState();
    state = addBookmark(state, "wide", "shot-1", cam({ distance: 20 }));
    state = addBookmark(state, "wide", "shot-1", cam({ distance: 30 }));
    expect(state.bookmarks).toHaveLength(1);
    expect(state.bookmarks[0].camera.distance).toBe(30);
    const applied = applyBookmark(state, "wide");
    expect(applied?.camera.distance).toBe(30);
    expect(applyShotBookmark(state, "shot-1")?.camera.distance).toBe(30);
    expect(applyBookmark(state, "missing")).toBeNull();
    expect(deleteBookmark(state, "wide").bookmarks).toEqual([]);
  });

  it("creates snapshots and reports changed fields", () => {
    const state = defaultViewportState();
    const a = createSnapshot(state, { frame: 10, selection: ["b", "a"] });
    expect(a.selection).toEqual(["a", "b"]);
    expect(a.id).toBe("snapshot-10@10");
    const same = compareSnapshots(a, createSnapshot(state, { frame: 10, selection: ["a", "b"] }));
    expect(same.identical).toBe(true);
    const changedState = {
      ...state,
      mode: "wireframe" as const,
      camera: { ...state.camera, distance: 3 },
    };
    const diff = compareSnapshots(a, createSnapshot(changedState, { frame: 11 }));
    expect(diff.identical).toBe(false);
    expect(diff.changedFields).toContain("mode");
    expect(diff.changedFields).toContain("frame");
    expect(diff.changedFields).toContain("camera.distance");
    expect(diff.details.mode).toEqual({ from: "shaded", to: "wireframe" });
  });

  it("describes A/B compare with clamped split and opacity", () => {
    expect(abCompareDescriptor(0.25, "wipe")).toMatchObject({
      mode: "wipe",
      split: 0.25,
      leftLabel: "A",
      rightLabel: "B",
    });
    expect(abCompareDescriptor(2).split).toBe(1);
    expect(abCompareDescriptor(-1).split).toBe(0);
  });

  it("builds deterministic agent-presence descriptors", () => {
    const presence = agentPresence([
      { agentId: "agent-b", selectedUids: ["hero"], command: "move" },
      { agentId: "agent-a", name: "Ada" },
    ]);
    expect(presence.map((p) => p.agentId)).toEqual(["agent-a", "agent-b"]);
    expect(presence[0].label).toBe("Ada");
    expect(presence[1].command).toBe("move");
    expect(agentPresence([{ agentId: "agent-b" }])[0].color).toBe(presence[1].color);
  });

  it("formats performance overlay and scene statistics lines", () => {
    const lines = perfOverlayLines({
      frameMs: 8.333,
      drawCalls: 1500,
      memoryBytes: 1536,
    });
    expect(lines[0]).toContain("8.33 ms");
    expect(lines[1]).toBe("fps 120.0");
    expect(lines[2]).toBe("draws 1.5k");
    expect(lines[3]).toBe("memory 1.5 KiB");
    expect(
      perfOverlayLines({ frameMs: 40, drawCalls: 1, memoryBytes: 0 })[0],
    ).toContain("over budget");
    const stats = sceneStatsLines({
      nodes: 120,
      triangles: 2_500_000,
      bones: 64,
      textures: 12,
      particles: 5000,
    });
    expect(stats).toContain("triangles 2.50M");
    expect(stats).toContain("particles 5.0k");
  });

  it("degrades unsupported features without blanking", () => {
    const error = viewportErrorState("ray-traced reflections");
    expect(error.blank).toBe(false);
    expect(error.fallbackMode).toBe("shaded");
    expect(error.message).toContain("ray-traced reflections");
    expect(unsupportedFeature("ssao", ["ssao", "bloom"])).toBeNull();
    expect(unsupportedFeature("path-tracing", ["ssao"])?.fallbackMode).toBe(
      "shaded",
    );
  });

  it("focus mode hides unrelated overlays; quality scales rendering", () => {
    const state = defaultViewportState();
    expect(visibleOverlays(state)).toContain("grid");
    const focused = visibleOverlays({ ...state, focusMode: true });
    expect(focused).not.toContain("grid");
    expect(focused).toContain("gizmo");
    expect(visibleOverlays({ ...state, gridVisible: false })).not.toContain("grid");
    expect(qualityDescriptor("blocking").renderScale).toBeLessThan(1);
    expect(qualityDescriptor("final").postProcessing).toBe(true);
    expect(layoutViews("single")).toHaveLength(1);
    expect(layoutViews("quad").map((v) => v.id)).toEqual([
      "perspective",
      "top",
      "front",
      "side",
    ]);
  });
});

describe("tour, shortcuts, gestures, ROI and framing helpers", () => {
  it("provides a first-run tour with clamped navigation", () => {
    expect(FIRST_RUN_TOUR.length).toBeGreaterThanOrEqual(5);
    expect(tourStep(0).id).toBe("orbit");
    expect(tourStep(999).id).toBe(FIRST_RUN_TOUR[FIRST_RUN_TOUR.length - 1].id);
    expect(nextTourStep(0)).toBe(1);
    expect(nextTourStep(FIRST_RUN_TOUR.length - 1)).toBeNull();
  });

  it("validates shortcuts and rejects conflicting rebinds", () => {
    expect(validateShortcuts(DEFAULT_SHORTCUTS)).toEqual([]);
    expect(validateShortcuts({ a: "F", b: "f" })).toHaveLength(1);
    expect(validateShortcuts({ a: " " })).toHaveLength(1);
    const conflict = rebindShortcut(DEFAULT_SHORTCUTS, "measure", "F");
    expect(conflict.ok).toBe(false);
    expect(conflict.error).toContain("frameSelected");
    const ok = rebindShortcut(DEFAULT_SHORTCUTS, "measure", "Ctrl+M");
    expect(ok.ok).toBe(true);
    expect(ok.shortcuts.measure).toBe("Ctrl+M");
    expect(DEFAULT_SHORTCUTS.measure).toBe("M");
  });

  it("classifies pinch, two-finger pan, stylus and orbit gestures", () => {
    expect(
      classifyGesture({ pointerCount: 2, pointerType: "touch", pinchScale: 1.4 }),
    ).toMatchObject({ kind: "zoom", zoomFactor: 1.4 });
    expect(
      classifyGesture({
        pointerCount: 2,
        pointerType: "touch",
        pinchScale: 1,
        movement: { x: 5, y: -2 },
      }),
    ).toMatchObject({ kind: "pan", panDelta: { x: 5, y: -2 } });
    const brush = classifyGesture({
      pointerCount: 1,
      pointerType: "pen",
      pressure: 0.5,
    });
    expect(brush.kind).toBe("brush");
    expect(brush.brushScale).toBeCloseTo(1.125);
    expect(stylusBrushScale(0)).toBeCloseTo(0.25);
    expect(stylusBrushScale(2)).toBeCloseTo(2);
    expect(
      classifyGesture({ pointerCount: 1, pointerType: "mouse", movedPx: 40 }).kind,
    ).toBe("orbit");
    expect(
      classifyGesture({ pointerCount: 1, pointerType: "touch", movedPx: 1 }).kind,
    ).toBe("tap");
  });

  it("clamps region of interest and derives a pixel crop", () => {
    const roi = regionOfInterest({ min: { x: -2, y: -0.5 }, max: { x: 0.5, y: 3 } });
    expect(roi.min.x).toBe(-1);
    expect(roi.max.y).toBe(1);
    const tiny = regionOfInterest({ min: { x: 0, y: 0 }, max: { x: 0.001, y: 0.001 } });
    expect(tiny.max.x - tiny.min.x).toBeCloseTo(0.02);
    expect(
      roiCropDescriptor({ min: { x: -0.5, y: -0.5 }, max: { x: 0.5, y: 0.5 } }, 1920, 1080),
    ).toEqual({ x: 480, y: 270, width: 960, height: 540 });
  });

  it("gives rule-of-thirds points and headroom verdicts", () => {
    const points = ruleOfThirdsPoints();
    expect(points).toHaveLength(4);
    expect(points[0].x).toBeCloseTo(-1 / 3);
    const character: Aabb = {
      min: { x: -0.3, y: 0, z: -0.3 },
      max: { x: 0.3, y: 1.8, z: 0.3 },
    };
    const ok = headroomCheck(
      character,
      cam({ target: { x: 0, y: 0.9, z: 0 }, distance: 5, fovDeg: 45 }),
      16 / 9,
    );
    expect(ok.status).toBe("ok");
    const tight = headroomCheck(
      character,
      cam({ target: { x: 0, y: 0.9, z: 0 }, distance: 2.2, fovDeg: 45 }),
      16 / 9,
    );
    expect(tight.status).toBe("too-tight");
    const behind = headroomCheck(
      character,
      cam({ target: { x: 0, y: 0.9, z: -20 }, distance: 5, fovDeg: 45 }),
      16 / 9,
    );
    expect(behind.status).toBe("behind");
  });

  it("places drag-and-drop on the ground with optional grid snap", () => {
    const ray = {
      origin: { x: 0, y: 2, z: 0 },
      dir: normalizeVec3({ x: 1, y: -1, z: 0 }),
    };
    expect(placementPoint(ray)?.x).toBeCloseTo(2);
    expect(
      placementPoint({ origin: { x: 0, y: 5, z: 0 }, dir: { x: 1, y: 0, z: 0 } }),
    ).toBeNull();
    const dropped = dropPlacement(
      { origin: { x: 0.13, y: 2, z: 0.37 }, dir: { x: 0, y: -1, z: 0 } },
      { snapGrid: 0.25 },
    );
    expect(dropped?.point).toEqual({ x: 0.25, y: 0, z: 0.25 });
    expect(dropped?.grounded).toBe(true);
  });

  it("scrubs deterministically by time and pixels", () => {
    expect(frameAtTime(1, 24, 100)).toBe(24);
    expect(frameAtTime(10, 24, 100)).toBe(99);
    expect(frameAtTime(10, 24, 100, true)).toBe(40);
    expect(scrubByPixels(10, 25, 5, 100)).toBe(15);
    expect(scrubByPixels(10, -1000, 5, 100)).toBe(0);
  });

  it("declares invariants and budgets", () => {
    expect(VIEWPORT_INVARIANTS.length).toBeGreaterThanOrEqual(8);
    expect(VIEWPORT_BUDGETS.minDistance).toBeGreaterThan(0);
    expect(VIEWPORT_BUDGETS.maxDistance).toBeGreaterThan(
      VIEWPORT_BUDGETS.minDistance,
    );
    expect(VIEWPORT_BUDGETS.maxFrameMs).toBeCloseTo(16.7);
    expect(defaultCamera().distance).toBeLessThanOrEqual(
      VIEWPORT_BUDGETS.maxDistance,
    );
  });
});

describe("blocking acceptance exercise", () => {
  const hero: BlockingNode = {
    uid: "hero",
    kind: "character",
    bounds: { min: { x: -0.3, y: 0, z: -0.3 }, max: { x: 0.3, y: 1.8, z: 0.3 } },
    transform: transformAt({ x: 0, y: 0, z: 0 }),
  };
  const crate: BlockingNode = {
    uid: "crate",
    kind: "mesh",
    bounds: box(4.5, 0.5, 0),
    transform: transformAt({ x: 4.5, y: 0.5, z: 0 }),
  };
  const camera = cam({
    target: { x: 0, y: 0.9, z: 0 },
    distance: 8,
    fovDeg: 45,
  });

  it("selects, moves, ground-snaps, frames, bookmarks and isolates", () => {
    const result = blockingExercise([hero, crate], camera, {
      moveDelta: { x: 1, y: 0.5, z: 0 },
    });
    expect(result.steps.map((s) => s.name)).toEqual([
      "select",
      "gizmo-move",
      "ground-snap",
      "frame-selected",
      "bookmark",
      "isolate",
    ]);
    expect(result.selectedUid).toBe("hero");
    // Moved +1 in x, lifted then ground-snapped back to y = 0.
    expect(result.transforms.hero.position).toEqual({ x: 1, y: 0, z: 0 });
    expect(result.boundsByUid.hero.min.y).toBeCloseTo(0);
    expect(result.boundsByUid.hero.min.x).toBeCloseTo(0.7);
    // Framed on the moved hero and bookmarked for the shot.
    expect(result.camera.target.x).toBeCloseTo(1);
    expect(result.camera.target.y).toBeCloseTo(0.9);
    expect(result.state.bookmarks.map((b) => b.name)).toEqual(["blocking"]);
    expect(applyShotBookmark(result.state, "blocking")?.camera.target.x).toBeCloseTo(1);
    // Isolated: only the hero remains visible.
    expect(result.visibility.hero.visible).toBe(true);
    expect(result.visibility.crate.visible).toBe(false);
    // Inputs are not mutated.
    expect(hero.transform.position).toEqual({ x: 0, y: 0, z: 0 });
    expect(hero.bounds.min.x).toBeCloseTo(-0.3);
  });

  it("reports an error step for an empty scene instead of throwing", () => {
    const result = blockingExercise([], camera);
    expect(result.selectedUid).toBeNull();
    expect(result.steps[0].name).toBe("error");
  });
});
