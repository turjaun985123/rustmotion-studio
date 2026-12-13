import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import { defaultFog, defaultLook, normalizeLook, normalizeMaterial } from "./types";

describe("demo project", () => {
  it("carries the fox-dialogue timeline with Bangla cues", () => {
    expect(demoProject.actions).toHaveLength(4);
    expect(demoProject.dialogue).toHaveLength(4);
    expect(demoProject.dialogue[0].text).toContain("স্কুলে");
    expect(demoProject.dialogue[1].text).toContain("ক্ষমা");
    expect(demoProject.duration_frames).toBe(360);
  });
});

describe("demo edits mirror the Rust bridge", () => {
  it("moving dialogue shifts karaoke words with it", () => {
    const next = applyEditDemo(demoProject, { type: "moveDialogue", index: 0, start_frame: 30 });
    expect(next.dialogue[0].start_frame).toBe(30);
    expect(next.dialogue[0].words[0].start_frame).toBe(30);
    expect(next.dialogue[0].words[4].end_frame).toBe(108);
    // Original untouched (immutable edit).
    expect(demoProject.dialogue[0].start_frame).toBe(24);
  });

  it("trimming dialogue drops words outside the new span", () => {
    const next = applyEditDemo(demoProject, {
      type: "trimDialogue",
      index: 0,
      start_frame: 24,
      duration_frames: 40,
    });
    expect(next.dialogue[0].words.map((w) => w.text)).toEqual(["আমি", "স্কুলে"]);
  });

  it("splits an action at the playhead", () => {
    const next = applyEditDemo(demoProject, { type: "splitAction", index: 1, at_frame: 100 });
    expect(next.actions).toHaveLength(5);
    expect(next.actions[1].duration_frames).toBe(65);
    expect(next.actions[2].start_frame).toBe(100);
    expect(next.actions[2].duration_frames).toBe(100);
    expect(() =>
      applyEditDemo(demoProject, { type: "splitAction", index: 0, at_frame: 300 }),
    ).toThrow(/inside action/);
  });

  it("duplicates and deletes clips", () => {
    const dup = applyEditDemo(demoProject, { type: "duplicateLayer", index: 0 });
    expect(dup.layers).toHaveLength(4);
    expect(dup.layers[1].id).toBe("title-copy");
    expect(dup.layers[1].start_frame).toBe(90);
    const del = applyEditDemo(dup, { type: "deleteLayer", index: 1 });
    expect(del.layers).toHaveLength(3);
  });

  it("edits cue text and rejects empty dialogue", () => {
    const next = applyEditDemo(demoProject, {
      type: "editDialogue",
      index: 1,
      text: "ক্ষমা করো, দেরি হয়ে গেল।",
      language: "bn",
      emotion: "apologetic",
    });
    expect(next.dialogue[1].text).toContain("দেরি");
    expect(() =>
      applyEditDemo(demoProject, {
        type: "editDialogue",
        index: 0,
        text: "  ",
        language: "bn",
        emotion: null,
      }),
    ).toThrow(/must not be empty/);
  });

  it("rejects out-of-range indices", () => {
    expect(() => applyEditDemo(demoProject, { type: "deleteAction", index: 99 })).toThrow(
      /out of range/,
    );
  });
});

describe("history", () => {
  it("undo/redo walk", () => {
    const history = new History();
    const edited = applyEditDemo(demoProject, { type: "moveDialogue", index: 0, start_frame: 36 });
    history.push(demoProject);
    expect(history.canUndo).toBe(true);
    const back = history.undo(edited);
    expect(back?.dialogue[0].start_frame).toBe(24);
    expect(history.canRedo).toBe(true);
    const forward = history.redo(back!);
    expect(forward?.dialogue[0].start_frame).toBe(36);
    expect(history.undo(forward!)?.dialogue[0].start_frame).toBe(24);
    expect(history.undo(demoProject)).toBeNull();
  });
});

describe("scene edits (format v4)", () => {
  it("appends a scene and updates the total", () => {
    const next = applyEditDemo(demoProject, {
      type: "addScene",
      id: "scene-2",
      duration_frames: 90,
    });
    expect(next.scenes).toHaveLength(2);
    expect(next.scenes?.[1].name).toBe("Scene 2");
    expect(next.scenes?.[1].duration_frames).toBe(90);
    expect(next.scenes?.[1].actions).toEqual([]);
    // New scene inherits the camera/background of the one it follows.
    expect(next.scenes?.[1].camera).toEqual(demoProject.scenes?.[0].camera);
    expect(next.duration_frames).toBe(450);
    expect(next.format_version).toBe(4);
    // Original untouched.
    expect(demoProject.scenes).toHaveLength(1);
  });

  it("refuses to delete the only scene, deletes others by index", () => {
    expect(() => applyEditDemo(demoProject, { type: "removeScene", index: 0 })).toThrow(
      /only scene/,
    );
    const two = applyEditDemo(demoProject, {
      type: "addScene",
      id: "scene-2",
      duration_frames: 150,
    });
    const back = applyEditDemo(two, { type: "removeScene", index: 1 });
    expect(back.scenes).toHaveLength(1);
    expect(back.scenes?.[0].id).toBe("scene-1");
    expect(back.duration_frames).toBe(360);
  });

  it("removing a scene drops its outgoing sequence transition", () => {
    const two = applyEditDemo(demoProject, { type: "addScene", id: "scene-2", duration_frames: 150 });
    two.sequence_transitions = [
      {
        uid: "t-1",
        after_scene: 0,
        kind: "Fade",
        duration_frames: 15,
        direction: "Left",
      },
    ];
    const removedFirst = applyEditDemo(two, { type: "removeScene", index: 0 });
    expect(removedFirst.sequence_transitions).toEqual([]);
    // Removing the second scene also drops the transition into it.
    const removedSecond = applyEditDemo(two, { type: "removeScene", index: 1 });
    expect(removedSecond.sequence_transitions).toEqual([]);
    expect(removedSecond.duration_frames).toBe(360);
  });

  it("reorders, renames and resizes scenes", () => {
    const two = applyEditDemo(demoProject, {
      type: "addScene",
      id: "ending",
      duration_frames: 60,
    });
    const named = applyEditDemo(two, { type: "renameScene", index: 1, name: "Ending" });
    const swapped = applyEditDemo(named, { type: "reorderScene", from: 1, to: 0 });
    expect(swapped.scenes?.map((s) => s.name)).toEqual(["Ending", "Scene 1"]);
    // Mirror now follows the new scene 0 (empty), total unchanged.
    expect(swapped.actions).toEqual([]);
    expect(swapped.duration_frames).toBe(420);
    const renamed = applyEditDemo(swapped, {
      type: "renameScene",
      index: 0,
      name: "  Opening  ",
    });
    expect(renamed.scenes?.[0].name).toBe("Opening");
    expect(() =>
      applyEditDemo(swapped, { type: "renameScene", index: 0, name: " " }),
    ).toThrow(/must not be empty/);
    const resized = applyEditDemo(renamed, {
      type: "setSceneDuration",
      index: 0,
      duration_frames: 120,
    });
    expect(resized.duration_frames).toBe(480);
    expect(() =>
      applyEditDemo(renamed, { type: "setSceneDuration", index: 0, duration_frames: 0 }),
    ).toThrow(/at least 1 frame/);
  });

  it("duplicates a scene with fresh uid/id and fresh entity uids", () => {
    const next = applyEditDemo(demoProject, { type: "duplicateScene", index: 0 });
    expect(next.scenes).toHaveLength(2);
    const [first, copy] = next.scenes ?? [];
    expect(copy.id).not.toBe(first.id);
    expect(copy.uid).not.toBe(first.uid);
    expect(copy.name).toBe("Scene 1 copy");
    expect(copy.dialogue).toHaveLength(4);
    expect(copy.dialogue[0].uid).not.toBe(first.dialogue[0].uid);
    expect(copy.characters[0].uid).not.toBe(first.characters[0].uid);
    // Unique within the scenes (top-level mirror repeats scene 0).
    const allUids = JSON.stringify(next.scenes).match(/"uid":"[^"]+"/g) ?? [];
    expect(new Set(allUids).size).toBe(allUids.length);
    expect(next.duration_frames).toBe(720);
  });

  it("wraps a v3 project as scene 1 on the first scene edit", () => {
    const v3 = { ...demoProject, format_version: 3, scenes: undefined };
    const next = applyEditDemo(v3, { type: "addScene", id: "scene-2", duration_frames: 30 });
    expect(next.format_version).toBe(4);
    expect(next.scenes).toHaveLength(2);
    expect(next.scenes?.[0].dialogue).toHaveLength(4);
    expect(next.duration_frames).toBe(390);
  });

  it("entity edits route into the addressed scene and resolve uid", () => {
    const two = applyEditDemo(demoProject, { type: "duplicateScene", index: 0 });
    const copyUid = two.scenes?.[1].dialogue[0].uid;
    const edited = applyEditDemo(two, {
      type: "byUid",
      uid: copyUid as string,
      edit: { type: "moveDialogue", index: 99, start_frame: 40 },
    });
    expect(edited.scenes?.[1].dialogue[0].start_frame).toBe(40);
    expect(edited.scenes?.[0].dialogue[0].start_frame).toBe(24);
    // Mirror still shows scene 0.
    expect(edited.dialogue[0].start_frame).toBe(24);
    expect(() =>
      applyEditDemo(two, {
        type: "byUid",
        uid: "nope",
        edit: { type: "moveDialogue", index: 0, start_frame: 0 },
      }),
    ).toThrow(/unknown entity uid/);
    expect(() =>
      applyEditDemo(two, { type: "inScene", scene: 5, edit: { type: "deleteAction", index: 0 } }),
    ).toThrow(/scene index 5 out of range/);
  });

  it("split/duplicate clips get fresh uids", () => {
    const split = applyEditDemo(demoProject, {
      type: "splitAction",
      index: 1,
      at_frame: 100,
    });
    expect(split.actions[2].uid).toBeDefined();
    expect(split.actions[2].uid).not.toBe(split.actions[1].uid);
    const dup = applyEditDemo(demoProject, { type: "duplicateLayer", index: 0 });
    expect(dup.layers[1].uid).not.toBe(dup.layers[0].uid);
  });

  it("undo/redo cover scene edits through the same history", () => {
    const history = new History();
    const added = applyEditDemo(demoProject, { type: "addScene", id: "scene-2", duration_frames: 150 });
    history.push(demoProject);
    const removed = applyEditDemo(added, { type: "removeScene", index: 1 });
    history.push(added);
    expect(removed.scenes).toHaveLength(1);
    const backToTwo = history.undo(removed);
    expect(backToTwo?.scenes).toHaveLength(2);
    const backToOne = history.undo(backToTwo!);
    expect(backToOne?.scenes).toHaveLength(1);
    expect(backToOne?.duration_frames).toBe(360);
    const forward = history.redo(backToOne!);
    expect(forward?.scenes).toHaveLength(2);
    expect(forward?.duration_frames).toBe(510);
  });
});

describe("material and look edits (Wave 3)", () => {
  const materialEdit = {
    type: "setObjectMaterial",
    id: "ground",
    metallic: 0.9,
    roughness: 0.25,
    emissive: { r: 0.1, g: 0.2, b: 0.3, a: 1 },
    alpha_mode: "Blend",
    alpha_cutoff: 0.4,
    double_sided: true,
    cast_shadow: false,
    receive_shadow: true,
  } as const;

  it("applies a material edit in-scene and by uid, base color untouched", () => {
    const next = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: materialEdit,
    });
    const ground = next.scenes?.[0].objects[0];
    expect(ground?.material.metallic).toBe(0.9);
    expect(ground?.material.roughness).toBe(0.25);
    expect(ground?.material.emissive).toEqual({ r: 0.1, g: 0.2, b: 0.3, a: 1 });
    expect(ground?.material.alpha_mode).toBe("Blend");
    expect(ground?.material.double_sided).toBe(true);
    expect(ground?.material.cast_shadow).toBe(false);
    expect(ground?.material.base_color).toEqual(demoProject.objects[0].material.base_color);
    // Scene-0 mirror follows; original untouched.
    expect(next.objects[0].material.metallic).toBe(0.9);
    expect(demoProject.objects[0].material.metallic).toBe(0);

    const byUid = applyEditDemo(demoProject, {
      type: "byUid",
      uid: "obj-ground",
      edit: { ...materialEdit, id: "stale", metallic: 0.5 },
    });
    expect(byUid.scenes?.[0].objects[0].material.metallic).toBe(0.5);
  });

  it("rejects out-of-range material values and unknown objects", () => {
    expect(() =>
      applyEditDemo(demoProject, { ...materialEdit, metallic: 1.5 }),
    ).toThrow(/metallic must be in/);
    expect(() =>
      applyEditDemo(demoProject, { ...materialEdit, roughness: -0.1 }),
    ).toThrow(/roughness must be in/);
    expect(() =>
      applyEditDemo(demoProject, {
        ...materialEdit,
        emissive: { r: 2, g: 0, b: 0, a: 1 },
      }),
    ).toThrow(/emissive must be in/);
    expect(() =>
      applyEditDemo(demoProject, { ...materialEdit, id: "nope" }),
    ).toThrow(/unknown object/);
  });

  it("applies a look edit to the addressed scene only, with undo", () => {
    const two = applyEditDemo(demoProject, { type: "duplicateScene", index: 0 });
    const look = {
      ...defaultLook(),
      pbr_enabled: true,
      tone_mapping: "Aces",
      exposure: 1.4,
      vignette: 0.35,
      bloom: { enabled: true, threshold: 0.7, intensity: 0.9, radius: 4, quality: "Medium" },
      fog: defaultFog(),
      render_profile: "Film",
    } as const;
    const next = applyEditDemo(two, {
      type: "inScene",
      scene: 1,
      edit: { type: "setLook", look },
    });
    expect(next.scenes?.[1].look).toEqual(look);
    expect(normalizeLook(next.scenes?.[0].look)).toEqual(defaultLook());
    // Mirror follows scene 0, so top-level look stays default.
    expect(normalizeLook(next.look)).toEqual(defaultLook());

    const history = new History();
    history.push(two);
    const back = history.undo(next);
    expect(normalizeLook(back?.scenes?.[1].look)).toEqual(defaultLook());
    expect(history.redo(back!)?.scenes?.[1].look).toEqual(look);
  });

  it("bare setLook works single-scene and is rejected multi-scene", () => {
    const v3 = { ...demoProject, format_version: 3, scenes: undefined };
    const next = applyEditDemo(v3, {
      type: "setLook",
      look: { ...defaultLook(), exposure: 1.25 },
    });
    expect(next.look?.exposure).toBe(1.25);
    expect(() =>
      applyEditDemo(demoProject, { type: "setLook", look: defaultLook() }),
    ).toThrow(/wrapped in inScene/);
  });

  it("rejects invalid look values like rm-core validate", () => {
    const inScene = (look: ReturnType<typeof defaultLook>) => () =>
      applyEditDemo(demoProject, { type: "inScene", scene: 0, edit: { type: "setLook", look } });
    expect(inScene({ ...defaultLook(), exposure: 0 })).toThrow(/look settings out of range/);
    expect(inScene({ ...defaultLook(), vignette: 1.5 })).toThrow(/vignette must be in/);
    expect(
      inScene({ ...defaultLook(), bloom: { enabled: true, threshold: 0.8, intensity: 0.6, radius: 99 } }),
    ).toThrow(/look settings out of range/);
    expect(
      inScene({ ...defaultLook(), fog: { ...defaultFog(), near: 10, far: 5 } }),
    ).toThrow(/fog settings invalid/);
  });

  it("new scenes inherit the look; defaults normalize", () => {
    const edited = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: { type: "setLook", look: { ...defaultLook(), exposure: 1.6 } },
    });
    const two = applyEditDemo(edited, { type: "addScene", id: "scene-2", duration_frames: 60 });
    expect(two.scenes?.[1].look?.exposure).toBe(1.6);
    expect(normalizeLook()).toEqual(defaultLook());
    expect(normalizeLook({ exposure: 2 }).bloom).toEqual(defaultLook().bloom);
    expect(normalizeMaterial({ base_color: { r: 1, g: 1, b: 1, a: 1 } })).toMatchObject({
      metallic: 0,
      roughness: 0.85,
      alpha_mode: "Opaque",
      cast_shadow: true,
    });
  });
});
