// Adoption Wave 2, Domain G06 (editor surface): the 20
// invented-panel cells zeroed in docs/mega/fix-g-audit.md,
// adopted only where a genuinely mounted panel section
// exists in App.tsx (ImportWizardPanel / FinishingPanel /
// EventLogPanel / CommentsPanel / DiffPanel /
// TemplatesPanel bottom tabs; AgentPanel / PipelinePanel /
// SecurityPanel / ProductionPanel / ProofPanel pack area).
// This SSR test renders those exact components and asserts
// the distinct per-workstream section for each counted
// cell. Supplied typed props prove the component surface
// (prior-wave precedent); App mounts the pack panels
// without jobs/log/command props, so App data wiring for
// those is NOT claimed. Raw pack dispatch names
// (pipeline_jobs_apply, security_capability_apply,
// agent_studio_apply) are translated or blocked by
// panelDispatch.ts and are not claimed as session commands;
// production_delivery_apply is a real registry command.
//
// Counted (16): G01 RM-8006, G02 RM-8056, G03 RM-8106,
// G04 RM-8156, G05 RM-8206, G06 RM-8256, G08 RM-8356,
// G09 RM-8406, G12 RM-8556, G13 RM-8606, G15 RM-8706,
// G16 RM-8756, G17 RM-8806, G18 RM-8856, G19 RM-8906,
// G20 RM-8956.
// Zero (4): G07 RM-8306 worker fleet (no mounted
// fleet/worker panel; pipeline jobs are not fleet
// management), G10 RM-8456 cost/budget (PerfPanel frame
// budget is performance, not production cost), G11
// RM-8506 multi-tenant (TrustPanel retention is not tenant
// administration), G14 RM-8656 backup/recovery (no mounted
// backup/restore panel).
// See docs/mega/adopt-g-wave2.md.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ImportWizardPanel } from "./assetsPanel";
import { FinishingPanel } from "./finishingPanel";
import { translator } from "./i18n";
import { AgentPanel } from "./panelAgent";
import { PipelinePanel } from "./panelPipeline";
import { ProductionPanel } from "./panelProduction";
import { ProofPanel } from "./panelProof";
import { SecurityPanel } from "./panelSecurity";
import {
  CommentsPanel,
  DiffPanel,
  EventLogPanel,
  TemplatesPanel,
} from "./panels";

const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);
const t = translator("en");
const noop = () => undefined;

const importHtml = html(<ImportWizardPanel lang="en" />);
const finishingHtml = html(
  <FinishingPanel lang="en" projectName="fox-dialogue" />,
);

describe("adopt G wave2 D06 mounted panels", () => {
  it("G01 RM-8006 import wizard plan section", () => {
    expect(importHtml).toContain('data-testid="import-wizard"');
    expect(importHtml).toContain('data-testid="import-plan"');
    expect(importHtml).toContain("dedupe");
    expect(importHtml).toContain("quarantine");
  });

  it("G02 RM-8056 interchange fidelity matrix section", () => {
    expect(importHtml).toContain("Interchange fidelity");
    expect(importHtml).toContain('data-testid="interchange-matrix"');
  });

  it("G09 RM-8406 relink suggestions section", () => {
    expect(importHtml).toContain("Relink suggestions for");
    expect(importHtml).toContain("assets/fox-hero.glb");
  });

  it("G18 RM-8856 credits section with missing-license warning", () => {
    expect(importHtml).toContain("Credits");
    expect(importHtml).toContain("CC-BY");
  });

  it("G03 RM-8106 templates panel with shipped template shape", () => {
    const out = html(
      <TemplatesPanel
        templates={[
          {
            id: "dialogue-scene",
            name: "Dialogue Scene",
            description: "Two-character Bangla dialogue",
            license: "MIT",
            variables: [
              { name: "title", default: "Dialogue", description: "Scene title" },
              { name: "accent", default: "#ff8800", description: "Accent color" },
            ],
          },
        ]}
        demo={false}
        t={t}
        onInstantiate={async () => ({ path: "projects/my-film" })}
      />,
    );
    expect(out).toContain("Dialogue Scene");
    expect(out).toContain("MIT");
    expect(out).toContain("title");
    expect(out).toContain("projects/my-film");
  });

  it("G04 RM-8156 diff panel initial surface", () => {
    const out = html(
      <DiffPanel
        demo={false}
        t={t}
        onRun={async () => ({
          summary: { added: 0, removed: 0, changed: 0 },
          changes: [],
        })}
      />,
    );
    expect(out).toContain("fox-dialogue-v2");
    expect(out).toContain("diff-panel");
  });

  it("G05 RM-8206 comments panel review thread", () => {
    const out = html(
      <CommentsPanel
        comments={[
          {
            id: "c1",
            author: "reviewer-a",
            createdAt: "2026-12-14T10:00:00Z",
            body: "Fox entrance reads late",
            frame: 90,
            entityUid: "fox",
            replies: [
              {
                author: "animator-b",
                createdAt: "2026-12-14T11:00:00Z",
                body: "Shifting two frames earlier",
              },
            ],
            assignee: "animator-b",
          },
        ]}
        fps={30}
        playhead={90}
        totalFrames={300}
        author="reviewer-a"
        demo={false}
        reviewMode
        report={null}
        t={t}
        onAuthorChange={noop}
        onJump={noop}
        onAdd={noop}
        onReply={noop}
        onResolve={noop}
        onToggleReviewMode={noop}
        onReviewReport={noop}
      />,
    );
    expect(out).toContain("reviewer-a");
    expect(out).toContain("Fox entrance reads late");
    expect(out).toContain("animator-b");
    expect(out).toContain("Jump to frame 90");
  });

  it("G06 RM-8256 pipeline jobs panel counts and log", () => {
    const out = html(
      <PipelinePanel
        lang="en"
        jobs={[
          { id: "j1", label: "render chunk 0", state: "running", progress: 0.5 },
          { id: "j2", label: "render chunk 1", state: "queued", progress: 0 },
          { id: "j3", label: "encode final", state: "failed", progress: 0.9 },
          { id: "j4", label: "caption qa", state: "done", progress: 1 },
        ]}
        log={[
          { atMs: 1, level: "info", text: "chunk 0 claimed" },
          { atMs: 2, level: "error", text: "encode final failed" },
        ]}
      />,
    );
    expect(out).toContain("Pipeline jobs");
    expect(out).toContain("render chunk 0");
    expect(out).toContain("encode final failed");
    expect(out).toContain('data-command="pipeline_jobs_apply"');
  });

  it("G08 RM-8356 finishing batch command section", () => {
    expect(finishingHtml).toContain("Batch:");
    expect(finishingHtml).toContain("youtube-1080p");
    expect(finishingHtml).toContain("reels-9x16");
    expect(finishingHtml).toContain("square-1x1");
  });

  it("G15 RM-8706 finishing preset section", () => {
    expect(finishingHtml).toContain('data-testid="finishing-panel"');
    expect(finishingHtml).toContain('data-testid="finishing-preset"');
    expect(finishingHtml).toContain("1080");
    expect(finishingHtml).toContain("1920");
  });

  it("G16 RM-8756 caption speed and loudness section", () => {
    expect(finishingHtml).toContain("আমি স্কুলে যাচ্ছি");
    expect(finishingHtml).toContain("chars/s");
    expect(finishingHtml).toContain("LUFS");
    expect(finishingHtml).toContain("stems");
  });

  it("G12 RM-8556 security capabilities and telemetry off", () => {
    const out = html(
      <SecurityPanel
        lang="en"
        capabilities={["read", "write"]}
        telemetryOptIn={false}
        telemetrySample={{ name: "panel_open", props: { panel: "security" } }}
      />,
    );
    expect(out).toContain("Security &amp; capabilities");
    expect(out).toContain("read, write");
    expect(out).toContain("Telemetry is off — nothing is sent.");
  });

  it("G13 RM-8606 event log panel", () => {
    const out = html(
      <EventLogPanel
        events={[
          { seq: 1, kind: "session", summary: "project opened", at: 0 },
          { seq: 2, kind: "error", summary: "render chunk failed", at: 1000 },
        ]}
      />,
    );
    expect(out).toContain("Session activity");
    expect(out).toContain("render chunk failed");
    expect(out).toContain("event-error");
  });

  it("G17 RM-8806 production delivery panel", () => {
    const out = html(
      <ProductionPanel
        lang="en"
        projectName="fox-dialogue"
        captionText="আমি স্কুলে যাচ্ছি"
        captionSeconds={2.6}
      />,
    );
    expect(out).toContain("Production &amp; delivery");
    expect(out).toContain("Delivery preset");
    expect(out).toContain("Batch command preview");
    expect(out).toContain('data-command="production_delivery_apply"');
  });

  it("G19 RM-8906 agent commands and macro panel", () => {
    const out = html(
      <AgentPanel
        lang="en"
        commands={[
          {
            id: "preview_start",
            title: "Start preview",
            category: "render",
            keywords: ["preview", "render"],
            shortcut: "Ctrl+P",
          },
          {
            id: "finish_export",
            title: "Finish export",
            category: "delivery",
            keywords: ["export"],
          },
        ]}
        macro={{
          id: "nightly",
          name: "Nightly pipeline",
          steps: [{ commandId: "preview_start" }, { commandId: "finish_export" }],
        }}
      />,
    );
    expect(out).toContain("Start preview");
    expect(out).toContain("Finish export");
    expect(out).toContain("Search commands");
  });

  it("G20 RM-8956 proof gates panel", () => {
    const out = html(
      <ProofPanel
        lang="en"
        gates={[
          { id: "validate", label: "Project validates", state: "passed" },
          { id: "captions", label: "Caption QA", state: "pending" },
          { id: "loudness", label: "Loudness", state: "failed", evidence: "-9 LUFS" },
        ]}
        diagnostics={[
          { severity: "error", message: "loudness over target", line: 1, column: 1 },
          { severity: "warning", message: "caption near limit", line: 2, column: 3 },
        ]}
      />,
    );
    expect(out).toContain("Proof gates");
    expect(out).toContain("Project validates");
    expect(out).toContain("loudness over target");
  });
});
