import { describe, expect, it } from "vitest";
import {
  buildPanelDispatchContext,
  packStateFrom,
  pipelineJobSpecsFromPackState,
  pluginLifecycleFromPackState,
  pluginLifecycleFromPluginInfo,
} from "./evidenceEfContext";
import { translatePanelAction } from "./panelDispatch";

// Shape mirrors rm-session PackState JSON as attached to a
// pack_command outcome (`pack_state`) after a mutating apply.
const OUTCOME = {
  applied: true,
  plan_digest: "abc",
  pack_state: {
    jobs: [
      {
        job_id: "pack-job-abc",
        dedupe_key: "abc",
        kind: "render",
        start_frame: 10,
        end_frame: 70,
        priority: "high",
        priority_points: 200,
        tenant: "default",
        project: "fox",
        status: "queued",
        revoke_leases: false,
        preserve_verified_artifacts: false,
      },
    ],
    plugins: {
      "acme.lint": { lifecycle: "enabled", grants: ["editor"] },
      "acme.new": { lifecycle: null, grants: [] },
      "acme.off": { lifecycle: "disabled", grants: [] },
    },
  },
};

describe("panel context sources from session state shape", () => {
  it("finds pack_state in outcome, state_json and bare state", () => {
    expect(packStateFrom(OUTCOME)).toBe(OUTCOME.pack_state);
    expect(packStateFrom(OUTCOME.pack_state)).toBe(OUTCOME.pack_state);
    expect(
      packStateFrom({ project_name: "fox", pack_state: OUTCOME.pack_state }),
    ).toBe(OUTCOME.pack_state);
    // Inspect/dry-run outcomes carry no pack_state.
    expect(packStateFrom({ applied: false })).toBeUndefined();
    expect(packStateFrom(null)).toBeUndefined();
    expect(packStateFrom("nope")).toBeUndefined();
  });

  it("extracts retry specs without session bookkeeping", () => {
    const jobs = pipelineJobSpecsFromPackState(OUTCOME);
    expect(jobs.rejected).toEqual([]);
    expect(jobs.specs["pack-job-abc"]).toEqual({
      kind: "render",
      start_frame: 10,
      end_frame: 70,
      priority: "high",
      tenant: "default",
      project: "fox",
    });
    expect(jobs.statuses["pack-job-abc"]).toBe("queued");
  });

  it("extracts lifecycle; null stays unknown, never invented", () => {
    const plugins = pluginLifecycleFromPackState(OUTCOME);
    expect(plugins.lifecycle).toEqual({
      "acme.lint": "enabled",
      "acme.off": "disabled",
    });
    expect(plugins.unknownState).toEqual(["acme.new"]);
    expect(plugins.rejected).toEqual([]);
  });

  it("enabled boolean alone is not a lifecycle source", () => {
    const fromInfo = pluginLifecycleFromPluginInfo([
      { id: "acme.lint", enabled: true },
      { id: "acme.off", enabled: false },
    ]);
    expect(fromInfo.lifecycle).toEqual({});
    expect(fromInfo.unknownState).toEqual(["acme.lint", "acme.off"]);
  });

  it("rejects malformed entries with reasons", () => {
    const jobs = pipelineJobSpecsFromPackState({
      jobs: [
        { job_id: "j1", kind: "bogus", status: "queued", start_frame: 0 },
        { job_id: "j2", kind: "render", status: "failed", start_frame: 0 },
        {
          job_id: "j3",
          kind: "render",
          status: "queued",
          start_frame: 5,
          end_frame: 5,
        },
        { kind: "render", status: "queued", start_frame: 0 },
        "junk",
      ],
    });
    expect(jobs.specs).toEqual({});
    expect(jobs.rejected).toHaveLength(5);
    const plugins = pluginLifecycleFromPackState({
      plugins: { "acme.x": { lifecycle: "sleeping" }, "acme.y": 3 },
    });
    expect(plugins.lifecycle).toEqual({});
    expect(plugins.rejected).toHaveLength(2);
  });

  it("built context unblocks retry and plugin toggle dispatch", () => {
    const built = buildPanelDispatchContext({ sessionState: OUTCOME });
    expect(built.hasPackState).toBe(true);
    const retry = translatePanelAction(
      "pipeline_jobs_apply",
      { action: "retry", jobId: "pack-job-abc" },
      built.context,
    );
    expect(retry).toMatchObject({
      kind: "pack",
      command: "pipeline_job_apply",
      args: { kind: "render", start_frame: 10, end_frame: 70 },
    });
    const disable = translatePanelAction(
      "plugin_ui_apply",
      { pluginId: "acme.lint", enabled: false },
      built.context,
    );
    expect(disable).toMatchObject({
      kind: "pack",
      command: "plugin_lifecycle_apply",
      args: { id: "acme.lint", from_state: "enabled", action: "disable" },
    });
    // Grant-first plugin: still blocks, honestly.
    const unknown = translatePanelAction(
      "plugin_ui_apply",
      { pluginId: "acme.new", enabled: true },
      built.context,
    );
    expect(unknown).toMatchObject({
      kind: "blocked",
      code: "missing_context",
    });
  });

  it("without session state, dispatch still blocks (no invention)", () => {
    const built = buildPanelDispatchContext({});
    expect(built.hasPackState).toBe(false);
    expect(built.context).toEqual({});
    expect(
      translatePanelAction(
        "pipeline_jobs_apply",
        { action: "retry", jobId: "pack-job-abc" },
        built.context,
      ),
    ).toMatchObject({ kind: "blocked", code: "missing_context" });
  });

  it("project facts fall back to state_json, shell overrides", () => {
    const stateJson = {
      project_name: "fox",
      duration_frames: 180,
      fps: 30,
      pack_state: { jobs: [], plugins: {} },
    };
    expect(
      buildPanelDispatchContext({ sessionState: stateJson }).context.project,
    ).toEqual({ name: "fox", durationFrames: 180, fps: 30 });
    expect(
      buildPanelDispatchContext({
        sessionState: stateJson,
        project: { name: "fox", durationFrames: 90, fps: 30, workers: 2 },
      }).context.project,
    ).toEqual({ name: "fox", durationFrames: 90, fps: 30, workers: 2 });
  });
});
