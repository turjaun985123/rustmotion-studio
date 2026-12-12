import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";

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
