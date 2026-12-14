//! Phase F surface logic: worker CLI (Plan 3 G07 worker
//! fleet, G19 pipeline automation, D29 CLI surface, D10
//! error taxonomy, D16 observability).
//!
//! Today the only worker surface is `rustmotion host
//! check` (diagnostics). There is no way for an operator
//! to say "run a worker against this coordinator, tenant
//! X, at most N jobs, journal here" — the exact surface
//! G07/G19 need. `rm-cli` is outside this slice's
//! new-files boundary, so this module is the complete,
//! tested surface logic the integrator wires as
//! `rustmotion host worker …` in one match arm:
//!
//! - [`parse_worker_args`] parses argv (after `worker`)
//!   into a typed [`WorkerCommand`]: `run`, `status`,
//!   `drain`, `help`. Every failure carries a stable
//!   `worker_cli_*` code, a hint, and an exit code —
//!   machine-readable with `--json`, human otherwise.
//! - Validation is the safety story, not decoration:
//!   coordinator addresses must be loopback (the transport
//!   has no TLS/auth yet; a remote flag exists only as an
//!   explicit refusal, never a silent allow), tenant ids
//!   follow the coordinator's rule, lease TTL / poll /
//!   job bounds are range-checked, and `run` requires a
//!   journal path because a worker without a journal
//!   cannot honour claim-before-execute.
//! - [`WorkerRunPlan::run_limits`] maps the command onto
//!   `host_worker::RunLimits`, and
//!   [`render_run_outcome_json`] /
//!   [`render_status_json`] render `RunOutcome` /
//!   coordinator counts as stable JSON for scripts and
//!   agents (D29: scriptable, machine-readable).
//! - [`WorkerCommand::to_argv`] round-trips a command
//!   back to argv, so docs, tests, and a future editor
//!   "copy command" button cannot drift from the parser.
//!
//! Honesty boundary: parsing/planning/rendering only. No
//! socket is opened and no worker loop runs here; wiring
//! `run` to `TransportJobSource` + `WorkerHost` in
//! `rm-cli` is the integrator step, and remote
//! (non-loopback) workers stay refused until transport
//! auth/TLS exists.

use std::net::SocketAddr;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::bind_coordinator::CoordinatorCounts;
use crate::host_worker::{RunLimits, RunOutcome};

pub const WORKER_CLI_USAGE: &str = "\
rustmotion host worker <command> [options]

Commands:
  run       Run a worker against a loopback coordinator
  status    Print coordinator counts as JSON (needs --journal)
  drain     Ask a running worker to drain (needs --journal;
            --worker-id <id> also writes the live drain
            signal file the running worker polls)
  help      Show this help

Run options:
  --coordinator <host:port>  Loopback coordinator address (required)
  --worker-id <id>           Worker identity (required)
  --journal <path>           Worker journal file (required)
  --tenant <tenant>          Only lease this tenant's jobs
  --max-jobs <n>             Stop after n completed jobs (0 = no bound)
  --max-iterations <n>       Hard loop bound (default 1000000)
  --idle-claim-limit <n>     Stop after n empty claims (0 = no bound)
  --lease-ttl-ms <ms>        Requested lease TTL, 1000..=3600000
  --poll-ms <ms>             Empty-claim backoff, 10..=60000
  --executor <kinds>         Comma-separated executor kinds this
                             worker advertises and executes:
                             echo,render_chunk,encode_chunk,
                             analysis,custom (default echo;
                             kinds without a host handler are
                             refused at startup)
  --json                     Machine-readable output

Remote coordinators are refused: the transport has no
TLS/auth yet, so workers are loopback-only by design.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerRunArgs {
    pub coordinator: String,
    pub worker_id: String,
    pub journal: String,
    pub tenant: Option<String>,
    pub max_jobs: u64,
    pub max_iterations: u64,
    pub idle_claim_limit: u64,
    pub lease_ttl_ms: u64,
    pub poll_ms: u64,
    /// Phase H: `--executor` selection text, validated by
    /// `bind4_render_chunk_handler::ExecutorSelection` in
    /// the host arm (this parser stays dependency-light).
    pub executor: String,
    pub json: bool,
}

impl Default for WorkerRunArgs {
    fn default() -> Self {
        Self {
            coordinator: String::new(),
            worker_id: String::new(),
            journal: String::new(),
            tenant: None,
            max_jobs: 0,
            max_iterations: 1_000_000,
            idle_claim_limit: 0,
            lease_ttl_ms: 60_000,
            poll_ms: 250,
            executor: "echo".to_string(),
            json: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerCommand {
    Run(WorkerRunArgs),
    Status {
        journal: String,
        json: bool,
    },
    Drain {
        journal: String,
        /// Phase H: target worker for the live drain
        /// signal file; without it drain only journals.
        worker_id: Option<String>,
        json: bool,
    },
    Help,
}

/// Parse failure with a stable code. `exit_code` follows
/// the CLI convention: 2 = usage/validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerCliError {
    pub code: String,
    pub message: String,
    pub hint: String,
    pub exit_code: i32,
}

impl WorkerCliError {
    fn new(code: &str, message: String, hint: &str) -> Self {
        Self {
            code: code.to_string(),
            message,
            hint: hint.to_string(),
            exit_code: 2,
        }
    }

    pub fn render(&self, json_output: bool) -> String {
        if json_output {
            json!({
                "event": "worker.error",
                "code": self.code,
                "message": self.message,
                "hint": self.hint,
                "exit_code": self.exit_code,
            })
            .to_string()
        } else {
            format!(
                "error [{}]: {}\nhint: {}",
                self.code, self.message, self.hint
            )
        }
    }
}

impl std::fmt::Display for WorkerCliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for WorkerCliError {}

fn parse_u64(flag: &str, value: &str) -> Result<u64, WorkerCliError> {
    value.parse::<u64>().map_err(|_| {
        WorkerCliError::new(
            "worker_cli_bad_number",
            format!("{flag} expects a non-negative integer, got '{value}'"),
            "pass a plain integer, e.g. --max-jobs 10",
        )
    })
}

fn check_range(flag: &str, value: u64, min: u64, max: u64) -> Result<u64, WorkerCliError> {
    if value < min || value > max {
        return Err(WorkerCliError::new(
            "worker_cli_out_of_range",
            format!("{flag} {value} is outside {min}..={max}"),
            "see `rustmotion host worker help` for bounds",
        ));
    }
    Ok(value)
}

/// Loopback-only coordinator validation. Accepts
/// `127.0.0.1:port`, `[::1]:port`, `localhost:port`.
pub fn validate_coordinator_addr(text: &str) -> Result<String, WorkerCliError> {
    let trimmed = text.trim();
    if let Some(port) = trimmed.strip_prefix("localhost:") {
        let port: u16 = port.parse().map_err(|_| {
            WorkerCliError::new(
                "worker_cli_bad_coordinator",
                format!("coordinator '{text}' has no valid port"),
                "use host:port, e.g. 127.0.0.1:7411",
            )
        })?;
        if port == 0 {
            return Err(WorkerCliError::new(
                "worker_cli_bad_coordinator",
                "coordinator port must not be 0".to_string(),
                "use the coordinator's listening port",
            ));
        }
        return Ok(format!("127.0.0.1:{port}"));
    }
    let addr: SocketAddr = trimmed.parse().map_err(|_| {
        WorkerCliError::new(
            "worker_cli_bad_coordinator",
            format!("coordinator '{text}' is not host:port"),
            "use host:port, e.g. 127.0.0.1:7411",
        )
    })?;
    if addr.port() == 0 {
        return Err(WorkerCliError::new(
            "worker_cli_bad_coordinator",
            "coordinator port must not be 0".to_string(),
            "use the coordinator's listening port",
        ));
    }
    if !addr.ip().is_loopback() {
        return Err(WorkerCliError::new(
            "worker_cli_remote_refused",
            format!(
                "coordinator {addr} is not loopback; remote workers are refused \
                 until transport TLS/auth exists"
            ),
            "run the coordinator on this machine, or wait for authenticated transport",
        ));
    }
    Ok(addr.to_string())
}

fn validate_tenant(tenant: &str) -> Result<String, WorkerCliError> {
    if tenant.trim().is_empty() || tenant.contains('/') || tenant.contains('\\') {
        return Err(WorkerCliError::new(
            "worker_cli_bad_tenant",
            format!("invalid tenant '{tenant}'"),
            "tenant ids are non-empty and contain no path separators",
        ));
    }
    Ok(tenant.to_string())
}

fn required(flag: &str, value: &str) -> Result<String, WorkerCliError> {
    if value.trim().is_empty() {
        return Err(WorkerCliError::new(
            "worker_cli_missing_required",
            format!("{flag} is required"),
            "see `rustmotion host worker help`",
        ));
    }
    Ok(value.to_string())
}

/// Parse argv after `worker`. Pure; no IO.
pub fn parse_worker_args(args: &[String]) -> Result<WorkerCommand, WorkerCliError> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(WorkerCliError::new(
            "worker_cli_missing_command",
            "worker needs a command: run|status|drain|help".to_string(),
            "run `rustmotion host worker help`",
        ));
    };
    match command {
        "help" | "--help" | "-h" => Ok(WorkerCommand::Help),
        "run" => parse_run(&args[1..]).map(WorkerCommand::Run),
        "status" | "drain" => {
            let mut journal = String::new();
            let mut worker_id: Option<String> = None;
            let mut json_output = false;
            let mut rest = args[1..].iter();
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "--journal" => {
                        journal = rest.next().cloned().ok_or_else(|| {
                            WorkerCliError::new(
                                "worker_cli_missing_value",
                                "--journal needs a value".to_string(),
                                "--journal <path>",
                            )
                        })?;
                    }
                    "--worker-id" => {
                        worker_id = Some(rest.next().cloned().ok_or_else(|| {
                            WorkerCliError::new(
                                "worker_cli_missing_value",
                                "--worker-id needs a value".to_string(),
                                "--worker-id <id>",
                            )
                        })?);
                    }
                    "--json" => json_output = true,
                    other => {
                        return Err(WorkerCliError::new(
                            "worker_cli_unknown_flag",
                            format!("unknown {command} flag '{other}'"),
                            "see `rustmotion host worker help`",
                        ));
                    }
                }
            }
            let journal = required("--journal", &journal)?;
            if command == "status" {
                Ok(WorkerCommand::Status {
                    journal,
                    json: json_output,
                })
            } else {
                Ok(WorkerCommand::Drain {
                    journal,
                    worker_id,
                    json: json_output,
                })
            }
        }
        other => Err(WorkerCliError::new(
            "worker_cli_unknown_command",
            format!("unknown worker command '{other}'"),
            "commands are run|status|drain|help",
        )),
    }
}

fn parse_run(args: &[String]) -> Result<WorkerRunArgs, WorkerCliError> {
    let mut run = WorkerRunArgs::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut value = |flag: &str| -> Result<String, WorkerCliError> {
            rest.next().cloned().ok_or_else(|| {
                WorkerCliError::new(
                    "worker_cli_missing_value",
                    format!("{flag} needs a value"),
                    "see `rustmotion host worker help`",
                )
            })
        };
        match arg.as_str() {
            "--coordinator" => run.coordinator = value("--coordinator")?,
            "--worker-id" => run.worker_id = value("--worker-id")?,
            "--journal" => run.journal = value("--journal")?,
            "--tenant" => run.tenant = Some(value("--tenant")?),
            "--max-jobs" => run.max_jobs = parse_u64("--max-jobs", &value("--max-jobs")?)?,
            "--max-iterations" => {
                run.max_iterations = parse_u64("--max-iterations", &value("--max-iterations")?)?
            }
            "--idle-claim-limit" => {
                run.idle_claim_limit =
                    parse_u64("--idle-claim-limit", &value("--idle-claim-limit")?)?
            }
            "--lease-ttl-ms" => {
                run.lease_ttl_ms = parse_u64("--lease-ttl-ms", &value("--lease-ttl-ms")?)?
            }
            "--poll-ms" => run.poll_ms = parse_u64("--poll-ms", &value("--poll-ms")?)?,
            "--executor" => run.executor = value("--executor")?,
            "--json" => run.json = true,
            "--allow-remote" => {
                return Err(WorkerCliError::new(
                    "worker_cli_remote_refused",
                    "--allow-remote does not exist: remote workers are refused \
                     until transport TLS/auth exists"
                        .to_string(),
                    "use a loopback coordinator",
                ));
            }
            other => {
                return Err(WorkerCliError::new(
                    "worker_cli_unknown_flag",
                    format!("unknown run flag '{other}'"),
                    "see `rustmotion host worker help`",
                ));
            }
        }
    }
    run.coordinator = validate_coordinator_addr(&required("--coordinator", &run.coordinator)?)?;
    run.worker_id = required("--worker-id", &run.worker_id)?;
    if run.worker_id.chars().any(|c| c.is_control()) {
        return Err(WorkerCliError::new(
            "worker_cli_bad_worker_id",
            "worker-id contains control characters".to_string(),
            "use a plain id like worker-1",
        ));
    }
    run.journal = required("--journal", &run.journal)?;
    if let Some(tenant) = &run.tenant {
        run.tenant = Some(validate_tenant(tenant)?);
    }
    if run.executor.trim().is_empty() {
        return Err(WorkerCliError::new(
            "worker_cli_bad_executor",
            "--executor needs at least one kind".to_string(),
            "pass e.g. --executor echo or --executor render_chunk",
        ));
    }
    check_range("--lease-ttl-ms", run.lease_ttl_ms, 1_000, 3_600_000)?;
    check_range("--poll-ms", run.poll_ms, 10, 60_000)?;
    if run.max_iterations == 0 {
        return Err(WorkerCliError::new(
            "worker_cli_out_of_range",
            "--max-iterations 0 would run no iterations".to_string(),
            "pass a positive hard bound",
        ));
    }
    Ok(run)
}

/// A validated run, ready for the integrator to wire to
/// `TransportJobSource` + `WorkerHost`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerRunPlan {
    pub args: WorkerRunArgs,
}

impl WorkerRunPlan {
    pub fn from_args(args: WorkerRunArgs) -> Self {
        Self { args }
    }

    pub fn run_limits(&self) -> RunLimits {
        RunLimits {
            max_iterations: self.args.max_iterations,
            max_completed: self.args.max_jobs,
            idle_claim_limit: self.args.idle_claim_limit,
        }
    }

    /// One-line operator summary (no secrets exist here;
    /// tenant/worker ids are operator-chosen labels).
    pub fn summary(&self) -> String {
        format!(
            "worker {} -> coordinator {} tenant={} journal={} max_jobs={} lease_ttl_ms={} executor={}",
            self.args.worker_id,
            self.args.coordinator,
            self.args.tenant.as_deref().unwrap_or("(any)"),
            self.args.journal,
            self.args.max_jobs,
            self.args.lease_ttl_ms,
            self.args.executor,
        )
    }
}

impl WorkerCommand {
    /// Canonical argv (after `worker`) for docs/tests.
    pub fn to_argv(&self) -> Vec<String> {
        match self {
            WorkerCommand::Help => vec!["help".to_string()],
            WorkerCommand::Status { journal, json } => {
                let mut argv = vec![
                    "status".to_string(),
                    "--journal".to_string(),
                    journal.clone(),
                ];
                if *json {
                    argv.push("--json".to_string());
                }
                argv
            }
            WorkerCommand::Drain {
                journal,
                worker_id,
                json,
            } => {
                let mut argv = vec![
                    "drain".to_string(),
                    "--journal".to_string(),
                    journal.clone(),
                ];
                if let Some(worker_id) = worker_id {
                    argv.push("--worker-id".to_string());
                    argv.push(worker_id.clone());
                }
                if *json {
                    argv.push("--json".to_string());
                }
                argv
            }
            WorkerCommand::Run(run) => {
                let mut argv = vec![
                    "run".to_string(),
                    "--coordinator".to_string(),
                    run.coordinator.clone(),
                    "--worker-id".to_string(),
                    run.worker_id.clone(),
                    "--journal".to_string(),
                    run.journal.clone(),
                ];
                if let Some(tenant) = &run.tenant {
                    argv.push("--tenant".to_string());
                    argv.push(tenant.clone());
                }
                argv.extend([
                    "--max-jobs".to_string(),
                    run.max_jobs.to_string(),
                    "--max-iterations".to_string(),
                    run.max_iterations.to_string(),
                    "--idle-claim-limit".to_string(),
                    run.idle_claim_limit.to_string(),
                    "--lease-ttl-ms".to_string(),
                    run.lease_ttl_ms.to_string(),
                    "--poll-ms".to_string(),
                    run.poll_ms.to_string(),
                    "--executor".to_string(),
                    run.executor.clone(),
                ]);
                if run.json {
                    argv.push("--json".to_string());
                }
                argv
            }
        }
    }
}

/// Stable JSON for a finished worker run (D29/D16).
pub fn render_run_outcome_json(worker_id: &str, outcome: &RunOutcome) -> Value {
    json!({
        "event": "worker.run_complete",
        "worker_id": worker_id,
        "iterations": outcome.iterations,
        "claimed": outcome.claimed,
        "completed": outcome.completed,
        "failed": outcome.failed,
        "leases_lost": outcome.leases_lost,
        "expired_at_grant": outcome.expired_at_grant,
        "empty_claims": outcome.empty_claims,
        "heartbeats": outcome.heartbeats,
        "executor_panics": outcome.executor_panics,
        "report_failures": outcome.report_failures,
        "stop_reason": outcome.stop_reason,
    })
}

/// Stable JSON for coordinator status (D29/D16).
pub fn render_status_json(counts: &CoordinatorCounts) -> Value {
    json!({
        "event": "worker.status",
        "queued": counts.queued,
        "leased": counts.leased,
        "completed": counts.completed,
        "cancelled": counts.cancelled,
        "workers": counts.workers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| part.to_string()).collect()
    }

    #[test]
    fn parses_run_with_defaults_and_round_trips() {
        let command = parse_worker_args(&argv(&[
            "run",
            "--coordinator",
            "localhost:7411",
            "--worker-id",
            "worker-1",
            "--journal",
            "worker.journal",
            "--tenant",
            "studio-a",
            "--max-jobs",
            "5",
            "--json",
        ]))
        .unwrap();
        let WorkerCommand::Run(run) = &command else {
            panic!("expected run, got {command:?}");
        };
        assert_eq!(run.coordinator, "127.0.0.1:7411");
        assert_eq!(run.lease_ttl_ms, 60_000);
        assert_eq!(run.poll_ms, 250);
        assert!(run.json);
        // Canonical argv parses back to the same command.
        assert_eq!(parse_worker_args(&command.to_argv()).unwrap(), command);
        let plan = WorkerRunPlan::from_args(run.clone());
        assert_eq!(plan.run_limits().max_completed, 5);
        assert!(plan.summary().contains("worker-1"));
    }

    #[test]
    fn remote_coordinator_and_allow_remote_are_refused() {
        for args in [
            argv(&[
                "run",
                "--coordinator",
                "192.168.1.10:7411",
                "--worker-id",
                "w",
                "--journal",
                "j",
            ]),
            argv(&[
                "run",
                "--coordinator",
                "127.0.0.1:7411",
                "--worker-id",
                "w",
                "--journal",
                "j",
                "--allow-remote",
            ]),
        ] {
            let error = parse_worker_args(&args).unwrap_err();
            assert_eq!(error.code, "worker_cli_remote_refused");
            assert_eq!(error.exit_code, 2);
            assert!(error.render(true).contains("worker_cli_remote_refused"));
        }
    }

    #[test]
    fn missing_required_and_unknown_flags_have_stable_codes() {
        assert_eq!(
            parse_worker_args(&argv(&["run", "--worker-id", "w"]))
                .unwrap_err()
                .code,
            "worker_cli_missing_required"
        );
        assert_eq!(
            parse_worker_args(&argv(&["run", "--bogus", "x"]))
                .unwrap_err()
                .code,
            "worker_cli_unknown_flag"
        );
        assert_eq!(
            parse_worker_args(&argv(&["frobnicate"])).unwrap_err().code,
            "worker_cli_unknown_command"
        );
        assert_eq!(
            parse_worker_args(&[]).unwrap_err().code,
            "worker_cli_missing_command"
        );
        assert_eq!(
            parse_worker_args(&argv(&["status"])).unwrap_err().code,
            "worker_cli_missing_required"
        );
    }

    #[test]
    fn numeric_bounds_and_tenant_rules_are_enforced() {
        let base = [
            "run",
            "--coordinator",
            "127.0.0.1:7411",
            "--worker-id",
            "w",
            "--journal",
            "j",
        ];
        for extra in [
            vec!["--lease-ttl-ms", "10"],
            vec!["--poll-ms", "0"],
            vec!["--max-iterations", "0"],
            vec!["--tenant", "a/b"],
            vec!["--max-jobs", "-1"],
        ] {
            let mut args = argv(&base);
            args.extend(argv(&extra));
            assert!(parse_worker_args(&args).is_err(), "extra {extra:?}");
        }
    }

    #[test]
    fn status_drain_help_and_json_rendering() {
        assert_eq!(
            parse_worker_args(&argv(&["status", "--journal", "j", "--json"])).unwrap(),
            WorkerCommand::Status {
                journal: "j".to_string(),
                json: true
            }
        );
        assert_eq!(
            parse_worker_args(&argv(&["help"])).unwrap(),
            WorkerCommand::Help
        );
        let status = render_status_json(&CoordinatorCounts {
            queued: 2,
            leased: 1,
            completed: 3,
            cancelled: 0,
            workers: 1,
        });
        assert_eq!(status["event"], "worker.status");
        assert_eq!(status["queued"], 2);
        let outcome = render_run_outcome_json(
            "worker-1",
            &RunOutcome {
                completed: 2,
                stop_reason: "drained".to_string(),
                ..RunOutcome::default()
            },
        );
        assert_eq!(outcome["completed"], 2);
        assert_eq!(outcome["stop_reason"], "drained");
    }
}
