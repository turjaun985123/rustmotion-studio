import { describe, expect, it } from "vitest";
import {
  clampMove,
  clampTrim,
  frameToPx,
  frameToTimecode,
  gridCandidates,
  pxToFrame,
  rulerStep,
  snapFrame,
} from "./timeline";

describe("frame/pixel conversion", () => {
  it("round-trips at several zooms", () => {
    for (const zoom of [0.5, 1, 2.2, 8]) {
      expect(pxToFrame(frameToPx(137, zoom), zoom)).toBe(137);
    }
  });
  it("formats timecode", () => {
    expect(frameToTimecode(0, 30)).toBe("00:00:00");
    expect(frameToTimecode(50, 30)).toBe("00:01:20");
    expect(frameToTimecode(360, 30)).toBe("00:12:00");
  });
});

describe("snapping", () => {
  it("snaps to the nearest candidate within threshold", () => {
    expect(snapFrame(102, [90, 100, 114], 4, true)).toBe(100);
    expect(snapFrame(112, [90, 100, 114], 4, true)).toBe(114);
  });
  it("does not snap when far or disabled", () => {
    expect(snapFrame(107, [100, 114], 4, true)).toBe(107);
    expect(snapFrame(102, [100], 4, false)).toBe(102);
  });
  it("builds grid candidates", () => {
    expect(gridCandidates(90, 30)).toEqual([0, 30, 60, 90]);
  });
});

describe("clip drag math", () => {
  it("clamps moves inside the project", () => {
    expect(clampMove({ start: 24, duration: 78 }, -10, 360)).toEqual({ start: 0, duration: 78 });
    expect(clampMove({ start: 24, duration: 78 }, 400, 360)).toEqual({ start: 282, duration: 78 });
    expect(clampMove({ start: 24, duration: 78 }, 60, 360)).toEqual({ start: 60, duration: 78 });
  });
  it("clamps left trim keeping the end fixed, min duration 1", () => {
    expect(clampTrim({ start: 35, duration: 165 }, "left", 50, 360)).toEqual({
      start: 50,
      duration: 150,
    });
    expect(clampTrim({ start: 35, duration: 165 }, "left", 500, 360)).toEqual({
      start: 199,
      duration: 1,
    });
    expect(clampTrim({ start: 35, duration: 165 }, "left", -5, 360)).toEqual({
      start: 0,
      duration: 200,
    });
  });
  it("clamps right trim keeping the start fixed", () => {
    expect(clampTrim({ start: 35, duration: 165 }, "right", 180, 360)).toEqual({
      start: 35,
      duration: 145,
    });
    expect(clampTrim({ start: 35, duration: 165 }, "right", 999, 360)).toEqual({
      start: 35,
      duration: 325,
    });
    expect(clampTrim({ start: 35, duration: 165 }, "right", 10, 360)).toEqual({
      start: 35,
      duration: 1,
    });
  });
});

describe("ruler", () => {
  it("picks readable steps", () => {
    expect(rulerStep(8, 30)).toBe(10);
    expect(rulerStep(2.2, 30)).toBe(30);
    expect(rulerStep(0.5, 30)).toBe(150);
  });
});
