import type {
  NodeComponent,
  NodeKind,
  SceneNode,
  Transform,
  Vec3,
} from "./types";

// Wave 9 editor mirror of rm-core::world's deterministic scene
// graph semantics. This is intentionally a view/math mirror, not
// a second authority: Rust validates and evaluates authoritatively
// for rendering, picking, bounds and prefab expansion. The editor
// tree shows authored nodes only; prefab instances are not expanded
// here (their template lives in project.prefabs).

export interface NormalizedSceneNode extends SceneNode {
  uid: string;
  parent: string | null;
  order: number;
  transform: Transform;
  pivot: Vec3;
  visible: boolean;
  selectable: boolean;
  locked: boolean;
  render_enabled: boolean;
  layers: string[];
  tags: string[];
  metadata: Record<string, string>;
  components: NodeComponent[];
}

export interface NodeTreeRow {
  node: NormalizedSceneNode;
  depth: number;
  parentUid: string | null;
  childCount: number;
}

const ZERO: Vec3 = { x: 0, y: 0, z: 0 };
const ONE: Vec3 = { x: 1, y: 1, z: 1 };

export function identityTransform(): Transform {
  return {
    position: { ...ZERO },
    rotation_euler_deg: { ...ZERO },
    scale: { ...ONE },
  };
}

export function normalizeNode(node: SceneNode): NormalizedSceneNode {
  return {
    ...node,
    uid: node.uid ?? "",
    parent: node.parent ?? null,
    order: node.order ?? 0,
    transform: node.transform
      ? {
          position: { ...node.transform.position },
          rotation_euler_deg: { ...node.transform.rotation_euler_deg },
          scale: { ...node.transform.scale },
        }
      : identityTransform(),
    pivot: node.pivot ? { ...node.pivot } : { ...ZERO },
    visible: node.visible ?? true,
    selectable: node.selectable ?? true,
    locked: node.locked ?? false,
    render_enabled: node.render_enabled ?? true,
    layers: [...(node.layers ?? [])],
    tags: [...(node.tags ?? [])],
    metadata: { ...(node.metadata ?? {}) },
    components: [...(node.components ?? [])],
  };
}

export function nodeKindName(kind: NodeKind): string {
  if (kind === "Group") return "group";
  const key = Object.keys(kind)[0] ?? "unknown";
  return key
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .toLowerCase();
}

export function nodeKindLabel(kind: NodeKind): string {
  const labels: Record<string, string> = {
    group: "Group",
    mesh: "Mesh",
    instanced_mesh: "Instanced mesh",
    camera: "Camera",
    light: "Light",
    rig: "Rig",
    character: "Character",
    particle: "Particle",
    audio: "Audio",
    overlay: "Overlay",
    text: "Text",
    sprite: "Sprite",
    curve: "Curve",
    environment: "Environment",
    terrain: "Terrain",
    physics: "Physics",
    scene_ref: "Scene ref",
    prefab_instance: "Prefab",
  };
  return labels[nodeKindName(kind)] ?? nodeKindName(kind);
}

export function componentKindName(component: NodeComponent): string {
  return (Object.keys(component)[0] ?? "unknown").toLowerCase();
}

function nodeIdentity(node: NormalizedSceneNode): string {
  return node.uid || node.name;
}

function compareNodes(a: NormalizedSceneNode, b: NormalizedSceneNode): number {
  if (a.order !== b.order) return a.order - b.order;
  const byName = a.name.localeCompare(b.name);
  if (byName !== 0) return byName;
  return nodeIdentity(a).localeCompare(nodeIdentity(b));
}

/**
 * Flatten authored nodes in rm-core's deterministic DFS order.
 * Parent references may be UID or unique name. Orphans and cycle
 * members are appended as roots in sibling order rather than being
 * dropped, so invalid data remains visible for repair; Rust still
 * rejects it authoritatively.
 */
export function flattenNodeTree(nodes: SceneNode[]): NodeTreeRow[] {
  const normalized = nodes.map(normalizeNode);
  const byIdentity = new Map<string, NormalizedSceneNode>();
  for (const node of normalized) {
    if (node.uid) byIdentity.set(node.uid, node);
    if (!byIdentity.has(node.name)) byIdentity.set(node.name, node);
  }
  const children = new Map<string, NormalizedSceneNode[]>();
  const roots: NormalizedSceneNode[] = [];
  for (const node of normalized) {
    const parent = node.parent ? byIdentity.get(node.parent) : undefined;
    if (!parent || parent === node) {
      roots.push(node);
    } else {
      const key = nodeIdentity(parent);
      const list = children.get(key) ?? [];
      list.push(node);
      children.set(key, list);
    }
  }
  roots.sort(compareNodes);
  for (const list of children.values()) list.sort(compareNodes);

  const rows: NodeTreeRow[] = [];
  const seen = new Set<string>();
  const visit = (
    node: NormalizedSceneNode,
    depth: number,
    parentUid: string | null,
  ): void => {
    const identity = nodeIdentity(node);
    if (seen.has(identity)) return;
    seen.add(identity);
    const childList = children.get(identity) ?? [];
    rows.push({ node, depth, parentUid, childCount: childList.length });
    for (const child of childList) {
      visit(child, depth + 1, node.uid || node.name);
    }
  };
  for (const root of roots) visit(root, 0, null);
  // Cycle members have parents but no reachable root. Surface them
  // deterministically instead of hiding authored data.
  for (const node of [...normalized].sort(compareNodes)) {
    if (!seen.has(nodeIdentity(node))) visit(node, 0, null);
  }
  return rows;
}

/**
 * Tag filter for the hierarchy. Empty filter shows every row. A
 * non-empty filter keeps matching nodes plus their ancestors, so
 * nesting context remains visible.
 */
export function filterNodeTreeByTag(
  rows: NodeTreeRow[],
  filter: string,
): NodeTreeRow[] {
  const needle = filter.trim().toLowerCase();
  if (!needle) return rows;
  const keep = new Set<string>();
  const byIdentity = new Map(rows.map((row) => [nodeIdentity(row.node), row]));
  for (const row of rows) {
    const matches =
      row.node.tags.some((tag) => tag.toLowerCase().includes(needle)) ||
      row.node.name.toLowerCase().includes(needle) ||
      nodeKindName(row.node.kind).includes(needle);
    if (!matches) continue;
    let current: NodeTreeRow | undefined = row;
    while (current) {
      keep.add(nodeIdentity(current.node));
      current = current.parentUid
        ? byIdentity.get(current.parentUid)
        : undefined;
    }
  }
  return rows.filter((row) => keep.has(nodeIdentity(row.node)));
}

export function subtreeUids(nodes: SceneNode[], rootUid: string): Set<string> {
  const rows = flattenNodeTree(nodes);
  const result = new Set<string>();
  let rootDepth: number | null = null;
  for (const row of rows) {
    if (rootDepth === null) {
      if (row.node.uid === rootUid || row.node.name === rootUid) {
        rootDepth = row.depth;
        result.add(row.node.uid || row.node.name);
      }
      continue;
    }
    if (row.depth <= rootDepth) break;
    result.add(row.node.uid || row.node.name);
  }
  return result;
}

// Column-major Mat4, matching rm-core/rm-render/WGSL layout.
// multiply(a, b) applies b first.
export type Mat4 = number[];

export function matIdentity(): Mat4 {
  return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
}

export function matMultiply(a: Mat4, b: Mat4): Mat4 {
  const out = new Array<number>(16).fill(0);
  for (let col = 0; col < 4; col += 1) {
    for (let row = 0; row < 4; row += 1) {
      let sum = 0;
      for (let k = 0; k < 4; k += 1) {
        sum += a[k * 4 + row] * b[col * 4 + k];
      }
      out[col * 4 + row] = sum;
    }
  }
  return out;
}

function matTranslation(v: Vec3): Mat4 {
  const m = matIdentity();
  m[12] = v.x;
  m[13] = v.y;
  m[14] = v.z;
  return m;
}

function matScale(v: Vec3): Mat4 {
  const m = matIdentity();
  m[0] = v.x;
  m[5] = v.y;
  m[10] = v.z;
  return m;
}

function rotationX(degrees: number): Mat4 {
  const rad = (degrees * Math.PI) / 180;
  const s = Math.sin(rad);
  const c = Math.cos(rad);
  return [1, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0, 0, 0, 1];
}

function rotationY(degrees: number): Mat4 {
  const rad = (degrees * Math.PI) / 180;
  const s = Math.sin(rad);
  const c = Math.cos(rad);
  return [c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0, 0, 0, 0, 1];
}

function rotationZ(degrees: number): Mat4 {
  const rad = (degrees * Math.PI) / 180;
  const s = Math.sin(rad);
  const c = Math.cos(rad);
  return [c, s, 0, 0, -s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
}

/** T * Rz * Ry * Rx * S, then pivot T(-pivot), as in rm-core. */
export function matFromTransform(transform: Transform, pivot: Vec3 = ZERO): Mat4 {
  const local = matMultiply(
    matMultiply(
      matMultiply(
        matMultiply(
          matTranslation(transform.position),
          rotationZ(transform.rotation_euler_deg.z),
        ),
        rotationY(transform.rotation_euler_deg.y),
      ),
      rotationX(transform.rotation_euler_deg.x),
    ),
    matScale(transform.scale),
  );
  if (pivot.x === 0 && pivot.y === 0 && pivot.z === 0) return local;
  return matMultiply(
    local,
    matTranslation({ x: -pivot.x, y: -pivot.y, z: -pivot.z }),
  );
}

export function matTransformPoint(m: Mat4, p: Vec3): Vec3 {
  const w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
  const invW = w === 0 ? 1 : 1 / w;
  return {
    x: (m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12]) * invW,
    y: (m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13]) * invW,
    z: (m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14]) * invW,
  };
}

export function matTranslationPart(m: Mat4): Vec3 {
  return { x: m[12], y: m[13], z: m[14] };
}

/**
 * Decompose a TRS matrix for inspector readout. Returns null for
 * singular/sheared bases instead of silently approximating, mirroring
 * rm-core's tolerance validation.
 */
export function matDecompose(m: Mat4, tolerance = 1e-4): Transform | null {
  if (!m.every(Number.isFinite)) return null;
  const col = (c: number): Vec3 => ({ x: m[c * 4], y: m[c * 4 + 1], z: m[c * 4 + 2] });
  const length = (v: Vec3) => Math.hypot(v.x, v.y, v.z);
  const dot = (a: Vec3, b: Vec3) => a.x * b.x + a.y * b.y + a.z * b.z;
  const cross = (a: Vec3, b: Vec3): Vec3 => ({
    x: a.y * b.z - a.z * b.y,
    y: a.z * b.x - a.x * b.z,
    z: a.x * b.y - a.y * b.x,
  });
  const cx = col(0);
  const cy = col(1);
  const cz = col(2);
  const scale = { x: length(cx), y: length(cy), z: length(cz) };
  if (scale.x <= tolerance || scale.y <= tolerance || scale.z <= tolerance) {
    return null;
  }
  if (dot(cx, cross(cy, cz)) < 0) scale.x = -scale.x;
  const bx = { x: cx.x / scale.x, y: cx.y / scale.x, z: cx.z / scale.x };
  const by = { x: cy.x / scale.y, y: cy.y / scale.y, z: cy.z / scale.y };
  const bz = { x: cz.x / scale.z, y: cz.y / scale.z, z: cz.z / scale.z };
  if (
    Math.abs(dot(bx, by)) > Math.max(tolerance, 1e-4) ||
    Math.abs(dot(bx, bz)) > Math.max(tolerance, 1e-4) ||
    Math.abs(dot(by, bz)) > Math.max(tolerance, 1e-4)
  ) {
    return null;
  }
  const basis = [bx, by, bz];
  const r = (row: number, c: number) => [basis[c].x, basis[c].y, basis[c].z][row];
  const sy = Math.max(-1, Math.min(1, -r(2, 0)));
  const y = Math.asin(sy);
  let x: number;
  let z: number;
  if (Math.abs(Math.cos(y)) > 1e-4) {
    x = Math.atan2(r(2, 1), r(2, 2));
    z = Math.atan2(r(1, 0), r(0, 0));
  } else {
    x = Math.atan2(-r(1, 2), r(1, 1));
    z = 0;
  }
  const deg = (rad: number) => (rad * 180) / Math.PI;
  return {
    position: matTranslationPart(m),
    rotation_euler_deg: { x: deg(x), y: deg(y), z: deg(z) },
    scale,
  };
}

export interface EvaluatedEditorNode {
  node: NormalizedSceneNode;
  depth: number;
  parentUid: string | null;
  worldMatrix: Mat4;
  worldTransform: Transform | null;
  worldPosition: Vec3;
  effectiveVisible: boolean;
  effectiveRenderEnabled: boolean;
  effectiveSelectable: boolean;
  effectiveLocked: boolean;
}

/**
 * Authored-node world evaluation for hierarchy/inspector readouts.
 * Animation tracks and prefab expansion are deliberately not mirrored
 * here; Rust evaluation remains authoritative for those.
 */
export function evaluateEditorNodes(nodes: SceneNode[]): EvaluatedEditorNode[] {
  const rows = flattenNodeTree(nodes);
  const byIdentity = new Map<string, EvaluatedEditorNode>();
  const out: EvaluatedEditorNode[] = [];
  for (const row of rows) {
    const parent = row.parentUid ? byIdentity.get(row.parentUid) : undefined;
    const local = matFromTransform(row.node.transform, row.node.pivot);
    const worldMatrix = parent ? matMultiply(parent.worldMatrix, local) : local;
    const evaluated: EvaluatedEditorNode = {
      node: row.node,
      depth: row.depth,
      parentUid: row.parentUid,
      worldMatrix,
      worldTransform: matDecompose(worldMatrix),
      worldPosition: matTranslationPart(worldMatrix),
      effectiveVisible: row.node.visible && (parent?.effectiveVisible ?? true),
      effectiveRenderEnabled:
        row.node.render_enabled && (parent?.effectiveRenderEnabled ?? true),
      effectiveSelectable:
        row.node.selectable && (parent?.effectiveSelectable ?? true),
      effectiveLocked: row.node.locked || (parent?.effectiveLocked ?? false),
    };
    byIdentity.set(nodeIdentity(row.node), evaluated);
    out.push(evaluated);
  }
  return out;
}

export function formatVec3(v: Vec3): string {
  const fmt = (n: number) => {
    const rounded = Math.round(n * 1000) / 1000;
    return Object.is(rounded, -0) ? "0" : String(rounded);
  };
  return `(${fmt(v.x)}, ${fmt(v.y)}, ${fmt(v.z)})`;
}
