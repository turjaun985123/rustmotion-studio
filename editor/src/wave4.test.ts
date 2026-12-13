import { describe, expect, it } from "vitest";
import {
  assetKindFromPath,
  deriveDemoAssets,
  dropEditForAsset,
  formatBytes,
  shortSha,
  uniqueEntityId,
} from "./assets";
import { filterCommands, fuzzyScore, type CommandDef } from "./commands";
import { demoProject } from "./demoProject";
import { applyEditDemo } from "./edits";
import { STRINGS } from "./i18n";
import { FpsMeter, PreviewCache, PreviewScheduler, prefetchFrames } from "./preview";
import { normalizeLights } from "./types";

describe("command palette fuzzy filter", () => {
  const commands: CommandDef<null>[] = [
    { id: "save", title: "Save project", run: () => undefined },
    { id: "save-as", title: "Save project as (copies assets)", run: () => undefined },
    { id: "add-marker", title: "Add marker at playhead", keywords: "bookmark", run: () => undefined },
    { id: "export", title: "Export MP4", keywords: "render video", run: () => undefined },
  ];

  it("scores subsequence matches and rejects non-matches", () => {
    expect(fuzzyScore("", "anything")).toBe(0);
    expect(fuzzyScore("svp", "Save project")).not.toBeNull();
    expect(fuzzyScore("xyz", "Save project")).toBeNull();
    expect(fuzzyScore("save", "Save project")!).toBeGreaterThan(
      fuzzyScore("svprj", "Save project")!,
    );
  });

  it("filters and ranks, searching keywords too", () => {
    expect(filterCommands(commands, "").map((c) => c.id)).toEqual([
      "save",
      "save-as",
      "add-marker",
      "export",
    ]);
    expect(filterCommands(commands, "bookmark").map((c) => c.id)).toEqual(["add-marker"]);
    expect(filterCommands(commands, "render").map((c) => c.id)).toEqual(["export"]);
    expect(filterCommands(commands, "save")[0].id).toBe("save");
    expect(filterCommands(commands, "qqq")).toEqual([]);
  });
});

describe("preview cache / scheduler / fps", () => {
  it("LRU evicts least recently used", () => {
    const cache = new PreviewCache<string>(2);
    cache.set("a", "1");
    cache.set("b", "2");
    expect(cache.get("a")).toBe("1");
    cache.set("c", "3");
    expect(cache.has("b")).toBe(false);
    expect(cache.has("a")).toBe(true);
    expect(cache.size).toBe(2);
  });

  it("superseded requests resolve stale; identical keys coalesce", async () => {
    const scheduler = new PreviewScheduler<string>();
    let fetches = 0;
    const slow = () =>
      new Promise<string>((resolve) => {
        fetches += 1;
        setTimeout(() => resolve("slow"), 20);
      });
    const first = scheduler.request("f1", slow);
    const second = scheduler.request("f2", async () => "fast");
    expect((await second).stale).toBe(false);
    expect((await first).stale).toBe(true);

    const a = scheduler.request("same", slow);
    const b = scheduler.request("same", slow);
    await Promise.all([a, b]);
    expect(fetches).toBe(2); // f1 + one coalesced "same"
  });

  it("fps meter counts dropped frames with a fake clock", () => {
    const meter = new FpsMeter(30);
    let now = 0;
    for (let i = 0; i < 31; i += 1) {
      meter.frame(now);
      now += 1000 / 30;
    }
    expect(meter.stats.fps).toBeGreaterThan(25);
    expect(meter.stats.dropped).toBe(0);
    // A 200ms stall at 30fps drops about 5 frames.
    meter.frame(now + 200);
    expect(meter.stats.dropped).toBeGreaterThanOrEqual(4);
  });

  it("prefetch neighbours clamp to range", () => {
    expect(prefetchFrames(0, 360)).toEqual([1, 2]);
    expect(prefetchFrames(359, 360)).toEqual([357, 358]);
    expect(prefetchFrames(100, 360)).toEqual([98, 99, 101, 102]);
  });
});

describe("i18n tables", () => {
  it("en and bn have identical keys, all non-empty", () => {
    expect(Object.keys(STRINGS.bn).sort()).toEqual(Object.keys(STRINGS.en).sort());
    for (const table of Object.values(STRINGS)) {
      for (const value of Object.values(table)) {
        expect(value.trim().length).toBeGreaterThan(0);
      }
    }
  });
});

describe("asset browser model", () => {
  it("derives demo assets from references, unhashed", () => {
    const assets = deriveDemoAssets(demoProject);
    const paths = assets.map((a) => a.path);
    expect(paths).toContain("assets/Fox.glb");
    expect(paths).toContain("audio/music.wav");
    expect(paths).toContain("assets/badge.png");
    expect(paths).toContain("audio/line1.wav");
    expect(assets.every((a) => a.status === "unhashed")).toBe(true);
    expect(assets.find((a) => a.path.endsWith(".glb"))?.kind).toBe("model");
  });

  it("maps kinds, bytes and shas", () => {
    expect(assetKindFromPath("a/b.WAV")).toBe("audio");
    expect(assetKindFromPath("x.png")).toBe("image");
    expect(assetKindFromPath("x.ron")).toBe("other");
    expect(formatBytes(0)).toBe("—");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(shortSha("abcdef0123456789")).toBe("abcdef01");
    expect(shortSha(null)).toBe("—");
  });

  it("drop -> edit mapping by kind", () => {
    expect(
      dropEditForAsset({ id: "fox", path: "assets/Fox.glb", kind: "model" }, 30),
    ).toEqual({ type: "addCharacter", id: "fox", asset: "assets/Fox.glb" });
    expect(
      dropEditForAsset({ id: "music", path: "audio/music.wav", kind: "" }, 45),
    ).toEqual({ type: "addAudio", id: "music", file: "audio/music.wav", start_frame: 45 });
    expect(
      dropEditForAsset({ id: "badge", path: "assets/badge.png", kind: "image" }, 10, {
        durationFrames: 60,
      }),
    ).toEqual({
      type: "addImageLayer",
      id: "badge",
      asset: "assets/badge.png",
      start_frame: 10,
      duration_frames: 60,
    });
    expect(dropEditForAsset({ id: "f", path: "font.ttf", kind: "font" }, 0)).toBeNull();
    expect(uniqueEntityId("Fox.glb", ["fox"])).toBe("fox-2");
  });
});

describe("Wave 4 demo edits", () => {
  const amber = { r: 1, g: 0.7, b: 0.25, a: 1 };

  it("marker add appends (backend order), update/delete by index", () => {
    let project = applyEditDemo(demoProject, {
      type: "addMarker",
      name: "Mid",
      frame: 150,
      color: amber,
    });
    expect(project.markers?.at(-1)?.name).toBe("Mid");
    const index = (project.markers ?? []).findIndex((m) => m.name === "Mid");
    project = applyEditDemo(project, {
      type: "updateMarker",
      index,
      name: "Middle",
      frame: 5,
      color: amber,
    });
    expect(project.markers?.[index].name).toBe("Middle");
    project = applyEditDemo(project, { type: "deleteMarker", index });
    expect(project.markers?.some((m) => m.name === "Middle")).toBe(false);
    expect(() =>
      applyEditDemo(project, { type: "deleteMarker", index: 99 }),
    ).toThrow("out of range");
    expect(() =>
      applyEditDemo(project, { type: "addMarker", name: " ", frame: 0, color: amber }),
    ).toThrow("must not be empty");
  });

  it("region add/update/delete validates the span", () => {
    const project = applyEditDemo(demoProject, {
      type: "addRegion",
      name: "New",
      start_frame: 20,
      end_frame: 80,
      color: amber,
    });
    expect(project.regions?.some((r) => r.name === "New")).toBe(true);
    expect(() =>
      applyEditDemo(project, {
        type: "addRegion",
        name: "Bad",
        start_frame: 80,
        end_frame: 80,
        color: amber,
      }),
    ).toThrow("after start_frame");
  });

  it("setLights validates and lands in the scene", () => {
    const lights = normalizeLights(demoProject.lights);
    lights.point = [
      ...lights.point,
      {
        uid: "",
        id: "extra",
        label: "",
        group: "",
        muted: false,
        solo: false,
        color_temperature_kelvin: null,
        cast_shadow: false,
        position: { x: 0, y: 2, z: 0 },
        color: { r: 1, g: 1, b: 1, a: 1 },
        intensity: 2,
        range: 5,
      },
    ];
    const project = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: { type: "setLights", lights },
    });
    expect(project.scenes?.[0].lights.point).toHaveLength(2);
    expect(project.lights.point).toHaveLength(2);
    const bad = normalizeLights(demoProject.lights);
    bad.ambient.intensity = -1;
    expect(() =>
      applyEditDemo(demoProject, {
        type: "inScene",
        scene: 0,
        edit: { type: "setLights", lights: bad },
      }),
    ).toThrow("intensity");
    expect(() =>
      applyEditDemo(demoProject, { type: "setLights", lights }),
    ).toThrow("inScene");
  });

  it("setTrackKeys upserts and validates keys/target", () => {
    const project = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: {
        type: "setTrackKeys",
        target: "ground",
        property: "Scale",
        keys: [
          { time: 0, value: { x: 30, y: 1, z: 30 } },
          { time: 2, value: { x: 32, y: 1, z: 32 }, easing: "Cubic" },
        ],
        loop_mode: "Once",
      },
    });
    expect(project.scenes?.[0].tracks).toHaveLength(2);
    const updated = applyEditDemo(project, {
      type: "setTrackKeys",
      target: "lantern",
      property: "Position",
      keys: [{ time: 0, value: { x: 0, y: 0, z: 0 } }],
      loop_mode: "Loop",
    });
    expect(updated.tracks.filter((t) => t.target === "lantern")).toHaveLength(1);
    expect(updated.tracks.find((t) => t.target === "lantern")?.uid).toBe(
      "track-lantern-pos",
    );
    expect(() =>
      applyEditDemo(demoProject, {
        type: "setTrackKeys",
        target: "nope",
        property: "Position",
        keys: [{ time: 0, value: { x: 0, y: 0, z: 0 } }],
        loop_mode: "Once",
      }),
    ).toThrow("unknown object");
    const removed = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: {
        type: "setTrackKeys",
        target: "lantern",
        property: "Position",
        keys: [],
        loop_mode: "Once",
      },
    });
    expect(removed.tracks.some((t) => t.target === "lantern")).toBe(false);
  });

  it("addCharacter/addAudio/addImageLayer with defaults + dup checks", () => {
    let project = applyEditDemo(demoProject, {
      type: "inScene",
      scene: 0,
      edit: { type: "addCharacter", id: "fox-2", asset: "assets/Fox.glb" },
    });
    expect(project.scenes?.[0].characters.map((c) => c.id)).toContain("fox-2");
    project = applyEditDemo(project, {
      type: "addAudio",
      id: "sting",
      file: "audio/music.wav",
      start_frame: 300,
    });
    const sting = project.scenes?.[0].audio_clips.find((c) => c.id === "sting");
    expect(sting).toMatchObject({ start_frame: 300, duration_frames: null, gain_db: 0 });
    project = applyEditDemo(project, {
      type: "addImageLayer",
      id: "badge-2",
      asset: "assets/badge.png",
      start_frame: 30,
      duration_frames: 90,
    });
    const layer = project.scenes?.[0].layers.find((l) => l.id === "badge-2");
    expect(layer?.kind).toEqual({ Image: { asset: "assets/badge.png" } });
    expect(() =>
      applyEditDemo(project, { type: "addCharacter", id: "fox", asset: "x.glb" }),
    ).toThrow("duplicate id");
  });
});
