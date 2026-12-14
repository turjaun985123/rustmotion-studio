//! Phase G adoption model: `Coordinator::restore`
//! (Plan 2 WS16 RM-1751/RM-1754/RM-1774; Plan 3 G06 job
//! queue, G08 distributed render, G14 backup/recovery,
//! D18 undo/recovery, D39 backup).
//!
//! Phase F (`bind2_journal_rebuild`) folds a replayed
//! journal into a `RebuiltCoordinator` and seeds only the
//! provably-queued jobs through the public API, because
//! `Coordinator` has no restore constructor: leased,
//! completed, and cancelled jobs were reported as seed
//! skips. Phase F's ledger left "`Coordinator::restore`
//! for leased/completed/cancelled jobs" as host adoption.
//!
//! This module is that constructor's semantics, as a
//! standalone restored table the integrator can move
//! into `bind_coordinator` (its `Entry` is private, so a
//! new-files slice cannot construct it directly):
//!
//! - [`restore_coordinator`] validates the rebuilt table
//!   before trusting it: duplicate job ids, payload
//!   length mismatches, a lease generation below the
//!   fencing floor, and quarantined records (refused by
//!   default; `allow_quarantined` restores the clean
//!   subset and reports what was left out). Nothing is
//!   invented: a queued job whose payload bytes were not
//!   resolved restores as *blocked* — visible in counts,
//!   never claimable, claimable only after
//!   [`RestoredCoordinator::resolve_payload`] supplies
//!   bytes of exactly the journaled length.
//! - Leased jobs restore with holder, generation, and
//!   expiry intact. The holder re-registers (worker
//!   registrations are not journaled) and may heartbeat
//!   or report; everyone else is fenced. A lease already
//!   expired at the injected `now_ms` requeues with a
//!   fencing bump, exactly as `expire_leases` would.
//! - Completed jobs restore as terminal facts with
//!   `output_len` only — the journal never carried output
//!   bytes. A duplicate report is judged by
//!   success + output length; a conflicting report is
//!   refused. Cancelled jobs restore cancelled with
//!   their preserve obligation; re-submitting the
//!   identical spec is the retry path, as in the live
//!   coordinator.
//! - Every post-restore mutation journals before it
//!   changes memory, through the same injected
//!   [`JournalSink`] and record bodies as
//!   `bind_coordinator`, so a second restart replays one
//!   continuous journal. Restore itself journals nothing:
//!   the records it folded are already the truth.
//!
//! Honesty boundary: this is a parallel table, not yet
//! `Coordinator` itself. The integrator edit is to add
//! `Coordinator::restore(rebuilt, journal, ttl, now_ms)`
//! constructing its private entries from
//! [`RestorePlan::entries`] (or to adopt this type as the
//! coordinator's storage), then point `host worker
//! status`/restart at restore instead of seed. Until
//! then, unverified until CI runs the tests.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::bind2_journal_rebuild::{RebuiltCoordinator, RebuiltState};
use crate::bind_coordinator::{CoordinatorCounts, QueuedJobSpec, SubmitOutcome};
use crate::bind_job_source::JournalSink;
use crate::exec_journal::RecordKind;
use crate::host_worker::{ClaimedJob, HeartbeatOutcome};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RestoreOptions {
    /// Restore the clean subset despite quarantined
    /// records, reporting them. Default refuses: a
    /// journal the rebuild could not fully fold is an
    /// operator decision, not a silent partial restore.
    pub allow_quarantined: bool,
    /// Leases expiring at or before this requeue fenced.
    /// `None` keeps leases exactly as journaled.
    pub now_ms: Option<u64>,
}

/// One restored table entry: the exact fields the
/// integrator copies into `bind_coordinator::Entry`,
/// plus the restore-only facts (blocked payload,
/// completed output length) the live entry must learn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoredEntry {
    pub job_id: String,
    pub tenant: String,
    pub kind: String,
    pub priority_points: u64,
    pub payload_len: usize,
    #[serde(skip)]
    pub payload: Option<Vec<u8>>,
    pub state: RestoredState,
    /// Fencing floor: next lease generation is this + 1.
    pub generation: u64,
    pub attempts: u32,
    pub submit_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoredState {
    Queued,
    Leased {
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Completed {
        success: bool,
        /// Journaled length; bytes live in artifact
        /// storage, never invented here.
        output_len: usize,
        /// Bytes reported after restore, when a duplicate
        /// report supplied them. `None` for a job that
        /// completed before the restart.
        #[serde(skip)]
        output: Option<Vec<u8>>,
    },
    Cancelled {
        preserve_verified_artifacts: bool,
    },
}

impl RestoredEntry {
    /// Claimable = queued with payload bytes present.
    pub fn claimable(&self) -> bool {
        matches!(self.state, RestoredState::Queued) && self.payload.is_some()
    }

    pub fn blocked(&self) -> bool {
        matches!(self.state, RestoredState::Queued) && self.payload.is_none()
    }
}

/// Validated restore input plus the report of what
/// restore will and will not bring back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RestorePlan {
    pub entries: Vec<RestoredEntry>,
    pub expired_leases_requeued: Vec<String>,
    pub blocked_payloads: Vec<String>,
    pub quarantined_left_out: Vec<String>,
}

impl RestorePlan {
    pub fn counts(&self) -> CoordinatorCounts {
        let mut counts = CoordinatorCounts::default();
        for entry in &self.entries {
            match entry.state {
                RestoredState::Queued => counts.queued += 1,
                RestoredState::Leased { .. } => counts.leased += 1,
                RestoredState::Completed { .. } => counts.completed += 1,
                RestoredState::Cancelled { .. } => counts.cancelled += 1,
            }
        }
        counts
    }
}

/// Validate a rebuilt table into a restore plan. Pure:
/// no journal, no clock beyond `options.now_ms`.
pub fn plan_restore(
    rebuilt: &RebuiltCoordinator,
    options: RestoreOptions,
) -> Result<RestorePlan, String> {
    if !rebuilt.quarantined.is_empty() && !options.allow_quarantined {
        let first = &rebuilt.quarantined[0];
        return Err(format!(
            "restore refused: {} quarantined journal record(s), first seq {} \
             {} '{}': {}; pass allow_quarantined to restore the clean subset",
            rebuilt.quarantined.len(),
            first.seq,
            first.kind,
            first.key,
            first.reason
        ));
    }
    let mut plan = RestorePlan {
        quarantined_left_out: rebuilt
            .quarantined
            .iter()
            .map(|record| {
                format!(
                    "seq {} {} '{}': {}",
                    record.seq, record.kind, record.key, record.reason
                )
            })
            .collect(),
        ..RestorePlan::default()
    };
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for job in &rebuilt.jobs {
        if !seen.insert(job.job_id.as_str()) {
            return Err(format!(
                "restore refused: duplicate job id '{}' in rebuilt table",
                job.job_id
            ));
        }
        if job.job_id.trim().is_empty() || job.tenant.trim().is_empty() {
            return Err(format!(
                "restore refused: job '{}' has empty id or tenant",
                job.job_id
            ));
        }
        if let Some(payload) = &job.payload {
            if payload.len() != job.payload_len {
                return Err(format!(
                    "restore refused: job '{}' payload is {} bytes, journal \
                     recorded {}",
                    job.job_id,
                    payload.len(),
                    job.payload_len
                ));
            }
        }
        let mut state = match &job.state {
            RebuiltState::Queued => RestoredState::Queued,
            RebuiltState::Leased {
                worker_id,
                generation,
                lease_expires_ms,
            } => {
                if *generation > job.generation {
                    return Err(format!(
                        "restore refused: job '{}' lease generation {generation} \
                         exceeds fencing floor {}",
                        job.job_id, job.generation
                    ));
                }
                if worker_id.trim().is_empty() {
                    return Err(format!(
                        "restore refused: job '{}' leased to an empty worker id",
                        job.job_id
                    ));
                }
                RestoredState::Leased {
                    worker_id: worker_id.clone(),
                    generation: *generation,
                    lease_expires_ms: *lease_expires_ms,
                }
            }
            RebuiltState::Completed {
                success,
                output_len,
            } => RestoredState::Completed {
                success: *success,
                output_len: *output_len,
                output: None,
            },
            RebuiltState::Cancelled {
                preserve_verified_artifacts,
            } => RestoredState::Cancelled {
                preserve_verified_artifacts: *preserve_verified_artifacts,
            },
        };
        let mut generation = job.generation;
        if let (
            Some(now_ms),
            RestoredState::Leased {
                lease_expires_ms, ..
            },
        ) = (options.now_ms, &state)
        {
            if *lease_expires_ms <= now_ms {
                generation += 1;
                state = RestoredState::Queued;
                plan.expired_leases_requeued.push(job.job_id.clone());
            }
        }
        let entry = RestoredEntry {
            job_id: job.job_id.clone(),
            tenant: job.tenant.clone(),
            kind: job.kind.clone(),
            priority_points: job.priority_points,
            payload_len: job.payload_len,
            payload: job.payload.clone(),
            state,
            generation,
            attempts: job.attempts,
            submit_seq: job.submit_seq,
        };
        if entry.blocked() {
            plan.blocked_payloads.push(entry.job_id.clone());
        }
        plan.entries.push(entry);
    }
    // Submission order is claim tie-break order; keep the
    // plan sorted by it regardless of rebuilt order.
    plan.entries.sort_by_key(|entry| entry.submit_seq);
    Ok(plan)
}

/// The restored coordinator table. Semantics mirror
/// `bind_coordinator::Coordinator` (see module docs for
/// the three restore-only differences: blocked payloads,
/// output-length-only completion, no journaling of the
/// restore itself).
pub struct RestoredCoordinator<J>
where
    J: JournalSink,
{
    journal: J,
    lease_ttl_ms: u64,
    entries: Vec<RestoredEntry>,
    workers: BTreeMap<String, Option<String>>,
    next_submit_seq: u64,
    pub plan_report: RestorePlan,
}

impl<J> RestoredCoordinator<J>
where
    J: JournalSink,
{
    pub fn restore(
        rebuilt: &RebuiltCoordinator,
        journal: J,
        lease_ttl_ms: u64,
        options: RestoreOptions,
    ) -> Result<Self, String> {
        if lease_ttl_ms == 0 {
            return Err("lease ttl must be > 0".to_string());
        }
        let plan = plan_restore(rebuilt, options)?;
        let next_submit_seq = plan
            .entries
            .iter()
            .map(|entry| entry.submit_seq)
            .max()
            .unwrap_or(0)
            + 1;
        Ok(Self {
            journal,
            lease_ttl_ms,
            entries: plan.entries.clone(),
            workers: BTreeMap::new(),
            next_submit_seq,
            plan_report: plan,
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
        for entry in &self.entries {
            match entry.state {
                RestoredState::Queued => counts.queued += 1,
                RestoredState::Leased { .. } => counts.leased += 1,
                RestoredState::Completed { .. } => counts.completed += 1,
                RestoredState::Cancelled { .. } => counts.cancelled += 1,
            }
        }
        counts
    }

    pub fn entry(&self, job_id: &str) -> Option<&RestoredEntry> {
        self.entries.iter().find(|entry| entry.job_id == job_id)
    }

    fn entry_mut(&mut self, job_id: &str) -> Result<&mut RestoredEntry, String> {
        self.entries
            .iter_mut()
            .find(|entry| entry.job_id == job_id)
            .ok_or_else(|| format!("unknown job '{job_id}'"))
    }

    fn journal_json<T: Serialize>(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: &T,
    ) -> Result<u64, String> {
        let bytes = serde_json::to_vec(body).map_err(|e| format!("restore encode: {e}"))?;
        self.journal.append_record(kind, key, bytes)
    }

    /// Supply payload bytes for a blocked queued job.
    /// Length must match the journal exactly; supplying
    /// bytes for a job that already has them is refused
    /// unless identical.
    pub fn resolve_payload(&mut self, job_id: &str, payload: Vec<u8>) -> Result<(), String> {
        let entry = self.entry_mut(job_id)?;
        if payload.len() != entry.payload_len {
            return Err(format!(
                "payload for '{job_id}' is {} bytes, journal recorded {}",
                payload.len(),
                entry.payload_len
            ));
        }
        match &entry.payload {
            Some(existing) if *existing != payload => Err(format!(
                "job '{job_id}' already has different payload bytes"
            )),
            Some(_) => Ok(()),
            None => {
                entry.payload = Some(payload);
                Ok(())
            }
        }
    }

    pub fn register_worker(
        &mut self,
        worker_id: &str,
        tenant: Option<String>,
    ) -> Result<(), String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        if let Some(tenant) = &tenant {
            if tenant.trim().is_empty() || tenant.contains('/') || tenant.contains('\\') {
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

    pub fn expire_leases(&mut self, now_ms: u64) -> Vec<String> {
        let mut requeued = Vec::new();
        for entry in &mut self.entries {
            let expired = matches!(
                &entry.state,
                RestoredState::Leased {
                    lease_expires_ms, ..
                } if *lease_expires_ms <= now_ms
            );
            if expired {
                entry.generation += 1;
                entry.state = RestoredState::Queued;
                requeued.push(entry.job_id.clone());
            }
        }
        requeued
    }

    /// Lease the best claimable job. Blocked jobs
    /// (payload unresolved) are skipped, never leased
    /// with invented bytes.
    pub fn claim(&mut self, worker_id: &str, now_ms: u64) -> Result<Option<ClaimedJob>, String> {
        let tenant_scope = self
            .workers
            .get(worker_id)
            .cloned()
            .ok_or_else(|| format!("worker '{worker_id}' is not registered"))?;
        self.expire_leases(now_ms);
        let mut best: Option<usize> = None;
        for (index, entry) in self.entries.iter().enumerate() {
            if !entry.claimable() {
                continue;
            }
            if let Some(tenant) = &tenant_scope {
                if &entry.tenant != tenant {
                    continue;
                }
            }
            best = Some(match best {
                None => index,
                Some(current) => {
                    let challenger = &self.entries[index];
                    let holder = &self.entries[current];
                    if challenger.priority_points > holder.priority_points
                        || (challenger.priority_points == holder.priority_points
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
        let generation = self.entries[index].generation + 1;
        let job_id = self.entries[index].job_id.clone();
        let body = serde_json::json!({
            "worker_id": worker_id,
            "generation": generation,
            "lease_expires_ms": lease_expires_ms,
        });
        self.journal_json(RecordKind::JobClaimed, &job_id, &body)?;
        let entry = &mut self.entries[index];
        entry.generation = generation;
        entry.attempts += 1;
        entry.state = RestoredState::Leased {
            worker_id: worker_id.to_string(),
            generation,
            lease_expires_ms,
        };
        Ok(Some(ClaimedJob {
            job_id,
            lease_expires_ms,
            payload: entry.payload.clone().unwrap_or_default(),
        }))
    }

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
            let held = self.entries.iter_mut().find(|entry| {
                &entry.job_id == job_id
                    && matches!(
                        &entry.state,
                        RestoredState::Leased {
                            worker_id: holder,
                            lease_expires_ms,
                            ..
                        } if holder == worker_id && *lease_expires_ms > now_ms
                    )
            });
            match held {
                Some(entry) => {
                    let lease_expires_ms = now_ms.saturating_add(self.lease_ttl_ms);
                    if let RestoredState::Leased {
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

    /// Terminal report. Restored-completed jobs judge a
    /// duplicate by success + output length (bytes were
    /// never journaled); leased jobs require the current
    /// holder inside its lease.
    pub fn report(
        &mut self,
        worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
        now_ms: u64,
    ) -> Result<(), String> {
        let entry = self
            .entry(job_id)
            .ok_or_else(|| format!("report for unknown job '{job_id}'"))?;
        match &entry.state {
            RestoredState::Completed {
                success: previous,
                output_len,
                ..
            } => {
                if *previous == success && *output_len == output.len() {
                    return Ok(());
                }
                return Err(format!(
                    "conflicting report for '{job_id}': completed \
                     success={previous} output_len={output_len}, now \
                     success={success} output_len={}",
                    output.len()
                ));
            }
            RestoredState::Cancelled { .. } => {
                return Err(format!(
                    "report for cancelled job '{job_id}' refused (lease revoked)"
                ));
            }
            RestoredState::Queued => {
                return Err(format!("report for unleased job '{job_id}' refused"));
            }
            RestoredState::Leased {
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
        let entry = self.entry_mut(job_id)?;
        entry.state = RestoredState::Completed {
            success,
            output_len: output.len(),
            output: Some(output.to_vec()),
        };
        Ok(())
    }

    pub fn cancel(
        &mut self,
        job_id: &str,
        preserve_verified_artifacts: bool,
    ) -> Result<(), String> {
        let entry = self
            .entry(job_id)
            .ok_or_else(|| format!("cannot cancel unknown job '{job_id}'"))?;
        match &entry.state {
            RestoredState::Cancelled { .. } => return Ok(()),
            RestoredState::Completed { .. } => {
                return Err(format!("job '{job_id}' already completed"));
            }
            _ => {}
        }
        let body = serde_json::json!({
            "preserve_verified_artifacts": preserve_verified_artifacts,
        });
        self.journal_json(RecordKind::JobCancelled, job_id, &body)?;
        let entry = self.entry_mut(job_id)?;
        entry.generation += 1;
        entry.state = RestoredState::Cancelled {
            preserve_verified_artifacts,
        };
        Ok(())
    }

    /// Submit after restore, with live-coordinator
    /// semantics: identical spec is a duplicate, identical
    /// spec after cancel requeues (retry), a different
    /// spec under an existing id is refused. A restored
    /// job whose payload is still blocked compares by
    /// tenant/kind/priority/payload_len, so a resubmit
    /// with the real bytes both proves identity and
    /// unblocks it.
    pub fn submit(&mut self, spec: QueuedJobSpec) -> Result<SubmitOutcome, String> {
        if spec.job_id.trim().is_empty() {
            return Err("job_id must not be empty".to_string());
        }
        if spec.tenant.trim().is_empty() || spec.tenant.contains('/') || spec.tenant.contains('\\')
        {
            return Err(format!("invalid job tenant '{}'", spec.tenant));
        }
        if spec.kind.trim().is_empty() {
            return Err("job kind must not be empty".to_string());
        }
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.job_id == spec.job_id)
        {
            let entry = &self.entries[index];
            let identical = entry.tenant == spec.tenant
                && entry.kind == spec.kind
                && entry.priority_points == spec.priority_points
                && entry.payload_len == spec.payload.len()
                && entry
                    .payload
                    .as_ref()
                    .is_none_or(|payload| *payload == spec.payload);
            if !identical {
                return Err(format!(
                    "job '{}' already exists with a different spec",
                    spec.job_id
                ));
            }
            let cancelled = matches!(entry.state, RestoredState::Cancelled { .. });
            if !cancelled {
                if self.entries[index].payload.is_none() {
                    self.entries[index].payload = Some(spec.payload);
                }
                return Ok(SubmitOutcome::Duplicate);
            }
            let body = serde_json::json!({
                "tenant": spec.tenant,
                "kind": spec.kind,
                "priority_points": spec.priority_points,
                "payload_len": spec.payload.len(),
                "retry_after_cancel": true,
            });
            self.journal_json(RecordKind::JobSubmitted, &spec.job_id, &body)?;
            let entry = &mut self.entries[index];
            entry.payload = Some(spec.payload);
            entry.generation += 1;
            entry.state = RestoredState::Queued;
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
        self.entries.push(RestoredEntry {
            job_id: spec.job_id,
            tenant: spec.tenant,
            kind: spec.kind,
            priority_points: spec.priority_points,
            payload_len: spec.payload.len(),
            payload: Some(spec.payload),
            state: RestoredState::Queued,
            generation: 0,
            attempts: 0,
            submit_seq,
        });
        Ok(SubmitOutcome::Queued)
    }

    pub fn release(&mut self, worker_id: &str, job_ids: &[String]) -> Result<Vec<String>, String> {
        if !self.workers.contains_key(worker_id) {
            return Err(format!("worker '{worker_id}' is not registered"));
        }
        let mut released = Vec::new();
        for job_id in job_ids {
            if let Some(entry) = self.entries.iter_mut().find(|entry| {
                &entry.job_id == job_id
                    && matches!(
                        &entry.state,
                        RestoredState::Leased { worker_id: holder, .. }
                            if holder == worker_id
                    )
            }) {
                entry.generation += 1;
                entry.state = RestoredState::Queued;
                released.push(job_id.clone());
            }
        }
        Ok(released)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind2_journal_rebuild::{
        rebuild_coordinator, QuarantinedRecord, RebuildOptions, RebuiltJob,
    };
    use crate::bind_coordinator::Coordinator;
    use crate::exec_journal::{journal_header, replay, JournalRecord};

    #[derive(Default)]
    struct RecordingJournal {
        records: Vec<(RecordKind, String, Vec<u8>)>,
        fail: bool,
    }

    impl JournalSink for RecordingJournal {
        fn append_record(
            &mut self,
            kind: RecordKind,
            key: &str,
            body: Vec<u8>,
        ) -> Result<u64, String> {
            if self.fail {
                return Err("journal unavailable".to_string());
            }
            self.records.push((kind, key.to_string(), body));
            Ok(self.records.len() as u64)
        }
    }

    fn rebuilt_job(
        job_id: &str,
        state: RebuiltState,
        payload: Option<&[u8]>,
        submit_seq: u64,
    ) -> RebuiltJob {
        RebuiltJob {
            job_id: job_id.to_string(),
            tenant: "t".to_string(),
            kind: "render".to_string(),
            priority_points: 100,
            payload_len: payload.map_or(3, |bytes| bytes.len()),
            payload: payload.map(|bytes| bytes.to_vec()),
            state,
            generation: 1,
            attempts: 1,
            submit_seq,
            last_record_seq: submit_seq,
        }
    }

    fn rebuilt(jobs: Vec<RebuiltJob>) -> RebuiltCoordinator {
        RebuiltCoordinator {
            jobs,
            ..RebuiltCoordinator::default()
        }
    }

    #[test]
    fn restore_brings_back_all_four_states() {
        let table = rebuilt(vec![
            rebuilt_job("queued", RebuiltState::Queued, Some(b"abc"), 1),
            rebuilt_job(
                "leased",
                RebuiltState::Leased {
                    worker_id: "w1".to_string(),
                    generation: 1,
                    lease_expires_ms: 60_000,
                },
                Some(b"abc"),
                2,
            ),
            rebuilt_job(
                "done",
                RebuiltState::Completed {
                    success: true,
                    output_len: 4,
                },
                Some(b"abc"),
                3,
            ),
            rebuilt_job(
                "axed",
                RebuiltState::Cancelled {
                    preserve_verified_artifacts: true,
                },
                Some(b"abc"),
                4,
            ),
        ]);
        let mut restored = RestoredCoordinator::restore(
            &table,
            RecordingJournal::default(),
            5_000,
            RestoreOptions {
                now_ms: Some(1_000),
                ..RestoreOptions::default()
            },
        )
        .unwrap();
        let counts = restored.counts();
        assert_eq!(
            (
                counts.queued,
                counts.leased,
                counts.completed,
                counts.cancelled
            ),
            (1, 1, 1, 1)
        );
        // Restore journals nothing.
        assert!(restored.journal().records.is_empty());
        // The restored holder re-registers and reports.
        restored.register_worker("w1", None).unwrap();
        restored.register_worker("w2", None).unwrap();
        assert!(restored
            .report("w2", "leased", true, b"out", 2_000)
            .is_err());
        restored
            .report("w1", "leased", true, b"out", 2_000)
            .unwrap();
        // Duplicate report on a pre-restart completion is
        // judged by success + length.
        restored.report("w9", "done", true, b"1234", 2_000).unwrap();
        assert!(restored.report("w9", "done", true, b"123", 2_000).is_err());
        assert!(restored
            .report("w9", "done", false, b"1234", 2_000)
            .is_err());
        // Cancelled restores cancelled; identical resubmit retries.
        let outcome = restored
            .submit(QueuedJobSpec {
                job_id: "axed".to_string(),
                tenant: "t".to_string(),
                kind: "render".to_string(),
                priority_points: 100,
                payload: b"abc".to_vec(),
            })
            .unwrap();
        assert_eq!(outcome, SubmitOutcome::RequeuedAfterCancel);
        // Queued job claims with its real payload.
        let claimed = restored.claim("w2", 3_000).unwrap().unwrap();
        assert_eq!(claimed.payload, b"abc".to_vec());
    }

    #[test]
    fn blocked_payload_is_visible_never_claimable_until_resolved() {
        let table = rebuilt(vec![rebuilt_job("j1", RebuiltState::Queued, None, 1)]);
        let mut restored = RestoredCoordinator::restore(
            &table,
            RecordingJournal::default(),
            5_000,
            RestoreOptions::default(),
        )
        .unwrap();
        assert_eq!(
            restored.plan_report.blocked_payloads,
            vec!["j1".to_string()]
        );
        restored.register_worker("w1", None).unwrap();
        assert!(restored.claim("w1", 1_000).unwrap().is_none());
        // Wrong length refused; exact length unblocks.
        assert!(restored.resolve_payload("j1", b"ab".to_vec()).is_err());
        restored.resolve_payload("j1", b"abc".to_vec()).unwrap();
        let claimed = restored.claim("w1", 1_000).unwrap().unwrap();
        assert_eq!(claimed.job_id, "j1");
    }

    #[test]
    fn expired_lease_requeues_fenced_at_restore() {
        let table = rebuilt(vec![rebuilt_job(
            "j1",
            RebuiltState::Leased {
                worker_id: "w1".to_string(),
                generation: 1,
                lease_expires_ms: 500,
            },
            Some(b"abc"),
            1,
        )]);
        let mut restored = RestoredCoordinator::restore(
            &table,
            RecordingJournal::default(),
            5_000,
            RestoreOptions {
                now_ms: Some(1_000),
                ..RestoreOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            restored.plan_report.expired_leases_requeued,
            vec!["j1".to_string()]
        );
        restored.register_worker("w1", None).unwrap();
        restored.register_worker("w2", None).unwrap();
        // Old holder's report is refused; new claim fences it.
        assert!(restored.report("w1", "j1", true, b"x", 1_100).is_err());
        let claimed = restored.claim("w2", 1_100).unwrap().unwrap();
        assert_eq!(claimed.job_id, "j1");
        assert!(restored.entry("j1").unwrap().generation > 1);
    }

    #[test]
    fn quarantine_refused_by_default_reported_when_allowed() {
        let mut table = rebuilt(vec![rebuilt_job(
            "j1",
            RebuiltState::Queued,
            Some(b"abc"),
            1,
        )]);
        table.quarantined.push(QuarantinedRecord {
            seq: 9,
            kind: "job_claimed".to_string(),
            key: "ghost".to_string(),
            reason: "claim of unknown job".to_string(),
        });
        let refused = plan_restore(&table, RestoreOptions::default()).unwrap_err();
        assert!(refused.contains("quarantined"), "error was: {refused}");
        let plan = plan_restore(
            &table,
            RestoreOptions {
                allow_quarantined: true,
                ..RestoreOptions::default()
            },
        )
        .unwrap();
        assert_eq!(plan.entries.len(), 1);
        assert_eq!(plan.quarantined_left_out.len(), 1);
    }

    #[test]
    fn journal_failure_blocks_post_restore_mutation() {
        let table = rebuilt(vec![rebuilt_job(
            "j1",
            RebuiltState::Queued,
            Some(b"abc"),
            1,
        )]);
        let mut restored = RestoredCoordinator::restore(
            &table,
            RecordingJournal {
                records: Vec::new(),
                fail: true,
            },
            5_000,
            RestoreOptions::default(),
        )
        .unwrap();
        restored.register_worker("w1", None).unwrap();
        assert!(restored.claim("w1", 1_000).is_err());
        // No lease was granted in memory either.
        assert!(matches!(
            restored.entry("j1").unwrap().state,
            RestoredState::Queued
        ));
        assert!(restored.cancel("j1", true).is_err());
        assert!(matches!(
            restored.entry("j1").unwrap().state,
            RestoredState::Queued
        ));
    }

    #[test]
    fn restore_from_real_journal_replay_round_trip() {
        // Drive a live coordinator, journal its records,
        // rebuild, restore, and continue: the full restart
        // path Phase F could only seed.
        let mut coordinator = Coordinator::new(RecordingJournal::default(), 60_000).unwrap();
        coordinator.register_worker("w1", None).unwrap();
        for job_id in ["a", "b", "c"] {
            coordinator
                .submit(QueuedJobSpec {
                    job_id: job_id.to_string(),
                    tenant: "t".to_string(),
                    kind: "render".to_string(),
                    priority_points: 100,
                    payload: b"abc".to_vec(),
                })
                .unwrap();
        }
        let claimed = coordinator.claim("w1", 1_000).unwrap().unwrap();
        coordinator
            .report("w1", &claimed.job_id, true, b"done", 2_000)
            .unwrap();
        let leased = coordinator.claim("w1", 2_000).unwrap().unwrap();
        coordinator.cancel("c", true).unwrap();

        // Encode the recorded journal as real journal bytes.
        let mut bytes = journal_header();
        let mut prev_hash = 0u64;
        for (index, (kind, key, body)) in coordinator.journal().records.iter().enumerate() {
            let record = JournalRecord::new(index as u64 + 1, *kind, key, body.clone(), prev_hash);
            prev_hash = record.hash;
            bytes.extend_from_slice(&record.encode().unwrap());
        }
        let replayed = replay(&bytes).unwrap();
        let rebuilt_table = rebuild_coordinator(
            &replayed,
            RebuildOptions {
                strict: true,
                now_ms: Some(3_000),
            },
            &mut |_job_id, _len| Some(b"abc".to_vec()),
        )
        .unwrap();
        let mut restored = RestoredCoordinator::restore(
            &rebuilt_table,
            RecordingJournal::default(),
            60_000,
            RestoreOptions {
                now_ms: Some(3_000),
                ..RestoreOptions::default()
            },
        )
        .unwrap();
        let counts = restored.counts();
        assert_eq!(
            (
                counts.queued,
                counts.leased,
                counts.completed,
                counts.cancelled
            ),
            (0, 1, 1, 1)
        );
        // The pre-restart holder finishes its restored lease.
        restored.register_worker("w1", None).unwrap();
        restored
            .report("w1", &leased.job_id, true, b"fin", 4_000)
            .unwrap();
        assert_eq!(restored.counts().completed, 2);
    }
}
