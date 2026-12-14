// Phase F writer 3: D06/D17/D30 surface-wiring logic for
// domains E+F. Executable contract the integrator mounts in
// App.tsx/panels: given a workstream + environment, decide
// mount mode, ARIA props, focus plan, RTL mirroring and web
// fallback -- never silently drop a surface. Reuses the
// packAccess direction rules (ar/he/fa/ur = RTL; bn = LTR).
// Pure logic, no DOM; rendering stays with the app.

import { directionForLang } from "./packAccess";
import { rowFor, type WorkstreamRow } from "./evidence2EfCatalog";

/** D10: stable error taxonomy for surface wiring. */
export const SURFACE_ERRORS = {
  EF2_UNKNOWN_WORKSTREAM: { hint: "Use E01..E20 or F01..F20", retryable: false, owner: "editor-surface" },
  EF2_NO_SESSION: { hint: "Open a project/session, surface is read-only meanwhile", retryable: true, owner: "session" },
  EF2_EMBED_READONLY: { hint: "Embeds never mutate; open the full editor to edit", retryable: false, owner: "web-player" },
  EF2_XR_UNSUPPORTED: { hint: "No WebXR device/session; non-XR player is the fallback", retryable: true, owner: "web-xr-team" },
  EF2_TIER_TOO_LOW: { hint: "Canvas2D tier: controls/captions stay, scene is poster-only", retryable: true, owner: "web-render" },
  EF2_MISSING_LABEL: { hint: "Add EN/BN label; key name must never ship as text", retryable: false, owner: "editor-localization" },
} as const;
export type SurfaceErrorCode = keyof typeof SURFACE_ERRORS;

export type Host = "tauri" | "browser" | "embed";
export type WebTier = "webgpu" | "webgl2" | "canvas2d" | "none";
export interface SurfaceEnv {
  host: Host;
  /** BCP-47-ish UI language, e.g. "en", "bn", "ar-EG". */
  lang: string;
  reducedMotion?: boolean;
  /** Live session bridge present (browser editor / Tauri). */
  session?: boolean;
  tier?: WebTier;
  xrSupported?: boolean;
}
export interface SurfacePlan {
  ws: string;
  /** D06 mount decision. */
  mount: "panel" | "readonly" | "blocked";
  /** Panel/component file to mount (catalog ref). */
  panel: string;
  code: SurfaceErrorCode | null;
  /** D17 ARIA + language props for the surface root. */
  aria: { role: string; label: string; lang: string; dir: "ltr" | "rtl" };
  /** D17: logical focus order (header, body, actions); RTL
   * mirrors layout, never the logical tab sequence. */
  focusOrder: string[];
  /** D17/RTL: mirror dock/inline layout for RTL UI. */
  rtlMirrored: boolean;
  /** D17: animation duration honoring reduced motion. */
  motionMs: number;
  /** D30: fallback text shown when not a full panel. */
  fallback: string;
  keyboard: string;
}

const baseLang = (lang: string) => lang.toLowerCase().split("-")[0] as string;

/** D17: label in UI language; bn uses catalog labelBn, other
 * languages fall back to EN title (never a raw key). */
export function surfaceLabel(row: WorkstreamRow, lang: string): string {
  return baseLang(lang) === "bn" ? row.labelBn : row.title;
}

export function resolveSurface(ws: string, env: SurfaceEnv): SurfacePlan {
  const row = rowFor(ws);
  const dir = directionForLang(env.lang || "en");
  if (!row) {
    return {
      ws, mount: "blocked", panel: "", code: "EF2_UNKNOWN_WORKSTREAM",
      aria: { role: "alert", label: ws, lang: baseLang(env.lang || "en"), dir },
      focusOrder: [], rtlMirrored: dir === "rtl", motionMs: 0,
      fallback: SURFACE_ERRORS.EF2_UNKNOWN_WORKSTREAM.hint, keyboard: "",
    };
  }
  let mount: SurfacePlan["mount"] = "panel";
  let code: SurfaceErrorCode | null = null;
  if (row.id === "F16" && env.host !== "tauri" && !env.xrSupported) {
    mount = "blocked"; code = "EF2_XR_UNSUPPORTED";
  } else if (env.host === "embed" && row.editable) {
    mount = "readonly"; code = "EF2_EMBED_READONLY";
  } else if (env.host === "browser" && row.editable && !env.session) {
    mount = "readonly"; code = "EF2_NO_SESSION";
  } else if (env.host !== "tauri" && (env.tier ?? "webgl2") === "canvas2d" && row.domain === "F") {
    mount = "readonly"; code = "EF2_TIER_TOO_LOW";
  } else if (env.host !== "tauri" && (env.tier ?? "webgl2") === "none") {
    mount = "blocked"; code = "EF2_TIER_TOO_LOW";
  }
  const label = surfaceLabel(row, env.lang);
  return {
    ws: row.id, mount, panel: row.panel, code,
    aria: { role: row.role, label, lang: baseLang(env.lang || "en"), dir },
    focusOrder: mount === "blocked" ? [`${row.id}-fallback`] :
      [`${row.id}-header`, `${row.id}-body`, `${row.id}-actions`],
    rtlMirrored: dir === "rtl",
    motionMs: env.reducedMotion ? 0 : 160,
    fallback: mount === "panel" ? "" :
      `${row.webFallback}. ${code ? SURFACE_ERRORS[code].hint : ""}`.trim(),
    keyboard: row.keyboard,
  };
}

/** D06: mount plan for a whole dock/workspace, in catalog
 * order; blocked surfaces stay listed with their reason. */
export function resolveWorkspace(ids: readonly string[], env: SurfaceEnv): SurfacePlan[] {
  return ids.map((id) => resolveSurface(id, env));
}

/** D17 audit: every plan must carry role+label+keyboard and
 * a fallback whenever it is not a full panel. */
export function auditSurfacePlans(plans: readonly SurfacePlan[]): string[] {
  const issues: string[] = [];
  for (const p of plans) {
    if (!p.aria.role.trim()) issues.push(`${p.ws} missing ARIA role`);
    if (!p.aria.label.trim()) issues.push(`${p.ws} missing label (EF2_MISSING_LABEL)`);
    if (p.mount !== "blocked" && !p.keyboard.trim()) issues.push(`${p.ws} missing keyboard contract`);
    if (p.mount !== "panel" && !p.fallback.trim()) issues.push(`${p.ws} ${p.mount} without fallback text`);
    if (p.mount !== "panel" && !p.code) issues.push(`${p.ws} ${p.mount} without error code`);
    if (p.focusOrder.length === 0) issues.push(`${p.ws} empty focus order`);
  }
  return issues.sort();
}
