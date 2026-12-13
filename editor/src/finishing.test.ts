import { describe, expect, it } from "vitest";
import {
  DELIVERY_PRESETS,
  LOUDNESS_TARGETS,
  aspectLabel,
  batchCommand,
  captionCps,
  captionVerdict,
  exportCommand,
  presetByName,
  visibleCharCount,
} from "./finishing";

describe("delivery presets", () => {
  it("covers preview/draft/review/final/archival/social", () => {
    const kinds = new Set(DELIVERY_PRESETS.map((preset) => preset.kind));
    for (const kind of ["preview", "draft", "review", "final", "archival", "social"]) {
      expect(kinds.has(kind)).toBe(true);
    }
    expect(presetByName("reels-9x16")?.height).toBe(1920);
    expect(presetByName("youtube-4k")?.width).toBe(3840);
    expect(presetByName("alpha-overlay")?.alpha).toBe(true);
    expect(presetByName("nope")).toBeUndefined();
  });

  it("labels aspect ratios", () => {
    expect(aspectLabel(presetByName("youtube-1080p")!)).toBe("16:9");
    expect(aspectLabel(presetByName("reels-9x16")!)).toBe("9:16");
    expect(aspectLabel(presetByName("square-1x1")!)).toBe("1:1");
    expect(aspectLabel(presetByName("final")!)).toBe("project size");
  });

  it("builds export and batch commands", () => {
    expect(exportCommand("fox-dialogue", "reels-9x16", "0-89")).toContain(
      "finish export",
    );
    expect(exportCommand("fox-dialogue", "reels-9x16", "0-89")).toContain(
      "--range 0-89",
    );
    expect(exportCommand("fox-dialogue", "final", "all")).not.toContain(
      "--range",
    );
    expect(batchCommand("fox-dialogue", ["reels-9x16", "square-1x1"])).toContain(
      "--presets reels-9x16,square-1x1",
    );
  });
});

describe("loudness and caption checks", () => {
  it("lists delivery loudness targets", () => {
    expect(LOUDNESS_TARGETS[0]).toEqual({
      name: "youtube",
      lufs: -14,
      truePeak: -1.5,
    });
    expect(LOUDNESS_TARGETS.map((target) => target.name)).toContain(
      "broadcast-ebu",
    );
  });

  it("counts Bangla conjuncts as visible clusters", () => {
    expect(visibleCharCount("স্কুলে")).toBeLessThan([..."স্কুলে"].length);
    expect(visibleCharCount("hello")).toBe(5);
    const cps = captionCps("আমি স্কুলে যাচ্ছি, বিশ্বাস করো!", 2.6);
    expect(cps).toBeGreaterThan(0);
    expect(captionVerdict(cps)).toBe("ok");
    expect(captionVerdict(30)).toBe("fast");
  });
});
