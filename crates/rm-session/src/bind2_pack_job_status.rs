//! Phase F model: `PackJobStatus` leased/completed
//! (Plan 3 G06 job queue, G07 worker fleet, D20
//! versioning/migration).
//!
//! `actuator_common::PackJobStatus` has only `Queued` /
//! `Cancelled`; Phase E `bind_worker_lease` therefore keeps
//! leases and terminal outcomes in its `LeaseBook` and
//! named "leased/completed variants" as integrator work.
//! This module is that model, written so the integrator
//! can adopt it as the enum's next version without
//! inventing semantics under time pressure:
//!
//! - [`PackJobStatus2`] is the proposed status: `Queued`,
//!   `Leased { worker_id, generation, lease_expires_ms }`,
//!   `Completed { success, output_len, finished_at_ms }`,
//!   `Cancelled { preserve_verified_artifacts }`, serde
//!   tagged `{"state": "leased", …}` so a stored row is
//!   self-describing and old rows (`"queued"` /
//!   `"cancelled"`) migrate through
//!   [`PackJobStatus2::from_legacy`].
//! - [`PackJobStatus2::to_legacy`] is honest about loss:
//!   `Leased`/`Completed` have no legacy representation and
//!   return `None` — a downgrade must refuse or keep the
//!   side book, never silently requeue finished work.
//! - [`PackJobStatus2::can_transition_to`] is the whole
//!   lifecycle table in one place. Terminal states do not
//!   move; the only exit from `Cancelled` is the explicit
//!   retry-after-cancel requeue, and it is a named method
//!   ([`StatusBook::requeue_after_cancel`]), not a generic
//!   transition a caller can stumble into.
//! - [`StatusBook`] is the overlay a host can run today,
//!   before the enum changes: it derives every job's
//!   status-2 from `PackState` + `LeaseBook`, reports
//!   conflicts instead of guessing (cancelled-while-leased
//!   revokes; completed-then-cancelled keeps the terminal
//!   fact and flags the conflict), and exports/imports a
//!   versioned JSON snapshot for journal/session storage.
//!
//! Honesty boundary: nothing here mutates `PackState` or
//! changes actuator undo inverses. Adopting
//! `PackJobStatus2` inside `PackJobState` (and updating
//! `Inverse::RestoreJob`, journal replay, and every
//! exhaustive match) is the integrator's edit, with this
//! module as its tested specification.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::actuator_common::{PackJobStatus, PackState};
use crate::bind_worker_lease::LeaseBook;

pub const PACK_JOB_STATUS_VERSION: u32 = 2;

/// Proposed next `PackJobStatus`. See module docs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PackJobStatus2 {
    Queued,
    Leased {
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Completed {
        success: bool,
        output_len: usize,
        finished_at_ms: u64,
    },
    Cancelled {
        preserve_verified_artifacts: bool,
    },
}

impl PackJobStatus2 {
    pub fn from_legacy(status: PackJobStatus, preserve_verified_artifacts: bool) -> Self {
        match status {
            PackJobStatus::Queued => Self::Queued,
            PackJobStatus::Cancelled => Self::Cancelled {
                preserve_verified_artifacts,
            },
        }
    }

    /// Lossy downgrade: `Leased`/`Completed` return `None`.
    pub fn to_legacy(&self) -> Option<PackJobStatus> {
        match self {
            Self::Queued => Some(PackJobStatus::Queued),
            Self::Cancelled { .. } => Some(PackJobStatus::Cancelled),
            Self::Leased { .. } | Self::Completed { .. } => None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed { .. } | Self::Cancelled { .. })
    }

    pub fn is_leasable(&self) -> bool {
        matches!(self, Self::Queued)
    }

    /// The lifecycle table. Same-state is allowed only for
    /// terminal idempotence (duplicate report/cancel) and
    /// lease renewal by the same holder+generation.
    pub fn can_transition_to(&self, next: &Self) -> bool {
        use PackJobStatus2::{Cancelled, Completed, Leased, Queued};
        match (self, next) {
            (Queued, Leased { .. }) | (Queued, Cancelled { .. }) => true,
            // Release/expiry returns a lease to the queue;
            // cancel revokes it; finish completes it.
            (Leased { .. }, Queued)
            | (Leased { .. }, Completed { .. })
            | (Leased { .. }, Cancelled { .. }) => true,
            // Renewal: same holder, same generation, later
            // or equal expiry. A different holder/generation
            // must go through Queued (fencing).
            (
                Leased {
                    worker_id,
                    generation,
                    lease_expires_ms,
                },
                Leased {
                    worker_id: next_worker,
                    generation: next_generation,
                    lease_expires_ms: next_expiry,
                },
            ) => {
                worker_id == next_worker
                    && generation == next_generation
                    && next_expiry >= lease_expires_ms
            }
            // Terminal idempotence: identical outcome only.
            (
                Completed { success, .. },
                Completed {
                    success: next_success,
                    ..
                },
            ) => success == next_success,
            (Cancelled { .. }, Cancelled { .. }) => true,
            (Queued, Queued) => true,
            _ => false,
        }
    }
}

/// A derivation conflict the overlay refused to guess
/// through. The job still gets the safest status; the
/// conflict is for the operator/integrator to resolve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusConflict {
    pub job_id: String,
    pub kind: String,
    pub detail: String,
}

/// Overlay of status-2 per job id. Host state today;
/// the migration target tomorrow.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StatusBook {
    statuses: BTreeMap<String, PackJobStatus2>,
}

impl StatusBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status_for(&self, job_id: &str) -> Option<&PackJobStatus2> {
        self.statuses.get(job_id)
    }

    pub fn len(&self) -> usize {
        self.statuses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.statuses.is_empty()
    }

    pub fn counts(&self) -> BTreeMap<&'static str, usize> {
        let mut counts = BTreeMap::new();
        for status in self.statuses.values() {
            let key = match status {
                PackJobStatus2::Queued => "queued",
                PackJobStatus2::Leased { .. } => "leased",
                PackJobStatus2::Completed { .. } => "completed",
                PackJobStatus2::Cancelled { .. } => "cancelled",
            };
            *counts.entry(key).or_insert(0) += 1;
        }
        counts
    }

    /// Derive status-2 for every job in `state` from the
    /// lease book. Precedence, safest first:
    ///
    /// 1. A recorded terminal outcome is a fact: the job
    ///    is `Completed` even if `PackState` later reads
    ///    `Cancelled` (conflict reported).
    /// 2. `Cancelled` in `PackState` revokes a live lease:
    ///    status `Cancelled` (conflict reported with the
    ///    preserve obligation).
    /// 3. A live lease is `Leased`; otherwise `Queued`.
    ///
    /// Jobs that vanished from `PackState` (undo of the
    /// enqueue) are dropped from the overlay unless they
    /// completed — a terminal fact is never un-happened.
    pub fn sync_from(&mut self, state: &PackState, leases: &LeaseBook) -> Vec<StatusConflict> {
        let mut conflicts = Vec::new();
        let mut next: BTreeMap<String, PackJobStatus2> = BTreeMap::new();
        for job in &state.jobs {
            let outcome = leases.outcome_for(&job.job_id);
            let lease = leases.lease_for(&job.job_id);
            let status = if let Some(outcome) = outcome {
                if job.status == PackJobStatus::Cancelled {
                    conflicts.push(StatusConflict {
                        job_id: job.job_id.clone(),
                        kind: "completed_then_cancelled".to_string(),
                        detail: "terminal outcome kept; cancel cannot un-complete a job"
                            .to_string(),
                    });
                }
                PackJobStatus2::Completed {
                    success: outcome.success,
                    output_len: outcome.output_len,
                    finished_at_ms: outcome.finished_at_ms,
                }
            } else if job.status == PackJobStatus::Cancelled {
                if let Some(lease) = lease {
                    conflicts.push(StatusConflict {
                        job_id: job.job_id.clone(),
                        kind: "cancelled_while_leased".to_string(),
                        detail: format!(
                            "lease of '{}' generation {} revoked; \
                             preserve_verified_artifacts={}",
                            lease.worker_id, lease.generation, job.preserve_verified_artifacts
                        ),
                    });
                }
                PackJobStatus2::Cancelled {
                    preserve_verified_artifacts: job.preserve_verified_artifacts,
                }
            } else if let Some(lease) = lease {
                PackJobStatus2::Leased {
                    worker_id: lease.worker_id.clone(),
                    generation: lease.generation,
                    lease_expires_ms: lease.lease_expires_ms,
                }
            } else {
                PackJobStatus2::Queued
            };
            next.insert(job.job_id.clone(), status);
        }
        // Keep completed facts for jobs no longer in state.
        for (job_id, status) in &self.statuses {
            if matches!(status, PackJobStatus2::Completed { .. }) && !next.contains_key(job_id) {
                next.insert(job_id.clone(), status.clone());
            }
        }
        self.statuses = next;
        conflicts
    }

    /// Apply one validated transition. Unknown job or an
    /// illegal move is an error and changes nothing.
    pub fn apply_transition(&mut self, job_id: &str, next: PackJobStatus2) -> Result<(), String> {
        let current = self
            .statuses
            .get(job_id)
            .ok_or_else(|| format!("no status for unknown job '{job_id}'"))?;
        if !current.can_transition_to(&next) {
            return Err(format!(
                "job '{job_id}' cannot move {current:?} -> {next:?}"
            ));
        }
        self.statuses.insert(job_id.to_string(), next);
        Ok(())
    }

    /// The one exit from `Cancelled`: explicit
    /// retry-after-cancel. Deliberately not reachable
    /// through `apply_transition`.
    pub fn requeue_after_cancel(&mut self, job_id: &str) -> Result<(), String> {
        match self.statuses.get(job_id) {
            Some(PackJobStatus2::Cancelled { .. }) => {
                self.statuses
                    .insert(job_id.to_string(), PackJobStatus2::Queued);
                Ok(())
            }
            Some(other) => Err(format!(
                "job '{job_id}' is {other:?}, not cancelled; requeue refused"
            )),
            None => Err(format!("no status for unknown job '{job_id}'")),
        }
    }

    /// Versioned JSON snapshot for session/journal storage.
    pub fn export_json(&self) -> Value {
        json!({
            "version": PACK_JOB_STATUS_VERSION,
            "statuses": self.statuses,
        })
    }

    pub fn import_json(value: &Value) -> Result<Self, String> {
        let version = value
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| "pack job status snapshot has no version".to_string())?;
        if version != u64::from(PACK_JOB_STATUS_VERSION) {
            return Err(format!(
                "pack job status snapshot version {version} != {PACK_JOB_STATUS_VERSION}"
            ));
        }
        let statuses: BTreeMap<String, PackJobStatus2> =
            serde_json::from_value(value.get("statuses").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("pack job status snapshot decode: {e}"))?;
        Ok(Self { statuses })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actuator_common::PackJobState;
    use crate::bind_worker_lease::LeaseFilter;

    fn job(job_id: &str, status: PackJobStatus) -> PackJobState {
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
            revoke_leases: status == PackJobStatus::Cancelled,
            preserve_verified_artifacts: status == PackJobStatus::Cancelled,
        }
    }

    fn leased(worker: &str, generation: u64, expiry: u64) -> PackJobStatus2 {
        PackJobStatus2::Leased {
            worker_id: worker.to_string(),
            generation,
            lease_expires_ms: expiry,
        }
    }

    #[test]
    fn legacy_migration_and_lossy_downgrade_are_explicit() {
        assert_eq!(
            PackJobStatus2::from_legacy(PackJobStatus::Queued, false),
            PackJobStatus2::Queued
        );
        assert_eq!(
            PackJobStatus2::from_legacy(PackJobStatus::Cancelled, true),
            PackJobStatus2::Cancelled {
                preserve_verified_artifacts: true
            }
        );
        assert_eq!(
            PackJobStatus2::Queued.to_legacy(),
            Some(PackJobStatus::Queued)
        );
        // No silent requeue of leased/finished work.
        assert_eq!(leased("w", 1, 10).to_legacy(), None);
        assert_eq!(
            PackJobStatus2::Completed {
                success: true,
                output_len: 3,
                finished_at_ms: 9,
            }
            .to_legacy(),
            None
        );
    }

    #[test]
    fn transition_table_fences_and_terminal_states() {
        assert!(PackJobStatus2::Queued.can_transition_to(&leased("w", 1, 10)));
        assert!(
            !PackJobStatus2::Queued.can_transition_to(&PackJobStatus2::Completed {
                success: true,
                output_len: 0,
                finished_at_ms: 1,
            })
        );
        // Renewal only by same holder+generation.
        assert!(leased("w", 1, 10).can_transition_to(&leased("w", 1, 20)));
        assert!(!leased("w", 1, 10).can_transition_to(&leased("other", 2, 20)));
        assert!(leased("w", 1, 10).can_transition_to(&PackJobStatus2::Queued));
        let done = PackJobStatus2::Completed {
            success: true,
            output_len: 3,
            finished_at_ms: 9,
        };
        assert!(done.can_transition_to(&done.clone()));
        assert!(!done.can_transition_to(&PackJobStatus2::Queued));
        assert!(!PackJobStatus2::Cancelled {
            preserve_verified_artifacts: true
        }
        .can_transition_to(&PackJobStatus2::Queued));
    }

    #[test]
    fn sync_derives_leased_completed_cancelled_with_conflicts() {
        let state = PackState {
            jobs: vec![
                job("pack-job-a", PackJobStatus::Queued),
                job("pack-job-b", PackJobStatus::Queued),
                job("pack-job-c", PackJobStatus::Cancelled),
            ],
            ..PackState::default()
        };
        let mut leases = LeaseBook::new();
        let first = leases
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 1_000, 60_000)
            .unwrap()
            .unwrap();
        leases
            .finish(
                &first.job.job_id,
                "worker-1",
                first.lease.generation,
                true,
                42,
                2_000,
            )
            .unwrap();
        let second = leases
            .lease_next(&state, "worker-2", &LeaseFilter::default(), 2_000, 60_000)
            .unwrap()
            .unwrap();
        assert_ne!(first.job.job_id, second.job.job_id);
        let mut book = StatusBook::new();
        let conflicts = book.sync_from(&state, &leases);
        assert!(conflicts.is_empty());
        assert!(matches!(
            book.status_for(&first.job.job_id),
            Some(PackJobStatus2::Completed {
                success: true,
                output_len: 42,
                ..
            })
        ));
        assert!(matches!(
            book.status_for(&second.job.job_id),
            Some(PackJobStatus2::Leased { worker_id, .. }) if worker_id == "worker-2"
        ));
        assert_eq!(
            book.status_for("pack-job-c"),
            Some(&PackJobStatus2::Cancelled {
                preserve_verified_artifacts: true
            })
        );
        assert_eq!(book.counts().get("completed"), Some(&1));
    }

    #[test]
    fn cancelled_while_leased_revokes_and_reports() {
        let mut state = PackState {
            jobs: vec![job("pack-job-a", PackJobStatus::Queued)],
            ..PackState::default()
        };
        let mut leases = LeaseBook::new();
        leases
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 60_000)
            .unwrap()
            .unwrap();
        state.jobs[0].status = PackJobStatus::Cancelled;
        state.jobs[0].preserve_verified_artifacts = true;
        let mut book = StatusBook::new();
        let conflicts = book.sync_from(&state, &leases);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].kind, "cancelled_while_leased");
        assert_eq!(
            book.status_for("pack-job-a"),
            Some(&PackJobStatus2::Cancelled {
                preserve_verified_artifacts: true
            })
        );
        // Explicit retry is the only way back.
        assert!(book
            .apply_transition("pack-job-a", PackJobStatus2::Queued)
            .is_err());
        book.requeue_after_cancel("pack-job-a").unwrap();
        assert_eq!(book.status_for("pack-job-a"), Some(&PackJobStatus2::Queued));
    }

    #[test]
    fn serde_snapshot_round_trips_and_rejects_other_versions() {
        let mut book = StatusBook::new();
        book.statuses
            .insert("pack-job-a".to_string(), leased("worker-1", 2, 99));
        let exported = book.export_json();
        assert_eq!(exported["statuses"]["pack-job-a"]["state"], "leased");
        assert_eq!(StatusBook::import_json(&exported).unwrap(), book);
        let mut wrong = exported.clone();
        wrong["version"] = json!(1);
        assert!(StatusBook::import_json(&wrong).is_err());
    }

    #[test]
    fn completed_fact_survives_job_vanishing_from_state() {
        let state = PackState {
            jobs: vec![job("pack-job-a", PackJobStatus::Queued)],
            ..PackState::default()
        };
        let mut leases = LeaseBook::new();
        let leased_job = leases
            .lease_next(&state, "worker-1", &LeaseFilter::default(), 0, 60_000)
            .unwrap()
            .unwrap();
        leases
            .finish(
                "pack-job-a",
                "worker-1",
                leased_job.lease.generation,
                false,
                0,
                10,
            )
            .unwrap();
        let mut book = StatusBook::new();
        book.sync_from(&state, &leases);
        // Undo of the enqueue removes the row; the terminal
        // fact stays in the overlay.
        book.sync_from(&PackState::default(), &LeaseBook::new());
        assert!(matches!(
            book.status_for("pack-job-a"),
            Some(PackJobStatus2::Completed { success: false, .. })
        ));
    }
}
