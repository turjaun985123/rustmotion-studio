// Wave 15 simulation — pure editor helpers over the
// SimulationSystem mirror in types.ts. Deterministic (no Date,
// no Math.random). Rust (rm-core::sim) remains authoritative
// for evaluation; these helpers drive the inspector summary,
// budget estimates and the debug-overlay edit.

import type {
  Project,
  SimCollider,
  SimEmitter,
  SimQuality,
  SimRagdoll,
  SimulationSystem,
} from "./types";

export interface NormalizedSimulation {
  schema_version: number;
  settings: NonNullable<SimulationSystem["settings"]>;
  bodies: NonNullable<SimulationSystem["bodies"]>;
  joints: NonNullable<SimulationSystem["joints"]>;
  force_fields: NonNullable<SimulationSystem["force_fields"]>;
  triggers: NonNullable<SimulationSystem["triggers"]>;
  cloths: NonNullable<SimulationSystem["cloths"]>;
  hairs: NonNullable<SimulationSystem["hairs"]>;
  soft_bodies: NonNullable<SimulationSystem["soft_bodies"]>;
  emitters: NonNullable<SimulationSystem["emitters"]>;
  destruction: NonNullable<SimulationSystem["destruction"]>;
  terrains: NonNullable<SimulationSystem["terrains"]>;
  ragdolls: NonNullable<SimulationSystem["ragdolls"]>;
  cache: SimulationSystem["cache"];
}

export function normalizeSimulation(
  input?: SimulationSystem | null,
): NormalizedSimulation {
  return {
    schema_version: input?.schema_version ?? 1,
    settings: input?.settings ?? {},
    bodies: input?.bodies ?? [],
    joints: input?.joints ?? [],
    force_fields: input?.force_fields ?? [],
    triggers: input?.triggers ?? [],
    cloths: input?.cloths ?? [],
    hairs: input?.hairs ?? [],
    soft_bodies: input?.soft_bodies ?? [],
    emitters: input?.emitters ?? [],
    destruction: input?.destruction ?? [],
    terrains: input?.terrains ?? [],
    ragdolls: input?.ragdolls ?? [],
    cache: input?.cache ?? null,
  };
}

/** Scene system when addressed, else project-level, else first scene. */
export function simulationForProject(
  project: Project,
  sceneIndex?: number,
): NormalizedSimulation {
  const scenes = project.scenes ?? [];
  if (sceneIndex !== undefined && scenes[sceneIndex]?.simulation) {
    return normalizeSimulation(scenes[sceneIndex].simulation);
  }
  if (project.simulation) return normalizeSimulation(project.simulation);
  const sceneSim = scenes.find((scene) => scene.simulation)?.simulation;
  return normalizeSimulation(sceneSim);
}

export function hasSimulationData(system: NormalizedSimulation): boolean {
  return (
    system.bodies.length > 0 ||
    system.joints.length > 0 ||
    system.force_fields.length > 0 ||
    system.triggers.length > 0 ||
    system.cloths.length > 0 ||
    system.hairs.length > 0 ||
    system.soft_bodies.length > 0 ||
    system.emitters.length > 0 ||
    system.destruction.length > 0 ||
    system.terrains.length > 0 ||
    system.ragdolls.length > 0
  );
}

export function colliderKind(collider?: SimCollider): string {
  if (!collider) return "sphere";
  if ("Sphere" in collider) return "sphere";
  if ("Box" in collider) return "box";
  if ("Capsule" in collider) return "capsule";
  if ("Plane" in collider) return "plane";
  if ("Convex" in collider) return "convex";
  return "mesh";
}

/** Mirrors rm-core estimated_particles: ceil(rate*lifetime)+burst. */
export function estimatedParticles(emitters: SimEmitter[]): number {
  return emitters.reduce(
    (sum, e) => sum + Math.ceil((e.rate ?? 60) * (e.lifetime ?? 1.6)) + (e.burst ?? 0),
    0,
  );
}

/** Quality budget mirror (rm-core SimQuality::budget + settings). */
export function qualityBudget(
  quality: SimQuality | undefined,
  substeps: number | undefined,
  iterations: number | undefined,
  maxParticles: number | undefined,
): { substeps: number; iterations: number; particleCap: number } {
  const q = quality ?? "Review";
  const baseSubsteps = Math.max(1, substeps ?? 2);
  const baseIterations = iterations ?? 16;
  const capScale =
    q === "Preview" ? 0.5 : q === "LowResource" ? 0.25 : 1.0;
  return {
    substeps: baseSubsteps * (q === "Final" ? 2 : 1),
    iterations:
      q === "Final"
        ? baseIterations * 2
        : q === "Preview" || q === "LowResource"
          ? Math.max(4, Math.floor(baseIterations / 2))
          : Math.max(1, baseIterations),
    particleCap: Math.floor((maxParticles ?? 20000) * capScale),
  };
}

/** Ragdoll simulated weight at a frame (mirrors rm-core). */
export function ragdollWeightAt(ragdoll: SimRagdoll, frame: number): number {
  const start = ragdoll.start_frame ?? 0;
  const recover = ragdoll.recover_frame ?? 0;
  const duration = ragdoll.recover_duration_frames ?? 30;
  if (frame < start) return 0;
  if (frame < recover) return 1;
  if (duration === 0) return 0;
  const t = (frame - recover) / duration;
  return Math.min(1, Math.max(0, 1 - t));
}

export interface SimulationSummary {
  bodies: number;
  dynamicBodies: number;
  joints: number;
  forceFields: number;
  triggers: number;
  cloths: number;
  clothVertices: number;
  hairs: number;
  softBodies: number;
  emitters: number;
  estimatedParticles: number;
  destructionGroups: number;
  terrains: number;
  ragdolls: number;
  quality: SimQuality;
  seed: number;
  debugOverlay: boolean;
  enabled: boolean;
}

export function simulationSummary(
  project: Project,
  sceneIndex?: number,
): SimulationSummary {
  const system = simulationForProject(project, sceneIndex);
  return {
    bodies: system.bodies.length,
    dynamicBodies: system.bodies.filter(
      (b) => (b.kind ?? "Dynamic") === "Dynamic",
    ).length,
    joints: system.joints.length,
    forceFields: system.force_fields.length,
    triggers: system.triggers.length,
    cloths: system.cloths.length,
    clothVertices: system.cloths.reduce(
      (sum, c) => sum + (c.cols ?? 10) * (c.rows ?? 8),
      0,
    ),
    hairs: system.hairs.length,
    softBodies: system.soft_bodies.length,
    emitters: system.emitters.length,
    estimatedParticles: estimatedParticles(system.emitters),
    destructionGroups: system.destruction.length,
    terrains: system.terrains.length,
    ragdolls: system.ragdolls.length,
    quality: system.settings.quality ?? "Review",
    seed: system.settings.seed ?? 0,
    debugOverlay: system.settings.debug_overlay ?? false,
    enabled: system.settings.enabled ?? true,
  };
}

/** Basic structural validation mirror (Rust validate is authoritative). */
export function validateSimulation(system: NormalizedSimulation): string[] {
  const problems: string[] = [];
  const ids = new Set<string>();
  for (const body of system.bodies) {
    if (ids.has(body.id)) problems.push(`duplicate body id '${body.id}'`);
    ids.add(body.id);
    if ((body.kind ?? "Dynamic") === "Dynamic" && (body.mass ?? 1) <= 0) {
      problems.push(`body '${body.id}' mass must be > 0`);
    }
    if (body.collider && "Plane" in body.collider && body.kind !== "Static") {
      problems.push(`plane body '${body.id}' must be Static`);
    }
  }
  for (const joint of system.joints) {
    if (!ids.has(joint.body_a)) {
      problems.push(`joint '${joint.id}' references unknown body '${joint.body_a}'`);
    }
    if (!ids.has(joint.body_b)) {
      problems.push(`joint '${joint.id}' references unknown body '${joint.body_b}'`);
    }
  }
  for (const cloth of system.cloths) {
    for (const pin of cloth.pins ?? []) {
      if (pin[0] >= (cloth.cols ?? 10) || pin[1] >= (cloth.rows ?? 8)) {
        problems.push(`cloth '${cloth.id}' pin out of grid`);
      }
    }
  }
  for (const ragdoll of system.ragdolls) {
    if ((ragdoll.recover_frame ?? 0) < (ragdoll.start_frame ?? 0)) {
      problems.push(`ragdoll '${ragdoll.id}' recovers before it starts`);
    }
    for (const bone of ragdoll.bones ?? []) {
      if (!ids.has(bone.body)) {
        problems.push(
          `ragdoll '${ragdoll.id}' bone references unknown body '${bone.body}'`,
        );
      }
    }
  }
  return problems;
}

/**
 * Build the setSimulation edit that flips the debug overlay,
 * preserving every other field verbatim (cache cleared: the
 * definition changed, so cached results are stale).
 */
export function debugOverlayEdit(
  system: NormalizedSimulation,
  enabled: boolean,
): { type: "setSimulation"; simulation: SimulationSystem } {
  return {
    type: "setSimulation",
    simulation: {
      schema_version: system.schema_version,
      settings: { ...system.settings, debug_overlay: enabled },
      bodies: system.bodies,
      joints: system.joints,
      force_fields: system.force_fields,
      triggers: system.triggers,
      cloths: system.cloths,
      hairs: system.hairs,
      soft_bodies: system.soft_bodies,
      emitters: system.emitters,
      destruction: system.destruction,
      terrains: system.terrains,
      ragdolls: system.ragdolls,
      cache: null,
    },
  };
}
