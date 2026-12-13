import { describe, expect, it } from "vitest";
import {
  actingSystemForProject,
  beatActiveAt,
  blendSpacePoint,
  blendSpaceWeights,
  blinkAt,
  characterSummary,
  dialogueAtFrame,
  emotionWeightAt,
  facialSliderRows,
  gestureWeightAt,
  hasActingData,
  locomotionAt,
  normalizeActingSystem,
  propAttachedAt,
  saccadeAt,
  sampleActingKeys,
  visemeAt,
} from "./character";
import type { CharacterProfile, Project } from "./types";

const fox: CharacterProfile = {
  id: "fox-profile",
  character: "fox",
  locomotion: {
    idle_clip: "Survey",
    walk_clip: "Walk",
    run_clip: "Run",
    speed_keys: [
      { frame: 0, value: 0 },
      { frame: 90, value: 1.6 },
      { frame: 190, value: 3.8 },
    ],
    direction_keys: [
      { frame: 0, value: 0 },
      { frame: 90, value: -1 },
    ],
  },
  facial: {
    channels: [
      { name: "jaw_open", kind: "jaw", min: 0, max: 1, default_value: 0.1 },
      { name: "smile", kind: "expression", min: -1, max: 1 },
    ],
  },
};

function projectWith(acting: Project["acting"]): Project {
  return { acting } as unknown as Project;
}

describe("blendSpaceWeights", () => {
  const samples = [
    { id: "idle", clip: "Survey", x: 0, y: 0 },
    { id: "walk", clip: "Walk", x: 2, y: 0 },
    { id: "run", clip: "Run", x: 4, y: 0 },
  ];

  it("is empty for no samples", () => {
    expect(blendSpaceWeights([], 1, 1)).toEqual([]);
  });

  it("gives a single sample full weight anywhere", () => {
    expect(blendSpaceWeights([samples[0]], 9, 9)).toEqual([
      { id: "idle", clip: "Survey", weight: 1 },
    ]);
  });

  it("dominates on an exact sample (core 1/(0.05+d^2) formula)", () => {
    const weights = blendSpaceWeights(samples, 2, 0);
    expect(weights[1].weight).toBeGreaterThan(0.97);
    expect(weights[0].weight).toBeCloseTo(weights[2].weight, 12);
    expect(weights.reduce((sum, w) => sum + w.weight, 0)).toBeCloseTo(1, 12);
  });

  it("normalizes inverse-distance weights to sum to 1", () => {
    const weights = blendSpaceWeights(samples, 1, 0);
    const total = weights.reduce((sum, w) => sum + w.weight, 0);
    expect(total).toBeCloseTo(1, 12);
    // Equidistant from idle/walk: equal weights, run weighs less.
    expect(weights[0].weight).toBeCloseTo(weights[1].weight, 12);
    expect(weights[2].weight).toBeLessThan(weights[0].weight);
    expect(weights[0].weight).toBeCloseTo(0.4727, 3);
  });

  it("falls back to speed/direction when x/y are absent", () => {
    const weights = blendSpaceWeights(
      [{ id: "w", clip: "Walk", speed: 1.6, direction: -1 }],
      0,
      0,
    );
    expect(weights[0].weight).toBe(1);
  });
});

describe("visemeAt", () => {
  it("is rest for empty or punctuation-only text", () => {
    expect(visemeAt("", 0.5, "en")).toEqual({ viseme: "rest", jaw: 0 });
    expect(visemeAt("…?!", 0.5, "bn")).toEqual({ viseme: "rest", jaw: 0 });
  });

  it("maps Latin letters deterministically by progress", () => {
    expect(visemeAt("mama", 0, "en").viseme).toBe("mbp");
    expect(visemeAt("mama", 0.3, "en")).toEqual({ viseme: "aa", jaw: 0.85 });
    expect(visemeAt("mama", 1, "en").viseme).toBe("aa");
    expect(visemeAt("oo", 0.5, "en").viseme).toBe("oo");
    expect(visemeAt("see", 0, "en").viseme).toBe("s");
  });

  it("clamps progress outside [0, 1]", () => {
    expect(visemeAt("ma", -3, "en").viseme).toBe("mbp");
    expect(visemeAt("ma", 7, "en").viseme).toBe("aa");
  });

  it("maps Bangla letters and vowel signs", () => {
    expect(visemeAt("মা", 0, "bn").viseme).toBe("mbp");
    expect(visemeAt("মা", 0.9, "bn")).toEqual({ viseme: "aa", jaw: 0.85 });
    expect(visemeAt("আমি", 0, "bn").viseme).toBe("aa");
    expect(visemeAt("স্কুলে", 0, "bn").viseme).toBe("s");
  });

  it("keeps jaw inside [0, 1] for mixed text", () => {
    const text = "আমি school যাচ্ছি!";
    for (let i = 0; i <= 20; i += 1) {
      const shape = visemeAt(text, i / 20, "bn");
      expect(shape.jaw).toBeGreaterThanOrEqual(0);
      expect(shape.jaw).toBeLessThanOrEqual(1);
    }
  });
});

describe("blinkAt", () => {
  it("is 0 when disabled", () => {
    expect(blinkAt(10, 0, 6)).toBe(0);
    expect(blinkAt(10, 90, 0)).toBe(0);
  });

  it("peaks mid-blink and is 0 outside the window", () => {
    expect(blinkAt(0, 90, 6)).toBe(0);
    expect(blinkAt(3, 90, 6)).toBeCloseTo(1, 12);
    expect(blinkAt(6, 90, 6)).toBe(0);
    expect(blinkAt(45, 90, 6)).toBe(0);
    expect(blinkAt(93, 90, 6)).toBeCloseTo(1, 12);
  });

  it("handles negative frames by phase", () => {
    expect(blinkAt(-87, 90, 6)).toBeCloseTo(1, 12);
  });
});

describe("saccadeAt", () => {
  it("is deterministic and bounded by the amplitude", () => {
    expect(saccadeAt(50, 7, 4)).toEqual(saccadeAt(50, 7, 4));
    for (let frame = 0; frame < 240; frame += 7) {
      const offset = saccadeAt(frame, 7, 4);
      expect(Math.abs(offset.x)).toBeLessThanOrEqual(4);
      expect(Math.abs(offset.y)).toBeLessThanOrEqual(2);
    }
    expect(saccadeAt(50, 7, 0)).toEqual({ x: 0, y: 0 });
  });
});

describe("locomotion and key sampling", () => {
  it("samples keys linearly and clamps outside", () => {
    const keys = [
      { frame: 10, value: 1 },
      { frame: 20, value: 3 },
    ];
    expect(sampleActingKeys(keys, 0)).toBe(1);
    expect(sampleActingKeys(keys, 15)).toBe(2);
    expect(sampleActingKeys(keys, 99)).toBe(3);
    expect(sampleActingKeys(undefined, 5, 2)).toBe(2);
    expect(sampleActingKeys([], 5)).toBe(0);
  });

  it("picks idle/walk/run preview clips by speed band", () => {
    expect(locomotionAt(fox, 0).clip).toBe("Survey");
    expect(locomotionAt(fox, 90).clip).toBe("Walk");
    expect(locomotionAt(fox, 190).clip).toBe("Run");
    expect(locomotionAt(fox, 90).speed).toBeCloseTo(1.6, 12);
    expect(blendSpacePoint(fox, 90).x).toBe(1.6);
    expect(blendSpacePoint(fox, 90).y).toBeCloseTo(-1 / 90, 12);
  });

  it("tolerates a profile with no locomotion", () => {
    const state = locomotionAt({ id: "p", character: "fox" }, 10);
    expect(state.speed).toBe(0);
    expect(state.clip).toBe("");
    expect(state.intensity).toBe(1);
  });
});

describe("facialSliderRows", () => {
  it("fills defaults and clamps the default value", () => {
    const rows = facialSliderRows(fox);
    expect(rows[0]).toMatchObject({
      name: "jaw_open",
      min: 0,
      max: 1,
      defaultValue: 0.1,
    });
    expect(rows[1].defaultValue).toBe(-1);
    expect(rows[1].step).toBeCloseTo(0.02, 12);
    expect(facialSliderRows({ id: "p", character: "fox" })).toEqual([]);
  });
});

describe("dialogue, gestures, props, beats", () => {
  const dialogue = [
    {
      character: "fox",
      text: "hello",
      subtitle_text: null,
      audio: null,
      gain_db: 0,
      start_frame: 24,
      duration_frames: 78,
      language: "en",
      emotion: null,
      words: [],
    },
  ];

  it("finds the speaking line and its progress", () => {
    expect(dialogueAtFrame(dialogue, "fox", 23)).toBeNull();
    expect(dialogueAtFrame(dialogue, "owl", 50)).toBeNull();
    const at = dialogueAtFrame(dialogue, "fox", 63);
    expect(at?.progress).toBeCloseTo(0.5, 12);
    expect(dialogueAtFrame(dialogue, "fox", 102)).toBeNull();
  });

  it("envelopes gesture and emotion weights", () => {
    const gesture = {
      id: "g",
      kind: "wave",
      start_frame: 10,
      duration_frames: 40,
      weight: 0.8,
    };
    expect(gestureWeightAt(gesture, 9)).toBe(0);
    expect(gestureWeightAt(gesture, 30)).toBeCloseTo(0.8, 12);
    expect(gestureWeightAt(gesture, 50)).toBe(0);
    const emotion = {
      id: "e",
      emotion: "excited",
      start_frame: 0,
      duration_frames: 100,
      weight: 0.5,
    };
    expect(emotionWeightAt(emotion, 50)).toBeCloseTo(0.5, 12);
  });

  it("tracks prop attachment windows", () => {
    const prop = {
      id: "p",
      object: "lantern",
      socket: "mouth",
      attach_frame: 10,
      detach_frame: 20,
    };
    expect(propAttachedAt(prop, 9)).toBe(false);
    expect(propAttachedAt(prop, 10)).toBe(true);
    expect(propAttachedAt(prop, 20)).toBe(false);
    expect(propAttachedAt({ ...prop, detach_frame: null }, 999)).toBe(true);
  });

  it("marks active beats", () => {
    const beat = {
      id: "b",
      kind: "greet",
      character: "fox",
      frame: 24,
      duration_frames: 30,
    };
    expect(beatActiveAt(beat, 30)).toBe(true);
    expect(beatActiveAt(beat, 60)).toBe(false);
  });
});

describe("system normalization and summary", () => {
  it("fills empty lists for absent acting data", () => {
    const system = normalizeActingSystem(undefined);
    expect(system.schema_version).toBe(1);
    expect(system.profiles).toEqual([]);
    expect(hasActingData(system)).toBe(false);
  });

  it("counts profiles, crowd members, gestures and channels", () => {
    const summary = characterSummary(
      projectWith({
        profiles: [
          {
            ...fox,
            gestures: [{ id: "g", kind: "wave" }],
            props: [{ id: "p", object: "lantern", socket: "mouth" }],
          },
        ],
        crowd_groups: [{ id: "c", character: "fox", count: 3 }],
        clip_library: [{ id: "l", clip: "Walk" }],
        acting_beats: [{ id: "b", kind: "greet", character: "fox" }],
      }),
    );
    expect(summary).toMatchObject({
      profiles: 1,
      crowdGroups: 1,
      crowdMembers: 3,
      clipLibrary: 1,
      actingBeats: 1,
      gestures: 1,
      props: 1,
      facialChannels: 2,
    });
  });

  it("prefers the addressed scene's acting system", () => {
    const project = {
      acting: { profiles: [{ id: "top", character: "fox" }] },
      scenes: [
        { acting: { profiles: [{ id: "scene", character: "owl" }] } },
      ],
    } as unknown as Project;
    expect(actingSystemForProject(project, 0).profiles[0].id).toBe("scene");
    expect(actingSystemForProject(project).profiles[0].id).toBe("top");
    expect(characterSummary(projectWith(undefined)).profiles).toBe(0);
  });
});
