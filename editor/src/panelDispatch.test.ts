import { describe, expect, it } from "vitest";
import {
  PANEL_DISPATCH_TABLE,
  describePanelTranslation,
  knownPanelCommands,
  panelDispatchCoverage,
  translatePanelAction,
} from "./panelDispatch";
import { PANEL_REGISTRY } from "./panelShared";

describe("panel dispatch table", () => {
  it("covers every registered panel apply command", () => {
    const known = knownPanelCommands();
    for (const entry of PANEL_REGISTRY) {
      expect(known, entry.id).toContain(entry.applyCommand);
    }
    expect(panelDispatchCoverage()).toEqual({
      total: 13,
      faithful: 2,
      context: 3,
      blocked: 8,
    });
    for (const entry of PANEL_DISPATCH_TABLE) {
      if (entry.status === "blocked") {
        expect(entry.panelFix, entry.panelCommand).toBeTruthy();
        expect(entry.sessionCommand, entry.panelCommand).toBeUndefined();
      } else {
        expect(entry.sessionCommand, entry.panelCommand).toBeTruthy();
      }
      if (entry.status === "context") {
        expect(entry.requires.length, entry.panelCommand).toBeGreaterThan(0);
      }
    }
  });
});

describe("faithful translations", () => {
  it("pipeline cancel maps jobId to job_id", () => {
    expect(
      translatePanelAction("pipeline_jobs_apply", {
        action: "cancel",
        jobId: "pack-job-abc",
      }),
    ).toEqual({
      kind: "pack",
      panelCommand: "pipeline_jobs_apply",
      command: "pipeline_job_cancel_apply",
      args: { job_id: "pack-job-abc" },
      undoable: false,
    });
  });

  it("script run and dry-run stay script translations", () => {
    expect(
      translatePanelAction("script_runtime_apply", {
        source: "scene()",
        dryRun: true,
      }),
    ).toMatchObject({ kind: "script", source: "scene()", dryRun: true });
    expect(
      translatePanelAction("script_runtime_apply", { source: 3, dryRun: false }),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
  });
});

describe("context translations", () => {
  it("pipeline retry re-enqueues the original spec, never invents one", () => {
    expect(
      translatePanelAction("pipeline_jobs_apply", {
        action: "retry",
        jobId: "pack-job-abc",
      }),
    ).toMatchObject({ kind: "blocked", code: "missing_context" });
    expect(
      translatePanelAction(
        "pipeline_jobs_apply",
        { action: "retry", jobId: "pack-job-abc" },
        {
          pipelineJobs: {
            "pack-job-abc": {
              kind: "render",
              start_frame: 0,
              end_frame: 90,
              priority: "high",
            },
          },
        },
      ),
    ).toEqual({
      kind: "pack",
      panelCommand: "pipeline_jobs_apply",
      command: "pipeline_job_apply",
      args: { kind: "render", start_frame: 0, end_frame: 90, priority: "high" },
      undoable: true,
    });
    expect(
      translatePanelAction(
        "pipeline_jobs_apply",
        { action: "retry", jobId: "j" },
        { pipelineJobs: { j: { kind: "bogus" } } },
      ),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
  });

  it("plugin toggle needs the real lifecycle state", () => {
    expect(
      translatePanelAction("plugin_ui_apply", {
        pluginId: "acme.lint",
        enabled: true,
      }),
    ).toMatchObject({ kind: "blocked", code: "missing_context" });
    expect(
      translatePanelAction(
        "plugin_ui_apply",
        { pluginId: "acme.lint", enabled: true },
        { pluginLifecycle: { "acme.lint": "disabled" } },
      ),
    ).toMatchObject({
      kind: "pack",
      command: "plugin_lifecycle_apply",
      args: { id: "acme.lint", from_state: "disabled", action: "enable" },
    });
    // Revoked cannot enable; already-enabled is a no-op block;
    // non-namespaced ids refuse before dispatch.
    expect(
      translatePanelAction(
        "plugin_ui_apply",
        { pluginId: "acme.lint", enabled: true },
        { pluginLifecycle: { "acme.lint": "revoked" } },
      ),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
    expect(
      translatePanelAction(
        "plugin_ui_apply",
        { pluginId: "acme.lint", enabled: true },
        { pluginLifecycle: { "acme.lint": "enabled" } },
      ),
    ).toMatchObject({ kind: "blocked", code: "already_in_state" });
    expect(
      translatePanelAction(
        "plugin_ui_apply",
        { pluginId: "lint", enabled: true },
        { pluginLifecycle: { lint: "installed" } },
      ),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
  });

  it("production social preset schedules delivery with context + confirmation", () => {
    const args = { preset: "youtube-1080p", project: "hero" };
    expect(translatePanelAction("production_delivery_apply", args)).toMatchObject({
      kind: "blocked",
      code: "missing_context",
    });
    expect(
      translatePanelAction("production_delivery_apply", args, {
        project: { name: "hero", durationFrames: 300, fps: 30 },
      }),
    ).toMatchObject({ kind: "blocked", code: "confirmation_required" });
    expect(
      translatePanelAction("production_delivery_apply", args, {
        project: { name: "hero", durationFrames: 300, fps: 30, workers: 2 },
        confirmations: { productionDelivery: true },
      }),
    ).toEqual({
      kind: "pack",
      panelCommand: "production_delivery_apply",
      command: "production_delivery_apply",
      args: {
        platform: "youtube",
        total_frames: 300,
        fps: 30,
        confirm_delivery: true,
        workers: 2,
      },
      undoable: false,
    });
  });

  it("production encode presets never fake a delivery schedule", () => {
    for (const preset of ["final", "archival", "preview", "web"]) {
      expect(
        translatePanelAction(
          "production_delivery_apply",
          { preset, project: "hero" },
          {
            project: { name: "hero", durationFrames: 300, fps: 30 },
            confirmations: { productionDelivery: true },
          },
        ),
        preset,
      ).toMatchObject({ kind: "blocked", code: "no_session_command" });
    }
  });
});

describe("blocked translations stay honest", () => {
  it("count-only and lookalike actions block with a panel fix", () => {
    const cases: [string, Record<string, unknown>][] = [
      ["agent_studio_apply", { macroId: "m1" }],
      ["performance_budget_apply", { tier: "half" }],
      ["security_capability_apply", { telemetryOptIn: true }],
      ["trust_privacy_apply", { cloudCopy: false }],
      ["proof_gates_apply", {}],
      ["render_graph_apply", { nodeCount: 3, edgeCount: 2 }],
      ["rig_editor_apply", { boneCount: 12 }],
      ["web_runtime_apply", { project: "hero", tier: "webgpu" }],
    ];
    for (const [command, args] of cases) {
      const out = translatePanelAction(command, args);
      expect(out.kind, command).toBe("blocked");
      if (out.kind === "blocked") {
        expect(out.code, command).toBe("no_session_command");
        expect(out.panelFix, command).toBeTruthy();
        expect(describePanelTranslation(out, "bn").length).toBeGreaterThan(0);
      }
    }
  });

  it("unknown commands and bad args block, never dispatch", () => {
    expect(translatePanelAction("nope_apply", {})).toMatchObject({
      kind: "blocked",
      code: "unknown_panel_command",
    });
    expect(
      translatePanelAction("pipeline_jobs_apply", { action: "cancel", jobId: "" }),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
    expect(
      translatePanelAction("pipeline_jobs_apply", { action: "explode", jobId: "j" }),
    ).toMatchObject({ kind: "blocked", code: "invalid_args" });
  });

  it("status text is bilingual", () => {
    const pack = translatePanelAction("pipeline_jobs_apply", {
      action: "cancel",
      jobId: "pack-job-abc",
    });
    expect(describePanelTranslation(pack, "en")).toContain(
      "pipeline_job_cancel_apply",
    );
    expect(describePanelTranslation(pack, "bn")).toContain(
      "pipeline_job_cancel_apply",
    );
  });
});
