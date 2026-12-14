//! Phase G adoption model: worker executor kinds
//! (Plan 2 WS16 RM-1751/RM-1753/RM-1760; Plan 3 G07
//! worker fleet, G08 distributed render, G15 encoding,
//! D14 security, D21 tests).
//!
//! Phase F wired `rustmotion host worker run` with an
//! echo executor and said so in its output: "executor is
//! echo, no render job claimed". Phase F's ledger left
//! "worker render-job executor kind" as host adoption.
//! This module is the typed executor layer that replaces
//! echo without inventing a renderer inside
//! `rm-distributed` (which has no render/encoding
//! dependency and must not gain one for this):
//!
//! - [`ExecutorKind`] is the closed vocabulary, aligned
//!   with `pipeline_jobs::JobKind` and the pack job kinds
//!   (`render|export|preview|finish|custom`): `echo`
//!   (diagnostics, kept explicit), `render_chunk`,
//!   `encode_chunk`, `analysis`, and `custom` (named,
//!   capability-gated). An unknown kind is refused, never
//!   executed as echo.
//! - [`JobEnvelope`] is the versioned payload contract:
//!   kind, project reference, frame range, output name,
//!   and kind-specific parameters, validated before any
//!   handler runs — frame ranges are non-empty and
//!   bounded, output names are single safe path
//!   components, project references cannot traverse, and
//!   the payload size is capped. A legacy non-JSON
//!   payload is accepted only as explicit `echo` when
//!   the operator enabled it; otherwise it is refused
//!   with a stable code instead of being guessed at.
//! - [`ExecutorRegistry`] dispatches to injected
//!   handlers (the integrator registers the real
//!   renderer/encoder closures from `rm-cli`, where those
//!   crates are available). Registration declares the
//!   capabilities a kind needs; dispatch refuses a kind
//!   whose handler is absent or whose capabilities the
//!   worker was not granted. Progress is clamped
//!   monotonic permille, handler output is wrapped in a
//!   versioned [`ExecutorOutput`] envelope carrying the
//!   SHA-256 of the result bytes, and oversize output is
//!   refused rather than truncated.
//! - [`ExecutorRegistry::capabilities_json`] renders the
//!   worker's advertised kinds/capabilities for
//!   registration (RM-1753 worker registry metadata) and
//!   for the CLI's run summary, so "what will this worker
//!   actually execute" is stated before it claims work.
//!
//! Honesty boundary: no handler in this module renders
//! or encodes anything. The integrator registers real
//! handlers in `rm-cli` (render chunk via the session
//! render path, encode chunk via
//! `bind2_encoder_adapter`), adds `--executor
//! echo|render|encode|…` selection to the worker CLI,
//! and exercises one render job end to end in
//! `host check` before any render-execution claim.
//! Unverified until CI runs the tests.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::host_worker::{ClaimedJob, JobExecutor};

pub const EXECUTOR_ENVELOPE_VERSION: u32 = 1;
/// Payload cap: envelopes are plans, not media. Media
/// moves through artifact storage, never job payloads.
pub const MAX_ENVELOPE_BYTES: usize = 256 * 1024;
/// Output cap mirrors the transport frame discipline:
/// results are receipts/manifests, not frame bytes.
pub const MAX_OUTPUT_BYTES: usize = 1024 * 1024;
/// Frame-range bound for one chunk job (10 min at 60fps
/// is 36,000; a chunk larger than this is a planning bug).
pub const MAX_CHUNK_FRAMES: u64 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorKind {
    Echo,
    RenderChunk,
    EncodeChunk,
    Analysis,
    Custom,
}

impl ExecutorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Echo => "echo",
            Self::RenderChunk => "render_chunk",
            Self::EncodeChunk => "encode_chunk",
            Self::Analysis => "analysis",
            Self::Custom => "custom",
        }
    }

    pub fn parse(text: &str) -> Result<Self, ExecutorError> {
        match text {
            "echo" => Ok(Self::Echo),
            "render_chunk" | "render" => Ok(Self::RenderChunk),
            "encode_chunk" | "encode" | "finish" => Ok(Self::EncodeChunk),
            "analysis" | "analyse" | "analyze" => Ok(Self::Analysis),
            "custom" => Ok(Self::Custom),
            other => Err(ExecutorError::new(
                "executor_unknown_kind",
                format!("unknown executor kind '{other}'"),
                "use echo, render_chunk, encode_chunk, analysis, or custom",
            )),
        }
    }

    /// Capabilities a worker must be granted to run this
    /// kind. Echo needs none; everything that touches a
    /// project or writes output names it.
    pub fn required_capabilities(self) -> &'static [&'static str] {
        match self {
            Self::Echo => &[],
            Self::RenderChunk => &["project_read", "frame_write"],
            Self::EncodeChunk => &["frame_read", "media_write"],
            Self::Analysis => &["project_read"],
            Self::Custom => &["custom_execute"],
        }
    }
}

/// Stable executor failure: code for machines, message
/// and hint for operators. Rendered into the job report
/// by the worker loop, so codes must not drift.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutorError {
    pub code: String,
    pub message: String,
    pub hint: String,
}

impl ExecutorError {
    pub fn new(code: &str, message: String, hint: &str) -> Self {
        Self {
            code: code.to_string(),
            message,
            hint: hint.to_string(),
        }
    }

    pub fn render(&self) -> String {
        format!("{}: {} ({})", self.code, self.message, self.hint)
    }
}

impl std::fmt::Display for ExecutorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render())
    }
}

impl std::error::Error for ExecutorError {}

/// Versioned job payload. All fields beyond `version`
/// and `kind` are kind-dependent and validated in
/// [`JobEnvelope::validate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobEnvelope {
    pub version: u32,
    pub kind: ExecutorKind,
    /// Named handler for `custom`; must be absent for
    /// built-in kinds so a payload cannot smuggle a
    /// second dispatch decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
    /// Project reference (id or workspace-relative path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_frame: Option<u64>,
    /// Exclusive end frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_frame: Option<u64>,
    /// Single safe path component for the result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_name: Option<String>,
    /// Kind-specific parameters (profile, codec, …),
    /// passed to the handler uninterpreted but bounded.
    #[serde(default)]
    pub params: Value,
}

fn safe_component(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 128
        && !text.contains('/')
        && !text.contains('\\')
        && !text.contains("..")
        && !text.starts_with('.')
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn safe_project_ref(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 512
        && !text.starts_with('/')
        && !text.contains('\\')
        && !text.split('/').any(|part| part == ".." || part.is_empty())
}

impl JobEnvelope {
    pub fn echo() -> Self {
        Self {
            version: EXECUTOR_ENVELOPE_VERSION,
            kind: ExecutorKind::Echo,
            custom_name: None,
            project: None,
            start_frame: None,
            end_frame: None,
            output_name: None,
            params: Value::Null,
        }
    }

    /// Parse and validate a claimed job's payload.
    /// `allow_legacy_echo` is the operator's explicit
    /// opt-in for pre-envelope payloads (Phase F echo
    /// workers); without it a non-envelope payload is
    /// refused, not guessed.
    pub fn parse(payload: &[u8], allow_legacy_echo: bool) -> Result<Self, ExecutorError> {
        if payload.len() > MAX_ENVELOPE_BYTES {
            return Err(ExecutorError::new(
                "executor_payload_too_large",
                format!(
                    "job payload is {} bytes, cap is {MAX_ENVELOPE_BYTES}",
                    payload.len()
                ),
                "send a plan envelope; move media through artifact storage",
            ));
        }
        match serde_json::from_slice::<Self>(payload) {
            Ok(envelope) => {
                envelope.validate()?;
                Ok(envelope)
            }
            Err(error) => {
                if allow_legacy_echo {
                    Ok(Self::echo())
                } else {
                    Err(ExecutorError::new(
                        "executor_payload_not_envelope",
                        format!("job payload is not a v{EXECUTOR_ENVELOPE_VERSION} envelope: {error}"),
                        "submit a typed envelope, or run the worker with legacy echo explicitly enabled",
                    ))
                }
            }
        }
    }

    pub fn validate(&self) -> Result<(), ExecutorError> {
        if self.version != EXECUTOR_ENVELOPE_VERSION {
            return Err(ExecutorError::new(
                "executor_envelope_version",
                format!(
                    "envelope version {} != {EXECUTOR_ENVELOPE_VERSION}",
                    self.version
                ),
                "upgrade the submitter or the worker; versions are never guessed",
            ));
        }
        match self.kind {
            ExecutorKind::Custom => {
                let name = self.custom_name.as_deref().unwrap_or("");
                if !safe_component(name) {
                    return Err(ExecutorError::new(
                        "executor_custom_name",
                        format!("custom executor name '{name}' is not a safe component"),
                        "name the registered custom handler, e.g. \"subtitle-lint\"",
                    ));
                }
            }
            _ => {
                if self.custom_name.is_some() {
                    return Err(ExecutorError::new(
                        "executor_custom_name",
                        "custom_name is only valid for kind=custom".to_string(),
                        "remove custom_name or set kind to custom",
                    ));
                }
            }
        }
        if let Some(project) = &self.project {
            if !safe_project_ref(project) {
                return Err(ExecutorError::new(
                    "executor_project_ref",
                    format!("project reference '{project}' is not workspace-relative"),
                    "use a project id or a relative path without '..'",
                ));
            }
        }
        if let Some(output_name) = &self.output_name {
            if !safe_component(output_name) {
                return Err(ExecutorError::new(
                    "executor_output_name",
                    format!("output name '{output_name}' is not a single safe component"),
                    "use a bare file name; directories are the worker's decision",
                ));
            }
        }
        match self.kind {
            ExecutorKind::RenderChunk | ExecutorKind::EncodeChunk => {
                if self.project.is_none() {
                    return Err(ExecutorError::new(
                        "executor_project_required",
                        format!("{} jobs require a project reference", self.kind.as_str()),
                        "set project to the workspace-relative project path or id",
                    ));
                }
                let (start, end) = match (self.start_frame, self.end_frame) {
                    (Some(start), Some(end)) => (start, end),
                    _ => {
                        return Err(ExecutorError::new(
                            "executor_frame_range",
                            format!(
                                "{} jobs require start_frame and end_frame",
                                self.kind.as_str()
                            ),
                            "set an explicit half-open frame range",
                        ));
                    }
                };
                if end <= start || end - start > MAX_CHUNK_FRAMES {
                    return Err(ExecutorError::new(
                        "executor_frame_range",
                        format!("frame range {start}..{end} is empty or over the chunk bound"),
                        "split the job into bounded chunks",
                    ));
                }
                if self.output_name.is_none() {
                    return Err(ExecutorError::new(
                        "executor_output_required",
                        format!("{} jobs require an output_name", self.kind.as_str()),
                        "name the chunk result file",
                    ));
                }
            }
            ExecutorKind::Analysis => {
                if self.project.is_none() {
                    return Err(ExecutorError::new(
                        "executor_project_required",
                        "analysis jobs require a project reference".to_string(),
                        "set project to the workspace-relative project path or id",
                    ));
                }
            }
            ExecutorKind::Echo | ExecutorKind::Custom => {}
        }
        Ok(())
    }

    pub fn frame_count(&self) -> Option<u64> {
        match (self.start_frame, self.end_frame) {
            (Some(start), Some(end)) if end > start => Some(end - start),
            _ => None,
        }
    }
}

/// Versioned result envelope reported back as the job
/// output. `result_sha256` covers the handler's raw
/// result bytes so the coordinator can verify an
/// artifact commit against the report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutorOutput {
    pub version: u32,
    pub kind: ExecutorKind,
    pub job_id: String,
    pub output_name: Option<String>,
    pub result_len: usize,
    pub result_sha256: String,
    /// Handler receipt (manifest fragment, counts, …).
    pub receipt: Value,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// One injected handler. Returns (result bytes, receipt
/// JSON). The registry wraps, digests, and bounds it.
pub type ExecutorHandler = Box<
    dyn FnMut(
        &ClaimedJob,
        &JobEnvelope,
        &mut dyn FnMut(u16),
    ) -> Result<(Vec<u8>, Value), ExecutorError>,
>;

/// Dispatch table + granted capabilities for one worker.
pub struct ExecutorRegistry {
    handlers: BTreeMap<ExecutorKind, ExecutorHandler>,
    custom_handlers: BTreeMap<String, ExecutorHandler>,
    granted: BTreeSet<String>,
    allow_legacy_echo: bool,
}

impl Default for ExecutorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutorRegistry {
    pub fn new() -> Self {
        Self {
            handlers: BTreeMap::new(),
            custom_handlers: BTreeMap::new(),
            granted: BTreeSet::new(),
            allow_legacy_echo: false,
        }
    }

    /// A registry with only the built-in echo handler:
    /// the Phase F behaviour, now explicit and labelled.
    pub fn echo_only() -> Self {
        let mut registry = Self::new();
        registry.register(ExecutorKind::Echo, |job, _envelope, progress| {
            progress(1000);
            Ok((
                job.payload.clone(),
                json!({"echoed_bytes": job.payload.len()}),
            ))
        });
        registry.allow_legacy_echo = true;
        registry
    }

    pub fn grant(&mut self, capability: &str) {
        self.granted.insert(capability.to_string());
    }

    pub fn grant_all_for(&mut self, kind: ExecutorKind) {
        for capability in kind.required_capabilities() {
            self.grant(capability);
        }
    }

    pub fn set_allow_legacy_echo(&mut self, allow: bool) {
        self.allow_legacy_echo = allow;
    }

    pub fn register<F>(&mut self, kind: ExecutorKind, handler: F)
    where
        F: FnMut(
                &ClaimedJob,
                &JobEnvelope,
                &mut dyn FnMut(u16),
            ) -> Result<(Vec<u8>, Value), ExecutorError>
            + 'static,
    {
        self.handlers.insert(kind, Box::new(handler));
    }

    pub fn register_custom<F>(&mut self, name: &str, handler: F) -> Result<(), ExecutorError>
    where
        F: FnMut(
                &ClaimedJob,
                &JobEnvelope,
                &mut dyn FnMut(u16),
            ) -> Result<(Vec<u8>, Value), ExecutorError>
            + 'static,
    {
        if !safe_component(name) {
            return Err(ExecutorError::new(
                "executor_custom_name",
                format!("custom executor name '{name}' is not a safe component"),
                "register under a bare handler name",
            ));
        }
        self.custom_handlers
            .insert(name.to_string(), Box::new(handler));
        Ok(())
    }

    pub fn kinds(&self) -> Vec<ExecutorKind> {
        self.handlers.keys().copied().collect()
    }

    /// Advertised worker capabilities for registration
    /// and CLI summaries: kinds with a handler, custom
    /// names, granted capabilities, legacy-echo stance.
    pub fn capabilities_json(&self, worker_id: &str) -> Value {
        json!({
            "worker_id": worker_id,
            "executor_kinds": self.kinds().iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
            "custom_executors": self.custom_handlers.keys().collect::<Vec<_>>(),
            "granted_capabilities": self.granted.iter().collect::<Vec<_>>(),
            "allow_legacy_echo": self.allow_legacy_echo,
            "envelope_version": EXECUTOR_ENVELOPE_VERSION,
        })
    }

    fn check_capabilities(&self, kind: ExecutorKind) -> Result<(), ExecutorError> {
        for capability in kind.required_capabilities() {
            if !self.granted.contains(*capability) {
                return Err(ExecutorError::new(
                    "executor_capability_denied",
                    format!(
                        "{} requires capability '{capability}', which this worker was not granted",
                        kind.as_str()
                    ),
                    "grant the capability at worker startup or route the job elsewhere",
                ));
            }
        }
        Ok(())
    }

    /// Execute one claimed job through the registry.
    /// Every refusal is a stable-coded error; nothing
    /// falls back to echo.
    pub fn execute_envelope(
        &mut self,
        job: &ClaimedJob,
        progress: &mut dyn FnMut(u16),
    ) -> Result<Vec<u8>, ExecutorError> {
        let envelope = JobEnvelope::parse(&job.payload, self.allow_legacy_echo)?;
        self.check_capabilities(envelope.kind)?;
        // Monotonic clamped progress, whatever the
        // handler reports.
        let mut last: u16 = 0;
        let mut clamped = |permille: u16| {
            let value = permille.min(1000).max(last);
            last = value;
            progress(value);
        };
        let (result, receipt) = match envelope.kind {
            ExecutorKind::Custom => {
                let name = envelope.custom_name.clone().unwrap_or_default();
                let handler = self.custom_handlers.get_mut(&name).ok_or_else(|| {
                    ExecutorError::new(
                        "executor_custom_unregistered",
                        format!("no custom handler registered as '{name}'"),
                        "register the handler at worker startup or route the job elsewhere",
                    )
                })?;
                handler(job, &envelope, &mut clamped)?
            }
            kind => {
                let handler = self.handlers.get_mut(&kind).ok_or_else(|| {
                    ExecutorError::new(
                        "executor_kind_unregistered",
                        format!("this worker has no {} handler", kind.as_str()),
                        "start the worker with that executor kind or route the job elsewhere",
                    )
                })?;
                handler(job, &envelope, &mut clamped)?
            }
        };
        if result.len() > MAX_OUTPUT_BYTES {
            return Err(ExecutorError::new(
                "executor_output_too_large",
                format!(
                    "handler result is {} bytes, cap is {MAX_OUTPUT_BYTES}",
                    result.len()
                ),
                "return a receipt/manifest; move media through artifact storage",
            ));
        }
        clamped(1000);
        let output = ExecutorOutput {
            version: EXECUTOR_ENVELOPE_VERSION,
            kind: envelope.kind,
            job_id: job.job_id.clone(),
            output_name: envelope.output_name.clone(),
            result_len: result.len(),
            result_sha256: sha256_hex(&result),
            receipt,
        };
        serde_json::to_vec(&output).map_err(|error| {
            ExecutorError::new(
                "executor_output_encode",
                format!("output envelope encode: {error}"),
                "handler receipt must be JSON-serializable",
            )
        })
    }
}

/// The registry as a `host_worker::JobExecutor`, so the
/// integrator swaps one constructor argument in the
/// worker CLI arm.
impl JobExecutor for ExecutorRegistry {
    fn execute(
        &mut self,
        job: &ClaimedJob,
        progress: &mut dyn FnMut(u16),
    ) -> Result<Vec<u8>, String> {
        self.execute_envelope(job, progress)
            .map_err(|error| error.render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claimed(payload: Vec<u8>) -> ClaimedJob {
        ClaimedJob {
            job_id: "job-1".to_string(),
            lease_expires_ms: 60_000,
            payload,
        }
    }

    fn envelope_json(kind: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "version": 1,
            "kind": kind,
            "project": "projects/examples/fox-dialogue",
            "start_frame": 0,
            "end_frame": 90,
            "output_name": "chunk-000.mp4",
            "params": {"profile": "preview"},
        }))
        .unwrap()
    }

    fn render_registry() -> ExecutorRegistry {
        let mut registry = ExecutorRegistry::new();
        registry.grant_all_for(ExecutorKind::RenderChunk);
        registry.register(ExecutorKind::RenderChunk, |_job, envelope, progress| {
            progress(500);
            progress(250); // regressing progress is clamped
            let frames = envelope.frame_count().unwrap_or(0);
            Ok((
                format!("frames:{frames}").into_bytes(),
                json!({"frames_rendered": frames}),
            ))
        });
        registry
    }

    #[test]
    fn render_chunk_dispatches_with_digest_receipt() {
        let mut registry = render_registry();
        let mut seen: Vec<u16> = Vec::new();
        let output = registry
            .execute_envelope(&claimed(envelope_json("render_chunk")), &mut |p| {
                seen.push(p)
            })
            .unwrap();
        let parsed: ExecutorOutput = serde_json::from_slice(&output).unwrap();
        assert_eq!(parsed.kind, ExecutorKind::RenderChunk);
        assert_eq!(parsed.result_len, "frames:90".len());
        assert_eq!(parsed.result_sha256, sha256_hex(b"frames:90"));
        assert_eq!(parsed.receipt["frames_rendered"], json!(90));
        assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(seen.last(), Some(&1000));
    }

    #[test]
    fn unknown_kind_and_missing_handler_refuse_never_echo() {
        let mut registry = render_registry();
        // Unknown kind string fails envelope decode.
        let error = registry
            .execute_envelope(&claimed(envelope_json("teleport")), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_payload_not_envelope");
        // Known kind, no handler on this worker.
        registry.grant_all_for(ExecutorKind::EncodeChunk);
        let error = registry
            .execute_envelope(&claimed(envelope_json("encode_chunk")), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_kind_unregistered");
        assert_eq!(
            ExecutorKind::parse("render").unwrap(),
            ExecutorKind::RenderChunk
        );
        assert_eq!(
            ExecutorKind::parse("bogus").unwrap_err().code,
            "executor_unknown_kind"
        );
    }

    #[test]
    fn capability_gate_blocks_ungranted_kind() {
        let mut registry = ExecutorRegistry::new();
        registry.register(ExecutorKind::RenderChunk, |_job, _envelope, _progress| {
            Ok((Vec::new(), json!({})))
        });
        let error = registry
            .execute_envelope(&claimed(envelope_json("render_chunk")), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_capability_denied");
        assert!(error.message.contains("project_read"));
    }

    #[test]
    fn envelope_validation_rejects_traversal_and_bad_ranges() {
        let cases: Vec<(Value, &str)> = vec![
            (
                json!({"version": 2, "kind": "echo"}),
                "executor_envelope_version",
            ),
            (
                json!({"version": 1, "kind": "render_chunk",
                       "project": "../escape", "start_frame": 0,
                       "end_frame": 10, "output_name": "a.mp4"}),
                "executor_project_ref",
            ),
            (
                json!({"version": 1, "kind": "render_chunk",
                       "project": "p", "start_frame": 10,
                       "end_frame": 10, "output_name": "a.mp4"}),
                "executor_frame_range",
            ),
            (
                json!({"version": 1, "kind": "encode_chunk",
                       "project": "p", "start_frame": 0,
                       "end_frame": 10, "output_name": "../a.mp4"}),
                "executor_output_name",
            ),
            (
                json!({"version": 1, "kind": "render_chunk",
                       "start_frame": 0, "end_frame": 10,
                       "output_name": "a.mp4"}),
                "executor_project_required",
            ),
            (
                json!({"version": 1, "kind": "echo",
                       "custom_name": "sneaky"}),
                "executor_custom_name",
            ),
        ];
        for (value, code) in cases {
            let payload = serde_json::to_vec(&value).unwrap();
            let error = JobEnvelope::parse(&payload, false).unwrap_err();
            assert_eq!(error.code, code, "payload {value}");
        }
    }

    #[test]
    fn legacy_payload_echoes_only_when_explicitly_allowed() {
        let mut strict = render_registry();
        let error = strict
            .execute_envelope(&claimed(b"raw-bytes".to_vec()), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_payload_not_envelope");

        let mut echo = ExecutorRegistry::echo_only();
        let output = echo
            .execute_envelope(&claimed(b"raw-bytes".to_vec()), &mut |_| {})
            .unwrap();
        let parsed: ExecutorOutput = serde_json::from_slice(&output).unwrap();
        assert_eq!(parsed.kind, ExecutorKind::Echo);
        assert_eq!(parsed.result_sha256, sha256_hex(b"raw-bytes"));
        let advertised = echo.capabilities_json("w1");
        assert_eq!(advertised["executor_kinds"], json!(["echo"]));
        assert_eq!(advertised["allow_legacy_echo"], json!(true));
    }

    #[test]
    fn custom_handler_dispatch_and_unregistered_refusal() {
        let mut registry = ExecutorRegistry::new();
        registry.grant_all_for(ExecutorKind::Custom);
        registry
            .register_custom("subtitle-lint", |_job, envelope, progress| {
                progress(1000);
                Ok((b"clean".to_vec(), json!({"params": envelope.params})))
            })
            .unwrap();
        let payload = serde_json::to_vec(&json!({
            "version": 1, "kind": "custom",
            "custom_name": "subtitle-lint",
            "params": {"language": "ben"},
        }))
        .unwrap();
        let output = registry
            .execute_envelope(&claimed(payload), &mut |_| {})
            .unwrap();
        let parsed: ExecutorOutput = serde_json::from_slice(&output).unwrap();
        assert_eq!(parsed.receipt["params"]["language"], json!("ben"));

        let payload = serde_json::to_vec(&json!({
            "version": 1, "kind": "custom", "custom_name": "missing",
        }))
        .unwrap();
        let error = registry
            .execute_envelope(&claimed(payload), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_custom_unregistered");
        assert!(registry
            .register_custom("../evil", |_job, _envelope, _progress| {
                Ok((Vec::new(), json!({})))
            })
            .is_err());
    }

    #[test]
    fn oversize_payload_and_output_refused() {
        let mut registry = ExecutorRegistry::echo_only();
        let big = vec![b'x'; MAX_ENVELOPE_BYTES + 1];
        let error = registry
            .execute_envelope(&claimed(big), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_payload_too_large");

        let mut registry = ExecutorRegistry::new();
        registry.grant_all_for(ExecutorKind::Analysis);
        registry.register(ExecutorKind::Analysis, |_job, _envelope, _progress| {
            Ok((vec![0u8; MAX_OUTPUT_BYTES + 1], json!({})))
        });
        let payload = serde_json::to_vec(&json!({
            "version": 1, "kind": "analysis", "project": "p",
        }))
        .unwrap();
        let error = registry
            .execute_envelope(&claimed(payload), &mut |_| {})
            .unwrap_err();
        assert_eq!(error.code, "executor_output_too_large");
    }
}
