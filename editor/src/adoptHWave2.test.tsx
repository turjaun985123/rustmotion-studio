// Adoption Wave 2, Domain H D06 (editor surface): the 20
// contract-only cells zeroed in docs/mega/fix-h-audit.md,
// adopted only where a genuinely mounted panel section
// exists. SecurityPanel / PluginPanel / TrustPanel /
// ProofPanel / ProductionPanel / PerfPanel /
// WebRuntimePanel are mounted in App.tsx under the
// "packs" bottom tab; TemplatesPanel and PluginsPanel are
// mounted as their own bottom tabs ("templates" /
// "plugins"). This SSR test renders those exact
// components over typed data mirroring the shipped tree
// (dialogue-scene template manifest, subtitle-lint
// plugin) and asserts the distinct per-workstream
// section for each counted cell.
//
// Honest limits, stated plainly: App.tsx passes real
// plugins/comments/projectName into PluginPanel,
// TrustPanel, ProductionPanel and WebRuntimePanel, but
// passes no capabilities/diagnostics/frame samples into
// SecurityPanel/ProofPanel/PerfPanel — those sections
// render their empty states in the shipped app today and
// are asserted here with typed props, labelled as such
// in docs/mega/adopt-h-wave2.md. The pack panels'
// DispatchButton command names (security_capability_apply,
// plugin_ui_apply, trust_privacy_apply, ...) are not in
// the session registry; dispatch is NOT claimed here,
// only the mounted rendered section. Cells with no
// mounted section stay zero: H02 supply chain, H04
// documentation, H11 licensing, H14 migration, H15
// training, H18 incident, H19 adoption metrics, H20
// research.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { translator } from "./i18n";
import { PluginsPanel, TemplatesPanel } from "./panels";
import { PerfPanel } from "./panelPerf";
import { PluginPanel } from "./panelPlugin";
import { ProductionPanel } from "./panelProduction";
import { ProofPanel } from "./panelProof";
import { SecurityPanel } from "./panelSecurity";
import { TrustPanel } from "./panelTrust";
import { WebRuntimePanel } from "./panelWeb";

const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);
const t = translator("en");

// Shipped plugin (plugins/subtitle-lint/plugin.json).
const subtitleLint = {
  id: "subtitle-lint",
  name: "Subtitle Lint",
  version: "0.1.0",
  capabilities: ["read"],
  enabled: true,
};

// Shipped template (templates/dialogue-scene/manifest.json).
const dialogueScene = {
  id: "dialogue-scene",
  name: "Dialogue Scene (Bangla-ready)",
  description:
    "A two-line dialogue beat with burned-in subtitles: one Bangla line and one English line, title card, and an accent lower-third. Add a character asset and voice audio to make it yours.",
  license: "MIT",
  variables: [
    {
      name: "title",
      default: "একটি ছোট গল্প",
      description: "Title text shown on screen",
    },
  ],
};

describe("D06 mounted trust/ecosystem panel sections", () => {
  it("RM-9006 H01 security: granted capabilities + sanitized telemetry preview", () => {
    const out = html(
      <SecurityPanel
        lang="en"
        capabilities={["read"]}
        telemetrySample={{
          name: "panel_open",
          props: { path: "/home/user/secret.ron", count: 3 },
        }}
      />,
    );
    expect(out).toContain("Security &amp; capabilities");
    expect(out).toContain("Granted capabilities");
    expect(out).toContain("Telemetry is off — nothing is sent.");
    // Sanitizer preview strips the content path before opt-in.
    expect(out).not.toContain("secret.ron");
    expect(out).toContain("panel_open");
  });

  it("RM-9106 H03 release: delivery preset ladder + export command preview", () => {
    const out = html(<ProductionPanel lang="en" projectName="fox-dialogue" />);
    expect(out).toContain("Production &amp; delivery");
    expect(out).toContain("final — Final delivery at project size, two-pass");
    expect(out).toContain("archival — ProRes 4444 archival master (MOV)");
    expect(out).toContain("fox-dialogue");
  });

  it("RM-9206 H05 templates: shipped template list + instantiate form", () => {
    const out = html(
      <TemplatesPanel
        templates={[dialogueScene]}
        demo={false}
        t={t}
        onInstantiate={async () => ({ path: "projects/my-film" })}
      />,
    );
    expect(out).toContain("Dialogue Scene (Bangla-ready)");
    expect(out).toContain("MIT");
    expect(out).toContain("title");
  });

  it("RM-9256 H06 plugin SDK: installed plugin + UI API version", () => {
    const out = html(<PluginPanel lang="en" plugins={[subtitleLint]} />);
    expect(out).toContain("Plugin UI API version");
    expect(out).toContain("Subtitle Lint");
    expect(out).toContain("v0.1.0");
    expect(out).toContain("read");
  });

  it("RM-9306 H07 marketplace surface: installed plugin listing with run affordance", () => {
    // Installed-plugin listing only; no marketplace
    // hosting, payment or signing surface exists.
    const out = html(
      <PluginsPanel
        plugins={[subtitleLint]}
        demo={false}
        t={t}
        onRun={async () => ({})}
      />,
    );
    expect(out).toContain("Subtitle Lint");
    expect(out).toContain("Capabilities: read");
    expect(out).toContain('aria-label="Run Subtitle Lint"');
  });

  it("RM-9356 H08 partner integrations: web embed/deep-link section", () => {
    const out = html(
      <WebRuntimePanel lang="en" projectName="fox-dialogue" webgl2 />,
    );
    expect(out).toContain("Web runtime");
    expect(out).toContain("Bundle files");
    expect(out).toContain("Native vs web");
  });

  it("RM-9406 H09 governance: open/resolved review thread counts", () => {
    const out = html(
      <TrustPanel
        lang="en"
        comments={[
          { id: "c1", author: "reviewer-a", text: "check timing", atMs: 1 },
          {
            id: "c2",
            author: "reviewer-b",
            text: "fixed",
            atMs: 2,
            resolved: true,
          },
        ]}
      />,
    );
    expect(out).toContain("Open review threads");
    expect(out).toContain("Resolved review threads");
  });

  it("RM-9456 H10 support: diagnostics summary for a support report", () => {
    const out = html(
      <ProofPanel
        lang="en"
        diagnostics={[
          {
            severity: "error",
            message: "missing asset badge.png",
            line: 1,
            column: 1,
            code: "RMS001",
          },
          { severity: "warning", message: "cue too fast", line: 2, column: 3 },
        ]}
      />,
    );
    expect(out).toContain("Proof gates");
    expect(out).toContain("missing asset badge.png");
    expect(out).toContain("RMS001");
  });

  it("RM-9556 H12 benchmarking: supplied frame samples summarised, tier suggested", () => {
    const out = html(<PerfPanel lang="en" frameMs={[10, 20, 30]} />);
    expect(out).toContain("Performance");
    expect(out).toContain("20.00");
    expect(out).toContain("Suggested quality tier");
    // Empty state is honest when nothing was measured.
    expect(html(<PerfPanel lang="en" />)).toContain("No frame samples");
  });

  it("RM-9606 H13 compatibility: capability tier + native-vs-web matrix", () => {
    const out = html(<WebRuntimePanel lang="en" projectName="fox-dialogue" />);
    expect(out).toContain("Capability tier");
    expect(out).toContain('aria-label="Native vs web"');
  });

  it("RM-9756 H16 a11y/localization: Bangla chrome + string coverage", () => {
    const out = html(
      <TrustPanel
        lang="bn"
        referenceStrings={{ title: "Trust", retention: "Retention" }}
        banglaStrings={{ title: "আস্থা" }}
      />,
    );
    expect(out).toContain("আস্থা ও গোপনীয়তা");
    expect(out).toContain("50%");
  });

  it("RM-9806 H17 privacy: local-only retention + privacy checklist", () => {
    const out = html(
      <TrustPanel
        lang="en"
        checklist={[
          { id: "local", label: "Project files stay on this machine", done: true },
          { id: "telemetry", label: "Telemetry opt-in reviewed", done: false },
        ]}
      />,
    );
    expect(out).toContain("Local only — no cloud copy");
    expect(out).toContain("Privacy checklist");
    expect(out).toContain("Project files stay on this machine");
  });
});
