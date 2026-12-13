// Wave 19: web runtime helpers for the editor Web panel.
// Pure functions (unit-tested); the panel adds DOM probing.

export type WebTier = "webgpu" | "webgl2" | "canvas2d";

export function selectTier(webgpu: boolean, webgl2: boolean): WebTier {
  if (webgpu) return "webgpu";
  if (webgl2) return "webgl2";
  return "canvas2d";
}

export interface BundlePlan {
  files: string[];
  tierOrder: WebTier[];
  command: string;
  notes: string[];
}

export function bundlePlan(projectName: string): BundlePlan {
  return {
    files: [
      "index.html",
      "rustmotion.js",
      "player.js",
      "worker.js",
      "rustmotion.d.ts",
      "rm_web.wasm",
      "project.ron",
      "manifest.json",
      "_headers",
      "embed.html",
      "README-DEPLOY.md",
    ],
    tierOrder: ["webgpu", "webgl2", "canvas2d"],
    command: `rustmotion export-web projects/examples/${projectName} --output dist-web --wasm target/wasm32-unknown-unknown/release/rm_web.wasm`,
    notes: [
      "Character meshes render as placement proxies in the web tier.",
      "No COOP/COEP required; HTTPS or localhost for WebGPU/workers.",
      "Serve .wasm as application/wasm; wasm/JS cache immutable.",
    ],
  };
}

export function embedCode(
  url: string,
  width = 960,
  height = 540,
  title = "RustMotion scene",
): string {
  const escaped = title.replace(/"/g, "&quot;");
  return `<iframe src="${url}" width="${width}" height="${height}" title="${escaped}" loading="lazy" allow="fullscreen" sandbox="allow-scripts allow-same-origin" style="border:0;max-width:100%"></iframe>`;
}

export function deepLink(baseUrl: string, frame: number, captions = true): string {
  const hash = `#frame=${Math.max(0, Math.floor(frame))}&captions=${captions ? 1 : 0}`;
  return baseUrl.split("#")[0] + hash;
}

export const NATIVE_VS_WEB: readonly [string, string, string][] = [
  ["Renderer", "wgpu PBR, shadows, post", "Flat-shaded draw list (WebGPU/WebGL2/Canvas2D)"],
  ["Characters", "Skinned GLB + morphs", "Placement proxy cube"],
  ["Subtitles", "Burned-in, shaped", "DOM/overlay text, Bangla via browser shaping"],
  ["Simulation", "Full solver + cache", "Primitive snapshot per frame"],
  ["Audio", "Mixed into MP4", "Not played in web tier v1"],
  ["Determinism", "Frame-exact", "Same evaluation core, hash-verified"],
];
