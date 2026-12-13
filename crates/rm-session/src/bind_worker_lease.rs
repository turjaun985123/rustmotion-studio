//! Host binding: worker leasing `Queued` pack jobs
//! (Phase E writer 4; Plan 3 G06/G07/G08).
//!
//! Phase D actuators land pipeline jobs in session state as
//! `PackJobStatus::Queued` (`actuator_pipeline`) and left
//! "pipeline worker leasing `Queued` jobs (honouring cancel
//! obligations)" as the consuming host. This module is that
//! consumer's leasing core: a [`LeaseBook`] that leases
//! queued [`PackJobState`]s to workers with TTL, heartbeat
//! renewal, fencing generations, and cancel reconciliation,
//! without mutating `PackState` itself.
//!
//! Why the book does not mutate `PackState`: `PackJobStatus`
//! has only `Queued` / `Cancelled` today, and actuator undo
//! inverses (`Inverse::RestoreJob`) assume the job row stays
//! put. Inventing a `Leased`/`Completed` status here would
//! silently break undo and journal replay. So lease and
//! terminal outcomes live in the book (the host's state),
//! `PackState` remains the enqueue/cancel authority, and
//! [`LeaseBook::reconcile`] folds cancel obligations back
//! in: a job cancelled while leased has its lease revoked
//! and is reported with its `preserve_verified_artifacts`
//! obligation, exactly as `actuator_pipeline::cancel_job`
//! recorded it. Adding leased/completed variants to
//! `PackJobStatus` is integrator work, named in
//! `docs/mega/e-gh-cells.md`, not faked here.
//!
//! `rm-session` has no `rm-distributed` dependency, so this
//! module does not import `ClaimedJob`; [`LeasedPackJob`]
//! carries the same shape (job id, lease expiry, JSON
//! payload bytes) for the integrator to adapt at the crate
//! boundary. Time is injected (`now_ms` parameters); there
//! is no clock, socket, or file I/O in this module.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::actuator_common::{PackJobState, PackJobStatus, PackState};

/// Which queued jobs a worker may lease. Empty `kinds`
/// means any kind; `tenant: None` means any tenant (the
/// single-tenant local deployment, stated plainly).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LeaseFilter {
    pub tenant: Option<String>,
    pub kinds: BTreeSet<String>,
}

impl LeaseFilter {
    pub fn tenant(tenant: &str) -> Self {
        Self {
            tenant: Some(tenant.to_string()),
            kinds: BTreeSet::new(),
        }
    }

    fn accepts(&self, job: &PackJobState) -> bool {
        if let Some(tenant) = &self.tenant {
            if &job.tenant != tenant {
                return false;
            }
        }
        self.kinds.is_empty() || self.kinds.contains(&job.kind)
    }
}

/// One live lease. `generation` fences every previous
/// holder of the same job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackLease {
    pub job_id: String,
    pub worker_id: String,
    pub generation: u64,
    pub leased_at_ms: u64,
    pub lease_expires_ms: u64,
}

/// A leased job handed to a worker: the `PackJobState`
/// snapshot plus the lease that fences it and a JSON
/// payload describing the work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeasedPackJob {
    pub job: PackJobState,
    pub lease: PackLease,
    pub payload: Vec<u8>,
}

/// Terminal outcome recorded in the book. The job row in
/// `PackState` stays `Queued` (see module docs); the book
/// is what stops it being leased again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseOutcome {
    pub job_id: String,
    pub worker_id: String,
    pub generation: u64,
    pub success: bool,
    pub output_len: usize,
    pub finished_at_ms: u64,
}

/// A lease revoked because its job was cancelled in
/// `PackState`, with the cancel obligations to honour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevokedLease {
    pub job_id: String,
    pub worker_id: String,
    pub generation: u64,
    pub preserve_verified_artifacts: bool,
}

/// Leasing state for one session's pack jobs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LeaseBook {
    leases: BTreeMap<String, PackLease>,
    outcomes: BTreeMap<String, LeaseOutcome>,
    /// Last generation issued per job, kept after the lease
    /// ends so generations never repeat for a job.
    generations: BTreeMap<String, u64>,
}

impl LeaseBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lease_for(&self, job_id: &str) -> Option<&PackLease> {
        self.leases.get(job_id)
    }

    pub fn outcome_for(&self, job_id: &str) -> Option<&LeaseOutcome> {
        self.outcomes.get(job_id)
    }

    pub fn live_leases(&self) -> usize {
        self.leases.len()
    }

    /// Drop leases expired at `now_ms` (their jobs become
    /// leasable again) and return the expired job ids. The
    /// generation counter is kept, so the next lease fences
    /// the expired holder.
    pub fn expire(&mut self, now_ms: u64) -> Vec<String> {
        let expired: Vec<String> = self
            .leases
            .iter()
            .filter(|(_, lease)| lease.lease_expires_ms <= now_ms)
            .map(|(job_id, _)| job_id.clone())
            .collect();
        for job_id in &expired {
            self.leases.remove(job_id);
        }
        expired
    }

    /// Fold `PackState` cancel obligations into the book:
    /// any live lease whose job is now `Cancelled` (or has
    /// vanished from state, e.g. undo of the enqueue) is
    /// revoked and returned. Terminal outcomes are kept;
    /// clearing one for a retry-after-cancel is the
    /// explicit [`LeaseBook::forget_outcome`] call.
    pub fn reconcile(&mut self, state: &PackState) -> Vec<RevokedLease> {
        let mut revoked = Vec::new();
        let leased_ids: Vec<String> = self.leases.keys().cloned().collect();
        for job_id in leased_ids {
            let job = state.jobs.iter().find(|job| job.job_id == job_id);
            let revoke = match job {
                None => Some(false),
                Some(job) if job.status == PackJobStatus::Cancelled => {
                    Some(job.preserve_verified_artifacts)
                }
                Some(_) => None,
            };
            if let Some(preserve) = revoke {
                if let Some(lease) = self.leases.remove(&job_id) {
                    revoked.push(RevokedLease {
                        job_id,
                        worker_id: lease.worker_id,
                        generation: lease.generation,
                        preserve_verified_artifacts: preserve,
                    });
                }
            }
        }
        // Outcomes are deliberately not cleared here: a
        // completed job and a cancelled-then-requeued job
        // both read `Queued` in PackState, so clearing an
        // outcome for a retry is the explicit
        // `forget_outcome` call, never a guess.
        revoked
    }

    /// Forget a terminal outcome so a re-queued job (retry
    /// after cancel) can run again. Explicit, never
    /// automatic: `PackState` alone cannot distinguish
    /// "completed, still Queued" from "cancelled then
    /// re-queued", and guessing would re-run finished work.
    pub fn forget_outcome(&mut self, job_id: &str) -> Option<LeaseOutcome> {
        self.outcomes.remove(job_id)
    }

    /// Lease the best eligible queued job to `worker_id`:
    /// highest `priority_points`, earliest in `PackState`
    /// order on ties. Cancelled, already-leased, and
    /// already-finished jobs are never leased. Expired
    /// leases are reclaimed first. `Ok(None)` = no eligible
    /// work.
    pub fn lease_next(
        &mut self,
        state: &PackState,
        worker_id: &str,
        filter: &LeaseFilter,
        now_ms: u64,
        ttl_ms: u64,
    ) -> Result<Option<LeasedPackJob>, String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        if ttl_ms == 0 {
            return Err("lease ttl must be > 0".to_string());
        }
        self.expire(now_ms);
        let mut best: Option<&PackJobState> = None;
        for job in &state.jobs {
            if job.status != PackJobStatus::Queued {
                continue;
            }
            if self.leases.contains_key(&job.job_id) || self.outcomes.contains_key(&job.job_id) {
                continue;
            }
            if !filter.accepts(job) {
                continue;
            }
            best = Some(match best {
                None => job,
                Some(holder) => {
                    if job.priority_points > holder.priority_points {
                        job
                    } else {
                        holder
                    }
                }
            });
        }
        let Some(job) = best else {
            return Ok(None);
        };
        let job = job.clone();
        let generation = self.generations.get(&job.job_id).copied().unwrap_or(0) + 1;
        self.generations.insert(job.job_id.clone(), generation);
        let lease = PackLease {
            job_id: job.job_id.clone(),
            worker_id: worker_id.to_string(),
            generation,
            leased_at_ms: now_ms,
            lease_expires_ms: now_ms.saturating_add(ttl_ms),
        };
        self.leases.insert(job.job_id.clone(), lease.clone());
        let payload = serde_json::to_vec(&serde_json::json!({
            "job_id": job.job_id,
            "dedupe_key": job.dedupe_key,
            "kind": job.kind,
            "start_frame": job.start_frame,
            "end_frame": job.end_frame,
            "priority": job.priority,
            "tenant": job.tenant,
            "project": job.project,
            "generation": generation,
        }))
        .map_err(|e| format!("lease payload encode: {e}"))?;
        Ok(Some(LeasedPackJob {
            job,
            lease,
            payload,
        }))
    }

    fn held_lease(
        &self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
    ) -> Result<&PackLease, String> {
        let lease = self
            .leases
            .get(job_id)
            .ok_or_else(|| format!("no live lease for job '{job_id}'"))?;
        if lease.worker_id != worker_id || lease.generation != generation {
            return Err(format!(
                "lease for '{job_id}' is held by '{}' generation {}, \
                 not '{worker_id}' generation {generation} (fenced)",
                lease.worker_id, lease.generation
            ));
        }
        if lease.lease_expires_ms <= now_ms {
            return Err(format!(
                "lease for '{job_id}' expired at {} (now {now_ms})",
                lease.lease_expires_ms
            ));
        }
        Ok(lease)
    }

    /// Renew a lease the caller still holds. Returns the
    /// new expiry.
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
        self.held_lease(job_id, worker_id, generation, now_ms)?;
        let lease_expires_ms = now_ms.saturating_add(ttl_ms);
        if let Some(lease) = self.leases.get_mut(job_id) {
            lease.lease_expires_ms = lease_expires_ms;
        }
        Ok(lease_expires_ms)
    }

    /// Record a terminal outcome from the current holder.
    /// Exactly-once in the book: re-finishing with the same
    /// outcome is idempotent, a conflicting outcome or a
    /// fenced holder is refused.
    pub fn finish(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        success: bool,
        output_len: usize,
        now_ms: u64,
    ) -> Result<LeaseOutcome, String> {
        if let Some(outcome) = self.outcomes.get(job_id) {
            if outcome.success == success
                && outcome.worker_id == worker_id
                && outcome.generation == generation
            {
                return Ok(outcome.clone());
            }
            return Err(format!(
                "job '{job_id}' already finished by '{}' generation {} \
                 success={}; conflicting finish refused",
                outcome.worker_id, outcome.generation, outcome.success
            ));
        }
        self.held_lease(job_id, worker_id, generation, now_ms)?;
        self.leases.remove(job_id);
        let outcome = LeaseOutcome {
            job_id: job_id.to_string(),
            worker_id: worker_id.to_string(),
            generation,
            success,
            output_len,
            finished_at_ms: now_ms,
        };
        self.outcomes.insert(job_id.to_string(), outcome.clone());
        Ok(outcome)
    }

    /// Release a lease without an outcome (drain/fault);
    /// the job becomes leasable again under a new
    /// generation.
    pub fn release(
        &mut self,
        job_id: &str,
        worker_id: &str,
        generation: u64,
        now_ms: u64,
    ) -> Result<(), String> {
        self.held_lease(job_id, worker_id, generation, now_ms)?;
        self.leases.remove(job_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(
        job_id: &str,
        tenant: &str,
        kind: &str,
        priority_points: u64,
        status: PackJobStatus,
    ) -> PackJobState {
        PackJobState {
            job_id: job_id.to_string(),
            dedupe_key: job_id.trim_start_matches("pack-job-").to_string(),
            kind: kind.to_string(),
            start_frame: 0,
            end_frame: Some(90),
            priority: "normal".to_string(),
            priority_points,
            tenant: tenant.to_string(),
            project: None,
            status,
            revoke_leases: status == PackJobStatus::Cancelled,
            preserve_verified_artifacts: status == PackJobStatus::Cancelled,
        }
    }

    fn state(jobs: Vec<PackJobState>) -> PackState {
        PackState {
            jobs,
            ..PackState::default()
        }
    }

    #[test]
    fn leases_highest_priority_queued_and_never_cancelled() {
        let state = state(vec![
            job("pack-job-a", "t", "render", 100, PackJobStatus::Queued),
            job("pack-job-b", "t", "render", 400, PackJobStatus::Cancelled),
            job("pack-job-c", "t", "export", 200, PackJobStatus::Queued),
        ]);
        let mut book = LeaseBook::new();
        let leased = book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .unwrap();
        assert_eq!(leased.job.job_id, "pack-job-c");
        assert_eq!(leased.lease.generation, 1);
        assert_eq!(leased.lease.lease_expires_ms, 61_000);
        let payload: serde_json::Value = serde_json::from_slice(&leased.payload).unwrap();
        assert_eq!(payload["kind"], "export");
        // Next lease takes the remaining queued job; then none.
        let leased = book
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .unwrap();
        assert_eq!(leased.job.job_id, "pack-job-a");
        assert!(book
            .lease_next(&state, "worker-3", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .is_none());
    }

    #[test]
    fn tenant_and_kind_filters_scope_leasing() {
        let state = state(vec![
            job(
                "pack-job-a",
                "studio-b",
                "render",
                400,
                PackJobStatus::Queued,
            ),
            job(
                "pack-job-b",
                "studio-a",
                "preview",
                400,
                PackJobStatus::Queued,
            ),
            job("pack-job-c", "studio-a", "render", 0, PackJobStatus::Queued),
        ]);
        let mut book = LeaseBook::new();
        let mut filter = LeaseFilter::tenant("studio-a");
        filter.kinds.insert("render".to_string());
        let leased = book
            .lease_next(&state, "worker-1", &filter, 0, 1_000)
            .unwrap()
            .unwrap();
        assert_eq!(leased.job.job_id, "pack-job-c");
    }

    #[test]
    fn heartbeat_finish_fencing_and_exactly_once() {
        let state = state(vec![job(
            "pack-job-a",
            "t",
            "render",
            100,
            PackJobStatus::Queued,
        )]);
        let mut book = LeaseBook::new();
        let leased = book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 10_000)
            .unwrap()
            .unwrap();
        let generation = leased.lease.generation;
        assert_eq!(
            book.heartbeat("pack-job-a", "worker-1", generation, 5_000, 10_000)
                .unwrap(),
            15_000
        );
        // Wrong worker / generation are fenced.
        assert!(book
            .heartbeat("pack-job-a", "worker-2", generation, 5_000, 10_000)
            .is_err());
        assert!(book
            .finish("pack-job-a", "worker-1", generation + 1, true, 10, 6_000)
            .is_err());
        let outcome = book
            .finish("pack-job-a", "worker-1", generation, true, 123, 6_000)
            .unwrap();
        assert!(outcome.success);
        // Idempotent re-finish; conflicting finish refused.
        book.finish("pack-job-a", "worker-1", generation, true, 123, 7_000)
            .unwrap();
        assert!(book
            .finish("pack-job-a", "worker-1", generation, false, 0, 7_000)
            .is_err());
        // Finished jobs are never leased again (until an
        // explicit forget for the retry-after-cancel path).
        assert!(book
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 8_000, 10_000)
            .unwrap()
            .is_none());
        assert!(book.forget_outcome("pack-job-a").is_some());
        let retry = book
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 8_000, 10_000)
            .unwrap()
            .unwrap();
        assert_eq!(retry.lease.generation, generation + 1);
    }

    #[test]
    fn expiry_reclaims_and_cancel_reconcile_revokes() {
        let mut state = state(vec![
            job("pack-job-a", "t", "render", 100, PackJobStatus::Queued),
            job("pack-job-b", "t", "render", 100, PackJobStatus::Queued),
        ]);
        let mut book = LeaseBook::new();
        let first = book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 10_000)
            .unwrap()
            .unwrap();
        // Lease expires; another worker reclaims under a new
        // generation and the old holder is fenced.
        let reclaimed = book
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 10_001, 10_000)
            .unwrap()
            .unwrap();
        assert_eq!(reclaimed.job.job_id, first.job.job_id);
        assert_eq!(reclaimed.lease.generation, first.lease.generation + 1);
        assert!(book
            .finish(
                &first.job.job_id,
                "worker-1",
                first.lease.generation,
                true,
                1,
                10_002
            )
            .is_err());

        // Lease the second job, then cancel it in PackState:
        // reconcile revokes with the preserve obligation.
        let second = book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 10_002, 10_000)
            .unwrap()
            .unwrap();
        assert_eq!(second.job.job_id, "pack-job-b");
        for job in &mut state.jobs {
            if job.job_id == "pack-job-b" {
                job.status = PackJobStatus::Cancelled;
                job.revoke_leases = true;
                job.preserve_verified_artifacts = true;
            }
        }
        let revoked = book.reconcile(&state);
        assert_eq!(revoked.len(), 1);
        assert_eq!(revoked[0].job_id, "pack-job-b");
        assert!(revoked[0].preserve_verified_artifacts);
        assert!(book.lease_for("pack-job-b").is_none());
        // Reconcile is idempotent once revoked.
        assert!(book.reconcile(&state).is_empty());
    }

    #[test]
    fn release_and_invalid_inputs() {
        let state = state(vec![job(
            "pack-job-a",
            "t",
            "render",
            100,
            PackJobStatus::Queued,
        )]);
        let mut book = LeaseBook::new();
        assert!(book
            .lease_next(&state, " ", &LeaseFilter::default(), 0, 1_000)
            .is_err());
        assert!(book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 0)
            .is_err());
        let leased = book
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 10_000)
            .unwrap()
            .unwrap();
        book.release("pack-job-a", "worker-1", leased.lease.generation, 1_000)
            .unwrap();
        // Released job is leasable again, new generation.
        let again = book
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 1_000, 10_000)
            .unwrap()
            .unwrap();
        assert_eq!(again.lease.generation, leased.lease.generation + 1);
        // Expired lease cannot heartbeat or finish.
        assert!(book
            .heartbeat(
                "pack-job-a",
                "worker-2",
                again.lease.generation,
                99_000,
                1_000
            )
            .is_err());
    }
}
