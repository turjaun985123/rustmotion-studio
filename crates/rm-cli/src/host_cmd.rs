//! Phase D execution-host CLI surface (`rustmotion host ...`).
//!
//! Thin, honest bindings over the wired host libraries:
//! - `host check` exercises the loopback transport (real
//!   socket pair + hello + framed round-trip), the worker
//!   loop (local queue, echo executor), the journal file host
//!   (temp file: append + sync + replay), and the perf/golden
//!   judges' data tables (bench cases, golden fixture specs).
//!   It is a diagnostics gate, not a performance claim: every
//!   number it prints is a count or a verdict, and software
//!   rendering stays labelled as such.
//! - `host journal-check <path>` opens a journal file host
//!   (creating it if absent, truncating a torn tail to the
//!   durable prefix — that recovery is the point) and reports
//!   what replay found.
//! - `host golden-judge <id> <frame-stats.json>` judges one
//!   measured `frame-stats` output against a live committed
//!   golden (`rm_core::host_golden::judge_live_frame`); exit 5
//!   on Fail/Invalid, golden values unchanged.
//! - `host bench-judge --input <json>` judges caller-measured
//!   bench samples (`rm_core::host_bench::judge_bench_run`).
//!   Samples are never invented here; a hardware case with
//!   software evidence reports AwaitingHardware (exit 0, it is
//!   a verdict, not a failure), Fail/Invalid exit 5.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use clap::Subcommand;
use rm_animation::evidence2_cd_rig::produce_cd2_rig_golden;
use rm_animation::evidence3_cd_rig::{
    cd3_rig_integration_report, cd3_rig_manifest_to_text, judge_cd3_rig_manifest,
    parse_cd3_rig_manifest, record_cd3_rig_manifest, Cd3RigGoldenVerdict, CD3_RIG_CI_ENVIRONMENT,
};
use rm_core::host_bench::{
    ci_bench_cases, classify_environment, judge_bench_run, BenchRunInput, BenchVerdict,
};
use rm_core::host_golden::{
    coverage_by_domain, domain_fixture_specs, judge_live_frame, validate_fixture_specs,
};
use rm_core::perf_stats::MachineMetadata;
use rm_core::proof_golden::{FrameStats, GoldenVerdict};
use rm_distributed::bind2_journal_rebuild::{
    rebuild_coordinator, seed_coordinator, RebuildOptions,
};
use rm_distributed::bind2_worker_cli::{
    parse_worker_args, render_run_outcome_json, render_status_json, WorkerCommand, WorkerRunPlan,
    WORKER_CLI_USAGE,
};
use rm_distributed::bind3_coordinator_restore::RestoreOptions;
use rm_distributed::bind3_worker_drain::{
    drain_signal_path, write_drain_signal, DrainDecision, DrainSignal, DrainWatcher,
};
use rm_distributed::bind3_worker_executors::{ExecutorError, ExecutorKind, ExecutorRegistry};
use rm_distributed::bind4_coordinator_storage::LiveCoordinator;
use rm_distributed::bind4_drain_poll::{run_with_drain_poll, DrainPollConfig, DrainPoller};
use rm_distributed::bind4_render_chunk_handler::{
    build_registry, ChunkRenderer, ExecutorSelection, RenderParams,
};
use rm_distributed::bind_coordinator::{Coordinator, CoordinatorCounts, QueuedJobSpec};
use rm_distributed::bind_job_source::TransportJobSource;
use rm_distributed::exec_journal::RecordKind;
use rm_distributed::exec_transport::{Hello, MessageKind, DEFAULT_MAX_FRAME_BYTES};
use rm_distributed::host_journal::JournalFileHost;
use rm_distributed::host_transport::{bind_ephemeral_loopback, connect_loopback};
use rm_distributed::host_worker::{
    ClaimedJob, Clock, LocalQueueSource, RunLimits, SystemClock, ThreadSleeper, WorkerHost,
};
use rm_render::evidence3_cd_bench::{
    cd3_identity_from_env, generate_cd3_bench_input, judge_cd3_generated, CD3_WORKLOADS,
};
use rm_render::evidence3_cd_golden::{
    cd3_integration_report, cd3_manifest_to_text, judge_cd3_manifest, parse_cd3_manifest,
    produce_cd3_render_side_rows, record_cd3_manifest, Cd3GoldenVerdict, CD3_CI_ENVIRONMENT,
};
use rm_session::actuator_common::{
    DeliveryChunk, DeliveryState, PackJobState, PackJobStatus, PackState, PluginState,
    ScriptGrantState, SecurityGrantState,
};
use rm_session::bind2_encoder_adapter::{EncoderAdapterConfig, FinishingChunkEncoder};
use rm_session::bind2_pack_job_status::{PackJobStatus2, StatusBook};
use rm_session::bind2_server_config::{FileConfigStore, ServerConfigEnforcer};
use rm_session::bind3_pack_job_adoption::AdoptedJobBook;
use rm_session::bind_delivery_encoder::{execute_delivery, ChunkEncoder, ChunkReceipt, ResumeSet};
use rm_session::bind_grant_enforcement::{
    enforce_pending, security_allows, EnforcementReceipt, GrantEnforcer, ENFORCEMENT_PENDING,
};
use rm_session::bind_worker_lease::{LeaseBook, LeaseFilter};
use rm_session::evidence3_ab_validate::{
    claimed_cell_count, missing_cell_count, validate_catalog3,
};
use rm_session::bind4_live_pack_state::AdoptedPackState;
use rm_session::bind4_ws16_20_partials::{route_counts, validate_partial_routes};
use rm_session::proof_a_validate::{validate_proof_a, PROOF_A};
use rm_web::evidence2_ef_surface::{Env as EfEnv, Host as EfHost};
use rm_web::proof_cdef_enforce::{
    audit_cdef_enforcement, claimed_cdef_cells, run_ef_tutorial, SurfaceGate,
};
use serde_json::{json, Value};

use crate::{log_event, CliError};

#[derive(Subcommand, Debug)]
pub enum HostCommand {
    /// Exercise the execution hosts end to end (loopback
    /// transport, worker loop, journal file, bench/golden
    /// judge tables) and report verdicts as JSON.
    Check,
    /// Open/recover a journal file and report replay state.
    /// Creates the file if absent; a torn tail is truncated
    /// to the durable prefix.
    JournalCheck {
        /// Journal file path.
        path: PathBuf,
    },
    /// Judge measured frame-stats JSON against a live golden.
    GoldenJudge {
        /// Live golden id, e.g. spinning-cube/frame_000015.
        id: String,
        /// `rustmotion frame-stats` JSON output file.
        stats: PathBuf,
    },
    /// Judge caller-measured bench samples from a JSON file:
    /// {case_id, adapter, device_type, os, cpu, driver,
    /// git_commit, frame_ms[], peak_rss_mb, frame_hashes[],
    /// p95_budget_ms}.
    BenchJudge {
        /// Bench evidence JSON file.
        #[arg(long)]
        input: PathBuf,
    },
    /// Phase F worker surface: `host worker
    /// run|status|drain|help` (loopback coordinator only;
    /// remote refused until transport TLS/auth exists).
    /// Top-level `worker` is the Wave 5 queue surface, so
    /// this arm lives under `host`. Arguments are parsed by
    /// `bind2_worker_cli` for stable `worker_cli_*` codes.
    Worker {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn hello(peer: &str) -> Hello {
    Hello {
        min_version: 1,
        max_version: 1,
        peer_id: peer.to_string(),
        capabilities: ["claim".to_string(), "report".to_string()]
            .into_iter()
            .collect::<BTreeSet<String>>(),
        max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
    }
}

fn transport_check() -> Result<Value, CliError> {
    let listener =
        bind_ephemeral_loopback().map_err(|e| CliError::io(format!("host transport bind: {e}")))?;
    let addr = listener
        .local_addr()
        .map_err(|e| CliError::io(format!("host transport addr: {e}")))?;
    let server = std::thread::spawn(move || -> Result<Vec<u8>, String> {
        let mut conn = listener
            .accept_hello(
                &hello("host-check-server"),
                &["claim"],
                Duration::from_secs(10),
            )
            .map_err(|e| e.to_string())?;
        let frame = conn
            .recv(Duration::from_secs(10), 1)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "no frame received".to_string())?;
        conn.send(MessageKind::Progress, frame.payload.clone(), 2)
            .map_err(|e| e.to_string())?;
        Ok(frame.payload)
    });
    let mut client = connect_loopback(
        addr,
        &hello("host-check-client"),
        &["claim"],
        Duration::from_secs(10),
    )
    .map_err(|e| CliError::io(format!("host transport connect: {e}")))?;
    let payload = b"rustmotion-host-check".to_vec();
    client
        .send(MessageKind::Progress, payload.clone(), 1)
        .map_err(|e| CliError::io(format!("host transport send: {e}")))?;
    let echoed = client
        .recv(Duration::from_secs(10), 2)
        .map_err(|e| CliError::io(format!("host transport recv: {e}")))?
        .ok_or_else(|| CliError::verify("host transport: no echo frame"))?;
    let received = server
        .join()
        .map_err(|_| CliError::verify("host transport server thread panicked"))?
        .map_err(CliError::verify)?;
    if received != payload || echoed.payload != payload {
        return Err(CliError::verify("host transport payload mismatch"));
    }
    let _ = client.goodbye(3);
    Ok(json!({
        "loopback_addr": addr.to_string(),
        "peer": client.remote_peer_id(),
        "payload_bytes": payload.len(),
        "round_trip": true,
    }))
}

fn worker_check() -> Result<Value, CliError> {
    let jobs = (0..2).map(|index| ClaimedJob {
        job_id: format!("host-check-job-{index}"),
        lease_expires_ms: u64::MAX,
        payload: format!("payload-{index}").into_bytes(),
    });
    let executor = |job: &ClaimedJob, _progress: &mut dyn FnMut(u16)| -> Result<Vec<u8>, String> {
        Ok(job.payload.clone())
    };
    let mut host = WorkerHost::new(
        "host-check-worker",
        1,
        1_000,
        LocalQueueSource::new(jobs),
        executor,
        SystemClock::new(),
        ThreadSleeper,
    )
    .map_err(|e| CliError::verify(format!("host worker: {e}")))?;
    let outcome = host
        .run(RunLimits {
            max_iterations: 100,
            max_completed: 2,
            idle_claim_limit: 3,
        })
        .map_err(|e| CliError::verify(format!("host worker run: {e}")))?;
    if outcome.completed != 2 || outcome.failed != 0 {
        return Err(CliError::verify(format!(
            "host worker completed {} failed {} (expected 2/0)",
            outcome.completed, outcome.failed
        )));
    }
    Ok(json!({
        "claimed": outcome.claimed,
        "completed": outcome.completed,
        "failed": outcome.failed,
        "stop_reason": outcome.stop_reason,
    }))
}

fn journal_check(path: &std::path::Path) -> Result<Value, CliError> {
    let (mut host, recovery) = JournalFileHost::open_locked(path, 1, 0)
        .map_err(|e| CliError::io(format!("host journal open: {e}")))?;
    let appended = host
        .append(RecordKind::Checkpoint, "host-check", b"probe".to_vec())
        .map_err(|e| CliError::io(format!("host journal append: {e}")))?;
    host.sync()
        .map_err(|e| CliError::io(format!("host journal sync: {e}")))?;
    let replayed = host
        .refresh()
        .map_err(|e| CliError::io(format!("host journal replay: {e}")))?;
    Ok(json!({
        "path": path.display().to_string(),
        "created": recovery.created,
        "records_at_open": recovery.records,
        "torn_tail_truncated": recovery.torn_tail_truncated,
        "open_keys": recovery.open_keys,
        "appended_seq": appended.seq,
        "appended_synced": appended.synced,
        "records_after": replayed.records.len(),
        "next_seq": host.next_seq(),
        "file_len": host.file_len().unwrap_or(0),
    }))
}

/// Phase E binding consumers, exercised end to end:
/// coordinator + TransportJobSource over a real loopback
/// Connection pair with real journal files on both sides,
/// driving WorkerHost claim -> execute -> report; then the
/// session-side bindings (worker lease book, delivery
/// encoder plan execution, grant enforcement) over a real
/// PackState. The encoder/enforcer are recording injected
/// IO — no codec ran and no server config was written, and
/// the report says so.
fn bindings_check() -> Result<Value, CliError> {
    let stamp = std::process::id();
    let coord_journal_path =
        std::env::temp_dir().join(format!("rustmotion-host-check-coordinator-{stamp}.journal"));
    let worker_journal_path =
        std::env::temp_dir().join(format!("rustmotion-host-check-bind-worker-{stamp}.journal"));
    let result = bindings_check_inner(&coord_journal_path, &worker_journal_path);
    let _ = std::fs::remove_file(&coord_journal_path);
    let _ = std::fs::remove_file(&worker_journal_path);
    result
}

fn bindings_check_inner(
    coord_journal_path: &std::path::Path,
    worker_journal_path: &std::path::Path,
) -> Result<Value, CliError> {
    let listener =
        bind_ephemeral_loopback().map_err(|e| CliError::io(format!("bind listener: {e}")))?;
    let addr = listener
        .local_addr()
        .map_err(|e| CliError::io(format!("bind addr: {e}")))?;
    let coord_path = coord_journal_path.to_path_buf();
    let server = std::thread::spawn(move || -> Result<Value, String> {
        let mut conn = listener
            .accept_hello(
                &hello("host-check-coordinator"),
                &["claim"],
                Duration::from_secs(10),
            )
            .map_err(|e| e.to_string())?;
        let (journal, _) =
            JournalFileHost::open_locked(&coord_path, 1, 0).map_err(|e| e.to_string())?;
        let mut coordinator = LiveCoordinator::new(journal, 60_000)?;
        for index in 0..2 {
            coordinator.submit(QueuedJobSpec {
                job_id: format!("bind-job-{index}"),
                tenant: "local".to_string(),
                kind: "render".to_string(),
                priority_points: 10,
                payload: format!("bind-payload-{index}").into_bytes(),
            })?;
        }
        let clock = SystemClock::new();
        loop {
            let frame = conn
                .recv(Duration::from_secs(10), clock.now_ms())
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "coordinator: no frame".to_string())?;
            if let Some((kind, bytes)) =
                coordinator.handle_frame(frame.kind, &frame.payload, clock.now_ms())?
            {
                conn.send(kind, bytes, clock.now_ms())
                    .map_err(|e| e.to_string())?;
            }
            let counts = coordinator.counts();
            if counts.completed >= 2 {
                return Ok(json!({
                    "completed": counts.completed,
                    "queued": counts.queued,
                    "leased": counts.leased,
                    "workers": counts.workers,
                }));
            }
        }
    });
    let client = connect_loopback(
        addr,
        &hello("host-check-bind-worker"),
        &["claim"],
        Duration::from_secs(10),
    )
    .map_err(|e| CliError::io(format!("bind connect: {e}")))?;
    let (worker_journal, _) = JournalFileHost::open_locked(worker_journal_path, 1, 0)
        .map_err(|e| CliError::io(format!("bind worker journal: {e}")))?;
    let source = TransportJobSource::new(
        client,
        worker_journal,
        SystemClock::new(),
        Duration::from_secs(10),
        DEFAULT_MAX_FRAME_BYTES,
    )
    .map_err(CliError::verify)?;
    let executor = |job: &ClaimedJob, _progress: &mut dyn FnMut(u16)| -> Result<Vec<u8>, String> {
        Ok(job.payload.clone())
    };
    let mut host = WorkerHost::new(
        "host-check-bind-worker",
        1,
        1_000,
        source,
        executor,
        SystemClock::new(),
        ThreadSleeper,
    )
    .map_err(|e| CliError::verify(format!("bind worker host: {e}")))?;
    let outcome = host
        .run(RunLimits {
            max_iterations: 100,
            max_completed: 2,
            idle_claim_limit: 3,
        })
        .map_err(|e| CliError::verify(format!("bind worker run: {e}")))?;
    drop(host);
    let coordinator = server
        .join()
        .map_err(|_| CliError::verify("coordinator thread panicked"))?
        .map_err(CliError::verify)?;
    if outcome.completed != 2 || outcome.failed != 0 {
        return Err(CliError::verify(format!(
            "bind worker completed {} failed {} (expected 2/0)",
            outcome.completed, outcome.failed
        )));
    }

    // Session-side bindings over a real PackState.
    let mut state = PackState::default();
    state.jobs.push(PackJobState {
        job_id: "pack-job-bind".to_string(),
        dedupe_key: "bind".to_string(),
        kind: "render".to_string(),
        start_frame: 0,
        end_frame: Some(90),
        priority: "normal".to_string(),
        priority_points: 10,
        tenant: "local".to_string(),
        project: None,
        status: PackJobStatus::Queued,
        revoke_leases: false,
        preserve_verified_artifacts: false,
    });
    let mut book = LeaseBook::new();
    let leased = book
        .lease_next(
            &state,
            "host-check-bind-worker",
            &LeaseFilter::default(),
            1_000,
            60_000,
        )
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("lease book leased nothing"))?;
    book.heartbeat(
        &leased.job.job_id,
        "host-check-bind-worker",
        leased.lease.generation,
        2_000,
        60_000,
    )
    .map_err(CliError::verify)?;
    let lease_outcome = book
        .finish(
            &leased.job.job_id,
            "host-check-bind-worker",
            leased.lease.generation,
            true,
            leased.payload.len(),
            3_000,
        )
        .map_err(CliError::verify)?;

    let mut delivery = DeliveryState {
        delivery_id: "delivery-bind".to_string(),
        platform: "youtube".to_string(),
        total_frames: 90,
        fps: 30,
        chunk_frames: 30,
        chunks: (0..3)
            .map(|index| DeliveryChunk {
                index,
                start_frame: u64::from(index) * 30,
                frame_count: 30,
            })
            .collect(),
        status: "scheduled".to_string(),
    };
    let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| -> Result<ChunkReceipt, String> {
        Ok(ChunkReceipt {
            index: chunk.index,
            start_frame: chunk.start_frame,
            frame_count: chunk.frame_count,
            bytes: 1_000 + u64::from(chunk.index),
            digest_hex: "ab".repeat(32),
            output_name: format!("chunk-{}.mp4", chunk.index),
        })
    };
    let delivery_receipt = execute_delivery(
        &mut delivery,
        &mut encoder,
        &ResumeSet::default(),
        &mut |_, _| {},
    )
    .map_err(CliError::verify)?;
    if delivery_receipt.status != "encoded" || delivery.status != "encoded" {
        return Err(CliError::verify("delivery plan did not encode"));
    }

    state.security_grants.push(SecurityGrantState {
        capability: "read".to_string(),
        path_prefix: "projects".to_string(),
        enforcement: ENFORCEMENT_PENDING.to_string(),
    });
    struct RecordingEnforcer;
    impl GrantEnforcer for RecordingEnforcer {
        fn enforce_security_grant(
            &mut self,
            _grant: &SecurityGrantState,
        ) -> Result<EnforcementReceipt, String> {
            Ok(EnforcementReceipt {
                receipt_id: "host-check-receipt".to_string(),
            })
        }
        fn enforce_plugin_grants(
            &mut self,
            _plugin_id: &str,
            _lifecycle: Option<&str>,
            _grants: &BTreeSet<String>,
        ) -> Result<EnforcementReceipt, String> {
            Ok(EnforcementReceipt {
                receipt_id: "host-check-receipt".to_string(),
            })
        }
        fn enforce_script_grants(
            &mut self,
            _package_id: &str,
            _capabilities: &BTreeSet<String>,
        ) -> Result<EnforcementReceipt, String> {
            Ok(EnforcementReceipt {
                receipt_id: "host-check-receipt".to_string(),
            })
        }
    }
    let report = enforce_pending(&mut state, &mut RecordingEnforcer);
    if !report.fully_enforced || !security_allows(&state, "read", "projects/demo") {
        return Err(CliError::verify("grant enforcement did not enforce"));
    }

    Ok(json!({
        "coordinator": coordinator,
        "worker_completed": outcome.completed,
        "worker_failed": outcome.failed,
        "lease_finished_success": lease_outcome.success,
        "delivery_status": delivery_receipt.status,
        "delivery_chunks": delivery_receipt.chunks.len(),
        "grants_enforced_now": report.enforced_now,
        "note": "coordinator/worker over real loopback + journal files; encoder/enforcer are recording injected IO (no codec ran, no server config written)",
    }))
}

fn cmd_check() -> Result<(), CliError> {
    let transport = transport_check()?;
    let worker = worker_check()?;
    let journal_path = std::env::temp_dir().join(format!(
        "rustmotion-host-check-{}.journal",
        std::process::id()
    ));
    let journal = journal_check(&journal_path);
    let _ = std::fs::remove_file(&journal_path);
    let journal = journal?;
    let bindings = bindings_check()?;
    let bind2 = bind2_check()?;
    let bind3 = bind3_check()?;
    let cd3 = cd3_check()?;
    let ab3 = ab3_check()?;
    let phase_h = phase_h_check()?;

    let specs = domain_fixture_specs();
    let problems = validate_fixture_specs(&specs);
    if !problems.is_empty() {
        return Err(CliError::verify(format!(
            "golden fixture specs invalid: {}",
            problems.join("; ")
        )));
    }
    let coverage: Vec<Value> = coverage_by_domain(&specs)
        .into_iter()
        .map(|(domain, (live, spec_only, awaiting))| {
            json!({
                "domain": domain.to_string(),
                "live": live,
                "spec_only": spec_only,
                "awaiting_verdict": awaiting,
            })
        })
        .collect();
    let bench_cases: Vec<Value> = ci_bench_cases()
        .iter()
        .map(|case| {
            json!({
                "id": case.id,
                "frames": case.frames,
                "requires_hardware": case.requires_hardware,
            })
        })
        .collect();

    log_event(json!({
        "event": "host.check",
        "transport": transport,
        "worker": worker,
        "journal": journal,
        "bindings": bindings,
        "bind2": bind2,
        "bind3": bind3,
        "cd3": cd3,
        "ab3": ab3,
        "phase_h": phase_h,
        "golden_coverage": coverage,
        "bench_cases": bench_cases,
        "note": "host diagnostics only; no performance number is claimed and software rendering is not GPU performance",
    }));
    Ok(())
}

fn cmd_journal_check(path: &std::path::Path) -> Result<(), CliError> {
    let (host, recovery) = JournalFileHost::open_locked(path, 1, 0)
        .map_err(|e| CliError::io(format!("host journal open: {e}")))?;
    log_event(json!({
        "event": "host.journal_check",
        "path": path.display().to_string(),
        "created": recovery.created,
        "records": recovery.records,
        "torn_tail_truncated": recovery.torn_tail_truncated,
        "open_keys": recovery.open_keys,
        "last_seq": recovery.last_seq,
        "next_seq": host.next_seq(),
        "file_len": host.file_len().unwrap_or(0),
    }));
    Ok(())
}

fn triple(value: &Value, key: &str) -> Result<[f64; 3], CliError> {
    let items = value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| CliError::validation(format!("frame-stats JSON needs {key}[3]")))?;
    if items.len() != 3 {
        return Err(CliError::validation(format!(
            "frame-stats {key} must have 3 channels"
        )));
    }
    let mut out = [0.0; 3];
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = item
            .as_f64()
            .ok_or_else(|| CliError::validation(format!("frame-stats {key} must be numbers")))?;
    }
    Ok(out)
}

fn cmd_golden_judge(id: &str, stats_path: &std::path::Path) -> Result<(), CliError> {
    let text = std::fs::read_to_string(stats_path)
        .map_err(|e| CliError::io(format!("read {}: {e}", stats_path.display())))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| CliError::validation(format!("frame-stats JSON: {e}")))?;
    let hash_text = value
        .get("block_hash")
        .and_then(Value::as_str)
        .ok_or_else(|| CliError::validation("frame-stats JSON needs block_hash"))?;
    let measured = FrameStats {
        width: value
            .get("width")
            .and_then(Value::as_u64)
            .ok_or_else(|| CliError::validation("frame-stats JSON needs width"))?
            as u32,
        height: value
            .get("height")
            .and_then(Value::as_u64)
            .ok_or_else(|| CliError::validation("frame-stats JSON needs height"))?
            as u32,
        mean_rgb: triple(&value, "mean_rgb")?,
        stddev_rgb: triple(&value, "stddev_rgb")?,
        block_hash: u64::from_str_radix(hash_text.trim_start_matches("0x"), 16)
            .map_err(|e| CliError::validation(format!("block_hash is not hex: {e}")))?,
    };
    let verdict = judge_live_frame(id, &measured);
    let (name, reasons) = match &verdict {
        GoldenVerdict::Pass => ("pass", Vec::new()),
        GoldenVerdict::Fail(reasons) => ("fail", reasons.clone()),
        GoldenVerdict::Invalid(reasons) => ("invalid", reasons.clone()),
    };
    log_event(json!({
        "event": "host.golden_judge",
        "id": id,
        "verdict": name,
        "reasons": reasons,
    }));
    if verdict.is_pass() {
        Ok(())
    } else {
        Err(CliError::verify(format!(
            "golden {id} verdict {name}: {}",
            reasons.join("; ")
        )))
    }
}

fn str_field(value: &Value, key: &str) -> Result<String, CliError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| CliError::validation(format!("bench input needs string {key}")))
}

fn cmd_bench_judge(input_path: &std::path::Path) -> Result<(), CliError> {
    let text = std::fs::read_to_string(input_path)
        .map_err(|e| CliError::io(format!("read {}: {e}", input_path.display())))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| CliError::validation(format!("bench input JSON: {e}")))?;
    let case_id = str_field(&value, "case_id")?;
    let cases = ci_bench_cases();
    let case = cases
        .iter()
        .find(|case| case.id == case_id)
        .ok_or_else(|| CliError::validation(format!("unknown bench case {case_id}")))?;
    let adapter = str_field(&value, "adapter")?;
    let device_type = value
        .get("device_type")
        .and_then(Value::as_str)
        .unwrap_or("");
    let environment = classify_environment(&adapter, device_type);
    let frame_ms: Vec<f64> = value
        .get("frame_ms")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    let frame_hashes: Vec<String> = value
        .get("frame_hashes")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let input = BenchRunInput {
        case_id,
        environment,
        machine: MachineMetadata {
            os: str_field(&value, "os")?,
            cpu: str_field(&value, "cpu")?,
            gpu_adapter: adapter,
            driver: str_field(&value, "driver")?,
            git_commit: str_field(&value, "git_commit")?,
            software_renderer: environment.is_software(),
        },
        frame_ms,
        peak_rss_mb: value.get("peak_rss_mb").and_then(Value::as_u64),
        frame_hashes,
        p95_budget_ms: value.get("p95_budget_ms").and_then(Value::as_f64),
    };
    let judged = judge_bench_run(case, &input);
    let (name, reasons) = match &judged.verdict {
        BenchVerdict::Pass { label } => ("pass", vec![label.clone()]),
        BenchVerdict::Fail { reasons } => ("fail", reasons.clone()),
        BenchVerdict::AwaitingHardware { reason } => ("awaiting_hardware", vec![reason.clone()]),
        BenchVerdict::Invalid { reasons } => ("invalid", reasons.clone()),
    };
    log_event(json!({
        "event": "host.bench_judge",
        "case_id": judged.case_id,
        "environment": judged.environment.label(),
        "verdict": name,
        "reasons": reasons,
        "report": judged.report_lines(),
    }));
    match judged.verdict {
        BenchVerdict::Pass { .. } | BenchVerdict::AwaitingHardware { .. } => Ok(()),
        _ => Err(CliError::verify(format!(
            "bench {} verdict {name}: {}",
            judged.case_id,
            reasons.join("; ")
        ))),
    }
}

/// Phase F real hosts, exercised end to end: the finishing
/// encoder adapter over real FFmpeg (`FinishingChunkEncoder::
/// real` on generated PNG frames), the server-config
/// enforcer over a real config file (enforce, reload, check,
/// revoke), coordinator rebuild from a real journal file
/// (submit/cancel, reopen, strict rebuild, seed, claim), the
/// pack-job status overlay over a real lease book, and the
/// worker CLI arm (parse/round-trip/remote refusal plus a
/// spawned `rustmotion host worker run` against a loopback
/// coordinator). Executor semantics stay echo, as in the
/// Phase D/E checks; no render job is claimed.
fn bind2_check() -> Result<Value, CliError> {
    let dir = std::env::temp_dir().join(format!(
        "rustmotion-host-check-bind2-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let result = bind2_check_inner(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn bind2_check_inner(dir: &std::path::Path) -> Result<Value, CliError> {
    // Real encoder: 12 generated frames, preview profile,
    // two chunks through execute_delivery.
    let frames_dir = dir.join("frames");
    let output_dir = dir.join("out");
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| CliError::io(format!("bind2 frames dir: {e}")))?;
    std::fs::create_dir_all(&output_dir)
        .map_err(|e| CliError::io(format!("bind2 output dir: {e}")))?;
    for index in 0..12u8 {
        let frame =
            image::RgbaImage::from_pixel(64, 36, image::Rgba([32 + index * 8, 96, 160, 255]));
        frame
            .save(frames_dir.join(format!("frame_{index:06}.png")))
            .map_err(|e| CliError::io(format!("bind2 frame {index}: {e}")))?;
    }
    let mut delivery = DeliveryState {
        delivery_id: "delivery-bind2".to_string(),
        platform: "preview".to_string(),
        total_frames: 12,
        fps: 12,
        chunk_frames: 6,
        chunks: (0..2)
            .map(|index| DeliveryChunk {
                index,
                start_frame: u64::from(index) * 6,
                frame_count: 6,
            })
            .collect(),
        status: "scheduled".to_string(),
    };
    let mut encoder =
        FinishingChunkEncoder::real(EncoderAdapterConfig::new(frames_dir, output_dir.clone()));
    let receipt = execute_delivery(
        &mut delivery,
        &mut encoder,
        &ResumeSet::default(),
        &mut |_, _| {},
    )
    .map_err(CliError::verify)?;
    if receipt.status != "encoded" || receipt.chunks.len() != 2 {
        return Err(CliError::verify("bind2 delivery did not encode 2 chunks"));
    }
    let mut encoder_bytes = 0u64;
    for chunk in &receipt.chunks {
        let path = output_dir.join(&chunk.output_name);
        let bytes = std::fs::metadata(&path)
            .map_err(|e| CliError::io(format!("bind2 chunk stat: {e}")))?
            .len();
        if bytes == 0 || bytes != chunk.bytes {
            return Err(CliError::verify("bind2 chunk receipt bytes mismatch"));
        }
        encoder_bytes += bytes;
    }
    let encoder_name = encoder.last_encoder().unwrap_or("").to_string();

    // Real server-config enforcer over a temp config file.
    let config_path = dir.join("server-config.json");
    let mut state = PackState::default();
    state.security_grants.push(SecurityGrantState {
        capability: "read".to_string(),
        path_prefix: "projects".to_string(),
        enforcement: ENFORCEMENT_PENDING.to_string(),
    });
    state.plugins.insert(
        "plugin-bind2".to_string(),
        PluginState {
            lifecycle: Some("enabled".to_string()),
            grants: ["read".to_string()].into_iter().collect(),
        },
    );
    state.script_grants.insert(
        "pkg-bind2".to_string(),
        ScriptGrantState {
            capabilities: ["read.scene".to_string()].into_iter().collect(),
            write_capable: false,
        },
    );
    let mut enforcer = ServerConfigEnforcer::new(FileConfigStore::new(config_path.clone()));
    let report = enforce_pending(&mut state, &mut enforcer);
    if !report.fully_enforced {
        return Err(CliError::verify("bind2 server-config enforcement failed"));
    }
    // Reload from disk: enforcement survives restart, deny
    // by default holds, revocation is explicit.
    let mut reloaded = ServerConfigEnforcer::new(FileConfigStore::new(config_path));
    let config = reloaded.load().map_err(CliError::verify)?;
    if !config.allows_security("read", "projects/demo")
        || config.allows_security("write", "projects/demo")
        || !config.allows_plugin("plugin-bind2", "read")
        || !config.allows_script("pkg-bind2", "read.scene")
    {
        return Err(CliError::verify("bind2 persisted config checks failed"));
    }
    let revision = config.revision;
    reloaded
        .revoke_security("read", "projects")
        .map_err(CliError::verify)?;
    let after_revoke = reloaded.load().map_err(CliError::verify)?;
    if after_revoke.allows_security("read", "projects/demo") {
        return Err(CliError::verify("bind2 revocation did not deny"));
    }

    // Journal rebuild: real coordinator journal, reopen,
    // strict rebuild, seed a fresh coordinator, claim.
    let journal_path = dir.join("coordinator.journal");
    let payloads: BTreeMap<String, Vec<u8>> = [
        ("rebuild-a".to_string(), b"payload-a".to_vec()),
        ("rebuild-b".to_string(), b"payload-b".to_vec()),
    ]
    .into_iter()
    .collect();
    {
        let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
            .map_err(|e| CliError::io(format!("bind2 journal open: {e}")))?;
        let mut coordinator = LiveCoordinator::new(journal, 60_000).map_err(CliError::verify)?;
        for (job_id, payload) in &payloads {
            coordinator
                .submit(QueuedJobSpec {
                    job_id: job_id.clone(),
                    tenant: "local".to_string(),
                    kind: "render".to_string(),
                    priority_points: 10,
                    payload: payload.clone(),
                })
                .map_err(CliError::verify)?;
        }
        coordinator
            .cancel("rebuild-b", false)
            .map_err(CliError::verify)?;
    }
    let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
        .map_err(|e| CliError::io(format!("bind2 journal reopen: {e}")))?;
    let rebuilt = rebuild_coordinator(
        journal.replayed(),
        RebuildOptions {
            strict: true,
            now_ms: None,
        },
        &mut |job_id, _len| payloads.get(job_id).cloned(),
    )
    .map_err(CliError::verify)?;
    let rebuilt_counts = rebuilt.counts();
    if rebuilt_counts.queued != 1
        || rebuilt_counts.cancelled != 1
        || rebuilt_counts.seedable != 1
        || rebuilt_counts.quarantined != 0
    {
        return Err(CliError::verify(format!(
            "bind2 rebuild counts unexpected: {rebuilt_counts:?}"
        )));
    }
    let seed_journal_path = dir.join("seeded.journal");
    let (seed_journal, _) = JournalFileHost::open_locked(&seed_journal_path, 1, 0)
        .map_err(|e| CliError::io(format!("bind2 seed journal: {e}")))?;
    let mut seeded = Coordinator::new(seed_journal, 60_000).map_err(CliError::verify)?;
    let seed_report = seed_coordinator(&mut seeded, &rebuilt).map_err(CliError::verify)?;
    if seed_report.submitted != ["rebuild-a".to_string()] || seed_report.skipped.len() != 1 {
        return Err(CliError::verify("bind2 seed report unexpected"));
    }
    seeded
        .register_worker("bind2-worker", None)
        .map_err(CliError::verify)?;
    let claimed = seeded
        .claim("bind2-worker", 1_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind2 seeded coordinator claimed nothing"))?;
    if claimed.job_id != "rebuild-a" || claimed.payload != b"payload-a".to_vec() {
        return Err(CliError::verify("bind2 seeded claim payload mismatch"));
    }

    // Pack-job status overlay over a real lease book.
    let mut status_state = PackState::default();
    for job_id in ["status-a", "status-b"] {
        status_state.jobs.push(PackJobState {
            job_id: job_id.to_string(),
            dedupe_key: job_id.to_string(),
            kind: "render".to_string(),
            start_frame: 0,
            end_frame: Some(30),
            priority: "normal".to_string(),
            priority_points: 10,
            tenant: "local".to_string(),
            project: None,
            status: PackJobStatus::Queued,
            revoke_leases: false,
            preserve_verified_artifacts: false,
        });
    }
    let mut book = LeaseBook::new();
    let leased = book
        .lease_next(
            &status_state,
            "bind2-worker",
            &LeaseFilter::default(),
            1_000,
            60_000,
        )
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind2 lease book leased nothing"))?;
    book.finish(
        &leased.job.job_id,
        "bind2-worker",
        leased.lease.generation,
        true,
        leased.payload.len(),
        2_000,
    )
    .map_err(CliError::verify)?;
    let mut status_book = StatusBook::new();
    let conflicts = status_book.sync_from(&status_state, &book);
    let status_counts = status_book.counts();
    let restored = StatusBook::import_json(&status_book.export_json()).map_err(CliError::verify)?;
    if !conflicts.is_empty()
        || status_counts.get("completed") != Some(&1)
        || status_counts.get("queued") != Some(&1)
        || restored.len() != 2
    {
        return Err(CliError::verify("bind2 status overlay unexpected"));
    }

    // Worker CLI logic + spawned arm against a coordinator.
    let worker = worker_cli_check(dir)?;

    Ok(json!({
        "encoder_status": receipt.status,
        "encoder_chunks": receipt.chunks.len(),
        "encoder_bytes": encoder_bytes,
        "encoder_name": encoder_name,
        "enforcer_fully_enforced": report.fully_enforced,
        "enforcer_enforced_now": report.enforced_now,
        "enforcer_revision": revision,
        "enforcer_revoked_denies": true,
        "rebuild_queued": rebuilt_counts.queued,
        "rebuild_cancelled": rebuilt_counts.cancelled,
        "rebuild_seedable": rebuilt_counts.seedable,
        "rebuild_quarantined": rebuilt_counts.quarantined,
        "rebuild_seeded": seed_report.submitted.len(),
        "rebuild_seed_skipped": seed_report.skipped.len(),
        "rebuild_claimed": claimed.job_id,
        "status_completed": status_counts.get("completed").copied().unwrap_or(0),
        "status_queued": status_counts.get("queued").copied().unwrap_or(0),
        "worker_cli": worker,
        "note": "real FFmpeg chunk encode + persisted server config + journal rebuild/seed/claim + status overlay; worker executor is echo, no render job claimed",
    }))
}

/// Phase G adoption hosts, exercised end to end: pack-job
/// adoption from a real `PackState` and `LeaseBook`
/// (completed, leased and cancelled rows; leased row finished through
/// the adopted book), coordinator restore from a real
/// journal file (queued/leased/completed/cancelled survive
/// restart; restored holder reports, queued job claims),
/// an `encode_chunk` executor dispatch whose handler runs
/// the real FFmpeg finishing encoder, and a live drain
/// signal file naming this worker. `PackJobStatus2` is
/// still not inside the live `PackJobState`, restore is
/// still a parallel table, and no render handler is
/// registered — the JSON note says so.
fn bind3_check() -> Result<Value, CliError> {
    let dir = std::env::temp_dir().join(format!(
        "rustmotion-host-check-bind3-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let result = bind3_check_inner(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn bind3_job(job_id: &str, status: PackJobStatus) -> PackJobState {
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

fn bind3_check_inner(dir: &std::path::Path) -> Result<Value, CliError> {
    std::fs::create_dir_all(dir).map_err(|e| CliError::io(format!("bind3 dir: {e}")))?;

    // Adoption: completed + leased + cancelled legacy rows.
    let mut state = PackState::default();
    state.jobs.push(bind3_job("adopt-a", PackJobStatus::Queued));
    state.jobs.push(bind3_job("adopt-b", PackJobStatus::Queued));
    state
        .jobs
        .push(bind3_job("adopt-c", PackJobStatus::Cancelled));
    let mut leases = LeaseBook::new();
    let leased_a = leases
        .lease_next(&state, "w1", &LeaseFilter::default(), 1_000, 60_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind3 lease a leased nothing"))?;
    leases
        .finish("adopt-a", "w1", leased_a.lease.generation, true, 42, 2_000)
        .map_err(CliError::verify)?;
    leases
        .lease_next(&state, "w2", &LeaseFilter::default(), 2_000, 60_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind3 lease b leased nothing"))?;
    let (mut book, report) = AdoptedJobBook::adopt_state(&state, &leases);
    if report.adopted != 3 || report.completed != 1 || report.leased != 1 || report.cancelled != 1 {
        return Err(CliError::verify(format!(
            "bind3 adoption report unexpected: {report:?}"
        )));
    }
    let generation = match book.job("adopt-b").map(|job| &job.status) {
        Some(PackJobStatus2::Leased { generation, .. }) => *generation,
        other => {
            return Err(CliError::verify(format!(
                "bind3 adopt-b not leased after adoption: {other:?}"
            )))
        }
    };
    book.finish("adopt-b", "w2", generation, true, 7, 3_000)
        .map_err(CliError::verify)?;
    if book.job("adopt-b").map(|job| job.status_label()) != Some("completed") {
        return Err(CliError::verify("bind3 adopt-b did not finish"));
    }

    // Restore: real coordinator journal with all four states.
    let journal_path = dir.join("restore.journal");
    let payloads: BTreeMap<String, Vec<u8>> = [
        ("restore-done".to_string(), b"payload-done".to_vec()),
        ("restore-leased".to_string(), b"payload-leased".to_vec()),
        ("restore-queued".to_string(), b"payload-queued".to_vec()),
        ("restore-axed".to_string(), b"payload-axed".to_vec()),
    ]
    .into_iter()
    .collect();
    {
        let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
            .map_err(|e| CliError::io(format!("bind3 journal open: {e}")))?;
        let mut coordinator = LiveCoordinator::new(journal, 60_000).map_err(CliError::verify)?;
        for (job_id, priority) in [
            ("restore-done", 40),
            ("restore-leased", 30),
            ("restore-queued", 20),
            ("restore-axed", 10),
        ] {
            coordinator
                .submit(QueuedJobSpec {
                    job_id: job_id.to_string(),
                    tenant: "local".to_string(),
                    kind: "render".to_string(),
                    priority_points: priority,
                    payload: payloads[job_id].clone(),
                })
                .map_err(CliError::verify)?;
        }
        coordinator
            .register_worker("w1", None)
            .map_err(CliError::verify)?;
        let claimed = coordinator
            .claim("w1", 1_000)
            .map_err(CliError::verify)?
            .ok_or_else(|| CliError::verify("bind3 coordinator claimed nothing"))?;
        if claimed.job_id != "restore-done" {
            return Err(CliError::verify("bind3 first claim was not restore-done"));
        }
        coordinator
            .report("w1", "restore-done", true, b"1234", 1_500)
            .map_err(CliError::verify)?;
        let claimed = coordinator
            .claim("w1", 1_600)
            .map_err(CliError::verify)?
            .ok_or_else(|| CliError::verify("bind3 coordinator claimed no second job"))?;
        if claimed.job_id != "restore-leased" {
            return Err(CliError::verify(
                "bind3 second claim was not restore-leased",
            ));
        }
        coordinator
            .cancel("restore-axed", true)
            .map_err(CliError::verify)?;
    }
    let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
        .map_err(|e| CliError::io(format!("bind3 journal reopen: {e}")))?;
    let rebuilt = rebuild_coordinator(
        journal.replayed(),
        RebuildOptions {
            strict: true,
            now_ms: None,
        },
        &mut |job_id, _len| payloads.get(job_id).cloned(),
    )
    .map_err(CliError::verify)?;
    let mut restored = LiveCoordinator::restore(
        &rebuilt,
        journal,
        60_000,
        RestoreOptions {
            now_ms: Some(2_000),
            ..RestoreOptions::default()
        },
    )
    .map_err(CliError::verify)?;
    let counts = restored.counts();
    if (
        counts.queued,
        counts.leased,
        counts.completed,
        counts.cancelled,
    ) != (1, 1, 1, 1)
    {
        return Err(CliError::verify(format!(
            "bind3 restored counts unexpected: {counts:?}"
        )));
    }
    restored
        .register_worker("w1", None)
        .map_err(CliError::verify)?;
    restored
        .register_worker("w2", None)
        .map_err(CliError::verify)?;
    restored
        .report("w1", "restore-leased", true, b"out", 2_500)
        .map_err(CliError::verify)?;
    let claimed = restored
        .claim("w2", 3_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind3 restored coordinator claimed nothing"))?;
    if claimed.job_id != "restore-queued" || claimed.payload != b"payload-queued".to_vec() {
        return Err(CliError::verify("bind3 restored claim mismatch"));
    }

    // Executor: encode_chunk dispatch, real FFmpeg handler.
    let frames_dir = dir.join("frames");
    let output_dir = dir.join("out");
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| CliError::io(format!("bind3 frames dir: {e}")))?;
    std::fs::create_dir_all(&output_dir)
        .map_err(|e| CliError::io(format!("bind3 output dir: {e}")))?;
    for index in 0..12u8 {
        let frame =
            image::RgbaImage::from_pixel(64, 36, image::Rgba([48 + index * 8, 96, 160, 255]));
        frame
            .save(frames_dir.join(format!("frame_{index:06}.png")))
            .map_err(|e| CliError::io(format!("bind3 frame {index}: {e}")))?;
    }
    let mut encoder =
        FinishingChunkEncoder::real(EncoderAdapterConfig::new(frames_dir, output_dir));
    let mut registry = ExecutorRegistry::new();
    registry.grant_all_for(ExecutorKind::EncodeChunk);
    registry.register(
        ExecutorKind::EncodeChunk,
        move |_job, envelope, progress| {
            progress(500);
            let chunk = DeliveryChunk {
                index: 0,
                start_frame: envelope.start_frame.unwrap_or(0),
                frame_count: envelope.frame_count().unwrap_or(6),
            };
            let delivery = DeliveryState {
                delivery_id: "delivery-bind3".to_string(),
                platform: "preview".to_string(),
                total_frames: 12,
                fps: 12,
                chunk_frames: 6,
                chunks: vec![chunk],
                status: "scheduled".to_string(),
            };
            let receipt = encoder.encode_chunk(&delivery, &chunk).map_err(|error| {
                ExecutorError::new(
                    "executor_encode_failed",
                    error,
                    "check the frames directory and encoder",
                )
            })?;
            Ok((
                receipt.digest_hex.clone().into_bytes(),
                json!({
                    "bytes": receipt.bytes,
                    "output_name": receipt.output_name,
                    "encoder": "ffmpeg-real",
                }),
            ))
        },
    );
    let envelope = serde_json::to_vec(&json!({
        "version": 1,
        "kind": "encode_chunk",
        "project": "projects/examples/fox-dialogue",
        "start_frame": 0,
        "end_frame": 6,
        "output_name": "chunk-000.mp4",
        "params": {"profile": "preview"},
    }))
    .map_err(|e| CliError::io(format!("bind3 envelope encode: {e}")))?;
    let mut progress_seen: Vec<u16> = Vec::new();
    let output = registry
        .execute_envelope(
            &ClaimedJob {
                job_id: "bind3-encode".to_string(),
                lease_expires_ms: 60_000,
                payload: envelope,
            },
            &mut |permille| progress_seen.push(permille),
        )
        .map_err(|error| CliError::verify(error.render()))?;
    let output: Value = serde_json::from_slice(&output)
        .map_err(|e| CliError::verify(format!("bind3 executor output JSON: {e}")))?;
    let encode_bytes = output["receipt"]["bytes"].as_u64().unwrap_or(0);
    if encode_bytes == 0 || progress_seen.last() != Some(&1000) {
        return Err(CliError::verify(format!(
            "bind3 executor output unexpected: {output}"
        )));
    }

    // Drain: signal file beside a journal path, fresh nonce.
    let drain_journal = dir.join("worker.journal");
    let signal_path = drain_signal_path(&drain_journal);
    let mut watcher =
        DrainWatcher::start(signal_path.clone(), "bind3-worker").map_err(CliError::verify)?;
    if watcher.poll().map_err(CliError::verify)? != DrainDecision::Continue {
        return Err(CliError::verify("bind3 drain watcher did not start clean"));
    }
    write_drain_signal(
        &signal_path,
        &DrainSignal::new("bind3-worker", "bind3-nonce", 4_000)
            .map_err(CliError::verify)?
            .with_reason("host check"),
    )
    .map_err(CliError::verify)?;
    let drained = matches!(
        watcher.poll().map_err(CliError::verify)?,
        DrainDecision::Drain { .. }
    );
    if !drained {
        return Err(CliError::verify("bind3 drain signal was not obeyed"));
    }

    Ok(json!({
        "adoption_adopted": report.adopted,
        "adoption_completed_before_finish": report.completed,
        "adoption_leased": report.leased,
        "adoption_cancelled": report.cancelled,
        "adoption_finished_label": book.job("adopt-b").map(|job| job.status_label()),
        "restore_queued": counts.queued,
        "restore_leased": counts.leased,
        "restore_completed": counts.completed,
        "restore_cancelled": counts.cancelled,
        "restore_claimed": claimed.job_id,
        "executor_kind": "encode_chunk",
        "executor_encode_bytes": encode_bytes,
        "executor_output_name": output["receipt"]["output_name"],
        "executor_result_sha256": output["result_sha256"],
        "drain_obeyed": drained,
        "note": "adoption book exercised; restore leg runs on LiveCoordinator storage (Phase H); encode handler ran real FFmpeg; drain is same-host signal file only",
    }))
}

/// Phase G C+D recording leg: produce all 40 golden rows,
/// record versioned manifests (commit from the CI
/// environment), serialize/parse/judge them, and generate
/// measured software bench samples for the three new-claim
/// D12 cases. Bench verdicts are reported, never gated
/// here and never retuned: D12 counts in the ledger only
/// for a case whose archived report is Pass with ready
/// provenance. Table-only records stay labelled; their
/// D23 image/frame verdicts remain the user's.
fn cd3_check() -> Result<Value, CliError> {
    let commit = std::env::var("RM_GIT_COMMIT")
        .or_else(|_| std::env::var("GITHUB_SHA"))
        .unwrap_or_else(|_| "unknown".to_string());

    let rows = produce_cd3_render_side_rows();
    let manifest = record_cd3_manifest(&rows, &commit, CD3_CI_ENVIRONMENT)
        .map_err(|problems| CliError::verify(problems.join("; ")))?;
    let text = cd3_manifest_to_text(&manifest);
    let parsed =
        parse_cd3_manifest(&text).map_err(|problems| CliError::verify(problems.join("; ")))?;
    if judge_cd3_manifest(&parsed, &rows) != Cd3GoldenVerdict::Match {
        return Err(CliError::verify(
            "cd3 render-side manifest did not judge Match",
        ));
    }
    let rig_rows = produce_cd2_rig_golden();
    let rig_manifest = record_cd3_rig_manifest(&rig_rows, &commit, CD3_RIG_CI_ENVIRONMENT)
        .map_err(|problems| CliError::verify(problems.join("; ")))?;
    let rig_text = cd3_rig_manifest_to_text(&rig_manifest);
    let rig_parsed = parse_cd3_rig_manifest(&rig_text)
        .map_err(|problems| CliError::verify(problems.join("; ")))?;
    if judge_cd3_rig_manifest(&rig_parsed, &rig_rows) != Cd3RigGoldenVerdict::Match {
        return Err(CliError::verify("cd3 rig manifest did not judge Match"));
    }
    let records: Vec<Value> = manifest
        .records
        .iter()
        .map(|record| {
            json!({
                "ws": record.ws,
                "id": record.id,
                "hash": format!("{:016x}", record.hash),
                "table_only": record.table_only,
            })
        })
        .chain(rig_manifest.records.iter().map(|record| {
            json!({
                "ws": record.ws,
                "id": record.id,
                "hash": format!("{:016x}", record.hash),
                "table_only": false,
            })
        }))
        .collect();
    let report_lines: Vec<String> = cd3_integration_report(&commit)
        .map_err(|problems| CliError::verify(problems.join("; ")))?
        .into_iter()
        .chain(
            cd3_rig_integration_report(&commit)
                .map_err(|problems| CliError::verify(problems.join("; ")))?,
        )
        .collect();

    let mut identity = cd3_identity_from_env();
    if identity.cpu == "unknown-cpu" {
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            if let Some(model) = cpuinfo
                .lines()
                .find(|line| line.starts_with("model name"))
                .and_then(|line| line.split(':').nth(1))
            {
                identity.cpu = model.trim().to_string();
            }
        }
    }
    let mut bench: Vec<Value> = Vec::new();
    for spec in CD3_WORKLOADS.iter().filter(|spec| spec.d12_new_claim) {
        let input = generate_cd3_bench_input(spec.case_id, &identity, 5, 60)
            .map_err(|problems| CliError::verify(problems.join("; ")))?;
        let judged = judge_cd3_generated(&input)
            .map_err(|problems| CliError::verify(problems.join("; ")))?;
        bench.push(json!({
            "case_id": spec.case_id,
            "ws": spec.ws,
            "verdict": format!("{:?}", judged.judgement.verdict),
            "p50_ms": judged.judgement.p50_ms,
            "p95_ms": judged.judgement.p95_ms,
            "peak_rss_mib": input.peak_rss_mib,
            "provenance_ready": judged.provenance_ready,
            "d12_countable": judged.d12_countable,
            "report_lines": judged.report_lines,
        }));
    }

    Ok(json!({
        "commit": commit,
        "records": records,
        "record_count": manifest.records.len() + rig_manifest.records.len(),
        "table_only_count": manifest.records.iter().filter(|r| r.table_only).count(),
        "verdict": "match",
        "report_lines": report_lines,
        "bench": bench,
        "note": "software-labelled measured samples only (not GPU performance); bench Fail is reported, never retuned; table-only D23 verdicts still await human/hardware",
    }))
}

/// Phase G A+B audit exercise: validators, live host
/// bindings and tutorial execution for all 40 workstreams.
/// The 851 claimed cells are counted as zero in the Phase
/// G ledger — the seeded envelope is generic per workstream
/// (deep-pack precedent); this check proves the machinery
/// runs, not per-workstream dimension proof.
fn ab3_check() -> Result<Value, CliError> {
    let issues = validate_catalog3();
    if !issues.is_empty() {
        return Err(CliError::verify(format!(
            "ab3 catalog validation: {}",
            issues.join("; ")
        )));
    }
    Ok(json!({
        "workstreams": 40,
        "claimed_cells_audited_zero": claimed_cell_count(),
        "missing_cells": missing_cell_count(),
        "validation_issues": 0,
        "note": "generic seeded-envelope models; zero dimension cells counted (Phase D deep-pack precedent)",
    }))
}

/// Phase H real renderer for `render_chunk`: loads the
/// envelope project through the CLI's own project/assets/
/// compositor path and renders each frame with
/// `render_global_frame`, PNG-encoded. Adapter is the
/// environment preference (software llvmpipe in CI,
/// labelled as such by the caller); no GPU claim.
struct HostChunkRenderer {
    renderer: Option<rm_render::Renderer>,
    cached: Option<(
        String,
        rm_core::Project,
        PathBuf,
        rm_render::LoadedAssets,
        std::collections::HashMap<usize, rm_compositor::Compositor>,
    )>,
}

impl HostChunkRenderer {
    fn new() -> Self {
        Self {
            renderer: None,
            cached: None,
        }
    }
}

impl ChunkRenderer for HostChunkRenderer {
    fn render_frame(
        &mut self,
        project: &str,
        frame: u64,
        params: &RenderParams,
    ) -> Result<Vec<u8>, String> {
        if project.trim().is_empty() {
            return Err("render_chunk envelope has no project".to_string());
        }
        if self
            .cached
            .as_ref()
            .map(|(path, _, _, _, _)| path.as_str())
            != Some(project)
        {
            let (loaded, file) =
                crate::load_project(std::path::Path::new(project)).map_err(|e| e.message)?;
            let assets = crate::load_assets(&loaded, &file).map_err(|e| e.message)?;
            let compositors =
                crate::load_compositor(&loaded, &file).map_err(|e| e.message)?;
            self.cached = Some((project.to_string(), loaded, file, assets, compositors));
        }
        if self.renderer.is_none() {
            self.renderer = Some(rm_render::Renderer::new(false).map_err(|e| e.to_string())?);
        }
        let renderer = self.renderer.as_ref().expect("renderer just built");
        let (_, loaded, file, assets, compositors) =
            self.cached.as_mut().expect("project just loaded");
        let rendered = rm_compositor::render_global_frame(
            renderer,
            assets,
            compositors,
            loaded,
            &crate::project_dir(file),
            frame,
            params.width as u32,
            params.height as u32,
        )?;
        let img = image::RgbaImage::from_raw(rendered.width, rendered.height, rendered.rgba)
            .ok_or_else(|| "rendered frame buffer does not match dimensions".to_string())?;
        let mut bytes: Vec<u8> = Vec::new();
        img.write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .map_err(|e| format!("png encode: {e}"))?;
        Ok(bytes)
    }
}

/// Phase H exercise: A/B real-proof validators, C+D+E+F
/// enforcement gate over all 40 surfaces (opt-in telemetry
/// flushed to a recording sink) + C+D audit, and the four
/// G+H live adoptions (adopted pack state finish,
/// LiveCoordinator restart claim/report over frames, real
/// render_chunk job through the registry, drain signal
/// mid-run). Counts are reported, never inflated here;
/// ledger adjudication is in PROGRAM_STATUS.md.
fn phase_h_check() -> Result<Value, CliError> {
    // Domain A: partition/docs/markers + claimed total.
    let a_issues = validate_proof_a();
    if !a_issues.is_empty() {
        return Err(CliError::verify(format!(
            "proof_a validation: {}",
            a_issues.join("; ")
        )));
    }
    let a_claimed: usize = PROOF_A.iter().map(|e| e.claimed_dims.len()).sum();

    // Domain B: fixtures execute, tags equal replaced+prior.
    let b_issues = rm_script::proof_b_catalog::validate();
    if !b_issues.is_empty() {
        return Err(CliError::verify(format!(
            "proof_b validation: {}",
            b_issues.join("; ")
        )));
    }

    // E+F enforcement: gate over all 40 in the editor host,
    // telemetry opt-in flushed to a recording sink, audit +
    // executed tutorials for every workstream.
    let ef_audit = audit_cdef_enforcement();
    if !ef_audit.is_empty() {
        return Err(CliError::verify(format!(
            "cdef enforcement audit: {}",
            ef_audit.join("; ")
        )));
    }
    let env = EfEnv {
        host: EfHost::Tauri,
        lang: "en",
        reduced_motion: false,
        session: true,
        tier: "webgl2",
        xr_supported: false,
    };
    let mut gate = SurfaceGate::new(true);
    let mut enforced = 0usize;
    for index in 0..40 {
        let ws = if index < 20 {
            format!("E{:02}", index + 1)
        } else {
            format!("F{:02}", index - 19)
        };
        gate.enforce_surface(&ws, &env, "host-check", 0, 10, &[("ws", ws.as_str())])
            .map_err(|e| CliError::verify(e.join("; ")))?;
        enforced += 1;
        let tutorial = run_ef_tutorial(&ws).map_err(CliError::verify)?;
        if !tutorial.all_ok() {
            return Err(CliError::verify(format!(
                "ef tutorial {ws} steps not all ok: {:?}",
                tutorial.steps
            )));
        }
    }
    let mut delivered = 0usize;
    let flush = gate.flush_telemetry(&mut |_| {
        delivered += 1;
        true
    });
    if flush.delivered != 40 || delivered != 40 || flush.retained != 0 {
        return Err(CliError::verify(format!(
            "cdef telemetry flush delivered {} retained {}",
            flush.delivered, flush.retained
        )));
    }

    // C+D: provenance/migration audit, table-only pending.
    let cd_audit = rm_render::proof_cdef_cd::audit_cdef_cd();
    if !cd_audit.is_empty() {
        return Err(CliError::verify(format!(
            "cdef cd audit: {}",
            cd_audit.join("; ")
        )));
    }

    let dir = std::env::temp_dir().join(format!(
        "rustmotion-host-check-phase-h-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let bind4 = phase_h_bind4_check(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let bind4 = bind4?;

    Ok(json!({
        "proof_a_claimed": a_claimed,
        "proof_a_issues": 0,
        "proof_b_replaced": rm_script::proof_b_catalog::replaced_total(),
        "proof_b_not_replaced": rm_script::proof_b_catalog::not_replaced_total(),
        "proof_b_issues": 0,
        "cdef_ef_enforced": enforced,
        "cdef_ef_claimed_cells": claimed_cdef_cells().len(),
        "cdef_ef_telemetry_delivered": flush.delivered,
        "cdef_cd_claimed_cells": rm_render::proof_cdef_cd::claimed_cdef_cd_cells().len(),
        "cdef_audit_issues": 0,
        "bind4": bind4,
        "note": "SurfaceGate mounted in editor panel (opt-in off, no consent UI) and exercised here with opt-in flush to a local sink; D36 has no network transport; table-only D23 verdicts still human/hardware",
    }))
}

fn phase_h_bind4_check(dir: &std::path::Path) -> Result<Value, CliError> {
    std::fs::create_dir_all(dir).map_err(|e| CliError::io(format!("phase_h dir: {e}")))?;

    // Adoption 1: adopted pack state with a live lease,
    // finished through the live state; state_json carries
    // the status object, downgrade refuses completed rows.
    let mut legacy = PackState::default();
    legacy.jobs.push(bind3_job("bind4-a", PackJobStatus::Queued));
    legacy.jobs.push(bind3_job("bind4-b", PackJobStatus::Queued));
    let mut leases = LeaseBook::new();
    let leased = leases
        .lease_next(&legacy, "w1", &LeaseFilter::default(), 1_000, 60_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind4 lease leased nothing"))?;
    let (mut adopted, report) = AdoptedPackState::from_legacy(&legacy, &leases);
    if report.leased != 1 || adopted.job_counts()["leased"] != 1 {
        return Err(CliError::verify(format!(
            "bind4 adoption report unexpected: {report:?}"
        )));
    }
    adopted
        .finish_job(
            &leased.job.job_id,
            "w1",
            leased.lease.generation,
            true,
            11,
            2_000,
        )
        .map_err(CliError::verify)?;
    let adopted_json = adopted.to_json();
    if adopted.job_counts()["completed"] != 1
        || adopted_json["version"] != json!(2)
        || adopted.to_legacy().is_ok()
    {
        return Err(CliError::verify(
            "bind4 adopted state did not finish / downgrade did not refuse",
        ));
    }
    let partial_issues = validate_partial_routes();
    if !partial_issues.is_empty() {
        return Err(CliError::verify(partial_issues.join("; ")));
    }

    // Adoption 2: LiveCoordinator restart-restore, then
    // claim/report over binding-protocol frames.
    let journal_path = dir.join("live-coordinator.journal");
    {
        let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
            .map_err(|e| CliError::io(format!("bind4 journal open: {e}")))?;
        let mut coordinator = LiveCoordinator::new(journal, 60_000).map_err(CliError::verify)?;
        for (job_id, priority) in [("live-done", 30), ("live-queued", 20)] {
            coordinator
                .submit(QueuedJobSpec {
                    job_id: job_id.to_string(),
                    tenant: "local".to_string(),
                    kind: "render".to_string(),
                    priority_points: priority,
                    payload: format!("payload-{job_id}").into_bytes(),
                })
                .map_err(CliError::verify)?;
        }
        coordinator
            .register_worker("w1", None)
            .map_err(CliError::verify)?;
        let claimed = coordinator
            .claim("w1", 1_000)
            .map_err(CliError::verify)?
            .ok_or_else(|| CliError::verify("bind4 coordinator claimed nothing"))?;
        coordinator
            .report("w1", &claimed.job_id, true, b"out", 1_500)
            .map_err(CliError::verify)?;
    }
    let (journal, _) = JournalFileHost::open_locked(&journal_path, 1, 0)
        .map_err(|e| CliError::io(format!("bind4 journal reopen: {e}")))?;
    let payloads: BTreeMap<String, Vec<u8>> = [
        ("live-done".to_string(), b"payload-live-done".to_vec()),
        ("live-queued".to_string(), b"payload-live-queued".to_vec()),
    ]
    .into_iter()
    .collect();
    let rebuilt = rebuild_coordinator(
        journal.replayed(),
        RebuildOptions {
            strict: true,
            now_ms: None,
        },
        &mut |job_id, _len| payloads.get(job_id).cloned(),
    )
    .map_err(CliError::verify)?;
    let mut live = LiveCoordinator::restore(
        &rebuilt,
        journal,
        60_000,
        RestoreOptions {
            now_ms: Some(2_000),
            ..RestoreOptions::default()
        },
    )
    .map_err(CliError::verify)?;
    let restored_counts = live.counts();
    if (restored_counts.queued, restored_counts.completed) != (1, 1) {
        return Err(CliError::verify(format!(
            "bind4 restored counts unexpected: {restored_counts:?}"
        )));
    }
    live.register_worker("w2", None).map_err(CliError::verify)?;
    let claimed = live
        .claim("w2", 3_000)
        .map_err(CliError::verify)?
        .ok_or_else(|| CliError::verify("bind4 restored coordinator claimed nothing"))?;
    if claimed.job_id != "live-queued" {
        return Err(CliError::verify("bind4 restored claim was not live-queued"));
    }
    live.report("w2", "live-queued", true, b"out2", 3_500)
        .map_err(CliError::verify)?;
    // Duplicate report with same outcome is idempotent.
    live.report("w2", "live-queued", true, b"out2", 3_600)
        .map_err(CliError::verify)?;

    // Adoption 3: real render_chunk job through the
    // registry (selection paired with the real renderer);
    // selecting a kind with no handler refuses startup.
    let selection = ExecutorSelection::parse("render_chunk")
        .map_err(|e| CliError::verify(e.render()))?;
    let mut registry = ExecutorRegistry::new();
    build_registry(
        &selection,
        Some(Box::new(HostChunkRenderer::new())),
        &mut registry,
    )
    .map_err(|e| CliError::verify(e.render()))?;
    let envelope = serde_json::to_vec(&json!({
        "version": 1,
        "kind": "render_chunk",
        "project": "projects/examples/spinning-cube",
        "start_frame": 0,
        "end_frame": 2,
        "output_name": "chunk-000",
        "params": {"width": 320, "height": 180, "fps": 30, "profile": "preview"},
    }))
    .map_err(|e| CliError::io(format!("bind4 envelope encode: {e}")))?;
    let mut progress_seen: Vec<u16> = Vec::new();
    let output = registry
        .execute_envelope(
            &ClaimedJob {
                job_id: "bind4-render".to_string(),
                lease_expires_ms: 60_000,
                payload: envelope,
            },
            &mut |permille| progress_seen.push(permille),
        )
        .map_err(|e| CliError::verify(e.render()))?;
    let output: Value = serde_json::from_slice(&output)
        .map_err(|e| CliError::verify(format!("bind4 render output JSON: {e}")))?;
    if output["receipt"]["frames_rendered"] != json!(2)
        || progress_seen.last() != Some(&1000)
    {
        return Err(CliError::verify(format!(
            "bind4 render output unexpected: {output}"
        )));
    }
    let mut refused_registry = ExecutorRegistry::new();
    let encode_selection = ExecutorSelection::parse("encode_chunk")
        .map_err(|e| CliError::verify(e.render()))?;
    let selection_refused = build_registry(&encode_selection, None, &mut refused_registry).is_err();

    // Adoption 4: drain signal written mid-run; current
    // job finishes, queued jobs are never claimed.
    let drain_journal = dir.join("drain-worker.journal");
    let signal_path = drain_signal_path(&drain_journal);
    let source = LocalQueueSource::new([
        ClaimedJob {
            job_id: "drain-1".to_string(),
            lease_expires_ms: 600_000,
            payload: b"work".to_vec(),
        },
        ClaimedJob {
            job_id: "drain-2".to_string(),
            lease_expires_ms: 600_000,
            payload: b"work".to_vec(),
        },
    ]);
    let signal_for_executor = signal_path.clone();
    let executor = move |job: &ClaimedJob, _progress: &mut dyn FnMut(u16)| {
        if job.job_id == "drain-1" {
            write_drain_signal(
                &signal_for_executor,
                &DrainSignal::new("bind4-worker", "bind4-nonce", 1_500)
                    .map_err(|e| e.to_string())?
                    .with_reason("host check"),
            )?;
        }
        Ok::<Vec<u8>, String>(b"done".to_vec())
    };
    let mut worker = WorkerHost::new(
        "bind4-worker",
        1,
        60_000,
        source,
        executor,
        SystemClock::new(),
        ThreadSleeper,
    )
    .map_err(|e| CliError::verify(format!("bind4 worker host: {e}")))?;
    let mut poller = DrainPoller::start(&drain_journal, "bind4-worker", 0)
        .map_err(CliError::verify)?;
    let clock = SystemClock::new();
    let drained = run_with_drain_poll(
        &mut worker,
        &mut poller,
        RunLimits {
            max_iterations: 10_000,
            max_completed: 0,
            idle_claim_limit: 3,
        },
        DrainPollConfig {
            slice_iterations: 2,
        },
        &|| clock.now_ms(),
    )
    .map_err(|e| CliError::verify(format!("bind4 drain run: {e}")))?;
    if !drained.drain_requested || drained.outcome.completed != 1 {
        return Err(CliError::verify(format!(
            "bind4 drain outcome unexpected: {:?}",
            drained.outcome
        )));
    }

    Ok(json!({
        "adopted_leased_then_completed": adopted.job_counts()["completed"],
        "adopted_state_version": adopted_json["version"],
        "partial_routes": route_counts(),
        "live_restored_queued": restored_counts.queued,
        "live_restored_completed": restored_counts.completed,
        "live_claimed_after_restart": claimed.job_id,
        "render_frames_rendered": output["receipt"]["frames_rendered"],
        "render_manifest_sha256": output["receipt"]["manifest_sha256"],
        "render_result_sha256": output["result_sha256"],
        "selection_without_handler_refused": selection_refused,
        "drain_completed": drained.outcome.completed,
        "drain_stop_reason": drained.outcome.stop_reason,
        "note": "live session pack_state, LiveCoordinator storage, real render_chunk handler + --executor, drain poll in worker loop; software adapter in CI is not GPU performance; remote transport still refused",
    }))
}

fn worker_cli_check(dir: &std::path::Path) -> Result<Value, CliError> {
    let argv: Vec<String> = [
        "run",
        "--coordinator",
        "127.0.0.1:7411",
        "--worker-id",
        "bind2-worker",
        "--journal",
        "worker.journal",
        "--max-jobs",
        "1",
        "--json",
    ]
    .iter()
    .map(|part| part.to_string())
    .collect();
    let parsed = parse_worker_args(&argv).map_err(|e| CliError::verify(e.to_string()))?;
    let round_tripped =
        parse_worker_args(&parsed.to_argv()).map_err(|e| CliError::verify(e.to_string()))?;
    if parsed != round_tripped {
        return Err(CliError::verify("worker CLI argv round-trip mismatch"));
    }
    let remote: Vec<String> = [
        "run",
        "--coordinator",
        "192.0.2.10:7411",
        "--worker-id",
        "bind2-worker",
        "--journal",
        "worker.journal",
    ]
    .iter()
    .map(|part| part.to_string())
    .collect();
    let remote_refused = matches!(
        parse_worker_args(&remote),
        Err(error) if error.code == "worker_cli_remote_refused"
    );
    if !remote_refused {
        return Err(CliError::verify(
            "worker CLI remote coordinator not refused",
        ));
    }

    // Spawned arm: coordinator thread with one job, real
    // `rustmotion host worker run` child claiming + reporting it.
    let listener =
        bind_ephemeral_loopback().map_err(|e| CliError::io(format!("worker listener: {e}")))?;
    let addr = listener
        .local_addr()
        .map_err(|e| CliError::io(format!("worker addr: {e}")))?;
    let coord_journal_path = dir.join("worker-coordinator.journal");
    let server = std::thread::spawn(move || -> Result<Value, String> {
        let mut conn = listener
            .accept_hello(
                &hello("host-check-worker-coordinator"),
                &["claim"],
                Duration::from_secs(15),
            )
            .map_err(|e| e.to_string())?;
        let (journal, _) =
            JournalFileHost::open_locked(&coord_journal_path, 1, 0).map_err(|e| e.to_string())?;
        let mut coordinator = LiveCoordinator::new(journal, 60_000)?;
        coordinator.submit(QueuedJobSpec {
            job_id: "worker-cli-job".to_string(),
            tenant: "local".to_string(),
            kind: "render".to_string(),
            priority_points: 10,
            payload: b"worker-cli-payload".to_vec(),
        })?;
        let clock = SystemClock::new();
        loop {
            let frame = conn
                .recv(Duration::from_secs(15), clock.now_ms())
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "worker coordinator: no frame".to_string())?;
            if let Some((kind, bytes)) =
                coordinator.handle_frame(frame.kind, &frame.payload, clock.now_ms())?
            {
                conn.send(kind, bytes, clock.now_ms())
                    .map_err(|e| e.to_string())?;
            }
            if coordinator.counts().completed >= 1 {
                return Ok(json!({ "completed": coordinator.counts().completed }));
            }
        }
    });
    let exe =
        std::env::current_exe().map_err(|e| CliError::io(format!("worker current_exe: {e}")))?;
    let worker_journal = dir.join("worker.journal");
    let output = std::process::Command::new(&exe)
        .args([
            "host",
            "worker",
            "run",
            "--coordinator",
            &addr.to_string(),
            "--worker-id",
            "bind2-worker",
            "--journal",
            &worker_journal.display().to_string(),
            "--max-jobs",
            "1",
            "--idle-claim-limit",
            "3",
            "--json",
        ])
        .output()
        .map_err(|e| CliError::io(format!("worker spawn: {e}")))?;
    let coordinator = server
        .join()
        .map_err(|_| CliError::verify("worker coordinator thread panicked"))?
        .map_err(CliError::verify)?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() || !stdout.contains("\"completed\":1") {
        return Err(CliError::verify(format!(
            "worker CLI arm failed: status {} stdout {stdout} stderr {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(json!({
        "argv_round_trip": true,
        "remote_refused": remote_refused,
        "spawned_completed": coordinator["completed"],
        "spawned_stdout_event": stdout.contains("\"event\":\"worker.run_complete\""),
    }))
}

/// `rustmotion host worker …` arm (Phase F): typed parse from
/// `bind2_worker_cli`, loopback-only. `run` drives
/// `TransportJobSource` + `WorkerHost` with an echo executor
/// (payload in, payload reported — render execution is a
/// coordinator job-kind consumer, not invented here);
/// `status` rebuilds coordinator counts from the journal;
/// `drain` journals a durable drain request (no live signal
/// channel exists yet, and the output says so).
pub fn cmd_worker(args: Vec<String>) -> Result<(), CliError> {
    let json_requested = args.iter().any(|arg| arg == "--json");
    let command = parse_worker_args(&args)
        .map_err(|error| CliError::validation(error.render(json_requested)))?;
    match command {
        WorkerCommand::Help => {
            println!("{WORKER_CLI_USAGE}");
            Ok(())
        }
        WorkerCommand::Run(run) => {
            let plan = WorkerRunPlan::from_args(run);
            let addr: std::net::SocketAddr = plan
                .args
                .coordinator
                .parse()
                .map_err(|e| CliError::validation(format!("coordinator addr: {e}")))?;
            let client = connect_loopback(
                addr,
                &hello(&plan.args.worker_id),
                &["claim"],
                Duration::from_secs(10),
            )
            .map_err(|e| CliError::io(format!("worker connect: {e}")))?;
            let (journal, _) =
                JournalFileHost::open_locked(std::path::Path::new(&plan.args.journal), 1, 0)
                    .map_err(|e| CliError::io(format!("worker journal: {e}")))?;
            let mut source = TransportJobSource::new(
                client,
                journal,
                SystemClock::new(),
                Duration::from_secs(10),
                DEFAULT_MAX_FRAME_BYTES,
            )
            .map_err(CliError::verify)?;
            if let Some(tenant) = &plan.args.tenant {
                source = source.with_tenant(tenant).map_err(CliError::verify)?;
            }
            // Phase H adoption: --executor selection paired
            // with real handlers at startup. Echo is the
            // labelled legacy handler; render_chunk gets the
            // real renderer; kinds with no host handler
            // (encode_chunk/analysis/custom today) refuse
            // startup instead of advertising what this
            // worker cannot execute.
            let selection = ExecutorSelection::parse(&plan.args.executor)
                .map_err(|e| CliError::validation(e.render()))?;
            let mut registry = ExecutorRegistry::new();
            if selection.contains(ExecutorKind::Echo) {
                registry.register(ExecutorKind::Echo, |job, _envelope, progress| {
                    progress(1000);
                    Ok((
                        job.payload.clone(),
                        json!({"echoed_bytes": job.payload.len()}),
                    ))
                });
                registry.set_allow_legacy_echo(true);
            }
            let renderer: Option<Box<dyn ChunkRenderer>> =
                if selection.contains(ExecutorKind::RenderChunk) {
                    Some(Box::new(HostChunkRenderer::new()))
                } else {
                    None
                };
            build_registry(&selection, renderer, &mut registry)
                .map_err(|e| CliError::validation(e.render()))?;
            let capabilities = registry.capabilities_json(&plan.args.worker_id);
            let mut host = WorkerHost::new(
                &plan.args.worker_id,
                1,
                1_000,
                source,
                registry,
                SystemClock::new(),
                ThreadSleeper,
            )
            .map_err(|e| CliError::verify(format!("worker host: {e}")))?;
            // Drain poll in the loop: signal file beside the
            // worker journal, polled between slices.
            let mut poller = DrainPoller::start(
                std::path::Path::new(&plan.args.journal),
                &plan.args.worker_id,
                rm_distributed::bind4_drain_poll::DEFAULT_POLL_INTERVAL_MS,
            )
            .map_err(CliError::verify)?;
            let clock = SystemClock::new();
            let drained = run_with_drain_poll(
                &mut host,
                &mut poller,
                plan.run_limits(),
                DrainPollConfig::default(),
                &|| clock.now_ms(),
            )
            .map_err(|e| CliError::verify(format!("worker run: {e}")))?;
            let outcome = drained.outcome.clone();
            let mut event = render_run_outcome_json(&plan.args.worker_id, &outcome);
            event["summary"] = json!(plan.summary());
            event["executor"] = json!(selection.to_arg());
            event["capabilities"] = capabilities;
            event["drain"] = drained.to_json(&poller);
            event["lease_ttl_note"] = json!("coordinator owns the granted lease TTL");
            log_event(event);
            Ok(())
        }
        WorkerCommand::Status { journal, json: _ } => {
            let counts = worker_journal_counts(&journal)?;
            let mut event = render_status_json(&counts);
            event["journal"] = json!(journal);
            event["note"] =
                json!("counts rebuilt from journal; worker registrations are not journaled");
            log_event(event);
            Ok(())
        }
        WorkerCommand::Drain {
            journal,
            worker_id,
            json: _,
        } => {
            let (mut host, _) = JournalFileHost::open_locked(std::path::Path::new(&journal), 1, 0)
                .map_err(|e| CliError::io(format!("worker drain journal: {e}")))?;
            let appended = host
                .append(
                    RecordKind::Checkpoint,
                    "worker-drain",
                    br#"{"drain_requested":true}"#.to_vec(),
                )
                .map_err(|e| CliError::io(format!("worker drain append: {e}")))?;
            host.sync()
                .map_err(|e| CliError::io(format!("worker drain sync: {e}")))?;
            // Phase H: with --worker-id, also write the live
            // signal file the running worker polls between
            // slices (fresh nonce per request).
            let signal = match &worker_id {
                Some(worker_id) => {
                    let nonce = format!(
                        "drain-{}-{}",
                        std::process::id(),
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis())
                            .unwrap_or(0)
                    );
                    let path = drain_signal_path(std::path::Path::new(&journal));
                    write_drain_signal(
                        &path,
                        &DrainSignal::new(worker_id, &nonce, appended.seq)
                            .map_err(CliError::validation)?
                            .with_reason("host worker drain"),
                    )
                    .map_err(CliError::io)?;
                    Some(json!({
                        "path": path.display().to_string(),
                        "worker_id": worker_id,
                        "nonce": nonce,
                    }))
                }
                None => None,
            };
            log_event(json!({
                "event": "worker.drain_requested",
                "journal": journal,
                "seq": appended.seq,
                "signal": signal,
                "note": if worker_id.is_some() {
                    "drain journaled and live signal written; running worker polls it between slices (same-host only)"
                } else {
                    "drain journaled only; pass --worker-id <id> to write the live signal file"
                },
            }));
            Ok(())
        }
    }
}

fn worker_journal_counts(journal: &str) -> Result<CoordinatorCounts, CliError> {
    let (host, _) = JournalFileHost::open_locked(std::path::Path::new(journal), 1, 0)
        .map_err(|e| CliError::io(format!("worker status journal: {e}")))?;
    let rebuilt = rebuild_coordinator(
        host.replayed(),
        RebuildOptions::default(),
        &mut |_job_id, _len| None,
    )
    .map_err(CliError::verify)?;
    // Phase H: status counts come from the live
    // coordinator storage restored over the journal table,
    // the same type a restarted coordinator runs on.
    let live = LiveCoordinator::restore(
        &rebuilt,
        host,
        60_000,
        RestoreOptions {
            // Status is a read-only diagnostic: count the
            // clean subset rather than refusing outright.
            allow_quarantined: true,
            now_ms: None,
        },
    )
    .map_err(CliError::verify)?;
    Ok(live.counts())
}

pub fn cmd_host(command: HostCommand) -> Result<(), CliError> {
    match command {
        HostCommand::Check => cmd_check(),
        HostCommand::JournalCheck { path } => cmd_journal_check(&path),
        HostCommand::GoldenJudge { id, stats } => cmd_golden_judge(&id, &stats),
        HostCommand::BenchJudge { input } => cmd_bench_judge(&input),
        HostCommand::Worker { args } => cmd_worker(args),
    }
}
