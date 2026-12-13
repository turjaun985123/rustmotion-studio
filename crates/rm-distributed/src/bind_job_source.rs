//! Host binding: `JobSource` over transport + journal
//! (Phase E writer 4; Plan 3 G06/G07/G08, H01 grant-adjacent
//! fencing).
//!
//! Phase D left this binding explicitly owed
//! (`docs/mega/d-hosts-cells.md`: "a `JobSource` over
//! host_transport + host_journal"). This module is that
//! binding. [`TransportJobSource`] implements
//! `host_worker::JobSource` by speaking a small JSON payload
//! protocol over `exec_transport` frames and journaling the
//! transitions that have a journal record kind:
//!
//! - register / claim / heartbeat / release are
//!   `MessageKind::ClaimRequest` frames whose payload `op`
//!   discriminates them, answered by one `ClaimGrant` frame
//!   carrying the same `request_id`. Lease heartbeats do
//!   **not** use `MessageKind::Heartbeat`: the transport host
//!   consumes heartbeat frames internally for liveness and
//!   never returns them from `Connection::recv`, so a lease
//!   renewal sent that way could never be answered.
//! - report is a `MessageKind::ResultReport` frame answered
//!   by a `ClaimGrant` response with `op = "report"`.
//! - coordinator cancel notices are `MessageKind::Cancel`
//!   frames; the `JobSource` trait has no cancel poll, so
//!   they are queued for [`TransportJobSource::take_cancels`]
//!   instead of being dropped or mistaken for a response.
//!
//! Journal discipline (exactly-once commit stays the
//! journal's rule, transport is at-least-once):
//!
//! - claim: the grant is journaled `JobClaimed` before the
//!   job is handed to the worker loop. If journaling fails,
//!   the lease is released back to the coordinator
//!   (best effort) and the claim errors — a job this process
//!   cannot durably record is never executed.
//! - report: the terminal record (`JobCompleted` /
//!   `JobFailed`) is journaled **before** the wire report is
//!   sent. A duplicate report for the same job and outcome
//!   re-sends the wire report (the first may have been lost)
//!   without appending a second terminal record; a
//!   conflicting outcome for an already-journaled job is
//!   refused locally.
//! - heartbeat / release / register append no journal
//!   record: `RecordKind` has no lease-renewal, release, or
//!   worker-registration kind, and inventing one by reusing
//!   `JobCancelled`/`Checkpoint` would corrupt replay
//!   semantics (`open_keys` treats only terminal kinds as
//!   closing a job).
//!
//! Everything effectful is injected: [`FrameChannel`] (real
//! impl: `host_transport::Connection`), [`JournalSink`]
//! (real impl: `host_journal::JournalFileHost`), and
//! `host_worker::Clock` (real impl: `SystemClock`). Tests
//! inject a scripted channel and a recording/failing journal,
//! so no socket, file, or real time is involved.
//!
//! Honesty boundaries: this is a binding library, not a
//! deployment. Nothing here binds a socket, opens a journal
//! file, or starts a worker process; the integrator wires
//! `Connection` + `JournalFileHost` + `WorkerHost` together
//! (see `docs/mega/e-gh-cells.md`). The transport remains
//! loopback-only with no TLS/auth — a remote coordinator
//! needs a different, explicitly approved transport. Payload
//! and output bytes ride inside JSON frames, so the
//! negotiated frame cap bounds job payload size; chunked
//! artifact transfer is `pipeline_artifacts` territory and
//! is not claimed here.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::exec_journal::RecordKind;
use crate::exec_transport::{Frame, MessageKind};
use crate::host_journal::JournalFileHost;
use crate::host_transport::Connection;
use crate::host_worker::{ClaimedJob, Clock, HeartbeatOutcome, JobSource};

/// Binding protocol version, carried in every payload so a
/// mismatched peer fails closed instead of misparsing.
pub const BIND_PROTOCOL_VERSION: u16 = 1;

/// Request payload (`ClaimRequest` frame). `op` is one of
/// `register`, `claim`, `heartbeat`, `release`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindRequest {
    pub version: u16,
    pub request_id: u64,
    pub op: String,
    pub worker_id: String,
    /// Tenant scope declared at register time; `None` is an
    /// unscoped (single-tenant local) worker. Only meaningful
    /// on `register`; echoed nowhere else.
    #[serde(default)]
    pub tenant: Option<String>,
    /// Job ids for `heartbeat` / `release`; empty otherwise.
    #[serde(default)]
    pub job_ids: Vec<String>,
}

/// One granted job inside a [`BindResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantedJob {
    pub job_id: String,
    pub lease_expires_ms: u64,
    pub payload: Vec<u8>,
}

/// Response payload (`ClaimGrant` frame) answering a
/// [`BindRequest`] or a [`BindReport`], matched by
/// `request_id` + `op` + `worker_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindResponse {
    pub version: u16,
    pub request_id: u64,
    pub op: String,
    pub worker_id: String,
    /// `false` with `error: None` on `claim` means "no work
    /// available" (backoff), not a failure.
    pub granted: bool,
    #[serde(default)]
    pub job: Option<GrantedJob>,
    /// Heartbeat: `(job_id, new lease expiry)` pairs.
    #[serde(default)]
    pub renewed: Vec<(String, u64)>,
    /// Heartbeat: job ids whose lease is gone.
    #[serde(default)]
    pub lost: Vec<String>,
    /// Release: job ids actually released.
    #[serde(default)]
    pub released: Vec<String>,
    #[serde(default)]
    pub error: Option<String>,
}

impl BindResponse {
    /// A refusal / empty answer skeleton for coordinators.
    pub fn refused(request_id: u64, op: &str, worker_id: &str, error: Option<String>) -> Self {
        Self {
            version: BIND_PROTOCOL_VERSION,
            request_id,
            op: op.to_string(),
            worker_id: worker_id.to_string(),
            granted: false,
            job: None,
            renewed: Vec::new(),
            lost: Vec::new(),
            released: Vec::new(),
            error,
        }
    }

    /// A granted answer skeleton for coordinators.
    pub fn granted(request_id: u64, op: &str, worker_id: &str) -> Self {
        Self {
            granted: true,
            ..Self::refused(request_id, op, worker_id, None)
        }
    }
}

/// Report payload (`ResultReport` frame).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindReport {
    pub version: u16,
    pub request_id: u64,
    pub worker_id: String,
    pub job_id: String,
    pub success: bool,
    pub output: Vec<u8>,
}

/// Coordinator cancel notice (`Cancel` frame).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindCancel {
    pub version: u16,
    pub job_id: String,
    pub reason: String,
}

/// Injected frame transport. The real implementation is
/// `host_transport::Connection`; tests script frames.
pub trait FrameChannel {
    fn send_frame(
        &mut self,
        kind: MessageKind,
        payload: Vec<u8>,
        now_ms: u64,
    ) -> Result<u64, String>;
    /// `Ok(None)` = deadline passed with no frame.
    fn recv_frame(
        &mut self,
        timeout: Duration,
        now_ms: u64,
    ) -> Result<Option<Frame>, String>;
}

impl FrameChannel for Connection {
    fn send_frame(
        &mut self,
        kind: MessageKind,
        payload: Vec<u8>,
        now_ms: u64,
    ) -> Result<u64, String> {
        self.send(kind, payload, now_ms)
            .map_err(|e| e.to_string())
    }

    fn recv_frame(
        &mut self,
        timeout: Duration,
        now_ms: u64,
    ) -> Result<Option<Frame>, String> {
        self.recv(timeout, now_ms).map_err(|e| e.to_string())
    }
}

/// Injected journal append. The real implementation is
/// `host_journal::JournalFileHost`, whose append executes
/// the core fsync policy (terminal records `sync_all`
/// before returning); tests record or fail appends.
pub trait JournalSink {
    /// Append one record; returns its sequence number.
    fn append_record(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: Vec<u8>,
    ) -> Result<u64, String>;
}

impl JournalSink for JournalFileHost {
    fn append_record(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: Vec<u8>,
    ) -> Result<u64, String> {
        self.append(kind, key, body)
            .map(|outcome| outcome.seq)
            .map_err(|e| e.to_string())
    }
}

/// `JobSource` binding over an injected frame channel,
/// journal, and clock. See the module docs for the wire and
/// journal discipline.
pub struct TransportJobSource<F, J, C>
where
    F: FrameChannel,
    J: JournalSink,
    C: Clock,
{
    channel: F,
    journal: J,
    clock: C,
    response_timeout: Duration,
    max_payload_bytes: usize,
    tenant: Option<String>,
    next_request_id: u64,
    registered_worker: Option<String>,
    pending_cancels: Vec<BindCancel>,
    /// job_id -> journaled terminal outcome, for duplicate /
    /// conflicting report discipline.
    journaled_reports: BTreeMap<String, bool>,
}

impl<F, J, C> TransportJobSource<F, J, C>
where
    F: FrameChannel,
    J: JournalSink,
    C: Clock,
{
    pub fn new(
        channel: F,
        journal: J,
        clock: C,
        response_timeout: Duration,
        max_payload_bytes: usize,
    ) -> Result<Self, String> {
        if response_timeout.is_zero() {
            return Err("response timeout must be > 0".to_string());
        }
        if max_payload_bytes == 0 {
            return Err("max payload bytes must be > 0".to_string());
        }
        Ok(Self {
            channel,
            journal,
            clock,
            response_timeout,
            max_payload_bytes,
            tenant: None,
            next_request_id: 1,
            registered_worker: None,
            pending_cancels: Vec::new(),
            journaled_reports: BTreeMap::new(),
        })
    }

    /// Scope this worker to one tenant at register time.
    pub fn with_tenant(mut self, tenant: &str) -> Result<Self, String> {
        if tenant.trim().is_empty() || tenant.contains('/') || tenant.contains('\\') {
            return Err(format!("invalid tenant scope '{tenant}'"));
        }
        self.tenant = Some(tenant.to_string());
        Ok(self)
    }

    pub fn registered_worker(&self) -> Option<&str> {
        self.registered_worker.as_deref()
    }

    /// Drain coordinator cancel notices received while
    /// waiting for responses. The integrator decides what a
    /// cancel means for a running job; this binding never
    /// silently drops one.
    pub fn take_cancels(&mut self) -> Vec<BindCancel> {
        std::mem::take(&mut self.pending_cancels)
    }

    pub fn channel(&self) -> &F {
        &self.channel
    }

    pub fn journal(&self) -> &J {
        &self.journal
    }

    fn alloc_request_id(&mut self) -> u64 {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.wrapping_add(1).max(1);
        id
    }

    fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>, String> {
        let bytes = serde_json::to_vec(value).map_err(|e| format!("bind encode: {e}"))?;
        if bytes.len() > self.max_payload_bytes {
            return Err(format!(
                "bind payload {} bytes exceeds cap {}",
                bytes.len(),
                self.max_payload_bytes
            ));
        }
        Ok(bytes)
    }

    /// Wait for the response matching `request_id`/`op`/
    /// `worker_id`. Cancel notices are queued, anything else
    /// unexpected is a protocol desync and fails closed.
    fn await_response(
        &mut self,
        request_id: u64,
        op: &str,
        worker_id: &str,
    ) -> Result<BindResponse, String> {
        loop {
            let now = self.clock.now_ms();
            let frame = self
                .channel
                .recv_frame(self.response_timeout, now)?
                .ok_or_else(|| {
                    format!("timed out waiting for '{op}' response {request_id}")
                })?;
            match frame.kind {
                MessageKind::Cancel => {
                    let cancel: BindCancel = serde_json::from_slice(&frame.payload)
                        .map_err(|e| format!("bind cancel decode: {e}"))?;
                    if cancel.version != BIND_PROTOCOL_VERSION {
                        return Err(format!(
                            "bind cancel version {} != {BIND_PROTOCOL_VERSION}",
                            cancel.version
                        ));
                    }
                    self.pending_cancels.push(cancel);
                }
                MessageKind::ClaimGrant => {
                    let response: BindResponse =
                        serde_json::from_slice(&frame.payload)
                            .map_err(|e| format!("bind response decode: {e}"))?;
                    if response.version != BIND_PROTOCOL_VERSION {
                        return Err(format!(
                            "bind response version {} != {BIND_PROTOCOL_VERSION}",
                            response.version
                        ));
                    }
                    if response.request_id != request_id
                        || response.op != op
                        || response.worker_id != worker_id
                    {
                        return Err(format!(
                            "bind response desync: expected {op}/{request_id}/{worker_id}, \
                             got {}/{}/{}",
                            response.op, response.request_id, response.worker_id
                        ));
                    }
                    return Ok(response);
                }
                other => {
                    return Err(format!(
                        "unexpected frame {other:?} while waiting for '{op}' response"
                    ));
                }
            }
        }
    }

    fn request(
        &mut self,
        op: &str,
        worker_id: &str,
        job_ids: Vec<String>,
    ) -> Result<BindResponse, String> {
        let request_id = self.alloc_request_id();
        let payload = self.encode(&BindRequest {
            version: BIND_PROTOCOL_VERSION,
            request_id,
            op: op.to_string(),
            worker_id: worker_id.to_string(),
            tenant: if op == "register" {
                self.tenant.clone()
            } else {
                None
            },
            job_ids,
        })?;
        let now = self.clock.now_ms();
        self.channel
            .send_frame(MessageKind::ClaimRequest, payload, now)?;
        self.await_response(request_id, op, worker_id)
    }

    fn require_registered(&self, worker_id: &str) -> Result<(), String> {
        match &self.registered_worker {
            Some(registered) if registered == worker_id => Ok(()),
            Some(registered) => Err(format!(
                "worker '{worker_id}' is not the registered worker '{registered}'"
            )),
            None => Err(format!("worker '{worker_id}' has not registered")),
        }
    }
}

impl<F, J, C> JobSource for TransportJobSource<F, J, C>
where
    F: FrameChannel,
    J: JournalSink,
    C: Clock,
{
    fn register(&mut self, worker_id: &str) -> Result<(), String> {
        if worker_id.trim().is_empty() {
            return Err("worker_id must not be empty".to_string());
        }
        if let Some(registered) = &self.registered_worker {
            if registered == worker_id {
                return Ok(());
            }
            return Err(format!(
                "already registered as '{registered}', cannot re-register as '{worker_id}'"
            ));
        }
        let response = self.request("register", worker_id, Vec::new())?;
        if !response.granted {
            return Err(response
                .error
                .unwrap_or_else(|| "registration refused".to_string()));
        }
        self.registered_worker = Some(worker_id.to_string());
        Ok(())
    }

    fn claim(&mut self, worker_id: &str) -> Result<Option<ClaimedJob>, String> {
        self.require_registered(worker_id)?;
        let response = self.request("claim", worker_id, Vec::new())?;
        if !response.granted {
            return match response.error {
                Some(error) => Err(error),
                None => Ok(None),
            };
        }
        let granted = response
            .job
            .ok_or_else(|| "claim granted without a job".to_string())?;
        if granted.job_id.trim().is_empty() {
            return Err("claim granted with an empty job_id".to_string());
        }
        // Journal before handing the job to the worker loop;
        // on journal failure release the lease and refuse.
        let body = self.encode(&serde_json::json!({
            "worker_id": worker_id,
            "lease_expires_ms": granted.lease_expires_ms,
            "payload_len": granted.payload.len(),
        }))?;
        if let Err(error) =
            self.journal
                .append_record(RecordKind::JobClaimed, &granted.job_id, body)
        {
            let _ = self.request("release", worker_id, vec![granted.job_id.clone()]);
            return Err(format!(
                "journaling claim of '{}' failed, lease released: {error}",
                granted.job_id
            ));
        }
        Ok(Some(ClaimedJob {
            job_id: granted.job_id,
            lease_expires_ms: granted.lease_expires_ms,
            payload: granted.payload,
        }))
    }

    fn heartbeat(
        &mut self,
        worker_id: &str,
        job_ids: &[String],
    ) -> Result<HeartbeatOutcome, String> {
        self.require_registered(worker_id)?;
        let response = self.request("heartbeat", worker_id, job_ids.to_vec())?;
        if !response.granted {
            return Err(response
                .error
                .unwrap_or_else(|| "heartbeat refused".to_string()));
        }
        for (job_id, _) in &response.renewed {
            if !job_ids.contains(job_id) {
                return Err(format!(
                    "heartbeat renewed unrequested job '{job_id}'"
                ));
            }
            if response.lost.contains(job_id) {
                return Err(format!(
                    "heartbeat both renewed and lost job '{job_id}'"
                ));
            }
        }
        for job_id in &response.lost {
            if !job_ids.contains(job_id) {
                return Err(format!("heartbeat lost unrequested job '{job_id}'"));
            }
        }
        Ok((response.renewed, response.lost))
    }

    fn report(
        &mut self,
        worker_id: &str,
        job_id: &str,
        success: bool,
        output: &[u8],
    ) -> Result<(), String> {
        self.require_registered(worker_id)?;
        match self.journaled_reports.get(job_id) {
            Some(previous) if *previous != success => {
                return Err(format!(
                    "conflicting report for '{job_id}': journaled success={previous}, \
                     now success={success}"
                ));
            }
            Some(_) => {
                // Duplicate report: terminal record already
                // durable; only re-send the wire report.
            }
            None => {
                let kind = if success {
                    RecordKind::JobCompleted
                } else {
                    RecordKind::JobFailed
                };
                let body = self.encode(&serde_json::json!({
                    "worker_id": worker_id,
                    "success": success,
                    "output_len": output.len(),
                }))?;
                self.journal.append_record(kind, job_id, body)?;
                self.journaled_reports.insert(job_id.to_string(), success);
            }
        }
        let request_id = self.alloc_request_id();
        let payload = self.encode(&BindReport {
            version: BIND_PROTOCOL_VERSION,
            request_id,
            worker_id: worker_id.to_string(),
            job_id: job_id.to_string(),
            success,
            output: output.to_vec(),
        })?;
        let now = self.clock.now_ms();
        self.channel
            .send_frame(MessageKind::ResultReport, payload, now)?;
        let response = self.await_response(request_id, "report", worker_id)?;
        if !response.granted {
            return Err(response
                .error
                .unwrap_or_else(|| "report refused".to_string()));
        }
        Ok(())
    }

    fn release(&mut self, worker_id: &str, job_ids: &[String]) -> Result<(), String> {
        self.require_registered(worker_id)?;
        if job_ids.is_empty() {
            return Ok(());
        }
        let response = self.request("release", worker_id, job_ids.to_vec())?;
        if !response.granted {
            return Err(response
                .error
                .unwrap_or_else(|| "release refused".to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    #[derive(Clone)]
    struct FakeClock(Rc<Cell<u64>>);
    impl Clock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.0.get()
        }
    }

    /// Scripted channel: records sends, replays queued
    /// inbound frames (a queued `None` is a timeout).
    #[derive(Default)]
    struct FakeChannel {
        sent: Vec<(MessageKind, Vec<u8>)>,
        inbound: VecDeque<Option<Frame>>,
        seq: u64,
    }

    impl FakeChannel {
        fn queue_response(&mut self, response: &BindResponse) {
            self.seq += 1;
            self.inbound.push_back(Some(Frame {
                kind: MessageKind::ClaimGrant,
                seq: self.seq,
                payload: serde_json::to_vec(response).unwrap(),
            }));
        }
        fn queue_cancel(&mut self, job_id: &str) {
            self.seq += 1;
            self.inbound.push_back(Some(Frame {
                kind: MessageKind::Cancel,
                seq: self.seq,
                payload: serde_json::to_vec(&BindCancel {
                    version: BIND_PROTOCOL_VERSION,
                    job_id: job_id.to_string(),
                    reason: "operator".to_string(),
                })
                .unwrap(),
            }));
        }
        fn last_request(&self) -> BindRequest {
            serde_json::from_slice(&self.sent.last().unwrap().1).unwrap()
        }
    }

    impl FrameChannel for FakeChannel {
        fn send_frame(
            &mut self,
            kind: MessageKind,
            payload: Vec<u8>,
            _now_ms: u64,
        ) -> Result<u64, String> {
            self.sent.push((kind, payload));
            Ok(self.sent.len() as u64)
        }
        fn recv_frame(
            &mut self,
            _timeout: Duration,
            _now_ms: u64,
        ) -> Result<Option<Frame>, String> {
            Ok(self.inbound.pop_front().unwrap_or(None))
        }
    }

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

    fn source() -> TransportJobSource<FakeChannel, FakeJournal, FakeClock> {
        TransportJobSource::new(
            FakeChannel::default(),
            FakeJournal::default(),
            FakeClock(Rc::new(Cell::new(1_000))),
            Duration::from_millis(50),
            65_536,
        )
        .unwrap()
    }

    fn registered() -> TransportJobSource<FakeChannel, FakeJournal, FakeClock> {
        let mut src = source();
        src.channel
            .queue_response(&BindResponse::granted(1, "register", "worker-1"));
        src.register("worker-1").unwrap();
        src
    }

    #[test]
    fn register_claim_report_round_trip_journals_claim_and_terminal() {
        let mut src = registered();
        let mut grant = BindResponse::granted(2, "claim", "worker-1");
        grant.job = Some(GrantedJob {
            job_id: "job-7".to_string(),
            lease_expires_ms: 61_000,
            payload: b"frames 0-59".to_vec(),
        });
        src.channel.queue_response(&grant);
        let job = src.claim("worker-1").unwrap().unwrap();
        assert_eq!(job.job_id, "job-7");
        assert_eq!(job.payload, b"frames 0-59".to_vec());

        src.channel
            .queue_response(&BindResponse::granted(3, "report", "worker-1"));
        src.report("worker-1", "job-7", true, b"done").unwrap();
        assert_eq!(
            src.journal.records,
            vec![
                (RecordKind::JobClaimed, "job-7".to_string()),
                (RecordKind::JobCompleted, "job-7".to_string()),
            ]
        );
        // Wire kinds: register/claim are ClaimRequest, the
        // report is ResultReport.
        let kinds: Vec<MessageKind> = src.channel.sent.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            kinds,
            vec![
                MessageKind::ClaimRequest,
                MessageKind::ClaimRequest,
                MessageKind::ResultReport,
            ]
        );
    }

    #[test]
    fn claim_no_work_is_none_and_refusal_is_error() {
        let mut src = registered();
        src.channel
            .queue_response(&BindResponse::refused(2, "claim", "worker-1", None));
        assert!(src.claim("worker-1").unwrap().is_none());
        src.channel.queue_response(&BindResponse::refused(
            3,
            "claim",
            "worker-1",
            Some("tenant suspended".to_string()),
        ));
        assert_eq!(src.claim("worker-1").unwrap_err(), "tenant suspended");
    }

    #[test]
    fn claim_journal_failure_releases_lease_and_refuses_job() {
        let mut src = registered();
        src.journal.fail_next = true;
        let mut grant = BindResponse::granted(2, "claim", "worker-1");
        grant.job = Some(GrantedJob {
            job_id: "job-9".to_string(),
            lease_expires_ms: 61_000,
            payload: Vec::new(),
        });
        src.channel.queue_response(&grant);
        // The compensating release gets request id 3.
        src.channel
            .queue_response(&BindResponse::granted(3, "release", "worker-1"));
        let err = src.claim("worker-1").unwrap_err();
        assert!(err.contains("lease released"), "{err}");
        assert!(src.journal.records.is_empty());
        let release = src.channel.last_request();
        assert_eq!(release.op, "release");
        assert_eq!(release.job_ids, vec!["job-9".to_string()]);
    }

    #[test]
    fn duplicate_report_resends_wire_without_second_terminal_record() {
        let mut src = registered();
        src.channel
            .queue_response(&BindResponse::granted(2, "report", "worker-1"));
        src.report("worker-1", "job-1", false, b"boom").unwrap();
        src.channel
            .queue_response(&BindResponse::granted(3, "report", "worker-1"));
        src.report("worker-1", "job-1", false, b"boom").unwrap();
        assert_eq!(src.journal.records.len(), 1);
        assert_eq!(src.journal.records[0].0, RecordKind::JobFailed);
        // Conflicting outcome is refused before any send.
        let sent_before = src.channel.sent.len();
        assert!(src.report("worker-1", "job-1", true, b"").is_err());
        assert_eq!(src.channel.sent.len(), sent_before);
    }

    #[test]
    fn heartbeat_validates_renewed_and_lost_subsets() {
        let mut src = registered();
        let mut response = BindResponse::granted(2, "heartbeat", "worker-1");
        response.renewed = vec![("job-1".to_string(), 99_000)];
        response.lost = vec!["job-2".to_string()];
        src.channel.queue_response(&response);
        let (renewed, lost) = src
            .heartbeat("worker-1", &["job-1".to_string(), "job-2".to_string()])
            .unwrap();
        assert_eq!(renewed, vec![("job-1".to_string(), 99_000)]);
        assert_eq!(lost, vec!["job-2".to_string()]);

        let mut bad = BindResponse::granted(3, "heartbeat", "worker-1");
        bad.renewed = vec![("job-other".to_string(), 99_000)];
        src.channel.queue_response(&bad);
        assert!(src
            .heartbeat("worker-1", &["job-1".to_string()])
            .is_err());
    }

    #[test]
    fn cancel_notice_is_queued_not_mistaken_for_response() {
        let mut src = registered();
        src.channel.queue_cancel("job-5");
        src.channel
            .queue_response(&BindResponse::refused(2, "claim", "worker-1", None));
        assert!(src.claim("worker-1").unwrap().is_none());
        let cancels = src.take_cancels();
        assert_eq!(cancels.len(), 1);
        assert_eq!(cancels[0].job_id, "job-5");
        assert!(src.take_cancels().is_empty());
    }

    #[test]
    fn desync_timeout_and_unregistered_fail_closed() {
        let mut src = source();
        assert!(src.claim("worker-1").is_err());
        let mut src = registered();
        // Wrong request id: desync, never accepted as answer.
        src.channel
            .queue_response(&BindResponse::granted(99, "claim", "worker-1"));
        assert!(src.claim("worker-1").unwrap_err().contains("desync"));
        // No inbound frame: timeout error, not empty claim.
        assert!(src
            .claim("worker-1")
            .unwrap_err()
            .contains("timed out"));
        // A different worker id cannot use this binding.
        assert!(src.claim("worker-2").is_err());
        assert!(src.register("worker-2").is_err());
        // Re-registering the same worker is a no-op.
        src.register("worker-1").unwrap();
    }

    #[test]
    fn tenant_scope_rides_register_and_invalid_config_refused() {
        let mut src = source().with_tenant("studio-a").unwrap();
        src.channel
            .queue_response(&BindResponse::granted(1, "register", "worker-1"));
        src.register("worker-1").unwrap();
        assert_eq!(
            src.channel.last_request().tenant.as_deref(),
            Some("studio-a")
        );
        assert!(source().with_tenant("a/b").is_err());
        assert!(TransportJobSource::new(
            FakeChannel::default(),
            FakeJournal::default(),
            FakeClock(Rc::new(Cell::new(0))),
            Duration::ZERO,
            1024,
        )
        .is_err());
    }
}
