// Phase D writer 2: panel dispatch translations.
//
// Pure translation logic the integrator drops into App.tsx's
// packDispatch: translatePanelAction(command, args, context)
// returns a pack session command to send through
// bridge.packCommand, a script run for the RMScript bridge, or
// a blocked result with a stable code + reason the UI shows
// verbatim. Blocked is a first-class outcome, never a fake
// mutation. See panelDispatchTable.ts for the mapping laws.

import {
  PANEL_DISPATCH_TABLE,
  PRESET_TO_PLATFORM,
  panelDispatchEntry,
} from "./panelDispatchTable";

export {
  PANEL_DISPATCH_TABLE,
  PRESET_TO_PLATFORM,
  panelDispatchCoverage,
  panelDispatchEntry,
  type PanelDispatchCoverage,
  type PanelDispatchEntry,
  type PanelTranslationStatus,
} from "./panelDispatchTable";

export type PanelActionArgs = Readonly<Record<string, unknown>>;

/** Original pipeline job spec, keyed by pack job id. Field
 *  names are the session command's argument names. */
export interface PipelineJobSpec {
  kind: string;
  start_frame?: number;
  end_frame?: number;
  priority?: string;
  tenant?: string;
  project?: string;
}

/** Real state the integrator supplies so translations never
 *  invent arguments. All fields optional; missing context
 *  blocks the actions that need it. */
export interface PanelDispatchContext {
  pipelineJobs?: Readonly<Record<string, PipelineJobSpec>>;
  /** pluginId -> current lifecycle state
   *  (installed|enabled|disabled|quarantined|revoked|uninstalled). */
  pluginLifecycle?: Readonly<Record<string, string>>;
  project?: {
    name?: string;
    durationFrames?: number;
    fps?: number;
    workers?: number;
  };
  /** Explicit confirmations collected by a real confirmation
   *  UI. Translators never synthesize these from a click. */
  confirmations?: {
    productionDelivery?: boolean;
  };
}

export type PanelBlockedCode =
  | "unknown_panel_command"
  | "invalid_args"
  | "missing_context"
  | "confirmation_required"
  | "no_session_command"
  | "insufficient_args"
  | "already_in_state";

export type PanelTranslation =
  | {
      kind: "pack";
      panelCommand: string;
      command: string;
      args: Record<string, unknown>;
      undoable: boolean;
    }
  | {
      kind: "script";
      panelCommand: string;
      source: string;
      dryRun: boolean;
      undoable: boolean;
    }
  | {
      kind: "blocked";
      panelCommand: string;
      code: PanelBlockedCode;
      reason: string;
      missing: string[];
      panelFix?: string;
    };

const JOB_KINDS = ["render", "export", "preview", "finish", "custom"] as const;
const JOB_PRIORITIES = ["low", "normal", "high", "urgent"] as const;
const PLUGIN_STATES = [
  "installed",
  "enabled",
  "disabled",
  "quarantined",
  "revoked",
  "uninstalled",
] as const;

function blocked(
  panelCommand: string,
  code: PanelBlockedCode,
  reason: string,
  missing: string[] = [],
  panelFix?: string,
): PanelTranslation {
  return { kind: "blocked", panelCommand, code, reason, missing, panelFix };
}

function tableBlocked(
  panelCommand: string,
  variant?: string,
): PanelTranslation {
  const entry = panelDispatchEntry(panelCommand, variant);
  if (!entry) {
    return blocked(
      panelCommand,
      "unknown_panel_command",
      `${panelCommand}: unknown panel command; no translation exists.`,
    );
  }
  return blocked(
    panelCommand,
    "no_session_command",
    `${panelCommand}: no faithful session-command translation wired yet — ${entry.note}`,
    [...entry.requires],
    entry.panelFix,
  );
}

function reqString(
  args: PanelActionArgs,
  key: string,
): string | undefined {
  const value = args[key];
  return typeof value === "string" && value.trim() !== "" ? value : undefined;
}

function isNonNegativeInt(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}

function translatePipeline(
  args: PanelActionArgs,
  context: PanelDispatchContext,
): PanelTranslation {
  const panelCommand = "pipeline_jobs_apply";
  const action = reqString(args, "action");
  const jobId = reqString(args, "jobId");
  if (!action || !jobId) {
    return blocked(
      panelCommand,
      "invalid_args",
      "pipeline_jobs_apply needs a non-empty action and jobId.",
    );
  }
  if (action === "cancel") {
    return {
      kind: "pack",
      panelCommand,
      command: "pipeline_job_cancel_apply",
      args: { job_id: jobId },
      undoable: false,
    };
  }
  if (action !== "retry") {
    return blocked(
      panelCommand,
      "invalid_args",
      `pipeline_jobs_apply action '${action}' is not cancel|retry.`,
    );
  }
  const spec = context.pipelineJobs?.[jobId];
  if (!spec) {
    return blocked(
      panelCommand,
      "missing_context",
      `retry of ${jobId} needs the original job spec; the panel carries only the job id.`,
      [`pipelineJobs[${jobId}]`],
    );
  }
  if (!(JOB_KINDS as readonly string[]).includes(spec.kind)) {
    return blocked(
      panelCommand,
      "invalid_args",
      `job spec kind '${spec.kind}' is not render|export|preview|finish|custom.`,
    );
  }
  if (
    spec.priority !== undefined &&
    !(JOB_PRIORITIES as readonly string[]).includes(spec.priority)
  ) {
    return blocked(
      panelCommand,
      "invalid_args",
      `job spec priority '${spec.priority}' is not low|normal|high|urgent.`,
    );
  }
  for (const key of ["start_frame", "end_frame"] as const) {
    if (spec[key] !== undefined && !isNonNegativeInt(spec[key])) {
      return blocked(
        panelCommand,
        "invalid_args",
        `job spec ${key} must be a non-negative integer frame.`,
      );
    }
  }
  if (
    spec.start_frame !== undefined &&
    spec.end_frame !== undefined &&
    spec.end_frame <= spec.start_frame
  ) {
    return blocked(
      panelCommand,
      "invalid_args",
      "job spec end_frame must be greater than start_frame.",
    );
  }
  const sessionArgs: Record<string, unknown> = { kind: spec.kind };
  if (spec.start_frame !== undefined) sessionArgs.start_frame = spec.start_frame;
  if (spec.end_frame !== undefined) sessionArgs.end_frame = spec.end_frame;
  if (spec.priority !== undefined) sessionArgs.priority = spec.priority;
  if (spec.tenant !== undefined) sessionArgs.tenant = spec.tenant;
  if (spec.project !== undefined) sessionArgs.project = spec.project;
  return {
    kind: "pack",
    panelCommand,
    command: "pipeline_job_apply",
    args: sessionArgs,
    undoable: true,
  };
}

function lifecycleTransition(
  from: string,
  action: string,
): string | undefined {
  if ((from === "installed" || from === "disabled") && action === "enable") {
    return "enabled";
  }
  if (from === "enabled" && action === "disable") return "disabled";
  if (
    (from === "enabled" || from === "disabled" || from === "installed") &&
    action === "quarantine"
  ) {
    return "quarantined";
  }
  if (from === "quarantined" && action === "disable") return "disabled";
  return undefined;
}

function translatePlugin(
  args: PanelActionArgs,
  context: PanelDispatchContext,
): PanelTranslation {
  const panelCommand = "plugin_ui_apply";
  const pluginId = reqString(args, "pluginId");
  if (!pluginId || typeof args.enabled !== "boolean") {
    return blocked(
      panelCommand,
      "invalid_args",
      "plugin_ui_apply needs pluginId and an enabled boolean.",
    );
  }
  if (!/^[a-z0-9]+(?:-[a-z0-9]+)*\.[a-z0-9]+(?:-[a-z0-9]+)*$/.test(pluginId)) {
    return blocked(
      panelCommand,
      "invalid_args",
      `plugin id '${pluginId}' is not publisher-namespaced (publisher.name); the session lifecycle command would refuse it.`,
    );
  }
  const from = context.pluginLifecycle?.[pluginId];
  if (!from) {
    return blocked(
      panelCommand,
      "missing_context",
      `enabling/disabling ${pluginId} needs its current lifecycle state; enabled:boolean cannot distinguish installed/disabled/quarantined/revoked.`,
      [`pluginLifecycle[${pluginId}]`],
    );
  }
  if (!(PLUGIN_STATES as readonly string[]).includes(from)) {
    return blocked(
      panelCommand,
      "invalid_args",
      `plugin lifecycle state '${from}' is not a known state.`,
    );
  }
  const action = args.enabled ? "enable" : "disable";
  const desired = args.enabled ? "enabled" : "disabled";
  if (from === desired) {
    return blocked(
      panelCommand,
      "already_in_state",
      `${pluginId} is already ${desired}; nothing to dispatch.`,
    );
  }
  if (!lifecycleTransition(from, action)) {
    return blocked(
      panelCommand,
      "invalid_args",
      `transition ${from} --${action}--> is not allowed for ${pluginId}.`,
    );
  }
  return {
    kind: "pack",
    panelCommand,
    command: "plugin_lifecycle_apply",
    args: { id: pluginId, from_state: from, action },
    undoable: true,
  };
}

function translateProduction(
  args: PanelActionArgs,
  context: PanelDispatchContext,
): PanelTranslation {
  const panelCommand = "production_delivery_apply";
  const preset = reqString(args, "preset");
  const project = reqString(args, "project");
  if (!preset || !project) {
    return blocked(
      panelCommand,
      "invalid_args",
      "production_delivery_apply needs preset and project.",
    );
  }
  const platform = PRESET_TO_PLATFORM[preset];
  if (!platform) {
    return blocked(
      panelCommand,
      "no_session_command",
      `preset '${preset}' is an encode preset, not a delivery platform; scheduling a delivery for it would fake the export.`,
      [],
      panelDispatchEntry(panelCommand)?.panelFix,
    );
  }
  if (
    context.project?.name !== undefined &&
    context.project.name !== project
  ) {
    return blocked(
      panelCommand,
      "invalid_args",
      `panel project '${project}' does not match the open project '${context.project.name}'.`,
    );
  }
  const durationFrames = context.project?.durationFrames;
  const fps = context.project?.fps;
  const missing: string[] = [];
  if (!isNonNegativeInt(durationFrames) || durationFrames === 0) {
    missing.push("project.durationFrames");
  }
  if (!isNonNegativeInt(fps) || fps === 0 || fps > 240) {
    missing.push("project.fps");
  }
  if (missing.length > 0) {
    return blocked(
      panelCommand,
      "missing_context",
      "delivery scheduling needs the open project's duration and fps; the panel carries only the preset name.",
      missing,
    );
  }
  if (context.confirmations?.productionDelivery !== true) {
    return blocked(
      panelCommand,
      "confirmation_required",
      "final delivery scheduling requires explicit confirmation (confirm_delivery); a panel click is not synthesized into one.",
      ["confirmations.productionDelivery"],
    );
  }
  const sessionArgs: Record<string, unknown> = {
    platform,
    total_frames: durationFrames,
    fps,
    confirm_delivery: true,
  };
  if (context.project?.workers !== undefined) {
    if (!isNonNegativeInt(context.project.workers) || context.project.workers === 0) {
      return blocked(
        panelCommand,
        "invalid_args",
        "project.workers must be a positive integer.",
      );
    }
    sessionArgs.workers = context.project.workers;
  }
  return {
    kind: "pack",
    panelCommand,
    command: "production_delivery_apply",
    args: sessionArgs,
    undoable: false,
  };
}

/** Translate one panel dispatch action. Pure; no IO. */
export function translatePanelAction(
  command: string,
  args: PanelActionArgs = {},
  context: PanelDispatchContext = {},
): PanelTranslation {
  switch (command) {
    case "pipeline_jobs_apply":
      return translatePipeline(args, context);
    case "plugin_ui_apply":
      return translatePlugin(args, context);
    case "production_delivery_apply":
      return translateProduction(args, context);
    case "script_runtime_apply": {
      if (typeof args.source !== "string" || typeof args.dryRun !== "boolean") {
        return blocked(
          command,
          "invalid_args",
          "script_runtime_apply needs source (string) and dryRun (boolean).",
        );
      }
      return {
        kind: "script",
        panelCommand: command,
        source: args.source,
        dryRun: args.dryRun,
        undoable: !args.dryRun,
      };
    }
    default: {
      const variant =
        typeof args.action === "string" ? args.action : undefined;
      return tableBlocked(command, variant);
    }
  }
}

const BLOCKED_BN: Readonly<Record<PanelBlockedCode, string>> = {
  unknown_panel_command: "অজানা প্যানেল কমান্ড; কোনো অনুবাদ নেই।",
  invalid_args: "প্যানেলের আর্গুমেন্ট সঠিক নয়।",
  missing_context: "প্রয়োজনীয় প্রকৃত অবস্থা পাওয়া যায়নি; কিছুই অনুমান করা হয়নি।",
  confirmation_required: "স্পষ্ট নিশ্চিতকরণ প্রয়োজন।",
  no_session_command:
    "এই কাজের জন্য বিশ্বস্ত সেশন-কমান্ড অনুবাদ এখনো নেই; প্যানেলটি শুধু-পড়া থাকবে।",
  insufficient_args: "প্যানেলের তথ্য এই কাজের জন্য যথেষ্ট নয়।",
  already_in_state: "ইতিমধ্যে কাঙ্ক্ষিত অবস্থায় আছে।",
};

/** Status-line text for a translation (EN/Bangla chrome; the
 *  detailed reason stays available on the blocked result). */
export function describePanelTranslation(
  translation: PanelTranslation,
  lang: "en" | "bn" = "en",
): string {
  if (translation.kind === "pack") {
    return lang === "bn"
      ? `${translation.command} পাঠানো হয়েছে।`
      : `${translation.command} dispatched.`;
  }
  if (translation.kind === "script") {
    if (lang === "bn") {
      return translation.dryRun
        ? "RMScript ড্রাই-রান চলছে।"
        : "RMScript চলছে।";
    }
    return translation.dryRun ? "RMScript dry-run." : "RMScript run.";
  }
  return lang === "bn" ? BLOCKED_BN[translation.code] : translation.reason;
}

/** Every panel command the table knows, for coverage checks
 *  against PANEL_REGISTRY applyCommands. */
export function knownPanelCommands(): string[] {
  return [...new Set(PANEL_DISPATCH_TABLE.map((entry) => entry.panelCommand))];
}
