import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import { EditorStore, shouldAutosave, summarizeEdit } from "./store";
import type { Edit, Project } from "./types";

/** Demo-mode handlers, same wiring as App. */
function demoStore(now = () => 1000) {
  const history = new History();
  return new EditorStore(
    demoProject,
    {
      applyEdit: async (edit, state) => {
        const next = applyEditDemo(state.project, edit);
        history.push(state.project);
        return {
          project: next,
          dirty: true,
          canUndo: history.canUndo,
          canRedo: history.canRedo,
        };
      },
      undo: async (state) => {
        const previous = history.undo(state.project);
        return previous
          ? { project: previous, dirty: true, canUndo: history.canUndo, canRedo: history.canRedo }
          : null;
      },
      redo: async (state) => {
        const next = history.redo(state.project);
        return next
          ? { project: next, dirty: true, canUndo: history.canUndo, canRedo: history.canRedo }
          : null;
      },
    },
    now,
  );
}

describe("EditorStore dispatch", () => {
  it("applies edits, bumps revision and logs a summary", async () => {
    const store = demoStore();
    const before = store.getState().revision;
    await store.dispatch({
      type: "edit",
      edit: { type: "addMarker", name: "Intro", frame: 10, color: { r: 1, g: 0, b: 0, a: 1 } },
    });
    const state = store.getState();
    expect(state.project.markers?.some((m) => m.name === "Intro")).toBe(true);
    expect(state.dirty).toBe(true);
    expect(state.canUndo).toBe(true);
    expect(state.revision).toBe(before + 1);
    expect(state.events.at(-1)).toMatchObject({
      kind: "edit",
      summary: 'Add marker "Intro" at frame 10',
    });
  });

  it("undo/redo round-trip through dispatch", async () => {
    const store = demoStore();
    await store.dispatch({
      type: "edit",
      edit: { type: "deleteMarker", index: 0 },
    });
    const afterDelete = store.getState().project.markers?.length;
    await store.dispatch({ type: "undo" });
    expect(store.getState().project.markers?.length).toBe((afterDelete ?? 0) + 1);
    expect(store.getState().events.at(-1)?.kind).toBe("undo");
    await store.dispatch({ type: "redo" });
    expect(store.getState().project.markers?.length).toBe(afterDelete);
  });

  it("select/seek/step/tick with loop region", async () => {
    const store = demoStore();
    await store.dispatch({ type: "select", selection: { kind: "lights" } });
    expect(store.getState().selection).toEqual({ kind: "lights" });
    await store.dispatch({ type: "seek", frame: 95 });
    await store.dispatch({ type: "setLoopRegion", region: { start: 90, end: 100, label: "R" } });
    for (let i = 0; i < 5; i += 1) {
      await store.dispatch({ type: "tick", totalFrames: 360 });
    }
    expect(store.getState().playhead).toBe(90);
    await store.dispatch({ type: "setLoopRegion", region: null });
    await store.dispatch({ type: "seek", frame: 359 });
    await store.dispatch({ type: "tick", totalFrames: 360 });
    expect(store.getState().playhead).toBe(0);
    await store.dispatch({ type: "step", delta: -5, totalFrames: 360 });
    expect(store.getState().playhead).toBe(0);
  });

  it("records structured errors and dismisses them", async () => {
    const store = demoStore();
    await store.dispatch({ type: "reportError", code: "E_EDIT", message: "boom" });
    const error = store.getState().errors.at(-1);
    expect(error).toMatchObject({ code: "E_EDIT", message: "boom" });
    expect(store.getState().events.at(-1)?.kind).toBe("error");
    await store.dispatch({ type: "dismissError", seq: error?.seq ?? -1 });
    expect(store.getState().errors).toHaveLength(0);
  });

  it("notifies subscribers and unsubscribes", async () => {
    const store = demoStore();
    let calls = 0;
    const off = store.subscribe(() => {
      calls += 1;
    });
    await store.dispatch({ type: "play" });
    expect(store.getState().playing).toBe(true);
    off();
    await store.dispatch({ type: "pause" });
    expect(calls).toBe(1);
  });
});

describe("summarizeEdit", () => {
  it("covers wrappers and Wave 4 edits", () => {
    expect(
      summarizeEdit({ type: "inScene", scene: 1, edit: { type: "deleteLayer", index: 2 } }),
    ).toBe("Delete layer #3 (scene 2)");
    expect(
      summarizeEdit({
        type: "setTrackKeys",
        target: "lantern",
        property: "Position",
        keys: [{ time: 0, value: { x: 0, y: 0, z: 0 } }],
        loop_mode: "Once",
      }),
    ).toContain("lantern Position");
    const lights = summarizeEdit({
      type: "setLights",
      lights: {
        directional: null,
        ambient: {
          label: "",
          group: "",
          muted: false,
          solo: false,
          color_temperature_kelvin: null,
          color: { r: 1, g: 1, b: 1, a: 1 },
          intensity: 0.25,
        },
        point: [],
        spot: [],
        hemisphere: null,
        area: [],
        units: "Legacy",
      },
    } satisfies Edit);
    expect(lights).toContain("Set lights");
  });
});

describe("shouldAutosave", () => {
  it("only in Tauri, only when dirty, at most once per interval", () => {
    expect(shouldAutosave({ tauri: false, dirty: true, now: 0, lastAutosaveAt: null })).toBe(false);
    expect(shouldAutosave({ tauri: true, dirty: false, now: 0, lastAutosaveAt: null })).toBe(false);
    expect(shouldAutosave({ tauri: true, dirty: true, now: 0, lastAutosaveAt: null })).toBe(true);
    expect(
      shouldAutosave({ tauri: true, dirty: true, now: 10_000, lastAutosaveAt: 0 }),
    ).toBe(false);
    expect(
      shouldAutosave({ tauri: true, dirty: true, now: 30_000, lastAutosaveAt: 0 }),
    ).toBe(true);
  });
});

describe("demo project shape", () => {
  it("carries markers, regions, a track and a point light", () => {
    const project: Project = demoProject;
    expect(project.markers?.length).toBeGreaterThan(0);
    expect(project.regions?.length).toBeGreaterThan(0);
    expect(project.tracks[0]?.target).toBe("lantern");
    expect(project.lights.point?.[0]?.id).toBe("lantern-glow");
  });
});
