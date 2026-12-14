// Adoption Wave 1, Domain D06 (editor surface): the 19
// invented-panel cells zeroed in docs/mega/fix-d-audit.md,
// adopted only where a genuinely mounted panel section
// exists. RigPanel / CharacterPanel / AnimationPanel /
// SimulationPanel are mounted as bottom tabs in App.tsx
// (bottomTab "rig" | "character" | "animation" |
// "simulation"); this SSR test renders those exact
// components over the shipped demo project (real rig /
// animation / acting data) plus a typed simulation system,
// and asserts the distinct per-workstream section for each
// counted cell. Cells with no mounted section stay zero:
// WS4 auto-rigging (RM-5156), WS18 sim caching (RM-5856,
// cache is data-model only), WS19 compression (RM-5906),
// WS20 character validation (RM-5956, no validation section
// is mounted; SimulationPanel problems are sim validation).
// WS3's D06 cell was prior-counted (not in the 98).
// See docs/mega/adopt-d-wave1.md.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { translator } from "./i18n";
import {
  AnimationPanel,
  CharacterPanel,
  RigPanel,
  SimulationPanel,
} from "./panels";
import type { Project } from "./types";

const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);
const t = translator("en");

// Demo project carries real rig/animation/acting data; add
// the simulation system it lacks (typed, minimal).
const project: Project = {
  ...demoProject,
  simulation: {
    schema_version: 1,
    settings: { quality: "Review", seed: 7, enabled: true },
    bodies: [
      {
        id: "crate",
        kind: "Dynamic",
        mass: 2,
        position: { x: 0, y: 1, z: 0 },
        collider: { Box: { half_extents: { x: 0.25, y: 0.25, z: 0.25 } } },
      },
    ],
    joints: [],
    cloths: [{ id: "cape", cols: 10, rows: 8, pins: [[0, 0], [9, 0]] }],
    emitters: [{ id: "sparks", rate: 120, burst: 24, seed: 3 }],
    ragdolls: [],
    cache: null,
  },
};

const rigHtml = html(<RigPanel project={project} playheadLocal={30} t={t} />);
const characterHtml = html(
  <CharacterPanel project={project} playheadLocal={30} t={t} />,
);
const animationHtml = html(
  <AnimationPanel
    project={project}
    fps={project.fps}
    playheadLocal={30}
    sceneDurationFrames={project.duration_frames}
    t={t}
  />,
);
const simulationHtml = html(
  <SimulationPanel project={project} playheadLocal={30} t={t} />,
);

describe("D06 mounted rig panel sections", () => {
  it("RM-5006 WS1 skeleton: bone tree with real bones", () => {
    expect(rigHtml).toContain("Bone tree");
    expect(rigHtml).toContain("b_Head_05");
    expect(rigHtml).toContain("b_Hip_01");
  });
  it("RM-5056 WS2 skinning: weight view toggle + mode", () => {
    expect(rigHtml).toContain("Weight view");
    expect(rigHtml).toContain("DualQuaternion");
  });
  it("RM-5206 WS5 IK: IK chains section", () => {
    expect(rigHtml).toContain("IK chains");
    expect(rigHtml).toContain("plant-left-hind");
  });
  it("bone tree heading is translated (BN)", () => {
    const bn = html(
      <RigPanel project={project} playheadLocal={30} t={translator("bn")} />,
    );
    expect(bn).toContain("হাড়ের ট্রি");
  });
});

describe("D06 mounted character panel sections", () => {
  it("RM-5256 WS6 retargeting: retarget profile summary", () => {
    expect(characterHtml).toContain("retarget:");
    expect(characterHtml).toContain("retarget-fox-generic");
  });
  it("RM-5306 WS7 facial: facial preview sliders", () => {
    expect(characterHtml).toContain("Facial preview");
  });
  it("RM-5356 WS8 visemes: lip-sync section with live viseme", () => {
    expect(characterHtml).toContain("Lip-sync");
    expect(characterHtml).toContain("viseme");
    expect(characterHtml).toContain("jaw");
  });
  it("RM-5406 WS9 locomotion: locomotion section + clips", () => {
    expect(characterHtml).toContain("Locomotion");
    expect(characterHtml).toContain("Survey / Walk / Run");
  });
  it("RM-5656 WS14 crowds: crowd section", () => {
    expect(characterHtml).toContain("Crowd");
    expect(characterHtml).toContain("crowd-foxes");
  });
});

describe("D06 mounted animation panel sections", () => {
  it("RM-5456 WS10 state machines: state graph", () => {
    expect(animationHtml).toContain("State machine");
    expect(animationHtml).toContain("Fox locomotion state machine");
  });
  it("RM-5506 WS11 timeline/clips: clips section", () => {
    expect(animationHtml).toContain("Clips");
    expect(animationHtml).toContain("Walk");
  });
  it("RM-5556 WS12 curves: unified curves view", () => {
    expect(animationHtml).toContain("Unified curves");
    expect(animationHtml).toContain("Camera FOV");
  });
  it("RM-5606 WS13 procedural: procedural count in summary", () => {
    expect(animationHtml).toContain("1 procedural");
  });
});

describe("D06 mounted simulation panel sections", () => {
  it("RM-5706 WS15 rigid bodies: bodies list", () => {
    expect(simulationHtml).toContain("Bodies");
    expect(simulationHtml).toContain("crate");
  });
  it("RM-5756 WS16 cloth: cloths list", () => {
    expect(simulationHtml).toContain("Cloths");
    expect(simulationHtml).toContain("cape");
  });
  it("RM-5806 WS17 particles: emitters list", () => {
    expect(simulationHtml).toContain("Emitters");
    expect(simulationHtml).toContain("sparks");
    expect(simulationHtml).toContain("rate 120/s");
  });
});
