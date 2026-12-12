import { describe, expect, it } from "vitest";
import {
  addKey,
  applyEasing,
  deleteKey,
  frameToTime,
  moveKey,
  sampleCurve,
  sampleTrack,
  setKeyEasing,
  sortKeys,
  timeToFrame,
  validateKeys,
  valueRange,
} from "./curves";
import type { Vec3Keyframe } from "./types";

const keys: Vec3Keyframe[] = [
  { time: 0, value: { x: 0, y: 0, z: 1 }, easing: "Linear" },
  { time: 1, value: { x: 2, y: 4, z: 1 }, easing: "Smoothstep" },
  { time: 2, value: { x: 2, y: 0, z: 3 }, easing: "Linear" },
];

describe("applyEasing", () => {
  it("matches rm-animation formulas", () => {
    expect(applyEasing("Linear", 0.3)).toBeCloseTo(0.3);
    expect(applyEasing(undefined, 0.3)).toBeCloseTo(0.3);
    expect(applyEasing("Step", 0.99)).toBe(0);
    expect(applyEasing("Step", 1)).toBe(1);
    expect(applyEasing("Smoothstep", 0.5)).toBeCloseTo(0.5);
    expect(applyEasing("Smoothstep", 0.25)).toBeCloseTo(0.15625);
    expect(applyEasing("Cubic", 0.5)).toBeCloseTo(0.5);
    expect(applyEasing("Cubic", 0.25)).toBeCloseTo(0.0625);
  });

  it("solves cubic bezier easing (identity and ease-in-out)", () => {
    const identity = { Bezier: { x1: 0, y1: 0, x2: 1, y2: 1 } };
    expect(applyEasing(identity, 0.37)).toBeCloseTo(0.37, 3);
    const easeInOut = { Bezier: { x1: 0.42, y1: 0, x2: 0.58, y2: 1 } };
    expect(applyEasing(easeInOut, 0)).toBe(0);
    expect(applyEasing(easeInOut, 1)).toBe(1);
    expect(applyEasing(easeInOut, 0.5)).toBeCloseTo(0.5, 3);
    expect(applyEasing(easeInOut, 0.25)).toBeLessThan(0.25);
    expect(applyEasing(easeInOut, 0.75)).toBeGreaterThan(0.75);
  });

  it("clamps t outside [0,1]", () => {
    expect(applyEasing("Linear", -1)).toBe(0);
    expect(applyEasing("Cubic", 2)).toBe(1);
  });
});

describe("sampleTrack", () => {
  it("interpolates with the starting key's easing", () => {
    expect(sampleTrack(keys, 0.5)).toEqual({ x: 1, y: 2, z: 1 });
    // Smoothstep segment 1..2 at midpoint is still halfway.
    expect(sampleTrack(keys, 1.5).y).toBeCloseTo(2);
    expect(sampleTrack(keys, 1.25).y).toBeCloseTo(4 - 4 * 0.15625);
  });

  it("clamps outside the keyed range in Once mode", () => {
    expect(sampleTrack(keys, -5).x).toBe(0);
    expect(sampleTrack(keys, 99).z).toBe(3);
  });

  it("wraps in Loop and PingPong modes", () => {
    expect(sampleTrack(keys, 2.5, "Loop").x).toBeCloseTo(1);
    expect(sampleTrack(keys, 3, "PingPong").y).toBeCloseTo(4);
    expect(sampleTrack(keys, 2.5, "PingPong").y).toBeCloseTo(2);
  });

  it("handles empty and single-key tracks", () => {
    expect(sampleTrack([], 1)).toEqual({ x: 0, y: 0, z: 0 });
    expect(sampleTrack([keys[0]], 9).z).toBe(1);
  });
});

describe("key editing", () => {
  it("sorts and inserts, replacing same-time keys", () => {
    const shuffled = sortKeys([keys[2], keys[0], keys[1]]);
    expect(shuffled.map((k) => k.time)).toEqual([0, 1, 2]);
    const replaced = addKey(keys, { time: 1, value: { x: 9, y: 9, z: 9 } });
    expect(replaced).toHaveLength(3);
    expect(replaced[1].value.x).toBe(9);
    const inserted = addKey(keys, { time: 0.5, value: { x: 1, y: 1, z: 1 } });
    expect(inserted.map((k) => k.time)).toEqual([0, 0.5, 1, 2]);
  });

  it("moves a key keeping times strictly increasing", () => {
    const moved = moveKey(keys, 0, 1, { x: 5, y: 5, z: 5 });
    const times = moved.map((k) => k.time);
    expect(times[0]).toBeLessThan(times[1]);
    expect(times[1]).toBeLessThan(times[2]);
    expect(moveKey(keys, 99, 0, keys[0].value)).toBe(keys);
  });

  it("deletes and re-eases keys immutably", () => {
    expect(deleteKey(keys, 1).map((k) => k.time)).toEqual([0, 2]);
    const eased = setKeyEasing(keys, 0, "Step");
    expect(eased[0].easing).toBe("Step");
    expect(keys[0].easing).toBe("Linear");
  });

  it("validates like rm-animation Track::validate", () => {
    expect(() => validateKeys([])).toThrow("no keyframes");
    expect(() => validateKeys([keys[1], keys[0]])).toThrow("strictly increasing");
    expect(() =>
      validateKeys([{ time: -1, value: { x: 0, y: 0, z: 0 } }]),
    ).toThrow("finite and >= 0");
    expect(() =>
      validateKeys([
        { time: 0, value: { x: 0, y: 0, z: 0 }, easing: { Bezier: { x1: 2, y1: 0, x2: 0, y2: 0 } } },
      ]),
    ).toThrow("bezier");
    expect(() => validateKeys(keys)).not.toThrow();
  });
});

describe("curve sampling helpers", () => {
  it("converts frame <-> time", () => {
    expect(frameToTime(90, 30)).toBe(3);
    expect(timeToFrame(1.5, 30)).toBe(45);
    expect(timeToFrame(frameToTime(37, 24), 24)).toBe(37);
  });

  it("samples one axis and computes padded value range", () => {
    const curve = sampleCurve(keys, "y", 0, 2, 5);
    expect(curve.map((p) => p.time)).toEqual([0, 0.5, 1, 1.5, 2]);
    expect(curve[2].value).toBe(4);
    const range = valueRange(keys);
    expect(range.min).toBeLessThan(0);
    expect(range.max).toBeGreaterThan(4);
    expect(valueRange([])).toEqual({ min: -1, max: 1 });
  });
});
