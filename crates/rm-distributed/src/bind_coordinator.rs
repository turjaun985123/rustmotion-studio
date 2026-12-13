//! Host binding: coordinator leasing queued jobs
//! (Phase E writer 4; Plan 3 G06 job queue, G07 worker
//! fleet, G08 distributed render, G11 tenant scope).
//!
//! The server half of `bind_job_source`: a coordinator that
//! owns the queued-job table, leases jobs to registered
//! workers with fencing generations, renews/loses leases on
//! heartbeat, accepts exactly one terminal report per job,
//! and answers the binding protocol frames
//! ([`Coordinator::handle_frame`]) so a
//! `host_transport::Connection` on the coordinator side and
//! a `TransportJobSource` on the worker side speak the same
//! payloads. Every durable transition (submit, claim,
//! terminal report, cancel) is journaled through the
//! injected [`JournalSink`] **before** the in-memory state
//! changes, so a journal failure leaves the coordinator
//! exactly as it was and the caller sees the error — the
//! journal, not RAM, is the truth a restart replays.
//!
//! Leasing rules:
//!
//! - Claim picks the highest `priority_points` queued job,
//!   oldest submission first on ties (priority with aging
//!   fairness is `pipeline_queue`'s richer model; this
//!   binding is the concrete host consumer, not a second
//!   queue theory).
//! - A worker registered with a tenant only ever leases
//!   that tenant's jobs. An unscoped worker leases any
//!   tenant — that is the single-tenant local deployment,
//!   stated plainly rather than hidden.
//! - Every lease carries a monotonically increasing
//!   generation. Expiry, release, and cancel all fence the
//!   previous holder: a late report from a fenced worker is
//!   refused, never applied over the new owner's work.
//! - A terminal report is exactly-once: the same outcome
//!   re-reported is an idempotent success (at-least-once
//!   transport), a conflicting outcome is refused.
//! - Cancel of a leased job revokes the lease immediately
//!   and records whether verified artifacts must be
//!   preserved (the actuator cancel obligations); the job
//!   is never re-leased. Re-submitting a cancelled job id
//!   with the identical spec is the retry path and requeues
//!   it, mirroring `actuator_pipeline` semantics.
//!
//! Honesty boundaries: single-process coordinator state
//! with an injected journal; no socket listener loop, no
//! multi-coordinator consensus, no persistence of the
//! in-memory table beyond what journal replay reconstructs
//! (rebuilding this table from a replayed journal is
//! integrator work — `host_journal` recovery reports open
//! keys, it does not resurrect leases, and neither does
//! this module). Heartbeat/release append no journal
//! record because `RecordKind` has no such kind (see
//! `bind_job_source` module docs). Output bytes are held in
//! memory for the integrator to commit as artifacts;
//! artifact storage itself is `pipeline_artifacts` /
//! `host_journal` `ArtifactCommitted` territory.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bind_job_source::{
    BindReport, BindRequest, BindResponse, GrantedJob, JournalSink,
    BIND_PROTOCOL_VERSION,
};
use crate::exec_journal::RecordKind;
use crate::exec_transport::MessageKind;
use crate::host_worker::{ClaimedJob, HeartbeatOutcome};

/// One job offered to the coordinator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedJobSpec {
    pub job_id: String,
    pub tenant: String,
    pub kind: String,
    pub priority_points: u64,
    pub payload: Vec<u8>,
}

/// Lifecycle of one coordinator job. Terminal states keep
/// the outcome so duplicate reports can be judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoordinatorJobState {
    Queued,
    Leased {
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Completed {
        success: bool,
        output: Vec<u8>,
    },
    Cancelled {
        preserve_verified_artifacts: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    spec: QueuedJobSpec,
    state: CoordinatorJobState,
    /// Last lease generation issued for this job; fencing
    /// compares against this, never against wall time alone.
    generation: u64,
    attempts: u32,
    submit_seq: u64,
}

/// What a submit did, so retry/replay is distinguishable
/// from a fresh enqueue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitOutcome {
    Queued,
    /// Identical spec already queued/leased/completed.
    Duplicate,
    /// Identical spec re-submitted after cancel: requeued.
    RequeuedAfterCancel,
}

/// Point-in-time coordinator counts for logs/dashboards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CoordinatorCounts {
    pub queued: usize,
    pub leased: usize,
    pub completed: usize,
    pub cancelled: usize,
    pub workers: usize,
}

/// The coordinator. `J` is the injected journal (real:
/// `host_journal::JournalFileHost`).
pub struct Coordinator<J>
where
    J: JournalSink,
{
    journal: J,
    lease_ttl_ms: u64,
    jobs: Vec<Entry>,
    /// worker_id -> tenant scope (`None` = unscoped local).
    workers: BTreeMap<String, Option<String>>,
    next_submit_seq: u64,
}

impl<J> Coordinator<J>
where
    J: JournalSink,
{
    pub fn new(journal: J, lease_ttl_ms: u64) -> Result<Self, String> {
        if lease_ttl_ms == 0 {
            return Err("lease ttl must be > 0".to_string());
        }
        Ok(Self {
            journal,
            lease_ttl_ms,
            jobs: Vec::new(),
            workers: BTreeMap::new(),
            next_submit_seq: 1,
        })
    }

    pub fn journal(&self) -> &J {
        &self.journal
    }

    pub fn counts(&self) -> CoordinatorCounts {
        let mut counts = CoordinatorCounts {
            workers: self.workers.len(),
            ..CoordinatorCounts::default()
        };
        for entry in &self.jobs {
            match &entry.state {
                CoordinatorJobState::Queued => counts.queued += 1,
                CoordinatorJobState::Leased { .. } => counts.leased += 1,
                CoordinatorJobState::Completed { .. } => counts.completed += 1,
                CoordinatorJobState::Cancelled { .. } => counts.cancelled += 1,
            }
        }
        counts
    }

    pub fn job_state(&self, job_id: &str) -> Option<&CoordinatorJobState> {
        self.jobs
            .iter()
            .find(|entry| entry.spec.job_id == job_id)
            .map(|entry| &entry.state)
    }

    fn journal_json<T: Serialize>(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: &T,
    ) -> Result<u64, String> {
        let bytes =
            serde_json::to_vec(body).map_err(|e| format!("coordinator encode: {e}"))?;
        self.journal.append_record(kind, key, bytes)
    }

    /// Offer a job. Journaled `JobSubmitted` before it
    /// becomes claimable; identical re-submit is idempotent
    /// (or the requeue-after-cancel retry), a different spec
    /// under an existing id is refused.
    pub fn submit(&mut self, spec: QueuedJobSpec) -> Result<SubmitOutcome, String> {
        if spec.job_id.trim().is_empty() {
            return Err("job_id must not be empty".to_string());
        }
        if spec.tenant.trim().is_empty()
            || spec.tenant.contains('/')
            || spec.tenant.contains('\\')
        {
            return Err(format!("invalid job tenant '{}'", spec.tenant));
        }
        if spec.kind.trim().is_empty() {
            return Err("job kind must not be empty".to_string());
        }
        if let Some(index) = self
            .jobs
            .iter()
            .position(|entry| entry.spec.job_id == spec.job_id)
        {
            if self.jobs[index].spec != spec {
                return Err(format!(
                    "job '{}' already exists with a different spec",
                    spec.job_id
                ));
            }
            let cancelled = matches!(
                self.jobs[index].state,
                CoordinatorJobState::Cancelled { .. }
            );
            if !cancelled {
                return Ok(SubmitOutcome::Duplicate);
            }
            // Retry path: journal the resubmission, then
            // requeue. Generation is bumped so any
            // pre-cancel holder stays fenced.
            let body = serde_json::json!({
                "tenant": spec.tenant,
                "kind": spec.kind,
                "priority_points": spec.priority_points,
                "payload_len": spec.payload.len(),
                "retry_after_cancel": true,
            });
            self.journal_json(RecordKind::JobSubmitted, &spec.job_id, &body)?;
            self.jobs[index].generation += 1;
            self.jobs[index].state = CoordinatorJobState::Queued;
            return Ok(SubmitOutcome::RequeuedAfterCancel);
        }
        let body = serde_json::json!({
            "tenant": spec.tenant,
            "kind": spec.kind,
            "priority_points": spec.priority_points,
            "payload_len": spec.payload.len(),
            "retry_after_cancel": false,
        });
        self.journal_json(RecordKind::JobSubmitted, &spec.job_id, &body)?;
        let submit_seq = self.next_submit_seq;
        self.next_submit_seq += 1;
        self.jobs.push(Entry {
            spec,
            state: CoordinatorJobState::Queued,
            generation: 0,
            attempts: 0,
            submit_seq,
        });
        Ok(SubmitOutcome::Queued)
    }

    /// Cancel a job, revoking any live lease. Idempotent for
    /// an already-cancelled job; a completed job cannot be
    /// cancelled retroactively.
    pub fn cancel(
        &mut self,
        job_id: &str,
        preserve_verified_artifacts: bool,
    ) -> Result<(), String> {
        let entry = self
            .jobs
            .iter()
            .find(|entry| entry.spec.job_id == job_id)
            .ok_or_else(|| format!("cannot cancel unknown job '{job_id}'"))?;
        match &entry.state {
            CoordinatorJobState::Cancelled { .. } => return Ok(()),
            CoordinatorJobState::Completed { .. } => {
                return Err(format!("job '{job_id}' already completed"));
            }
            _ => {}
        }
        let body = serde_json::json!({
            "preserve_verified_artifacts": preserve_verified_artifacts,
        });
        self.journal_json(RecordKind::JobCancelled, job_id, &body)?;
        let entry = self
            .jobs
            .iter_mut()
            .find(|entry| entry.spec.job_id == job_id)
            .expect("entry checked above");
        entry.generation += 1;
        entry.state = CoordinatorJobState::Cancelled {
            preserve_verified_artifacts,
        };
        Ok(())
    }

    /// Register a worker, optionally tenant-scoped.
    /// Re-registering with the same scope is idempotent;
    /// changing scope under a live worker id is refused.
    pub fn register_worker(
        &mut self,
        worker_id: &str,
        tenant: Option<String>,
    ) -> Result<(), String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        if let Some(tenant) = &tenant {
            if tenant.trim().is_empty()
                || tenant.contains('/')
                || tenant.contains('\\')
            {
                return Err(format!("invalid worker tenant '{tenant}'"));
            }
        }
        match self.workers.get(worker_id) {
            Some(existing) if *existing == tenant => Ok(()),
            Some(_) => Err(format!(
                "worker '{worker_id}' already registered with a different tenant scope"
            )),
            None => {
                self.workers.insert(worker_id.to_string(), tenant);
                Ok(())
            }
        }
    }

    /// Requeue every lease expired at `now_ms`, fencing the
    /// previous holders. Returns the requeued job ids.
    pub fn expire_leases(&mut self, now_ms: u64) -> Vec<String> {
        let mut requeued = Vec::new();
        for entry in &mut self.jobs {
            let expired = matches!(
                &entry.state,
                CoordinatorJobState::Leased { lease_expires_ms, .. }
                    if *lease_expires_ms <= now_ms
            );
            if expired {
                entry.generation += 1;
                entry.state = CoordinatorJobState::Queued;
                requeued.push(entry.spec.job_id.clone());
            }
        }
        requeued
    }

    /// Lease the best queued job to a registered worker.
    /// `Ok(None)` = no eligible work right now.
    pub fn claim(
        &mut self,
        worker_id: &str,
        now_ms: u64,
    ) -> Result<Option<ClaimedJob>, String> {
        let tenant_scope = self
            .workers
            .get(worker_id)
            .cloned()
            .ok_or_else(|| format!("worker '{worker_id}' is not registered"))?;
        self.expire_leases(now_ms);
        let mut best: Option<usize> = None;
        for (index, entry) in self.jobs.iter().enumerate() {
            if entry.state != CoordinatorJobState::Queued {
                continue;
            }
            if let Some(tenant) = &tenant_scope {
                if &entry.spec.tenant != tenant {
                    continue;
                }
            }
            best = Some(match best {
                None => index,
                Some(current) => {
                    let challenger = &self.jobs[index];
                    let holder = &self.jobs[current];
                    if challenger.spec.priority_points > holder.spec.priority_points
                        || (challenger.spec.priority_points
                            == holder.spec.priority_points
                            && challenger.submit_seq < holder.submit_seq)
                    {
                        index
                    } else {
                        current
                    }
                }
            });
        }
        let Some(index) = best else {
            return Ok(None);
        };
        let lease_expires_ms = now_ms.saturating_add(self.lease_ttl_ms);
        let generation = self.jobs[index].generation + 1;
        let job_id = self.jobs[index].spec.job_id.clone();
        let body = serde_json::json!({
            "worker_id": worker_id,
            "generation": generation,
            "lease_expires_ms": lease_expires_ms,
        });
        // Journal before the lease exists in memory: a
        // journal failure grants nothing.
        self.journal_json(RecordKind::JobClaimed, &job_id, &body)?;
        let entry = &mut self.jobs[index];
        entry.generation = generation;
        entry.attempts += 1;
        entry.state = CoordinatorJobState::Leased {
            worker_id: worker_id.to_string(),
            generation,
            lease_expires_ms,
        };
        Ok(Some(ClaimedJob {
            job_id,
            lease_expires_ms,
            payload: entry.spec.payload.clone(),
        }))
    }

    /// Renew leases still held by this worker; everything
    /// else (expired, fenced, cancelled, unknown) is lost.
    pub fn heartbeat(
        &mut self,
        worker_id: &str,
        job_ids: &[String],
        now_ms: u64,
    ) -> Result<HeartbeatOutcome, String> {
        if !self.workers.contains_key(worker_id) {
            return Err(format!("worker '{worker_id}' is not registered"));
        }
        let mut renewed = Vec::new();
        let mut lost = Vec::new();
        for job_id in job_ids {
            let held = self.jobs.iter_mut().find(|entry| {
                entry.spec.job_id == *job_id
                    && matches!(
                        &entry.state,
                        CoordinatorJobState::Leased {
                            worker_id: holder,
                            lease_expires_ms,
                            ..
                        } if holder == worker_id && *lease_expires_ms > now_ms
                    )
            });
            match held {
                Some(entry) => {
                    let lease_expires_ms = now_ms.saturating_add(self.lease_ttl_ms);
                    if let CoordinatorJobState::Leased {
                        lease_expires_ms: expiry,
                        ..
                    } = &mut entry.state
                    {
                        *expiry = lease_expires_ms;
                    }
                    renewed.push((job_id.clone(), lease_expires_ms));
                }
                None => lost.push(job_id.clone()),
            }
        }
        Ok((renewed, lost))
    }

    /// Accept a terminal report from the current lease
    /// holder. Exactly-once: same outcome again is `Ok`,
    /// conflicting outcome or a fenced holder is refused.
    pub fn report(
        &mut self,
        worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
        now_ms: u64,
    ) -> Result<(), String> {
        let entry = self
            .jobs
            .iter()
            .find(|entry| entry.spec.job_id == job_id)
            .ok_or_else(|| format!("report for unknown job '{job_id}'"))?;
        match &entry.state {
            CoordinatorJobState::Completed {
                success: previous, ..
            } => {
                if *previous == success {
                    return Ok(());
                }
                return Err(format!(
                    "conflicting report for '{job_id}': completed success={previous}, \
                     now success={success}"
                ));
            }
            CoordinatorJobState::Cancelled { .. } => {
                return Err(format!(
                    "report for cancelled job '{job_id}' refused (lease revoked)"
                ));
            }
            CoordinatorJobState::Queued => {
                return Err(format!(
                    "report for unleased job '{job_id}' refused"
                ));
            }
            CoordinatorJobState::Leased {
                worker_id: holder,
                lease_expires_ms,
                ..
            } => {
                if holder != worker_id {
                    return Err(format!(
                        "report for '{job_id}' from '{worker_id}' refused: \
                         leased to '{holder}'"
                    ));
                }
                if *lease_expires_ms <= now_ms {
                    return Err(format!(
                        "report for '{job_id}' refused: lease expired at \
                         {lease_expires_ms} (now {now_ms})"
                    ));
                }
            }
        }
        let kind = if success {
            RecordKind::JobCompleted
        } else {
            RecordKind::JobFailed
        };
        let body = serde_json::json!({
            "worker_id": worker_id,
            "success": success,
            "output_len": output.len(),
        });
        self.journal_json(kind, job_id, &body)?;
        let entry = self
            .jobs
            .iter_mut()
            .find(|entry| entry.spec.job_id == job_id)
            .expect("entry checked above");
        entry.state = CoordinatorJobState::Completed {
            success,
            output: output.to_vec(),
        };
        Ok(())
    }

    /// Release leases held by this worker back to the queue,
    /// fencing the releaser. Returns released job ids;
    /// jobs not held by this worker are untouched.
    pub fn release(
        &mut self,
        worker_id: &str,
        job_ids: &[String],
    ) -> Result<Vec<String>, String> {
        if !self.workers.contains_key(worker_id) {
            return Err(format!("worker '{worker_id}' is not registered"));
        }
        let mut released = Vec::new();
        for job_id in job_ids {
            if let Some(entry) = self.jobs.iter_mut().find(|entry| {
                entry.spec.job_id == *job_id
                    && matches!(
                        &entry.state,
                        CoordinatorJobState::Leased { worker_id: holder, .. }
                            if holder == worker_id
                    )
            }) {
                entry.generation += 1;
                entry.state = CoordinatorJobState::Queued;
                released.push(job_id.clone());
            }
        }
        Ok(released)
    }

    /// Answer one binding-protocol frame. Returns the
    /// response frame to send back, or `Err` for a malformed
    /// frame that cannot be answered (bad JSON, wrong
    /// version, unexpected kind). Coordinator refusals are
    /// `granted: false` responses, not errors, so the worker
    /// sees the reason.
    pub fn handle_frame(
        &mut self,
        kind: MessageKind,
        payload: &[u8],
        now_ms: u64,
    ) -> Result<Option<(MessageKind, Vec<u8>)>, String> {
        match kind {
            MessageKind::ClaimRequest => {
                let request: BindRequest = serde_json::from_slice(payload)
                    .map_err(|e| format!("bind request decode: {e}"))?;
                if request.version != BIND_PROTOCOL_VERSION {
                    return Err(format!(
                        "bind request version {} != {BIND_PROTOCOL_VERSION}",
                        request.version
                    ));
                }
                let response = self.dispatch_request(&request, now_ms);
                let bytes = serde_json::to_vec(&response)
                    .map_err(|e| format!("bind response encode: {e}"))?;
                Ok(Some((MessageKind::ClaimGrant, bytes)))
            }
            MessageKind::ResultReport => {
                let report: BindReport = serde_json::from_slice(payload)
                    .map_err(|e| format!("bind report decode: {e}"))?;
                if report.version != BIND_PROTOCOL_VERSION {
                    return Err(format!(
                        "bind report version {} != {BIND_PROTOCOL_VERSION}",
                        report.version
                    ));
                }
                let response = match self.report(
                    &report.worker_id,
                    &report.job_id,
                    report.success,
                    &report.output,
                    now_ms,
                ) {
                    Ok(()) => BindResponse::granted(
                        report.request_id,
                        "report",
                        &report.worker_id,
                    ),
                    Err(error) => BindResponse::refused(
                        report.request_id,
                        "report",
                        &report.worker_id,
                        Some(error),
                    ),
                };
                let bytes = serde_json::to_vec(&response)
                    .map_err(|e| format!("bind response encode: {e}"))?;
                Ok(Some((MessageKind::ClaimGrant, bytes)))
            }
            other => Err(format!(
                "coordinator does not accept {other:?} frames from workers"
            )),
        }
    }

    fn dispatch_request(&mut self, request: &BindRequest, now_ms: u64) -> BindResponse {
        let refused = |error: String| {
            BindResponse::refused(
                request.request_id,
                &request.op,
                &request.worker_id,
                Some(error),
            )
        };
        match request.op.as_str() {
            "register" => match self
                .register_worker(&request.worker_id, request.tenant.clone())
            {
                Ok(()) => BindResponse::granted(
                    request.request_id,
                    "register",
                    &request.worker_id,
                ),
                Err(error) => refused(error),
            },
            "claim" => match self.claim(&request.worker_id, now_ms) {
                Ok(Some(job)) => {
                    let mut response = BindResponse::granted(
                        request.request_id,
                        "claim",
                        &request.worker_id,
                    );
                    response.job = Some(GrantedJob {
                        job_id: job.job_id,
                        lease_expires_ms: job.lease_expires_ms,
                        payload: job.payload,
                    });
                    response
                }
                Ok(None) => BindResponse::refused(
                    request.request_id,
                    "claim",
                    &request.worker_id,
                    None,
                ),
                Err(error) => refused(error),
            },
            "heartbeat" => match self.heartbeat(
                &request.worker_id,
                &request.job_ids,
                now_ms,
            ) {
                Ok((renewed, lost)) => {
                    let mut response = BindResponse::granted(
                        request.request_id,
                        "heartbeat",
                        &request.worker_id,
                    );
                    response.renewed = renewed;
                    response.lost = lost;
                    response
                }
                Err(error) => refused(error),
            },
            "release" => match self.release(&request.worker_id, &request.job_ids) {
                Ok(released) => {
                    let mut response = BindResponse::granted(
                        request.request_id,
                        "release",
                        &request.worker_id,
                    );
                    response.released = released;
                    response
                }
                Err(error) => refused(error),
            },
            other => refused(format!("unknown bind op '{other}'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeJournal {
        records: Vec<(RecordKind, String)>,
        fail_next: bool,
    }

    impl JournalSink for FakeJournal {
        fn append_record(
            &mut self,
            kind: RecordKind,
            key: &str,
            _body: Vec<u8>,
        ) -> Result<u64, String> {
            if self.fail_next {
                self.fail_next = false;
                return Err("disk full (injected)".to_string());
            }
            self.records.push((kind, key.to_string()));
            Ok(self.records.len() as u64)
        }
    }

    fn spec(job_id: &str, tenant: &str, priority_points: u64) -> QueuedJobSpec {
        QueuedJobSpec {
            job_id: job_id.to_string(),
            tenant: tenant.to_string(),
            kind: "render".to_string(),
            priority_points,
            payload: format!("payload-{job_id}").into_bytes(),
        }
    }

    fn coordinator() -> Coordinator<FakeJournal> {
        Coordinator::new(FakeJournal::default(), 60_000).unwrap()
    }

    #[test]
    fn claim_picks_priority_then_oldest_and_journals_transitions() {
        let mut coord = coordinator();
        coord.submit(spec("job-low", "studio-a", 100)).unwrap();
        coord.submit(spec("job-high", "studio-a", 200)).unwrap();
        coord.submit(spec("job-high-2", "studio-a", 200)).unwrap();
        coord
            .register_worker("worker-1", Some("studio-a".to_string()))
            .unwrap();
        let first = coord.claim("worker-1", 1_000).unwrap().unwrap();
        assert_eq!(first.job_id, "job-high");
        assert_eq!(first.lease_expires_ms, 61_000);
        let second = coord.claim("worker-1", 1_000).unwrap().unwrap();
        assert_eq!(second.job_id, "job-high-2");
        coord
            .report("worker-1", "job-high", true, b"out", 2_000)
            .unwrap();
        assert_eq!(
            coord.journal.records,
            vec![
                (RecordKind::JobSubmitted, "job-low".to_string()),
                (RecordKind::JobSubmitted, "job-high".to_string()),
                (RecordKind::JobSubmitted, "job-high-2".to_string()),
                (RecordKind::JobClaimed, "job-high".to_string()),
                (RecordKind::JobClaimed, "job-high-2".to_string()),
                (RecordKind::JobCompleted, "job-high".to_string()),
            ]
        );
        let counts = coord.counts();
        assert_eq!(counts.queued, 1);
        assert_eq!(counts.leased, 1);
        assert_eq!(counts.completed, 1);
    }

    #[test]
    fn tenant_scoped_worker_never_leases_other_tenant() {
        let mut coord = coordinator();
        coord.submit(spec("job-b", "studio-b", 400)).unwrap();
        coord.submit(spec("job-a", "studio-a", 0)).unwrap();
        coord
            .register_worker("worker-a", Some("studio-a".to_string()))
            .unwrap();
        let job = coord.claim("worker-a", 0).unwrap().unwrap();
        assert_eq!(job.job_id, "job-a");
        assert!(coord.claim("worker-a", 0).unwrap().is_none());
        // Unscoped local worker may lease the remaining job.
        coord.register_worker("worker-local", None).unwrap();
        assert_eq!(
            coord.claim("worker-local", 0).unwrap().unwrap().job_id,
            "job-b"
        );
        // Scope change under a live id is refused.
        assert!(coord
            .register_worker("worker-a", Some("studio-b".to_string()))
            .is_err());
    }

    #[test]
    fn expiry_fences_old_holder_and_heartbeat_renews() {
        let mut coord = coordinator();
        coord.submit(spec("job-1", "t", 100)).unwrap();
        coord.register_worker("worker-1", None).unwrap();
        coord.register_worker("worker-2", None).unwrap();
        coord.claim("worker-1", 0).unwrap();
        let (renewed, lost) =
            coord.heartbeat("worker-1", &["job-1".to_string()], 30_000).unwrap();
        assert_eq!(renewed, vec![("job-1".to_string(), 90_000)]);
        assert!(lost.is_empty());
        // Past the renewed expiry the lease is reclaimable
        // and the old holder is fenced out of reporting.
        let reclaimed = coord.claim("worker-2", 90_001).unwrap().unwrap();
        assert_eq!(reclaimed.job_id, "job-1");
        assert!(coord
            .report("worker-1", "job-1", true, b"late", 90_002)
            .is_err());
        let (_, lost) =
            coord.heartbeat("worker-1", &["job-1".to_string()], 90_002).unwrap();
        assert_eq!(lost, vec!["job-1".to_string()]);
        coord
            .report("worker-2", "job-1", true, b"done", 90_003)
            .unwrap();
    }

    #[test]
    fn report_exactly_once_and_cancel_revokes_lease() {
        let mut coord = coordinator();
        coord.submit(spec("job-1", "t", 100)).unwrap();
        coord.submit(spec("job-2", "t", 100)).unwrap();
        coord.register_worker("worker-1", None).unwrap();
        coord.claim("worker-1", 0).unwrap();
        coord.report("worker-1", "job-1", true, b"o", 1).unwrap();
        // Same outcome again: idempotent. Conflicting: refused.
        coord.report("worker-1", "job-1", true, b"o", 2).unwrap();
        assert!(coord.report("worker-1", "job-1", false, b"", 2).is_err());
        assert!(coord.cancel("job-1", true).is_err());

        coord.claim("worker-1", 3).unwrap();
        coord.cancel("job-2", true).unwrap();
        assert_eq!(
            coord.job_state("job-2"),
            Some(&CoordinatorJobState::Cancelled {
                preserve_verified_artifacts: true
            })
        );
        assert!(coord.report("worker-1", "job-2", true, b"o", 4).is_err());
        // Retry: identical resubmit after cancel requeues.
        assert_eq!(
            coord.submit(spec("job-2", "t", 100)).unwrap(),
            SubmitOutcome::RequeuedAfterCancel
        );
        assert_eq!(
            coord.claim("worker-1", 5).unwrap().unwrap().job_id,
            "job-2"
        );
    }

    #[test]
    fn duplicate_and_conflicting_submit_and_journal_failure_atomicity() {
        let mut coord = coordinator();
        assert_eq!(
            coord.submit(spec("job-1", "t", 100)).unwrap(),
            SubmitOutcome::Queued
        );
        assert_eq!(
            coord.submit(spec("job-1", "t", 100)).unwrap(),
            SubmitOutcome::Duplicate
        );
        assert!(coord.submit(spec("job-1", "t", 999)).is_err());
        // Journal failure on submit: job never becomes visible.
        coord.journal.fail_next = true;
        assert!(coord.submit(spec("job-2", "t", 100)).is_err());
        assert!(coord.job_state("job-2").is_none());
        // Journal failure on claim: nothing is leased.
        coord.register_worker("worker-1", None).unwrap();
        coord.journal.fail_next = true;
        assert!(coord.claim("worker-1", 0).is_err());
        assert_eq!(
            coord.job_state("job-1"),
            Some(&CoordinatorJobState::Queued)
        );
        // Journal failure on report: job stays leased.
        coord.claim("worker-1", 0).unwrap();
        coord.journal.fail_next = true;
        assert!(coord.report("worker-1", "job-1", true, b"o", 1).is_err());
        assert!(matches!(
            coord.job_state("job-1"),
            Some(CoordinatorJobState::Leased { .. })
        ));
    }

    #[test]
    fn handle_frame_round_trip_and_refusals() {
        let mut coord = coordinator();
        coord.submit(spec("job-1", "studio-a", 100)).unwrap();
        let request = |id: u64, op: &str, job_ids: Vec<String>| {
            serde_json::to_vec(&BindRequest {
                version: BIND_PROTOCOL_VERSION,
                request_id: id,
                op: op.to_string(),
                worker_id: "worker-1".to_string(),
                tenant: Some("studio-a".to_string()),
                job_ids,
            })
            .unwrap()
        };
        let answer = |coord: &mut Coordinator<FakeJournal>,
                      kind: MessageKind,
                      payload: &[u8],
                      now: u64|
         -> BindResponse {
            let (kind, bytes) = coord.handle_frame(kind, payload, now).unwrap().unwrap();
            assert_eq!(kind, MessageKind::ClaimGrant);
            serde_json::from_slice(&bytes).unwrap()
        };
        let response = answer(
            &mut coord,
            MessageKind::ClaimRequest,
            &request(1, "register", Vec::new()),
            0,
        );
        assert!(response.granted);
        let response = answer(
            &mut coord,
            MessageKind::ClaimRequest,
            &request(2, "claim", Vec::new()),
            0,
        );
        assert!(response.granted);
        assert_eq!(response.job.unwrap().job_id, "job-1");
        let report = serde_json::to_vec(&BindReport {
            version: BIND_PROTOCOL_VERSION,
            request_id: 3,
            worker_id: "worker-1".to_string(),
            job_id: "job-1".to_string(),
            success: true,
            output: b"frames".to_vec(),
        })
        .unwrap();
        let response = answer(&mut coord, MessageKind::ResultReport, &report, 10);
        assert!(response.granted);
        assert_eq!(response.op, "report");
        // Unknown op is a granted=false refusal with a reason.
        let response = answer(
            &mut coord,
            MessageKind::ClaimRequest,
            &request(4, "explode", Vec::new()),
            10,
        );
        assert!(!response.granted);
        assert!(response.error.unwrap().contains("unknown bind op"));
        // Malformed / unexpected frames are errors.
        assert!(coord
            .handle_frame(MessageKind::ClaimRequest, b"not json", 0)
            .is_err());
        assert!(coord
            .handle_frame(MessageKind::Heartbeat, b"{}", 0)
            .is_err());
    }

    #[test]
    fn release_requeues_and_fences_releaser() {
        let mut coord = coordinator();
        coord.submit(spec("job-1", "t", 100)).unwrap();
        coord.register_worker("worker-1", None).unwrap();
        coord.register_worker("worker-2", None).unwrap();
        coord.claim("worker-1", 0).unwrap();
        // Another worker cannot release worker-1's lease.
        assert!(coord
            .release("worker-2", &["job-1".to_string()])
            .unwrap()
            .is_empty());
        assert_eq!(
            coord.release("worker-1", &["job-1".to_string()]).unwrap(),
            vec!["job-1".to_string()]
        );
        assert!(coord.report("worker-1", "job-1", true, b"", 1).is_err());
        assert_eq!(
            coord.claim("worker-2", 1).unwrap().unwrap().job_id,
            "job-1"
        );
        assert!(coord.claim("ghost", 1).is_err());
    }
}
