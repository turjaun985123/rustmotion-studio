import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { applyEditDemo } from "./edits";
import {
  evaluateEditorNodes,
  filterNodeTreeByTag,
  flattenNodeTree,
  matDecompose,
  matFromTransform,
  matTransformPoint,
  nodeKindLabel,
  nodeKindName,
  subtreeUids,
} from "./nodes";
import type { SceneNode, Transform } from "./types";

function transform(
  position: [number, number, number],
  rotation: [number, number, number] = [0, 0, 0],
  scale: [number, number, number] = [1, 1, 1],
): Transform {
  return {
    position: { x: position[0], y: position[1], z: position[2] },
    rotation_euler_deg: { x: rotation[0], y: rotation[1], z: rotation[2] },
    scale: { x: scale[0], y: scale[1], z: scale[2] },
  };
}

const nodes: SceneNode[] = [
  {
    uid: "node-child-b",
    name: "child-b",
    kind: { Mesh: { geometry: "Sphere" } },
    parent: "set",
    order: 2,
    tags: ["prop"],
    transform: transform([0, 1, 0]),
  },
  {
    uid: "node-set",
    name: "set",
    kind: "Group",
    order: 0,
    tags: ["stage"],
    transform: transform([1, 0, 0], [0, 90, 0]),
  },
  {
    uid: "node-child-a",
    name: "child-a",
    kind: { Light: { light: "Point", intensity: 2 } },
    parent: "node-set",
    order: 1,
    tags: ["hero", "glow"],
    transform: transform([2, 0, 0]),
  },
  {
    uid: "node-hidden",
    name: "hidden-crate",
    kind: { Mesh: { geometry: "Cube" } },
    parent: "node-set",
    order: 3,
    visible: false,
    tags: ["prop"],
  },
  {
    uid: "node-camera",
    name: "main-camera",
    kind: { Camera: { active: true, shot: "wide" } },
    order: 1,
    locked: true,
  },
];

describe("node tree mirror", () => {
  it("flattens in deterministic sibling order with parent names resolved", () => {
    const rows = flattenNodeTree(nodes);
    expect(rows.map((row) => [row.node.name, row.depth])).toEqual([
      ["set", 0],
      ["child-a", 1],
      ["child-b", 1],
      ["hidden-crate", 1],
      ["main-camera", 0],
    ]);
    expect(rows[0].childCount).toBe(3);
  });

  it("filters by tag while retaining ancestors", () => {
    const rows = flattenNodeTree(nodes);
    expect(
      filterNodeTreeByTag(rows, "hero").map((row) => row.node.name),
    ).toEqual(["set", "child-a"]);
    expect(
      filterNodeTreeByTag(rows, "prop").map((row) => row.node.name),
    ).toEqual(["set", "child-b", "hidden-crate"]);
    expect(filterNodeTreeByTag(rows, "")).toHaveLength(rows.length);
  });

  it("collects subtree UIDs for parent-selector exclusion", () => {
    expect([...subtreeUids(nodes, "node-set")].sort()).toEqual([
      "node-child-a",
      "node-child-b",
      "node-hidden",
      "node-set",
    ]);
  });

  it("names kinds like rm-core", () => {
    expect(nodeKindName("Group")).toBe("group");
    expect(nodeKindName({ SceneRef: { target_scene: "stage" } })).toBe(
      "scene_ref",
    );
    expect(
      nodeKindLabel({ PrefabInstance: { prefab: "lamp" } }),
    ).toBe("Prefab");
  });
});

describe("node transform mirror", () => {
  it("composes parent rotation into child world position", () => {
    const evaluated = evaluateEditorNodes(nodes);
    const child = evaluated.find((entry) => entry.node.name === "child-a");
    expect(child).toBeDefined();
    // Parent at x=1 rotated +90° about Y: local +X maps to world -Z.
    expect(child?.worldPosition.x).toBeCloseTo(1, 6);
    expect(child?.worldPosition.y).toBeCloseTo(0, 6);
    expect(child?.worldPosition.z).toBeCloseTo(-2, 6);
    expect(child?.effectiveVisible).toBe(true);
  });

  it("propagates effective visibility and lock state", () => {
    const evaluated = evaluateEditorNodes([
      {
        uid: "root",
        name: "root",
        kind: "Group",
        visible: false,
        locked: true,
      },
      {
        uid: "leaf",
        name: "leaf",
        kind: { Mesh: { geometry: "Cube" } },
        parent: "root",
      },
    ]);
    expect(evaluated[1].effectiveVisible).toBe(false);
    expect(evaluated[1].effectiveLocked).toBe(true);
    expect(evaluated[1].node.visible).toBe(true);
  });

  it("applies pivot so the pivot point lands on position", () => {
    const matrix = matFromTransform(transform([3, 2, 1], [0, 0, 90]), {
      x: 1,
      y: 0,
      z: 0,
    });
    const point = matTransformPoint(matrix, { x: 1, y: 0, z: 0 });
    expect(point.x).toBeCloseTo(3, 6);
    expect(point.y).toBeCloseTo(2, 6);
    expect(point.z).toBeCloseTo(1, 6);
  });

  it("decomposes TRS and rejects shear", () => {
    const source = transform([1, 2, 3], [10, 20, 30], [2, 3, 4]);
    const decomposed = matDecompose(matFromTransform(source));
    expect(decomposed?.position).toEqual(source.position);
    expect(decomposed?.rotation_euler_deg.x).toBeCloseTo(10, 5);
    expect(decomposed?.rotation_euler_deg.y).toBeCloseTo(20, 5);
    expect(decomposed?.rotation_euler_deg.z).toBeCloseTo(30, 5);
    expect(decomposed?.scale.x).toBeCloseTo(2, 6);
    expect(decomposed?.scale.y).toBeCloseTo(3, 6);
    expect(decomposed?.scale.z).toBeCloseTo(4, 6);

    const shear = matFromTransform(transform([0, 0, 0]));
    shear[4] = 0.5;
    expect(matDecompose(shear)).toBeNull();
  });
});

describe("demo scene graph and edit mirror", () => {
  it("bundles a nested tagged tree with a prefab instance", () => {
    const scene = demoProject.scenes?.[0];
    expect(scene?.nodes?.length).toBeGreaterThanOrEqual(8);
    expect(demoProject.prefabs?.map((prefab) => prefab.id)).toEqual(["lamp"]);
    const rows = flattenNodeTree(scene?.nodes ?? []);
    expect(rows.map((row) => row.node.name)).toContain("lamp-demo");
    expect(
      filterNodeTreeByTag(rows, "hero").map((row) => row.node.name),
    ).toContain("lantern-node");
    expect(scene?.active_layers).toEqual(["render:main"]);
  });

  it("applies node flag edits inside the scene and refreshes the mirror", () => {
    const next = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: { type: "setNodeFlags", uid: "node-lantern", visible: false },
    });
    expect(
      next.scenes?.[0].nodes?.find((node) => node.uid === "node-lantern")
        ?.visible,
    ).toBe(false);
    expect(next.nodes?.find((node) => node.uid === "node-lantern")?.visible).toBe(
      false,
    );
  });

  it("rejects reparent cycles and locked-node edits until unlocked", () => {
    expect(() =>
      applyEditDemo(demoProject, {
        type: "inScene",
        scene: 0,
        edit: {
          type: "reparentNode",
          uid: "node-set",
          parent: "node-lantern",
        },
      }),
    ).toThrow(/world_cycle/);
    expect(() =>
      applyEditDemo(demoProject, {
        type: "inScene",
        scene: 0,
        edit: { type: "renameNode", uid: "node-plinth", name: "plinth-2" },
      }),
    ).toThrow(/locked/);
    const unlocked = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: { type: "setNodeFlags", uid: "node-plinth", locked: false },
    });
    const renamed = applyEditDemo(unlocked, {
      type: "inScene",
      scene: 0,
      edit: { type: "renameNode", uid: "node-plinth", name: "plinth-2" },
    });
    expect(
      renamed.scenes?.[0].nodes?.find((node) => node.uid === "node-plinth")
        ?.name,
    ).toBe("plinth-2");
  });

  it("groups, instantiates prefabs and refuses deleting referenced prefabs", () => {
    const grouped = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: {
        type: "groupNodes",
        uids: ["node-lantern", "node-fox"],
        name: "hero-group",
      },
    });
    const group = grouped.scenes?.[0].nodes?.find(
      (node) => node.name === "hero-group",
    );
    expect(group?.kind).toBe("Group");
    expect(
      grouped.scenes?.[0].nodes?.find((node) => node.uid === "node-fox")
        ?.parent,
    ).toBe(group?.uid);

    const instantiated = applyEditDemo(grouped, {
      type: "inScene",
      scene: 0,
      edit: {
        type: "instantiatePrefab",
        prefab: "lamp",
        name: "lamp-second",
        parent: "node-set",
      },
    });
    expect(
      instantiated.scenes?.[0].nodes?.some(
        (node) => node.name === "lamp-second",
      ),
    ).toBe(true);
    expect(() =>
      applyEditDemo(instantiated, { type: "deletePrefab", id: "lamp" }),
    ).toThrow(/still has instances/);
  });
});
