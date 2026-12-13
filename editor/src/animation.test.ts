import { describe, expect, it } from "vitest";
import {
  activeShotAtFrame,
  animValueRange,
  applyCurveEasing,
  blendTreeWeights,
  conditionLabel,
  curvePixelToPoint,
  curvePointToPixel,
  deleteSelectedKeys,
  denormalizeValue,
  dragTangentHandle,
  easingPresetByName,
  emptyAnimationSystem,
  evaluateAnimTrack,
  evaluateAnimTrackComponent,
  fitCurveView,
  fitZoomPxPerFrame,
  flattenLayerTracks,
  hasAnimationData,
  isKeySelected,
  keyTangentSlopes,
  moveSelectedKeys,
  normalizeAnimationSystem,
  normalizeValue,
  panCurveView,
  parameterValueAtFrame,
  playheadFollowScroll,
  sampleAnimTrack,
  selectAllTrackKeys,
  selectedKeys,
  selectionCount,
  setSelectedInterpolation,
  setSelectedTangentMode,
  shotProgress,
  snapFrameToSources,
  snapTime,
  stateMachineGraph,
  toggleKeySelection,
  transitionLabel,
  zoomCurveView,
  zoomToFrameRange,
} from "./animation";
import type {
  AnimKey,
  AnimTrack,
  AnimValue,
  Shot,
  StateMachine,
} from "./types";

let keySeq = 0;
function key(time: number, value: AnimValue, patch: Partial<AnimKey> = {}): AnimKey {
  keySeq += 1;
  return {
    id: `k${keySeq}`,
    time,
    value,
    interpolation: "Linear",
    tangent_mode: "Auto",
    in_handle: [0, 0, 0, 0],
    out_handle: [0, 0, 0, 0],
    in_handle_time: 0.25,
    out_handle_time: 0.25,
    ...patch,
  };
}
function track(keys: AnimKey[], patch: Partial<AnimTrack> = {}): AnimTrack {
  return {
    id: "track-1",
    name: "track",
    target: "fox.position",
    keys,
    pre_infinity: "Constant",
    post_infinity: "Constant",
    muted: false,
    ...patch,
  };
}
const scalar = (t: AnimTrack, time: number) =>
  evaluateAnimTrackComponent(t, time, 0);

describe("evaluateAnimTrack interpolation", () => {
  it("steps and lerps scalar keys (segment uses starting key mode)", () => {
    const stepped = track([
      key(0, { Scalar: 2 }, { interpolation: "Stepped" }),
      key(1, { Scalar: 6 }),
      key(2, { Scalar: 10 }),
    ]);
    expect(scalar(stepped, 0.99)).toBe(2);
    expect(scalar(stepped, 1)).toBe(6);
    expect(scalar(stepped, 1.5)).toBe(8);
  });

  it("cubic Hermite with flat tangents is smoothstep-shaped", () => {
    const t = track([
      key(0, { Scalar: 0 }, { interpolation: "Cubic", tangent_mode: "Flat" }),
      key(1, { Scalar: 1 }, { tangent_mode: "Flat" }),
    ]);
    expect(scalar(t, 0.5)).toBeCloseTo(0.5);
    expect(scalar(t, 0.25)).toBeCloseTo(0.15625);
  });

  it("cubic Auto tangents are Catmull-Rom (one-sided at ends)", () => {
    const keys = [
      key(0, { Scalar: 0 }, { interpolation: "Cubic" }),
      key(1, { Scalar: 1 }, { interpolation: "Cubic" }),
      key(2, { Scalar: 1 }, { interpolation: "Cubic" }),
    ];
    expect(keyTangentSlopes(keys, 0).out[0]).toBeCloseTo(1);
    expect(keyTangentSlopes(keys, 1).in[0]).toBeCloseTo(0.5);
    expect(keyTangentSlopes(keys, 1).out[0]).toBeCloseTo(0.5);
    expect(scalar(track(keys), 0.5)).toBeCloseTo(0.5625);
  });

  it("broken tangent slope is handle offset / handle time (zero-guarded)", () => {
    const keys = [
      key(0, { Scalar: 0 }, {
        interpolation: "Cubic",
        tangent_mode: "Broken",
        out_handle: [2, 0, 0, 0],
        out_handle_time: 0.5,
      }),
      key(1, { Scalar: 0 }, {
        tangent_mode: "Broken",
        in_handle: [3, 0, 0, 0],
        in_handle_time: 0,
      }),
    ];
    expect(keyTangentSlopes(keys, 0).out[0]).toBeCloseTo(4);
    expect(keyTangentSlopes(keys, 1).in[0]).toBe(0);
    expect(scalar(track(keys), 0.5)).toBeCloseTo(0.5);
  });

  it("aligned tangents average the in/out broken slopes", () => {
    const keys = [
      key(1, { Scalar: 5 }, {
        tangent_mode: "Aligned",
        in_handle: [1, 0, 0, 0],
        in_handle_time: 0.5,
        out_handle: [3, 0, 0, 0],
        out_handle_time: 0.5,
      }),
    ];
    const slopes = keyTangentSlopes(keys, 0);
    expect(slopes.in[0]).toBeCloseTo(4);
    expect(slopes.out[0]).toBeCloseTo(4);
  });

  it("aligned tangents with zero handles fall back to Auto (core)", () => {
    const keys = [
      key(0, { Scalar: 0 }),
      key(1, { Scalar: 1 }, { tangent_mode: "Aligned" }),
      key(2, { Scalar: 3 }),
    ];
    expect(keyTangentSlopes(keys, 1).in[0]).toBeCloseTo(1.5);
    expect(keyTangentSlopes(keys, 1).out[0]).toBeCloseTo(1.5);
  });

  it("quat keys slerp on linear segments and stay normalized", () => {
    const t = track([
      key(0, { Quat: [0, 0, 0, 1] }),
      key(1, { Quat: [0, 0, 1, 0] }),
    ]);
    const mid = evaluateAnimTrack(t, 0.5);
    expect(mid).not.toBeNull();
    if (mid && "Quat" in mid) {
      expect(mid.Quat[2]).toBeCloseTo(Math.SQRT1_2, 4);
      expect(mid.Quat[3]).toBeCloseTo(Math.SQRT1_2, 4);
    } else {
      throw new Error("expected Quat value");
    }
  });

  it("bezier keys evaluate as a (time, value) cubic bezier", () => {
    const t = track([
      key(0, { Scalar: 0 }, {
        interpolation: "Bezier",
        tangent_mode: "Broken",
        out_handle: [0, 0, 0, 0],
        out_handle_time: 1 / 3,
      }),
      key(1, { Scalar: 1 }, {
        tangent_mode: "Broken",
        in_handle: [0, 0, 0, 0],
        in_handle_time: 1 / 3,
      }),
    ]);
    expect(scalar(t, 0.5)).toBeCloseTo(0.5, 4);
    expect(scalar(t, 0.25)).toBeCloseTo(0.15625, 4);
    expect(scalar(t, 0)).toBe(0);
    expect(scalar(t, 1)).toBe(1);
  });

  it("interpolates Vec3/Color components; Bool/Discrete step", () => {
    const vec = track([
      key(0, { Vec3: [0, 10, 0] }),
      key(2, { Vec3: [4, 0, 2] }),
    ]);
    expect(evaluateAnimTrack(vec, 1)).toEqual({ Vec3: [2, 5, 1] });
    const bool = track([key(0, { Bool: false }), key(1, { Bool: true })]);
    expect(evaluateAnimTrack(bool, 0.99)).toEqual({ Bool: false });
    expect(evaluateAnimTrack(bool, 1)).toEqual({ Bool: true });
    const discrete = track([
      key(0, { Discrete: "Survey" }),
      key(1, { Discrete: "Walk" }),
    ]);
    expect(evaluateAnimTrack(discrete, 0.5)).toEqual({ Discrete: "Survey" });
  });

  it("handles empty and single-key tracks", () => {
    expect(evaluateAnimTrack(track([]), 1)).toBeNull();
    const single = track([key(2, { Scalar: 7 })]);
    expect(scalar(single, -5)).toBe(7);
    expect(scalar(single, 99)).toBe(7);
    // Core holds a single key's value under every infinity mode.
    const ramp = track(
      [
        key(2, { Scalar: 7 }, {
          tangent_mode: "Broken",
          out_handle: [3, 0, 0, 0],
          out_handle_time: 1,
        }),
      ],
      { post_infinity: "Linear" },
    );
    expect(scalar(ramp, 4)).toBe(7);
  });
});

describe("infinity modes", () => {
  const ramp = (mode: AnimTrack["post_infinity"]) =>
    track([key(0, { Scalar: 0 }), key(2, { Scalar: 10 })], {
      pre_infinity: mode,
      post_infinity: mode,
    });

  it("constant clamps to the endpoint values", () => {
    expect(scalar(ramp("Constant"), -3)).toBe(0);
    expect(scalar(ramp("Constant"), 9)).toBe(10);
  });

  it("linear extrapolates along the endpoint tangent", () => {
    const t = track(
      [
        key(1, { Scalar: 10 }, {
          tangent_mode: "Broken",
          in_handle: [2, 0, 0, 0],
          in_handle_time: 1,
        }),
        key(2, { Scalar: 14 }, {
          tangent_mode: "Broken",
          out_handle: [4, 0, 0, 0],
          out_handle_time: 1,
        }),
      ],
      { pre_infinity: "Linear", post_infinity: "Linear" },
    );
    expect(scalar(t, 0)).toBeCloseTo(8);
    expect(scalar(t, 3)).toBeCloseTo(18);
  });

  it("cycle wraps both directions", () => {
    expect(scalar(ramp("Cycle"), 3)).toBeCloseTo(5);
    expect(scalar(ramp("Cycle"), 4)).toBeCloseTo(0);
    expect(scalar(ramp("Cycle"), -1)).toBeCloseTo(5);
  });

  it("cycle-offset accumulates the end-to-start delta per cycle", () => {
    expect(scalar(ramp("CycleOffset"), 5)).toBeCloseTo(25);
    expect(scalar(ramp("CycleOffset"), -1)).toBeCloseTo(-5);
    expect(scalar(ramp("CycleOffset"), 2)).toBeCloseTo(10);
  });

  it("oscillate ping-pongs both directions", () => {
    expect(scalar(ramp("Oscillate"), 3)).toBeCloseTo(5);
    expect(scalar(ramp("Oscillate"), 4)).toBeCloseTo(0);
    expect(scalar(ramp("Oscillate"), -1)).toBeCloseTo(5);
  });

  it("pre and post modes are independent; sampling follows them", () => {
    const t = track([key(0, { Scalar: 0 }), key(2, { Scalar: 10 })], {
      pre_infinity: "Constant",
      post_infinity: "Cycle",
    });
    expect(scalar(t, -1)).toBe(0);
    expect(scalar(t, 3)).toBeCloseTo(5);
    const samples = sampleAnimTrack(t, 0, 2, 5);
    expect(samples.map((s) => s.value)).toEqual([0, 2.5, 5, 7.5, 10]);
  });
});

describe("curve editor model", () => {
  const a = track([key(0, { Scalar: 0 }), key(1, { Scalar: 4 })], { id: "a" });
  const b = track([key(0, { Vec3: [0, -2, 9] }), key(2, { Vec3: [1, 6, 9] })], {
    id: "b",
  });

  it("multi-track selection toggles additively or replaces", () => {
    let sel = toggleKeySelection({}, "a", a.keys[0].id, false);
    expect(selectionCount(sel)).toBe(1);
    sel = toggleKeySelection(sel, "b", b.keys[1].id, true);
    expect(selectionCount(sel)).toBe(2);
    expect(isKeySelected(sel, "b", b.keys[1].id)).toBe(true);
    sel = toggleKeySelection(sel, "b", b.keys[1].id, true);
    expect(selectionCount(sel)).toBe(1);
    sel = toggleKeySelection(sel, "a", a.keys[1].id, false);
    expect(sel).toEqual({ a: [a.keys[1].id] });
    sel = toggleKeySelection(sel, "a", a.keys[1].id, false);
    expect(sel).toEqual({});
    const all = selectAllTrackKeys({}, a);
    expect(selectedKeys([a, b], all)).toHaveLength(2);
  });

  it("normalization range spans selected tracks and round-trips", () => {
    const range = animValueRange([a]);
    expect(range.min).toBeLessThan(0);
    expect(range.max).toBeGreaterThan(4);
    expect(animValueRange([b], 1).max).toBeGreaterThan(6);
    expect(animValueRange([])).toEqual({ min: -1, max: 1 });
    const value = denormalizeValue(normalizeValue(2.5, range), range);
    expect(value).toBeCloseTo(2.5);
  });

  it("view transforms round-trip; fit/zoom/pan keep the center fixed", () => {
    const view = fitCurveView([a, b], 400, 200, { durationSec: 4 });
    expect(view.timeStart).toBe(0);
    expect(view.timeEnd).toBe(4);
    const px = curvePointToPixel(view, 1.5, 2);
    const back = curvePixelToPoint(view, px.x, px.y);
    expect(back.time).toBeCloseTo(1.5);
    expect(back.value).toBeCloseTo(2);
    const zoomed = zoomCurveView(view, 2, 1.5, 2);
    expect(zoomed.timeEnd - zoomed.timeStart).toBeCloseTo(2);
    const centerPx = curvePointToPixel(zoomed, 1.5, 2);
    expect(centerPx.x).toBeCloseTo(px.x);
    expect(centerPx.y).toBeCloseTo(px.y);
    const panned = panCurveView(view, 0.5, -1);
    expect(panned.timeStart).toBeCloseTo(0.5);
    expect(panned.valueMin).toBeCloseTo(view.valueMin - 1);
  });

  it("tangent drag: broken moves one side, aligned mirrors slope", () => {
    const auto = key(1, { Scalar: 5 });
    const broken = dragTangentHandle(auto, "out", 0.5, [2, 0, 0, 0]);
    expect(broken.tangent_mode).toBe("Broken");
    expect(broken.out_handle[0]).toBe(2);
    expect(broken.in_handle[0]).toBe(0);
    const aligned = dragTangentHandle(
      { ...auto, tangent_mode: "Aligned", in_handle_time: 0.25 },
      "out",
      0.5,
      [2, 0, 0, 0],
    );
    expect(aligned.tangent_mode).toBe("Aligned");
    // Out slope 4 mirrored onto the 0.25s in handle.
    expect(aligned.in_handle[0]).toBeCloseTo(1);
    expect(aligned.in_handle_time).toBeCloseTo(0.25);
  });

  it("batch move/delete/mode edits touch only selected keys", () => {
    const sel = { a: [a.keys[1].id] };
    const moved = moveSelectedKeys([a, b], sel, 0.5, 1.5);
    expect(moved[0].keys[1].time).toBeCloseTo(1.5);
    expect(moved[0].keys[1].value).toEqual({ Scalar: 5.5 });
    expect(moved[0].keys[0]).toBe(a.keys[0]);
    expect(moved[1]).toBe(b);
    const movedVec = moveSelectedKeys([b], { b: [b.keys[0].id] }, -1, [0, 2, 0]);
    expect(movedVec[0].keys[0].time).toBe(0);
    expect(movedVec[0].keys[0].value).toEqual({ Vec3: [0, 0, 9] });
    expect(deleteSelectedKeys([a], sel)[0].keys).toHaveLength(1);
    expect(
      setSelectedInterpolation([a], sel, "Bezier")[0].keys[1].interpolation,
    ).toBe("Bezier");
    expect(setSelectedTangentMode([a], sel, "Flat")[0].keys[1].tangent_mode).toBe(
      "Flat",
    );
    expect(a.keys[1].interpolation).toBe("Linear");
  });

  it("snapping prefers markers over grid on ties, respects threshold", () => {
    const sources = { fps: 30, markers: [60], clipEdges: [90], audioCues: [45] };
    const onMarker = snapTime(1.99, sources, 0.05);
    expect(onMarker.kind).toBe("marker");
    expect(onMarker.time).toBeCloseTo(2);
    expect(snapTime(2.99, sources, 0.05).kind).toBe("clip-edge");
    expect(snapTime(1.49, sources, 0.05).kind).toBe("audio-cue");
    expect(snapTime(0.51, sources, 0.05).kind).toBe("frame");
    expect(snapTime(1.25, sources, 0.001).kind).toBeNull();
    expect(snapTime(1.99, {}, 0.05).kind).toBeNull();
    expect(snapFrameToSources(59, { markers: [60], gridStep: 10 }, 4)).toEqual({
      frame: 60,
      kind: "marker",
    });
    expect(snapFrameToSources(33, { markers: [60] }, 4).kind).toBe("frame");
  });
});

describe("timeline, shots, parameters, blend trees", () => {
  it("fit zoom and zoom-to-range", () => {
    expect(fitZoomPxPerFrame(360, 720)).toBeCloseTo(2);
    expect(fitZoomPxPerFrame(360, 720, { max: 1 })).toBe(1);
    const range = zoomToFrameRange(100, 200, 500);
    expect(range.pxPerFrame).toBeCloseTo(5);
    expect(range.scrollLeftPx).toBeCloseTo(500);
  });

  it("playhead follow keeps scroll inside, pages outside", () => {
    const base = { pxPerFrame: 2, viewportWidthPx: 400, scrollLeftPx: 100 };
    expect(playheadFollowScroll({ ...base, playheadFrame: 150 })).toBe(100);
    expect(playheadFollowScroll({ ...base, playheadFrame: 300 })).toBe(552);
    expect(playheadFollowScroll({ ...base, playheadFrame: 10 })).toBe(0);
  });

  it("active shot is end-exclusive; overlaps take the last shot", () => {
    const shots: Shot[] = [
      { id: "s1", name: "Wide", start_frame: 0, end_frame: 100, camera: "cam", transition: "Cut", transition_frames: 0 },
      { id: "s2", name: "Close", start_frame: 50, end_frame: 150, camera: "cam2", transition: "Dissolve", transition_frames: 10 },
    ];
    expect(activeShotAtFrame(shots, 25)?.id).toBe("s1");
    expect(activeShotAtFrame(shots, 75)?.id).toBe("s2");
    expect(activeShotAtFrame(shots, 150)).toBeNull();
    expect(shotProgress(shots[0], 25)).toBeCloseTo(0.25);
    expect(shotProgress(shots[0], 999)).toBe(1);
  });

  it("parameter values: float linear, bool step, trigger pulse", () => {
    const speed = {
      name: "speed",
      kind: "Float" as const,
      default_value: 0,
      keys: [
        { frame: 0, value: 0 },
        { frame: 100, value: 4 },
      ],
      trigger_frames: [],
    };
    expect(parameterValueAtFrame(speed, 50)).toBeCloseTo(2);
    expect(parameterValueAtFrame(speed, 200)).toBe(4);
    expect(parameterValueAtFrame({ ...speed, keys: [{ frame: 10, value: 3 }] }, 5)).toBe(3);
    const grounded = {
      name: "grounded",
      kind: "Bool" as const,
      default_value: 1,
      keys: [{ frame: 40, value: 0 }],
      trigger_frames: [],
    };
    expect(parameterValueAtFrame(grounded, 39)).toBe(1);
    expect(parameterValueAtFrame(grounded, 40)).toBe(0);
    const jump = { ...grounded, name: "jump", kind: "Trigger" as const, keys: [], trigger_frames: [42] };
    expect(parameterValueAtFrame(jump, 42)).toBe(1);
    expect(parameterValueAtFrame(jump, 43)).toBe(0);
  });

  it("blend tree weights split neighbours and sum to 1", () => {
    const tree = {
      parameter: "speed",
      children: [
        { clip: "Run", threshold: 4 },
        { clip: "Survey", threshold: 0 },
        { clip: "Walk", threshold: 2 },
      ],
    };
    const mid = blendTreeWeights(tree, 3);
    expect(mid.map((w) => w.clip)).toEqual(["Survey", "Walk", "Run"]);
    expect(mid[1].weight).toBeCloseTo(0.5);
    expect(mid[2].weight).toBeCloseTo(0.5);
    expect(mid.reduce((s, w) => s + w.weight, 0)).toBeCloseTo(1);
    expect(blendTreeWeights(tree, -1)[0].weight).toBe(1);
    expect(blendTreeWeights(tree, 99)[2].weight).toBe(1);
    expect(blendTreeWeights({ parameter: "x", children: [] }, 1)).toEqual([]);
  });
});

describe("state machine graph and easing presets", () => {
  const machine: StateMachine = {
    id: "sm-fox",
    name: "Fox locomotion",
    character: "fox",
    entry: "survey",
    states: [
      { id: "survey", name: "Survey", clip: "Survey", speed: 1, loop_mode: "Once", blend_tree: null, x: 0, y: 0 },
      { id: "walk", name: "Walk", clip: "Walk", speed: 1, loop_mode: "Loop", blend_tree: null, x: 0, y: 0 },
      { id: "run", name: "Run", clip: "Run", speed: 1, loop_mode: "Loop", blend_tree: null, x: 0, y: 0 },
    ],
    transitions: [
      { id: "t1", from: "survey", to: "walk", conditions: [{ parameter: "speed", op: "Greater", value: 0.5 }], duration_frames: 10, exit_time: null, interruptible: true },
      { id: "t2", from: "walk", to: "run", conditions: [{ parameter: "speed", op: "Greater", value: 3 }], duration_frames: 8, exit_time: null, interruptible: true },
      { id: "t3", from: null, to: "survey", conditions: [{ parameter: "reset", op: "Triggered", value: 0 }], duration_frames: 6, exit_time: 0.9, interruptible: false },
    ],
  };

  it("auto-layouts by BFS depth and exposes any-state edges", () => {
    const graph = stateMachineGraph(machine);
    const byId = new Map(graph.nodes.map((n) => [n.id, n]));
    expect(byId.get("survey")?.isEntry).toBe(true);
    expect(byId.get("survey")?.x).toBe(0);
    expect(byId.get("walk")?.x).toBe(190);
    expect(byId.get("run")?.x).toBe(380);
    expect(graph.anyState).not.toBeNull();
    const anyEdge = graph.edges.find((e) => e.isAnyState);
    expect(anyEdge?.from).toBeNull();
    expect(anyEdge?.label).toContain("reset (trigger)");
    expect(anyEdge?.label).toContain("exit ≥ 0.90");
    expect(graph.bounds.width).toBeGreaterThanOrEqual(380);
  });

  it("authored positions win over auto-layout", () => {
    const authored: StateMachine = {
      ...machine,
      states: machine.states.map((s, i) => ({ ...s, x: i * 100, y: 50 })),
      transitions: machine.transitions.slice(0, 2),
    };
    const graph = stateMachineGraph(authored);
    expect(graph.nodes[2]).toMatchObject({ x: 200, y: 50 });
    expect(graph.anyState).toBeNull();
  });

  it("labels conditions and transitions", () => {
    expect(conditionLabel({ parameter: "speed", op: "Less", value: 1.5 })).toBe("speed < 1.50");
    expect(conditionLabel({ parameter: "grounded", op: "True", value: 0 })).toBe("grounded == true");
    expect(transitionLabel(machine.transitions[0])).toBe("speed > 0.50");
  });

  it("easing presets apply through the shared bezier solver", () => {
    expect(easingPresetByName("ease-in-out")?.bezier).toEqual([0.42, 0, 0.58, 1]);
    expect(easingPresetByName("nope")).toBeUndefined();
    const linear = easingPresetByName("linear");
    expect(linear && applyCurveEasing(linear, 0.37)).toBeCloseTo(0.37, 3);
    expect(applyCurveEasing([0.42, 0, 0.58, 1], 0.5)).toBeCloseTo(0.5, 3);
    expect(applyCurveEasing([0.42, 0, 0.58, 1], 0)).toBe(0);
    expect(applyCurveEasing([0.42, 0, 0.58, 1], 1)).toBe(1);
  });

  it("empty system helpers", () => {
    const empty = emptyAnimationSystem();
    expect(hasAnimationData(empty)).toBe(false);
    expect(hasAnimationData(undefined)).toBe(false);
    const withLayer = {
      ...empty,
      layers: [
        {
          id: "base",
          name: "Base",
          mode: "Replace" as const,
          weight: 1,
          muted: false,
          solo: false,
          mask: [],
          tracks: [track([key(0, { Scalar: 1 })])],
        },
      ],
    };
    expect(hasAnimationData(withLayer)).toBe(true);
    expect(flattenLayerTracks(withLayer)).toHaveLength(1);
    expect(flattenLayerTracks(withLayer)[0].layerName).toBe("Base");
  });

  it("normalizes sparse core JSON (skipped empty arrays/handles)", () => {
    const sparse = normalizeAnimationSystem({
      layers: [
        {
          id: "base",
          name: "Base",
          mode: "Replace",
          weight: 1,
          muted: false,
          solo: false,
          mask: [],
          tracks: [
            {
              id: "t",
              name: "glow",
              target: "lantern.material.emissive_intensity",
              // in_handle/out_handle omitted by core serde when zero.
              keys: [
                { id: "a", time: 0, value: { Scalar: 0 } },
                { id: "b", time: 1, value: { Scalar: 2 } },
              ] as never,
              pre_infinity: "Constant",
              post_infinity: "Constant",
              muted: false,
            },
          ],
        },
      ],
    });
    expect(sparse.clips).toEqual([]);
    expect(sparse.shots).toEqual([]);
    const normalizedKey = sparse.layers[0].tracks[0].keys[0];
    expect(normalizedKey.in_handle).toEqual([0, 0, 0, 0]);
    expect(normalizedKey.in_handle_time).toBeCloseTo(0.33);
    expect(normalizedKey.interpolation).toBe("Linear");
    expect(normalizeAnimationSystem(undefined).layers).toEqual([]);
  });
});
