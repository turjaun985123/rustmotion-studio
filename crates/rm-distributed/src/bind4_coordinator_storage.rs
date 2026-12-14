//! Phase H live adoption: coordinator restore as the
//! live coordinator's storage (Plan 2 WS16
//! RM-1751/RM-1754/RM-1774; Plan 3 G06 job queue, G08
//! distributed render, G14 backup/recovery).
//!
//! Phase G (`bind3_coordinator_restore`) proved restore
//! semantics on a parallel table and named the remaining
//! step: "`Coordinator::restore` as the live
//! coordinator's storage". A parallel table is exactly
//! how restarts lose jobs — the live `Coordinator` seeds
//! only queued jobs, the restored table knows the leased
//! and completed ones, and whichever the host happens to
//! call wins. This module removes the fork:
//!
//! - [`LiveCoordinator`] is one type with two
//!   constructors — `new` (empty journal) and `restore`
//!   (rebuilt journal) — over the restored table as its
//!   only storage. Fresh and restored coordinators run
//!   identical submit/claim/heartbeat/report/cancel/
//!   release code, so a job submitted before a restart
//!   and a job submitted after it are indistinguishable
//!   to workers. There is no seed path to fall back to.
//! - The binding protocol is answered here too
//!   ([`LiveCoordinator::handle_frame`], same frames and
//!   refusal shapes as `bind_coordinator`), so the
//!   integrator swaps one type name in the host and the
//!   worker side cannot tell a restored coordinator from
//!   a fresh one — except that its pre-restart lease is
//!   still honoured, which is the point.
//! - [`LiveCoordinator::snapshot_json`] /
//!   [`LiveCoordinator::from_snapshot`] carry the table
//!   across a storage boundary (session file, operator
//!   inspection) with the journal's honesty rules:
//!   payload and output bytes are never in the snapshot,
//!   queued jobs restore blocked until bytes resolve by
//!   exact length, completed jobs judge duplicates by
//!   success + output length, generation floors survive
//!   so fencing never reissues a generation.
//! - Journal-before-change is inherited from the table:
//!   a failing injected journal leaves counts and states
//!   exactly as they were, on fresh and restored tables
//!   alike (tested both ways).
//!
//! Honesty boundary: new file only. `bind_coordinator::
//! Coordinator` still exists until the integrator points
//! the host at this type and deletes the seed path;
//! worker registrations still re-register after restart
//! (they are not journaled); remote transport with
//! TLS/auth is unchanged and unclaimed. Unverified until
//! CI runs the tests.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::bind2_journal_rebuild::RebuiltCoordinator;
use crate::bind3_coordinator_restore::{
    plan_restore, RestoreOptions, RestorePlan, RestoredCoordinator, RestoredEntry, RestoredState,
};
use crate::bind_coordinator::{CoordinatorCounts, QueuedJobSpec, SubmitOutcome};
use crate::bind_job_source::{
    BindReport, BindRequest, BindResponse, GrantedJob, JournalSink, BIND_PROTOCOL_VERSION,
};
use crate::exec_transport::MessageKind;
use crate::host_worker::{ClaimedJob, HeartbeatOutcome};

pub const COORDINATOR_SNAPSHOT_VERSION: u32 = 1;

/// The live coordinator: restored-table storage for both
/// fresh and restarted runs. See module docs.
pub struct LiveCoordinator<J>
where
    J: JournalSink,
{
    inner: RestoredCoordinator<J>,
    /// Every job id this coordinator has ever held, in
    /// first-seen order. The table exposes entry lookup,
    /// not enumeration, so snapshot completeness is
    /// tracked here instead of guessed from the restore
    /// report (which cannot know post-restore submits).
    known_job_ids: Vec<String>,
}

impl<J> LiveCoordinator<J>
where
    J: JournalSink,
{
    /// Fresh coordinator over an empty table. Same
    /// storage and semantics as a restored one; the only
    /// difference is there is nothing to restore.
    pub fn new(journal: J, lease_ttl_ms: u64) -> Result<Self, String> {
        Self::restore(
            &RebuiltCoordinator::default(),
            journal,
            lease_ttl_ms,
            RestoreOptions::default(),
        )
    }

    /// Restart constructor: validate the rebuilt journal
    /// table and adopt it as live storage. Quarantined
    /// records refuse unless the operator opts in;
    /// expired leases requeue fenced when `now_ms` is
    /// given; unresolved payloads restore blocked.
    pub fn restore(
        rebuilt: &RebuiltCoordinator,
        journal: J,
        lease_ttl_ms: u64,
        options: RestoreOptions,
    ) -> Result<Self, String> {
        let inner = RestoredCoordinator::restore(rebuilt, journal, lease_ttl_ms, options)?;
        let known_job_ids = inner
            .plan_report
            .entries
            .iter()
            .map(|entry| entry.job_id.clone())
            .collect();
        Ok(Self {
            inner,
            known_job_ids,
        })
    }

    /// What restore brought back and left out. Empty
    /// report for a fresh coordinator.
    pub fn restore_report(&self) -> &RestorePlan {
        &self.inner.plan_report
    }

    pub fn journal(&self) -> &J {
        self.inner.journal()
    }

    pub fn counts(&self) -> CoordinatorCounts {
        self.inner.counts()
    }

    pub fn entry(&self, job_id: &str) -> Option<&RestoredEntry> {
        self.inner.entry(job_id)
    }

    /// Jobs visible but not claimable because their
    /// payload bytes were never journaled. The operator
    /// surface for "restore worked, bytes owed".
    pub fn blocked_payloads(&self) -> Vec<String> {
        self.restore_report().blocked_payloads.clone()
    }

    pub fn register_worker(
        &mut self,
        worker_id: &str,
        tenant: Option<String>,
    ) -> Result<(), String> {
        self.inner.register_worker(worker_id, tenant)
    }

    pub fn submit(&mut self, spec: QueuedJobSpec) -> Result<SubmitOutcome, String> {
        let job_id = spec.job_id.clone();
        let outcome = self.inner.submit(spec)?;
        if !self.known_job_ids.contains(&job_id) {
            self.known_job_ids.push(job_id);
        }
        Ok(outcome)
    }

    pub fn claim(&mut self, worker_id: &str, now_ms: u64) -> Result<Option<ClaimedJob>, String> {
        self.inner.claim(worker_id, now_ms)
    }

    pub fn heartbeat(
        &mut self,
        worker_id: &str,
        job_ids: &[String],
        now_ms: u64,
    ) -> Result<HeartbeatOutcome, String> {
        self.inner.heartbeat(worker_id, job_ids, now_ms)
    }

    pub fn report(
        &mut self,
        worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
        now_ms: u64,
    ) -> Result<(), String> {
        self.inner
            .report(worker_id, job_id, success, output, now_ms)
    }

    pub fn cancel(
        &mut self,
        job_id: &str,
        preserve_verified_artifacts: bool,
    ) -> Result<(), String> {
        self.inner.cancel(job_id, preserve_verified_artifacts)
    }

    pub fn release(&mut self, worker_id: &str, job_ids: &[String]) -> Result<Vec<String>, String> {
        self.inner.release(worker_id, job_ids)
    }

    pub fn expire_leases(&mut self, now_ms: u64) -> Vec<String> {
        self.inner.expire_leases(now_ms)
    }

    pub fn resolve_payload(&mut self, job_id: &str, payload: Vec<u8>) -> Result<(), String> {
        self.inner.resolve_payload(job_id, payload)
    }

    /// Answer one binding-protocol frame with the same
    /// shapes and refusal discipline as the legacy live
    /// coordinator, so swapping storage is invisible to
    /// workers. Malformed frames are `Err`; coordinator
    /// refusals are `granted: false` responses.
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
                    Ok(()) => BindResponse::granted(report.request_id, "report", &report.worker_id),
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
            "register" => match self.register_worker(&request.worker_id, request.tenant.clone()) {
                Ok(()) => BindResponse::granted(request.request_id, "register", &request.worker_id),
                Err(error) => refused(error),
            },
            "claim" => match self.claim(&request.worker_id, now_ms) {
                Ok(Some(job)) => {
                    let mut response =
                        BindResponse::granted(request.request_id, "claim", &request.worker_id);
                    response.job = Some(GrantedJob {
                        job_id: job.job_id,
                        lease_expires_ms: job.lease_expires_ms,
                        payload: job.payload,
                    });
                    response
                }
                Ok(None) => {
                    BindResponse::refused(request.request_id, "claim", &request.worker_id, None)
                }
                Err(error) => refused(error),
            },
            "heartbeat" => match self.heartbeat(&request.worker_id, &request.job_ids, now_ms) {
                Ok((renewed, lost)) => {
                    let mut response =
                        BindResponse::granted(request.request_id, "heartbeat", &request.worker_id);
                    response.renewed = renewed;
                    response.lost = lost;
                    response
                }
                Err(error) => refused(error),
            },
            "release" => match self.release(&request.worker_id, &request.job_ids) {
                Ok(released) => {
                    let mut response =
                        BindResponse::granted(request.request_id, "release", &request.worker_id);
                    response.released = released;
                    response
                }
                Err(error) => refused(error),
            },
            other => refused(format!("unknown bind op '{other}'")),
        }
    }

    /// Versioned snapshot of the table. Payload/output
    /// bytes are excluded by construction (the entry
    /// type skips them); lengths and generation floors
    /// are kept, so a snapshot restore is exactly as
    /// honest as a journal restore.
    pub fn snapshot_json(&self) -> Value {
        json!({
            "version": COORDINATOR_SNAPSHOT_VERSION,
            "counts": counts_json(self.counts()),
            "entries": self.snapshot_entries(),
        })
    }

    fn snapshot_entries(&self) -> Vec<RestoredEntry> {
        let mut entries: Vec<RestoredEntry> = self
            .known_job_ids
            .iter()
            .filter_map(|job_id| self.inner.entry(job_id).cloned())
            .collect();
        entries.sort_by_key(|entry| entry.submit_seq);
        entries
    }

    /// Rebuild a live coordinator from a snapshot plus
    /// an injected journal. Queued entries restore
    /// blocked (bytes owed, exact length); leased
    /// entries keep holder/generation/expiry; completed
    /// entries judge duplicates by success + length.
    pub fn from_snapshot(snapshot: &Value, journal: J, lease_ttl_ms: u64) -> Result<Self, String> {
        let parsed: CoordinatorSnapshot = serde_json::from_value(snapshot.clone())
            .map_err(|e| format!("coordinator snapshot decode: {e}"))?;
        if parsed.version != COORDINATOR_SNAPSHOT_VERSION {
            return Err(format!(
                "coordinator snapshot version {} != {COORDINATOR_SNAPSHOT_VERSION}",
                parsed.version
            ));
        }
        let rebuilt = rebuilt_from_entries(&parsed.entries)?;
        Self::restore(&rebuilt, journal, lease_ttl_ms, RestoreOptions::default())
    }
}

fn counts_json(counts: CoordinatorCounts) -> Value {
    json!({
        "queued": counts.queued,
        "leased": counts.leased,
        "completed": counts.completed,
        "cancelled": counts.cancelled,
        "workers": counts.workers,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct CoordinatorSnapshot {
    version: u32,
    #[serde(default)]
    counts: Value,
    entries: Vec<RestoredEntry>,
}

/// Convert snapshot entries back into the rebuilt shape
/// restore validates. Payload bytes are absent by
/// construction; `payload_len` carries the truth.
fn rebuilt_from_entries(entries: &[RestoredEntry]) -> Result<RebuiltCoordinator, String> {
    use crate::bind2_journal_rebuild::{RebuiltJob, RebuiltState};
    let mut jobs = Vec::new();
    for entry in entries {
        let state = match &entry.state {
            RestoredState::Queued => RebuiltState::Queued,
            RestoredState::Leased {
                worker_id,
                generation,
                lease_expires_ms,
            } => RebuiltState::Leased {
                worker_id: worker_id.clone(),
                generation: *generation,
                lease_expires_ms: *lease_expires_ms,
            },
            RestoredState::Completed {
                success,
                output_len,
                ..
            } => RebuiltState::Completed {
                success: *success,
                output_len: *output_len,
            },
            RestoredState::Cancelled {
                preserve_verified_artifacts,
            } => RebuiltState::Cancelled {
                preserve_verified_artifacts: *preserve_verified_artifacts,
            },
        };
        jobs.push(RebuiltJob {
            job_id: entry.job_id.clone(),
            tenant: entry.tenant.clone(),
            kind: entry.kind.clone(),
            priority_points: entry.priority_points,
            payload_len: entry.payload_len,
            payload: None,
            state,
            generation: entry.generation,
            attempts: entry.attempts,
            submit_seq: entry.submit_seq,
            last_record_seq: entry.submit_seq,
        });
    }
    // Validate through the same plan restore uses, so a
    // snapshot cannot smuggle what a journal could not.
    let rebuilt = RebuiltCoordinator {
        jobs,
        ..RebuiltCoordinator::default()
    };
    plan_restore(&rebuilt, RestoreOptions::default())?;
    Ok(rebuilt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind2_journal_rebuild::{RebuiltJob, RebuiltState};
    use crate::exec_journal::RecordKind;

    #[derive(Default)]
    struct RecordingJournal {
        records: Vec<(RecordKind, String)>,
        fail: bool,
    }

    impl JournalSink for RecordingJournal {
        fn append_record(
            &mut self,
            kind: RecordKind,
            key: &str,
            _body: Vec<u8>,
        ) -> Result<u64, String> {
            if self.fail {
                return Err("journal unavailable (injected)".to_string());
            }
            self.records.push((kind, key.to_string()));
            Ok(self.records.len() as u64)
        }
    }

    fn spec(job_id: &str, priority_points: u64) -> QueuedJobSpec {
        QueuedJobSpec {
            job_id: job_id.to_string(),
            tenant: "local".to_string(),
            kind: "render_chunk".to_string(),
            priority_points,
            payload: format!("payload-{job_id}").into_bytes(),
        }
    }

    fn rebuilt_job(job_id: &str, state: RebuiltState, submit_seq: u64) -> RebuiltJob {
        RebuiltJob {
            job_id: job_id.to_string(),
            tenant: "local".to_string(),
            kind: "render_chunk".to_string(),
            priority_points: 100,
            payload_len: 3,
            payload: Some(b"abc".to_vec()),
            state,
            generation: 1,
            attempts: 1,
            submit_seq,
            last_record_seq: submit_seq,
        }
    }

    fn frame(op: &str, worker_id: &str) -> Vec<u8> {
        serde_json::to_vec(&BindRequest {
            version: BIND_PROTOCOL_VERSION,
            request_id: 7,
            op: op.to_string(),
            worker_id: worker_id.to_string(),
            tenant: None,
            job_ids: Vec::new(),
        })
        .unwrap()
    }

    fn response(bytes: &[u8]) -> BindResponse {
        serde_json::from_slice(bytes).unwrap()
    }

    #[test]
    fn fresh_and_restored_share_one_storage_and_protocol() {
        // Fresh: submit, register, claim over frames.
        let mut fresh = LiveCoordinator::new(RecordingJournal::default(), 60_000).unwrap();
        fresh.submit(spec("job-a", 100)).unwrap();
        let (_, bytes) = fresh
            .handle_frame(MessageKind::ClaimRequest, &frame("register", "w1"), 1_000)
            .unwrap()
            .unwrap();
        assert!(response(&bytes).granted);
        let (_, bytes) = fresh
            .handle_frame(MessageKind::ClaimRequest, &frame("claim", "w1"), 1_000)
            .unwrap()
            .unwrap();
        let claimed = response(&bytes).job.unwrap();
        assert_eq!(claimed.job_id, "job-a");

        // Restored: pre-restart lease honoured over the
        // same frames; holder reports, stranger fenced.
        let rebuilt = RebuiltCoordinator {
            jobs: vec![
                rebuilt_job(
                    "job-leased",
                    RebuiltState::Leased {
                        worker_id: "w1".to_string(),
                        generation: 1,
                        lease_expires_ms: 60_000,
                    },
                    1,
                ),
                rebuilt_job("job-queued", RebuiltState::Queued, 2),
                rebuilt_job(
                    "job-done",
                    RebuiltState::Completed {
                        success: true,
                        output_len: 4,
                    },
                    3,
                ),
                rebuilt_job(
                    "job-axed",
                    RebuiltState::Cancelled {
                        preserve_verified_artifacts: true,
                    },
                    4,
                ),
            ],
            ..RebuiltCoordinator::default()
        };
        let mut restored = LiveCoordinator::restore(
            &rebuilt,
            RecordingJournal::default(),
            60_000,
            RestoreOptions::default(),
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
        restored.register_worker("w1", None).unwrap();
        restored.register_worker("w2", None).unwrap();
        assert!(restored
            .report("w2", "job-leased", true, b"out", 2_000)
            .is_err());
        restored
            .report("w1", "job-leased", true, b"out", 2_000)
            .unwrap();
        // Duplicate completed report judged by length.
        restored
            .report("w1", "job-done", true, b"1234", 2_000)
            .unwrap();
        assert!(restored
            .report("w1", "job-done", true, b"123", 2_000)
            .is_err());
        // Queued job claims with its resolved payload.
        let claimed = restored.claim("w2", 2_000).unwrap().unwrap();
        assert_eq!(claimed.job_id, "job-queued");
        assert_eq!(claimed.payload, b"abc".to_vec());
        // Cancelled retries by identical resubmit. The
        // rebuilt payload was "abc", so the spec must
        // carry those bytes to prove identity.
        let retry = QueuedJobSpec {
            payload: b"abc".to_vec(),
            ..spec("job-axed", 100)
        };
        assert_eq!(
            restored.submit(retry).unwrap(),
            SubmitOutcome::RequeuedAfterCancel
        );
    }

    #[test]
    fn snapshot_round_trip_blocks_payloads_keeps_fencing() {
        let rebuilt = RebuiltCoordinator {
            jobs: vec![
                rebuilt_job("job-queued", RebuiltState::Queued, 1),
                rebuilt_job(
                    "job-done",
                    RebuiltState::Completed {
                        success: true,
                        output_len: 4,
                    },
                    2,
                ),
            ],
            ..RebuiltCoordinator::default()
        };
        let live = LiveCoordinator::restore(
            &rebuilt,
            RecordingJournal::default(),
            60_000,
            RestoreOptions::default(),
        )
        .unwrap();
        let snapshot = live.snapshot_json();
        assert_eq!(snapshot["version"], COORDINATOR_SNAPSHOT_VERSION);
        // No payload bytes anywhere in the snapshot.
        assert!(!snapshot.to_string().contains("abc"));

        let mut restored =
            LiveCoordinator::from_snapshot(&snapshot, RecordingJournal::default(), 60_000).unwrap();
        assert_eq!(restored.blocked_payloads(), vec!["job-queued".to_string()]);
        restored.register_worker("w1", None).unwrap();
        // Blocked: visible, never claimable with invented bytes.
        assert!(restored.claim("w1", 1_000).unwrap().is_none());
        // Wrong length refused; exact length unblocks.
        assert!(restored
            .resolve_payload("job-queued", b"ab".to_vec())
            .is_err());
        restored
            .resolve_payload("job-queued", b"xyz".to_vec())
            .unwrap();
        let claimed = restored.claim("w1", 1_000).unwrap().unwrap();
        assert_eq!(claimed.payload, b"xyz".to_vec());
        // Generation floor survived: first claim after
        // snapshot is generation 2, never a reissue of 1.
        match &restored.entry("job-queued").unwrap().state {
            RestoredState::Leased { generation, .. } => assert_eq!(*generation, 2),
            other => panic!("expected leased, got {other:?}"),
        }
        // Completed duplicate still judged by length.
        restored
            .report("w1", "job-done", true, b"1234", 2_000)
            .unwrap();
        assert!(LiveCoordinator::from_snapshot(
            &json!({"version": 99, "entries": []}),
            RecordingJournal::default(),
            60_000,
        )
        .is_err());
    }

    #[test]
    fn journal_failure_leaves_live_table_unchanged() {
        let mut live = LiveCoordinator::new(
            RecordingJournal {
                records: Vec::new(),
                fail: true,
            },
            60_000,
        )
        .unwrap();
        assert!(live.submit(spec("job-a", 100)).is_err());
        assert_eq!(live.counts().queued, 0);
        assert!(live.entry("job-a").is_none());
    }

    #[test]
    fn snapshot_includes_post_restore_submits() {
        let mut live = LiveCoordinator::new(RecordingJournal::default(), 60_000).unwrap();
        live.submit(spec("job-new", 100)).unwrap();
        let snapshot = live.snapshot_json();
        let entries = snapshot["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["job_id"], "job-new");
        let restored =
            LiveCoordinator::from_snapshot(&snapshot, RecordingJournal::default(), 60_000).unwrap();
        assert_eq!(restored.counts().queued, 1);
        assert_eq!(restored.blocked_payloads().len(), 1);
    }

    #[test]
    fn malformed_frames_refused_not_answered() {
        let mut live = LiveCoordinator::new(RecordingJournal::default(), 60_000).unwrap();
        assert!(live
            .handle_frame(MessageKind::ClaimRequest, b"{not json", 1_000)
            .is_err());
        assert!(live.handle_frame(MessageKind::Hello, b"{}", 1_000).is_err());
        let (_, bytes) = live
            .handle_frame(MessageKind::ClaimRequest, &frame("bogus", "w1"), 1_000)
            .unwrap()
            .unwrap();
        let refused = response(&bytes);
        assert!(!refused.granted);
        assert!(refused.error.unwrap().contains("unknown bind op"));
    }
}
