import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import {
  hasScenes,
  localToGlobal,
  projectForScene,
  sceneAtFrame,
  sceneStarts,
  totalDuration,
  transitionAfter,
  transitionSpans,
} from "./scenes";
import type { Project, Scene } from "./types";

function makeScene(id: string, duration: number): Scene {
  return {
    uid: `uid-${id}`,
    id,
    name: id,
    duration_frames: duration,
    background: { r: 0, g: 0, b: 0, a: 1 },
    camera: {
      position: { x: 0, y: 1, z: 3 },
      look_at: { x: 0, y: 0, z: 0 },
      fov_degrees: 45,
      near: 0.1,
      far: 100,
    },
    lights: {},
    objects: [],
    tracks: [],
    characters: [],
    actions: [],
    camera_track: null,
    audio_clips: [],
    dialogue: [],
    subtitle_cues: [],
    layers: [],
    transitions: [],
    groups: [],
  };
}

function makeProject(scenes: Scene[], transitions: Project["sequence_transitions"]): Project {
  return {
    ...demoProject,
    format_version: 4,
    // Deliberately stale: v4 total must be computed, not read.
    duration_frames: 9999,
    scenes,
    sequence_transitions: transitions,
  };
}

const fade = (after: number, duration: number) => ({
  uid: `uid-t-${after}`,
  after_scene: after,
  kind: "Fade",
  duration_frames: duration,
  color: { r: 0, g: 0, b: 0, a: 255 },
  direction: "Left",
});

describe("scene layout without transitions", () => {
  const project = makeProject(
    [makeScene("a", 100), makeScene("b", 50), makeScene("c", 200)],
    [],
  );

  it("starts are cumulative durations", () => {
    expect(sceneStarts(project)).toEqual([0, 100, 150]);
    expect(totalDuration(project)).toBe(350);
  });

  it("resolves frames to scenes at boundaries", () => {
    expect(sceneAtFrame(project, 0)).toEqual({ sceneIndex: 0, localFrame: 0 });
    expect(sceneAtFrame(project, 99)).toEqual({ sceneIndex: 0, localFrame: 99 });
    expect(sceneAtFrame(project, 100)).toEqual({ sceneIndex: 1, localFrame: 0 });
    expect(sceneAtFrame(project, 149)).toEqual({ sceneIndex: 1, localFrame: 49 });
    expect(sceneAtFrame(project, 150)).toEqual({ sceneIndex: 2, localFrame: 0 });
    expect(sceneAtFrame(project, 349)).toEqual({ sceneIndex: 2, localFrame: 199 });
  });

  it("clamps out-of-range frames", () => {
    expect(sceneAtFrame(project, -5)).toEqual({ sceneIndex: 0, localFrame: 0 });
    expect(sceneAtFrame(project, 10000)).toEqual({ sceneIndex: 2, localFrame: 199 });
  });

  it("has no transition spans", () => {
    expect(transitionSpans(project)).toEqual([]);
    expect(transitionAfter(project, 0)).toBeUndefined();
  });
});

describe("scene layout with overlap transitions", () => {
  // a:100, b:50, c:200; 20f overlap a->b, 10f overlap b->c.
  // starts: a=0, b=80, c=120; total = 350 - 30 = 320.
  const project = makeProject(
    [makeScene("a", 100), makeScene("b", 50), makeScene("c", 200)],
    [fade(0, 20), fade(1, 10)],
  );

  it("total is sum of durations minus sum of transitions", () => {
    expect(sceneStarts(project)).toEqual([0, 80, 120]);
    expect(totalDuration(project)).toBe(320);
  });

  it("reports the overlap with progress, outgoing scene primary", () => {
    expect(sceneAtFrame(project, 79)).toEqual({ sceneIndex: 0, localFrame: 79 });
    const start = sceneAtFrame(project, 80);
    expect(start.sceneIndex).toBe(0);
    expect(start.localFrame).toBe(80);
    expect(start.transition).toEqual({
      fromIndex: 0,
      toIndex: 1,
      progress: 0,
      kind: "Fade",
    });
    expect(sceneAtFrame(project, 90).transition?.progress).toBe(0.5);
    expect(sceneAtFrame(project, 99).transition?.progress).toBeCloseTo(0.95);
    // At the outgoing scene's end the incoming scene takes over.
    expect(sceneAtFrame(project, 100)).toEqual({ sceneIndex: 1, localFrame: 20 });
    // Second overlap: b ends at 130, c starts at 120.
    const second = sceneAtFrame(project, 125);
    expect(second.sceneIndex).toBe(1);
    expect(second.localFrame).toBe(45);
    expect(second.transition?.progress).toBe(0.5);
    expect(sceneAtFrame(project, 130)).toEqual({ sceneIndex: 2, localFrame: 10 });
    expect(sceneAtFrame(project, 319)).toEqual({ sceneIndex: 2, localFrame: 199 });
  });

  it("exposes global transition spans for shading", () => {
    expect(transitionSpans(project)).toEqual([
      { fromIndex: 0, toIndex: 1, start: 80, end: 100, duration: 20, kind: "Fade" },
      { fromIndex: 1, toIndex: 2, start: 120, end: 130, duration: 10, kind: "Fade" },
    ]);
  });

  it("matches after_scene by index, ignores trailing transition", () => {
    const byUid = makeProject(
      [makeScene("a", 100), makeScene("b", 50)],
      [fade(0, 20), fade(1, 30)],
    );
    expect(sceneStarts(byUid)).toEqual([0, 80]);
    expect(totalDuration(byUid)).toBe(130);
    expect(transitionAfter(byUid, 1)).toBeUndefined();
  });

  it("localToGlobal offsets by the scene start", () => {
    expect(localToGlobal(project, 0, 10)).toBe(10);
    expect(localToGlobal(project, 1, 10)).toBe(90);
    expect(localToGlobal(project, 2, 0)).toBe(120);
  });
});

describe("v3 fallback and the demo project", () => {
  it("v3 project is one implicit scene", () => {
    const v3: Project = { ...demoProject, format_version: 3, scenes: undefined };
    expect(hasScenes(v3)).toBe(false);
    expect(sceneStarts(v3)).toEqual([0]);
    expect(totalDuration(v3)).toBe(360);
    expect(sceneAtFrame(v3, 50)).toEqual({ sceneIndex: 0, localFrame: 50 });
    expect(projectForScene(v3, 0)).toBe(v3);
  });

  it("demo project is a single-scene v4 wrapper of fox-dialogue", () => {
    expect(demoProject.format_version).toBe(4);
    expect(demoProject.scenes).toHaveLength(1);
    expect(totalDuration(demoProject)).toBe(360);
    expect(sceneAtFrame(demoProject, 50)).toEqual({ sceneIndex: 0, localFrame: 50 });
    const view = projectForScene(demoProject, 0);
    expect(view.dialogue[0].text).toContain("স্কুলে");
    expect(view.duration_frames).toBe(360);
  });

  it("projectForScene swaps in the scene's entities", () => {
    const a = makeScene("a", 100);
    const b = makeScene("b", 50);
    b.objects = [
      {
        uid: "uid-cube",
        id: "cube",
        kind: "Cube",
        transform: {
          position: { x: 0, y: 0, z: 0 },
          rotation_euler_deg: { x: 0, y: 0, z: 0 },
          scale: { x: 1, y: 1, z: 1 },
        },
        material: { base_color: { r: 1, g: 0, b: 0, a: 1 } },
      },
    ];
    const project = makeProject([a, b], []);
    expect(projectForScene(project, 1).objects.map((o) => o.id)).toEqual(["cube"]);
    expect(projectForScene(project, 1).duration_frames).toBe(50);
    expect(projectForScene(project, 0).objects).toEqual([]);
    // Out-of-range scene index clamps instead of throwing.
    expect(projectForScene(project, 99).duration_frames).toBe(50);
  });
});
