// Adoption Wave 6 D17: mounted EN/BN labels, editor SSR.
// Counted: 102 cells (see docs/mega/adopt-surfaces-wave6.md).
// Each row binds one workstream to one distinct mounted
// label: a pack-panel dictionary label (panels mounted in
// App.tsx pack-panel dock, SSR-rendered EN+BN below) or an
// i18n STRINGS key used via t(..) in shipped App/panel
// source (asserted against that source). Only mounting is
// counted; the screen-reader verdict stays the user's and
// is claimed nowhere here. B20/C15/H20 stay zero: no
// semantically tied mounted label.

import appTsx from "./App.tsx?raw";
import panelsTsx from "./panels.tsx?raw";
import viewportPanelTsx from "./viewportPanel.tsx?raw";
import finishingPanelTsx from "./finishingPanel.tsx?raw";
import webPanelTsx from "./webPanel.tsx?raw";
import assetsPanelTsx from "./assetsPanel.tsx?raw";
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { STRINGS } from "./i18n";
import { AgentPanel, AGENT_STRINGS } from "./panelAgent";
import { PerfPanel, PERF_STRINGS } from "./panelPerf";
import { PipelinePanel, PIPELINE_STRINGS } from "./panelPipeline";
import { PluginPanel, PLUGIN_STRINGS } from "./panelPlugin";
import { ProductionPanel, PRODUCTION_STRINGS } from "./panelProduction";
import { ProofPanel, PROOF_STRINGS } from "./panelProof";
import { RenderPanel, RENDER_STRINGS } from "./panelRender";
import { RigPanel, RIG_STRINGS } from "./panelRig";
import { ScriptPanel, SCRIPT_STRINGS } from "./panelScript";
import { SecurityPanel, SECURITY_STRINGS } from "./panelSecurity";
import { panelCoverage } from "./panelShared";
import { TrustPanel, TRUST_STRINGS } from "./panelTrust";
import { WebRuntimePanel, WEB_STRINGS } from "./panelWeb";

const noop = () => {};
const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);

type Dict = { en: Record<string, string>; bn: Record<string, string> };
const DICTS: Record<string, Dict> = {
  agent: AGENT_STRINGS, pipeline: PIPELINE_STRINGS, perf: PERF_STRINGS,
  security: SECURITY_STRINGS, plugin: PLUGIN_STRINGS, trust: TRUST_STRINGS,
  proof: PROOF_STRINGS, production: PRODUCTION_STRINGS, script: SCRIPT_STRINGS,
  render: RENDER_STRINGS, rig: RIG_STRINGS, web: WEB_STRINGS,
};

// Rich + empty props per panel so conditional labels
// (empty notes, states, opt-in/out, enable/disable) all
// render in at least one variant.
function panelMarkup(id: string, lang: "en" | "bn"): string {
  const p = { lang, onDispatch: noop };
  switch (id) {
    case "agent":
      return html(<AgentPanel {...p} commands={[{ id: "a", title: "Add", category: "scene", shortcut: "Ctrl+N", keywords: ["add"] }]} macro={{ id: "m", name: "M", steps: [{ commandId: "ghost" }] }} />)
        + html(<AgentPanel lang={lang} />);
    case "pipeline":
      return html(<PipelinePanel {...p} jobs={[
        { id: "1", label: "Q", state: "queued", progress: 0 },
        { id: "2", label: "R", state: "running", progress: 0.5 },
        { id: "3", label: "F", state: "failed", progress: 0.2 },
        { id: "4", label: "D", state: "done", progress: 1 },
      ]} log={[{ atMs: 1, level: "error", text: "boom" }]} />)
        + html(<PipelinePanel lang={lang} />);
    case "perf":
      return html(<PerfPanel {...p} frameMs={[8, 16, 40]} />)
        + html(<PerfPanel lang={lang} />);
    case "security":
      return html(<SecurityPanel {...p} capabilities={["read"]} controls={[{ id: "x" }]} />)
        + html(<SecurityPanel {...p} telemetryOptIn />)
        + html(<SecurityPanel lang={lang} />);
    case "plugin":
      return html(<PluginPanel {...p} plugins={[
        { id: "a", name: "A", version: "0.1.0", capabilities: ["read"], enabled: true },
        { id: "b", name: "B", version: "0.1.0", capabilities: ["read"], enabled: false },
      ]} registration={{ pluginId: "Bad Id", panelId: "x", title: "", capabilities: ["teleport"], apiVersion: 99 }} />)
        + html(<PluginPanel lang={lang} />);
    case "trust":
      return html(<TrustPanel {...p} cloudCopy comments={[{ id: "c", author: "a", text: "x", atMs: 0 }]} checklist={[{ id: "k", label: "K", done: true }]} />)
        + html(<TrustPanel lang={lang} />);
    case "proof":
      return html(<ProofPanel {...p} gates={[
        { id: "a", label: "CI", state: "passed" },
        { id: "b", label: "G", state: "failed" },
        { id: "c", label: "P", state: "pending" },
      ]} diagnostics={[{ severity: "error", message: "bad", line: 1, column: 1 }]} />)
        + html(<ProofPanel lang={lang} />);
    case "production":
      return html(<ProductionPanel {...p} projectName="demo" captionText="hello world this is long" captionSeconds={0.5} />)
        + html(<ProductionPanel {...p} projectName="demo" captionText="hi" captionSeconds={2} />);
    case "script":
      return html(<ScriptPanel {...p} diagnostics={[{ severity: "warning", message: "w", line: 1, column: 1 }]} result={{ output: "done", logs: ["hi"], editsApplied: 1, dryRun: true }} />)
        + html(<ScriptPanel lang={lang} />);
    case "render":
      return html(<RenderPanel {...p} nodes={[{ id: "a", kind: "texture", inputs: [], outputs: [{ name: "out", type: "texture" }] }, { id: "b", kind: "material", inputs: [{ name: "map", type: "texture" }], outputs: [] }]} edges={[{ fromNode: "a", fromPort: "out", toNode: "b", toPort: "map" }]} changedNodeId="a" />)
        + html(<RenderPanel {...p} nodes={[{ id: "a", kind: "texture", inputs: [{ name: "map", type: "texture" }], outputs: [{ name: "out", type: "texture" }] }]} edges={[{ fromNode: "a", fromPort: "out", toNode: "a", toPort: "map" }]} />)
        + html(<RenderPanel lang={lang} />);
    case "rig":
      return html(<RigPanel {...p} bones={[{ id: "hip", name: "Hip", parentId: null, length: 1 }, { id: "spine", name: "Spine", parentId: "hip", length: 1 }]} weights={{ hip: 0.6, spine: 0.4 }} />)
        + html(<RigPanel lang={lang} />);
    case "web":
      return html(<WebRuntimePanel {...p} projectName="web-showcase" webgpu />)
        + html(<WebRuntimePanel lang={lang} />);
    default:
      throw new Error(`unknown panel ${id}`);
  }
}

const ROWS = [
  { rm: "RM-2117", ws: "A03", source: "agent", key: "macroIssues" },
  { rm: "RM-2267", ws: "A06", source: "i18n", key: "vpSelection" },
  { rm: "RM-2317", ws: "A07", source: "i18n", key: "hierarchy" },
  { rm: "RM-2367", ws: "A08", source: "rig", key: "bones" },
  { rm: "RM-2467", ws: "A10", source: "pipeline", key: "queued" },
  { rm: "RM-2517", ws: "A11", source: "i18n", key: "activity" },
  { rm: "RM-2567", ws: "A12", source: "i18n", key: "cockpitApprovals" },
  { rm: "RM-2767", ws: "A16", source: "proof", key: "diagnostics" },
  { rm: "RM-2817", ws: "A17", source: "i18n", key: "assets" },
  { rm: "RM-2867", ws: "A18", source: "pipeline", key: "running" },
  { rm: "RM-2917", ws: "A19", source: "i18n", key: "reviewReport" },
  { rm: "RM-3067", ws: "B02", source: "i18n", key: "property" },
  { rm: "RM-3167", ws: "B04", source: "i18n", key: "scenes" },
  { rm: "RM-3217", ws: "B05", source: "i18n", key: "animation" },
  { rm: "RM-3267", ws: "B06", source: "i18n", key: "rig" },
  { rm: "RM-3317", ws: "B07", source: "i18n", key: "assets" },
  { rm: "RM-3367", ws: "B08", source: "i18n", key: "cockpit" },
  { rm: "RM-3417", ws: "B09", source: "i18n", key: "parameters" },
  { rm: "RM-3467", ws: "B10", source: "i18n", key: "animEvents" },
  { rm: "RM-3517", ws: "B11", source: "i18n", key: "timeline" },
  { rm: "RM-3567", ws: "B12", source: "security", key: "capabilities" },
  { rm: "RM-3617", ws: "B13", source: "plugin", key: "apiVersion" },
  { rm: "RM-3667", ws: "B14", source: "script", key: "errors" },
  { rm: "RM-3717", ws: "B15", source: "perf", key: "mean" },
  { rm: "RM-3767", ws: "B16", source: "script", key: "logs" },
  { rm: "RM-3817", ws: "B17", source: "perf", key: "p95" },
  { rm: "RM-3917", ws: "B19", source: "proof", key: "gates" },
  { rm: "RM-4017", ws: "C01", source: "render", key: "nodes" },
  { rm: "RM-4067", ws: "C02", source: "i18n", key: "vpGizmo" },
  { rm: "RM-4117", ws: "C03", source: "render", key: "edges" },
  { rm: "RM-4167", ws: "C04", source: "i18n", key: "look" },
  { rm: "RM-4217", ws: "C05", source: "i18n", key: "searchAssets" },
  { rm: "RM-4267", ws: "C06", source: "i18n", key: "lights" },
  { rm: "RM-4317", ws: "C07", source: "i18n", key: "profile" },
  { rm: "RM-4367", ws: "C08", source: "i18n", key: "camera" },
  { rm: "RM-4417", ws: "C09", source: "i18n", key: "vpStats" },
  { rm: "RM-4467", ws: "C10", source: "i18n", key: "objects" },
  { rm: "RM-4517", ws: "C11", source: "render", key: "order" },
  { rm: "RM-4567", ws: "C12", source: "web", key: "tier" },
  { rm: "RM-4617", ws: "C13", source: "web", key: "comparison" },
  { rm: "RM-4667", ws: "C14", source: "i18n", key: "finishing" },
  { rm: "RM-4767", ws: "C16", source: "i18n", key: "simEmitters" },
  { rm: "RM-4817", ws: "C17", source: "i18n", key: "simulation" },
  { rm: "RM-4867", ws: "C18", source: "production", key: "captionSpeed" },
  { rm: "RM-4917", ws: "C19", source: "perf", key: "budget" },
  { rm: "RM-4967", ws: "C20", source: "proof", key: "passed" },
  { rm: "RM-5017", ws: "D01", source: "rig", key: "bones" },
  { rm: "RM-5067", ws: "D02", source: "rig", key: "weights" },
  { rm: "RM-5117", ws: "D03", source: "rig", key: "roots" },
  { rm: "RM-5167", ws: "D04", source: "i18n", key: "searchBones" },
  { rm: "RM-5217", ws: "D05", source: "i18n", key: "ikChains" },
  { rm: "RM-5267", ws: "D06", source: "i18n", key: "clipLibrary" },
  { rm: "RM-5317", ws: "D07", source: "i18n", key: "facialChannels" },
  { rm: "RM-5417", ws: "D09", source: "i18n", key: "locomotion" },
  { rm: "RM-5467", ws: "D10", source: "i18n", key: "stateMachine" },
  { rm: "RM-5517", ws: "D11", source: "i18n", key: "clips" },
  { rm: "RM-5567", ws: "D12", source: "i18n", key: "unifiedCurves" },
  { rm: "RM-5617", ws: "D13", source: "i18n", key: "easing" },
  { rm: "RM-5667", ws: "D14", source: "i18n", key: "crowd" },
  { rm: "RM-5717", ws: "D15", source: "i18n", key: "simBodies" },
  { rm: "RM-5767", ws: "D16", source: "i18n", key: "simCloths" },
  { rm: "RM-5817", ws: "D17", source: "i18n", key: "simParticlesEst" },
  { rm: "RM-5867", ws: "D18", source: "i18n", key: "simQuality" },
  { rm: "RM-5917", ws: "D19", source: "i18n", key: "exportMp4" },
  { rm: "RM-5967", ws: "D20", source: "i18n", key: "validate" },
  { rm: "RM-8017", ws: "G01", source: "i18n", key: "importAsset" },
  { rm: "RM-8067", ws: "G02", source: "i18n", key: "assets" },
  { rm: "RM-8117", ws: "G03", source: "i18n", key: "save" },
  { rm: "RM-8167", ws: "G04", source: "i18n", key: "diff" },
  { rm: "RM-8217", ws: "G05", source: "i18n", key: "comments" },
  { rm: "RM-8267", ws: "G06", source: "pipeline", key: "queued" },
  { rm: "RM-8317", ws: "G07", source: "pipeline", key: "running" },
  { rm: "RM-8367", ws: "G08", source: "production", key: "batchPreview" },
  { rm: "RM-8417", ws: "G09", source: "trust", key: "retention" },
  { rm: "RM-8467", ws: "G10", source: "perf", key: "budget" },
  { rm: "RM-8517", ws: "G11", source: "security", key: "capabilities" },
  { rm: "RM-8567", ws: "G12", source: "security", key: "telemetryPreview" },
  { rm: "RM-8617", ws: "G13", source: "pipeline", key: "log" },
  { rm: "RM-8667", ws: "G14", source: "i18n", key: "recovery" },
  { rm: "RM-8717", ws: "G15", source: "production", key: "preset" },
  { rm: "RM-8867", ws: "G18", source: "trust", key: "checklist" },
  { rm: "RM-8917", ws: "G19", source: "pipeline", key: "title" },
  { rm: "RM-8967", ws: "G20", source: "proof", key: "gates" },
  { rm: "RM-9017", ws: "H01", source: "security", key: "title" },
  { rm: "RM-9067", ws: "H02", source: "i18n", key: "plugins" },
  { rm: "RM-9117", ws: "H03", source: "production", key: "exportNow" },
  { rm: "RM-9167", ws: "H04", source: "i18n", key: "cockpitCheatsheet" },
  { rm: "RM-9217", ws: "H05", source: "i18n", key: "templates" },
  { rm: "RM-9267", ws: "H06", source: "plugin", key: "registrationIssues" },
  { rm: "RM-9317", ws: "H07", source: "plugin", key: "title" },
  { rm: "RM-9367", ws: "H08", source: "web", key: "bundleFiles" },
  { rm: "RM-9417", ws: "H09", source: "i18n", key: "cockpitApprovals" },
  { rm: "RM-9467", ws: "H10", source: "i18n", key: "cockpitHealth" },
  { rm: "RM-9517", ws: "H11", source: "trust", key: "checklist" },
  { rm: "RM-9567", ws: "H12", source: "perf", key: "p95" },
  { rm: "RM-9617", ws: "H13", source: "web", key: "comparison" },
  { rm: "RM-9667", ws: "H14", source: "i18n", key: "relink" },
  { rm: "RM-9717", ws: "H15", source: "i18n", key: "cockpitOnboarding" },
  { rm: "RM-9767", ws: "H16", source: "security", key: "labelIssues" },
  { rm: "RM-9817", ws: "H17", source: "trust", key: "localOnly" },
  { rm: "RM-9867", ws: "H18", source: "proof", key: "errors" },
  { rm: "RM-9917", ws: "H19", source: "perf", key: "samples" },
] as const;

const appSource = [
  appTsx, panelsTsx, viewportPanelTsx,
  finishingPanelTsx, webPanelTsx, assetsPanelTsx,
].join("\n");

describe("Wave 6 D17 mounted EN/BN labels (mounting only)", () => {
  it("panels are mounted in App.tsx and dictionaries fully translated", () => {
    for (const name of [
      "AgentPanel", "PipelinePanel", "PerfPanel", "SecurityPanel",
      "PluginPanel", "TrustPanel", "ProofPanel", "ProductionPanel",
      "PackScriptPanel", "RenderPanel", "PackRigPanel", "WebRuntimePanel",
    ]) {
      expect(appSource, `${name} mounted in App`).toContain(`<${name}`);
    }
    for (const dict of Object.values(DICTS)) {
      expect(panelCoverage(dict.en, dict.bn)).toBe(100);
    }
  });

  it("every counted workstream label renders EN+BN or is a used i18n key", () => {
    const markup = new Map<string, { en: string; bn: string }>();
    for (const id of Object.keys(DICTS)) {
      markup.set(id, { en: panelMarkup(id, "en"), bn: panelMarkup(id, "bn") });
      expect(markup.get(id)!.en).toContain('lang="en"');
      expect(markup.get(id)!.bn).toContain('lang="bn"');
      expect(markup.get(id)!.en).toContain("aria-labelledby=");
    }
    const seen = new Set<string>();
    for (const row of ROWS) {
      const domain = row.ws[0];
      const distinct = `${domain}:${row.source}:${row.key}`;
      expect(seen.has(distinct), `${row.rm} distinct label`).toBe(false);
      seen.add(distinct);
      if (row.source === "i18n") {
        const en = (STRINGS.en as Record<string, string>)[row.key];
        const bn = (STRINGS.bn as Record<string, string>)[row.key];
        expect(en, `${row.rm} EN label`).toBeTruthy();
        expect(bn, `${row.rm} BN label`).toBeTruthy();
        expect(bn).not.toBe(en);
        expect(bn).toMatch(/[\u0980-\u09FF]/);
        expect(appSource, `${row.rm} i18n key mounted via t()`).toContain(`t("${row.key}")`);
      } else {
        const dict = DICTS[row.source];
        const en = dict.en[row.key];
        const bn = dict.bn[row.key];
        expect(en, `${row.rm} EN label`).toBeTruthy();
        expect(bn, `${row.rm} BN label`).toBeTruthy();
        expect(markup.get(row.source)!.en, `${row.rm} EN rendered`).toContain(en.replace(/&/g, "&amp;"));
        expect(markup.get(row.source)!.bn, `${row.rm} BN rendered`).toContain(bn.replace(/&/g, "&amp;"));
      }
    }
    expect(ROWS.length).toBe(102);
  });
});
