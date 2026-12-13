//! Phase D writer 2: pipeline pack actuators (`enqueue_job`,
//! `cancel_job`). Jobs land in session state as `Queued` for a
//! worker host to lease; cancelling records the lease-revocation
//! and artifact-preservation obligations. No job is claimed to
//! have run, and cancelling an unknown job refuses (the Phase C
//! panel translation recorded cancels for any id).

use serde_json::{json, Value};

use crate::actuator_common::{
    blocked, effect_obj, opt_str, opt_u64, req_bool, req_str, req_u64, EffectActuation, Inverse,
    PackJobState, PackJobStatus, PackState,
};
use crate::cmdpack_common::plan_digest;
use crate::SessionResult;

const JOB_KINDS: &[&str] = &["render", "export", "preview", "finish", "custom"];

fn priority_points(priority: &str) -> SessionResult<u64> {
    match priority {
        "low" => Ok(0),
        "normal" => Ok(100),
        "high" => Ok(200),
        "urgent" => Ok(400),
        other => Err(blocked(format!("unknown job priority '{other}'"))),
    }
}

pub fn enqueue_job(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["job", "dedupe_key"])?;
    let dedupe_key = req_str(obj, "dedupe_key")?.to_string();
    let job = obj
        .get("job")
        .ok_or_else(|| blocked("enqueue_job effect is missing its job"))?;
    // The dedupe key is the handler's digest of the job; a
    // mismatch means the recorded plan was altered.
    if plan_digest(std::slice::from_ref(job)) != dedupe_key {
        return Err(blocked("enqueue_job dedupe_key does not match its job"));
    }
    let job_obj = job
        .as_object()
        .ok_or_else(|| blocked("enqueue_job job must be an object"))?;
    for key in job_obj.keys() {
        if !matches!(
            key.as_str(),
            "kind"
                | "start_frame"
                | "end_frame"
                | "frame_count"
                | "priority"
                | "priority_points"
                | "tenant"
                | "project"
        ) {
            return Err(blocked(format!("job carries unknown field '{key}'")));
        }
    }
    let kind = req_str(job_obj, "kind")?;
    if !JOB_KINDS.contains(&kind) {
        return Err(blocked(format!("unknown job kind '{kind}'")));
    }
    let start_frame = req_u64(job_obj, "start_frame")?;
    let end_frame = opt_u64(job_obj, "end_frame")?;
    if let Some(end) = end_frame {
        if end <= start_frame {
            return Err(blocked("job end_frame must be greater than start_frame"));
        }
    }
    let frame_count = opt_u64(job_obj, "frame_count")?;
    if frame_count != end_frame.map(|end| end - start_frame) {
        return Err(blocked("job frame_count does not match its frame range"));
    }
    let priority = req_str(job_obj, "priority")?;
    let points = req_u64(job_obj, "priority_points")?;
    if points != priority_points(priority)? {
        return Err(blocked("job priority_points does not match its priority"));
    }
    let tenant = req_str(job_obj, "tenant")?;
    if tenant.contains('/') || tenant.contains('\\') {
        return Err(blocked("job tenant must not contain path separators"));
    }
    let project = opt_str(job_obj, "project")?.map(str::to_string);
    let job_id = format!("pack-job-{dedupe_key}");

    if let Some(existing) = state.jobs.iter_mut().find(|j| j.job_id == job_id) {
        return match existing.status {
            PackJobStatus::Queued => Ok(EffectActuation::noop(
                "enqueue_job",
                json!({"job_id": job_id, "status": "queued", "reason": "already queued"}),
                Inverse::RestoreJob {
                    job: Box::new(existing.clone()),
                },
            )),
            // Re-enqueueing a cancelled job is the retry path:
            // the same dedupe key requeues it and clears the
            // cancel obligations.
            PackJobStatus::Cancelled => {
                let prior = existing.clone();
                existing.status = PackJobStatus::Queued;
                existing.revoke_leases = false;
                existing.preserve_verified_artifacts = false;
                Ok(EffectActuation::applied(
                    "enqueue_job",
                    json!({"job_id": job_id, "status": "queued", "requeued": true}),
                    Inverse::RestoreJob {
                        job: Box::new(prior),
                    },
                ))
            }
        };
    }
    state.jobs.push(PackJobState {
        job_id: job_id.clone(),
        dedupe_key,
        kind: kind.to_string(),
        start_frame,
        end_frame,
        priority: priority.to_string(),
        priority_points: points,
        tenant: tenant.to_string(),
        project,
        status: PackJobStatus::Queued,
        revoke_leases: false,
        preserve_verified_artifacts: false,
    });
    Ok(EffectActuation::applied(
        "enqueue_job",
        json!({"job_id": job_id, "status": "queued"}),
        Inverse::RemoveJob { job_id },
    ))
}

pub fn cancel_job(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(
        effect,
        &["job_id", "revoke_leases", "preserve_verified_artifacts"],
    )?;
    let job_id = req_str(obj, "job_id")?.to_string();
    let revoke_leases = req_bool(obj, "revoke_leases")?;
    let preserve = req_bool(obj, "preserve_verified_artifacts")?;
    let job = state
        .jobs
        .iter_mut()
        .find(|j| j.job_id == job_id)
        .ok_or_else(|| {
            blocked(format!(
                "cannot cancel unknown pack job '{job_id}'; enqueue it first (ids are pack-job-<dedupe_key>)"
            ))
        })?;
    if job.status == PackJobStatus::Cancelled {
        return Ok(EffectActuation::noop(
            "cancel_job",
            json!({"job_id": job_id, "status": "cancelled", "reason": "already cancelled"}),
            Inverse::RestoreJob {
                job: Box::new(job.clone()),
            },
        ));
    }
    let prior = job.clone();
    job.status = PackJobStatus::Cancelled;
    job.revoke_leases = revoke_leases;
    job.preserve_verified_artifacts = preserve;
    Ok(EffectActuation::applied(
        "cancel_job",
        json!({
            "job_id": job_id,
            "status": "cancelled",
            "revoke_leases": revoke_leases,
            "preserve_verified_artifacts": preserve,
        }),
        Inverse::RestoreJob {
                        job: Box::new(prior),
                    },
    ))
}

#[cfg(test)]
mod tests {
    use crate::actuator_common::test_support::record_for;
    use crate::actuator_common::{apply_record, commit_undo, PackJobStatus, PackState};
    use serde_json::json;

    #[test]
    fn enqueue_cancel_retry_cycle() {
        let enqueue = record_for(
            "pipeline_job_apply",
            json!({"kind": "render", "start_frame": 0, "end_frame": 90, "priority": "high"}),
        );
        let mut state = PackState::default();
        let out = apply_record(&mut state, &enqueue, None).unwrap();
        let job_id = out.outcomes[0].detail["job_id"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(job_id.starts_with("pack-job-"));
        assert_eq!(state.jobs[0].status, PackJobStatus::Queued);

        let cancel = record_for("pipeline_job_cancel_apply", json!({"job_id": job_id}));
        apply_record(&mut state, &cancel, None).unwrap();
        assert_eq!(state.jobs[0].status, PackJobStatus::Cancelled);
        assert!(state.jobs[0].revoke_leases);
        assert!(state.jobs[0].preserve_verified_artifacts);

        // Undo restores the queued job and clears obligations.
        commit_undo(&mut state).unwrap();
        assert_eq!(state.jobs[0].status, PackJobStatus::Queued);
    }

    #[test]
    fn reenqueue_cancelled_job_requeues() {
        // The retry dispatch produces the identical plan
        // digest; actuation must still requeue.
        let enqueue = record_for("pipeline_job_apply", json!({"kind": "export"}));
        let mut state = PackState::default();
        let out = apply_record(&mut state, &enqueue, None).unwrap();
        let job_id = out.outcomes[0].detail["job_id"]
            .as_str()
            .unwrap()
            .to_string();
        let cancel = record_for("pipeline_job_cancel_apply", json!({"job_id": job_id}));
        apply_record(&mut state, &cancel, None).unwrap();
        // Same enqueue record again after the cancel is the
        // retry path: state-aware duplicate handling requeues
        // instead of swallowing it as a replay duplicate.
        let again = apply_record(&mut state, &enqueue, None).unwrap();
        assert!(!again.duplicate);
        assert_eq!(again.outcomes[0].detail["requeued"], json!(true));
        assert_eq!(state.jobs[0].status, PackJobStatus::Queued);
        assert!(!state.jobs[0].revoke_leases);
        // And the same cancel record cancels the requeued job.
        let recancel = apply_record(&mut state, &cancel, None).unwrap();
        assert!(!recancel.duplicate);
        assert_eq!(state.jobs[0].status, PackJobStatus::Cancelled);
    }

    #[test]
    fn cancel_unknown_job_blocks() {
        let cancel = record_for(
            "pipeline_job_cancel_apply",
            json!({"job_id": "pack-job-nope"}),
        );
        let mut state = PackState::default();
        let err = apply_record(&mut state, &cancel, None).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
        assert_eq!(state, PackState::default());
    }
}
