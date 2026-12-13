//! Phase D writer 2: effect-plan actuators — shared state and
//! the plan/commit/undo machinery.
//!
//! Phase C pack applies (`cmdpack_*`) validate a payload and
//! return a deterministic effect plan; `SessionManager::
//! cmd_cmdpack` records applied plans verbatim in
//! `Session::pack_records` and nothing executes them. This
//! module (with the `actuator_*` pack modules) is the execution
//! layer the Phase C ledger left remaining: a recorded plan is
//! executed against real session/project state, per pack.
//!
//! Contract:
//! - Pure logic. No I/O, no clock, no transport. Executing a
//!   plan produces (a) typed project [`Edit`]s for the effects
//!   that are project edits (render look today), and (b) typed
//!   mutations of [`PackState`], the session-side state the
//!   integrator owns next to `pack_records`. Hosts that do I/O
//!   (pipeline worker, delivery encoder, plugin sandbox,
//!   renderer facial consumption) consume `PackState`; an
//!   actuated plan is never presented as executed I/O.
//! - Two-phase, so a failed project edit cannot leave session
//!   state claiming success: [`plan_actuation`] validates and
//!   computes the next state without mutating anything; the
//!   integrator applies `plan.edits` through the editor bridge
//!   (one undo step via `apply_batch` when non-empty), and only
//!   then [`commit_actuation`] swaps the state in. Undo mirrors
//!   this: [`plan_undo`] exposes the inverse edit first,
//!   [`commit_undo`] mutates session state after it applies.
//! - All-or-nothing per record: every effect is validated
//!   against a cloned state; any invalid or blocked effect
//!   aborts the record with a structured error and no mutation.
//! - Idempotent replay: a record whose `command:plan_digest`
//!   was already actuated (journal replay, double dispatch)
//!   plans as a duplicate no-op with no edits. Undo removes the
//!   digest, so an undone plan can be applied again.
//! - Defense in depth: records are re-validated here even
//!   though handlers validated before planning — command/op
//!   pairing, pack name, `plan_digest` integrity over the
//!   effects, strict per-op field sets, enum/range checks, and
//!   state preconditions (unknown job, stale plugin
//!   `from_state`, missing character, unrepresentable tone
//!   mapper) all refuse instead of guessing.
//!
//! Integrator wiring (not done here; new files only): declare
//! the `actuator_*` modules in `lib.rs`, add `pack_state:
//! PackState` to `Session`, and in `cmd_cmdpack` plan/apply/
//! commit instead of only pushing to `pack_records` (keep the
//! record push for audit/state_json, add `pack_state` to
//! `state_json`, surface `outcomes`/`duplicate` in the reply).

use std::collections::{BTreeMap, BTreeSet};

use rm_core::{LookSettings, Project};
use rm_editor_bridge::Edit;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::cmdpack_common::plan_digest;
use crate::{
    actuator_agent, actuator_grants, actuator_pipeline, actuator_production, actuator_project,
};
use crate::{SessionResult, StructuredError};

// ----------------------------------------------------------------
// Typed session-side state (the state pack applies mutate)
// ----------------------------------------------------------------

/// One adopted agent task plan (`create_task_plan`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskPlanState {
    /// `plan-<plan_digest>` of the adopting record; stable for
    /// `assign_skill` addressing across replay.
    pub plan_id: String,
    pub goal: String,
    pub tasks: Vec<TaskState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskState {
    pub id: String,
    pub title: String,
    pub depends_on: Vec<String>,
    pub estimated_cost_units: u64,
    pub skill_id: Option<String>,
}

/// Lifecycle of a pack pipeline job in session state. A worker
/// host (Phase D execution hosts) drives Queued jobs; nothing
/// here claims a job ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackJobStatus {
    Queued,
    Cancelled,
}

/// One enqueued pipeline job (`enqueue_job` / `cancel_job`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackJobState {
    /// `pack-job-<dedupe_key>`; distinct from session render
    /// jobs (`job-<n>` in `lib.rs`) so the two queues never
    /// alias. This is the id a cancel must name.
    pub job_id: String,
    pub dedupe_key: String,
    pub kind: String,
    pub start_frame: u64,
    pub end_frame: Option<u64>,
    pub priority: String,
    pub priority_points: u64,
    pub tenant: String,
    pub project: Option<String>,
    pub status: PackJobStatus,
    /// Set by cancel: leases a worker host holds must be
    /// revoked; verified artifacts must be preserved. Recorded
    /// as obligations for the host, not as done I/O.
    pub revoke_leases: bool,
    pub preserve_verified_artifacts: bool,
}

/// One scheduled delivery (`schedule_delivery`): the chunk plan
/// is materialized so an encoder host can execute it chunk by
/// chunk. Status stays `scheduled` until a host reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryState {
    pub delivery_id: String,
    pub platform: String,
    pub total_frames: u64,
    pub fps: u64,
    pub chunk_frames: u64,
    pub chunks: Vec<DeliveryChunk>,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryChunk {
    pub index: u32,
    pub start_frame: u64,
    pub frame_count: u64,
}

/// Plugin lifecycle + granted capabilities, keyed by plugin id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginState {
    /// `None` until a lifecycle transition is actuated; a
    /// grant-first record does not invent a lifecycle state.
    pub lifecycle: Option<String>,
    pub grants: BTreeSet<String>,
}

/// A scoped capability grant (`grant_capability`). The effect
/// itself says `applied_by: integrator_or_server_config`, so
/// actuation records the grant as pending enforcement; the
/// server-config host flips enforcement, never this layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecurityGrantState {
    pub capability: String,
    pub path_prefix: String,
    pub enforcement: String,
}

/// Sandbox capabilities granted to one script package.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptGrantState {
    pub capabilities: BTreeSet<String>,
    pub write_capable: bool,
}

/// A recorded redistribution decision for one asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LicenseDecisionState {
    pub spdx_id: String,
    pub class: String,
}

/// A recorded proof claim with its evidence kinds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProofClaimState {
    pub claim_kind: String,
    pub claim: String,
    pub evidence: Vec<String>,
}

/// Editor workspace layout visibility.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorLayoutState {
    pub layout_name: Option<String>,
    pub visible_panels: Vec<String>,
    pub hidden_panels: Vec<String>,
}

/// Selected perf profile (budget data selection, not a
/// measurement; `measured` stays false in the handler report).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerfProfileState {
    pub profile: String,
    pub tier: String,
}

/// All session-side state pack effect plans execute against.
/// The integrator owns one per session; project edits go
/// through the editor bridge instead of living here.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PackState {
    pub task_plans: Vec<TaskPlanState>,
    pub jobs: Vec<PackJobState>,
    pub deliveries: Vec<DeliveryState>,
    pub plugins: BTreeMap<String, PluginState>,
    pub security_grants: Vec<SecurityGrantState>,
    pub script_grants: BTreeMap<String, ScriptGrantState>,
    pub license_decisions: BTreeMap<String, LicenseDecisionState>,
    pub proof_claims: Vec<ProofClaimState>,
    pub editor_layout: Option<EditorLayoutState>,
    pub perf_profile: Option<PerfProfileState>,
    pub web_quality: BTreeMap<String, String>,
    /// Facial pose per character id: channel -> clamped value.
    /// The project model has no authored pose field (acting
    /// profiles carry channel definitions and presets), so the
    /// pose is session state a renderer host consumes; the
    /// character is validated against the open project.
    pub facial_poses: BTreeMap<String, BTreeMap<String, f32>>,
    /// `command:plan_digest` of every actuated record.
    pub applied_digests: BTreeSet<String>,
    pub undo_stack: Vec<UndoEntry>,
}

impl PackState {
    /// JSON view for `state_json` / MCP consumers.
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

// ----------------------------------------------------------------
// Undo data
// ----------------------------------------------------------------

/// Inverse of one actuated record, captured before mutation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UndoEntry {
    pub command: String,
    pub plan_digest: String,
    pub label: String,
    pub inverses: Vec<Inverse>,
}

/// One inverse state mutation. `RestoreLook` carries the prior
/// project look; undoing it yields a typed [`Edit`] instead of
/// a session-state change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Inverse {
    RemoveTaskPlan {
        plan_id: String,
    },
    RestoreSkill {
        plan_id: String,
        task_id: String,
        prior: Option<String>,
    },
    RemoveJob {
        job_id: String,
    },
    RestoreJob {
        job: Box<PackJobState>,
    },
    RemoveDelivery {
        delivery_id: String,
    },
    RestorePlugin {
        id: String,
        prior: Option<PluginState>,
    },
    RemoveSecurityGrant {
        capability: String,
        path_prefix: String,
    },
    RestoreScriptGrant {
        package: String,
        prior: Option<ScriptGrantState>,
    },
    RestoreLicenseDecision {
        asset: String,
        prior: Option<LicenseDecisionState>,
    },
    RemoveProofClaim {
        claim: ProofClaimState,
    },
    RestoreEditorLayout {
        prior: Option<EditorLayoutState>,
    },
    RestorePerfProfile {
        prior: Option<PerfProfileState>,
    },
    RestoreWebQuality {
        bundle_id: String,
        prior: Option<String>,
    },
    RestoreFacialPose {
        character: String,
        prior: Option<BTreeMap<String, f32>>,
    },
    RestoreLook {
        /// Scene index for multi-scene projects; `None` is the
        /// single-scene top-level look.
        scene: Option<usize>,
        prior: Box<LookSettings>,
    },
}

/// What undoing the top entry requires: apply `edits` through
/// the editor bridge first (if any), then `commit_undo`.
#[derive(Debug, Clone)]
pub struct UndoPlan {
    pub command: String,
    pub plan_digest: String,
    pub label: String,
    pub edits: Vec<Edit>,
}

// ----------------------------------------------------------------
// Actuation plan / outcomes
// ----------------------------------------------------------------

/// Per-effect execution outcome, in effect order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EffectOutcome {
    pub op: String,
    /// `applied`, `noop` (already in the desired state), or
    /// `duplicate` (whole record already actuated).
    pub status: String,
    pub detail: Value,
}

/// A validated actuation ready to commit. `next_state` is the
/// full post-actuation session state; `edits` must be applied
/// to the project before committing (see module docs).
#[derive(Debug, Clone)]
pub struct ActuationPlan {
    pub command: String,
    pub pack: String,
    pub plan_digest: String,
    pub duplicate: bool,
    pub edits: Vec<Edit>,
    pub outcomes: Vec<EffectOutcome>,
    pub next_state: PackState,
}

impl ActuationPlan {
    /// Reply fragment for the dispatch arm.
    pub fn to_json(&self) -> Value {
        json!({
            "actuated": !self.duplicate,
            "duplicate": self.duplicate,
            "edit_count": self.edits.len(),
            "outcomes": self.outcomes,
        })
    }
}

/// One pack module's actuation of a single effect against the
/// working state clone.
pub struct EffectActuation {
    pub outcome: EffectOutcome,
    pub inverses: Vec<Inverse>,
    pub edits: Vec<Edit>,
}

impl EffectActuation {
    pub fn applied(op: &str, detail: Value, inverse: Inverse) -> Self {
        EffectActuation {
            outcome: EffectOutcome {
                op: op.to_string(),
                status: "applied".to_string(),
                detail,
            },
            inverses: vec![inverse],
            edits: Vec::new(),
        }
    }

    pub fn noop(op: &str, detail: Value, inverse: Inverse) -> Self {
        EffectActuation {
            outcome: EffectOutcome {
                op: op.to_string(),
                status: "noop".to_string(),
                detail,
            },
            inverses: vec![inverse],
            edits: Vec::new(),
        }
    }

    pub fn with_edit(mut self, edit: Edit) -> Self {
        self.edits.push(edit);
        self
    }

    pub fn with_edits(mut self, edits: Vec<Edit>, inverses: Vec<Inverse>) -> Self {
        self.edits = edits;
        self.inverses = inverses;
        self
    }
}

// ----------------------------------------------------------------
// Command/op ownership table
// ----------------------------------------------------------------

/// (command, pack, effect op) for every mutating pack command.
/// One apply command produces exactly one effect op today; the
/// table is the pairing law actuation enforces, and its length
/// is the actuator coverage count (16).
pub const ACTUATOR_TABLE: &[(&str, &str, &str)] = &[
    ("agent_plan_apply", "agent", "create_task_plan"),
    ("agent_skill_apply", "agent", "assign_skill"),
    ("pipeline_job_apply", "pipeline", "enqueue_job"),
    ("pipeline_job_cancel_apply", "pipeline", "cancel_job"),
    ("perf_profile_apply", "perf", "set_perf_profile"),
    ("security_grant_apply", "security", "grant_capability"),
    ("plugin_lifecycle_apply", "plugin", "plugin_lifecycle"),
    ("plugin_grant_apply", "plugin", "grant_plugin_capabilities"),
    (
        "trust_license_decision_apply",
        "trust",
        "record_license_decision",
    ),
    ("proof_claim_apply", "proof", "record_proof_claim"),
    (
        "production_delivery_apply",
        "production",
        "schedule_delivery",
    ),
    (
        "script_pack_sandbox_apply",
        "script",
        "grant_script_capabilities",
    ),
    (
        "render_pack_settings_apply",
        "render",
        "set_render_pack_settings",
    ),
    ("rig_pack_facial_apply", "rig", "set_facial_pose"),
    ("web_pack_quality_apply", "web", "set_web_quality"),
    ("editor_pack_layout_apply", "editor", "set_editor_layout"),
];

/// Ops whose actuation needs the open project (validation or a
/// typed edit). Without a project these block, never guess.
pub fn op_needs_project(op: &str) -> bool {
    matches!(op, "set_render_pack_settings" | "set_facial_pose")
}

// ----------------------------------------------------------------
// Record parsing + plan/commit/undo
// ----------------------------------------------------------------

struct Record {
    command: String,
    pack: String,
    plan_digest: String,
    effects: Vec<Value>,
}

fn parse_record(record: &Value) -> SessionResult<Record> {
    let obj = record
        .as_object()
        .ok_or_else(|| blocked("pack record must be a JSON object"))?;
    let command = req_str(obj, "command")?.to_string();
    let pack = req_str(obj, "pack")?.to_string();
    let digest = req_str(obj, "plan_digest")?.to_string();
    let effects = obj
        .get("effects")
        .and_then(Value::as_array)
        .filter(|e| !e.is_empty())
        .cloned()
        .ok_or_else(|| blocked("pack record effects must be a non-empty array"))?;
    let (_, table_pack, _) = ACTUATOR_TABLE
        .iter()
        .find(|(name, _, _)| *name == command)
        .ok_or_else(|| {
            blocked(format!(
                "no actuator for command '{command}' (inspect/dry-run records never actuate)"
            ))
        })?;
    if pack != *table_pack {
        return Err(blocked(format!(
            "record pack '{pack}' does not own command '{command}' (expected '{table_pack}')"
        )));
    }
    if plan_digest(&effects) != digest {
        return Err(blocked(
            "plan_digest does not match effects; record is corrupt or tampered",
        ));
    }
    Ok(Record {
        command,
        pack,
        plan_digest: digest,
        effects,
    })
}

/// Validate a recorded pack plan against current state and
/// compute its actuation. Mutates nothing.
pub fn plan_actuation(
    state: &PackState,
    record: &Value,
    project: Option<&Project>,
) -> SessionResult<ActuationPlan> {
    let record = parse_record(record)?;
    let key = format!("{}:{}", record.command, record.plan_digest);
    // Pipeline retry/cancel are state-dependent: re-dispatching
    // the identical enqueue plan after a cancel is a retry,
    // not a replay duplicate, and re-dispatching a cancel after
    // a requeue must cancel again. The digest alone cannot
    // tell replay from re-intent; current job status can.
    let state_dependent_reapply = match record.command.as_str() {
        "pipeline_job_apply" => record.effects.iter().any(|e| {
            e.get("dedupe_key")
                .and_then(Value::as_str)
                .is_some_and(|dedupe| {
                    state
                        .jobs
                        .iter()
                        .any(|j| j.dedupe_key == dedupe && j.status == PackJobStatus::Cancelled)
                })
        }),
        "pipeline_job_cancel_apply" => record.effects.iter().any(|e| {
            e.get("job_id").and_then(Value::as_str).is_some_and(|id| {
                state
                    .jobs
                    .iter()
                    .any(|j| j.job_id == id && j.status == PackJobStatus::Queued)
            })
        }),
        _ => false,
    };
    if state.applied_digests.contains(&key) && !state_dependent_reapply {
        return Ok(ActuationPlan {
            command: record.command,
            pack: record.pack,
            plan_digest: record.plan_digest,
            duplicate: true,
            edits: Vec::new(),
            outcomes: record
                .effects
                .iter()
                .map(|e| EffectOutcome {
                    op: e
                        .get("op")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    status: "duplicate".to_string(),
                    detail: json!({"reason": "plan already actuated"}),
                })
                .collect(),
            next_state: state.clone(),
        });
    }
    let mut next = state.clone();
    let mut edits = Vec::new();
    let mut outcomes = Vec::new();
    let mut inverses = Vec::new();
    for effect in &record.effects {
        let op = effect
            .get("op")
            .and_then(Value::as_str)
            .ok_or_else(|| blocked("effect is missing its op"))?;
        let (_, _, expected_op) = ACTUATOR_TABLE
            .iter()
            .find(|(name, _, _)| *name == record.command)
            .expect("parse_record checked the command");
        if op != *expected_op {
            return Err(blocked(format!(
                "command '{}' may only actuate op '{expected_op}', not '{op}'",
                record.command
            )));
        }
        if op_needs_project(op) && project.is_none() {
            return Err(StructuredError::new(
                "no_project_open",
                format!("effect '{op}' needs an open project to actuate"),
            )
            .hint("call project_open or project_create first"));
        }
        let actuation = dispatch_effect(op, effect, &mut next, project, &record.plan_digest)?;
        edits.extend(actuation.edits);
        outcomes.push(actuation.outcome);
        inverses.extend(actuation.inverses);
    }
    next.applied_digests.insert(key);
    next.undo_stack.push(UndoEntry {
        command: record.command.clone(),
        plan_digest: record.plan_digest.clone(),
        label: format!("{} ({})", record.command, record.pack),
        inverses,
    });
    Ok(ActuationPlan {
        command: record.command,
        pack: record.pack,
        plan_digest: record.plan_digest,
        duplicate: false,
        edits,
        outcomes,
        next_state: next,
    })
}

fn dispatch_effect(
    op: &str,
    effect: &Value,
    state: &mut PackState,
    project: Option<&Project>,
    digest: &str,
) -> SessionResult<EffectActuation> {
    match op {
        "create_task_plan" => actuator_agent::create_task_plan(effect, state, digest),
        "assign_skill" => actuator_agent::assign_skill(effect, state),
        "enqueue_job" => actuator_pipeline::enqueue_job(effect, state),
        "cancel_job" => actuator_pipeline::cancel_job(effect, state),
        "schedule_delivery" => actuator_production::schedule_delivery(effect, state, digest),
        "record_proof_claim" => actuator_production::record_proof_claim(effect, state),
        "grant_capability" => actuator_grants::grant_capability(effect, state),
        "plugin_lifecycle" => actuator_grants::plugin_lifecycle(effect, state),
        "grant_plugin_capabilities" => actuator_grants::grant_plugin_capabilities(effect, state),
        "grant_script_capabilities" => actuator_grants::grant_script_capabilities(effect, state),
        "record_license_decision" => actuator_grants::record_license_decision(effect, state),
        "set_render_pack_settings" => actuator_project::set_render_pack_settings(effect, project),
        "set_facial_pose" => actuator_project::set_facial_pose(effect, state, project),
        "set_editor_layout" => actuator_project::set_editor_layout(effect, state),
        "set_perf_profile" => actuator_project::set_perf_profile(effect, state),
        "set_web_quality" => actuator_project::set_web_quality(effect, state),
        other => Err(blocked(format!("no actuator for effect op '{other}'"))),
    }
}

/// Commit a planned actuation. The integrator applies
/// `plan.edits` to the project first; on edit failure it drops
/// the plan and session state stays untouched.
pub fn commit_actuation(state: &mut PackState, plan: ActuationPlan) {
    *state = plan.next_state;
}

/// Plan + commit in one step. Only for callers that apply the
/// returned edits themselves and accept that session state is
/// already committed if an edit then fails — the dispatch arm
/// should use the two-phase form.
pub fn apply_record(
    state: &mut PackState,
    record: &Value,
    project: Option<&Project>,
) -> SessionResult<ActuationPlan> {
    let plan = plan_actuation(state, record, project)?;
    let report = ActuationPlan {
        command: plan.command.clone(),
        pack: plan.pack.clone(),
        plan_digest: plan.plan_digest.clone(),
        duplicate: plan.duplicate,
        edits: plan.edits.clone(),
        outcomes: plan.outcomes.clone(),
        next_state: plan.next_state.clone(),
    };
    commit_actuation(state, plan);
    Ok(report)
}

/// Replay recorded plans in order (journal recovery / session
/// restore). Duplicates no-op; the first blocked record stops
/// replay with its error and prior records stay actuated.
pub fn replay_records(
    state: &mut PackState,
    records: &[Value],
    project: Option<&Project>,
) -> SessionResult<Vec<ActuationPlan>> {
    let mut plans = Vec::new();
    for record in records {
        let plan = plan_actuation(state, record, project)?;
        if !plan.edits.is_empty() {
            return Err(blocked(format!(
                "replay of '{}' produced project edits; replay through the editor bridge so undo/journal stay coherent",
                plan.command
            )));
        }
        let report = ActuationPlan {
            command: plan.command.clone(),
            pack: plan.pack.clone(),
            plan_digest: plan.plan_digest.clone(),
            duplicate: plan.duplicate,
            edits: Vec::new(),
            outcomes: plan.outcomes.clone(),
            next_state: plan.next_state.clone(),
        };
        commit_actuation(state, plan);
        plans.push(report);
    }
    Ok(plans)
}

/// The inverse edits undoing the top entry requires, without
/// mutating state. `None` when nothing is undoable.
pub fn plan_undo(state: &PackState) -> Option<UndoPlan> {
    let entry = state.undo_stack.last()?;
    let edits = entry
        .inverses
        .iter()
        .filter_map(|inverse| match inverse {
            Inverse::RestoreLook { scene, prior } => Some(match scene {
                Some(index) => Edit::InScene {
                    scene: *index,
                    edit: Box::new(Edit::SetLook {
                        look: (**prior).clone(),
                    }),
                },
                None => Edit::SetLook {
                    look: (**prior).clone(),
                },
            }),
            _ => None,
        })
        .collect();
    Some(UndoPlan {
        command: entry.command.clone(),
        plan_digest: entry.plan_digest.clone(),
        label: entry.label.clone(),
        edits,
    })
}

/// Mutate session state to undo the top entry. Call after the
/// [`plan_undo`] edits applied successfully. Removes the
/// applied digest so the plan can be actuated again.
pub fn commit_undo(state: &mut PackState) -> Option<UndoPlan> {
    let plan = plan_undo(state)?;
    let entry = state.undo_stack.pop().expect("plan_undo saw an entry");
    for inverse in entry.inverses.iter().rev() {
        apply_inverse(state, inverse);
    }
    state
        .applied_digests
        .remove(&format!("{}:{}", entry.command, entry.plan_digest));
    Some(plan)
}

fn apply_inverse(state: &mut PackState, inverse: &Inverse) {
    match inverse {
        Inverse::RemoveTaskPlan { plan_id } => {
            state.task_plans.retain(|p| &p.plan_id != plan_id);
        }
        Inverse::RestoreSkill {
            plan_id,
            task_id,
            prior,
        } => {
            if let Some(task) = state
                .task_plans
                .iter_mut()
                .find(|p| &p.plan_id == plan_id)
                .and_then(|p| p.tasks.iter_mut().find(|t| &t.id == task_id))
            {
                task.skill_id = prior.clone();
            }
        }
        Inverse::RemoveJob { job_id } => {
            state.jobs.retain(|j| &j.job_id != job_id);
        }
        Inverse::RestoreJob { job } => {
            if let Some(slot) = state.jobs.iter_mut().find(|j| j.job_id == job.job_id) {
                *slot = (**job).clone();
            } else {
                state.jobs.push((**job).clone());
            }
        }
        Inverse::RemoveDelivery { delivery_id } => {
            state.deliveries.retain(|d| &d.delivery_id != delivery_id);
        }
        Inverse::RestorePlugin { id, prior } => match prior {
            Some(plugin) => {
                state.plugins.insert(id.clone(), plugin.clone());
            }
            None => {
                state.plugins.remove(id);
            }
        },
        Inverse::RemoveSecurityGrant {
            capability,
            path_prefix,
        } => {
            if let Some(index) = state
                .security_grants
                .iter()
                .rposition(|g| &g.capability == capability && &g.path_prefix == path_prefix)
            {
                state.security_grants.remove(index);
            }
        }
        Inverse::RestoreScriptGrant { package, prior } => match prior {
            Some(grant) => {
                state.script_grants.insert(package.clone(), grant.clone());
            }
            None => {
                state.script_grants.remove(package);
            }
        },
        Inverse::RestoreLicenseDecision { asset, prior } => match prior {
            Some(decision) => {
                state
                    .license_decisions
                    .insert(asset.clone(), decision.clone());
            }
            None => {
                state.license_decisions.remove(asset);
            }
        },
        Inverse::RemoveProofClaim { claim } => {
            if let Some(index) = state.proof_claims.iter().rposition(|c| c == claim) {
                state.proof_claims.remove(index);
            }
        }
        Inverse::RestoreEditorLayout { prior } => {
            state.editor_layout = prior.clone();
        }
        Inverse::RestorePerfProfile { prior } => {
            state.perf_profile = prior.clone();
        }
        Inverse::RestoreWebQuality { bundle_id, prior } => match prior {
            Some(quality) => {
                state.web_quality.insert(bundle_id.clone(), quality.clone());
            }
            None => {
                state.web_quality.remove(bundle_id);
            }
        },
        Inverse::RestoreFacialPose { character, prior } => match prior {
            Some(pose) => {
                state.facial_poses.insert(character.clone(), pose.clone());
            }
            None => {
                state.facial_poses.remove(character);
            }
        },
        Inverse::RestoreLook { .. } => {}
    }
}

// ----------------------------------------------------------------
// Shared effect-field validation helpers for pack modules
// ----------------------------------------------------------------

pub fn blocked(message: impl Into<String>) -> StructuredError {
    StructuredError::new("actuation_blocked", message)
}

/// The effect as an object with exactly the allowed fields
/// (plus `op`). Unknown fields refuse: a plan this build does
/// not understand must not partially execute.
pub fn effect_obj<'a>(
    effect: &'a Value,
    allowed: &[&str],
) -> SessionResult<&'a Map<String, Value>> {
    let obj = effect
        .as_object()
        .ok_or_else(|| blocked("effect must be a JSON object"))?;
    for key in obj.keys() {
        if key != "op" && !allowed.contains(&key.as_str()) {
            return Err(blocked(format!("effect carries unknown field '{key}'")));
        }
    }
    Ok(obj)
}

pub fn req_str<'a>(obj: &'a Map<String, Value>, key: &str) -> SessionResult<&'a str> {
    obj.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| blocked(format!("effect field '{key}' must be a non-empty string")))
}

pub fn opt_str<'a>(obj: &'a Map<String, Value>, key: &str) -> SessionResult<Option<&'a str>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(blocked(format!("effect field '{key}' must be a string"))),
    }
}

pub fn req_u64(obj: &Map<String, Value>, key: &str) -> SessionResult<u64> {
    obj.get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| blocked(format!("effect field '{key}' must be an unsigned integer")))
}

pub fn opt_u64(obj: &Map<String, Value>, key: &str) -> SessionResult<Option<u64>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .map(Some)
            .ok_or_else(|| blocked(format!("effect field '{key}' must be an unsigned integer"))),
    }
}

pub fn req_bool(obj: &Map<String, Value>, key: &str) -> SessionResult<bool> {
    obj.get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| blocked(format!("effect field '{key}' must be a boolean")))
}

pub fn req_str_array(obj: &Map<String, Value>, key: &str) -> SessionResult<Vec<String>> {
    let items = obj
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| blocked(format!("effect field '{key}' must be an array of strings")))?;
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| blocked(format!("effect field '{key}' must be an array of strings")))
        })
        .collect()
}

/// Sorted, de-duplicated string set from an effect field.
pub fn req_str_set(obj: &Map<String, Value>, key: &str) -> SessionResult<BTreeSet<String>> {
    Ok(req_str_array(obj, key)?.into_iter().collect())
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// Build a pack record exactly as `cmd_cmdpack` records it,
    /// by running the real handler (not a hand-rolled plan).
    pub fn record_for(command: &str, args: Value) -> Value {
        let out = crate::cmdpack_index::handle(command, &args).expect("handler applies");
        assert_eq!(out["applied"], json!(true), "{command}: {out}");
        json!({
            "command": command,
            "pack": out["pack"].clone(),
            "plan_digest": out["plan_digest"].clone(),
            "effects": out["effects"].clone(),
            "result": out["result"].clone(),
        })
    }

    pub fn minimal_project() -> Project {
        Project::from_ron(
            r#"(
                format_version: 1,
                name: "actuator-test",
                width: 640,
                height: 360,
                fps: 30,
                duration_frames: 60,
                objects: [(id: "cube", kind: Cube)],
                tracks: [],
            )"#,
        )
        .expect("minimal project parses")
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;

    #[test]
    fn table_covers_every_mutating_pack_command() {
        let mutating: Vec<&str> = crate::cmdpack_index::all_specs()
            .into_iter()
            .filter(|s| s.mutating)
            .map(|s| s.name)
            .collect();
        assert_eq!(ACTUATOR_TABLE.len(), mutating.len());
        for name in mutating {
            assert!(
                ACTUATOR_TABLE.iter().any(|(c, _, _)| *c == name),
                "no actuator row for {name}"
            );
        }
    }

    #[test]
    fn duplicate_replay_is_noop_and_undo_rearms() {
        let record = record_for("perf_profile_apply", json!({"profile": "laptop"}));
        let mut state = PackState::default();
        let first = apply_record(&mut state, &record, None).unwrap();
        assert!(!first.duplicate);
        assert_eq!(state.perf_profile.as_ref().unwrap().profile, "laptop");
        let second = apply_record(&mut state, &record, None).unwrap();
        assert!(second.duplicate);
        assert_eq!(second.outcomes[0].status, "duplicate");
        assert_eq!(state.undo_stack.len(), 1);
        let undo = commit_undo(&mut state).expect("undoable");
        assert_eq!(undo.command, "perf_profile_apply");
        assert!(state.perf_profile.is_none());
        let third = apply_record(&mut state, &record, None).unwrap();
        assert!(!third.duplicate);
    }

    #[test]
    fn tampered_or_mispaired_records_refuse_without_mutation() {
        let mut record = record_for("perf_profile_apply", json!({"profile": "laptop"}));
        record["effects"][0]["profile"] = json!("workstation");
        let mut state = PackState::default();
        let err = apply_record(&mut state, &record, None).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
        assert_eq!(state, PackState::default());

        let mut record = record_for("perf_profile_apply", json!({"profile": "laptop"}));
        record["pack"] = json!("web");
        assert!(apply_record(&mut state, &record, None).is_err());
        assert_eq!(state, PackState::default());
    }

    #[test]
    fn project_effects_block_without_project() {
        let record = record_for(
            "render_pack_settings_apply",
            json!({"tone_mapper": "aces", "exposure": 1.2}),
        );
        let mut state = PackState::default();
        let err = apply_record(&mut state, &record, None).unwrap_err();
        assert_eq!(err.code, "no_project_open");
        assert_eq!(state, PackState::default());
    }

    #[test]
    fn replay_records_in_order() {
        let records = vec![
            record_for("perf_profile_apply", json!({"profile": "ci"})),
            record_for(
                "web_pack_quality_apply",
                json!({"bundle_id": "demo", "quality": "high"}),
            ),
        ];
        let mut state = PackState::default();
        let plans = replay_records(&mut state, &records, None).unwrap();
        assert_eq!(plans.len(), 2);
        assert_eq!(state.web_quality["demo"], "high");
        // Replaying the same log again is all duplicates.
        let again = replay_records(&mut state, &records, None).unwrap();
        assert!(again.iter().all(|p| p.duplicate));
    }
    #[test]
    fn every_mutating_pack_command_actuates_and_undoes_to_empty() {
        let project = Project::from_ron(
            r#"(
                format_version: 2,
                name: "actuator-coverage",
                width: 640,
                height: 360,
                fps: 30,
                duration_frames: 60,
                objects: [],
                tracks: [],
                characters: [(id: "hero", asset: "assets/hero.glb")],
            )"#,
        )
        .expect("coverage project parses");
        let mut state = PackState::default();
        let mut actuated: Vec<String> = Vec::new();
        let mut run = |state: &mut PackState, command: &str, args: Value| {
            let record = record_for(command, args);
            let plan = plan_actuation(state, &record, Some(&project))
                .unwrap_or_else(|e| panic!("{command} blocked: {e}"));
            assert!(!plan.duplicate, "{command} duplicate");
            commit_actuation(state, plan);
            actuated.push(command.to_string());
        };
        run(&mut state, "agent_plan_apply", json!({"goal": "hero film"}));
        let task_id = state.task_plans[0].tasks[0].id.clone();
        let skill = crate::agent_routing::builtin_catalog()[0].id.clone();
        run(
            &mut state,
            "agent_skill_apply",
            json!({"task_id": task_id, "skill_id": skill}),
        );
        run(
            &mut state,
            "pipeline_job_apply",
            json!({"kind": "render", "start_frame": 0, "end_frame": 60}),
        );
        let job_id = state.jobs[0].job_id.clone();
        run(
            &mut state,
            "pipeline_job_cancel_apply",
            json!({"job_id": job_id}),
        );
        run(
            &mut state,
            "perf_profile_apply",
            json!({"profile": "laptop"}),
        );
        run(
            &mut state,
            "security_grant_apply",
            json!({"capability": "read", "path_prefix": "assets", "confirm_grant": true}),
        );
        run(
            &mut state,
            "plugin_lifecycle_apply",
            json!({"id": "acme.lint", "from_state": "installed", "action": "enable"}),
        );
        run(
            &mut state,
            "plugin_grant_apply",
            json!({"id": "acme.lint", "declared": ["asset"], "grant": ["asset"], "confirm_grant": true}),
        );
        run(
            &mut state,
            "trust_license_decision_apply",
            json!({"asset": "hero.glb", "spdx_id": "MIT"}),
        );
        run(
            &mut state,
            "proof_claim_apply",
            json!({
                "claim_kind": "wave_close",
                "claim": "coverage",
                "evidence": ["ci_run", "test_report", "still_image"],
            }),
        );
        run(
            &mut state,
            "production_delivery_apply",
            json!({"platform": "youtube", "total_frames": 300, "fps": 30, "confirm_delivery": true}),
        );
        run(
            &mut state,
            "script_pack_sandbox_apply",
            json!({"package": "hero-tools", "capabilities": ["query.scene"]}),
        );
        run(
            &mut state,
            "render_pack_settings_apply",
            json!({"tone_mapper": "aces", "exposure": 1.2}),
        );
        run(
            &mut state,
            "rig_pack_facial_apply",
            json!({"character": "hero", "values": {"jaw_open": 0.5}}),
        );
        run(
            &mut state,
            "web_pack_quality_apply",
            json!({"bundle_id": "demo", "quality": "high"}),
        );
        run(
            &mut state,
            "editor_pack_layout_apply",
            json!({"visible_panels": ["viewport", "timeline"]}),
        );
        assert_eq!(actuated.len(), ACTUATOR_TABLE.len());
        for (command, _, _) in ACTUATOR_TABLE {
            assert!(
                actuated.iter().any(|c| c == command),
                "{command} not actuated"
            );
        }
        assert_eq!(state.undo_stack.len(), ACTUATOR_TABLE.len());
        while commit_undo(&mut state).is_some() {}
        assert_eq!(state, PackState::default());
    }
}
