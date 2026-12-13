import { describe, expect, it } from "vitest";
import {
  colliderKind,
  debugOverlayEdit,
  estimatedParticles,
  hasSimulationData,
  normalizeSimulation,
  qualityBudget,
  ragdollWeightAt,
  simulationForProject,
  simulationSummary,
  validateSimulation,
} from "./simulation";
import type { Project, SimulationSystem } from "./types";

const system: SimulationSystem = {
  schema_version: 1,
  settings: { seed: 1500, quality: "Review", debug_overlay: false },
  bodies: [
    {
      id: "ground",
      kind: "Static",
      collider: { Plane: { normal: { x: 0, y: 1, z: 0 }, offset: 0 } },
    },
    {
      id: "crate",
      kind: "Dynamic",
      target: "crate-1",
      mass: 1.2,
      collider: { Box: { half_extents: { x: 0.25, y: 0.25, z: 0.25 } } },
    },
    { id: "rag-head", kind: "Dynamic", collider: { Sphere: { radius: 0.13 } } },
  ],
  joints: [
    { id: "rope", kind: "Distance", body_a: "ground", body_b: "crate" },
  ],
  cloths: [{ id: "flag", cols: 11, rows: 7, pins: [[0, 0], [0, 6]] }],
  emitters: [
    { id: "burst", rate: 42, lifetime: 2.4, burst: 220 },
    { id: "dust", rate: 0, lifetime: 1.1, burst: 60 },
  ],
  ragdolls: [
    {
      id: "figure",
      bones: [{ body: "rag-head", bone: "head" }],
      start_frame: 90,
      recover_frame: 245,
      recover_duration_frames: 45,
    },
  ],
};

function projectWith(sim?: SimulationSystem): Project {
  return { simulation: sim, scenes: [] } as unknown as Project;
}

describe("simulation helpers", () => {
  it("normalizes absent system to empty lists", () => {
    const empty = normalizeSimulation(undefined);
    expect(hasSimulationData(empty)).toBe(false);
    expect(empty.bodies).toEqual([]);
    expect(empty.schema_version).toBe(1);
  });

  it("summarizes bodies, cloth vertices and particle estimate", () => {
    const summary = simulationSummary(projectWith(system));
    expect(summary.bodies).toBe(3);
    expect(summary.dynamicBodies).toBe(2);
    expect(summary.joints).toBe(1);
    expect(summary.clothVertices).toBe(77);
    // ceil(42*2.4)+220 + 0+60 = 101+220+60
    expect(summary.estimatedParticles).toBe(381);
    expect(summary.seed).toBe(1500);
    expect(summary.quality).toBe("Review");
  });

  it("estimates particles like rm-core", () => {
    expect(estimatedParticles([])).toBe(0);
    expect(estimatedParticles([{ id: "a" }])).toBe(Math.ceil(60 * 1.6));
  });

  it("mirrors quality budgets", () => {
    expect(qualityBudget("Review", 2, 16, 20000)).toEqual({
      substeps: 2,
      iterations: 16,
      particleCap: 20000,
    });
    expect(qualityBudget("Final", 2, 16, 20000)).toEqual({
      substeps: 4,
      iterations: 32,
      particleCap: 20000,
    });
    expect(qualityBudget("LowResource", 2, 16, 20000)).toEqual({
      substeps: 2,
      iterations: 8,
      particleCap: 5000,
    });
    expect(qualityBudget("Preview", 1, 6, 20000).iterations).toBe(4);
  });

  it("ragdoll weight: animated, simulated, recovery blend", () => {
    const ragdoll = system.ragdolls![0];
    expect(ragdollWeightAt(ragdoll, 0)).toBe(0);
    expect(ragdollWeightAt(ragdoll, 89)).toBe(0);
    expect(ragdollWeightAt(ragdoll, 90)).toBe(1);
    expect(ragdollWeightAt(ragdoll, 244)).toBe(1);
    expect(ragdollWeightAt(ragdoll, 245)).toBe(1);
    expect(ragdollWeightAt(ragdoll, 267)).toBeCloseTo(1 - 22 / 45, 5);
    expect(ragdollWeightAt(ragdoll, 290)).toBe(0);
    expect(ragdollWeightAt(ragdoll, 360)).toBe(0);
  });

  it("validates structure and reports problems", () => {
    expect(validateSimulation(normalizeSimulation(system))).toEqual([]);
    const broken = normalizeSimulation({
      bodies: [
        { id: "a", kind: "Dynamic", mass: 0 },
        { id: "a", kind: "Dynamic" },
        {
          id: "p",
          kind: "Dynamic",
          collider: { Plane: { normal: { x: 0, y: 1, z: 0 }, offset: 0 } },
        },
      ],
      joints: [{ id: "j", kind: "Ball", body_a: "a", body_b: "ghost" }],
      cloths: [{ id: "c", cols: 4, rows: 4, pins: [[9, 0]] }],
      ragdolls: [
        {
          id: "r",
          bones: [{ body: "ghost", bone: "head" }],
          start_frame: 100,
          recover_frame: 50,
        },
      ],
    });
    const problems = validateSimulation(broken);
    expect(problems.length).toBeGreaterThanOrEqual(6);
    expect(problems.join(" ")).toContain("duplicate body id 'a'");
    expect(problems.join(" ")).toContain("must be Static");
  });

  it("debug overlay edit preserves system and clears cache", () => {
    const normalized = normalizeSimulation({
      ...system,
      cache: { key: "abc", frames: 360, path: "sim.cache.json" },
    });
    const edit = debugOverlayEdit(normalized, true);
    expect(edit.type).toBe("setSimulation");
    expect(edit.simulation.settings?.debug_overlay).toBe(true);
    expect(edit.simulation.settings?.seed).toBe(1500);
    expect(edit.simulation.bodies).toHaveLength(3);
    expect(edit.simulation.cache).toBeNull();
  });

  it("collider kind names", () => {
    expect(colliderKind(undefined)).toBe("sphere");
    expect(colliderKind({ Box: { half_extents: { x: 1, y: 1, z: 1 } } })).toBe("box");
    expect(colliderKind({ Convex: { points: [] } })).toBe("convex");
    expect(colliderKind({ Mesh: { points: [] } })).toBe("mesh");
  });

  it("scene system wins over project-level when addressed", () => {
    const project = projectWith(system);
    project.scenes = [
      { simulation: { bodies: [{ id: "only" }] } },
    ] as unknown as Project["scenes"];
    expect(simulationForProject(project, 0).bodies).toHaveLength(1);
    expect(simulationForProject(project).bodies).toHaveLength(3);
  });
});
