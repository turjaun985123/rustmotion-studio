//! Subprocess plugin host execution — API gate (Phase D;
//! RM-1904/RM-1905/RM-1909/RM-1910 execution leg, Plan 3 H06
//! x D14/D15/D40/D44).
//!
//! The host that actually runs subprocess plugins: spawn the
//! manifest's command array directly (no shell), speak
//! newline-delimited JSON over stdin/stdout, admit every
//! call through the `exec_host` session gate, evaluate every
//! host action the plugin requests through `exec_sandbox`,
//! enforce wall/output budgets with a real kill on timeout,
//! clear the environment except explicitly allowlisted
//! names, and pin the working directory to the project root.
//!
//! Honesty boundary, in the type system and the API:
//! `enforcement_for(Subprocess) == ApiGateOnly`. This is
//! **not an OS sandbox** — a malicious subprocess can touch
//! whatever the host user can touch, which is exactly why
//! spawning requires `explicit_approval: true` from the
//! caller and why the result type reports the enforcement
//! level instead of a confinement claim. WASM import
//! confinement remains the real-confinement path and is not
//! built here. What this gate does guarantee: ungranted
//! capabilities are refused before anything is sent, host
//! actions (file/env/clipboard requests) are performed only
//! when the sandbox verdict allows, budgets kill the child,
//! and every fault lands in the session audit/quarantine
//! machinery.
//!
//! Protocol (one JSON object per line):
//! request  `{"id":1,"capability":"session_read","method":"lint","params":{…}}`
//! response `{"id":1,"ok":true,"result":{…},"actions":[…]}`
//! or       `{"id":1,"ok":false,"error":"…"}`
//! Actions are host-action requests evaluated after the
//! response: `{"action":"read_file","path":"assets/a.txt"}`,
//! `write_file` (+`content`), `read_env` (+`name`),
//! `network_fetch` (+`host`), `spawn_process` (+`program`),
//! `clipboard_read`, `clipboard_write`. Allowed file/env
//! actions are performed by the host and their results
//! returned to the caller; network/spawn/clipboard actions
//! are verdict-reported but never performed by this host.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::capability::{Capability, CapabilitySet};
use crate::exec_host::{FaultKind, HostBudgets, HostError, PluginSession, SessionState};
use crate::exec_sandbox::{
    enforcement_for, evaluate, normalize_relative_path, AttemptedAction, EnforcementLevel,
    Escalation, PluginExecutionKind, SandboxGrants, Verdict, ViolationTracker,
};
use crate::host_declarative::capability_grant_string;
use crate::manifest::{EntryPoint, Manifest, PluginKind};

/// Default cap on one response line from the plugin.
pub const DEFAULT_MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
/// Cap on host-performed file reads/writes.
pub const MAX_HOST_FILE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug)]
pub enum SubprocessError {
    Invalid(String),
    Denied(String),
    /// ApiGateOnly enforcement requires explicit approval.
    ApprovalRequired,
    Timeout {
        timeout_ms: u64,
    },
    Protocol(String),
    Plugin(String),
    Host(HostError),
    Io(std::io::Error),
}

impl std::fmt::Display for SubprocessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid subprocess plugin: {m}"),
            Self::Denied(m) => write!(f, "denied: {m}"),
            Self::ApprovalRequired => write!(
                f,
                "subprocess plugins are an API gate, not an OS sandbox: explicit approval required"
            ),
            Self::Timeout { timeout_ms } => {
                write!(
                    f,
                    "plugin call timed out after {timeout_ms}ms; child killed"
                )
            }
            Self::Protocol(m) => write!(f, "plugin protocol: {m}"),
            Self::Plugin(m) => write!(f, "plugin returned error: {m}"),
            Self::Host(e) => write!(f, "plugin session: {e}"),
            Self::Io(e) => write!(f, "plugin io: {e}"),
        }
    }
}
impl std::error::Error for SubprocessError {}
impl From<HostError> for SubprocessError {
    fn from(e: HostError) -> Self {
        Self::Host(e)
    }
}
impl From<std::io::Error> for SubprocessError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
pub type SResult<T> = Result<T, SubprocessError>;

fn invalid(m: impl Into<String>) -> SubprocessError {
    SubprocessError::Invalid(m.into())
}

/// Spawn configuration. `explicit_approval` is the caller's
/// recorded user approval for ApiGateOnly execution; there
/// is no default-true path.
#[derive(Debug, Clone)]
pub struct SubprocessConfig {
    pub explicit_approval: bool,
    pub project_root: PathBuf,
    /// Environment values offered to the child. Only names
    /// also present in `SandboxGrants::env_names` are passed;
    /// everything else (including the host's own environment)
    /// is cleared.
    pub env: BTreeMap<String, String>,
    pub call_timeout_ms: u64,
    pub max_response_bytes: usize,
    pub budgets: HostBudgets,
}

/// One evaluated host-action request from a plugin response.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionOutcome {
    pub action: String,
    pub allowed: bool,
    /// Stable denial code when refused.
    pub code: Option<String>,
    /// Host-performed result (file content, env value, …)
    /// when allowed and performable by this host.
    pub result: Option<Value>,
}

/// A completed plugin call.
#[derive(Debug, Clone, PartialEq)]
pub struct CallOutcome {
    pub result: Value,
    pub actions: Vec<ActionOutcome>,
    /// Always `ApiGateOnly` for this host — reported, never
    /// upgraded to a confinement claim.
    pub enforcement: EnforcementLevel,
    pub wall_ms: u64,
}

/// The subprocess host for one plugin. Dropping it kills the
/// child; there is no detached-plugin path.
pub struct SubprocessHost {
    plugin_id: String,
    session: PluginSession,
    sandbox: SandboxGrants,
    violations: ViolationTracker,
    project_root: PathBuf,
    call_timeout_ms: u64,
    max_response_bytes: usize,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    lines: Option<mpsc::Receiver<std::io::Result<String>>>,
    next_id: u64,
}

impl std::fmt::Debug for SubprocessHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubprocessHost")
            .field("plugin_id", &self.plugin_id)
            .field("state", &self.session.state())
            .field("running", &self.child.is_some())
            .finish()
    }
}

impl SubprocessHost {
    /// Validate, gate and spawn. Refuses non-subprocess
    /// kinds, error diagnostics, grants beyond declared, and
    /// — always — spawning without explicit approval.
    pub fn spawn(
        manifest: &Manifest,
        granted: CapabilitySet,
        sandbox: SandboxGrants,
        config: SubprocessConfig,
    ) -> SResult<Self> {
        if manifest.kind != PluginKind::Subprocess {
            return Err(invalid(format!(
                "kind '{}' is not subprocess",
                manifest.kind.as_str()
            )));
        }
        let EntryPoint::Subprocess { command } = &manifest.entry else {
            return Err(invalid("subprocess kind without subprocess entry"));
        };
        if command.is_empty() || command[0].trim().is_empty() {
            return Err(invalid("empty subprocess command"));
        }
        let errors: Vec<String> = manifest
            .validate()
            .into_iter()
            .filter(|d| d.is_error())
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect();
        if !errors.is_empty() {
            return Err(invalid(errors.join("; ")));
        }
        for cap in granted.iter() {
            if !manifest
                .capabilities
                .iter()
                .any(|declared| declared.covers(cap))
            {
                return Err(SubprocessError::Denied(format!(
                    "grant {} exceeds declared capabilities",
                    capability_grant_string(cap)
                )));
            }
        }
        let enforcement = enforcement_for(PluginExecutionKind::Subprocess);
        if enforcement.requires_explicit_approval() && !config.explicit_approval {
            return Err(SubprocessError::ApprovalRequired);
        }
        if !config.project_root.is_dir() {
            return Err(invalid(format!(
                "project root {} is not a directory",
                config.project_root.display()
            )));
        }
        let grant_strings: BTreeSet<String> = granted.iter().map(capability_grant_string).collect();
        let session = PluginSession::new(&manifest.id, grant_strings, config.budgets)?;

        let mut cmd = Command::new(&command[0]);
        cmd.args(&command[1..])
            .current_dir(&config.project_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_clear();
        for (name, value) in &config.env {
            if sandbox.env_names.contains(name) {
                cmd.env(name, value);
            }
        }
        let mut child = cmd.spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| invalid("no child stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| invalid("no child stdout"))?;
        // Reader thread so a call can time out and kill the
        // child instead of blocking on a silent plugin. Each
        // line is capped: an unbounded line is a protocol
        // fault, not a memory event.
        let max_bytes = config.max_response_bytes.max(1024);
        let (tx, rx) = mpsc::channel::<std::io::Result<String>>();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut line = String::new();
                let read = reader
                    .by_ref()
                    .take((max_bytes + 1) as u64)
                    .read_line(&mut line);
                match read {
                    Ok(0) => break,
                    Ok(_) => {
                        if tx.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            plugin_id: manifest.id.clone(),
            session,
            sandbox,
            violations: ViolationTracker::new(60_000),
            project_root: config.project_root,
            call_timeout_ms: config.call_timeout_ms.max(1),
            max_response_bytes: max_bytes,
            child: Some(child),
            stdin: Some(stdin),
            lines: Some(rx),
            next_id: 1,
        })
    }

    pub fn plugin_id(&self) -> &str {
        &self.plugin_id
    }

    pub fn state(&self) -> SessionState {
        self.session.state()
    }

    pub fn session(&self) -> &PluginSession {
        &self.session
    }

    pub fn enforcement(&self) -> EnforcementLevel {
        enforcement_for(PluginExecutionKind::Subprocess)
    }

    pub fn is_running(&mut self) -> bool {
        match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    pub fn activate(&mut self, now_ms: u64) -> SResult<()> {
        self.session.activate(now_ms)?;
        Ok(())
    }

    pub fn suspend(&mut self, now_ms: u64, reason: &str) {
        self.session.suspend(now_ms, reason);
    }

    /// Revoke and kill immediately, including mid-call state:
    /// grants drop in the session and the child dies here.
    pub fn revoke(&mut self, now_ms: u64, reason: &str) {
        self.session.revoke(now_ms, reason);
        self.kill_child();
    }

    pub fn terminate(&mut self, now_ms: u64) {
        self.session.terminate(now_ms);
        self.kill_child();
    }

    fn kill_child(&mut self) {
        self.stdin = None;
        self.lines = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// One gated call. Capability admission happens before
    /// anything is written to the child; a timeout or
    /// protocol fault kills the child and records the fault
    /// (the session may quarantine; respawn is a new host).
    pub fn call(
        &mut self,
        capability: &Capability,
        method: &str,
        params: Value,
        now_ms: u64,
    ) -> SResult<CallOutcome> {
        let grant = capability_grant_string(capability);
        self.session.admit_call(&grant, now_ms)?;
        let id = self.next_id;
        self.next_id += 1;
        let request = json!({
            "id": id,
            "capability": grant,
            "method": method,
            "params": params,
        });
        let started = Instant::now();
        let line = match self.exchange(&request) {
            Ok(line) => line,
            Err(e) => {
                let kind = if matches!(e, SubprocessError::Timeout { .. }) {
                    FaultKind::Timeout
                } else {
                    FaultKind::Trap
                };
                self.session.record_fault(kind, now_ms, &e.to_string());
                self.kill_child();
                return Err(e);
            }
        };
        let wall_ms = started.elapsed().as_millis() as u64;
        if line.len() > self.max_response_bytes {
            let e = SubprocessError::Protocol(format!(
                "response line {} bytes over cap {}",
                line.len(),
                self.max_response_bytes
            ));
            self.session
                .record_fault(FaultKind::Trap, now_ms, &e.to_string());
            self.kill_child();
            return Err(e);
        }
        let response: Value = match serde_json::from_str(line.trim()) {
            Ok(v) => v,
            Err(parse) => {
                let e = SubprocessError::Protocol(format!("bad JSON response: {parse}"));
                self.session
                    .record_fault(FaultKind::Trap, now_ms, &e.to_string());
                self.kill_child();
                return Err(e);
            }
        };
        if response.get("id").and_then(Value::as_u64) != Some(id) {
            let e = SubprocessError::Protocol(format!("response id mismatch: expected {id}"));
            self.session
                .record_fault(FaultKind::Trap, now_ms, &e.to_string());
            self.kill_child();
            return Err(e);
        }
        if response.get("ok").and_then(Value::as_bool) != Some(true) {
            let message = response
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("plugin reported failure")
                .to_string();
            self.session.finish_call(wall_ms, line.len() as u64, now_ms);
            self.session
                .record_fault(FaultKind::ReturnedError, now_ms, &message);
            return Err(SubprocessError::Plugin(message));
        }
        let result = response.get("result").cloned().unwrap_or(Value::Null);
        let mut actions = Vec::new();
        if let Some(requested) = response.get("actions").and_then(Value::as_array) {
            for action in requested.clone() {
                actions.push(self.perform_action(&action, now_ms));
            }
        }
        if let Some(fault) = self.session.finish_call(wall_ms, line.len() as u64, now_ms) {
            if fault == FaultKind::Timeout {
                self.kill_child();
            }
        }
        Ok(CallOutcome {
            result,
            actions,
            enforcement: self.enforcement(),
            wall_ms,
        })
    }

    fn exchange(&mut self, request: &Value) -> SResult<String> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(SubprocessError::Protocol("child not running".to_string()));
        };
        let mut text = request.to_string();
        text.push('\n');
        stdin.write_all(text.as_bytes())?;
        stdin.flush()?;
        let Some(lines) = self.lines.as_ref() else {
            return Err(SubprocessError::Protocol("child not running".to_string()));
        };
        match lines.recv_timeout(Duration::from_millis(self.call_timeout_ms)) {
            Ok(Ok(line)) => Ok(line),
            Ok(Err(e)) => Err(SubprocessError::Io(e)),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(SubprocessError::Timeout {
                timeout_ms: self.call_timeout_ms,
            }),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(SubprocessError::Protocol(
                "plugin closed stdout (exited?)".to_string(),
            )),
        }
    }

    /// Evaluate one requested host action; perform it only
    /// when allowed and performable here. Denials escalate.
    fn perform_action(&mut self, action: &Value, now_ms: u64) -> ActionOutcome {
        let name = action
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let attempted =
            match name.as_str() {
                "read_file" => action.get("path").and_then(Value::as_str).map(|path| {
                    AttemptedAction::ReadFile {
                        path: path.to_string(),
                    }
                }),
                "write_file" => action.get("path").and_then(Value::as_str).map(|path| {
                    AttemptedAction::WriteFile {
                        path: path.to_string(),
                    }
                }),
                "network_fetch" => action.get("host").and_then(Value::as_str).map(|host| {
                    AttemptedAction::NetworkFetch {
                        host: host.to_string(),
                    }
                }),
                "read_env" => {
                    action
                        .get("name")
                        .and_then(Value::as_str)
                        .map(|env| AttemptedAction::ReadEnv {
                            name: env.to_string(),
                        })
                }
                "spawn_process" => action
                    .get("program")
                    .and_then(Value::as_str)
                    .map(|program| AttemptedAction::SpawnProcess {
                        program: program.to_string(),
                    }),
                "clipboard_read" => Some(AttemptedAction::ClipboardRead),
                "clipboard_write" => Some(AttemptedAction::ClipboardWrite),
                _ => None,
            };
        let Some(attempted) = attempted else {
            self.note_violation(now_ms, "sandbox_unknown_action");
            return ActionOutcome {
                action: name,
                allowed: false,
                code: Some("sandbox_unknown_action".to_string()),
                result: None,
            };
        };
        match evaluate(&self.sandbox, &attempted) {
            Verdict::Deny { code, reason: _ } => {
                self.note_violation(now_ms, code);
                ActionOutcome {
                    action: name,
                    allowed: false,
                    code: Some(code.to_string()),
                    result: None,
                }
            }
            Verdict::Allow => {
                let result = self.perform_allowed(&attempted, action);
                ActionOutcome {
                    action: name,
                    allowed: true,
                    code: None,
                    result,
                }
            }
        }
    }

    fn perform_allowed(&self, attempted: &AttemptedAction, action: &Value) -> Option<Value> {
        match attempted {
            AttemptedAction::ReadFile { path } => {
                let normalized = normalize_relative_path(path)?;
                let full = self.project_root.join(&normalized);
                let bytes = std::fs::read(&full).ok()?;
                if bytes.len() > MAX_HOST_FILE_BYTES {
                    return None;
                }
                Some(json!({ "content": String::from_utf8_lossy(&bytes) }))
            }
            AttemptedAction::WriteFile { path } => {
                let normalized = normalize_relative_path(path)?;
                let content = action.get("content").and_then(Value::as_str)?;
                if content.len() > MAX_HOST_FILE_BYTES {
                    return None;
                }
                let full = self.project_root.join(&normalized);
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent).ok()?;
                }
                std::fs::write(&full, content).ok()?;
                Some(json!({ "written": content.len() }))
            }
            AttemptedAction::ReadEnv { name } => {
                // Only the host process value, only when the
                // sandbox allowlisted the name (verdict above).
                Some(json!({ "value": std::env::var(name).ok() }))
            }
            // Verdict-reported, never performed by this host:
            // no network fetch, no spawn, no clipboard here.
            _ => None,
        }
    }

    fn note_violation(&mut self, now_ms: u64, code: &str) {
        match self.violations.record_violation(now_ms) {
            Escalation::Warn => {}
            Escalation::Suspend => self.session.suspend(now_ms, code),
            Escalation::Quarantine => {
                self.session
                    .record_fault(FaultKind::DeniedAction, now_ms, code);
                self.session
                    .record_fault(FaultKind::DeniedAction, now_ms, code);
            }
        }
    }

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }
}

impl Drop for SubprocessHost {
    fn drop(&mut self) {
        self.kill_child();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec_sandbox::MountGrant;

    fn manifest(script: &str) -> Manifest {
        let text = format!(
            r#"{{
            "schema_version": 2,
            "id": "acme.sub",
            "name": "Sub",
            "version": "1.0.0",
            "kind": "subprocess",
            "entry": {{"type": "subprocess", "command": ["sh", "-c", {}]}},
            "compat": {{"api_version": 2}},
            "capabilities": [{{"kind": "session_read"}}, {{"kind": "fs_read", "path": "assets"}}],
            "license": {{"spdx": "MIT"}}
        }}"#,
            serde_json::to_string(script).unwrap()
        );
        Manifest::from_json(&text).unwrap()
    }

    fn config(root: &Path, approved: bool) -> SubprocessConfig {
        SubprocessConfig {
            explicit_approval: approved,
            project_root: root.to_path_buf(),
            env: BTreeMap::new(),
            call_timeout_ms: 2_000,
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
            budgets: HostBudgets::default(),
        }
    }

    fn grants() -> CapabilitySet {
        CapabilitySet::new([
            Capability::SessionRead,
            Capability::FsRead {
                path: "assets".to_string(),
            },
        ])
    }

    fn sandbox() -> SandboxGrants {
        SandboxGrants {
            mounts: vec![MountGrant {
                prefix: "assets/".to_string(),
                writable: false,
            }],
            ..SandboxGrants::default()
        }
    }

    fn temp_root(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rm-host-sub-{}-{test}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::write(dir.join("assets/note.txt"), b"hello assets").unwrap();
        dir
    }

    #[test]
    fn spawn_without_explicit_approval_is_refused() {
        let root = temp_root("approval");
        let m = manifest("read line; echo '{}'");
        let result = SubprocessHost::spawn(&m, grants(), sandbox(), config(&root, false));
        assert!(matches!(result, Err(SubprocessError::ApprovalRequired)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn gated_call_round_trip_and_action_verdicts() {
        let root = temp_root("roundtrip");
        // Reply ok with one allowed read and one escape attempt.
        let script = "read line; printf '%s\\n' '{\"id\":1,\"ok\":true,\"result\":{\"echo\":true},\"actions\":[{\"action\":\"read_file\",\"path\":\"assets/note.txt\"},{\"action\":\"read_file\",\"path\":\"../secret.txt\"},{\"action\":\"spawn_process\",\"program\":\"rm\"}]}'";
        let m = manifest(script);
        let mut host = SubprocessHost::spawn(&m, grants(), sandbox(), config(&root, true)).unwrap();
        assert_eq!(host.enforcement(), EnforcementLevel::ApiGateOnly);
        assert!(!host.enforcement().is_real_confinement());
        host.activate(0).unwrap();
        // Ungranted capability refused before anything is sent:
        // the child still expects request id 1 afterwards.
        let denied = host.call(&Capability::SessionWrite, "mutate", json!({}), 1);
        assert!(matches!(denied, Err(SubprocessError::Host(_))));
        let outcome = host
            .call(&Capability::SessionRead, "lint", json!({"x": 1}), 2)
            .unwrap();
        assert_eq!(outcome.result["echo"], json!(true));
        assert_eq!(outcome.actions.len(), 3);
        assert!(outcome.actions[0].allowed);
        assert_eq!(
            outcome.actions[0].result.as_ref().unwrap()["content"],
            json!("hello assets")
        );
        assert!(!outcome.actions[1].allowed);
        assert_eq!(
            outcome.actions[1].code.as_deref(),
            Some("sandbox_path_escape")
        );
        assert!(!outcome.actions[2].allowed);
        assert_eq!(
            outcome.actions[2].code.as_deref(),
            Some("sandbox_spawn_denied")
        );
        host.terminate(3);
        assert!(!host.is_running());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn timeout_kills_child_and_records_fault() {
        let root = temp_root("timeout");
        let m = manifest("read line; sleep 5");
        let mut cfg = config(&root, true);
        cfg.call_timeout_ms = 100;
        let mut host = SubprocessHost::spawn(&m, grants(), sandbox(), cfg).unwrap();
        host.activate(0).unwrap();
        let err = host.call(&Capability::SessionRead, "slow", json!({}), 1);
        assert!(matches!(err, Err(SubprocessError::Timeout { .. })));
        assert!(!host.is_running(), "timed-out child is killed");
        assert!(host.session().faults() >= 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn plugin_error_response_is_a_fault_not_a_crash() {
        let root = temp_root("error");
        let script =
            "read line; printf '%s\\n' '{\"id\":1,\"ok\":false,\"error\":\"lint failed\"}'";
        let m = manifest(script);
        let mut host = SubprocessHost::spawn(&m, grants(), sandbox(), config(&root, true)).unwrap();
        host.activate(0).unwrap();
        let err = host.call(&Capability::SessionRead, "lint", json!({}), 1);
        assert!(matches!(err, Err(SubprocessError::Plugin(_))));
        assert_eq!(host.session().faults(), 1);
        host.terminate(2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn environment_is_cleared_except_allowlisted() {
        let root = temp_root("env");
        // Report whether an allowlisted and a non-allowlisted
        // variable are visible to the child.
        let script = "read line; printf '{\"id\":1,\"ok\":true,\"result\":{\"allowed\":\"%s\",\"blocked\":\"%s\"}}\\n' \"${RM_ALLOWED:-absent}\" \"${RM_BLOCKED:-absent}\"";
        let m = manifest(script);
        let mut cfg = config(&root, true);
        cfg.env.insert("RM_ALLOWED".to_string(), "yes".to_string());
        cfg.env.insert("RM_BLOCKED".to_string(), "yes".to_string());
        let mut grants_box = sandbox();
        grants_box.env_names.insert("RM_ALLOWED".to_string());
        let mut host = SubprocessHost::spawn(&m, grants(), grants_box, cfg).unwrap();
        host.activate(0).unwrap();
        let outcome = host
            .call(&Capability::SessionRead, "env", json!({}), 1)
            .unwrap();
        assert_eq!(outcome.result["allowed"], json!("yes"));
        assert_eq!(outcome.result["blocked"], json!("absent"));
        host.terminate(2);
        let _ = std::fs::remove_dir_all(&root);
    }
}
