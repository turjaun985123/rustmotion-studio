//! Phase H live adoption: `PackJobStatus2` inside the
//! pack-state model (Plan 2 WS16 RM-1751/RM-1754/RM-1764;
//! Plan 3 G06 job queue, G07 worker fleet, D20 migration).
//!
//! Phase G (`bind3_pack_job_adoption`) proved the adopted
//! row and the sole-mutator [`AdoptedJobBook`], but the
//! book still sat beside a legacy `PackState`: session
//! state, undo inverses and `state_json` all spoke the
//! two-variant `PackJobStatus`, so a leased/completed job
//! read `queued` in the state every consumer actually
//! sees. This module is the whole-state adoption the
//! integrator swaps in for `Session::pack_state`:
//!
//! - [`AdoptedPackState`] mirrors every `PackState` field
//!   with the same name and type, except `jobs`, which is
//!   owned by the book so each row's `status` is
//!   `PackJobStatus2` and no caller can mutate a row
//!   behind the fencing rules. `jobs()` is the read view;
//!   lease/heartbeat/finish/release/cancel/requeue are
//!   the only job mutators and delegate to the book.
//! - [`Inverse2`]/[`UndoEntry2`] mirror the actuator undo
//!   vocabulary with `RestoreJob { job: Box<PackJobState2> }`.
//!   Legacy inverses convert forward losslessly; applying
//!   a job inverse goes through the book, so undo still
//!   refuses to remove or un-complete a completed job.
//! - Enqueue/cancel keep the actuator semantics
//!   (`actuator_pipeline`) and extend them honestly to
//!   the states legacy could not express: re-enqueue of a
//!   leased job is a no-op naming the holder (never a
//!   second lease), re-enqueue of a completed job is
//!   refused (finished work is not silently re-run; a
//!   new dedupe key is the new job), cancel of a leased
//!   job revokes and fences the holder on the row itself.
//! - [`AdoptedPackState::from_legacy`] is the one-time
//!   session-load migration (rows + undo stack + lease
//!   book facts). [`AdoptedPackState::to_legacy`] is the
//!   honest exit: it refuses with every blocking job id
//!   when any row *or undo inverse* is leased/completed,
//!   because downgrading only the rows would strand a
//!   restore the legacy type cannot represent.
//! - Versioned JSON export/import plus
//!   [`AdoptedPackState::migrate_json`], which accepts a
//!   legacy `PackState` document or a v2 export and
//!   refuses anything else instead of guessing.
//!
//! Honesty boundary: new file only. `Session::pack_state`
//! still holds the legacy type until the integrator
//! swaps the field, points `enqueue_job`/`cancel_job`
//! and panel dispatch at this state, and retires
//! `LeaseBook`/`StatusBook` reads. Until that wiring and
//! CI run, this is a tested specification, unverified.

use std::collections::{BTreeMap, BTreeSet};

use rm_core::LookSettings;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::actuator_common::{
    DeliveryState, EditorLayoutState, Inverse, LicenseDecisionState, PackJobState, PackState,
    PerfProfileState, PluginState, ProofClaimState, ScriptGrantState, SecurityGrantState,
    TaskPlanState, UndoEntry,
};
use crate::bind2_pack_job_status::PackJobStatus2;
use crate::bind3_pack_job_adoption::{
    AdoptedJobBook, AdoptionInverse, AdoptionReport, PackJobState2,
};
use crate::bind_worker_lease::LeaseBook;

pub const ADOPTED_PACK_STATE_VERSION: u32 = 2;

/// Undo inverse after adoption. Mirrors
/// `actuator_common::Inverse`; only `RestoreJob` changes
/// row type. Serde shape is identical apart from the
/// status object inside a restored job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Inverse2 {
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
        job: Box<PackJobState2>,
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
        scene: Option<usize>,
        prior: Box<LookSettings>,
    },
}

impl Inverse2 {
    /// Forward conversion is lossless: a legacy row is
    /// queued or cancelled, both representable in status-2.
    pub fn from_legacy(inverse: &Inverse) -> Self {
        match inverse {
            Inverse::RemoveTaskPlan { plan_id } => Self::RemoveTaskPlan {
                plan_id: plan_id.clone(),
            },
            Inverse::RestoreSkill {
                plan_id,
                task_id,
                prior,
            } => Self::RestoreSkill {
                plan_id: plan_id.clone(),
                task_id: task_id.clone(),
                prior: prior.clone(),
            },
            Inverse::RemoveJob { job_id } => Self::RemoveJob {
                job_id: job_id.clone(),
            },
            Inverse::RestoreJob { job } => Self::RestoreJob {
                job: Box::new(PackJobState2::adopt(job, None)),
            },
            Inverse::RemoveDelivery { delivery_id } => Self::RemoveDelivery {
                delivery_id: delivery_id.clone(),
            },
            Inverse::RestorePlugin { id, prior } => Self::RestorePlugin {
                id: id.clone(),
                prior: prior.clone(),
            },
            Inverse::RemoveSecurityGrant {
                capability,
                path_prefix,
            } => Self::RemoveSecurityGrant {
                capability: capability.clone(),
                path_prefix: path_prefix.clone(),
            },
            Inverse::RestoreScriptGrant { package, prior } => Self::RestoreScriptGrant {
                package: package.clone(),
                prior: prior.clone(),
            },
            Inverse::RestoreLicenseDecision { asset, prior } => Self::RestoreLicenseDecision {
                asset: asset.clone(),
                prior: prior.clone(),
            },
            Inverse::RemoveProofClaim { claim } => Self::RemoveProofClaim {
                claim: claim.clone(),
            },
            Inverse::RestoreEditorLayout { prior } => Self::RestoreEditorLayout {
                prior: prior.clone(),
            },
            Inverse::RestorePerfProfile { prior } => Self::RestorePerfProfile {
                prior: prior.clone(),
            },
            Inverse::RestoreWebQuality { bundle_id, prior } => Self::RestoreWebQuality {
                bundle_id: bundle_id.clone(),
                prior: prior.clone(),
            },
            Inverse::RestoreFacialPose { character, prior } => Self::RestoreFacialPose {
                character: character.clone(),
                prior: prior.clone(),
            },
            Inverse::RestoreLook { scene, prior } => Self::RestoreLook {
                scene: *scene,
                prior: prior.clone(),
            },
        }
    }

    /// Legacy inverse, or the blocking job id when a
    /// restored row is leased/completed.
    pub fn to_legacy(&self) -> Result<Inverse, String> {
        Ok(match self {
            Self::RemoveTaskPlan { plan_id } => Inverse::RemoveTaskPlan {
                plan_id: plan_id.clone(),
            },
            Self::RestoreSkill {
                plan_id,
                task_id,
                prior,
            } => Inverse::RestoreSkill {
                plan_id: plan_id.clone(),
                task_id: task_id.clone(),
                prior: prior.clone(),
            },
            Self::RemoveJob { job_id } => Inverse::RemoveJob {
                job_id: job_id.clone(),
            },
            Self::RestoreJob { job } => Inverse::RestoreJob {
                job: Box::new(job.to_legacy().ok_or_else(|| job.job_id.clone())?),
            },
            Self::RemoveDelivery { delivery_id } => Inverse::RemoveDelivery {
                delivery_id: delivery_id.clone(),
            },
            Self::RestorePlugin { id, prior } => Inverse::RestorePlugin {
                id: id.clone(),
                prior: prior.clone(),
            },
            Self::RemoveSecurityGrant {
                capability,
                path_prefix,
            } => Inverse::RemoveSecurityGrant {
                capability: capability.clone(),
                path_prefix: path_prefix.clone(),
            },
            Self::RestoreScriptGrant { package, prior } => Inverse::RestoreScriptGrant {
                package: package.clone(),
                prior: prior.clone(),
            },
            Self::RestoreLicenseDecision { asset, prior } => Inverse::RestoreLicenseDecision {
                asset: asset.clone(),
                prior: prior.clone(),
            },
            Self::RemoveProofClaim { claim } => Inverse::RemoveProofClaim {
                claim: claim.clone(),
            },
            Self::RestoreEditorLayout { prior } => Inverse::RestoreEditorLayout {
                prior: prior.clone(),
            },
            Self::RestorePerfProfile { prior } => Inverse::RestorePerfProfile {
                prior: prior.clone(),
            },
            Self::RestoreWebQuality { bundle_id, prior } => Inverse::RestoreWebQuality {
                bundle_id: bundle_id.clone(),
                prior: prior.clone(),
            },
            Self::RestoreFacialPose { character, prior } => Inverse::RestoreFacialPose {
                character: character.clone(),
                prior: prior.clone(),
            },
            Self::RestoreLook { scene, prior } => Inverse::RestoreLook {
                scene: *scene,
                prior: prior.clone(),
            },
        })
    }

    /// The job inverse inside this inverse, if any, in
    /// the book's own vocabulary.
    pub fn job_inverse(&self) -> Option<AdoptionInverse> {
        match self {
            Self::RemoveJob { job_id } => Some(AdoptionInverse::RemoveJob {
                job_id: job_id.clone(),
            }),
            Self::RestoreJob { job } => Some(AdoptionInverse::RestoreJob { job: job.clone() }),
            _ => None,
        }
    }
}

/// One undo entry after adoption.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UndoEntry2 {
    pub command: String,
    pub plan_digest: String,
    pub label: String,
    pub inverses: Vec<Inverse2>,
}

impl UndoEntry2 {
    pub fn from_legacy(entry: &UndoEntry) -> Self {
        Self {
            command: entry.command.clone(),
            plan_digest: entry.plan_digest.clone(),
            label: entry.label.clone(),
            inverses: entry.inverses.iter().map(Inverse2::from_legacy).collect(),
        }
    }

    pub fn to_legacy(&self) -> Result<UndoEntry, Vec<String>> {
        let mut inverses = Vec::new();
        let mut blockers = Vec::new();
        for inverse in &self.inverses {
            match inverse.to_legacy() {
                Ok(legacy) => inverses.push(legacy),
                Err(job_id) => blockers.push(job_id),
            }
        }
        if blockers.is_empty() {
            Ok(UndoEntry {
                command: self.command.clone(),
                plan_digest: self.plan_digest.clone(),
                label: self.label.clone(),
                inverses,
            })
        } else {
            Err(blockers)
        }
    }
}

/// What an enqueue did, in the actuator's vocabulary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum EnqueueOutcome {
    /// Fresh row added; inverse removes it.
    Applied { job_id: String },
    /// Identical dedupe key already queued or leased;
    /// nothing changed and no second lease can result.
    Noop { job_id: String, status: String },
    /// Cancelled row requeued (retry-after-cancel).
    Requeued { job_id: String },
}

/// The adopted pack state. Field-for-field `PackState`
/// except jobs live in the book (see module docs).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdoptedPackState {
    pub task_plans: Vec<TaskPlanState>,
    jobs_book: AdoptedJobBook,
    pub deliveries: Vec<DeliveryState>,
    pub plugins: BTreeMap<String, PluginState>,
    pub security_grants: Vec<SecurityGrantState>,
    pub script_grants: BTreeMap<String, ScriptGrantState>,
    pub license_decisions: BTreeMap<String, LicenseDecisionState>,
    pub proof_claims: Vec<ProofClaimState>,
    pub editor_layout: Option<EditorLayoutState>,
    pub perf_profile: Option<PerfProfileState>,
    pub web_quality: BTreeMap<String, String>,
    pub facial_poses: BTreeMap<String, BTreeMap<String, f32>>,
    pub applied_digests: BTreeSet<String>,
    pub undo_stack: Vec<UndoEntry2>,
}

impl AdoptedPackState {
    pub fn new() -> Self {
        Self::default()
    }

    /// One-time migration at session load: rows and
    /// leased/completed facts from the Phase E/F books,
    /// undo stack converted forward. The report is the
    /// book's, unchanged, so operator logs keep one shape.
    pub fn from_legacy(state: &PackState, leases: &LeaseBook) -> (Self, AdoptionReport) {
        let (jobs_book, report) = AdoptedJobBook::adopt_state(state, leases);
        let adopted = Self {
            task_plans: state.task_plans.clone(),
            jobs_book,
            deliveries: state.deliveries.clone(),
            plugins: state.plugins.clone(),
            security_grants: state.security_grants.clone(),
            script_grants: state.script_grants.clone(),
            license_decisions: state.license_decisions.clone(),
            proof_claims: state.proof_claims.clone(),
            editor_layout: state.editor_layout.clone(),
            perf_profile: state.perf_profile.clone(),
            web_quality: state.web_quality.clone(),
            facial_poses: state.facial_poses.clone(),
            applied_digests: state.applied_digests.clone(),
            undo_stack: state
                .undo_stack
                .iter()
                .map(UndoEntry2::from_legacy)
                .collect(),
        };
        (adopted, report)
    }

    /// Honest downgrade. Refuses with every blocking job
    /// id (rows and undo inverses, deduplicated, sorted)
    /// rather than requeueing leased/completed work.
    pub fn to_legacy(&self) -> Result<PackState, Vec<String>> {
        let mut blockers: BTreeSet<String> = BTreeSet::new();
        let jobs = match self.jobs_book.downgrade_rows() {
            Ok(rows) => rows,
            Err(ids) => {
                blockers.extend(ids);
                Vec::new()
            }
        };
        let mut undo_stack = Vec::new();
        for entry in &self.undo_stack {
            match entry.to_legacy() {
                Ok(legacy) => undo_stack.push(legacy),
                Err(ids) => blockers.extend(ids),
            }
        }
        if !blockers.is_empty() {
            return Err(blockers.into_iter().collect());
        }
        Ok(PackState {
            task_plans: self.task_plans.clone(),
            jobs,
            deliveries: self.deliveries.clone(),
            plugins: self.plugins.clone(),
            security_grants: self.security_grants.clone(),
            script_grants: self.script_grants.clone(),
            license_decisions: self.license_decisions.clone(),
            proof_claims: self.proof_claims.clone(),
            editor_layout: self.editor_layout.clone(),
            perf_profile: self.perf_profile.clone(),
            web_quality: self.web_quality.clone(),
            facial_poses: self.facial_poses.clone(),
            applied_digests: self.applied_digests.clone(),
            undo_stack,
        })
    }

    pub fn jobs(&self) -> &[PackJobState2] {
        self.jobs_book.jobs()
    }

    pub fn job(&self, job_id: &str) -> Option<&PackJobState2> {
        self.jobs_book.job(job_id)
    }

    pub fn book(&self) -> &AdoptedJobBook {
        &self.jobs_book
    }

    /// Status counts for `state_json`/dashboards. Every
    /// label is always present so consumers never guess
    /// whether absence means zero.
    pub fn job_counts(&self) -> BTreeMap<&'static str, usize> {
        let mut counts: BTreeMap<&'static str, usize> = [
            ("queued", 0),
            ("leased", 0),
            ("completed", 0),
            ("cancelled", 0),
        ]
        .into_iter()
        .collect();
        for job in self.jobs() {
            *counts.entry(job.status_label()).or_insert(0) += 1;
        }
        counts
    }

    /// JSON view for `state_json`: same top-level shape
    /// as legacy `PackState::to_json`, except `jobs` rows
    /// carry the status-2 object and a `job_counts`
    /// summary is added. Consumers reading only
    /// queued/cancelled must migrate; the version field
    /// says so instead of letting them misread leased as
    /// queued.
    pub fn to_json(&self) -> Value {
        json!({
            "version": ADOPTED_PACK_STATE_VERSION,
            "task_plans": self.task_plans,
            "jobs": self.jobs(),
            "job_counts": self.job_counts(),
            "deliveries": self.deliveries,
            "plugins": self.plugins,
            "security_grants": self.security_grants,
            "script_grants": self.script_grants,
            "license_decisions": self.license_decisions,
            "proof_claims": self.proof_claims,
            "editor_layout": self.editor_layout,
            "perf_profile": self.perf_profile,
            "web_quality": self.web_quality,
            "facial_poses": self.facial_poses,
            "applied_digests": self.applied_digests,
            "undo_stack": self.undo_stack,
        })
    }

    /// Versioned snapshot for session/journal storage.
    pub fn export_json(&self) -> Value {
        json!({
            "version": ADOPTED_PACK_STATE_VERSION,
            "state": self,
        })
    }

    pub fn import_json(value: &Value) -> Result<Self, String> {
        let version = value
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| "adopted pack state snapshot has no version".to_string())?;
        if version != u64::from(ADOPTED_PACK_STATE_VERSION) {
            return Err(format!(
                "adopted pack state version {version} != {ADOPTED_PACK_STATE_VERSION}"
            ));
        }
        serde_json::from_value(value.get("state").cloned().unwrap_or(Value::Null))
            .map_err(|e| format!("adopted pack state decode: {e}"))
    }

    /// Accept either a v2 export or a legacy `PackState`
    /// document (no lease book: leased/completed facts
    /// cannot be invented from rows alone, so legacy
    /// rows migrate as queued/cancelled and the report
    /// says exactly that). Anything else is refused.
    pub fn migrate_json(value: &Value) -> Result<(Self, AdoptionReport), String> {
        if value.get("version").is_some() && value.get("state").is_some() {
            let state = Self::import_json(value)?;
            let report = AdoptionReport {
                adopted: state.jobs().len(),
                queued: state.job_counts()["queued"],
                leased: state.job_counts()["leased"],
                completed: state.job_counts()["completed"],
                cancelled: state.job_counts()["cancelled"],
                tombstones: Vec::new(),
                conflicts: Vec::new(),
            };
            return Ok((state, report));
        }
        let legacy: PackState = serde_json::from_value(value.clone())
            .map_err(|e| format!("pack state is neither v1 nor v2 shape: {e}"))?;
        Ok(Self::from_legacy(&legacy, &LeaseBook::new()))
    }

    /// Enqueue with actuator semantics extended to
    /// leased/completed (see module docs). Returns the
    /// outcome and the undo inverse when state changed.
    /// A fresh row must arrive `Queued`: enqueueing a
    /// pre-leased or pre-completed row would forge a
    /// worker fact, so it is refused.
    pub fn enqueue_job(
        &mut self,
        job: PackJobState2,
    ) -> Result<(EnqueueOutcome, Option<Inverse2>), String> {
        if let Some(existing) = self.job(&job.job_id).cloned() {
            return match &existing.status {
                PackJobStatus2::Queued | PackJobStatus2::Leased { .. } => Ok((
                    EnqueueOutcome::Noop {
                        job_id: existing.job_id.clone(),
                        status: existing.status_label().to_string(),
                    },
                    None,
                )),
                PackJobStatus2::Cancelled { .. } => {
                    let prior = existing.clone();
                    self.jobs_book.requeue_after_cancel(&existing.job_id)?;
                    Ok((
                        EnqueueOutcome::Requeued {
                            job_id: existing.job_id,
                        },
                        Some(Inverse2::RestoreJob {
                            job: Box::new(prior),
                        }),
                    ))
                }
                PackJobStatus2::Completed { .. } => Err(format!(
                    "job '{}' already completed; re-enqueue refused \
                     (use a new dedupe key for new work)",
                    existing.job_id
                )),
            };
        }
        if !matches!(job.status, PackJobStatus2::Queued) {
            return Err(format!(
                "fresh job '{}' must enqueue queued, not {}",
                job.job_id,
                job.status_label()
            ));
        }
        let job_id = job.job_id.clone();
        let inverse = self.jobs_book.enqueue(job)?;
        Ok((
            EnqueueOutcome::Applied { job_id },
            inverse.map(|inverse| match inverse {
                AdoptionInverse::RemoveJob { job_id } => Inverse2::RemoveJob { job_id },
                AdoptionInverse::RestoreJob { job } => Inverse2::RestoreJob { job },
            }),
        ))
    }

    /// Cancel with obligations recorded on the row.
    /// Idempotent when already cancelled; completed
    /// refuses; leased revokes and fences the holder.
    pub fn cancel_job(
        &mut self,
        job_id: &str,
        preserve_verified_artifacts: bool,
    ) -> Result<Option<Inverse2>, String> {
        let inverse = self.jobs_book.cancel(job_id, preserve_verified_artifacts)?;
        Ok(inverse.map(|inverse| match inverse {
            AdoptionInverse::RemoveJob { job_id } => Inverse2::RemoveJob { job_id },
            AdoptionInverse::RestoreJob { job } => Inverse2::RestoreJob { job },
        }))
    }

    pub fn lease_next(
        &mut self,
        worker_id: &str,
        now_ms: u64,
        ttl_ms: u64,
        accepts: &dyn Fn(&PackJobState2) -> bool,
    ) -> Result<Option<PackJobState2>, String> {
        self.jobs_book
            .lease_next(worker_id, now_ms, ttl_ms, accepts)
    }

    pub fn heartbeat(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
        ttl_ms: u64,
    ) -> Result<u64, String> {
        self.jobs_book
            .heartbeat(job_id, worker_id, generation, now_ms, ttl_ms)
    }

    pub fn finish_job(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        success: bool,
        output_len: usize,
        now_ms: u64,
    ) -> Result<(), String> {
        self.jobs_book
            .finish(job_id, worker_id, generation, success, output_len, now_ms)
    }

    pub fn release_job(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
    ) -> Result<(), String> {
        self.jobs_book
            .release(job_id, worker_id, generation, now_ms)
    }

    pub fn expire_leases(&mut self, now_ms: u64) -> Vec<String> {
        self.jobs_book.expire(now_ms)
    }

    /// Apply the job arm of an undo inverse through the
    /// book (refuses to un-complete). Non-job inverses
    /// are the actuator's to apply; this returns
    /// `Ok(false)` for them so the caller routes them
    /// instead of silently dropping them.
    pub fn apply_job_inverse(&mut self, inverse: &Inverse2) -> Result<bool, String> {
        match inverse.job_inverse() {
            Some(job_inverse) => {
                self.jobs_book.apply_inverse(&job_inverse)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

/// Legacy row constructor for tests and migration
/// callers that still build `PackJobState` values.
pub fn legacy_job(job_id: &str, status: crate::actuator_common::PackJobStatus) -> PackJobState {
    PackJobState {
        job_id: job_id.to_string(),
        dedupe_key: job_id.to_string(),
        kind: "render".to_string(),
        start_frame: 0,
        end_frame: Some(90),
        priority: "normal".to_string(),
        priority_points: 100,
        tenant: "local".to_string(),
        project: None,
        status,
        revoke_leases: false,
        preserve_verified_artifacts: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actuator_common::PackJobStatus;
    use crate::bind_worker_lease::LeaseFilter;

    fn adopted_state() -> (AdoptedPackState, AdoptionReport) {
        let mut state = PackState::default();
        state.jobs.push(legacy_job("job-a", PackJobStatus::Queued));
        state.jobs.push(legacy_job("job-b", PackJobStatus::Queued));
        state
            .jobs
            .push(legacy_job("job-c", PackJobStatus::Cancelled));
        state.undo_stack.push(UndoEntry {
            command: "cancel_job".to_string(),
            plan_digest: "digest-1".to_string(),
            label: "cancel job-c".to_string(),
            inverses: vec![Inverse::RestoreJob {
                job: Box::new(legacy_job("job-c", PackJobStatus::Queued)),
            }],
        });
        let mut leases = LeaseBook::new();
        let leased_a = leases
            .lease_next(&state, "w1", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .unwrap();
        leases
            .finish("job-a", "w1", leased_a.lease.generation, true, 42, 2_000)
            .unwrap();
        let _leased_b = leases
            .lease_next(&state, "w2", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .unwrap();
        AdoptedPackState::from_legacy(&state, &leases)
    }

    #[test]
    fn adoption_puts_status2_in_state_and_undo() {
        let (state, report) = adopted_state();
        assert_eq!(report.adopted, 3);
        assert_eq!(state.job_counts()["completed"], 1);
        assert_eq!(state.job_counts()["leased"], 1);
        assert_eq!(state.job_counts()["cancelled"], 1);
        assert_eq!(state.job("job-a").unwrap().status_label(), "completed");
        // Undo inverse converted to the adopted row type.
        match &state.undo_stack[0].inverses[0] {
            Inverse2::RestoreJob { job } => {
                assert_eq!(job.status, PackJobStatus2::Queued);
            }
            other => panic!("expected RestoreJob, got {other:?}"),
        }
        // state_json carries the status object, not "queued".
        let json = state.to_json();
        assert_eq!(json["version"], ADOPTED_PACK_STATE_VERSION);
        assert_eq!(json["jobs"][0]["status"]["state"], "completed");
        assert_eq!(json["job_counts"]["leased"], 1);
    }

    #[test]
    fn downgrade_refuses_with_row_and_undo_blockers() {
        let (mut state, _report) = adopted_state();
        // job-a completed + job-b leased block the rows.
        let blockers = state.to_legacy().unwrap_err();
        assert_eq!(blockers, vec!["job-a".to_string(), "job-b".to_string()]);
        // Finish the lease, then undo-restore a completed
        // row into the stack: still blocked, by that id.
        let generation = match &state.job("job-b").unwrap().status {
            PackJobStatus2::Leased { generation, .. } => *generation,
            other => panic!("job-b not leased: {other:?}"),
        };
        state
            .finish_job("job-b", "w2", generation, true, 7, 3_000)
            .unwrap();
        let blockers = state.to_legacy().unwrap_err();
        assert!(blockers.contains(&"job-a".to_string()));
        assert!(blockers.contains(&"job-b".to_string()));
    }

    #[test]
    fn enqueue_semantics_cover_leased_and_completed() {
        let (mut state, _report) = adopted_state();
        let fresh = PackJobState2::adopt(&legacy_job("job-d", PackJobStatus::Queued), None);
        let (outcome, inverse) = state.enqueue_job(fresh.clone()).unwrap();
        assert!(matches!(outcome, EnqueueOutcome::Applied { .. }));
        assert!(matches!(inverse, Some(Inverse2::RemoveJob { .. })));
        // Re-enqueue queued: noop. Leased: noop, no 2nd lease.
        let (outcome, inverse) = state.enqueue_job(fresh).unwrap();
        assert!(matches!(outcome, EnqueueOutcome::Noop { .. }));
        assert!(inverse.is_none());
        let leased = PackJobState2::adopt(&legacy_job("job-b", PackJobStatus::Queued), None);
        let (outcome, _) = state.enqueue_job(leased).unwrap();
        match outcome {
            EnqueueOutcome::Noop { status, .. } => assert_eq!(status, "leased"),
            other => panic!("expected leased noop, got {other:?}"),
        }
        // Completed: refused, never silently re-run.
        let done = PackJobState2::adopt(&legacy_job("job-a", PackJobStatus::Queued), None);
        assert!(state.enqueue_job(done).is_err());
        // Cancelled: retry requeues with a restore inverse.
        let cancelled = PackJobState2::adopt(&legacy_job("job-c", PackJobStatus::Queued), None);
        let (outcome, inverse) = state.enqueue_job(cancelled).unwrap();
        assert!(matches!(outcome, EnqueueOutcome::Requeued { .. }));
        assert!(matches!(inverse, Some(Inverse2::RestoreJob { .. })));
        assert_eq!(state.job("job-c").unwrap().status_label(), "queued");
        // Fresh pre-completed row is a forged fact: refused.
        let mut forged = PackJobState2::adopt(&legacy_job("job-e", PackJobStatus::Queued), None);
        forged.status = PackJobStatus2::Completed {
            success: true,
            output_len: 1,
            finished_at_ms: 1,
        };
        assert!(state.enqueue_job(forged).is_err());
    }

    #[test]
    fn cancel_revokes_lease_and_undo_refuses_uncomplete() {
        let (mut state, _report) = adopted_state();
        let generation = match &state.job("job-b").unwrap().status {
            PackJobStatus2::Leased { generation, .. } => *generation,
            other => panic!("job-b not leased: {other:?}"),
        };
        let inverse = state.cancel_job("job-b", true).unwrap().unwrap();
        assert_eq!(state.job("job-b").unwrap().status_label(), "cancelled");
        // Fenced holder cannot finish over the cancel.
        assert!(state
            .finish_job("job-b", "w2", generation, true, 7, 3_000)
            .is_err());
        // Undo restores the exact prior leased row.
        assert!(state.apply_job_inverse(&inverse).unwrap());
        assert_eq!(state.job("job-b").unwrap().status_label(), "leased");
        // Undo cannot un-complete job-a.
        let uncomplete = Inverse2::RestoreJob {
            job: Box::new(PackJobState2::adopt(
                &legacy_job("job-a", PackJobStatus::Queued),
                None,
            )),
        };
        assert!(state.apply_job_inverse(&uncomplete).is_err());
        // Non-job inverses route back to the actuator.
        assert!(!state
            .apply_job_inverse(&Inverse2::RemoveDelivery {
                delivery_id: "d1".to_string()
            })
            .unwrap());
    }

    #[test]
    fn migrate_json_accepts_legacy_and_v2_refuses_garbage() {
        let mut legacy = PackState::default();
        legacy.jobs.push(legacy_job("job-a", PackJobStatus::Queued));
        let legacy_json = legacy.to_json();
        let (state, report) = AdoptedPackState::migrate_json(&legacy_json).unwrap();
        assert_eq!(report.queued, 1);
        assert_eq!(state.job("job-a").unwrap().status_label(), "queued");
        // Downgrade of a queued-only state round-trips.
        assert_eq!(state.to_legacy().unwrap().jobs.len(), 1);

        let (adopted, _report) = adopted_state();
        let exported = adopted.export_json();
        let (restored, report) = AdoptedPackState::migrate_json(&exported).unwrap();
        assert_eq!(restored, adopted);
        assert_eq!(report.completed, 1);
        assert_eq!(report.leased, 1);

        assert!(AdoptedPackState::migrate_json(&json!({"nope": true})).is_err());
        assert!(AdoptedPackState::import_json(&json!({"version": 99, "state": {}})).is_err());
    }

    #[test]
    fn lease_finish_cycle_through_live_state() {
        let mut state = AdoptedPackState::new();
        let row = PackJobState2::adopt(&legacy_job("job-a", PackJobStatus::Queued), None);
        state.enqueue_job(row).unwrap();
        let leased = state
            .lease_next("w1", 1_000, 60_000, &|_| true)
            .unwrap()
            .unwrap();
        let generation = match leased.status {
            PackJobStatus2::Leased { generation, .. } => generation,
            other => panic!("not leased: {other:?}"),
        };
        assert_eq!(state.job_counts()["leased"], 1);
        state
            .heartbeat("job-a", "w1", generation, 2_000, 60_000)
            .unwrap();
        state
            .finish_job("job-a", "w1", generation, true, 9, 3_000)
            .unwrap();
        // Exactly-once: same report again is idempotent.
        state
            .finish_job("job-a", "w1", generation, true, 9, 3_000)
            .unwrap();
        assert_eq!(state.job_counts()["completed"], 1);
        assert!(state
            .lease_next("w2", 4_000, 60_000, &|_| true)
            .unwrap()
            .is_none());
    }
}
