//! Phase G adoption model: `PackJobStatus2` inside pack
//! job state (Plan 2 WS16 RM-1751/RM-1754/RM-1764; Plan 3
//! G06 job queue, G07 worker fleet, D20 migration).
//!
//! Phase F (`bind2_pack_job_status`) specified the status
//! enum and an overlay `StatusBook`; Phase F's ledger left
//! "`PackJobStatus2` inside `PackJobState`" as host
//! adoption. This module is that adoption, written as new
//! types so the integrator's edit to `actuator_common` is
//! a mechanical substitution, not a design session:
//!
//! - [`PackJobState2`] is `PackJobState` with
//!   `status: PackJobStatus2`. Every other field keeps its
//!   name and type, so `Inverse::RestoreJob { job }`
//!   becomes `RestoreJob { job: Box<PackJobState2> }` and
//!   serde rows stay readable (legacy `"queued"` /
//!   `"cancelled"` strings migrate via
//!   [`migrate_job_row`]).
//! - [`AdoptedJobBook`] owns the adopted rows and is the
//!   only mutator: lease / heartbeat / finish / release /
//!   cancel / requeue-after-cancel, each validated against
//!   `PackJobStatus2::can_transition_to` plus fencing
//!   (generation never repeats for a job, a stale holder
//!   can never finish over a new lease). This replaces the
//!   Phase E split where `PackState` said `Queued` forever
//!   and `LeaseBook` held the truth on the side.
//! - [`AdoptionInverse`] is the undo vocabulary the
//!   actuator needs after adoption: undoing an enqueue
//!   removes the row, undoing a cancel restores the exact
//!   prior row (including a live lease), and undoing a
//!   lease/finish is refused unless the caller names the
//!   fencing generation it is unwinding — undo must not
//!   resurrect a job a worker already completed.
//! - [`AdoptionEvent`] + [`replay_events`] is the journal
//!   leg: every book mutation can be recorded as a
//!   versioned event; replay folds events in order,
//!   duplicate terminal events are idempotent, and an
//!   illegal or out-of-order event is reported with its
//!   index instead of being silently applied.
//! - [`downgrade_rows`] is the honest exit: rows in
//!   `Leased`/`Completed` have no legacy representation,
//!   so downgrading a book that contains any is refused
//!   with the blocking job ids, never a silent requeue.
//!
//! Honesty boundary: nothing here edits `PackState`,
//! `actuator_pipeline`, or session dispatch. Wiring is:
//! swap the field type, point `enqueue_job`/`cancel_job`
//! at the book, retire `LeaseBook`/`StatusBook` reads in
//! favour of the row status, and replay adoption events
//! from the session journal. Until then this is a tested
//! specification, unverified until CI runs it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actuator_common::{PackJobState, PackJobStatus, PackState};
use crate::bind2_pack_job_status::{PackJobStatus2, StatusBook};
use crate::bind_worker_lease::LeaseBook;

pub const PACK_JOB_ADOPTION_VERSION: u32 = 1;

/// `PackJobState` after adoption: identical fields, status
/// is the Phase F `PackJobStatus2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackJobState2 {
    pub job_id: String,
    pub dedupe_key: String,
    pub kind: String,
    pub start_frame: u64,
    pub end_frame: Option<u64>,
    pub priority: String,
    pub priority_points: u64,
    pub tenant: String,
    pub project: Option<String>,
    pub status: PackJobStatus2,
    pub revoke_leases: bool,
    pub preserve_verified_artifacts: bool,
}

impl PackJobState2 {
    /// Adopt one legacy row, taking its status from the
    /// overlay book when the book knows more than the row
    /// (leased/completed), else from the row itself.
    pub fn adopt(row: &PackJobState, overlay: Option<&PackJobStatus2>) -> Self {
        let status = overlay.cloned().unwrap_or_else(|| {
            PackJobStatus2::from_legacy(row.status, row.preserve_verified_artifacts)
        });
        Self {
            job_id: row.job_id.clone(),
            dedupe_key: row.dedupe_key.clone(),
            kind: row.kind.clone(),
            start_frame: row.start_frame,
            end_frame: row.end_frame,
            priority: row.priority.clone(),
            priority_points: row.priority_points,
            tenant: row.tenant.clone(),
            project: row.project.clone(),
            status,
            revoke_leases: row.revoke_leases,
            preserve_verified_artifacts: row.preserve_verified_artifacts,
        }
    }

    /// Legacy row, or `None` when the status cannot be
    /// represented (leased/completed). See module docs.
    pub fn to_legacy(&self) -> Option<PackJobState> {
        Some(PackJobState {
            job_id: self.job_id.clone(),
            dedupe_key: self.dedupe_key.clone(),
            kind: self.kind.clone(),
            start_frame: self.start_frame,
            end_frame: self.end_frame,
            priority: self.priority.clone(),
            priority_points: self.priority_points,
            tenant: self.tenant.clone(),
            project: self.project.clone(),
            status: self.status.to_legacy()?,
            revoke_leases: self.revoke_leases,
            preserve_verified_artifacts: self.preserve_verified_artifacts,
        })
    }

    pub fn status_label(&self) -> &'static str {
        match &self.status {
            PackJobStatus2::Queued => "queued",
            PackJobStatus2::Leased { .. } => "leased",
            PackJobStatus2::Completed { .. } => "completed",
            PackJobStatus2::Cancelled { .. } => "cancelled",
        }
    }
}

/// Migrate one stored JSON job row. Accepts both the
/// legacy shape (`"status": "queued"`) and the adopted
/// shape (`"status": {"state": "leased", …}`); anything
/// else is an error naming the job when possible.
pub fn migrate_job_row(value: &Value) -> Result<PackJobState2, String> {
    if let Ok(row) = serde_json::from_value::<PackJobState2>(value.clone()) {
        return Ok(row);
    }
    let legacy: PackJobState = serde_json::from_value(value.clone())
        .map_err(|e| format!("pack job row is neither v1 nor v2 shape: {e}"))?;
    Ok(PackJobState2::adopt(&legacy, None))
}

/// What adopting a whole `PackState` did, for the ledger
/// and for operator logs. Conflicts are the overlay's,
/// carried through, not resolved by guessing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdoptionReport {
    pub adopted: usize,
    pub queued: usize,
    pub leased: usize,
    pub completed: usize,
    pub cancelled: usize,
    /// Completed facts whose row had vanished from
    /// `PackState` (undo of enqueue after finish). The
    /// fact is kept in the book as a tombstone row so a
    /// duplicate report stays idempotent; it is never
    /// leasable.
    pub tombstones: Vec<String>,
    pub conflicts: Vec<String>,
}

/// Undo vocabulary after adoption. Mirrors the job arms
/// of `actuator_common::Inverse` with adopted rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AdoptionInverse {
    RemoveJob { job_id: String },
    RestoreJob { job: Box<PackJobState2> },
}

/// One journaled adoption mutation. Versioned so replay
/// can refuse a future shape instead of misreading it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum AdoptionEvent {
    Enqueued { job: Box<PackJobState2> },
    Leased {
        job_id: String,
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Heartbeat {
        job_id: String,
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Released {
        job_id: String,
        worker_id: String,
        generation: u64,
    },
    Finished {
        job_id: String,
        worker_id: String,
        generation: u64,
        success: bool,
        output_len: usize,
        finished_at_ms: u64,
    },
    Cancelled {
        job_id: String,
        preserve_verified_artifacts: bool,
    },
    RequeuedAfterCancel { job_id: String },
}

/// The adopted job table. Rows keep `PackState` order;
/// generations are kept per job after leases end so a
/// fencing generation is never reissued.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdoptedJobBook {
    jobs: Vec<PackJobState2>,
    generations: BTreeMap<String, u64>,
}

impl AdoptedJobBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adopt every job in `state`, deriving leased /
    /// completed status from the Phase E/F books. This is
    /// the one-time migration the integrator runs at
    /// session load; after it, the rows are the truth.
    pub fn adopt_state(state: &PackState, leases: &LeaseBook) -> (Self, AdoptionReport) {
        let mut overlay = StatusBook::new();
        let conflicts = overlay.sync_from(state, leases);
        let mut book = Self::new();
        let mut report = AdoptionReport {
            conflicts: conflicts
                .iter()
                .map(|c| format!("{}: {} ({})", c.job_id, c.kind, c.detail))
                .collect(),
            ..AdoptionReport::default()
        };
        for row in &state.jobs {
            let adopted = PackJobState2::adopt(row, overlay.status_for(&row.job_id));
            if let PackJobStatus2::Leased { generation, .. } = &adopted.status {
                book.generations.insert(row.job_id.clone(), *generation);
            }
            book.jobs.push(adopted);
        }
        // Completed tombstones: overlay facts with no row.
        // The overlay snapshot is the only enumeration the
        // Phase F book exposes, so read it back.
        if let Some(statuses) = overlay
            .export_json()
            .get("statuses")
            .and_then(Value::as_object)
        {
            for (job_id, status) in statuses {
                if book.job(job_id).is_some() {
                    continue;
                }
                let Ok(status) =
                    serde_json::from_value::<PackJobStatus2>(status.clone())
                else {
                    continue;
                };
                if matches!(status, PackJobStatus2::Completed { .. }) {
                    report.tombstones.push(job_id.clone());
                    book.jobs.push(PackJobState2 {
                        job_id: job_id.clone(),
                        dedupe_key: job_id.clone(),
                        kind: "tombstone".to_string(),
                        start_frame: 0,
                        end_frame: None,
                        priority: "normal".to_string(),
                        priority_points: 0,
                        tenant: String::new(),
                        project: None,
                        status,
                        revoke_leases: false,
                        preserve_verified_artifacts: true,
                    });
                }
            }
        }
        report.adopted = book.jobs.len();
        for job in &book.jobs {
            match job.status_label() {
                "queued" => report.queued += 1,
                "leased" => report.leased += 1,
                "completed" => report.completed += 1,
                _ => report.cancelled += 1,
            }
        }
        (book, report)
    }

    pub fn jobs(&self) -> &[PackJobState2] {
        &self.jobs
    }

    pub fn job(&self, job_id: &str) -> Option<&PackJobState2> {
        self.jobs.iter().find(|job| job.job_id == job_id)
    }

    fn job_mut(&mut self, job_id: &str) -> Result<&mut PackJobState2, String> {
        self.jobs
            .iter_mut()
            .find(|job| job.job_id == job_id)
            .ok_or_else(|| format!("unknown pack job '{job_id}'"))
    }

    /// Enqueue a fresh adopted row. Duplicate id with an
    /// identical row is idempotent; a different row under
    /// an existing id is refused. Returns the undo
    /// inverse when a row was actually added.
    pub fn enqueue(
        &mut self,
        job: PackJobState2,
    ) -> Result<Option<AdoptionInverse>, String> {
        if job.job_id.trim().is_empty() {
            return Err("job_id must not be empty".to_string());
        }
        if let Some(existing) = self.job(&job.job_id) {
            if *existing == job {
                return Ok(None);
            }
            return Err(format!(
                "job '{}' already exists with a different row",
                job.job_id
            ));
        }
        let inverse = AdoptionInverse::RemoveJob {
            job_id: job.job_id.clone(),
        };
        self.jobs.push(job);
        Ok(Some(inverse))
    }

    /// Lease the best queued job (priority, then row
    /// order) to a worker. `Ok(None)` = no eligible work.
    /// Tenant/kind filtering stays with the caller, as in
    /// `LeaseBook::lease_next`'s filter argument; here the
    /// filter is a predicate so adoption does not fork
    /// the filter type.
    pub fn lease_next(
        &mut self,
        worker_id: &str,
        now_ms: u64,
        ttl_ms: u64,
        accepts: &dyn Fn(&PackJobState2) -> bool,
    ) -> Result<Option<PackJobState2>, String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        if ttl_ms == 0 {
            return Err("lease ttl must be > 0".to_string());
        }
        self.expire(now_ms);
        let mut best: Option<usize> = None;
        for (index, job) in self.jobs.iter().enumerate() {
            if !job.status.is_leasable() || !accepts(job) {
                continue;
            }
            best = Some(match best {
                None => index,
                Some(current)
                    if job.priority_points > self.jobs[current].priority_points =>
                {
                    index
                }
                Some(current) => current,
            });
        }
        let Some(index) = best else {
            return Ok(None);
        };
        let job_id = self.jobs[index].job_id.clone();
        let generation = self.generations.get(&job_id).copied().unwrap_or(0) + 1;
        self.generations.insert(job_id, generation);
        let job = &mut self.jobs[index];
        job.status = PackJobStatus2::Leased {
            worker_id: worker_id.to_string(),
            generation,
            lease_expires_ms: now_ms.saturating_add(ttl_ms),
        };
        job.revoke_leases = false;
        Ok(Some(job.clone()))
    }

    /// Requeue leases expired at `now_ms`, fencing the
    /// holders. Returns the requeued job ids.
    pub fn expire(&mut self, now_ms: u64) -> Vec<String> {
        let mut requeued = Vec::new();
        for job in &mut self.jobs {
            let expired = matches!(
                &job.status,
                PackJobStatus2::Leased {
                    lease_expires_ms, ..
                } if *lease_expires_ms <= now_ms
            );
            if expired {
                job.status = PackJobStatus2::Queued;
                requeued.push(job.job_id.clone());
            }
        }
        requeued
    }

    fn check_holder(
        &self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
    ) -> Result<(), String> {
        let job = self
            .job(job_id)
            .ok_or_else(|| format!("unknown pack job '{job_id}'"))?;
        match &job.status {
            PackJobStatus2::Leased {
                worker_id: holder,
                generation: held,
                lease_expires_ms,
            } => {
                if holder != worker_id || *held != generation {
                    return Err(format!(
                        "job '{job_id}' is leased to '{holder}' generation {held}; \
                         '{worker_id}' generation {generation} is fenced"
                    ));
                }
                if *lease_expires_ms <= now_ms {
                    return Err(format!(
                        "job '{job_id}' lease expired at {lease_expires_ms} (now {now_ms})"
                    ));
                }
                Ok(())
            }
            other => Err(format!(
                "job '{job_id}' is {}, not leased to '{worker_id}'",
                match other {
                    PackJobStatus2::Queued => "queued",
                    PackJobStatus2::Completed { .. } => "completed",
                    PackJobStatus2::Cancelled { .. } => "cancelled",
                    PackJobStatus2::Leased { .. } => "leased",
                }
            )),
        }
    }

    /// Renew a lease. Same holder + generation only; the
    /// new expiry must not move backwards.
    pub fn heartbeat(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
        ttl_ms: u64,
    ) -> Result<u64, String> {
        if ttl_ms == 0 {
            return Err("lease ttl must be > 0".to_string());
        }
        self.check_holder(job_id, worker_id, generation, now_ms)?;
        let expiry = now_ms.saturating_add(ttl_ms);
        let job = self.job_mut(job_id)?;
        if let PackJobStatus2::Leased {
            lease_expires_ms, ..
        } = &mut job.status
        {
            *lease_expires_ms = (*lease_expires_ms).max(expiry);
            Ok(*lease_expires_ms)
        } else {
            Err(format!("job '{job_id}' lease vanished during heartbeat"))
        }
    }

    /// Terminal report from the current holder.
    /// Exactly-once: the same outcome re-reported by the
    /// same generation is idempotent; a conflicting
    /// outcome or a fenced holder is refused.
    pub fn finish(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        success: bool,
        output_len: usize,
        now_ms: u64,
    ) -> Result<(), String> {
        if let Some(job) = self.job(job_id) {
            if let PackJobStatus2::Completed {
                success: previous, ..
            } = &job.status
            {
                if *previous == success
                    && self.generations.get(job_id).copied() == Some(generation)
                {
                    return Ok(());
                }
                return Err(format!(
                    "conflicting finish for '{job_id}': completed success={previous}"
                ));
            }
        }
        self.check_holder(job_id, worker_id, generation, now_ms)?;
        let job = self.job_mut(job_id)?;
        job.status = PackJobStatus2::Completed {
            success,
            output_len,
            finished_at_ms: now_ms,
        };
        Ok(())
    }

    /// Release a lease back to the queue, fencing the
    /// releaser (its generation can never finish later).
    pub fn release(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
    ) -> Result<(), String> {
        self.check_holder(job_id, worker_id, generation, now_ms)?;
        let next = generation + 1;
        self.generations.insert(job_id.to_string(), next);
        let job = self.job_mut(job_id)?;
        job.status = PackJobStatus2::Queued;
        Ok(())
    }

    /// Cancel, revoking any live lease and recording the
    /// preserve obligation on the row itself. Idempotent
    /// for an already-cancelled job; a completed job
    /// cannot be cancelled retroactively. Returns the
    /// undo inverse (exact prior row) when state changed.
    pub fn cancel(
        &mut self,
        job_id: &str,
        preserve_verified_artifacts: bool,
    ) -> Result<Option<AdoptionInverse>, String> {
        let prior = self
            .job(job_id)
            .cloned()
            .ok_or_else(|| format!("cannot cancel unknown job '{job_id}'"))?;
        match &prior.status {
            PackJobStatus2::Cancelled { .. } => return Ok(None),
            PackJobStatus2::Completed { .. } => {
                return Err(format!("job '{job_id}' already completed"));
            }
            _ => {}
        }
        let generation = self.generations.get(job_id).copied().unwrap_or(0) + 1;
        self.generations.insert(job_id.to_string(), generation);
        let job = self.job_mut(job_id)?;
        job.status = PackJobStatus2::Cancelled {
            preserve_verified_artifacts,
        };
        job.revoke_leases = true;
        job.preserve_verified_artifacts = preserve_verified_artifacts;
        Ok(Some(AdoptionInverse::RestoreJob {
            job: Box::new(prior),
        }))
    }

    /// The one exit from `Cancelled`: explicit
    /// retry-after-cancel, mirroring the actuator path.
    pub fn requeue_after_cancel(&mut self, job_id: &str) -> Result<(), String> {
        let job = self.job_mut(job_id)?;
        match &job.status {
            PackJobStatus2::Cancelled { .. } => {
                job.status = PackJobStatus2::Queued;
                job.revoke_leases = false;
                Ok(())
            }
            other => Err(format!(
                "job '{job_id}' is {other:?}, not cancelled; requeue refused"
            )),
        }
    }

    /// Apply an undo inverse. Restoring a prior row over
    /// a completed job is refused: undo of a cancel must
    /// not un-complete work a worker finished meanwhile.
    pub fn apply_inverse(&mut self, inverse: &AdoptionInverse) -> Result<(), String> {
        match inverse {
            AdoptionInverse::RemoveJob { job_id } => {
                if let Some(job) = self.job(job_id) {
                    if matches!(job.status, PackJobStatus2::Completed { .. }) {
                        return Err(format!(
                            "undo would remove completed job '{job_id}'; refused"
                        ));
                    }
                }
                self.jobs.retain(|job| &job.job_id != job_id);
                Ok(())
            }
            AdoptionInverse::RestoreJob { job } => {
                if let Some(current) = self.job(&job.job_id) {
                    if matches!(current.status, PackJobStatus2::Completed { .. })
                        && !matches!(job.status, PackJobStatus2::Completed { .. })
                    {
                        return Err(format!(
                            "undo would un-complete job '{}'; refused",
                            job.job_id
                        ));
                    }
                }
                match self.jobs.iter_mut().find(|row| row.job_id == job.job_id) {
                    Some(row) => *row = (**job).clone(),
                    None => self.jobs.push((**job).clone()),
                }
                Ok(())
            }
        }
    }

    /// Legacy rows for every job, or the blocking ids
    /// when any row is leased/completed.
    pub fn downgrade_rows(&self) -> Result<Vec<PackJobState>, Vec<String>> {
        let mut rows = Vec::new();
        let mut blockers = Vec::new();
        for job in &self.jobs {
            match job.to_legacy() {
                Some(row) => rows.push(row),
                None => blockers.push(job.job_id.clone()),
            }
        }
        if blockers.is_empty() {
            Ok(rows)
        } else {
            Err(blockers)
        }
    }

    /// Versioned JSON snapshot of the whole book.
    pub fn export_json(&self) -> Value {
        serde_json::json!({
            "version": PACK_JOB_ADOPTION_VERSION,
            "book": self,
        })
    }

    pub fn import_json(value: &Value) -> Result<Self, String> {
        let version = value
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| "adopted job book snapshot has no version".to_string())?;
        if version != u64::from(PACK_JOB_ADOPTION_VERSION) {
            return Err(format!(
                "adopted job book snapshot version {version} != {PACK_JOB_ADOPTION_VERSION}"
            ));
        }
        serde_json::from_value(value.get("book").cloned().unwrap_or(Value::Null))
            .map_err(|e| format!("adopted job book snapshot decode: {e}"))
    }
}

/// Fold journaled adoption events into a book. Duplicate
/// terminal events are idempotent (at-least-once
/// journal); any other illegal event fails with its
/// index so the operator sees exactly where replay
/// diverged. `now_ms` is the replay clock for lease
/// expiry checks on finish/heartbeat events: pass the
/// event's own recorded time via `finished_at_ms` where
/// the event carries one, else the injected clock.
pub fn replay_events(
    events: &[AdoptionEvent],
    now_ms: u64,
) -> Result<AdoptedJobBook, String> {
    let mut book = AdoptedJobBook::new();
    for (index, event) in events.iter().enumerate() {
        let result = apply_event(&mut book, event, now_ms);
        if let Err(error) = result {
            return Err(format!("adoption event {index} ({event:?}): {error}"));
        }
    }
    Ok(book)
}

fn apply_event(
    book: &mut AdoptedJobBook,
    event: &AdoptionEvent,
    now_ms: u64,
) -> Result<(), String> {
    match event {
        AdoptionEvent::Enqueued { job } => {
            book.enqueue((**job).clone())?;
            Ok(())
        }
        AdoptionEvent::Leased {
            job_id,
            worker_id,
            generation,
            lease_expires_ms,
        } => {
            // Replay the recorded lease exactly, including
            // its generation, rather than re-deriving one.
            let job = book.job_mut(job_id)?;
            let next = PackJobStatus2::Leased {
                worker_id: worker_id.clone(),
                generation: *generation,
                lease_expires_ms: *lease_expires_ms,
            };
            if !job.status.can_transition_to(&next) {
                return Err(format!(
                    "job '{job_id}' cannot move {:?} -> {next:?}",
                    job.status
                ));
            }
            job.status = next;
            let floor = book.generations.entry(job_id.clone()).or_insert(0);
            *floor = (*floor).max(*generation);
            Ok(())
        }
        AdoptionEvent::Heartbeat {
            job_id,
            worker_id,
            generation,
            lease_expires_ms,
        } => {
            // Heartbeat events carry the granted expiry;
            // replay sets it directly after holder check
            // against a clock one tick before expiry.
            let check_at = lease_expires_ms.saturating_sub(1).min(now_ms);
            book.check_holder(job_id, worker_id, *generation, check_at)?;
            let job = book.job_mut(job_id)?;
            if let PackJobStatus2::Leased {
                lease_expires_ms: expiry,
                ..
            } = &mut job.status
            {
                *expiry = (*expiry).max(*lease_expires_ms);
            }
            Ok(())
        }
        AdoptionEvent::Released {
            job_id,
            worker_id,
            generation,
        } => {
            let job = book
                .job(job_id)
                .ok_or_else(|| format!("unknown pack job '{job_id}'"))?;
            match &job.status {
                PackJobStatus2::Leased {
                    worker_id: holder,
                    generation: held,
                    ..
                } if holder == worker_id && held == generation => {}
                PackJobStatus2::Queued => return Ok(()),
                other => {
                    return Err(format!(
                        "release of '{job_id}' by '{worker_id}' generation \
                         {generation} does not match {other:?}"
                    ));
                }
            }
            book.generations
                .insert(job_id.clone(), generation + 1);
            book.job_mut(job_id)?.status = PackJobStatus2::Queued;
            Ok(())
        }
        AdoptionEvent::Finished {
            job_id,
            worker_id,
            generation,
            success,
            output_len,
            finished_at_ms,
        } => book.finish(
            job_id,
            worker_id,
            *generation,
            *success,
            *output_len,
            *finished_at_ms,
        ),
        AdoptionEvent::Cancelled {
            job_id,
            preserve_verified_artifacts,
        } => {
            book.cancel(job_id, *preserve_verified_artifacts)?;
            Ok(())
        }
        AdoptionEvent::RequeuedAfterCancel { job_id } => {
            book.requeue_after_cancel(job_id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind_worker_lease::LeaseFilter;

    fn legacy(job_id: &str, status: PackJobStatus) -> PackJobState {
        PackJobState {
            job_id: job_id.to_string(),
            dedupe_key: job_id.to_string(),
            kind: "render".to_string(),
            start_frame: 0,
            end_frame: Some(90),
            priority: "normal".to_string(),
            priority_points: 100,
            tenant: "t".to_string(),
            project: None,
            status,
            revoke_leases: false,
            preserve_verified_artifacts: false,
        }
    }

    fn adopted(job_id: &str) -> PackJobState2 {
        PackJobState2::adopt(&legacy(job_id, PackJobStatus::Queued), None)
    }

    #[test]
    fn adopt_state_carries_lease_and_outcome_into_rows() {
        let mut state = PackState::default();
        state.jobs.push(legacy("a", PackJobStatus::Queued));
        state.jobs.push(legacy("b", PackJobStatus::Queued));
        state.jobs.push(legacy("c", PackJobStatus::Cancelled));
        let mut leases = LeaseBook::new();
        let leased = leases
            .lease_next(&state, "w1", &LeaseFilter::default(), 1_000, 5_000)
            .unwrap()
            .unwrap();
        assert_eq!(leased.job.job_id, "a");
        leases
            .finish("a", "w1", leased.lease.generation, true, 42, 2_000)
            .unwrap();
        let leased_b = leases
            .lease_next(&state, "w2", &LeaseFilter::default(), 2_000, 5_000)
            .unwrap()
            .unwrap();
        assert_eq!(leased_b.job.job_id, "b");

        let (book, report) = AdoptedJobBook::adopt_state(&state, &leases);
        assert_eq!(report.adopted, 3);
        assert_eq!(report.completed, 1);
        assert_eq!(report.leased, 1);
        assert_eq!(report.cancelled, 1);
        assert_eq!(book.job("a").unwrap().status_label(), "completed");
        assert_eq!(book.job("b").unwrap().status_label(), "leased");
        // Downgrade refuses and names both blockers.
        let blockers = book.downgrade_rows().unwrap_err();
        assert_eq!(blockers, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn lease_finish_fencing_and_exactly_once() {
        let mut book = AdoptedJobBook::new();
        book.enqueue(adopted("j1")).unwrap();
        let leased = book
            .lease_next("w1", 1_000, 5_000, &|_| true)
            .unwrap()
            .unwrap();
        let generation = match leased.status {
            PackJobStatus2::Leased { generation, .. } => generation,
            other => panic!("expected leased, got {other:?}"),
        };
        // Stale generation and wrong worker are fenced.
        assert!(book
            .finish("j1", "w1", generation + 1, true, 1, 2_000)
            .is_err());
        assert!(book
            .finish("j1", "w2", generation, true, 1, 2_000)
            .is_err());
        book.finish("j1", "w1", generation, true, 7, 2_000)
            .unwrap();
        // Duplicate same outcome: idempotent. Conflicting: refused.
        book.finish("j1", "w1", generation, true, 7, 2_100)
            .unwrap();
        assert!(book
            .finish("j1", "w1", generation, false, 0, 2_100)
            .is_err());
        // Completed jobs never lease again and cannot cancel.
        assert!(book.lease_next("w1", 3_000, 5_000, &|_| true).unwrap().is_none());
        assert!(book.cancel("j1", true).is_err());
    }

    #[test]
    fn cancel_revokes_lease_and_undo_restores_prior_row() {
        let mut book = AdoptedJobBook::new();
        book.enqueue(adopted("j1")).unwrap();
        let leased = book
            .lease_next("w1", 1_000, 5_000, &|_| true)
            .unwrap()
            .unwrap();
        let generation = match leased.status {
            PackJobStatus2::Leased { generation, .. } => generation,
            other => panic!("expected leased, got {other:?}"),
        };
        let inverse = book.cancel("j1", true).unwrap().unwrap();
        let row = book.job("j1").unwrap();
        assert_eq!(row.status_label(), "cancelled");
        assert!(row.revoke_leases);
        assert!(row.preserve_verified_artifacts);
        // The revoked holder cannot finish.
        assert!(book
            .finish("j1", "w1", generation, true, 1, 2_000)
            .is_err());
        // Undo restores the leased row exactly.
        book.apply_inverse(&inverse).unwrap();
        assert_eq!(book.job("j1").unwrap().status_label(), "leased");
        // Retry-after-cancel is the only exit from cancelled.
        book.cancel("j1", false).unwrap();
        book.requeue_after_cancel("j1").unwrap();
        assert_eq!(book.job("j1").unwrap().status_label(), "queued");
        assert!(book.requeue_after_cancel("j1").is_err());
    }

    #[test]
    fn expiry_and_release_fence_previous_holders() {
        let mut book = AdoptedJobBook::new();
        book.enqueue(adopted("j1")).unwrap();
        let first = book
            .lease_next("w1", 1_000, 1_000, &|_| true)
            .unwrap()
            .unwrap();
        let gen1 = match first.status {
            PackJobStatus2::Leased { generation, .. } => generation,
            other => panic!("expected leased, got {other:?}"),
        };
        // Lease expires; w2 picks it up with a new generation.
        let second = book
            .lease_next("w2", 2_500, 5_000, &|_| true)
            .unwrap()
            .unwrap();
        let gen2 = match second.status {
            PackJobStatus2::Leased { generation, .. } => generation,
            other => panic!("expected leased, got {other:?}"),
        };
        assert!(gen2 > gen1);
        assert!(book.finish("j1", "w1", gen1, true, 1, 2_600).is_err());
        // Heartbeat renews only for the holder.
        let expiry = book.heartbeat("j1", "w2", gen2, 3_000, 5_000).unwrap();
        assert_eq!(expiry, 8_000);
        assert!(book.heartbeat("j1", "w1", gen1, 3_000, 5_000).is_err());
        // Release fences w2 too.
        book.release("j1", "w2", gen2, 3_100).unwrap();
        assert!(book.finish("j1", "w2", gen2, true, 1, 3_200).is_err());
        assert_eq!(book.job("j1").unwrap().status_label(), "queued");
    }

    #[test]
    fn migrate_job_row_accepts_legacy_and_adopted_shapes() {
        let legacy_json = serde_json::to_value(legacy("j1", PackJobStatus::Cancelled))
            .unwrap();
        let migrated = migrate_job_row(&legacy_json).unwrap();
        assert_eq!(migrated.status_label(), "cancelled");

        let mut book = AdoptedJobBook::new();
        book.enqueue(adopted("j2")).unwrap();
        book.lease_next("w1", 1_000, 5_000, &|_| true).unwrap();
        let adopted_json = serde_json::to_value(book.job("j2").unwrap()).unwrap();
        let round_tripped = migrate_job_row(&adopted_json).unwrap();
        assert_eq!(round_tripped.status_label(), "leased");
        assert!(migrate_job_row(&serde_json::json!({"nope": 1})).is_err());
    }

    #[test]
    fn replay_events_folds_journal_and_rejects_illegal() {
        let events = vec![
            AdoptionEvent::Enqueued {
                job: Box::new(adopted("j1")),
            },
            AdoptionEvent::Leased {
                job_id: "j1".to_string(),
                worker_id: "w1".to_string(),
                generation: 1,
                lease_expires_ms: 6_000,
            },
            AdoptionEvent::Finished {
                job_id: "j1".to_string(),
                worker_id: "w1".to_string(),
                generation: 1,
                success: true,
                output_len: 9,
                finished_at_ms: 2_000,
            },
            // Duplicate terminal event: idempotent.
            AdoptionEvent::Finished {
                job_id: "j1".to_string(),
                worker_id: "w1".to_string(),
                generation: 1,
                success: true,
                output_len: 9,
                finished_at_ms: 2_000,
            },
        ];
        let book = replay_events(&events, 3_000).unwrap();
        assert_eq!(book.job("j1").unwrap().status_label(), "completed");

        let illegal = vec![
            AdoptionEvent::Enqueued {
                job: Box::new(adopted("j1")),
            },
            AdoptionEvent::Finished {
                job_id: "j1".to_string(),
                worker_id: "w1".to_string(),
                generation: 1,
                success: true,
                output_len: 9,
                finished_at_ms: 2_000,
            },
        ];
        let error = replay_events(&illegal, 3_000).unwrap_err();
        assert!(error.contains("event 1"), "error was: {error}");
    }

    #[test]
    fn snapshot_round_trip_and_version_refusal() {
        let mut book = AdoptedJobBook::new();
        book.enqueue(adopted("j1")).unwrap();
        book.lease_next("w1", 1_000, 5_000, &|_| true).unwrap();
        let snapshot = book.export_json();
        let restored = AdoptedJobBook::import_json(&snapshot).unwrap();
        assert_eq!(restored, book);
        let mut future = snapshot.clone();
        future["version"] = serde_json::json!(99);
        assert!(AdoptedJobBook::import_json(&future).is_err());
        // Undo cannot remove a completed job.
        book.finish("j1", "w1", 1, true, 3, 2_000).unwrap();
        assert!(book
            .apply_inverse(&AdoptionInverse::RemoveJob {
                job_id: "j1".to_string()
            })
            .is_err());
    }
}
