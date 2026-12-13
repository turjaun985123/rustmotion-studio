// Phase D writer 2: panel dispatch translation table.
//
// Phase C mounted the 12 pack panels with floor command names
// (`<slug>_apply`) and wired only two faithful translations in
// App.tsx (pipeline cancel, RMScript run/dry-run); every other
// action reported honestly instead of faking a mutation. This
// table is the complete, auditable mapping from every panel
// dispatch action to its session command — or the precise
// reason no faithful translation exists today.
//
// Faithfulness laws (same as Phase C, now enforced by tests):
// - Never invent required arguments. Missing real state must
//   come from the integrator-supplied context (job spec,
//   plugin lifecycle, project frames/fps) or the action blocks.
// - Never synthesize confirm arguments. A panel click is not
//   the session layer's explicit confirmation; confirmations
//   arrive through context after a real confirmation UI.
// - Never translate to a different operation that merely
//   sounds similar (web export != set web quality, perf tier
//   != perf profile, macro approval != task-plan adoption).
// - Counts are not content: nodeCount/boneCount cannot rebuild
//   a render graph or a pose, so those actions block until the
//   panels dispatch the actual graph/pose payload.

export type PanelTranslationStatus = "faithful" | "context" | "blocked";

export interface PanelDispatchEntry {
  /** Panel id from PANEL_REGISTRY (panelShared.tsx). */
  panel: string;
  /** Floor command the panel dispatches. */
  panelCommand: string;
  /** Action discriminator when one command carries several. */
  variant?: string;
  status: PanelTranslationStatus;
  /** Real session command, when one faithfully exists. */
  sessionCommand?: string;
  /** Context the integrator must supply for `context` rows. */
  requires: readonly string[];
  /** Why this row is faithful, or why it blocks. */
  note: string;
  /** Panel/session change that would unblock a blocked row. */
  panelFix?: string;
}

export const PANEL_DISPATCH_TABLE: readonly PanelDispatchEntry[] = [
  {
    panel: "agent",
    panelCommand: "agent_studio_apply",
    status: "blocked",
    requires: [],
    note: "Panel approves a macro by id; session has agent_plan_apply (needs a goal) and agent_skill_apply (needs task+skill). A macro id is neither.",
    panelFix:
      "Dispatch the plan goal/scenes (agent_plan_apply) or the macro steps as a typed command; do not rename macro approval to plan adoption.",
  },
  {
    panel: "pipeline",
    panelCommand: "pipeline_jobs_apply",
    variant: "cancel",
    status: "faithful",
    sessionCommand: "pipeline_job_cancel_apply",
    requires: [],
    note: "jobId is the pack job id (pack-job-<dedupe_key>); actuator refuses unknown jobs instead of recording a cancel for any id.",
  },
  {
    panel: "pipeline",
    panelCommand: "pipeline_jobs_apply",
    variant: "retry",
    status: "context",
    sessionCommand: "pipeline_job_apply",
    requires: ["pipelineJobs[jobId] job spec"],
    note: "Retry re-enqueues the original job spec; the actuator requeues a cancelled job with the same dedupe key. The panel only carries jobId, so the spec comes from integrator context.",
  },
  {
    panel: "perf",
    panelCommand: "performance_budget_apply",
    status: "blocked",
    requires: [],
    note: "Panel tier is full|half|quarter (frame-budget suggestion); perf_profile_apply takes a named device profile (laptop|workstation|ci|mobile|web). A tier is not a profile.",
    panelFix:
      "Dispatch a named profile, or add a session command that sets a quality tier and actuates it in the renderer.",
  },
  {
    panel: "security",
    panelCommand: "security_capability_apply",
    status: "blocked",
    requires: [],
    note: "Telemetry opt-in has no session command; security_grant_apply grants a capability+path prefix, which is a different operation.",
    panelFix:
      "Add a telemetry-consent session command with persisted consent state; never map opt-in onto a capability grant.",
  },
  {
    panel: "plugin",
    panelCommand: "plugin_ui_apply",
    status: "context",
    sessionCommand: "plugin_lifecycle_apply",
    requires: ["pluginLifecycle[pluginId] current state"],
    note: "Enable/disable is a lifecycle transition; the panel knows only enabled:boolean, and disabled could be installed/disabled/quarantined/revoked, so the real from_state comes from context and the transition table is re-checked.",
  },
  {
    panel: "trust",
    panelCommand: "trust_privacy_apply",
    status: "blocked",
    requires: [],
    note: "Local-only retention has no session command; trust_license_decision_apply records an asset license decision, a different operation.",
    panelFix:
      "Add a retention/consent session command with persisted state before wiring this button.",
  },
  {
    panel: "proof",
    panelCommand: "proof_gates_apply",
    status: "blocked",
    requires: [],
    note: "Proof panel has no dispatch affordance (read-only gates); proof_claim_apply needs a claim plus evidence kinds the panel does not collect.",
    panelFix:
      "Add a claim form collecting claim_kind/claim/evidence, then dispatch proof_claim_apply.",
  },
  {
    panel: "production",
    panelCommand: "production_delivery_apply",
    status: "context",
    sessionCommand: "production_delivery_apply",
    requires: [
      "project.durationFrames",
      "project.fps",
      "confirmations.productionDelivery",
    ],
    note: "Same command name, different args: panel sends preset+project, session needs platform+total_frames+fps+confirm_delivery. Only social presets map to a delivery platform; export presets (final/archival/...) are encodes, not delivery schedules.",
  },
  {
    panel: "script",
    panelCommand: "script_runtime_apply",
    status: "faithful",
    sessionCommand: "run_script (bridge)",
    requires: [],
    note: "Source + dryRun map directly onto the existing RMScript bridge; not a pack command, so it stays a script translation.",
  },
  {
    panel: "render",
    panelCommand: "render_graph_apply",
    status: "blocked",
    requires: [],
    note: "Panel dispatches node/edge counts only; no session command applies a render graph, and counts cannot rebuild one.",
    panelFix:
      "Dispatch the graph nodes/edges payload and add a session command + actuator that stores/applies it.",
  },
  {
    panel: "rig",
    panelCommand: "rig_editor_apply",
    status: "blocked",
    requires: [],
    note: "Panel dispatches boneCount only; rig_pack_facial_apply needs a character plus channel values. A count is not a pose.",
    panelFix:
      "Dispatch character + facial channel values (rig_pack_facial_apply) or a pose payload with its own command.",
  },
  {
    panel: "web",
    panelCommand: "web_runtime_apply",
    status: "blocked",
    requires: [],
    note: "Panel exports a web bundle for a runtime tier (webgpu|webgl2|canvas2d); web_pack_quality_apply sets a player quality tier for a bundle. Export is not a quality setting.",
    panelFix:
      "Wire export to the real web export host command; use web_pack_quality_apply only from a quality control.",
  },
];

/** Social delivery presets (finishing.ts) that name a real
 *  delivery platform (rm-encoding social renditions). Every
 *  other preset is an encode preset with no platform. */
export const PRESET_TO_PLATFORM: Readonly<Record<string, string>> = {
  "youtube-1080p": "youtube",
  "youtube-4k": "youtube",
  "shorts-9x16": "youtube-shorts",
  "reels-9x16": "reels",
  "tiktok-9x16": "tiktok",
  "square-1x1": "square",
};

export interface PanelDispatchCoverage {
  total: number;
  faithful: number;
  context: number;
  blocked: number;
}

export function panelDispatchCoverage(): PanelDispatchCoverage {
  const coverage: PanelDispatchCoverage = {
    total: PANEL_DISPATCH_TABLE.length,
    faithful: 0,
    context: 0,
    blocked: 0,
  };
  for (const entry of PANEL_DISPATCH_TABLE) {
    coverage[entry.status] += 1;
  }
  return coverage;
}

export function panelDispatchEntry(
  panelCommand: string,
  variant?: string,
): PanelDispatchEntry | undefined {
  return PANEL_DISPATCH_TABLE.find(
    (entry) =>
      entry.panelCommand === panelCommand &&
      (entry.variant === undefined || entry.variant === variant),
  );
}
