//! Phase F host binding: journal-replay coordinator
//! rebuild (Plan 3 G06 job queue, G08 distributed render,
//! G14 backup/recovery, D18 undo/recovery, D39 backup).
//!
//! Phase E `bind_coordinator` journals every durable
//! transition before changing memory and left "rebuilding
//! this table from a replayed journal" as integrator work.
//! This module is that rebuild, with the honesty the
//! journal format forces:
//!
//! The coordinator's journal bodies record
//! tenant/kind/priority/**payload_len**, claim
//! worker/generation/expiry, report success/**output_len**,
//! and cancel preserve-flag — they do **not** carry payload
//! or output bytes. A rebuild that pretended otherwise
//! would resurrect jobs with invented payloads. So:
//!
//! - [`rebuild_coordinator`] folds a replayed journal
//!   (`exec_journal::Replay`, e.g. from
//!   `host_journal::JournalFileHost::replayed`) into a
//!   [`RebuiltCoordinator`] table, validating every
//!   transition. Illegal transitions, orphan records, and
//!   malformed bodies are quarantined with reasons (or, in
//!   strict mode, fail the rebuild) — never silently
//!   applied, never silently dropped.
//! - Payload bytes come from an injected resolver
//!   (artifact store / submitter of record) and are
//!   length-checked against the journaled `payload_len`.
//!   A queued job whose payload cannot be resolved is
//!   marked unseedable, not seeded with empty bytes.
//! - Leases already expired at the injected `now_ms` are
//!   requeued with a fencing generation bump and listed;
//!   live leases are reported as leased (their holders may
//!   still heartbeat/report against a restored
//!   coordinator).
//! - [`seed_coordinator`] drives a fresh `Coordinator`
//!   through its public API with the seedable queued jobs.
//!   Leased/completed/cancelled jobs cannot be seeded that
//!   way — the public API has no restore constructor — so
//!   they are reported as skipped with reasons. Adding
//!   `Coordinator::restore(rebuilt, journal, ttl)` is the
//!   integrator edit this module specifies; until then a
//!   restart requeues only provably-queued work and says
//!   exactly what it did not restore.
//!
//! Worker registrations are not journaled (Phase E design)
//! and are therefore not rebuilt: workers re-register.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bind_coordinator::{Coordinator, QueuedJobSpec, SubmitOutcome};
use crate::bind_job_source::JournalSink;
use crate::exec_journal::{RecordKind, Replay};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebuiltState {
    Queued,
    Leased {
        worker_id: String,
        generation: u64,
        lease_expires_ms: u64,
    },
    Completed {
        success: bool,
        output_len: usize,
    },
    Cancelled {
        preserve_verified_artifacts: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebuiltJob {
    pub job_id: String,
    pub tenant: String,
    pub kind: String,
    pub priority_points: u64,
    pub payload_len: usize,
    /// Resolved payload bytes, length-checked. `None` =
    /// journal proves the job, bytes live elsewhere.
    #[serde(skip)]
    pub payload: Option<Vec<u8>>,
    pub state: RebuiltState,
    /// Last lease generation issued (fencing floor).
    pub generation: u64,
    pub attempts: u32,
    pub submit_seq: u64,
    pub last_record_seq: u64,
}

impl RebuiltJob {
    /// Seedable = queued with resolved payload bytes.
    pub fn seedable(&self) -> bool {
        matches!(self.state, RebuiltState::Queued) && self.payload.is_some()
    }

    pub fn spec(&self) -> Option<QueuedJobSpec> {
        self.payload.clone().map(|payload| QueuedJobSpec {
            job_id: self.job_id.clone(),
            tenant: self.tenant.clone(),
            kind: self.kind.clone(),
            priority_points: self.priority_points,
            payload,
        })
    }
}

/// A record the rebuild refused to apply, with why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantinedRecord {
    pub seq: u64,
    pub kind: String,
    pub key: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebuiltCounts {
    pub queued: usize,
    pub leased: usize,
    pub completed: usize,
    pub cancelled: usize,
    pub seedable: usize,
    pub quarantined: usize,
    pub ignored_records: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RebuiltCoordinator {
    /// In original submission order.
    pub jobs: Vec<RebuiltJob>,
    pub quarantined: Vec<QuarantinedRecord>,
    /// Leases expired at rebuild time, requeued + fenced.
    pub expired_leases_requeued: Vec<String>,
    pub ignored_records: usize,
    pub last_record_seq: Option<u64>,
}

impl RebuiltCoordinator {
    pub fn job(&self, job_id: &str) -> Option<&RebuiltJob> {
        self.jobs.iter().find(|job| job.job_id == job_id)
    }

    pub fn counts(&self) -> RebuiltCounts {
        let mut counts = RebuiltCounts {
            quarantined: self.quarantined.len(),
            ignored_records: self.ignored_records,
            ..RebuiltCounts::default()
        };
        for job in &self.jobs {
            match job.state {
                RebuiltState::Queued => counts.queued += 1,
                RebuiltState::Leased { .. } => counts.leased += 1,
                RebuiltState::Completed { .. } => counts.completed += 1,
                RebuiltState::Cancelled { .. } => counts.cancelled += 1,
            }
            if job.seedable() {
                counts.seedable += 1;
            }
        }
        counts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildOptions {
    /// Strict: first quarantinable record fails the whole
    /// rebuild. Non-strict: quarantine and continue.
    pub strict: bool,
    /// Leases expiring at or before this are requeued.
    /// `None` = keep leases exactly as journaled.
    pub now_ms: Option<u64>,
}

impl Default for RebuildOptions {
    fn default() -> Self {
        Self {
            strict: false,
            now_ms: None,
        }
    }
}

fn body_json(body: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(body).map_err(|e| format!("journal body is not JSON: {e}"))
}

fn str_field<'a>(body: &'a Value, field: &str) -> Result<&'a str, String> {
    body.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("journal body missing string field '{field}'"))
}

fn u64_field(body: &Value, field: &str) -> Result<u64, String> {
    body.get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("journal body missing u64 field '{field}'"))
}

fn bool_field(body: &Value, field: &str) -> Result<bool, String> {
    body.get(field)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("journal body missing bool field '{field}'"))
}

/// Fold a replayed journal into a coordinator table.
/// `resolve_payload(job_id, payload_len)` supplies bytes
/// the journal deliberately does not carry.
pub fn rebuild_coordinator(
    replay: &Replay,
    options: RebuildOptions,
    resolve_payload: &mut dyn FnMut(&str, usize) -> Option<Vec<u8>>,
) -> Result<RebuiltCoordinator, String> {
    let mut rebuilt = RebuiltCoordinator::default();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let mut next_submit_seq = 1u64;
    let mut previous_seq: Option<u64> = None;

    let quarantine = |rebuilt: &mut RebuiltCoordinator,
                      seq: u64,
                      kind: RecordKind,
                      key: &str,
                      reason: String|
     -> Result<(), String> {
        if options.strict {
            return Err(format!(
                "journal rebuild strict: record {seq} {kind:?} '{key}': {reason}"
            ));
        }
        rebuilt.quarantined.push(QuarantinedRecord {
            seq,
            kind: format!("{kind:?}"),
            key: key.to_string(),
            reason,
        });
        Ok(())
    };

    for record in &replay.records {
        if let Some(previous) = previous_seq {
            if record.seq <= previous {
                quarantine(
                    &mut rebuilt,
                    record.seq,
                    record.kind,
                    &record.key,
                    format!("record seq {} not after {previous}", record.seq),
                )?;
                continue;
            }
        }
        previous_seq = Some(record.seq);
        rebuilt.last_record_seq = Some(record.seq);
        let job_id = record.key.as_str();
        match record.kind {
            RecordKind::JobSubmitted => {
                let body = match body_json(&record.body) {
                    Ok(body) => body,
                    Err(reason) => {
                        quarantine(&mut rebuilt, record.seq, record.kind, job_id, reason)?;
                        continue;
                    }
                };
                let parsed = (|| {
                    Ok::<_, String>((
                        str_field(&body, "tenant")?.to_string(),
                        str_field(&body, "kind")?.to_string(),
                        u64_field(&body, "priority_points")?,
                        usize::try_from(u64_field(&body, "payload_len")?)
                            .map_err(|_| "payload_len does not fit usize".to_string())?,
                        body.get("retry_after_cancel")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ))
                })();
                let (tenant, kind, priority_points, payload_len, retry) = match parsed {
                    Ok(parsed) => parsed,
                    Err(reason) => {
                        quarantine(&mut rebuilt, record.seq, record.kind, job_id, reason)?;
                        continue;
                    }
                };
                if let Some(&position) = index.get(job_id) {
                    let (same_spec, state) = {
                        let existing = &rebuilt.jobs[position];
                        (
                            existing.tenant == tenant
                                && existing.kind == kind
                                && existing.priority_points == priority_points
                                && existing.payload_len == payload_len,
                            existing.state.clone(),
                        )
                    };
                    if !same_spec {
                        quarantine(
                            &mut rebuilt,
                            record.seq,
                            record.kind,
                            job_id,
                            "resubmission with a different spec".to_string(),
                        )?;
                        continue;
                    }
                    match state {
                        RebuiltState::Cancelled { .. } if retry => {
                            let existing = &mut rebuilt.jobs[position];
                            existing.generation += 1;
                            existing.state = RebuiltState::Queued;
                            existing.last_record_seq = record.seq;
                        }
                        RebuiltState::Completed { .. } => {
                            quarantine(
                                &mut rebuilt,
                                record.seq,
                                record.kind,
                                job_id,
                                "resubmission after completion".to_string(),
                            )?;
                        }
                        _ => {
                            // Idempotent duplicate submit.
                            rebuilt.jobs[position].last_record_seq = record.seq;
                        }
                    }
                    continue;
                }
                let payload = resolve_payload(job_id, payload_len)
                    .filter(|bytes| bytes.len() == payload_len);
                index.insert(job_id.to_string(), rebuilt.jobs.len());
                rebuilt.jobs.push(RebuiltJob {
                    job_id: job_id.to_string(),
                    tenant,
                    kind,
                    priority_points,
                    payload_len,
                    payload,
                    state: RebuiltState::Queued,
                    generation: 0,
                    attempts: 0,
                    submit_seq: next_submit_seq,
                    last_record_seq: record.seq,
                });
                next_submit_seq += 1;
            }
            RecordKind::JobClaimed
            | RecordKind::JobCompleted
            | RecordKind::JobFailed
            | RecordKind::JobCancelled => {
                let Some(&position) = index.get(job_id) else {
                    quarantine(
                        &mut rebuilt,
                        record.seq,
                        record.kind,
                        job_id,
                        "record for a job with no submission".to_string(),
                    )?;
                    continue;
                };
                let body = match body_json(&record.body) {
                    Ok(body) => body,
                    Err(reason) => {
                        quarantine(&mut rebuilt, record.seq, record.kind, job_id, reason)?;
                        continue;
                    }
                };
                let outcome: Result<(), String> = (|| {
                    let job = &mut rebuilt.jobs[position];
                    match record.kind {
                        RecordKind::JobClaimed => {
                            if job.state != RebuiltState::Queued {
                                return Err(format!(
                                    "claim of a job in state {:?}",
                                    job.state
                                ));
                            }
                            let worker_id = str_field(&body, "worker_id")?.to_string();
                            let generation = u64_field(&body, "generation")?;
                            let lease_expires_ms = u64_field(&body, "lease_expires_ms")?;
                            job.generation = generation;
                            job.attempts += 1;
                            job.state = RebuiltState::Leased {
                                worker_id,
                                generation,
                                lease_expires_ms,
                            };
                        }
                        RecordKind::JobCompleted | RecordKind::JobFailed => {
                            let success = record.kind == RecordKind::JobCompleted;
                            if let RebuiltState::Completed {
                                success: previous, ..
                            } = job.state
                            {
                                if previous == success {
                                    return Ok(()); // duplicate report
                                }
                                return Err("conflicting terminal report".to_string());
                            }
                            let holder = match &job.state {
                                RebuiltState::Leased { worker_id, .. } => worker_id.clone(),
                                other => {
                                    return Err(format!(
                                        "terminal report for a job in state {other:?}"
                                    ))
                                }
                            };
                            let worker_id = str_field(&body, "worker_id")?;
                            if worker_id != holder {
                                return Err(format!(
                                    "terminal report from '{worker_id}', leased to '{holder}'"
                                ));
                            }
                            let output_len = usize::try_from(u64_field(&body, "output_len")?)
                                .map_err(|_| "output_len does not fit usize".to_string())?;
                            job.state = RebuiltState::Completed {
                                success,
                                output_len,
                            };
                        }
                        RecordKind::JobCancelled => {
                            if matches!(job.state, RebuiltState::Completed { .. }) {
                                return Err("cancel after completion".to_string());
                            }
                            if !matches!(job.state, RebuiltState::Cancelled { .. }) {
                                let preserve = bool_field(
                                    &body,
                                    "preserve_verified_artifacts",
                                )?;
                                job.generation += 1;
                                job.state = RebuiltState::Cancelled {
                                    preserve_verified_artifacts: preserve,
                                };
                            }
                        }
                        _ => unreachable!("matched kinds only"),
                    }
                    Ok(())
                })();
                match outcome {
                    Ok(()) => rebuilt.jobs[position].last_record_seq = record.seq,
                    Err(reason) => {
                        quarantine(&mut rebuilt, record.seq, record.kind, job_id, reason)?
                    }
                }
            }
            RecordKind::JobProgress
            | RecordKind::ArtifactCommitted
            | RecordKind::Checkpoint
            | RecordKind::SnapshotMarker => {
                // Real records, not coordinator-table state.
                rebuilt.ignored_records += 1;
            }
        }
    }

    if let Some(now_ms) = options.now_ms {
        for job in &mut rebuilt.jobs {
            let expired = matches!(
                &job.state,
                RebuiltState::Leased { lease_expires_ms, .. } if *lease_expires_ms <= now_ms
            );
            if expired {
                job.generation += 1;
                job.state = RebuiltState::Queued;
                rebuilt.expired_leases_requeued.push(job.job_id.clone());
            }
        }
    }
    Ok(rebuilt)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedReport {
    pub submitted: Vec<String>,
    /// (job_id, why it was not seeded)
    pub skipped: Vec<(String, String)>,
}

/// Seed a fresh coordinator with the provably-queued,
/// payload-resolved jobs, in submission order. Everything
/// else is skipped with a reason (see module docs: no
/// restore constructor exists yet). Note the seeded
/// submits are journaled again by the coordinator — the
/// integrator should seed into a fresh journal segment or
/// adopt `Coordinator::restore` when it lands.
pub fn seed_coordinator<J>(
    coordinator: &mut Coordinator<J>,
    rebuilt: &RebuiltCoordinator,
) -> Result<SeedReport, String>
where
    J: JournalSink,
{
    let mut report = SeedReport::default();
    for job in &rebuilt.jobs {
        if !job.seedable() {
            let reason = match &job.state {
                RebuiltState::Queued => {
                    "queued but payload bytes unresolved (journal carries payload_len only)"
                        .to_string()
                }
                RebuiltState::Leased { worker_id, .. } => {
                    format!("leased to '{worker_id}'; needs Coordinator::restore")
                }
                RebuiltState::Completed { .. } => {
                    "completed; needs Coordinator::restore".to_string()
                }
                RebuiltState::Cancelled { .. } => {
                    "cancelled; needs Coordinator::restore".to_string()
                }
            };
            report.skipped.push((job.job_id.clone(), reason));
            continue;
        }
        let Some(spec) = job.spec() else {
            report
                .skipped
                .push((job.job_id.clone(), "payload vanished before seed".to_string()));
            continue;
        };
        match coordinator.submit(spec)? {
            SubmitOutcome::Queued | SubmitOutcome::RequeuedAfterCancel => {
                report.submitted.push(job.job_id.clone())
            }
            SubmitOutcome::Duplicate => report
                .skipped
                .push((job.job_id.clone(), "already in coordinator".to_string())),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec_journal::{journal_header, replay, JournalRecord};

    fn journal(records: &[(RecordKind, &str, Value)]) -> Replay {
        let mut bytes = journal_header();
        let mut prev_hash = 0u64;
        for (index, (kind, key, body)) in records.iter().enumerate() {
            let record = JournalRecord::new(
                index as u64 + 1,
                *kind,
                key,
                serde_json::to_vec(body).unwrap(),
                prev_hash,
            );
            prev_hash = record.hash;
            bytes.extend_from_slice(&record.encode().unwrap());
        }
        replay(&bytes).unwrap()
    }

    fn submitted(tenant: &str, payload_len: u64, retry: bool) -> Value {
        serde_json::json!({
            "tenant": tenant, "kind": "render", "priority_points": 100,
            "payload_len": payload_len, "retry_after_cancel": retry,
        })
    }

    fn resolver(payloads: &[(&str, &[u8])]) -> impl FnMut(&str, usize) -> Option<Vec<u8>> {
        let owned: Vec<(String, Vec<u8>)> = payloads
            .iter()
            .map(|(id, bytes)| (id.to_string(), bytes.to_vec()))
            .collect();
        move |job_id, _| {
            owned
                .iter()
                .find(|(id, _)| id == job_id)
                .map(|(_, bytes)| bytes.clone())
        }
    }

    #[test]
    fn rebuilds_queued_leased_completed_cancelled() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 3, false)),
            (RecordKind::JobSubmitted, "job-b", submitted("t", 0, false)),
            (RecordKind::JobSubmitted, "job-c", submitted("t", 0, false)),
            (RecordKind::JobSubmitted, "job-d", submitted("t", 0, false)),
            (
                RecordKind::JobClaimed,
                "job-b",
                serde_json::json!({"worker_id": "w1", "generation": 1, "lease_expires_ms": 5000}),
            ),
            (
                RecordKind::JobClaimed,
                "job-c",
                serde_json::json!({"worker_id": "w1", "generation": 1, "lease_expires_ms": 5000}),
            ),
            (
                RecordKind::JobCompleted,
                "job-c",
                serde_json::json!({"worker_id": "w1", "success": true, "output_len": 7}),
            ),
            (
                RecordKind::JobCancelled,
                "job-d",
                serde_json::json!({"preserve_verified_artifacts": true}),
            ),
            (RecordKind::Checkpoint, "host", serde_json::json!({})),
        ]);
        let mut resolve = resolver(&[("job-a", b"abc")]);
        let rebuilt =
            rebuild_coordinator(&replay, RebuildOptions::default(), &mut resolve).unwrap();
        let counts = rebuilt.counts();
        assert_eq!(
            (counts.queued, counts.leased, counts.completed, counts.cancelled),
            (1, 1, 1, 1)
        );
        assert_eq!(counts.seedable, 1);
        assert_eq!(counts.ignored_records, 1);
        assert!(rebuilt.quarantined.is_empty());
        assert_eq!(
            rebuilt.job("job-c").unwrap().state,
            RebuiltState::Completed {
                success: true,
                output_len: 7
            }
        );
    }

    #[test]
    fn unresolved_or_wrong_length_payload_is_not_seedable() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 3, false)),
            (RecordKind::JobSubmitted, "job-b", submitted("t", 3, false)),
        ]);
        // job-a unresolved, job-b wrong length.
        let mut resolve = resolver(&[("job-b", b"x")]);
        let rebuilt =
            rebuild_coordinator(&replay, RebuildOptions::default(), &mut resolve).unwrap();
        assert_eq!(rebuilt.counts().seedable, 0);
        assert!(rebuilt.jobs.iter().all(|job| job.payload.is_none()));
    }

    #[test]
    fn illegal_transitions_quarantine_and_strict_fails() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 0, false)),
            // Report without a claim.
            (
                RecordKind::JobCompleted,
                "job-a",
                serde_json::json!({"worker_id": "w1", "success": true, "output_len": 0}),
            ),
            // Orphan claim.
            (
                RecordKind::JobClaimed,
                "job-ghost",
                serde_json::json!({"worker_id": "w1", "generation": 1, "lease_expires_ms": 5}),
            ),
        ]);
        let mut resolve = resolver(&[]);
        let rebuilt =
            rebuild_coordinator(&replay, RebuildOptions::default(), &mut resolve).unwrap();
        assert_eq!(rebuilt.quarantined.len(), 2);
        assert_eq!(rebuilt.job("job-a").unwrap().state, RebuiltState::Queued);
        let mut resolve = resolver(&[]);
        assert!(rebuild_coordinator(
            &replay,
            RebuildOptions {
                strict: true,
                now_ms: None
            },
            &mut resolve
        )
        .is_err());
    }

    #[test]
    fn expired_lease_requeues_with_fencing_bump() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 0, false)),
            (
                RecordKind::JobClaimed,
                "job-a",
                serde_json::json!({"worker_id": "w1", "generation": 3, "lease_expires_ms": 1000}),
            ),
        ]);
        let mut resolve = resolver(&[]);
        let rebuilt = rebuild_coordinator(
            &replay,
            RebuildOptions {
                strict: false,
                now_ms: Some(1_000),
            },
            &mut resolve,
        )
        .unwrap();
        let job = rebuilt.job("job-a").unwrap();
        assert_eq!(job.state, RebuiltState::Queued);
        assert_eq!(job.generation, 4);
        assert_eq!(rebuilt.expired_leases_requeued, vec!["job-a".to_string()]);
    }

    #[test]
    fn retry_after_cancel_requeues_but_conflicting_spec_quarantines() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 0, false)),
            (
                RecordKind::JobCancelled,
                "job-a",
                serde_json::json!({"preserve_verified_artifacts": false}),
            ),
            (RecordKind::JobSubmitted, "job-a", submitted("t", 0, true)),
            (RecordKind::JobSubmitted, "job-a", submitted("other", 0, true)),
        ]);
        let mut resolve = resolver(&[]);
        let rebuilt =
            rebuild_coordinator(&replay, RebuildOptions::default(), &mut resolve).unwrap();
        assert_eq!(rebuilt.job("job-a").unwrap().state, RebuiltState::Queued);
        assert_eq!(rebuilt.quarantined.len(), 1);
    }

    #[derive(Default)]
    struct FakeJournal {
        records: usize,
    }
    impl JournalSink for FakeJournal {
        fn append_record(
            &mut self,
            _kind: RecordKind,
            _key: &str,
            _body: Vec<u8>,
        ) -> Result<u64, String> {
            self.records += 1;
            Ok(self.records as u64)
        }
    }

    #[test]
    fn seed_submits_only_seedable_and_reports_skips() {
        let replay = journal(&[
            (RecordKind::JobSubmitted, "job-a", submitted("t", 3, false)),
            (RecordKind::JobSubmitted, "job-b", submitted("t", 3, false)),
            (RecordKind::JobSubmitted, "job-c", submitted("t", 0, false)),
            (
                RecordKind::JobCancelled,
                "job-c",
                serde_json::json!({"preserve_verified_artifacts": true}),
            ),
        ]);
        let mut resolve = resolver(&[("job-a", b"abc")]);
        let rebuilt =
            rebuild_coordinator(&replay, RebuildOptions::default(), &mut resolve).unwrap();
        let mut coordinator = Coordinator::new(FakeJournal::default(), 60_000).unwrap();
        let report = seed_coordinator(&mut coordinator, &rebuilt).unwrap();
        assert_eq!(report.submitted, vec!["job-a".to_string()]);
        assert_eq!(report.skipped.len(), 2);
        assert_eq!(coordinator.counts().queued, 1);
        // Seeded job is claimable through the real coordinator.
        coordinator.register_worker("w1", None).unwrap();
        let claimed = coordinator.claim("w1", 0).unwrap().unwrap();
        assert_eq!(claimed.job_id, "job-a");
        assert_eq!(claimed.payload, b"abc".to_vec());
    }
}
