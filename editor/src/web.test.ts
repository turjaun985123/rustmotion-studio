import { describe, expect, it } from "vitest";
import { bundlePlan, deepLink, embedCode, selectTier } from "./web";

describe("web tier selection", () => {
  it("prefers webgpu, then webgl2, then canvas2d", () => {
    expect(selectTier(true, true)).toBe("webgpu");
    expect(selectTier(false, true)).toBe("webgl2");
    expect(selectTier(false, false)).toBe("canvas2d");
  });
});

describe("bundle plan", () => {
  it("lists bundle files and export command", () => {
    const plan = bundlePlan("web-showcase");
    expect(plan.files).toContain("rm_web.wasm");
    expect(plan.files).toContain("manifest.json");
    expect(plan.command).toContain("export-web");
    expect(plan.tierOrder).toEqual(["webgpu", "webgl2", "canvas2d"]);
  });
});

describe("embed code and deep links", () => {
  it("escapes title and sandboxes iframe", () => {
    const code = embedCode("https://example.com/scene/", 800, 450, 'a "title"');
    expect(code).toContain('sandbox="allow-scripts allow-same-origin"');
    expect(code).toContain("&quot;title&quot;");
  });
  it("builds frame deep links", () => {
    expect(deepLink("https://example.com/s/#old", 30)).toBe(
      "https://example.com/s/#frame=30&captions=1",
    );
    expect(deepLink("https://example.com/s/", -5, false)).toContain("frame=0&captions=0");
  });
});
