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
