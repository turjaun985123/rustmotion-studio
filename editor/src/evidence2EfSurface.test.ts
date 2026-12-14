import { describe, expect, it } from "vitest";
import { WORKSTREAM_ROWS } from "./evidence2EfCatalog";
import {
  SURFACE_ERRORS, auditSurfacePlans, resolveSurface, resolveWorkspace,
  surfaceLabel,
} from "./evidence2EfSurface";
import { rowFor } from "./evidence2EfCatalog";

describe("Phase F D06/D17/D30 surface wiring", () => {
  it("Tauri mounts every E surface as a panel with ARIA props", () => {
    const plans = resolveWorkspace(
      WORKSTREAM_ROWS.filter((r) => r.domain === "E").map((r) => r.id),
      { host: "tauri", lang: "en" });
    expect(plans.every((p) => p.mount === "panel" && p.code === null)).toBe(true);
    expect(auditSurfacePlans(plans)).toEqual([]);
    expect(plans[0]?.aria).toEqual({ role: "region", label: "Viewport", lang: "en", dir: "ltr" });
  });
  it("browser without session: editable surfaces readonly, never dropped", () => {
    const p = resolveSurface("E03", { host: "browser", lang: "en" });
    expect(p.mount).toBe("readonly");
    expect(p.code).toBe("EF2_NO_SESSION");
    expect(p.fallback).toContain("readonly");
    expect(resolveSurface("E03", { host: "browser", lang: "en", session: true }).mount).toBe("panel");
    expect(resolveSurface("E10", { host: "browser", lang: "en" }).mount).toBe("panel");
  });
  it("embed never mutates; XR blocked without device; canvas2d degrades F", () => {
    expect(resolveSurface("F06", { host: "embed", lang: "en", session: true }).code)
      .toBe("EF2_EMBED_READONLY");
    const xr = resolveSurface("F16", { host: "browser", lang: "en", session: true });
    expect(xr.mount).toBe("blocked");
    expect(xr.code).toBe("EF2_XR_UNSUPPORTED");
    expect(xr.focusOrder).toEqual(["F16-fallback"]);
    expect(resolveSurface("F16", { host: "browser", lang: "en", xrSupported: true }).mount).toBe("panel");
    expect(resolveSurface("F02", { host: "browser", lang: "en", tier: "canvas2d" }).code)
      .toBe("EF2_TIER_TOO_LOW");
    expect(resolveSurface("F02", { host: "browser", lang: "en", tier: "none" }).mount).toBe("blocked");
  });
  it("RTL: ar mirrors layout, logical focus order unchanged; bn is LTR with BN label", () => {
    const ar = resolveSurface("E14", { host: "tauri", lang: "ar-EG" });
    expect(ar.aria.dir).toBe("rtl");
    expect(ar.rtlMirrored).toBe(true);
    expect(ar.focusOrder).toEqual(["E14-header", "E14-body", "E14-actions"]);
    const bn = resolveSurface("E04", { host: "tauri", lang: "bn" });
    expect(bn.aria.dir).toBe("ltr");
    expect(bn.aria.label).toBe("টাইমলাইন");
    expect(surfaceLabel(rowFor("E04") as never, "fr")).toBe("Timeline");
  });
  it("reduced motion zeroes duration; unknown WS is a typed block", () => {
    expect(resolveSurface("E01", { host: "tauri", lang: "en", reducedMotion: true }).motionMs).toBe(0);
    expect(resolveSurface("E01", { host: "tauri", lang: "en" }).motionMs).toBe(160);
    const bad = resolveSurface("Z99", { host: "tauri", lang: "en" });
    expect(bad.mount).toBe("blocked");
    expect(bad.code).toBe("EF2_UNKNOWN_WORKSTREAM");
    expect(SURFACE_ERRORS.EF2_UNKNOWN_WORKSTREAM.retryable).toBe(false);
  });
  it("all 40 plans audit clean in browser+bn and embed+ar envs", () => {
    const ids = WORKSTREAM_ROWS.map((r) => r.id);
    expect(auditSurfacePlans(resolveWorkspace(ids, { host: "browser", lang: "bn" }))).toEqual([]);
    expect(auditSurfacePlans(resolveWorkspace(ids, { host: "embed", lang: "ar" }))).toEqual([]);
  });
});
