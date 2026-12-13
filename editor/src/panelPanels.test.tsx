// Phase C pack panels: SSR render tests (vitest node env, no
// jsdom/testing-library in package.json — react-dom/server is
// the available renderer). Asserts labelled sections, EN/Bangla
// chrome, dispatch-command naming, and honest empty states.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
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
import {
  PANEL_REGISTRY,
  PANEL_SHARED_STRINGS,
  panelCoverage,
  panelEntry,
} from "./panelShared";
import { TrustPanel, TRUST_STRINGS } from "./panelTrust";
import { WebRuntimePanel, WEB_STRINGS } from "./panelWeb";

const noop = () => {};
const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);

const ALL_STRINGS = [
  AGENT_STRINGS, PIPELINE_STRINGS, PERF_STRINGS, SECURITY_STRINGS,
  PLUGIN_STRINGS, TRUST_STRINGS, PROOF_STRINGS, PRODUCTION_STRINGS,
  SCRIPT_STRINGS, RENDER_STRINGS, RIG_STRINGS, WEB_STRINGS,
  PANEL_SHARED_STRINGS,
];

describe("panel registry + strings", () => {
  it("registers the 12 pack panels with floor command names", () => {
    expect(PANEL_REGISTRY.map((p) => p.id)).toEqual([
      "agent", "pipeline", "perf", "security", "plugin", "trust",
      "proof", "production", "script", "render", "rig", "web",
    ]);
    for (const entry of PANEL_REGISTRY) {
      expect(entry.inspectCommand).toBe(`${entry.slug}_inspect`);
      expect(entry.applyCommand).toBe(`${entry.slug}_apply`);
    }
    expect(panelEntry("rig")?.domain).toBe("D");
    expect(panelEntry("nope")).toBeUndefined();
  });
  it("every panel dictionary is fully translated to Bangla", () => {
    for (const dict of ALL_STRINGS) {
      expect(panelCoverage(dict.en, dict.bn)).toBe(100);
      expect(Object.keys(dict.bn).sort()).toEqual(Object.keys(dict.en).sort());
    }
  });
});

describe("panel rendering (EN + BN, aria, dispatch)", () => {
  it("agent: ranked commands, audit, approve dispatch", () => {
    const out = html(
      <AgentPanel
        lang="en"
        onDispatch={noop}
        commands={[
          { id: "a", title: "Add scene", category: "scene", shortcut: "Ctrl+N" },
          { id: "b", title: "Hidden", category: "misc" },
        ]}
        macro={{ id: "m1", name: "M", steps: [{ commandId: "ghost" }] }}
      />,
    );
    expect(out).toContain('aria-labelledby="panel-agent-title"');
    expect(out).toContain("Add scene");
    expect(out).toContain("Undiscoverable");
    expect(out).toContain("unknown command ghost");
    expect(out).toContain('data-command="agent_studio_apply"');
    expect(html(<AgentPanel lang="bn" />)).toContain("এজেন্ট স্টুডিও");
    expect(html(<AgentPanel lang="en" />)).toContain("No commands registered");
  });

  it("pipeline: counts, progressbar, cancel/retry, log filter surface", () => {
    const out = html(
      <PipelinePanel
        lang="en"
        onDispatch={noop}
        jobs={[
          { id: "j1", label: "Render", state: "running", progress: 0.5 },
          { id: "j2", label: "Encode", state: "failed", progress: 0.2 },
        ]}
        log={[{ atMs: 1, level: "error", text: "boom" }]}
      />,
    );
    expect(out).toContain('role="progressbar"');
    expect(out).toContain('aria-valuenow="50"');
    expect(out).toContain("Cancel job");
    expect(out).toContain("Retry job");
    expect(out).toContain("boom");
    expect(html(<PipelinePanel lang="bn" />)).toContain("পাইপলাইন জব");
  });

  it("perf: stats + tier from supplied samples only", () => {
    const out = html(<PerfPanel lang="en" onDispatch={noop} frameMs={[10, 20, 30]} />);
    expect(out).toContain("20.00");
    expect(out).toContain("Suggested quality tier");
    expect(html(<PerfPanel lang="en" />)).toContain("No frame samples");
    expect(html(<PerfPanel lang="bn" frameMs={[8]} />)).toContain("পারফরম্যান্স");
  });

  it("security: sanitizer preview strips content keys, opt-in dispatch", () => {
    const out = html(
      <SecurityPanel
        lang="en"
        onDispatch={noop}
        capabilities={["read-scene"]}
        controls={[{ id: "x" }]}
        telemetrySample={{
          name: "panel_open",
          props: { path: "/home/user/secret.ron", count: 3 },
        }}
      />,
    );
    expect(out).toContain("read-scene");
    expect(out).toContain("missing accessible name");
    expect(out).toContain("Telemetry is off");
    expect(out).not.toContain("secret.ron");
    expect(out).toContain("&quot;count&quot;: 3");
    expect(html(<SecurityPanel lang="bn" />)).toContain("নিরাপত্তা");
  });

  it("plugin: list, api version, registration validation", () => {
    const out = html(
      <PluginPanel
        lang="en"
        onDispatch={noop}
        plugins={[{
          id: "lint", name: "Lint", version: "0.1.0",
          capabilities: ["read-project"], enabled: true,
        }]}
        registration={{
          pluginId: "Bad Id", panelId: "lint-panel", title: "",
          capabilities: ["teleport"], apiVersion: 99,
        }}
      />,
    );
    expect(out).toContain("Lint");
    expect(out).toContain("kebab-case");
    expect(out).toContain("unknown capability teleport");
    expect(html(<PluginPanel lang="bn" />)).toContain("প্লাগইন");
  });

  it("trust: thread counts, coverage, retention", () => {
    const out = html(
      <TrustPanel
        lang="en"
        onDispatch={noop}
        cloudCopy
        comments={[
          { id: "c1", author: "a", text: "x", atMs: 0 },
          { id: "c2", author: "b", text: "y", atMs: 0, resolved: true },
        ]}
        referenceStrings={{ a: "A", b: "B" }}
        banglaStrings={{ a: "অ" }}
        checklist={[{ id: "k", label: "No content telemetry", done: true }]}
      />,
    );
    expect(out).toContain("50%");
    expect(out).toContain("Cloud copy enabled");
    expect(out).toContain("No content telemetry");
    expect(html(<TrustPanel lang="bn" />)).toContain("আস্থা");
  });

  it("proof: gate states + sorted diagnostics, never self-green", () => {
    const out = html(
      <ProofPanel
        lang="en"
        gates={[{ id: "ci", label: "CI", state: "pending", evidence: "run 1" }]}
        diagnostics={[
          { severity: "info", message: "note", line: 9, column: 1 },
          { severity: "error", message: "bad", line: 2, column: 3, code: "E1" },
        ]}
      />,
    );
    expect(out.indexOf("bad")).toBeLessThan(out.indexOf("note"));
    expect(out).toContain("pending");
    expect(html(<ProofPanel lang="bn" />)).toContain("প্রমাণ গেট");
  });

  it("production: presets, caption verdict, command preview", () => {
    const out = html(
      <ProductionPanel
        lang="en"
        onDispatch={noop}
        projectName="demo"
        captionText="আসসালামু আলাইকুম"
        captionSeconds={2}
      />,
    );
    expect(out).toContain("youtube-1080p");
    expect(out).toContain("rustmotion finish export");
    expect(out).toContain('data-command="production_delivery_apply"');
    expect(html(<ProductionPanel lang="bn" />)).toContain("প্রোডাকশন");
  });

  it("script: demo honesty without session, result with session", () => {
    const demo = html(<ScriptPanel lang="en" />);
    expect(demo).toContain("nothing was executed");
    expect(demo).toContain("disabled");
    const out = html(
      <ScriptPanel
        lang="en"
        onDispatch={noop}
        diagnostics={[{ severity: "warning", message: "unused", line: 1, column: 1 }]}
        result={{ output: "done", logs: ["hi"], editsApplied: 2, dryRun: true }}
      />,
    );
    expect(out).toContain("unused");
    expect(out).toContain("done");
    expect(html(<ScriptPanel lang="bn" onDispatch={noop} />)).toContain("স্ক্রিপ্ট চালান");
  });

  it("render: graph validation, topo order, recompile set", () => {
    const out = html(
      <RenderPanel
        lang="en"
        onDispatch={noop}
        changedNodeId="tex"
        nodes={[
          { id: "tex", kind: "texture", inputs: [], outputs: [{ name: "out", type: "texture" }] },
          { id: "mat", kind: "material", inputs: [{ name: "map", type: "texture" }], outputs: [] },
        ]}
        edges={[{ fromNode: "tex", fromPort: "out", toNode: "mat", toPort: "map" }]}
      />,
    );
    expect(out).toContain("tex → mat");
    expect(out).toContain("Recompile after change");
    expect(html(<RenderPanel lang="bn" />)).toContain("রেন্ডার গ্রাফ");
  });

  it("rig: tree depth indent, validation, normalized weights", () => {
    const out = html(
      <RigPanel
        lang="en"
        onDispatch={noop}
        bones={[
          { id: "root", name: "Root", parentId: null, length: 1 },
          { id: "arm", name: "Arm", parentId: "root", length: -1 },
        ]}
        weights={{ root: 3, arm: 1 }}
      />,
    );
    expect(out).toContain("negative length");
    expect(out).toContain("root: 0.750");
    expect(html(<RigPanel lang="bn" />)).toContain("রিগ");
  });

  it("web: tier from injected caps, bundle plan, comparison", () => {
    const out = html(
      <WebRuntimePanel lang="en" onDispatch={noop} projectName="demo" webgl2 />,
    );
    expect(out).toContain("webgl2");
    expect(out).toContain("rm_web.wasm");
    expect(out).toContain("Native vs web");
    expect(html(<WebRuntimePanel lang="bn" webgpu />)).toContain("ওয়েব রানটাইম");
  });

  it("mutating buttons are disabled without a session (no fake edits)", () => {
    const out = html(<RigPanel lang="en" bones={[]} />);
    expect(out).toContain("Read-only preview");
    expect(out).toContain("disabled");
  });
});
