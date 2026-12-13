// Plan 3 Domain E pack — E01 Viewport + E02 Scene outliner.
// Pure, DOM-free logic: orbit camera, framing, picking rays,
// gizmo drag math, snapping, marquee + selection model, and
// outliner flatten/filter/cascade. Rendering and real-display
// behaviour remain the user's verdict; this module only proves
// the math and state transitions in unit tests.

export interface Vec3 { x: number; y: number; z: number }
export interface Vec2 { x: number; y: number }
export interface Aabb { min: Vec3; max: Vec3 }

const cz = (v: number): number => (v === 0 ? 0 : v);
export const v3 = (x = 0, y = 0, z = 0): Vec3 => ({ x: cz(x), y: cz(y), z: cz(z) });
export const add3 = (a: Vec3, b: Vec3): Vec3 => v3(a.x + b.x, a.y + b.y, a.z + b.z);
export const sub3 = (a: Vec3, b: Vec3): Vec3 => v3(a.x - b.x, a.y - b.y, a.z - b.z);
export const scale3 = (a: Vec3, s: number): Vec3 => v3(a.x * s, a.y * s, a.z * s);
export const dot3 = (a: Vec3, b: Vec3): number => a.x * b.x + a.y * b.y + a.z * b.z;
export const cross3 = (a: Vec3, b: Vec3): Vec3 =>
  v3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x);
export const len3 = (a: Vec3): number => Math.hypot(a.x, a.y, a.z);
export function norm3(a: Vec3): Vec3 {
  const l = len3(a);
  return l === 0 || !Number.isFinite(l) ? v3() : scale3(a, 1 / l);
}
export const clamp = (v: number, lo: number, hi: number): number =>
  Math.min(hi, Math.max(lo, v));
export const lerp = (a: number, b: number, t: number): number => a + (b - a) * t;

// ----------------------------------------------------------------
// Orbit camera (E01)
// ----------------------------------------------------------------

export interface OrbitCamera {
  target: Vec3;
  /** Radians around world Y; 0 = camera on +Z looking down -Z. */
  yaw: number;
  /** Radians of elevation, clamped away from the poles. */
  pitch: number;
  distance: number;
  fovYDeg: number;
  near: number;
  far: number;
}

export const PITCH_LIMIT = Math.PI / 2 - 0.001;
export const MIN_DISTANCE = 0.05;
export const MAX_DISTANCE = 10000;

export function makeCamera(partial: Partial<OrbitCamera> = {}): OrbitCamera {
  return clampCamera({
    target: partial.target ?? v3(),
    yaw: partial.yaw ?? 0,
    pitch: partial.pitch ?? 0.35,
    distance: partial.distance ?? 8,
    fovYDeg: partial.fovYDeg ?? 50,
    near: partial.near ?? 0.05,
    far: partial.far ?? 1000,
  });
}

export function clampCamera(c: OrbitCamera): OrbitCamera {
  const near = clamp(c.near, 0.001, 100);
  return {
    ...c,
    pitch: clamp(c.pitch, -PITCH_LIMIT, PITCH_LIMIT),
    distance: clamp(c.distance, MIN_DISTANCE, MAX_DISTANCE),
    fovYDeg: clamp(c.fovYDeg, 5, 150),
    near,
    far: Math.max(c.far, near * 2),
  };
}

export function cameraPosition(c: OrbitCamera): Vec3 {
  const cp = Math.cos(c.pitch);
  return add3(c.target, v3(
    Math.sin(c.yaw) * cp * c.distance,
    Math.sin(c.pitch) * c.distance,
    Math.cos(c.yaw) * cp * c.distance,
  ));
}

/** Orthonormal basis: forward points from camera toward target. */
export function cameraBasis(c: OrbitCamera): { forward: Vec3; right: Vec3; up: Vec3 } {
  const forward = norm3(sub3(c.target, cameraPosition(c)));
  const worldUp = Math.abs(forward.y) > 0.999 ? v3(0, 0, 1) : v3(0, 1, 0);
  const right = norm3(cross3(forward, worldUp));
  const up = cross3(right, forward);
  return { forward, right, up };
}

export function orbitBy(c: OrbitCamera, dYaw: number, dPitch: number): OrbitCamera {
  return clampCamera({ ...c, yaw: c.yaw + dYaw, pitch: c.pitch + dPitch });
}

/** Dolly by a multiplicative factor (>1 moves away). */
export function dollyBy(c: OrbitCamera, factor: number): OrbitCamera {
  if (!Number.isFinite(factor) || factor <= 0) return c;
  return clampCamera({ ...c, distance: c.distance * factor });
}

/** Pan in screen space; amount is in pixels, scaled by distance. */
export function panBy(c: OrbitCamera, dxPx: number, dyPx: number, viewportHeightPx: number): OrbitCamera {
  if (viewportHeightPx <= 0) return c;
  const worldPerPx = (2 * c.distance * Math.tan((c.fovYDeg * Math.PI) / 360)) / viewportHeightPx;
  const { right, up } = cameraBasis(c);
  const move = add3(scale3(right, -dxPx * worldPerPx), scale3(up, dyPx * worldPerPx));
  return { ...c, target: add3(c.target, move) };
}

export type NamedView = "front" | "back" | "left" | "right" | "top" | "bottom" | "perspective";
export function namedView(c: OrbitCamera, view: NamedView): OrbitCamera {
  const angles: Record<NamedView, [number, number]> = {
    front: [0, 0], back: [Math.PI, 0], right: [Math.PI / 2, 0],
    left: [-Math.PI / 2, 0], top: [0, PITCH_LIMIT], bottom: [0, -PITCH_LIMIT],
    perspective: [Math.PI / 4, 0.6],
  };
  const [yaw, pitch] = angles[view];
  return clampCamera({ ...c, yaw, pitch });
}

// ----------------------------------------------------------------
// Framing + bounds
// ----------------------------------------------------------------

export function aabbCenter(b: Aabb): Vec3 {
  return scale3(add3(b.min, b.max), 0.5);
}
export function aabbSize(b: Aabb): Vec3 {
  return sub3(b.max, b.min);
}
export function aabbRadius(b: Aabb): number {
  return len3(aabbSize(b)) / 2;
}
export function unionAabb(a: Aabb, b: Aabb): Aabb {
  return {
    min: v3(Math.min(a.min.x, b.min.x), Math.min(a.min.y, b.min.y), Math.min(a.min.z, b.min.z)),
    max: v3(Math.max(a.max.x, b.max.x), Math.max(a.max.y, b.max.y), Math.max(a.max.z, b.max.z)),
  };
}
export function unionAll(boxes: readonly Aabb[]): Aabb | null {
  if (boxes.length === 0) return null;
  return boxes.reduce(unionAabb);
}

/** Distance so a sphere of `radius` fits both fov axes, with margin. */
export function fitDistance(radius: number, fovYDeg: number, aspect: number, margin = 1.1): number {
  const r = Math.max(radius, 0.001);
  const halfY = (clamp(fovYDeg, 5, 150) * Math.PI) / 360;
  const halfX = Math.atan(Math.tan(halfY) * Math.max(aspect, 0.01));
  return (r * margin) / Math.sin(Math.min(halfY, halfX));
}

export function frameBounds(c: OrbitCamera, bounds: Aabb, aspect: number, margin = 1.1): OrbitCamera {
  return clampCamera({
    ...c,
    target: aabbCenter(bounds),
    distance: fitDistance(aabbRadius(bounds), c.fovYDeg, aspect, margin),
  });
}

// ----------------------------------------------------------------
// Picking rays
// ----------------------------------------------------------------

export interface Ray { origin: Vec3; dir: Vec3 }

/** NDC in [-1,1], y up. Returns a normalized world ray. */
export function rayFromNdc(c: OrbitCamera, ndc: Vec2, aspect: number): Ray {
  const { forward, right, up } = cameraBasis(c);
  const tanHalf = Math.tan((c.fovYDeg * Math.PI) / 360);
  const dir = norm3(add3(
    add3(forward, scale3(right, ndc.x * tanHalf * Math.max(aspect, 0.01))),
    scale3(up, ndc.y * tanHalf),
  ));
  return { origin: cameraPosition(c), dir };
}

export function pixelToNdc(px: Vec2, width: number, height: number): Vec2 {
  return {
    x: width > 0 ? (px.x / width) * 2 - 1 : 0,
    y: height > 0 ? 1 - (px.y / height) * 2 : 0,
  };
}

/** Slab test. Returns entry distance (>=0) or null on miss/behind. */
export function rayAabb(ray: Ray, box: Aabb): number | null {
  let tMin = 0;
  let tMax = Infinity;
  const axes = ["x", "y", "z"] as const;
  for (const ax of axes) {
    const o = ray.origin[ax];
    const d = ray.dir[ax];
    if (Math.abs(d) < 1e-12) {
      if (o < box.min[ax] || o > box.max[ax]) return null;
    } else {
      let t1 = (box.min[ax] - o) / d;
      let t2 = (box.max[ax] - o) / d;
      if (t1 > t2) [t1, t2] = [t2, t1];
      tMin = Math.max(tMin, t1);
      tMax = Math.min(tMax, t2);
      if (tMin > tMax) return null;
    }
  }
  return tMin;
}

export interface PickCandidate { id: string; bounds: Aabb }
export function pickNearest(ray: Ray, candidates: readonly PickCandidate[]): { id: string; distance: number } | null {
  let best: { id: string; distance: number } | null = null;
  for (const cand of candidates) {
    const t = rayAabb(ray, cand.bounds);
    if (t !== null && (best === null || t < best.distance)) best = { id: cand.id, distance: t };
  }
  return best;
}

/** Intersect ray with a horizontal plane y = planeY. */
export function rayGroundPlane(ray: Ray, planeY = 0): Vec3 | null {
  if (Math.abs(ray.dir.y) < 1e-9) return null;
  const t = (planeY - ray.origin.y) / ray.dir.y;
  if (t < 0) return null;
  return add3(ray.origin, scale3(ray.dir, t));
}

// ----------------------------------------------------------------
// Gizmo drag math
// ----------------------------------------------------------------

export type GizmoMode = "translate" | "rotate" | "scale";
export type GizmoAxis = "x" | "y" | "z" | "xy" | "yz" | "xz" | "free";
export const AXIS_VECTORS: Record<"x" | "y" | "z", Vec3> = {
  x: v3(1, 0, 0), y: v3(0, 1, 0), z: v3(0, 0, 1),
};

/**
 * Parameter along the axis line (origin + t*axis) closest to the
 * pointer ray — the standard translate-gizmo drag solution.
 * Returns null when ray and axis are near-parallel.
 */
export function axisDragParam(ray: Ray, origin: Vec3, axis: Vec3): number | null {
  const a = norm3(axis);
  const w0 = sub3(origin, ray.origin);
  const b = dot3(a, ray.dir);
  const denom = 1 - b * b;
  if (Math.abs(denom) < 1e-8) return null;
  const d = dot3(a, w0);
  const e = dot3(ray.dir, w0);
  return (b * e - d) / denom;
}

export function translateAlongAxis(start: Vec3, axis: Vec3, startParam: number, nowParam: number): Vec3 {
  return add3(start, scale3(norm3(axis), nowParam - startParam));
}

/** Signed angle (radians) of a point around `center` in the plane
 *  perpendicular to `axis`, measured from `reference`. */
export function angleAroundAxis(point: Vec3, center: Vec3, axis: Vec3, reference: Vec3): number {
  const a = norm3(axis);
  const ref = norm3(sub3(reference, scale3(a, dot3(reference, a))));
  const rel = sub3(point, center);
  const proj = norm3(sub3(rel, scale3(a, dot3(rel, a))));
  if (len3(ref) === 0 || len3(proj) === 0) return 0;
  const sin = dot3(cross3(ref, proj), a);
  const cos = clamp(dot3(ref, proj), -1, 1);
  return Math.atan2(sin, cos);
}

/** Uniform scale factor from radial drag distance, clamped sane. */
export function scaleFactorFromDrag(startDist: number, nowDist: number): number {
  if (startDist <= 1e-9) return 1;
  return clamp(nowDist / startDist, 0.01, 100);
}

// ----------------------------------------------------------------
// Snapping
// ----------------------------------------------------------------

export function snapValue(value: number, step: number, enabled = true): number {
  if (!enabled || step <= 0 || !Number.isFinite(value)) return value;
  return cz(Math.round(value / step) * step);
}
export function snapVec3(value: Vec3, step: number, enabled = true): Vec3 {
  return v3(snapValue(value.x, step, enabled), snapValue(value.y, step, enabled), snapValue(value.z, step, enabled));
}
export function snapAngleDeg(deg: number, stepDeg = 15, enabled = true): number {
  return snapValue(deg, stepDeg, enabled);
}
/** Snap only when within `threshold` of a step multiple (soft snap). */
export function softSnap(value: number, step: number, threshold: number): number {
  if (step <= 0) return value;
  const snapped = Math.round(value / step) * step;
  return Math.abs(snapped - value) <= threshold ? cz(snapped) : value;
}

// ----------------------------------------------------------------
// Marquee + selection model
// ----------------------------------------------------------------

export interface Rect { x0: number; y0: number; x1: number; y1: number }
export function normalizeRect(a: Vec2, b: Vec2): Rect {
  return {
    x0: Math.min(a.x, b.x), y0: Math.min(a.y, b.y),
    x1: Math.max(a.x, b.x), y1: Math.max(a.y, b.y),
  };
}
export function rectContains(r: Rect, p: Vec2): boolean {
  return p.x >= r.x0 && p.x <= r.x1 && p.y >= r.y0 && p.y <= r.y1;
}
export function rectIntersects(a: Rect, b: Rect): boolean {
  return a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1;
}
export function marqueeSelect<T extends { id: string; screen: Vec2 }>(
  items: readonly T[], rect: Rect,
): string[] {
  return items.filter((i) => rectContains(rect, i.screen)).map((i) => i.id);
}

export interface Selection { ids: readonly string[]; anchor: string | null }
export const emptySelection: Selection = { ids: [], anchor: null };

export type ClickMode = "replace" | "toggle" | "add" | "range";
export function applyClick(
  sel: Selection, orderedIds: readonly string[], id: string, mode: ClickMode,
): Selection {
  if (!orderedIds.includes(id)) return sel;
  switch (mode) {
    case "replace":
      return { ids: [id], anchor: id };
    case "add":
      return sel.ids.includes(id) ? sel : { ids: [...sel.ids, id], anchor: id };
    case "toggle":
      return sel.ids.includes(id)
        ? { ids: sel.ids.filter((x) => x !== id), anchor: sel.anchor }
        : { ids: [...sel.ids, id], anchor: id };
    case "range": {
      const anchor = sel.anchor ?? id;
      const i = orderedIds.indexOf(anchor);
      const j = orderedIds.indexOf(id);
      if (i < 0) return { ids: [id], anchor: id };
      const [lo, hi] = i <= j ? [i, j] : [j, i];
      return { ids: orderedIds.slice(lo, hi + 1), anchor };
    }
  }
}
export const selectAll = (orderedIds: readonly string[]): Selection =>
  ({ ids: [...orderedIds], anchor: orderedIds[0] ?? null });
export const invertSelection = (sel: Selection, orderedIds: readonly string[]): Selection =>
  ({ ids: orderedIds.filter((id) => !sel.ids.includes(id)), anchor: sel.anchor });
/** Drop ids that no longer exist (after delete / scene switch). */
export function pruneSelection(sel: Selection, existing: ReadonlySet<string>): Selection {
  return {
    ids: sel.ids.filter((id) => existing.has(id)),
    anchor: sel.anchor !== null && existing.has(sel.anchor) ? sel.anchor : null,
  };
}

// ----------------------------------------------------------------
// Outliner (E02)
// ----------------------------------------------------------------

export interface OutlinerNode {
  id: string;
  name: string;
  kind: string;
  children: readonly OutlinerNode[];
  visible?: boolean;
  locked?: boolean;
}

export interface OutlinerRow {
  id: string; name: string; kind: string; depth: number;
  hasChildren: boolean; expanded: boolean;
  effectivelyVisible: boolean; effectivelyLocked: boolean;
}

export function flattenOutliner(
  roots: readonly OutlinerNode[], expanded: ReadonlySet<string>,
): OutlinerRow[] {
  const rows: OutlinerRow[] = [];
  const walk = (nodes: readonly OutlinerNode[], depth: number, parentVis: boolean, parentLock: boolean): void => {
    for (const n of nodes) {
      const vis = parentVis && n.visible !== false;
      const lock = parentLock || n.locked === true;
      const isOpen = expanded.has(n.id);
      rows.push({
        id: n.id, name: n.name, kind: n.kind, depth,
        hasChildren: n.children.length > 0, expanded: isOpen,
        effectivelyVisible: vis, effectivelyLocked: lock,
      });
      if (isOpen) walk(n.children, depth + 1, vis, lock);
    }
  };
  walk(roots, 0, true, false);
  return rows;
}

/** Ids of nodes matching query (name/kind, case-insensitive) plus
 *  all their ancestors, so a filtered tree keeps context. */
export function outlinerFilterIds(roots: readonly OutlinerNode[], query: string): Set<string> {
  const q = query.trim().toLowerCase();
  const keep = new Set<string>();
  if (q === "") {
    const all = (nodes: readonly OutlinerNode[]): void => {
      for (const n of nodes) { keep.add(n.id); all(n.children); }
    };
    all(roots);
    return keep;
  }
  const walk = (n: OutlinerNode, ancestors: string[]): void => {
    if (n.name.toLowerCase().includes(q) || n.kind.toLowerCase().includes(q)) {
      keep.add(n.id);
      for (const a of ancestors) keep.add(a);
    }
    for (const c of n.children) walk(c, [...ancestors, n.id]);
  };
  for (const r of roots) walk(r, []);
  return keep;
}

export function findNode(roots: readonly OutlinerNode[], id: string): OutlinerNode | null {
  for (const n of roots) {
    if (n.id === id) return n;
    const hit = findNode(n.children, id);
    if (hit) return hit;
  }
  return null;
}

/** Path of ids from a root down to `id` (inclusive), or null. */
export function nodePath(roots: readonly OutlinerNode[], id: string): string[] | null {
  for (const n of roots) {
    if (n.id === id) return [n.id];
    const sub = nodePath(n.children, id);
    if (sub) return [n.id, ...sub];
  }
  return null;
}

/** True if `candidate` is `id` itself or inside its subtree —
 *  reparenting there would create a cycle. */
export function isInSubtree(roots: readonly OutlinerNode[], id: string, candidate: string): boolean {
  const path = nodePath(roots, candidate);
  return path !== null && path.includes(id);
}

export function countNodes(roots: readonly OutlinerNode[]): number {
  return roots.reduce((sum, n) => sum + 1 + countNodes(n.children), 0);
}

/** Group sibling rows by kind, preserving first-seen kind order. */
export function groupByKind<T extends { kind: string }>(rows: readonly T[]): { kind: string; rows: T[] }[] {
  const groups = new Map<string, T[]>();
  for (const r of rows) {
    const g = groups.get(r.kind);
    if (g) g.push(r); else groups.set(r.kind, [r]);
  }
  return [...groups.entries()].map(([kind, rs]) => ({ kind, rows: rs }));
}
