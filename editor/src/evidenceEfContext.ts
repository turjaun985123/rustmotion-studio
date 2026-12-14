// Phase E writer 3: panel context sources.
//
// panelDispatch.translatePanelAction needs real state it must
// never invent: pipelineJobs (original job spec per job id,
// for retry) and pluginLifecycle (current state per plugin
// id, for enable/disable). App.tsx today supplies only
// project name/duration/fps, so retry and plugin toggles
// block with missing_context.
//
// The real source already exists in session state shape:
// rm-session PackState serializes as
//   { jobs: PackJobState[], plugins: {id: PluginState}, ... }
// and reaches the editor two ways:
//   1. pack_command outcome: `pack_state` is attached after a
//      mutating apply actuates (inspect/dry-run omit it);
//   2. session state_json: `pack_state` plus project_name /
//      fps / duration_frames at the top level.
// This module extracts PanelDispatchContext from either
// shape (or a bare PackState), defensively: malformed
// entries are rejected with reasons, never repaired by
// guessing. In particular a plugin whose lifecycle is null
// (grant-first record) or known only via PluginInfo.enabled
// boolean contributes NO lifecycle entry — enabled cannot
// distinguish installed/disabled/quarantined/revoked, so
// dispatch keeps blocking honestly until session state
// names the state. Pure logic; integrator caches the last
// pack_state outcome and feeds buildPanelDispatchContext.

import type {
  PanelDispatchContext,
  PipelineJobSpec,
} from "./panelDispatch";

export const JOB_KINDS = [
  "render",
  "export",
  "preview",
  "finish",
  "custom",
] as const;
export const JOB_PRIORITIES = ["low", "normal", "high", "urgent"] as const;
export const PLUGIN_LIFECYCLE_STATES = [
  "installed",
  "enabled",
  "disabled",
  "quarantined",
  "revoked",
  "uninstalled",
] as const;
/** PackJobState.status in rm-session today. Note: no
 *  "failed" — a worker host reporting failure is what makes
 *  panel retry reachable; until then specs extracted here
 *  serve cancel/retry translation but retry of a queued or
 *  cancelled job is the host's call, not invented here. */
export const PACK_JOB_STATUSES = [
  "queued",
  "leased",
  "completed",
  "cancelled",
] as const;

/** Job status label from either pack-state shape: legacy
 * `"status": "queued"` or adopted (Phase H)
 * `"status": {"state": "leased", ...}`. */
function jobStatusLabel(raw: Record<string, unknown>): string | undefined {
  const status = raw.status;
  if (typeof status === "string" && status.trim() !== "")
    return status.trim();
  if (isRecord(status) && typeof status.state === "string")
    return status.state;
  return undefined;
}

export interface RejectedEntry {
  id: string;
  reason: string;
}

export interface JobSpecExtraction {
  specs: Record<string, PipelineJobSpec>;
  /** jobId -> PackJobState.status, for panel display. */
  statuses: Record<string, string>;
  rejected: RejectedEntry[];
}

export interface PluginLifecycleExtraction {
  lifecycle: Record<string, string>;
  /** Ids present in state with lifecycle === null
   *  (grant-first); dispatch must keep blocking for these. */
  unknownState: string[];
  rejected: RejectedEntry[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isNonNegativeInt(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}

function optString(
  record: Record<string, unknown>,
  key: string,
): string | undefined {
  const value = record[key];
  return typeof value === "string" && value.trim() !== ""
    ? value.trim()
    : undefined;
}

/** Locate the PackState object inside a pack_command
 *  outcome, a state_json value, or a bare PackState.
 *  Returns undefined when no recognizable shape is present
 *  (e.g. an inspect/dry-run outcome without pack_state). */
export function packStateFrom(
  input: unknown,
): Record<string, unknown> | undefined {
  if (!isRecord(input)) return undefined;
  if (isRecord(input.pack_state)) return input.pack_state;
  if (Array.isArray(input.jobs) || isRecord(input.plugins)) return input;
  return undefined;
}

/** Extract retry job specs from PackState.jobs. The spec
 *  fields are exactly the pipeline_job_apply argument names
 *  panelDispatch replays; dedupe_key/priority_points/status
 *  are session bookkeeping and are not replayed. */
export function pipelineJobSpecsFromPackState(
  input: unknown,
): JobSpecExtraction {
  const out: JobSpecExtraction = { specs: {}, statuses: {}, rejected: [] };
  const state = packStateFrom(input);
  if (!state) return out;
  if (!Array.isArray(state.jobs)) {
    if (state.jobs !== undefined) {
      out.rejected.push({ id: "jobs", reason: "jobs is not an array" });
    }
    return out;
  }
  for (const raw of state.jobs) {
    if (!isRecord(raw)) {
      out.rejected.push({ id: "?", reason: "job entry is not an object" });
      continue;
    }
    const jobId = optString(raw, "job_id");
    if (!jobId) {
      out.rejected.push({ id: "?", reason: "job entry has no job_id" });
      continue;
    }
    if (jobId in out.specs) {
      out.rejected.push({ id: jobId, reason: "duplicate job_id in state" });
      continue;
    }
    const kind = optString(raw, "kind");
    if (!kind || !(JOB_KINDS as readonly string[]).includes(kind)) {
      out.rejected.push({
        id: jobId,
        reason: `kind '${String(raw.kind)}' is not render|export|preview|finish|custom`,
      });
      continue;
    }
    const status = jobStatusLabel(raw);
    if (!status || !(PACK_JOB_STATUSES as readonly string[]).includes(status)) {
      out.rejected.push({
        id: jobId,
        reason: `status '${JSON.stringify(raw.status)}' is not queued|leased|completed|cancelled`,
      });
      continue;
    }
    if (!isNonNegativeInt(raw.start_frame)) {
      out.rejected.push({
        id: jobId,
        reason: "start_frame is not a non-negative integer",
      });
      continue;
    }
    const end = raw.end_frame;
    if (end !== null && end !== undefined) {
      if (!isNonNegativeInt(end) || end <= raw.start_frame) {
        out.rejected.push({
          id: jobId,
          reason: "end_frame must be a frame greater than start_frame",
        });
        continue;
      }
    }
    const priority = optString(raw, "priority");
    if (
      priority !== undefined &&
      !(JOB_PRIORITIES as readonly string[]).includes(priority)
    ) {
      out.rejected.push({
        id: jobId,
        reason: `priority '${priority}' is not low|normal|high|urgent`,
      });
      continue;
    }
    const spec: PipelineJobSpec = { kind, start_frame: raw.start_frame };
    if (isNonNegativeInt(end)) spec.end_frame = end;
    if (priority !== undefined) spec.priority = priority;
    const tenant = optString(raw, "tenant");
    if (tenant !== undefined) spec.tenant = tenant;
    const project = optString(raw, "project");
    if (project !== undefined) spec.project = project;
    out.specs[jobId] = spec;
    out.statuses[jobId] = status;
  }
  return out;
}

/** Extract plugin lifecycle states from PackState.plugins
 *  ({id: {lifecycle: string|null, grants: [...]}}). */
export function pluginLifecycleFromPackState(
  input: unknown,
): PluginLifecycleExtraction {
  const out: PluginLifecycleExtraction = {
    lifecycle: {},
    unknownState: [],
    rejected: [],
  };
  const state = packStateFrom(input);
  if (!state) return out;
  if (!isRecord(state.plugins)) {
    if (state.plugins !== undefined) {
      out.rejected.push({
        id: "plugins",
        reason: "plugins is not an object map",
      });
    }
    return out;
  }
  for (const [id, raw] of Object.entries(state.plugins)) {
    if (!isRecord(raw)) {
      out.rejected.push({ id, reason: "plugin entry is not an object" });
      continue;
    }
    const lifecycle = raw.lifecycle;
    if (lifecycle === null || lifecycle === undefined) {
      // Grant-first record: no transition actuated yet. Do
      // not invent "installed"; dispatch blocks honestly.
      out.unknownState.push(id);
      continue;
    }
    if (
      typeof lifecycle !== "string" ||
      !(PLUGIN_LIFECYCLE_STATES as readonly string[]).includes(lifecycle)
    ) {
      out.rejected.push({
        id,
        reason: `lifecycle '${String(lifecycle)}' is not a known state`,
      });
      continue;
    }
    out.lifecycle[id] = lifecycle;
  }
  out.unknownState.sort();
  return out;
}

/** PluginInfo (bridge plugins_list) carries only an enabled
 *  boolean. It is NOT a lifecycle source: this returns no
 *  states and names every id as unknown, so callers cannot
 *  accidentally treat enabled as the full state. */
export function pluginLifecycleFromPluginInfo(
  plugins: readonly { id: string; enabled: boolean }[],
): PluginLifecycleExtraction {
  return {
    lifecycle: {},
    unknownState: plugins.map((p) => p.id).sort(),
    rejected: [],
  };
}

export interface PanelContextSources {
  /** Last pack_command outcome, state_json, or bare
   *  PackState the shell cached; undefined before the first
   *  mutating apply / state fetch. */
  sessionState?: unknown;
  /** Project facts the shell owns directly; overrides any
   *  project fields read from state_json. */
  project?: PanelDispatchContext["project"];
  confirmations?: PanelDispatchContext["confirmations"];
}

export interface BuiltPanelContext {
  context: PanelDispatchContext;
  jobs: JobSpecExtraction;
  plugins: PluginLifecycleExtraction;
  /** True when a PackState shape was found in sessionState. */
  hasPackState: boolean;
}

/** Build the full PanelDispatchContext from real sources.
 *  Project name/fps/duration fall back to state_json fields
 *  (project_name/fps/duration_frames) when the shell does
 *  not supply them. Nothing is synthesized: absent sources
 *  leave fields absent and dispatch blocks with reasons. */
export function buildPanelDispatchContext(
  sources: PanelContextSources = {},
): BuiltPanelContext {
  const jobs = pipelineJobSpecsFromPackState(sources.sessionState);
  const plugins = pluginLifecycleFromPackState(sources.sessionState);
  const context: PanelDispatchContext = {};
  if (Object.keys(jobs.specs).length > 0) context.pipelineJobs = jobs.specs;
  if (Object.keys(plugins.lifecycle).length > 0) {
    context.pluginLifecycle = plugins.lifecycle;
  }
  const project: NonNullable<PanelDispatchContext["project"]> = {};
  if (isRecord(sources.sessionState)) {
    const name = optString(sources.sessionState, "project_name");
    if (name !== undefined) project.name = name;
    if (isNonNegativeInt(sources.sessionState.duration_frames)) {
      project.durationFrames = sources.sessionState.duration_frames;
    }
    if (isNonNegativeInt(sources.sessionState.fps)) {
      project.fps = sources.sessionState.fps;
    }
  }
  Object.assign(project, sources.project ?? {});
  if (Object.keys(project).length > 0) context.project = project;
  if (sources.confirmations !== undefined) {
    context.confirmations = sources.confirmations;
  }
  return {
    context,
    jobs,
    plugins,
    hasPackState: packStateFrom(sources.sessionState) !== undefined,
  };
}
