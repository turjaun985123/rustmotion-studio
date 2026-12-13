// Wave 16 editor viewport: pure viewport math and state.
//
// Architecture (RM-1501): this module consumes session/project
// state (node uids, bounds, transforms) and never forks the
// scene model. It owns only view state — camera, gizmo, pivot,
// overlays, bookmarks — which persists separately from project
// data (RM-1549). App/panels render descriptors returned here;
// Rust remains authoritative for scene evaluation and picking
// in the rendered frame. Everything is dependency-free and
// DOM-free so it is unit-testable under vitest (RM-1539).
//
// Coordinate conventions (RM-1542): right-handed, Y-up, metres.
// A camera orbits `target` at `distance`; yaw rotates around
// world Y, pitch is elevation above the XZ plane. yaw = 0,
// pitch = 0 puts the camera on +Z looking down -Z (front view).
// NDC x/y are in [-1, 1], y up; pointer pixels are y down.
// Euler angles are degrees in Rz * Ry * Rx order, matching
// nodes.ts / rm-core.

import type { Aabb, Transform, Vec2, Vec3 } from "./types";

export type { Aabb, Transform, Vec2, Vec3 } from "./types";

// ----------------------------------------------------------------
// Vec3 helpers
// ----------------------------------------------------------------

export const VEC3_ZERO: Vec3 = { x: 0, y: 0, z: 0 };
export const VEC3_ONE: Vec3 = { x: 1, y: 1, z: 1 };
export const AXIS_X: Vec3 = { x: 1, y: 0, z: 0 };
export const AXIS_Y: Vec3 = { x: 0, y: 1, z: 0 };
export const AXIS_Z: Vec3 = { x: 0, y: 0, z: 1 };

/** Canonicalize -0 so computed vectors compare cleanly. */
function cleanZero(v: number): number {
  return v === 0 ? 0 : v;
}
function cleanVec3(v: Vec3): Vec3 {
  return { x: cleanZero(v.x), y: cleanZero(v.y), z: cleanZero(v.z) };
}

export function vec3(x = 0, y = 0, z = 0): Vec3 {
  return cleanVec3({ x, y, z });
}
export function addVec3(a: Vec3, b: Vec3): Vec3 {
  return cleanVec3({ x: a.x + b.x, y: a.y + b.y, z: a.z + b.z });
}
export function subVec3(a: Vec3, b: Vec3): Vec3 {
  return cleanVec3({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
}
export function scaleVec3(a: Vec3, s: number): Vec3 {
  return cleanVec3({ x: a.x * s, y: a.y * s, z: a.z * s });
}
export function dotVec3(a: Vec3, b: Vec3): number {
  return a.x * b.x + a.y * b.y + a.z * b.z;
}
export function crossVec3(a: Vec3, b: Vec3): Vec3 {
  return cleanVec3({
    x: a.y * b.z - a.z * b.y,
    y: a.z * b.x - a.x * b.z,
    z: a.x * b.y - a.y * b.x,
  });
}
export function lengthVec3(a: Vec3): number {
  return Math.hypot(a.x, a.y, a.z);
}
export function distanceVec3(a: Vec3, b: Vec3): number {
  return lengthVec3(subVec3(a, b));
}
/** Unit vector; the zero vector normalizes to itself. */
export function normalizeVec3(a: Vec3): Vec3 {
  const len = lengthVec3(a);
  if (len <= 1e-12 || !Number.isFinite(len)) return { ...VEC3_ZERO };
  const scaled = scaleVec3(a, 1 / len);
  // Canonicalize -0 so basis vectors compare cleanly.
  return {
    x: scaled.x === 0 ? 0 : scaled.x,
    y: scaled.y === 0 ? 0 : scaled.y,
    z: scaled.z === 0 ? 0 : scaled.z,
  };
}
export function lerpVec3(a: Vec3, b: Vec3, t: number): Vec3 {
  return {
    x: a.x + (b.x - a.x) * t,
    y: a.y + (b.y - a.y) * t,
    z: a.z + (b.z - a.z) * t,
  };
}
export function clampNumber(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.max(min, Math.min(max, value));
}
export function lerpNumber(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}
const DEG = Math.PI / 180;
export function degToRad(deg: number): number {
  return deg * DEG;
}
export function radToDeg(rad: number): number {
  return rad / DEG;
}
/** Rotate `v` around a unit `axis` by `angleRad` (Rodrigues). */
export function rotateAroundAxis(v: Vec3, axis: Vec3, angleRad: number): Vec3 {
  const a = normalizeVec3(axis);
  const c = Math.cos(angleRad);
  const s = Math.sin(angleRad);
  return addVec3(
    addVec3(scaleVec3(v, c), scaleVec3(crossVec3(a, v), s)),
    scaleVec3(a, dotVec3(a, v) * (1 - c)),
  );
}

// ----------------------------------------------------------------
// Invariants and budgets (RM-1550)
// ----------------------------------------------------------------

export const VIEWPORT_BUDGETS = {
  minDistance: 0.1,
  maxDistance: 1000,
  minOrthoHeight: 0.05,
  maxOrthoHeight: 2000,
  minFovDeg: 5,
  maxFovDeg: 150,
  /** Pitch clamp keeps the view basis away from the Y pole. */
  maxPitchRad: 1.55,
  maxFrameMs: 16.7,
  maxDrawCalls: 2000,
  maxOverlayCount: 12,
  maxBookmarks: 64,
  maxMarqueeNodes: 100000,
  gizmoHitThresholdPx: 10,
  clickPickRadiusNdc: 0.08,
} as const;

export const VIEWPORT_INVARIANTS: readonly string[] = [
  "viewport state never forks or mutates the scene model",
  "camera distance and ortho height stay within VIEWPORT_BUDGETS",
  "pitch never reaches the Y pole, so the view basis is finite",
  "projection of a point behind the camera reports behind=true",
  "zoom-to-cursor keeps the target-plane cursor point fixed",
  "selection is by stable node uid, never by array index",
  "locked or hidden nodes are never marquee/click selected",
  "unsupported features degrade to a fallback mode, never blank",
  "viewport state persists separately from project data",
  "all viewport math is deterministic and DOM-free",
];

// ----------------------------------------------------------------
// Camera (RM-1502, RM-1503, RM-1504)
// ----------------------------------------------------------------

export type ProjectionMode = "perspective" | "orthographic";

export interface ViewportCamera {
  target: Vec3;
  /** Radians around world Y; 0 = camera on +Z. */
  yaw: number;
  /** Radians of elevation; clamped to +/-VIEWPORT_BUDGETS.maxPitchRad. */
  pitch: number;
  distance: number;
  fovDeg: number;
  projection: ProjectionMode;
  /** Full visible height in world units for orthographic mode. */
  orthoHeight: number;
  /**
   * Smooth-switch blend: 0 = perspective, 1 = orthographic.
   * Present only while lerping between projections; project()
   * blends NDC by it so the switch has no pop (RM-1503).
   */
  projectionBlend?: number;
}

export interface ViewBasis {
  forward: Vec3;
  right: Vec3;
  up: Vec3;
}

export function defaultCamera(): ViewportCamera {
  return {
    target: { x: 0, y: 1, z: 0 },
    yaw: 0.7,
    pitch: 0.45,
    distance: 9,
    fovDeg: 45,
    projection: "perspective",
    orthoHeight: 7.5,
  };
}

export function cloneCamera(camera: ViewportCamera): ViewportCamera {
  return { ...camera, target: { ...camera.target } };
}

function clampCamera(camera: ViewportCamera): ViewportCamera {
  return {
    ...camera,
    target: { ...camera.target },
    pitch: clampNumber(
      camera.pitch,
      -VIEWPORT_BUDGETS.maxPitchRad,
      VIEWPORT_BUDGETS.maxPitchRad,
    ),
    distance: clampNumber(
      camera.distance,
      VIEWPORT_BUDGETS.minDistance,
      VIEWPORT_BUDGETS.maxDistance,
    ),
    fovDeg: clampNumber(
      camera.fovDeg,
      VIEWPORT_BUDGETS.minFovDeg,
      VIEWPORT_BUDGETS.maxFovDeg,
    ),
    orthoHeight: clampNumber(
      camera.orthoHeight,
      VIEWPORT_BUDGETS.minOrthoHeight,
      VIEWPORT_BUDGETS.maxOrthoHeight,
    ),
  };
}

/** Unit direction from target toward the camera. */
export function cameraOffsetDirection(camera: ViewportCamera): Vec3 {
  const cp = Math.cos(camera.pitch);
  return {
    x: Math.sin(camera.yaw) * cp,
    y: Math.sin(camera.pitch),
    z: Math.cos(camera.yaw) * cp,
  };
}

export function cameraPosition(camera: ViewportCamera): Vec3 {
  return addVec3(
    camera.target,
    scaleVec3(cameraOffsetDirection(camera), camera.distance),
  );
}

export function viewBasis(camera: ViewportCamera): ViewBasis {
  const forward = scaleVec3(cameraOffsetDirection(camera), -1);
  const right = normalizeVec3(crossVec3(forward, AXIS_Y));
  const up = crossVec3(right, forward);
  return { forward, right, up };
}

const ORBIT_RADIANS_PER_PX = 0.005;

/** Drag-orbit: dx rotates yaw, dy rotates pitch (clamped). */
export function orbitCamera(
  camera: ViewportCamera,
  dxPx: number,
  dyPx: number,
): ViewportCamera {
  return clampCamera({
    ...camera,
    yaw: camera.yaw - dxPx * ORBIT_RADIANS_PER_PX,
    pitch: camera.pitch + dyPx * ORBIT_RADIANS_PER_PX,
  });
}

/** World units per screen pixel at the target plane. */
export function worldPerPixel(
  camera: ViewportCamera,
  viewportHeightPx: number,
): number {
  const height = Math.max(1, viewportHeightPx);
  if (camera.projection === "orthographic") {
    return camera.orthoHeight / height;
  }
  return (2 * camera.distance * Math.tan(degToRad(camera.fovDeg) / 2)) / height;
}

/**
 * Grab-the-world pan: dragging right/down moves the scene
 * right/down, so the target moves opposite in view space.
 */
export function panCamera(
  camera: ViewportCamera,
  dxPx: number,
  dyPx: number,
  viewportHeightPx: number,
): ViewportCamera {
  const { right, up } = viewBasis(camera);
  const wpp = worldPerPixel(camera, viewportHeightPx);
  const target = addVec3(
    addVec3(camera.target, scaleVec3(right, -dxPx * wpp)),
    scaleVec3(up, dyPx * wpp),
  );
  return clampCamera({ ...camera, target });
}

/** Zoom by factor (>1 zooms in); scales distance and ortho height. */
export function zoomCamera(
  camera: ViewportCamera,
  factor: number,
): ViewportCamera {
  const f = Number.isFinite(factor) && factor > 0 ? factor : 1;
  return clampCamera({
    ...camera,
    distance: camera.distance / f,
    orthoHeight: camera.orthoHeight / f,
  });
}

/**
 * Dolly moves camera and target together along forward
 * (positive = into the scene); distance is unchanged, unlike zoom.
 */
export function dollyCamera(
  camera: ViewportCamera,
  amount: number,
): ViewportCamera {
  const { forward } = viewBasis(camera);
  return clampCamera({
    ...camera,
    target: addVec3(camera.target, scaleVec3(forward, amount)),
  });
}

export interface Ray {
  origin: Vec3;
  dir: Vec3;
}

/** Intersect a ray with a plane; null when parallel or behind. */
export function rayPlaneIntersect(
  ray: Ray,
  planePoint: Vec3,
  planeNormal: Vec3,
): Vec3 | null {
  const denom = dotVec3(ray.dir, planeNormal);
  if (Math.abs(denom) <= 1e-12) return null;
  const t = dotVec3(subVec3(planePoint, ray.origin), planeNormal) / denom;
  if (t < 0) return null;
  return addVec3(ray.origin, scaleVec3(ray.dir, t));
}

/**
 * Zoom keeping the world point under the cursor fixed. Exact
 * for the point where the cursor ray crosses the target plane
 * (the new target is that point pulled toward the old target
 * by 1/factor); points off that plane shift slightly, which is
 * the standard orbit-camera approximation. Stability degrades
 * only if the distance/ortho clamp engages.
 */
export function zoomToCursor(
  camera: ViewportCamera,
  ndc: Vec2,
  factor: number,
  aspect: number,
): ViewportCamera {
  const f = Number.isFinite(factor) && factor > 0 ? factor : 1;
  if (f === 1) return cloneCamera(camera);
  const { forward } = viewBasis(camera);
  const ray = rayFromNdc(camera, ndc, aspect);
  const cursorPoint = rayPlaneIntersect(ray, camera.target, forward);
  const zoomed = zoomCamera(camera, f);
  if (!cursorPoint) return zoomed;
  const target = addVec3(
    cursorPoint,
    scaleVec3(subVec3(camera.target, cursorPoint), 1 / f),
  );
  return clampCamera({ ...zoomed, target });
}

export type ViewPreset = "front" | "side" | "top" | "perspective";

/**
 * Preset views. Orthographic presets size orthoHeight so the
 * target plane keeps its on-screen size when switching from
 * perspective at the same distance.
 */
export function presetCamera(
  preset: ViewPreset,
  base: ViewportCamera = defaultCamera(),
): ViewportCamera {
  const matchedOrtho =
    2 * base.distance * Math.tan(degToRad(base.fovDeg) / 2);
  switch (preset) {
    case "front":
      return clampCamera({
        ...base,
        yaw: 0,
        pitch: 0,
        projection: "orthographic",
        orthoHeight: matchedOrtho,
        projectionBlend: 1,
      });
    case "side":
      return clampCamera({
        ...base,
        yaw: Math.PI / 2,
        pitch: 0,
        projection: "orthographic",
        orthoHeight: matchedOrtho,
        projectionBlend: 1,
      });
    case "top":
      return clampCamera({
        ...base,
        yaw: 0,
        pitch: VIEWPORT_BUDGETS.maxPitchRad,
        projection: "orthographic",
        orthoHeight: matchedOrtho,
        projectionBlend: 1,
      });
    case "perspective":
      return clampCamera({
        ...base,
        yaw: 0.7,
        pitch: 0.45,
        projection: "perspective",
        projectionBlend: 0,
      });
  }
}

function blendOf(camera: ViewportCamera): number {
  if (camera.projectionBlend !== undefined) {
    return clampNumber(camera.projectionBlend, 0, 1);
  }
  return camera.projection === "orthographic" ? 1 : 0;
}

/**
 * Smooth camera switch: shortest-arc yaw, geometric distance /
 * ortho interpolation, and a projectionBlend factor so
 * project() cross-fades perspective <-> orthographic (RM-1503).
 */
export function lerpCamera(
  a: ViewportCamera,
  b: ViewportCamera,
  t: number,
): ViewportCamera {
  const k = clampNumber(t, 0, 1);
  let yawDelta = b.yaw - a.yaw;
  while (yawDelta > Math.PI) yawDelta -= 2 * Math.PI;
  while (yawDelta < -Math.PI) yawDelta += 2 * Math.PI;
  const geo = (x: number, y: number) =>
    Math.exp(lerpNumber(Math.log(Math.max(x, 1e-9)), Math.log(Math.max(y, 1e-9)), k));
  const blend = lerpNumber(blendOf(a), blendOf(b), k);
  return clampCamera({
    target: lerpVec3(a.target, b.target, k),
    yaw: a.yaw + yawDelta * k,
    pitch: lerpNumber(a.pitch, b.pitch, k),
    distance: geo(a.distance, b.distance),
    fovDeg: lerpNumber(a.fovDeg, b.fovDeg, k),
    projection: blend < 0.5 ? "perspective" : "orthographic",
    orthoHeight: geo(a.orthoHeight, b.orthoHeight),
    projectionBlend: blend,
  });
}

// ----------------------------------------------------------------
// Projection, rays, pointer mapping (RM-1523)
// ----------------------------------------------------------------

export interface ProjectedPoint {
  ndc: Vec2;
  /** Distance along forward from the camera; <= 0 is behind. */
  depth: number;
  behind: boolean;
}

export function projectPoint(
  point: Vec3,
  camera: ViewportCamera,
  aspect: number,
): ProjectedPoint {
  const safeAspect = Number.isFinite(aspect) && aspect > 0 ? aspect : 1;
  const { forward, right, up } = viewBasis(camera);
  const rel = subVec3(point, cameraPosition(camera));
  const x = dotVec3(rel, right);
  const y = dotVec3(rel, up);
  const depth = dotVec3(rel, forward);
  const behind = depth <= 1e-9;
  const tanHalf = Math.tan(degToRad(camera.fovDeg) / 2);
  const persp: Vec2 = behind
    ? { x: 0, y: 0 }
    : { x: x / (depth * tanHalf * safeAspect), y: y / (depth * tanHalf) };
  const halfH = camera.orthoHeight / 2;
  const ortho: Vec2 = { x: x / (halfH * safeAspect), y: y / halfH };
  const blend = blendOf(camera);
  const ndc: Vec2 = {
    x: lerpNumber(persp.x, ortho.x, blend),
    y: lerpNumber(persp.y, ortho.y, blend),
  };
  return { ndc, depth, behind };
}

/**
 * Ray through an NDC point. Orthographic rays start on the
 * camera plane offset by the NDC position; perspective rays
 * start at the camera. During a projection blend the dominant
 * projection's ray is returned (documented approximation).
 */
export function rayFromNdc(
  camera: ViewportCamera,
  ndc: Vec2,
  aspect: number,
): Ray {
  const safeAspect = Number.isFinite(aspect) && aspect > 0 ? aspect : 1;
  const { forward, right, up } = viewBasis(camera);
  const origin = cameraPosition(camera);
  if (blendOf(camera) >= 0.5) {
    const halfH = camera.orthoHeight / 2;
    return {
      origin: addVec3(
        addVec3(origin, scaleVec3(right, ndc.x * halfH * safeAspect)),
        scaleVec3(up, ndc.y * halfH),
      ),
      dir: forward,
    };
  }
  const tanHalf = Math.tan(degToRad(camera.fovDeg) / 2);
  const dir = normalizeVec3(
    addVec3(
      addVec3(forward, scaleVec3(right, ndc.x * tanHalf * safeAspect)),
      scaleVec3(up, ndc.y * tanHalf),
    ),
  );
  return { origin, dir };
}

export interface PointerRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * Client (CSS pixel) pointer position -> NDC. High-DPI
 * correct: CSS coordinates already absorb devicePixelRatio,
 * so the same client point maps identically at any ratio;
 * the ratio is validated and used by devicePixelsToNdc /
 * backingStoreSize for render-target sizing (RM-1523).
 */
export function pointerToNdc(
  clientX: number,
  clientY: number,
  rect: PointerRect,
  devicePixelRatio = 1,
): Vec2 {
  const dpr =
    Number.isFinite(devicePixelRatio) && devicePixelRatio > 0
      ? devicePixelRatio
      : 1;
  void dpr;
  const width = Math.max(1, rect.width);
  const height = Math.max(1, rect.height);
  return {
    x: ((clientX - rect.left) / width) * 2 - 1,
    y: 1 - ((clientY - rect.top) / height) * 2,
  };
}

/** Backing-store (device pixel) offset within the canvas -> NDC. */
export function devicePixelsToNdc(
  deviceX: number,
  deviceY: number,
  rect: PointerRect,
  devicePixelRatio = 1,
): Vec2 {
  const dpr =
    Number.isFinite(devicePixelRatio) && devicePixelRatio > 0
      ? devicePixelRatio
      : 1;
  return pointerToNdc(
    rect.left + deviceX / dpr,
    rect.top + deviceY / dpr,
    rect,
    dpr,
  );
}

/** Render-target size for a CSS rect at a device pixel ratio. */
export function backingStoreSize(
  rect: PointerRect,
  devicePixelRatio = 1,
): { width: number; height: number } {
  const dpr =
    Number.isFinite(devicePixelRatio) && devicePixelRatio > 0
      ? devicePixelRatio
      : 1;
  return {
    width: Math.max(1, Math.round(rect.width * dpr)),
    height: Math.max(1, Math.round(rect.height * dpr)),
  };
}

/** NDC -> CSS pixel offset inside the rect (inverse mapping). */
export function ndcToPointer(
  ndc: Vec2,
  rect: PointerRect,
): { x: number; y: number } {
  return {
    x: rect.left + ((ndc.x + 1) / 2) * rect.width,
    y: rect.top + ((1 - ndc.y) / 2) * rect.height,
  };
}

// ----------------------------------------------------------------
// Bounds and framing (RM-1504)
// ----------------------------------------------------------------

export function boundsCenter(bounds: Aabb): Vec3 {
  return scaleVec3(addVec3(bounds.min, bounds.max), 0.5);
}
export function boundsSize(bounds: Aabb): Vec3 {
  return {
    x: Math.abs(bounds.max.x - bounds.min.x),
    y: Math.abs(bounds.max.y - bounds.min.y),
    z: Math.abs(bounds.max.z - bounds.min.z),
  };
}
export function boundsRadius(bounds: Aabb): number {
  return lengthVec3(boundsSize(bounds)) / 2;
}
export function unionBounds(list: readonly Aabb[]): Aabb | null {
  if (list.length === 0) return null;
  const min = { ...list[0].min };
  const max = { ...list[0].max };
  for (const b of list.slice(1)) {
    min.x = Math.min(min.x, b.min.x);
    min.y = Math.min(min.y, b.min.y);
    min.z = Math.min(min.z, b.min.z);
    max.x = Math.max(max.x, b.max.x);
    max.y = Math.max(max.y, b.max.y);
    max.z = Math.max(max.z, b.max.z);
  }
  return { min, max };
}
export function translateBounds(bounds: Aabb, delta: Vec3): Aabb {
  return { min: addVec3(bounds.min, delta), max: addVec3(bounds.max, delta) };
}
export function boundsCorners(bounds: Aabb): Vec3[] {
  const corners: Vec3[] = [];
  for (const x of [bounds.min.x, bounds.max.x]) {
    for (const y of [bounds.min.y, bounds.max.y]) {
      for (const z of [bounds.min.z, bounds.max.z]) {
        corners.push({ x, y, z });
      }
    }
  }
  return corners;
}

export interface Framing {
  target: Vec3;
  distance: number;
  orthoHeight: number;
  radius: number;
}

/**
 * Distance at which the bounds' bounding sphere fits the
 * smaller of the vertical/horizontal fov, times margin.
 * Sphere fitting is conservative: every corner projects
 * inside the viewport from any orbit angle.
 */
export function frameBounds(
  bounds: Aabb,
  fovDeg: number,
  aspect: number,
  margin = 1.1,
): Framing {
  const safeAspect = Number.isFinite(aspect) && aspect > 0 ? aspect : 1;
  const radius = Math.max(boundsRadius(bounds), 0.01);
  const vHalf = degToRad(clampNumber(fovDeg, 5, 150)) / 2;
  const hHalf = Math.atan(Math.tan(vHalf) * safeAspect);
  const fitHalf = Math.min(vHalf, hHalf);
  const distance = clampNumber(
    (radius / Math.sin(fitHalf)) * Math.max(margin, 0.01),
    VIEWPORT_BUDGETS.minDistance,
    VIEWPORT_BUDGETS.maxDistance,
  );
  const orthoHeight = clampNumber(
    2 * radius * Math.max(1, 1 / safeAspect) * Math.max(margin, 0.01),
    VIEWPORT_BUDGETS.minOrthoHeight,
    VIEWPORT_BUDGETS.maxOrthoHeight,
  );
  return { target: boundsCenter(bounds), distance, orthoHeight, radius };
}

/** Frame the union of the given bounds; null when empty. */
export function frameSelected(
  boundsList: readonly Aabb[],
  fovDeg: number,
  aspect: number,
  margin = 1.1,
): Framing | null {
  const union = unionBounds(boundsList);
  return union ? frameBounds(union, fovDeg, aspect, margin) : null;
}

/** Frame every node in the scene; same union math as selected. */
export function frameAll(
  boundsList: readonly Aabb[],
  fovDeg: number,
  aspect: number,
  margin = 1.1,
): Framing | null {
  return frameSelected(boundsList, fovDeg, aspect, margin);
}

/** Apply a framing to a camera, keeping its orbit angles. */
export function applyFraming(
  camera: ViewportCamera,
  framing: Framing,
): ViewportCamera {
  return clampCamera({
    ...camera,
    target: { ...framing.target },
    distance: framing.distance,
    orthoHeight: framing.orthoHeight,
  });
}

/** Focus = frame a single point/bounds tightly (small margin). */
export function focusCamera(
  camera: ViewportCamera,
  bounds: Aabb,
  aspect: number,
): ViewportCamera {
  return applyFraming(camera, frameBounds(bounds, camera.fovDeg, aspect, 1.02));
}

// ----------------------------------------------------------------
// Pivot modes (RM-1505)
// ----------------------------------------------------------------

export type PivotMode = "median" | "active" | "origin" | "cursor";

function median(values: number[]): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1
    ? sorted[mid]
    : (sorted[mid - 1] + sorted[mid]) / 2;
}

/**
 * Pivot point for gizmo operations. Median is the
 * component-wise median of selection centers (robust to
 * outliers, unlike the mean); active/cursor fall back to the
 * median when their point is unavailable.
 */
export function pivotPoint(
  mode: PivotMode,
  selectionCenters: readonly Vec3[],
  activeCenter: Vec3 | null = null,
  cursor: Vec3 | null = null,
): Vec3 {
  const medianPoint: Vec3 =
    selectionCenters.length === 0
      ? { ...VEC3_ZERO }
      : {
          x: median(selectionCenters.map((c) => c.x)),
          y: median(selectionCenters.map((c) => c.y)),
          z: median(selectionCenters.map((c) => c.z)),
        };
  switch (mode) {
    case "origin":
      return { ...VEC3_ZERO };
    case "active":
      return activeCenter ? { ...activeCenter } : medianPoint;
    case "cursor":
      return cursor ? { ...cursor } : medianPoint;
    case "median":
      return medianPoint;
  }
}

// ----------------------------------------------------------------
// Gizmos (RM-1506)
// ----------------------------------------------------------------

export type GizmoMode = "translate" | "rotate" | "scale";
export type GizmoSpace = "world" | "local" | "parent";
export type GizmoAxis = "x" | "y" | "z";
export type GizmoPlane = "xy" | "yz" | "zx";

export interface Basis {
  x: Vec3;
  y: Vec3;
  z: Vec3;
}
export interface Quaternion {
  x: number;
  y: number;
  z: number;
  w: number;
}

export function worldBasis(): Basis {
  return { x: { ...AXIS_X }, y: { ...AXIS_Y }, z: { ...AXIS_Z } };
}

function rotateEulerDeg(v: Vec3, eulerDeg: Vec3): Vec3 {
  // Rz * Ry * Rx, matching nodes.ts matFromTransform.
  const afterX = rotateAroundAxis(v, AXIS_X, degToRad(eulerDeg.x));
  const afterY = rotateAroundAxis(afterX, AXIS_Y, degToRad(eulerDeg.y));
  return rotateAroundAxis(afterY, AXIS_Z, degToRad(eulerDeg.z));
}

export function basisFromEulerDeg(eulerDeg: Vec3): Basis {
  return {
    x: normalizeVec3(rotateEulerDeg(AXIS_X, eulerDeg)),
    y: normalizeVec3(rotateEulerDeg(AXIS_Y, eulerDeg)),
    z: normalizeVec3(rotateEulerDeg(AXIS_Z, eulerDeg)),
  };
}

export function basisFromQuaternion(q: Quaternion): Basis {
  const len = Math.hypot(q.x, q.y, q.z, q.w);
  if (len <= 1e-12 || !Number.isFinite(len)) return worldBasis();
  const { x, y, z, w } = { x: q.x / len, y: q.y / len, z: q.z / len, w: q.w / len };
  const rotate = (v: Vec3): Vec3 => {
    const u = { x, y, z };
    return addVec3(
      addVec3(scaleVec3(v, w * w - dotVec3(u, u)), scaleVec3(u, 2 * dotVec3(u, v))),
      scaleVec3(crossVec3(u, v), 2 * w),
    );
  };
  return {
    x: normalizeVec3(rotate(AXIS_X)),
    y: normalizeVec3(rotate(AXIS_Y)),
    z: normalizeVec3(rotate(AXIS_Z)),
  };
}

/** Euler degrees (Rz * Ry * Rx) for an orthonormal basis. */
export function eulerDegFromBasis(basis: Basis): Vec3 {
  const r = (row: number, col: number): number =>
    [basis.x, basis.y, basis.z][col][row === 0 ? "x" : row === 1 ? "y" : "z"];
  const sy = clampNumber(-r(2, 0), -1, 1);
  const y = Math.asin(sy);
  let x: number;
  let z: number;
  if (Math.abs(Math.cos(y)) > 1e-6) {
    x = Math.atan2(r(2, 1), r(2, 2));
    z = Math.atan2(r(1, 0), r(0, 0));
  } else {
    x = Math.atan2(-r(1, 2), r(1, 1));
    z = 0;
  }
  return { x: radToDeg(x), y: radToDeg(y), z: radToDeg(z) };
}

/** Resolve the gizmo basis for a space; missing bases fall back to world. */
export function gizmoBasis(
  space: GizmoSpace,
  local: Basis | null = null,
  parent: Basis | null = null,
): Basis {
  if (space === "local" && local) return local;
  if (space === "parent" && parent) return parent;
  return worldBasis();
}

/** Express a gizmo-space vector in world space. */
export function basisToWorld(basis: Basis, v: Vec3): Vec3 {
  return addVec3(
    addVec3(scaleVec3(basis.x, v.x), scaleVec3(basis.y, v.y)),
    scaleVec3(basis.z, v.z),
  );
}

export interface AxisHandle {
  axis: GizmoAxis;
  direction: Vec3;
  start: Vec3;
  end: Vec3;
}
export interface PlaneHandle {
  plane: GizmoPlane;
  normal: Vec3;
  center: Vec3;
  corners: Vec3[];
}
export interface GizmoHandles {
  pivot: Vec3;
  scale: number;
  axes: Record<GizmoAxis, AxisHandle>;
  planes: Record<GizmoPlane, PlaneHandle>;
}

/** Axis endpoints and plane quads for a gizmo at `pivot`. */
export function gizmoHandles(
  pivot: Vec3,
  basis: Basis,
  scale = 1,
): GizmoHandles {
  const length = Math.max(scale, 1e-6);
  const axisHandle = (axis: GizmoAxis): AxisHandle => {
    const direction = normalizeVec3(basis[axis]);
    return {
      axis,
      direction,
      start: { ...pivot },
      end: addVec3(pivot, scaleVec3(direction, length)),
    };
  };
  const planeHandle = (
    plane: GizmoPlane,
    a: GizmoAxis,
    b: GizmoAxis,
    normalAxis: GizmoAxis,
  ): PlaneHandle => {
    const da = normalizeVec3(basis[a]);
    const db = normalizeVec3(basis[b]);
    const center = addVec3(
      pivot,
      scaleVec3(addVec3(da, db), length * 0.35),
    );
    const half = length * 0.18;
    const corners = [
      addVec3(center, scaleVec3(addVec3(da, db), -half)),
      addVec3(center, scaleVec3(subVec3(da, db), half)),
      addVec3(center, scaleVec3(addVec3(da, db), half)),
      addVec3(center, scaleVec3(subVec3(db, da), half)),
    ];
    return { plane, normal: normalizeVec3(basis[normalAxis]), center, corners };
  };
  return {
    pivot: { ...pivot },
    scale: length,
    axes: { x: axisHandle("x"), y: axisHandle("y"), z: axisHandle("z") },
    planes: {
      xy: planeHandle("xy", "x", "y", "z"),
      yz: planeHandle("yz", "y", "z", "x"),
      zx: planeHandle("zx", "z", "x", "y"),
    },
  };
}

export interface GizmoHit {
  kind: "axis" | "plane";
  axis: GizmoAxis | null;
  plane: GizmoPlane | null;
  /** Closest distance from the ray to the handle, world units. */
  distance: number;
  point: Vec3;
}

/** Closest distance between a ray and a segment, with the segment point. */
function raySegmentDistance(
  ray: Ray,
  a: Vec3,
  b: Vec3,
): { distance: number; point: Vec3 } {
  // Sample the segment finely then refine around the best
  // sample: deterministic and robust for short handles.
  let bestT = 0;
  let best = Number.POSITIVE_INFINITY;
  const steps = 32;
  const distanceAt = (t: number): number => {
    const p = addVec3(a, scaleVec3(subVec3(b, a), t));
    const along = Math.max(0, dotVec3(subVec3(p, ray.origin), ray.dir));
    const onRay = addVec3(ray.origin, scaleVec3(ray.dir, along));
    return distanceVec3(p, onRay);
  };
  for (let i = 0; i <= steps; i += 1) {
    const d = distanceAt(i / steps);
    if (d < best) {
      best = d;
      bestT = i / steps;
    }
  }
  let lo = Math.max(0, bestT - 1 / steps);
  let hi = Math.min(1, bestT + 1 / steps);
  for (let i = 0; i < 40; i += 1) {
    const m1 = lo + (hi - lo) / 3;
    const m2 = hi - (hi - lo) / 3;
    if (distanceAt(m1) < distanceAt(m2)) hi = m2;
    else lo = m1;
  }
  const point = addVec3(a, scaleVec3(subVec3(b, a), (lo + hi) / 2));
  return { distance: distanceAt((lo + hi) / 2), point };
}

/**
 * Nearest gizmo handle within `threshold` world units of the
 * ray; axes win ties over planes. Null when nothing is close.
 */
export function rayHandleHit(
  ray: Ray,
  handles: GizmoHandles,
  threshold: number,
): GizmoHit | null {
  let best: GizmoHit | null = null;
  for (const axis of ["x", "y", "z"] as GizmoAxis[]) {
    const handle = handles.axes[axis];
    const { distance, point } = raySegmentDistance(ray, handle.start, handle.end);
    if (distance <= threshold && (!best || distance < best.distance)) {
      best = { kind: "axis", axis, plane: null, distance, point };
    }
  }
  for (const plane of ["xy", "yz", "zx"] as GizmoPlane[]) {
    const handle = handles.planes[plane];
    const hit = rayPlaneIntersect(ray, handle.center, handle.normal);
    if (!hit) continue;
    // Inside-quad test in the plane's own axes.
    const u = normalizeVec3(subVec3(handle.corners[1], handle.corners[0]));
    const v = normalizeVec3(subVec3(handle.corners[3], handle.corners[0]));
    const rel = subVec3(hit, handle.center);
    const half = handles.scale * 0.18;
    const inside =
      Math.abs(dotVec3(rel, u)) <= half * Math.SQRT2 &&
      Math.abs(dotVec3(rel, v)) <= half * Math.SQRT2;
    if (!inside) continue;
    const distance = distanceVec3(hit, handle.center);
    if (!best || (best.kind === "plane" && distance < best.distance)) {
      if (distance <= threshold + handles.scale * 0.3) {
        best = { kind: "plane", axis: null, plane, distance: 0, point: hit };
      }
    }
  }
  return best;
}

/** Parameter along the axis line closest to a ray (signed). */
function axisParameter(ray: Ray, axisDir: Vec3, pivot: Vec3): number {
  const a = normalizeVec3(axisDir);
  const d = normalizeVec3(ray.dir);
  const w0 = subVec3(pivot, ray.origin);
  const c = dotVec3(a, d);
  const denom = 1 - c * c;
  if (Math.abs(denom) <= 1e-9) return 0;
  return (-dotVec3(a, w0) + c * dotVec3(d, w0)) / denom;
}

export interface TranslateDrag {
  amount: number;
  vector: Vec3;
}
/** Drag along an axis: signed amount and world vector. */
export function dragTranslate(
  rayStart: Ray,
  rayNow: Ray,
  axisDir: Vec3,
  pivot: Vec3,
): TranslateDrag {
  const amount =
    axisParameter(rayNow, axisDir, pivot) -
    axisParameter(rayStart, axisDir, pivot);
  return { amount, vector: scaleVec3(normalizeVec3(axisDir), amount) };
}

export interface RotateDrag {
  angleRad: number;
  angleDeg: number;
}
/** Signed rotation around `axisDir` through the pivot. */
export function dragRotate(
  rayStart: Ray,
  rayNow: Ray,
  axisDir: Vec3,
  pivot: Vec3,
): RotateDrag {
  const axis = normalizeVec3(axisDir);
  const p0 = rayPlaneIntersect(rayStart, pivot, axis);
  const p1 = rayPlaneIntersect(rayNow, pivot, axis);
  if (!p0 || !p1) return { angleRad: 0, angleDeg: 0 };
  const v0 = subVec3(p0, pivot);
  const v1 = subVec3(p1, pivot);
  if (lengthVec3(v0) <= 1e-9 || lengthVec3(v1) <= 1e-9) {
    return { angleRad: 0, angleDeg: 0 };
  }
  const angleRad = Math.atan2(
    dotVec3(crossVec3(v0, v1), axis),
    dotVec3(v0, v1),
  );
  return { angleRad, angleDeg: radToDeg(angleRad) };
}

export interface ScaleDrag {
  factor: number;
}
/** Scale factor from axis-parameter ratio; guarded near zero. */
export function dragScale(
  rayStart: Ray,
  rayNow: Ray,
  axisDir: Vec3,
  pivot: Vec3,
): ScaleDrag {
  const start = axisParameter(rayStart, axisDir, pivot);
  const now = axisParameter(rayNow, axisDir, pivot);
  if (Math.abs(start) <= 1e-6) return { factor: 1 };
  return { factor: clampNumber(now / start, 0.01, 100) };
}

/** Free drag in a plane; null when either ray is parallel. */
export function dragPlane(
  rayStart: Ray,
  rayNow: Ray,
  planeNormal: Vec3,
  pivot: Vec3,
): Vec3 | null {
  const p0 = rayPlaneIntersect(rayStart, pivot, planeNormal);
  const p1 = rayPlaneIntersect(rayNow, pivot, planeNormal);
  if (!p0 || !p1) return null;
  return subVec3(p1, p0);
}

export interface TransformDelta {
  /** Translate vector, or per-axis scale factors, in gizmo space. */
  vector?: Vec3;
  /** Rotate axis in gizmo space (default +Z). */
  axis?: Vec3;
  angleDeg?: number;
  factor?: number;
  /** Scale axis in gizmo space; absent = uniform. */
  scaleAxis?: GizmoAxis;
}

function cloneTransform(t: Transform): Transform {
  return {
    position: { ...t.position },
    rotation_euler_deg: { ...t.rotation_euler_deg },
    scale: { ...t.scale },
  };
}

/**
 * Apply one gizmo delta to many transforms around a shared
 * pivot (multi-object editing). Translate/scale vectors and
 * the rotate axis are expressed in gizmo space and converted
 * through `basis`; rotation re-derives Euler angles from the
 * rotated basis so local/parent spaces stay correct.
 */
export function applyTransformDelta(
  transforms: readonly Transform[],
  mode: GizmoMode,
  delta: TransformDelta,
  pivot: Vec3,
  basis: Basis = worldBasis(),
): Transform[] {
  return transforms.map((input) => {
    const t = cloneTransform(input);
    if (mode === "translate") {
      const world = basisToWorld(basis, delta.vector ?? VEC3_ZERO);
      t.position = addVec3(t.position, world);
      return t;
    }
    if (mode === "rotate") {
      const axisWorld = normalizeVec3(
        basisToWorld(basis, delta.axis ?? AXIS_Z),
      );
      const angle = degToRad(delta.angleDeg ?? 0);
      t.position = addVec3(
        pivot,
        rotateAroundAxis(subVec3(t.position, pivot), axisWorld, angle),
      );
      const local = basisFromEulerDeg(t.rotation_euler_deg);
      const rotated: Basis = {
        x: rotateAroundAxis(local.x, axisWorld, angle),
        y: rotateAroundAxis(local.y, axisWorld, angle),
        z: rotateAroundAxis(local.z, axisWorld, angle),
      };
      t.rotation_euler_deg = eulerDegFromBasis(rotated);
      return t;
    }
    // scale
    const factor = clampNumber(delta.factor ?? 1, 0.01, 100);
    const offset = subVec3(t.position, pivot);
    if (delta.scaleAxis) {
      const axisWorld = normalizeVec3(basis[delta.scaleAxis]);
      const along = dotVec3(offset, axisWorld);
      t.position = addVec3(
        pivot,
        addVec3(offset, scaleVec3(axisWorld, along * (factor - 1))),
      );
      t.scale = { ...t.scale, [delta.scaleAxis]: t.scale[delta.scaleAxis] * factor };
    } else if (delta.vector) {
      const local = {
        x: dotVec3(offset, basis.x) * delta.vector.x,
        y: dotVec3(offset, basis.y) * delta.vector.y,
        z: dotVec3(offset, basis.z) * delta.vector.z,
      };
      t.position = addVec3(pivot, basisToWorld(basis, local));
      t.scale = {
        x: t.scale.x * delta.vector.x,
        y: t.scale.y * delta.vector.y,
        z: t.scale.z * delta.vector.z,
      };
    } else {
      t.position = addVec3(pivot, scaleVec3(offset, factor));
      t.scale = scaleVec3(t.scale, factor);
    }
    return t;
  });
}

// ----------------------------------------------------------------
// Snapping (RM-1507, RM-1537) and numeric entry (RM-1508)
// ----------------------------------------------------------------

export function snapScalar(value: number, step: number): number {
  if (!Number.isFinite(step) || step <= 0) return value;
  return Math.round(value / step) * step;
}
export function snapVec3(value: Vec3, step: number | Vec3): Vec3 {
  const s = typeof step === "number" ? { x: step, y: step, z: step } : step;
  return {
    x: snapScalar(value.x, s.x),
    y: snapScalar(value.y, s.y),
    z: snapScalar(value.z, s.z),
  };
}
export function snapAngle(angleDeg: number, stepDeg: number): number {
  return snapScalar(angleDeg, stepDeg);
}
/** Drop a point onto the ground plane y = groundY. */
export function snapGround(point: Vec3, groundY = 0): Vec3 {
  return { x: point.x, y: groundY, z: point.z };
}
/**
 * Shift bounds so their base rests on the ground; returns the
 * translation to apply (zero when already grounded).
 */
export function groundSnapDelta(bounds: Aabb, groundY = 0): Vec3 {
  return { x: 0, y: groundY - bounds.min.y, z: 0 };
}
/** Snap a frame number to a frame step (frame snapping). */
export function snapFrame(frame: number, step = 1): number {
  return Math.round(snapScalar(frame, step));
}
/** Snap a time in seconds onto the frame grid at `fps`. */
export function snapTimeToFrame(seconds: number, fps: number): number {
  if (!Number.isFinite(fps) || fps <= 0) return seconds;
  return Math.round(seconds * fps) / fps;
}
/** Vertex snapping: nearest candidate point within threshold. */
export function snapToPoints(
  point: Vec3,
  candidates: readonly Vec3[],
  threshold: number,
): { point: Vec3; index: number; distance: number } | null {
  let best: { point: Vec3; index: number; distance: number } | null = null;
  candidates.forEach((candidate, index) => {
    const distance = distanceVec3(point, candidate);
    if (distance <= threshold && (!best || distance < best.distance)) {
      best = { point: { ...candidate }, index, distance };
    }
  });
  return best;
}
/** Surface snapping: project a point onto a surface plane. */
export function snapToSurface(
  point: Vec3,
  surfacePoint: Vec3,
  surfaceNormal: Vec3,
): Vec3 {
  const n = normalizeVec3(surfaceNormal);
  const d = dotVec3(subVec3(point, surfacePoint), n);
  return subVec3(point, scaleVec3(n, d));
}

/** Copy/paste serialization for a transform (RM-1508). */
export function formatTransform(transform: Transform): string {
  return JSON.stringify(transform);
}

function isFiniteVec3(value: unknown): value is Vec3 {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Record<string, unknown>;
  return [v.x, v.y, v.z].every(
    (n) => typeof n === "number" && Number.isFinite(n),
  );
}

/** Parse pasted transform JSON; null on any invalid field. */
export function parseTransform(text: string): Transform | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof parsed !== "object" || parsed === null) return null;
  const t = parsed as Record<string, unknown>;
  if (
    !isFiniteVec3(t.position) ||
    !isFiniteVec3(t.rotation_euler_deg) ||
    !isFiniteVec3(t.scale)
  ) {
    return null;
  }
  return cloneTransform(t as unknown as Transform);
}

/**
 * Exact numeric entry for one transform component. Rejects
 * non-finite values and zero scale; returns the input
 * unchanged (same reference) when rejected.
 */
export function setTransformComponent(
  transform: Transform,
  field: "position" | "rotation_euler_deg" | "scale",
  axis: GizmoAxis,
  value: number,
): Transform {
  if (!Number.isFinite(value)) return transform;
  if (field === "scale" && value === 0) return transform;
  const next = cloneTransform(transform);
  next[field] = { ...next[field], [axis]: value };
  return next;
}

// ----------------------------------------------------------------
// Selection (RM-1509, RM-1510, RM-1511, RM-1528)
// ----------------------------------------------------------------

export interface SelectableNode {
  uid: string;
  bounds: Aabb;
  kind?: string;
  tags?: string[];
  layers?: string[];
  visible?: boolean;
  locked?: boolean;
  selectable?: boolean;
}

export interface SelectionFilter {
  kind?: string;
  tag?: string;
  layer?: string;
  kinds?: string[];
  tags?: string[];
  layers?: string[];
}

export function matchesFilter(
  node: SelectableNode,
  filter: SelectionFilter = {},
): boolean {
  const kinds = [...(filter.kinds ?? []), ...(filter.kind ? [filter.kind] : [])];
  const tags = [...(filter.tags ?? []), ...(filter.tag ? [filter.tag] : [])];
  const layers = [
    ...(filter.layers ?? []),
    ...(filter.layer ? [filter.layer] : []),
  ];
  if (kinds.length > 0 && (!node.kind || !kinds.includes(node.kind))) {
    return false;
  }
  if (tags.length > 0 && !tags.every((tag) => (node.tags ?? []).includes(tag))) {
    return false;
  }
  if (
    layers.length > 0 &&
    !layers.some((layer) => (node.layers ?? []).includes(layer))
  ) {
    return false;
  }
  return true;
}

function isSelectable(node: SelectableNode): boolean {
  return node.visible !== false && node.locked !== true && node.selectable !== false;
}

/** Filtered selection over node metadata (kind/tag/layer). */
export function filteredSelect(
  nodes: readonly SelectableNode[],
  filter: SelectionFilter = {},
): string[] {
  return nodes
    .filter((node) => isSelectable(node) && matchesFilter(node, filter))
    .map((node) => node.uid);
}

export interface NdcRect {
  min: Vec2;
  max: Vec2;
}

export function normalizeNdcRect(a: Vec2, b: Vec2): NdcRect {
  return {
    min: { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y) },
    max: { x: Math.max(a.x, b.x), y: Math.max(a.y, b.y) },
  };
}

/**
 * Projected NDC bounds of a world AABB. Corners behind the
 * camera are dropped (approximation near the near plane);
 * null when every corner is behind.
 */
export function projectedBounds(
  bounds: Aabb,
  camera: ViewportCamera,
  aspect: number,
): NdcRect | null {
  let rect: NdcRect | null = null;
  for (const corner of boundsCorners(bounds)) {
    const projected = projectPoint(corner, camera, aspect);
    if (projected.behind) continue;
    if (!rect) {
      rect = { min: { ...projected.ndc }, max: { ...projected.ndc } };
    } else {
      rect.min.x = Math.min(rect.min.x, projected.ndc.x);
      rect.min.y = Math.min(rect.min.y, projected.ndc.y);
      rect.max.x = Math.max(rect.max.x, projected.ndc.x);
      rect.max.y = Math.max(rect.max.y, projected.ndc.y);
    }
  }
  return rect;
}

function rectsIntersect(a: NdcRect, b: NdcRect): boolean {
  return (
    a.min.x <= b.max.x && a.max.x >= b.min.x &&
    a.min.y <= b.max.y && a.max.y >= b.min.y
  );
}

/**
 * Marquee/region selection: nodes whose projected bounds
 * intersect the NDC rect, in input order, honoring the
 * filter and excluding hidden/locked/non-selectable nodes.
 */
export function marqueeSelect(
  nodes: readonly SelectableNode[],
  camera: ViewportCamera,
  aspect: number,
  rectNdc: NdcRect,
  filter: SelectionFilter = {},
): string[] {
  const rect = normalizeNdcRect(rectNdc.min, rectNdc.max);
  const selected: string[] = [];
  for (const node of nodes.slice(0, VIEWPORT_BUDGETS.maxMarqueeNodes)) {
    if (!isSelectable(node) || !matchesFilter(node, filter)) continue;
    const projected = projectedBounds(node.bounds, camera, aspect);
    if (projected && rectsIntersect(projected, rect)) {
      selected.push(node.uid);
    }
  }
  return selected;
}

/**
 * Click picking by stable uid: nearest projected bounds center
 * within `radiusNdc`; ties break toward the nearer depth,
 * then uid, so picking is deterministic (RM-1510).
 */
export function clickSelect(
  nodes: readonly SelectableNode[],
  camera: ViewportCamera,
  aspect: number,
  ndc: Vec2,
  radiusNdc: number = VIEWPORT_BUDGETS.clickPickRadiusNdc,
  filter: SelectionFilter = {},
): string | null {
  let best: { uid: string; dist: number; depth: number } | null = null;
  for (const node of nodes) {
    if (!isSelectable(node) || !matchesFilter(node, filter)) continue;
    const projected = projectPoint(boundsCenter(node.bounds), camera, aspect);
    if (projected.behind) continue;
    const dist = Math.hypot(
      projected.ndc.x - ndc.x,
      projected.ndc.y - ndc.y,
    );
    if (dist > radiusNdc) continue;
    if (
      !best ||
      dist < best.dist - 1e-12 ||
      (Math.abs(dist - best.dist) <= 1e-12 &&
        (projected.depth < best.depth ||
          (projected.depth === best.depth && node.uid < best.uid)))
    ) {
      best = { uid: node.uid, dist, depth: projected.depth };
    }
  }
  return best?.uid ?? null;
}

/** Alias emphasizing stable-ID picking for panel wiring. */
export const pickNode = clickSelect;

/** Shift-click toggles, plain click replaces (RM-1509). */
export function toggleSelection(
  current: readonly string[],
  uid: string,
  additive: boolean,
): string[] {
  if (!additive) return [uid];
  return current.includes(uid)
    ? current.filter((id) => id !== uid)
    : [...current, uid];
}

export function selectionAfterClick(
  current: readonly string[],
  hitUid: string | null,
  shiftKey: boolean,
): string[] {
  if (hitUid === null) return shiftKey ? [...current] : [];
  return toggleSelection(current, hitUid, shiftKey);
}

export interface NodeVisibility {
  visible: boolean;
  locked: boolean;
}
export type VisibilityMap = Record<string, NodeVisibility>;

export function defaultVisibility(
  uids: readonly string[],
): VisibilityMap {
  const map: VisibilityMap = {};
  for (const uid of uids) map[uid] = { visible: true, locked: false };
  return map;
}

function withVisibility(
  map: VisibilityMap,
  update: (uid: string, entry: NodeVisibility) => NodeVisibility,
): VisibilityMap {
  const next: VisibilityMap = {};
  for (const [uid, entry] of Object.entries(map)) {
    next[uid] = update(uid, entry);
  }
  return next;
}

/** Isolate: only the selected nodes stay visible (RM-1511). */
export function isolateNodes(
  map: VisibilityMap,
  selected: readonly string[],
): VisibilityMap {
  const keep = new Set(selected);
  return withVisibility(map, (uid, entry) => ({
    ...entry,
    visible: keep.has(uid),
  }));
}

/** Solo: one node visible, everything else hidden. */
export function soloNode(map: VisibilityMap, uid: string): VisibilityMap {
  return isolateNodes(map, [uid]);
}

export function hideNodes(
  map: VisibilityMap,
  uids: readonly string[],
): VisibilityMap {
  const hide = new Set(uids);
  return withVisibility(map, (uid, entry) => ({
    ...entry,
    visible: hide.has(uid) ? false : entry.visible,
  }));
}

export function showNodes(
  map: VisibilityMap,
  uids: readonly string[],
): VisibilityMap {
  const show = new Set(uids);
  return withVisibility(map, (uid, entry) => ({
    ...entry,
    visible: show.has(uid) ? true : entry.visible,
  }));
}

/** Show everything (clears isolate/solo/hide). */
export function showAllNodes(map: VisibilityMap): VisibilityMap {
  return withVisibility(map, (_uid, entry) => ({ ...entry, visible: true }));
}

export function lockNodes(
  map: VisibilityMap,
  uids: readonly string[],
  locked = true,
): VisibilityMap {
  const targets = new Set(uids);
  return withVisibility(map, (uid, entry) => ({
    ...entry,
    locked: targets.has(uid) ? locked : entry.locked,
  }));
}

export interface SelectionHighlight {
  outlineColor: string;
  outlineWidthPx: number;
  fillAlpha: number;
  /** Alpha used where the selection is occluded (x-ray pass). */
  occludedAlpha: number;
  drawThroughOcclusion: boolean;
  activeColor: string;
}

/** Selection highlight style descriptor (RM-1528). */
export function selectionHighlight(
  options: { occluded?: boolean; active?: boolean } = {},
): SelectionHighlight {
  return {
    outlineColor: options.active ? "#ffd166" : "#ffb020",
    outlineWidthPx: options.active ? 3 : 2,
    fillAlpha: options.occluded ? 0.08 : 0.16,
    occludedAlpha: 0.35,
    drawThroughOcclusion: true,
    activeColor: "#ffd166",
  };
}

// ----------------------------------------------------------------
// Viewport modes, debug views, overlays (RM-1512..1519, 1546)
// ----------------------------------------------------------------

export type ViewportMode =
  | "wireframe"
  | "shaded"
  | "material"
  | "rendered"
  | "debug";
export const VIEWPORT_MODES: readonly ViewportMode[] = [
  "wireframe",
  "shaded",
  "material",
  "rendered",
  "debug",
];

export const DEBUG_VIEWS = [
  "normals",
  "uv",
  "tangent",
  "channels",
  "bone",
  "joint",
  "ik",
  "skin-weight",
  "collider",
  "contact",
  "constraint",
  "particle",
  "light",
  "shadow",
  "probe",
  "environment",
  "depth",
  "alpha",
  "object-id",
  "motion",
] as const;
export type ViewportDebugView = (typeof DEBUG_VIEWS)[number];

/** Which roadmap item each debug view belongs to. */
export const DEBUG_VIEW_GROUPS: Record<ViewportDebugView, string> = {
  normals: "material",
  uv: "material",
  tangent: "material",
  channels: "material",
  bone: "rig",
  joint: "rig",
  ik: "rig",
  "skin-weight": "rig",
  collider: "simulation",
  contact: "simulation",
  constraint: "simulation",
  particle: "simulation",
  light: "lighting",
  shadow: "lighting",
  probe: "lighting",
  environment: "lighting",
  depth: "pass",
  alpha: "pass",
  "object-id": "pass",
  motion: "pass",
};

export type OverlayKind =
  | "grid"
  | "axes"
  | "safe-area"
  | "measurement"
  | "selection"
  | "gizmo"
  | "agent-presence"
  | "performance";
export const OVERLAY_KINDS: readonly OverlayKind[] = [
  "grid",
  "axes",
  "safe-area",
  "measurement",
  "selection",
  "gizmo",
  "agent-presence",
  "performance",
];

export interface GridOverlay {
  kind: "grid";
  spacing: number;
  extent: number;
  majorEvery: number;
  lineCount: number;
}
export function gridOverlay(spacing = 1, extent = 20): GridOverlay {
  const safeSpacing = Math.max(spacing, 1e-6);
  return {
    kind: "grid",
    spacing: safeSpacing,
    extent,
    majorEvery: 10,
    lineCount: Math.floor((2 * extent) / safeSpacing) + 1,
  };
}

export interface AxesOverlay {
  kind: "axes";
  length: number;
  axes: { axis: GizmoAxis; color: string; end: Vec3 }[];
}
export function axesOverlay(length = 2): AxesOverlay {
  return {
    kind: "axes",
    length,
    axes: [
      { axis: "x", color: "#e5484d", end: { x: length, y: 0, z: 0 } },
      { axis: "y", color: "#46a758", end: { x: 0, y: length, z: 0 } },
      { axis: "z", color: "#3e63dd", end: { x: 0, y: 0, z: length } },
    ],
  };
}

export const SAFE_AREA_ASPECTS = [
  { label: "16:9", ratio: 16 / 9 },
  { label: "9:16", ratio: 9 / 16 },
  { label: "1:1", ratio: 1 },
  { label: "4:5", ratio: 4 / 5 },
] as const;

export interface SafeAreaOverlay {
  kind: "safe-area";
  label: string;
  ratio: number;
  /** Largest centered rect of `ratio` inside the viewport, NDC. */
  rect: NdcRect;
  /** Title-safe inner rect (90% of the safe rect). */
  innerRect: NdcRect;
}

/** Safe-area rect for an aspect ratio inside a viewport (RM-1518). */
export function safeAreaRect(ratio: number, viewportAspect: number): NdcRect {
  const aspect =
    Number.isFinite(viewportAspect) && viewportAspect > 0 ? viewportAspect : 1;
  const safeRatio = Number.isFinite(ratio) && ratio > 0 ? ratio : aspect;
  let fw = 1;
  let fh = 1;
  if (safeRatio >= aspect) {
    fh = aspect / safeRatio;
  } else {
    fw = safeRatio / aspect;
  }
  return {
    min: { x: -fw, y: -fh },
    max: { x: fw, y: fh },
  };
}

export function safeAreaOverlays(viewportAspect: number): SafeAreaOverlay[] {
  return SAFE_AREA_ASPECTS.map(({ label, ratio }) => {
    const rect = safeAreaRect(ratio, viewportAspect);
    return {
      kind: "safe-area" as const,
      label,
      ratio,
      rect,
      innerRect: {
        min: { x: rect.min.x * 0.9, y: rect.min.y * 0.9 },
        max: { x: rect.max.x * 0.9, y: rect.max.y * 0.9 },
      },
    };
  });
}

export function overlayDescriptor(
  kind: OverlayKind,
  viewportAspect = 16 / 9,
): Record<string, unknown> {
  switch (kind) {
    case "grid":
      return { ...gridOverlay() };
    case "axes":
      return { ...axesOverlay() };
    case "safe-area":
      return { kind, areas: safeAreaOverlays(viewportAspect) };
    default:
      return { kind };
  }
}

// ----------------------------------------------------------------
// Measurement (RM-1519, RM-1547)
// ----------------------------------------------------------------

export function measureDistance(a: Vec3, b: Vec3): number {
  return distanceVec3(a, b);
}

/** Angle at `vertex` between a and c, in degrees [0, 180]. */
export function measureAngle(a: Vec3, vertex: Vec3, c: Vec3): number {
  const u = normalizeVec3(subVec3(a, vertex));
  const v = normalizeVec3(subVec3(c, vertex));
  return radToDeg(Math.acos(clampNumber(dotVec3(u, v), -1, 1)));
}

export interface MeasurementOverlay {
  kind: "measurement";
  from: Vec3;
  to: Vec3;
  distance: number;
  midpoint: Vec3;
  label: string;
}
export function measurementOverlay(a: Vec3, b: Vec3): MeasurementOverlay {
  const distance = measureDistance(a, b);
  return {
    kind: "measurement",
    from: { ...a },
    to: { ...b },
    distance,
    midpoint: scaleVec3(addVec3(a, b), 0.5),
    label: `${distance.toFixed(2)} m`,
  };
}

export function boundsMeasurement(bounds: Aabb): {
  size: Vec3;
  diagonal: number;
  center: Vec3;
  label: string;
} {
  const size = boundsSize(bounds);
  return {
    size,
    diagonal: lengthVec3(size),
    center: boundsCenter(bounds),
    label: `${size.x.toFixed(2)} x ${size.y.toFixed(2)} x ${size.z.toFixed(2)} m`,
  };
}

// ----------------------------------------------------------------
// Viewport state and persistence (RM-1549, RM-1531, RM-1546)
// ----------------------------------------------------------------

export type PreviewQuality = "blocking" | "animation" | "lighting" | "final";
export type ViewportLayout = "single" | "quad";
export type LightingPreview = "scene" | "studio" | "flat";

export interface SnapSettings {
  enabled: boolean;
  grid: number;
  angle: number;
  ground: boolean;
  groundY: number;
}

export interface CameraBookmark {
  name: string;
  shot?: string;
  camera: ViewportCamera;
}

export interface ViewportState {
  camera: ViewportCamera;
  mode: ViewportMode;
  debugView: ViewportDebugView | null;
  overlays: OverlayKind[];
  pivotMode: PivotMode;
  gizmoMode: GizmoMode;
  gizmoSpace: GizmoSpace;
  snap: SnapSettings;
  quality: PreviewQuality;
  bookmarks: CameraBookmark[];
  layout: ViewportLayout;
  focusMode: boolean;
  background: string;
  gridVisible: boolean;
  lightingPreview: LightingPreview;
  shortcuts: Record<string, string>;
}

export const VIEWPORT_STATE_VERSION = 1;

export function defaultViewportState(): ViewportState {
  return {
    camera: defaultCamera(),
    mode: "shaded",
    debugView: null,
    overlays: ["grid", "axes", "selection", "gizmo"],
    pivotMode: "median",
    gizmoMode: "translate",
    gizmoSpace: "world",
    snap: { enabled: false, grid: 0.25, angle: 15, ground: false, groundY: 0 },
    quality: "animation",
    bookmarks: [],
    layout: "single",
    focusMode: false,
    background: "#1a1d23",
    gridVisible: true,
    lightingPreview: "scene",
    shortcuts: { ...DEFAULT_SHORTCUTS },
  };
}

function cloneState(state: ViewportState): ViewportState {
  return {
    ...state,
    camera: cloneCamera(state.camera),
    overlays: [...state.overlays],
    snap: { ...state.snap },
    bookmarks: state.bookmarks.map((b) => ({
      ...b,
      camera: cloneCamera(b.camera),
    })),
    shortcuts: { ...state.shortcuts },
  };
}

/** Serialize view state only — never project data (RM-1549). */
export function serializeViewportState(state: ViewportState): string {
  return JSON.stringify({ version: VIEWPORT_STATE_VERSION, state });
}

const PIVOT_MODES: readonly string[] = ["median", "active", "origin", "cursor"];
const GIZMO_MODES: readonly string[] = ["translate", "rotate", "scale"];
const GIZMO_SPACES: readonly string[] = ["world", "local", "parent"];
const QUALITIES: readonly string[] = ["blocking", "animation", "lighting", "final"];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
function isFiniteNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function validateCamera(value: unknown, errors: string[], path: string): void {
  if (!isRecord(value)) {
    errors.push(`${path} must be an object`);
    return;
  }
  if (!isFiniteVec3(value.target)) errors.push(`${path}.target must be a finite Vec3`);
  for (const field of ["yaw", "pitch", "distance", "fovDeg", "orthoHeight"]) {
    if (!isFiniteNumber(value[field])) {
      errors.push(`${path}.${field} must be a finite number`);
    }
  }
  if (isFiniteNumber(value.distance) && value.distance <= 0) {
    errors.push(`${path}.distance must be positive`);
  }
  if (value.projection !== "perspective" && value.projection !== "orthographic") {
    errors.push(`${path}.projection is invalid`);
  }
  if (
    value.projectionBlend !== undefined &&
    (!isFiniteNumber(value.projectionBlend) ||
      value.projectionBlend < 0 ||
      value.projectionBlend > 1)
  ) {
    errors.push(`${path}.projectionBlend must be within [0, 1]`);
  }
}

/** Validation errors for a candidate state; empty means valid. */
export function validateViewportState(value: unknown): string[] {
  const errors: string[] = [];
  if (!isRecord(value)) return ["state must be an object"];
  validateCamera(value.camera, errors, "camera");
  if (!VIEWPORT_MODES.includes(value.mode as ViewportMode)) {
    errors.push("mode is invalid");
  }
  if (
    value.debugView !== null &&
    !DEBUG_VIEWS.includes(value.debugView as ViewportDebugView)
  ) {
    errors.push("debugView is invalid");
  }
  if (
    !Array.isArray(value.overlays) ||
    !value.overlays.every((o) => OVERLAY_KINDS.includes(o as OverlayKind))
  ) {
    errors.push("overlays must be known overlay kinds");
  }
  if (!PIVOT_MODES.includes(value.pivotMode as string)) {
    errors.push("pivotMode is invalid");
  }
  if (!GIZMO_MODES.includes(value.gizmoMode as string)) {
    errors.push("gizmoMode is invalid");
  }
  if (!GIZMO_SPACES.includes(value.gizmoSpace as string)) {
    errors.push("gizmoSpace is invalid");
  }
  if (!isRecord(value.snap)) {
    errors.push("snap must be an object");
  } else {
    if (typeof value.snap.enabled !== "boolean") errors.push("snap.enabled must be boolean");
    if (!isFiniteNumber(value.snap.grid) || value.snap.grid <= 0) {
      errors.push("snap.grid must be positive");
    }
    if (!isFiniteNumber(value.snap.angle) || value.snap.angle <= 0) {
      errors.push("snap.angle must be positive");
    }
    if (typeof value.snap.ground !== "boolean") errors.push("snap.ground must be boolean");
    if (!isFiniteNumber(value.snap.groundY)) errors.push("snap.groundY must be finite");
  }
  if (!QUALITIES.includes(value.quality as string)) {
    errors.push("quality is invalid");
  }
  if (!Array.isArray(value.bookmarks)) {
    errors.push("bookmarks must be an array");
  } else {
    if (value.bookmarks.length > VIEWPORT_BUDGETS.maxBookmarks) {
      errors.push("too many bookmarks");
    }
    value.bookmarks.forEach((bookmark, index) => {
      if (!isRecord(bookmark) || typeof bookmark.name !== "string" || !bookmark.name) {
        errors.push(`bookmarks[${index}].name must be a non-empty string`);
        return;
      }
      if (bookmark.shot !== undefined && typeof bookmark.shot !== "string") {
        errors.push(`bookmarks[${index}].shot must be a string`);
      }
      validateCamera(bookmark.camera, errors, `bookmarks[${index}].camera`);
    });
  }
  if (value.layout !== "single" && value.layout !== "quad") {
    errors.push("layout is invalid");
  }
  if (typeof value.focusMode !== "boolean") errors.push("focusMode must be boolean");
  if (typeof value.background !== "string" || !value.background) {
    errors.push("background must be a non-empty string");
  }
  if (typeof value.gridVisible !== "boolean") {
    errors.push("gridVisible must be boolean");
  }
  if (!["scene", "studio", "flat"].includes(value.lightingPreview as string)) {
    errors.push("lightingPreview is invalid");
  }
  if (
    !isRecord(value.shortcuts) ||
    !Object.values(value.shortcuts).every((v) => typeof v === "string" && v)
  ) {
    errors.push("shortcuts must map actions to non-empty keys");
  }
  return errors;
}

/**
 * Parse serialized state. Returns null (reject) on bad JSON,
 * wrong version, or any invalid field — callers fall back to
 * defaultViewportState() rather than a blank viewport.
 */
export function deserializeViewportState(
  json: string | unknown,
): ViewportState | null {
  let parsed: unknown = json;
  if (typeof json === "string") {
    try {
      parsed = JSON.parse(json);
    } catch {
      return null;
    }
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== VIEWPORT_STATE_VERSION) return null;
  if (validateViewportState(parsed.state).length > 0) return null;
  const state = parsed.state as unknown as ViewportState;
  const cloned = cloneState(state);
  cloned.camera = clampCamera(cloned.camera);
  cloned.bookmarks = cloned.bookmarks.map((b) => ({
    ...b,
    camera: clampCamera(b.camera),
  }));
  return cloned;
}

// Bookmarks (RM-1504, RM-1532) ----------------------------------

/** Add or replace a bookmark by name; capped by budget. */
export function addBookmark(
  state: ViewportState,
  name: string,
  shot?: string,
  camera: ViewportCamera = state.camera,
): ViewportState {
  const next = cloneState(state);
  const bookmark: CameraBookmark = {
    name,
    ...(shot !== undefined ? { shot } : {}),
    camera: cloneCamera(camera),
  };
  const existing = next.bookmarks.findIndex((b) => b.name === name);
  if (existing >= 0) {
    next.bookmarks[existing] = bookmark;
  } else if (next.bookmarks.length < VIEWPORT_BUDGETS.maxBookmarks) {
    next.bookmarks.push(bookmark);
  }
  return next;
}

/** Restore a bookmark's camera; null when the name is unknown. */
export function applyBookmark(
  state: ViewportState,
  name: string,
): ViewportState | null {
  const bookmark = state.bookmarks.find((b) => b.name === name);
  if (!bookmark) return null;
  const next = cloneState(state);
  next.camera = cloneCamera(bookmark.camera);
  return next;
}

/** Shot-specific restoration: first bookmark tagged with `shot`. */
export function applyShotBookmark(
  state: ViewportState,
  shot: string,
): ViewportState | null {
  const bookmark = state.bookmarks.find((b) => b.shot === shot);
  return bookmark ? applyBookmark(state, bookmark.name) : null;
}

export function deleteBookmark(
  state: ViewportState,
  name: string,
): ViewportState {
  const next = cloneState(state);
  next.bookmarks = next.bookmarks.filter((b) => b.name !== name);
  return next;
}

// Snapshots and A/B compare (RM-1533, RM-1534) -------------------

export interface ViewportSnapshot {
  id: string;
  name: string;
  frame: number;
  /** Caller-supplied timestamp; pure module never reads a clock. */
  createdAt: number;
  camera: ViewportCamera;
  mode: ViewportMode;
  debugView: ViewportDebugView | null;
  quality: PreviewQuality;
  overlays: OverlayKind[];
  selection: string[];
  layout: ViewportLayout;
}

export function createSnapshot(
  state: ViewportState,
  options: {
    name?: string;
    frame: number;
    selection?: readonly string[];
    createdAt?: number;
  },
): ViewportSnapshot {
  const name = options.name ?? `snapshot-${options.frame}`;
  return {
    id: `${name}@${options.frame}`,
    name,
    frame: options.frame,
    createdAt: options.createdAt ?? 0,
    camera: cloneCamera(state.camera),
    mode: state.mode,
    debugView: state.debugView,
    quality: state.quality,
    overlays: [...state.overlays].sort(),
    selection: [...(options.selection ?? [])].sort(),
    layout: state.layout,
  };
}

export interface SnapshotComparison {
  identical: boolean;
  changedFields: string[];
  details: Record<string, { from: unknown; to: unknown }>;
}

export function compareSnapshots(
  a: ViewportSnapshot,
  b: ViewportSnapshot,
): SnapshotComparison {
  const fields: Record<string, [unknown, unknown]> = {
    frame: [a.frame, b.frame],
    mode: [a.mode, b.mode],
    debugView: [a.debugView, b.debugView],
    quality: [a.quality, b.quality],
    layout: [a.layout, b.layout],
    overlays: [a.overlays.join(","), b.overlays.join(",")],
    selection: [a.selection.join(","), b.selection.join(",")],
    "camera.target": [
      `${a.camera.target.x},${a.camera.target.y},${a.camera.target.z}`,
      `${b.camera.target.x},${b.camera.target.y},${b.camera.target.z}`,
    ],
    "camera.yaw": [a.camera.yaw, b.camera.yaw],
    "camera.pitch": [a.camera.pitch, b.camera.pitch],
    "camera.distance": [a.camera.distance, b.camera.distance],
    "camera.projection": [a.camera.projection, b.camera.projection],
    "camera.fovDeg": [a.camera.fovDeg, b.camera.fovDeg],
  };
  const changedFields: string[] = [];
  const details: SnapshotComparison["details"] = {};
  for (const [field, [from, to]] of Object.entries(fields)) {
    if (from !== to) {
      changedFields.push(field);
      details[field] = { from, to };
    }
  }
  return { identical: changedFields.length === 0, changedFields, details };
}

export type AbCompareMode = "split" | "wipe" | "onion" | "side-by-side";
export interface AbCompareDescriptor {
  mode: AbCompareMode;
  /** Split position in [0, 1] from the left edge. */
  split: number;
  opacity: number;
  leftLabel: string;
  rightLabel: string;
}
export function abCompareDescriptor(
  split = 0.5,
  mode: AbCompareMode = "split",
  opacity = 0.5,
): AbCompareDescriptor {
  return {
    mode,
    split: clampNumber(split, 0, 1),
    opacity: clampNumber(opacity, 0, 1),
    leftLabel: "A",
    rightLabel: "B",
  };
}

// Agent presence (RM-1530) ---------------------------------------

export interface AgentPresenceEvent {
  agentId: string;
  name?: string;
  color?: string;
  selectedUids?: string[];
  command?: string;
  active?: boolean;
}
export interface AgentPresence {
  agentId: string;
  label: string;
  color: string;
  selectedUids: string[];
  command: string | null;
  active: boolean;
}

const PRESENCE_PALETTE = [
  "#e5484d", "#46a758", "#3e63dd", "#ffb020",
  "#8e4ec6", "#12a594", "#e93d82", "#f76b15",
] as const;

function presenceColor(agentId: string): string {
  let hash = 0;
  for (let i = 0; i < agentId.length; i += 1) {
    hash = (hash * 31 + agentId.charCodeAt(i)) >>> 0;
  }
  return PRESENCE_PALETTE[hash % PRESENCE_PALETTE.length];
}

/** Presence descriptors, sorted by agent id for stable rendering. */
export function agentPresence(
  events: readonly AgentPresenceEvent[],
): AgentPresence[] {
  return [...events]
    .sort((a, b) => a.agentId.localeCompare(b.agentId))
    .map((event) => ({
      agentId: event.agentId,
      label: event.name ?? event.agentId,
      color: event.color ?? presenceColor(event.agentId),
      selectedUids: [...(event.selectedUids ?? [])],
      command: event.command ?? null,
      active: event.active ?? true,
    }));
}

// Performance overlay and scene statistics (RM-1526, RM-1527) ----

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "0 B";
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GiB`;
}

export function formatCount(count: number): string {
  if (!Number.isFinite(count)) return "0";
  if (Math.abs(count) < 1000) return String(Math.round(count));
  if (Math.abs(count) < 1_000_000) return `${(count / 1000).toFixed(1)}k`;
  return `${(count / 1_000_000).toFixed(2)}M`;
}

export interface PerfStats {
  frameMs: number;
  fps?: number;
  drawCalls: number;
  memoryBytes: number;
}
export function perfOverlayLines(stats: PerfStats): string[] {
  const fps =
    stats.fps ?? (stats.frameMs > 0 ? 1000 / stats.frameMs : 0);
  const overBudget = stats.frameMs > VIEWPORT_BUDGETS.maxFrameMs;
  return [
    `frame ${stats.frameMs.toFixed(2)} ms${overBudget ? " (over budget)" : ""}`,
    `fps ${fps.toFixed(1)}`,
    `draws ${formatCount(stats.drawCalls)}`,
    `memory ${formatBytes(stats.memoryBytes)}`,
  ];
}

export interface SceneStats {
  nodes: number;
  triangles: number;
  bones: number;
  textures: number;
  particles: number;
}
export function sceneStatsLines(stats: SceneStats): string[] {
  return [
    `nodes ${formatCount(stats.nodes)}`,
    `triangles ${formatCount(stats.triangles)}`,
    `bones ${formatCount(stats.bones)}`,
    `textures ${formatCount(stats.textures)}`,
    `particles ${formatCount(stats.particles)}`,
  ];
}

// Error states (RM-1545) -----------------------------------------

export interface ViewportErrorState {
  feature: string;
  message: string;
  fallbackMode: ViewportMode;
  /** Invariant: the viewport never blanks on unsupported features. */
  blank: false;
  recoverable: true;
}
export function viewportErrorState(
  feature: string,
  fallbackMode: ViewportMode = "shaded",
): ViewportErrorState {
  return {
    feature,
    message: `${feature} is not supported by this renderer; showing ${fallbackMode} instead.`,
    fallbackMode,
    blank: false,
    recoverable: true,
  };
}

/** Error descriptor when `feature` is unsupported, else null. */
export function unsupportedFeature(
  feature: string,
  supported: readonly string[],
  fallbackMode: ViewportMode = "shaded",
): ViewportErrorState | null {
  return supported.includes(feature)
    ? null
    : viewportErrorState(feature, fallbackMode);
}

// First-run tour (RM-1543) ---------------------------------------

export interface TourStep {
  id: string;
  title: string;
  body: string;
  shortcut?: string;
}
export const FIRST_RUN_TOUR: readonly TourStep[] = [
  {
    id: "orbit",
    title: "Orbit the scene",
    body: "Drag with the middle mouse button (or Alt+drag) to orbit, scroll to zoom toward the cursor.",
  },
  {
    id: "select",
    title: "Select objects",
    body: "Click to select, Shift+click to add, drag a marquee to select a region.",
  },
  {
    id: "gizmo",
    title: "Move with gizmos",
    body: "G translates, E rotates, S scales (R is review mode). Switch pivot and space from the toolbar.",
    shortcut: "G",
  },
  {
    id: "frame",
    title: "Frame your work",
    body: "F frames the selection, Home frames everything. Save camera bookmarks per shot.",
    shortcut: "F",
  },
  {
    id: "modes",
    title: "Viewport modes",
    body: "Wireframe, shaded, material and rendered modes, plus debug views for normals, depth and more.",
  },
  {
    id: "snap",
    title: "Snapping",
    body: "Hold the snap toggle for grid, angle and ground snapping while dragging.",
  },
];

export function tourStep(index: number): TourStep {
  const clamped = clampNumber(Math.floor(index), 0, FIRST_RUN_TOUR.length - 1);
  return FIRST_RUN_TOUR[clamped];
}
export function nextTourStep(index: number): number | null {
  return index + 1 < FIRST_RUN_TOUR.length ? index + 1 : null;
}

// Keyboard shortcuts (RM-1524) -----------------------------------

export const DEFAULT_SHORTCUTS: Record<string, string> = {
  frameSelected: "F",
  frameAll: "Home",
  translate: "G",
  rotate: "R",
  scale: "S",
  toggleSnap: "Shift+Tab",
  isolate: "I",
  hide: "H",
  showAll: "Alt+H",
  frontView: "Numpad1",
  sideView: "Numpad3",
  topView: "Numpad7",
  perspectiveView: "Numpad5",
  wireframe: "Z",
  measure: "M",
  bookmark: "Ctrl+B",
};

/** Errors for a shortcut map: empty keys and duplicate bindings. */
export function validateShortcuts(
  shortcuts: Record<string, string>,
): string[] {
  const errors: string[] = [];
  const byKey = new Map<string, string>();
  for (const [action, key] of Object.entries(shortcuts)) {
    if (!key.trim()) {
      errors.push(`${action} has an empty binding`);
      continue;
    }
    const normalized = key.trim().toLowerCase();
    const existing = byKey.get(normalized);
    if (existing) {
      errors.push(`${key} is bound to both ${existing} and ${action}`);
    } else {
      byKey.set(normalized, action);
    }
  }
  return errors;
}

export interface RebindResult {
  ok: boolean;
  shortcuts: Record<string, string>;
  error: string | null;
}
/** Rebind one action; conflicts are rejected, never stolen. */
export function rebindShortcut(
  shortcuts: Record<string, string>,
  action: string,
  key: string,
): RebindResult {
  if (!key.trim()) {
    return { ok: false, shortcuts: { ...shortcuts }, error: "empty binding" };
  }
  const conflict = Object.entries(shortcuts).find(
    ([other, bound]) =>
      other !== action && bound.toLowerCase() === key.trim().toLowerCase(),
  );
  if (conflict) {
    return {
      ok: false,
      shortcuts: { ...shortcuts },
      error: `${key} is already bound to ${conflict[0]}`,
    };
  }
  return { ok: true, shortcuts: { ...shortcuts, [action]: key.trim() }, error: null };
}

// Pen and touch gestures (RM-1525) -------------------------------

export interface GestureInput {
  pointerCount: number;
  pointerType: "mouse" | "touch" | "pen";
  /** Current/start pinch distance ratio for two pointers. */
  pinchScale?: number;
  /** Centroid movement in pixels since the last event. */
  movement?: Vec2;
  /** Stylus pressure in [0, 1]. */
  pressure?: number;
  movedPx?: number;
}
export interface GestureResult {
  kind: "orbit" | "pan" | "zoom" | "brush" | "tap" | "none";
  zoomFactor: number;
  panDelta: Vec2;
  brushScale: number;
}

/** Stylus pressure -> brush size factor, clamped to [min, max]. */
export function stylusBrushScale(
  pressure: number,
  min = 0.25,
  max = 2,
): number {
  return lerpNumber(min, max, clampNumber(pressure, 0, 1));
}

/**
 * Classify a pointer gesture. Two fingers pinch-zoom when the
 * pinch ratio moves, otherwise they pan; a pen with pressure
 * drives brush size; one touch/mouse drag orbits. Desktop
 * precision paths are untouched (mouse drag stays orbit).
 */
export function classifyGesture(input: GestureInput): GestureResult {
  const base: GestureResult = {
    kind: "none",
    zoomFactor: 1,
    panDelta: { x: 0, y: 0 },
    brushScale: 1,
  };
  if (input.pointerType === "pen" && input.pressure !== undefined) {
    return { ...base, kind: "brush", brushScale: stylusBrushScale(input.pressure) };
  }
  if (input.pointerCount >= 2) {
    const pinch = input.pinchScale ?? 1;
    if (Math.abs(pinch - 1) > 0.02) {
      return { ...base, kind: "zoom", zoomFactor: pinch };
    }
    return { ...base, kind: "pan", panDelta: input.movement ?? { x: 0, y: 0 } };
  }
  if (input.pointerCount === 1) {
    if ((input.movedPx ?? 0) < 4) return { ...base, kind: "tap" };
    return { ...base, kind: "orbit", panDelta: input.movement ?? { x: 0, y: 0 } };
  }
  return base;
}

// Region of interest (RM-1548) -----------------------------------

/** Clamp an NDC rect into the viewport with a minimum size. */
export function regionOfInterest(rect: NdcRect, minSize = 0.02): NdcRect {
  const normalized = normalizeNdcRect(rect.min, rect.max);
  const clampAxis = (min: number, max: number): [number, number] => {
    let lo = clampNumber(min, -1, 1);
    let hi = clampNumber(max, -1, 1);
    if (hi - lo < minSize) {
      const center = clampNumber((lo + hi) / 2, -1 + minSize / 2, 1 - minSize / 2);
      lo = center - minSize / 2;
      hi = center + minSize / 2;
    }
    return [lo, hi];
  };
  const [minX, maxX] = clampAxis(normalized.min.x, normalized.max.x);
  const [minY, maxY] = clampAxis(normalized.min.y, normalized.max.y);
  return { min: { x: minX, y: minY }, max: { x: maxX, y: maxY } };
}

export interface RoiCrop {
  x: number;
  y: number;
  width: number;
  height: number;
}
/** Pixel crop rectangle (top-left origin) for an NDC ROI. */
export function roiCropDescriptor(
  rect: NdcRect,
  widthPx: number,
  heightPx: number,
): RoiCrop {
  const roi = regionOfInterest(rect);
  const x = Math.round(((roi.min.x + 1) / 2) * widthPx);
  const y = Math.round(((1 - roi.max.y) / 2) * heightPx);
  const width = Math.max(1, Math.round(((roi.max.x - roi.min.x) / 2) * widthPx));
  const height = Math.max(1, Math.round(((roi.max.y - roi.min.y) / 2) * heightPx));
  return {
    x: clampNumber(x, 0, Math.max(0, widthPx - width)),
    y: clampNumber(y, 0, Math.max(0, heightPx - height)),
    width: Math.min(width, widthPx),
    height: Math.min(height, heightPx),
  };
}

// Camera framing helpers (RM-1538) -------------------------------

/** Rule-of-thirds intersection points in NDC. */
export function ruleOfThirdsPoints(): Vec2[] {
  const t = 1 / 3;
  return [
    { x: -t, y: t },
    { x: t, y: t },
    { x: -t, y: -t },
    { x: t, y: -t },
  ];
}

export interface HeadroomCheck {
  /** Fraction of frame height above the bounds top, [0, 1]. */
  headroom: number;
  status: "ok" | "too-tight" | "too-loose" | "behind";
  topNdcY: number;
}
/** Headroom above a character bounds top for shot framing. */
export function headroomCheck(
  bounds: Aabb,
  camera: ViewportCamera,
  aspect: number,
  options: { minHeadroom?: number; maxHeadroom?: number } = {},
): HeadroomCheck {
  const center = boundsCenter(bounds);
  const top = projectPoint(
    { x: center.x, y: bounds.max.y, z: center.z },
    camera,
    aspect,
  );
  if (top.behind) {
    return { headroom: 0, status: "behind", topNdcY: top.ndc.y };
  }
  const headroom = clampNumber((1 - top.ndc.y) / 2, 0, 1);
  const min = options.minHeadroom ?? 0.05;
  const max = options.maxHeadroom ?? 0.35;
  const status =
    headroom < min ? "too-tight" : headroom > max ? "too-loose" : "ok";
  return { headroom, status, topNdcY: top.ndc.y };
}

// Drag-and-drop / surface placement (RM-1536, RM-1537) -----------

/** Ground-plane placement point for a drop ray; null if no hit. */
export function placementPoint(ray: Ray, groundY = 0): Vec3 | null {
  return rayPlaneIntersect(ray, { x: 0, y: groundY, z: 0 }, AXIS_Y);
}

export interface DropPlacement {
  point: Vec3;
  normal: Vec3;
  grounded: boolean;
}
export function dropPlacement(
  ray: Ray,
  options: { groundY?: number; snapGrid?: number } = {},
): DropPlacement | null {
  const groundY = options.groundY ?? 0;
  const point = placementPoint(ray, groundY);
  if (!point) return null;
  const snapped =
    options.snapGrid && options.snapGrid > 0
      ? { ...snapVec3(point, options.snapGrid), y: groundY }
      : point;
  return { point: snapped, normal: { ...AXIS_Y }, grounded: true };
}

/** Placement on an arbitrary surface plane. */
export function surfacePlacement(
  ray: Ray,
  surfacePoint: Vec3,
  surfaceNormal: Vec3,
): DropPlacement | null {
  const point = rayPlaneIntersect(ray, surfacePoint, surfaceNormal);
  if (!point) return null;
  return {
    point,
    normal: normalizeVec3(surfaceNormal),
    grounded: Math.abs(normalizeVec3(surfaceNormal).y) > 0.99,
  };
}

// Playback / scrub sync helpers (RM-1520, RM-1521) ---------------

export function clampFrame(frame: number, totalFrames: number): number {
  return clampNumber(Math.round(frame), 0, Math.max(0, totalFrames - 1));
}
export function timeAtFrame(frame: number, fps: number): number {
  return fps > 0 ? frame / fps : 0;
}
/** Deterministic frame for a time; loops or clamps at the end. */
export function frameAtTime(
  seconds: number,
  fps: number,
  totalFrames: number,
  loop = false,
): number {
  if (fps <= 0 || totalFrames <= 0) return 0;
  const raw = Math.floor(seconds * fps);
  if (loop) return ((raw % totalFrames) + totalFrames) % totalFrames;
  return clampFrame(raw, totalFrames);
}
/** Scrub by pointer pixels at a pixels-per-frame scale. */
export function scrubByPixels(
  startFrame: number,
  deltaPx: number,
  pxPerFrame: number,
  totalFrames: number,
): number {
  const scale = pxPerFrame > 0 ? pxPerFrame : 1;
  return clampFrame(startFrame + Math.round(deltaPx / scale), totalFrames);
}

// Multi-view layout, focus, quality (RM-1522, RM-1529, RM-1531) --

export interface LayoutView {
  id: string;
  preset: ViewPreset;
}
export function layoutViews(layout: ViewportLayout): LayoutView[] {
  if (layout === "quad") {
    return [
      { id: "perspective", preset: "perspective" },
      { id: "top", preset: "top" },
      { id: "front", preset: "front" },
      { id: "side", preset: "side" },
    ];
  }
  return [{ id: "perspective", preset: "perspective" }];
}

/** Overlays visible now; focus mode hides unrelated helpers. */
export function visibleOverlays(state: ViewportState): OverlayKind[] {
  const overlays = state.overlays.filter(
    (overlay) => overlay !== "grid" || state.gridVisible,
  );
  if (!state.focusMode) return overlays;
  const keep: OverlayKind[] = ["selection", "gizmo", "measurement"];
  return overlays.filter((overlay) => keep.includes(overlay));
}

export interface QualityDescriptor {
  quality: PreviewQuality;
  renderScale: number;
  shadows: boolean;
  postProcessing: boolean;
  debugOverlays: boolean;
}
export function qualityDescriptor(quality: PreviewQuality): QualityDescriptor {
  switch (quality) {
    case "blocking":
      return { quality, renderScale: 0.5, shadows: false, postProcessing: false, debugOverlays: true };
    case "animation":
      return { quality, renderScale: 0.75, shadows: true, postProcessing: false, debugOverlays: true };
    case "lighting":
      return { quality, renderScale: 1, shadows: true, postProcessing: true, debugOverlays: false };
    case "final":
      return { quality, renderScale: 1, shadows: true, postProcessing: true, debugOverlays: false };
  }
}

/** Background/grid/lighting preview configuration (RM-1546). */
export function viewportAppearance(state: ViewportState): {
  background: string;
  gridVisible: boolean;
  lightingPreview: LightingPreview;
} {
  return {
    background: state.background,
    gridVisible: state.gridVisible,
    lightingPreview: state.lightingPreview,
  };
}

// ----------------------------------------------------------------
// 3D blocking acceptance exercise (RM-1544)
// ----------------------------------------------------------------

export interface BlockingNode extends SelectableNode {
  transform: Transform;
}

export interface BlockingStep {
  name: string;
  detail: string;
}

export interface BlockingResult {
  steps: BlockingStep[];
  selectedUid: string | null;
  transforms: Record<string, Transform>;
  boundsByUid: Record<string, Aabb>;
  camera: ViewportCamera;
  state: ViewportState;
  visibility: VisibilityMap;
}

/**
 * End-to-end blocking pass used by tests and the parent
 * screenshot demo: click-select the node under the cursor,
 * gizmo-move it, ground-snap it, frame the selection, save a
 * camera bookmark, and isolate it. Pure: inputs are not
 * mutated, and every step is reported for the demo overlay.
 */
export function blockingExercise(
  nodes: readonly BlockingNode[],
  camera: ViewportCamera = defaultCamera(),
  options: {
    aspect?: number;
    clickNdc?: Vec2;
    moveDelta?: Vec3;
    groundY?: number;
    bookmarkName?: string;
  } = {},
): BlockingResult {
  const aspect = options.aspect ?? 16 / 9;
  const groundY = options.groundY ?? 0;
  const steps: BlockingStep[] = [];
  const transforms: Record<string, Transform> = {};
  const boundsByUid: Record<string, Aabb> = {};
  for (const node of nodes) {
    transforms[node.uid] = cloneTransform(node.transform);
    boundsByUid[node.uid] = {
      min: { ...node.bounds.min },
      max: { ...node.bounds.max },
    };
  }
  let state: ViewportState = { ...defaultViewportState(), camera: cloneCamera(camera) };
  let visibility = defaultVisibility(nodes.map((n) => n.uid));

  if (nodes.length === 0) {
    steps.push({ name: "error", detail: "no nodes to block with" });
    return {
      steps,
      selectedUid: null,
      transforms,
      boundsByUid,
      camera: cloneCamera(camera),
      state,
      visibility,
    };
  }

  // 1. Select by click (nearest projected center).
  const clickNdc =
    options.clickNdc ??
    projectPoint(boundsCenter(nodes[0].bounds), camera, aspect).ndc;
  const selectedUid = clickSelect(nodes, camera, aspect, clickNdc, 0.5);
  steps.push({
    name: "select",
    detail: selectedUid ? `selected ${selectedUid}` : "no node under cursor",
  });
  if (!selectedUid) {
    return {
      steps,
      selectedUid: null,
      transforms,
      boundsByUid,
      camera: cloneCamera(camera),
      state,
      visibility,
    };
  }

  // 2. Gizmo translate in world space around the median pivot.
  const moveDelta = options.moveDelta ?? { x: 1, y: 0.5, z: 0 };
  const pivot = pivotPoint("median", [boundsCenter(boundsByUid[selectedUid])]);
  const moved = applyTransformDelta(
    [transforms[selectedUid]],
    "translate",
    { vector: moveDelta },
    pivot,
    worldBasis(),
  )[0];
  transforms[selectedUid] = moved;
  boundsByUid[selectedUid] = translateBounds(boundsByUid[selectedUid], moveDelta);
  steps.push({
    name: "gizmo-move",
    detail: `moved ${selectedUid} by (${moveDelta.x}, ${moveDelta.y}, ${moveDelta.z})`,
  });

  // 3. Ground snap: base of the bounds rests on the ground.
  const snapDelta = groundSnapDelta(boundsByUid[selectedUid], groundY);
  transforms[selectedUid] = {
    ...transforms[selectedUid],
    position: addVec3(transforms[selectedUid].position, snapDelta),
  };
  boundsByUid[selectedUid] = translateBounds(boundsByUid[selectedUid], snapDelta);
  steps.push({
    name: "ground-snap",
    detail: `base at y=${boundsByUid[selectedUid].min.y}`,
  });

  // 4. Frame the selection.
  const framing = frameSelected(
    [boundsByUid[selectedUid]],
    camera.fovDeg,
    aspect,
  );
  const framedCamera = framing ? applyFraming(camera, framing) : cloneCamera(camera);
  state = { ...state, camera: framedCamera };
  steps.push({
    name: "frame-selected",
    detail: `target (${framedCamera.target.x.toFixed(2)}, ${framedCamera.target.y.toFixed(2)}, ${framedCamera.target.z.toFixed(2)}) distance ${framedCamera.distance.toFixed(2)}`,
  });

  // 5. Camera bookmark for the shot.
  const bookmarkName = options.bookmarkName ?? "blocking";
  state = addBookmark(state, bookmarkName, "blocking", framedCamera);
  steps.push({ name: "bookmark", detail: `saved bookmark ${bookmarkName}` });

  // 6. Isolate the blocked character/prop.
  visibility = isolateNodes(visibility, [selectedUid]);
  steps.push({ name: "isolate", detail: `only ${selectedUid} visible` });

  return {
    steps,
    selectedUid,
    transforms,
    boundsByUid,
    camera: framedCamera,
    state,
    visibility,
  };
}
