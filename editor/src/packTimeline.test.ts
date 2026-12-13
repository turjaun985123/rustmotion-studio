import { describe, expect, it } from "vitest";
import {
  activeChannels, advancePlayback, bakeCurve, clipEnd, curveValueRange,
  deleteKeys, evaluateCurve, findOverlaps, fitWindow, formatTimecode,
  frameToPixel, frameToSeconds, markersInRange, moveClip, moveKeys,
  nextMarker, parseTimecode, pixelToFrame, prevMarker, rippleDelete,
  rippleInsert, rulerStep, rulerTicks, scaleKeys, secondsToFrame,
  simplifyKeys, snapFrame, splitClip, trimClipEnd, trimClipStart,
  upsertKey, zoomWindow, type Clip, type Keyframe,
} from "./packTimeline";

const clip = (id: string, start: number, duration: number, trackId = "v1"): Clip =>
  ({ id, trackId, start, duration, sourceIn: 0 });

describe("time + window + ruler", () => {
  it("frame/time/timecode round trip", () => {
    expect(frameToSeconds(60, 30)).toBe(2);
    expect(secondsToFrame(2, 30)).toBe(60);
    expect(formatTimecode(30 * 3661 + 15, 30)).toBe("01:01:01:15");
    expect(parseTimecode("01:01:01:15", 30)).toBe(30 * 3661 + 15);
    expect(parseTimecode("bad", 30)).toBeNull();
    expect(parseTimecode("00:00:00:30", 30)).toBeNull();
  });
  it("zoom keeps anchor frame fixed; fit + pixel mapping", () => {
    const w = { startFrame: 0, framesPerPixel: 2 };
    const zoomed = zoomWindow(w, 2, 100);
    expect(pixelToFrame(zoomed, 100)).toBeCloseTo(pixelToFrame(w, 100));
    expect(frameToPixel(fitWindow(600, 300), 600)).toBeCloseTo(300);
  });
  it("ruler steps are nice and ticks ordered", () => {
    expect(rulerStep(0.1)).toBe(10);
    const ticks = rulerTicks({ startFrame: 3, framesPerPixel: 1 }, 500);
    expect(ticks[0]).toBeGreaterThanOrEqual(3);
    expect(ticks).toEqual([...ticks].sort((a, b) => a - b));
  });
});

describe("clips", () => {
  it("overlap detection is per-track", () => {
    expect(findOverlaps([clip("a", 0, 10), clip("b", 5, 10), clip("c", 5, 10, "v2")]))
      .toEqual([["a", "b"]]);
  });
  it("move/trim/split", () => {
    expect(moveClip(clip("a", 0, 10), -5).start).toBe(0);
    const trimmed = trimClipStart({ ...clip("a", 10, 20), sourceIn: 5 }, 15);
    expect(trimmed).toMatchObject({ start: 15, duration: 15, sourceIn: 10 });
    expect(clipEnd(trimClipEnd(clip("a", 0, 10), 8))).toBe(8);
    expect(clipEnd(trimClipEnd(clip("a", 0, 10), 99, 12))).toBe(12);
    const parts = splitClip(clip("a", 0, 10), 4, "b");
    expect(parts?.[0].duration).toBe(4);
    expect(parts?.[1]).toMatchObject({ id: "b", start: 4, duration: 6, sourceIn: 4 });
    expect(splitClip(clip("a", 0, 10), 0, "b")).toBeNull();
  });
  it("ripple delete/insert shift same track only", () => {
    const clips = [clip("a", 0, 10), clip("b", 10, 10), clip("c", 10, 10, "v2")];
    const after = rippleDelete(clips, "a");
    expect(after.find((c) => c.id === "b")?.start).toBe(0);
    expect(after.find((c) => c.id === "c")?.start).toBe(10);
    const inserted = rippleInsert(clips, clip("x", 10, 5));
    expect(inserted.find((c) => c.id === "b")?.start).toBe(15);
  });
  it("markers + snap", () => {
    const markers = [
      { id: "m1", frame: 10, label: "A" }, { id: "m2", frame: 50, label: "B" },
    ];
    expect(markersInRange(markers, 0, 20).map((m) => m.id)).toEqual(["m1"]);
    expect(nextMarker(markers, 10)?.id).toBe("m2");
    expect(prevMarker(markers, 50)?.id).toBe("m1");
    expect(snapFrame(48, [10, 50], 5)).toBe(50);
    expect(snapFrame(40, [10, 50], 5)).toBe(40);
  });
  it("playback loops and stops at end", () => {
    const base = { frame: 95, playing: true, loopStart: 0, loopEnd: 99, rate: 1 };
    expect(advancePlayback(base, 10, 100).frame).toBe(5);
    const noLoop = { frame: 95, playing: true, loopStart: null, loopEnd: null, rate: 1 };
    const stopped = advancePlayback(noLoop, 10, 100);
    expect(stopped).toMatchObject({ frame: 99, playing: false });
    expect(advancePlayback({ ...base, playing: false }, 10, 100).frame).toBe(95);
  });
});

describe("curves", () => {
  const keys: Keyframe[] = [
    { frame: 0, value: 0, mode: "linear" },
    { frame: 10, value: 10, mode: "linear" },
  ];
  it("linear/step/flat/auto/bezier evaluation", () => {
    expect(evaluateCurve(keys, 5)).toBeCloseTo(5);
    expect(evaluateCurve(keys, -5)).toBe(0);
    expect(evaluateCurve(keys, 99)).toBe(10);
    expect(evaluateCurve([{ frame: 0, value: 3, mode: "step" }, { frame: 10, value: 9, mode: "step" }], 9)).toBe(3);
    const flat: Keyframe[] = [
      { frame: 0, value: 0, mode: "flat" }, { frame: 10, value: 10, mode: "flat" },
    ];
    expect(evaluateCurve(flat, 5)).toBeCloseTo(5);
    expect(evaluateCurve(flat, 1)).toBeLessThan(1);
    const auto: Keyframe[] = [
      { frame: 0, value: 0, mode: "auto" },
      { frame: 10, value: 10, mode: "auto" },
      { frame: 20, value: 10, mode: "auto" },
    ];
    expect(evaluateCurve(auto, 10)).toBeCloseTo(10);
    const bez: Keyframe[] = [
      { frame: 0, value: 0, mode: "bezier", outHandle: { dFrame: 3, dValue: 0 } },
      { frame: 10, value: 10, mode: "bezier", inHandle: { dFrame: -3, dValue: 0 } },
    ];
    expect(evaluateCurve(bez, 5)).toBeCloseTo(5, 1);
    expect(evaluateCurve([], 5)).toBe(0);
  });
  it("key editing ops", () => {
    let ks = upsertKey(keys, { frame: 10, value: 20, mode: "linear" });
    expect(ks).toHaveLength(2);
    expect(ks[1]?.value).toBe(20);
    ks = moveKeys(ks, new Set([10]), 5, 1);
    expect(ks[1]).toMatchObject({ frame: 15, value: 21 });
    ks = scaleKeys(ks, new Set([15]), 0, 2);
    expect(ks[1]?.frame).toBe(30);
    expect(deleteKeys(ks, new Set([0]))).toHaveLength(1);
  });
  it("range, simplify, bake, active channels", () => {
    expect(curveValueRange(keys)).toEqual({ min: 0, max: 10 });
    const dense: Keyframe[] = [0, 5, 10].map((f) => ({ frame: f, value: f, mode: "linear" as const }));
    expect(simplifyKeys(dense, 0.01)).toHaveLength(2);
    expect(bakeCurve(keys, 0, 2)).toEqual([0, 1, 2]);
    expect(activeChannels([{ id: "x", label: "X", keys }], 5)).toEqual(["x"]);
    expect(activeChannels([{ id: "x", label: "X", keys }], 0)).toEqual([]);
  });
});
