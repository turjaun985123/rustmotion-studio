// Adoption Wave 3, Domain A D17 (a11y/localization): the
// w-a label-pack cells zeroed in docs/mega/fix-a-audit.md as
// "unmounted", adopted only where EN/Bangla label packs are
// genuinely mounted on a real editor surface. The four panels
// below are mounted in App.tsx (AgentPanel, PipelinePanel,
// PluginPanel, ProofPanel in the pack-panel dock) and carry
// full EN/BN dictionaries rendered through PanelShell
// (labelled <section>, lang attribute, aria-labelled lists).
// This SSR test renders those exact components in both
// languages and asserts the distinct per-workstream labels.
//
// Counted: A04 RM-2167 (AgentPanel, typed command synthesis),
// A14 RM-2667 (ProofPanel, evaluation), A15 RM-2717
// (PipelinePanel, tool observability job log), A20 RM-2967
// (PluginPanel, marketplace/skill packaging).
// Still zero: A11 RM-2517 (agent memory/session continuity) —
// no mounted memory/session panel carries Bangla labels;
// EventLogPanel chrome is hardcoded English, so mounting is
// not genuine there. Screen-reader verdict stays the user's
// and is not claimed here. See docs/mega/adopt-a-wave3.md.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { AgentPanel, AGENT_STRINGS } from "./panelAgent";
import { PipelinePanel, PIPELINE_STRINGS } from "./panelPipeline";
import { PluginPanel, PLUGIN_STRINGS } from "./panelPlugin";
import { ProofPanel, PROOF_STRINGS } from "./panelProof";
import { panelCoverage } from "./panelShared";

const noop = () => {};
const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);

describe("D17 label packs mounted on real panels", () => {
  it("every counted panel dictionary is fully translated", () => {
    for (const dict of [
      AGENT_STRINGS,
      PROOF_STRINGS,
      PIPELINE_STRINGS,
      PLUGIN_STRINGS,
    ]) {
      expect(panelCoverage(dict.en, dict.bn)).toBe(100);
      expect(Object.keys(dict.bn).sort()).toEqual(
        Object.keys(dict.en).sort(),
      );
    }
  });

  it("RM-2167 A04 command synthesis: AgentPanel EN/BN labels", () => {
    const en = html(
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
    expect(en).toContain('aria-labelledby="panel-agent-title"');
    expect(en).toContain('lang="en"');
    expect(en).toContain("Agent studio");
    expect(en).toContain('aria-label="Commands"');
    expect(en).toContain("Search commands");
    expect(en).toContain("Approve agent plan");

    const bn = html(
      <AgentPanel
        lang="bn"
        onDispatch={noop}
        commands={[{ id: "a", title: "Add scene", category: "scene" }]}
      />,
    );
    expect(bn).toContain('lang="bn"');
    expect(bn).toContain("এজেন্ট স্টুডিও");
    expect(bn).toContain('aria-label="কমান্ড"');
    expect(bn).toContain("কমান্ড খুঁজুন");
    expect(bn).toContain("এজেন্ট পরিকল্পনা অনুমোদন করুন");
  });

  it("RM-2667 A14 evaluation: ProofPanel EN/BN labels", () => {
    const en = html(
      <ProofPanel
        lang="en"
        onDispatch={noop}
        gates={[
          { id: "g1", label: "CI", state: "passed" },
          { id: "g2", label: "Golden", state: "failed" },
        ]}
      />,
    );
    expect(en).toContain('aria-labelledby="panel-proof-title"');
    expect(en).toContain("Proof gates");
    expect(en).toContain('aria-label="Gates"');
    expect(en).toContain("passed");
    expect(en).toContain("failed");

    const bn = html(
      <ProofPanel
        lang="bn"
        onDispatch={noop}
        gates={[{ id: "g1", label: "CI", state: "pending" }]}
      />,
    );
    expect(bn).toContain('lang="bn"');
    expect(bn).toContain("প্রমাণ গেট");
    expect(bn).toContain('aria-label="গেট"');
    expect(bn).toContain("অপেক্ষমাণ");
  });

  it("RM-2717 A15 observability: PipelinePanel EN/BN labels", () => {
    const en = html(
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
    expect(en).toContain('aria-labelledby="panel-pipeline-title"');
    expect(en).toContain("Pipeline jobs");
    expect(en).toContain('aria-label="Job log"');
    expect(en).toContain("Filter log");
    expect(en).toContain("Cancel job");
    expect(en).toContain('role="progressbar"');

    const bn = html(
      <PipelinePanel
        lang="bn"
        onDispatch={noop}
        jobs={[{ id: "j1", label: "Render", state: "running", progress: 0.5 }]}
        log={[{ atMs: 1, level: "error", text: "boom" }]}
      />,
    );
    expect(bn).toContain('lang="bn"');
    expect(bn).toContain("পাইপলাইন জব");
    expect(bn).toContain('aria-label="জব লগ"');
    expect(bn).toContain("লগ ফিল্টার");
    expect(bn).toContain("জব বাতিল করুন");
  });

  it("RM-2967 A20 packaging: PluginPanel EN/BN labels", () => {
    const en = html(
      <PluginPanel
        lang="en"
        onDispatch={noop}
        plugins={[
          {
            id: "lint",
            name: "Lint",
            version: "0.1.0",
            capabilities: ["read-project"],
            enabled: true,
          },
        ]}
      />,
    );
    expect(en).toContain('aria-labelledby="panel-plugin-title"');
    expect(en).toContain("Plugins");
    expect(en).toContain('aria-label="Plugins"');
    expect(en).toContain("Plugin UI API version");
    expect(en).toContain("Enabled");

    const bn = html(
      <PluginPanel
        lang="bn"
        onDispatch={noop}
        plugins={[
          {
            id: "lint",
            name: "Lint",
            version: "0.1.0",
            capabilities: ["read-project"],
            enabled: false,
          },
        ]}
      />,
    );
    expect(bn).toContain('lang="bn"');
    expect(bn).toContain("প্লাগইন");
    expect(bn).toContain('aria-label="প্লাগইন"');
    expect(bn).toContain("নিষ্ক্রিয়");
  });
});
