// Adoption Wave 1, Domain C D06 (editor surface): SSR
// evidence for the C workstreams that have a real mounted
// panel in App.tsx. Counting: docs/mega/adopt-c-wave1.md.
//
// Counted (14): C01/C02/C08/C09 ViewportPanel sections
// (node selection / gizmo+transform / camera / visibility),
// C03 AssetBrowser (Fox.glb inspect), C06/C07
// LightsInspector (light fields / shadow fields), C11
// RenderPanel, C12/C13 WebRuntimePanel tier selection,
// C16 SimulationPanel emitters, C18 FinishingPanel caption
// check, C19 PerfPanel, C20 ProofPanel.
//
// Zero (6, no genuine mounted panel): C04 materials and
// C14 post and C15 color live in the unexported App.tsx
// inspector/look sections with no mounted panel component;
// C05 textures/samplers, C10 instancing/batching, and C17
// terrain/environment have no editor panel at all. A
// generic asset list or kelvin field is not counted as a
// sampler/color-pipeline surface.
//
// .ts (not .tsx) per the wave file list, so elements are
// built with createElement instead of JSX.

import { createElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { FinishingPanel } from "./finishingPanel";
import { translator } from "./i18n";
import { AssetBrowser, LightsInspector, SimulationPanel } from "./panels";
import { PerfPanel } from "./panelPerf";
import { ProofPanel } from "./panelProof";
import { RenderPanel } from "./panelRender";
import { WebRuntimePanel } from "./panelWeb";
import type { Project, SimulationSystem } from "./types";
import { defaultViewportState, defaultVisibility } from "./viewport";
import { ViewportPanel, vpNodes } from "./viewportPanel";

const noop = () => {};
const html = (node: ReactNode) => renderToStaticMarkup(createElement("div", null, node));
const t = translator("en");

function viewportHtml(): string {
  const nodes = vpNodes(demoProject);
  return html(
    createElement(ViewportPanel, {
      project: demoProject,
      playhead: 0,
      state: defaultViewportState(),
      onState: noop,
      selectedUids: nodes.length > 0 ? [nodes[0].uid] : [],
      onSelectUids: noop,
      visibility: defaultVisibility(nodes.map((n) => n.uid)),
      onVisibility: noop,
      apply: async () => {},
      t,
    }),
  );
}

describe("adopt C wave1 D06 editor panels", () => {
  it("C01 scene graph: viewport node selection chips from demo nodes", () => {
    const out = viewportHtml();
    expect(out).toContain("Selection");
    const first = vpNodes(demoProject)[0];
    expect(first).toBeDefined();
    expect(out).toContain(first.name);
  });

  it("C02 transform hierarchy: gizmo modes + numeric transform delta", () => {
    const out = viewportHtml();
    expect(out).toContain("Gizmo");
    expect(out).toContain("Numeric transform delta");
    expect(out).toContain("apply transform");
    expect(out).toContain("translate");
  });

  it("C03 geometry/mesh: asset browser inspect affordance for Fox.glb", () => {
    const out = html(
      createElement(AssetBrowser, {
        assets: [
          {
            uid: "asset-fox-glb",
            id: "fox-glb",
            path: "assets/Fox.glb",
            kind: "model",
            exists: true,
            size_bytes: 1024,
            sha256: null,
            expected_sha256: null,
            status: "ok",
          },
        ],
        tauri: true,
        t,
        onImport: noop,
        onRelink: noop,
        onInspect: noop,
      }),
    );
    expect(out).toContain("assets/Fox.glb");
    expect(out).toContain("Inspect assets/Fox.glb");
  });

  it("C06 lighting: lights inspector directional/ambient fields", () => {
    const out = html(
      createElement(LightsInspector, {
        lights: demoProject.lights,
        apply: async () => {},
      }),
    );
    expect(out).toContain("Directional");
    expect(out).toContain("light units");
    expect(out).toContain("Ambient");
  });

  it("C07 shadows: cast-shadow toggle + shadow bias/extent fields", () => {
    const out = html(
      createElement(LightsInspector, {
        lights: demoProject.lights,
        apply: async () => {},
      }),
    );
    expect(out).toContain("cast shadow");
    expect(out).toContain("shadow bias");
    expect(out).toContain("shadow extent");
  });

  it("C08 cameras: viewport camera presets + projection select", () => {
    const out = viewportHtml();
    expect(out).toContain("Camera");
    expect(out).toContain('aria-label="Projection"');
    expect(out).toContain("perspective");
  });

  it("C09 culling/LOD: marquee/isolate/hide visibility controls", () => {
    const out = viewportHtml();
    expect(out).toContain("marquee center");
    expect(out).toContain("isolate");
    expect(out).toContain("show all");
  });

  it("C11 render graph: mounted RenderPanel topo order + dispatch", () => {
    const out = html(
      createElement(RenderPanel, {
        lang: "en",
        onDispatch: noop,
        nodes: [
          { id: "shadow", kind: "pass", inputs: [], outputs: [{ name: "map", type: "texture" }] },
          { id: "beauty", kind: "pass", inputs: [{ name: "map", type: "texture" }], outputs: [] },
        ],
        edges: [
          { fromNode: "shadow", fromPort: "map", toNode: "beauty", toPort: "map" },
        ],
        changedNodeId: "shadow",
      }),
    );
    expect(out).toContain("Render graph");
    expect(out).toContain("shadow");
    expect(out).toContain("beauty");
    expect(out).toContain('data-command="render_graph_apply"');
  });

  it("C12 WebGPU backend: web runtime panel selects webgpu tier", () => {
    const out = html(
      createElement(WebRuntimePanel, {
        lang: "en",
        onDispatch: noop,
        projectName: "web-showcase",
        webgpu: true,
        webgl2: true,
      }),
    );
    expect(out).toContain("Web runtime");
    expect(out).toContain("webgpu");
  });

  it("C13 WebGL2 fallback: web runtime panel selects webgl2 tier", () => {
    const out = html(
      createElement(WebRuntimePanel, {
        lang: "en",
        onDispatch: noop,
        projectName: "web-showcase",
        webgpu: false,
        webgl2: true,
      }),
    );
    expect(out).toContain("Capability tier");
    expect(out).toContain("webgl2");
  });

  it("C16 particles: simulation panel emitter summary", () => {
    const system: SimulationSystem = {
      schema_version: 1,
      settings: { seed: 1500, quality: "Review", debug_overlay: false },
      bodies: [
        {
          id: "ground",
          kind: "Static",
          collider: { Plane: { normal: { x: 0, y: 1, z: 0 }, offset: 0 } },
        },
      ],
      joints: [],
      cloths: [],
      emitters: [
        { id: "burst", rate: 42, lifetime: 2.4, burst: 220 },
        { id: "dust", rate: 0, lifetime: 1.1, burst: 60 },
      ],
      ragdolls: [],
    };
    const project = { simulation: system, scenes: [] } as unknown as Project;
    const out = html(
      createElement(SimulationPanel, { project, playheadLocal: 0, t }),
    );
    expect(out).toContain("Emitters");
    expect(out).toContain("381");
  });

  it("C18 text/overlays: finishing panel Bangla caption check", () => {
    const out = html(
      createElement(FinishingPanel, { lang: "en", projectName: "fox-dialogue" }),
    );
    expect(out).toContain("Caption check");
    expect(out).toContain("chars/s");
    expect(out).toContain("আমি স্কুলে যাচ্ছি");
  });

  it("C19 perf/GPU memory: perf panel frame stats from supplied samples", () => {
    const out = html(
      createElement(PerfPanel, { lang: "en", onDispatch: noop, frameMs: [10, 20, 30] }),
    );
    expect(out).toContain("Performance");
    expect(out).toContain("20.00");
    expect(out).toContain('data-command="performance_budget_apply"');
  });

  it("C20 renderer verification: proof panel gates + diagnostics", () => {
    const out = html(
      createElement(ProofPanel, {
        lang: "en",
        onDispatch: noop,
        gates: [
          { id: "golden", label: "Golden frames", state: "passed", evidence: "ci" },
          { id: "gpu", label: "Vega 7 render", state: "pending" },
        ],
        diagnostics: [],
      }),
    );
    expect(out).toContain("Proof gates");
    expect(out).toContain("Golden frames");
    expect(out).toContain("passed");
    expect(out).toContain("pending");
  });
});
