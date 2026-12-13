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

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use clap::Subcommand;
use rm_core::host_bench::{
    ci_bench_cases, classify_environment, judge_bench_run, BenchRunInput, BenchVerdict,
};
use rm_core::host_golden::{
    coverage_by_domain, domain_fixture_specs, judge_live_frame, validate_fixture_specs,
};
use rm_core::perf_stats::MachineMetadata;
use rm_core::proof_golden::{FrameStats, GoldenVerdict};
use rm_distributed::exec_journal::RecordKind;
use rm_distributed::exec_transport::{Hello, MessageKind, DEFAULT_MAX_FRAME_BYTES};
use rm_distributed::host_journal::JournalFileHost;
use rm_distributed::host_transport::{bind_ephemeral_loopback, connect_loopback};
use rm_distributed::host_worker::{
    ClaimedJob, LocalQueueSource, RunLimits, SystemClock, ThreadSleeper, WorkerHost,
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

pub fn cmd_host(command: HostCommand) -> Result<(), CliError> {
    match command {
        HostCommand::Check => cmd_check(),
        HostCommand::JournalCheck { path } => cmd_journal_check(&path),
        HostCommand::GoldenJudge { id, stats } => cmd_golden_judge(&id, &stats),
        HostCommand::BenchJudge { input } => cmd_bench_judge(&input),
    }
}
