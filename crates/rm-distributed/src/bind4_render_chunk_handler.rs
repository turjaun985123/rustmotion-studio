//! Phase H live adoption: the `render_chunk` handler
//! and `--executor` selection (Plan 2 WS16
//! RM-1753/RM-1756/RM-1765; Plan 3 G07 worker fleet, G08
//! distributed render, D14 security, D21 tests).
//!
//! Phase G (`bind3_worker_executors`) built the typed
//! registry and exercised `encode_chunk` with the real
//! FFmpeg encoder in `host check`, but no `render_chunk`
//! handler was registered and the worker CLI had no
//! executor selection — a worker still could not be told
//! "you are a render worker" or prove it before claiming.
//! This module is that handler, with the renderer
//! injected so `rm-distributed` gains no render
//! dependency:
//!
//! - [`ChunkRenderer`] is the injected IO seam: one
//!   frame in, frame bytes (or a failure) out. The
//!   integrator implements it over the session render
//!   path / `cmd_render_chunk` in `rm-cli`; tests inject
//!   deterministic and failing renderers. Nothing here
//!   renders, and nothing claims a frame was rendered
//!   by anything but the injected implementation.
//! - [`render_chunk_handler`] validates the envelope's
//!   render params before any frame runs (unknown params
//!   refused, width/height/fps bounded, profile from a
//!   closed set), renders the half-open frame range in
//!   order, reports monotonic permille progress, and
//!   returns a deterministic manifest as the result
//!   bytes: per-frame name/size/SHA-256 plus range,
//!   project and output name. The registry digests the
//!   manifest into the receipt, so an artifact commit
//!   can be verified frame by frame (RM-1756) and a
//!   re-run of the same chunk produces the identical
//!   manifest bytes (idempotent commit).
//! - Failure discipline: a frame failure aborts the
//!   chunk with a stable code naming the frame — no
//!   partial manifest is ever returned as success, an
//!   empty frame is a failure (a renderer that produced
//!   nothing did not render), and an oversize frame is
//!   refused instead of being digested into a receipt
//!   nobody can store.
//! - [`ExecutorSelection`] is the `--executor` value
//!   logic: comma-separated kinds, aliases accepted via
//!   `ExecutorKind::parse`, duplicates collapsed in
//!   first-seen order, empty/unknown refused with stable
//!   codes. [`build_registry`] turns a selection plus
//!   injected handlers into a registry that advertises
//!   exactly what it can execute; selecting a kind with
//!   no handler is refused at startup, not discovered
//!   after claiming a job it cannot run.
//!
//! Honesty boundary: new file only. Registering the real
//! renderer, adding the `--executor` flag to
//! `host worker run`, and one end-to-end render job in
//! `host check` are integrator wiring; until then
//! "worker executes render jobs" is not claimed.
//! Unverified until CI runs the tests.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::bind3_worker_executors::{
    sha256_hex, ExecutorError, ExecutorKind, ExecutorRegistry, JobEnvelope,
};
use crate::host_worker::ClaimedJob;

pub const RENDER_MANIFEST_VERSION: u32 = 1;
/// One rendered frame's byte cap. Frames are digested
/// into the manifest, never carried in it; the cap stops
/// a broken renderer from making the worker hash
/// unbounded memory.
pub const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_RENDER_WIDTH: u64 = 7680;
pub const MAX_RENDER_HEIGHT: u64 = 4320;
pub const MAX_RENDER_FPS: u64 = 240;
pub const RENDER_PROFILES: &[&str] = &["preview", "draft", "final"];

/// Injected renderer. `frame` is absolute; the handler
/// owns range, progress, manifest and failure policy.
pub trait ChunkRenderer {
    fn render_frame(
        &mut self,
        project: &str,
        frame: u64,
        params: &RenderParams,
    ) -> Result<Vec<u8>, String>;
}

impl<F> ChunkRenderer for F
where
    F: FnMut(&str, u64, &RenderParams) -> Result<Vec<u8>, String>,
{
    fn render_frame(
        &mut self,
        project: &str,
        frame: u64,
        params: &RenderParams,
    ) -> Result<Vec<u8>, String> {
        self(project, frame, params)
    }
}

/// Validated render params from the envelope. Defaults
/// are explicit and recorded in the manifest, so a
/// receipt never hides which settings produced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderParams {
    pub width: u64,
    pub height: u64,
    pub fps: u64,
    pub profile: String,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 30,
            profile: "preview".to_string(),
        }
    }
}

impl RenderParams {
    /// Parse `envelope.params`. Unknown keys are refused:
    /// a submitter asking for a setting the worker does
    /// not understand must hear so, not get a silent
    /// default render at the wrong settings.
    pub fn from_envelope(envelope: &JobEnvelope) -> Result<Self, ExecutorError> {
        let mut params = Self::default();
        let Some(object) = envelope.params.as_object() else {
            if envelope.params.is_null() {
                return Ok(params);
            }
            return Err(ExecutorError::new(
                "render_params_shape",
                "render_chunk params must be an object".to_string(),
                "pass {\"width\":..,\"height\":..,\"fps\":..,\"profile\":..} or omit params",
            ));
        };
        for (key, value) in object {
            match key.as_str() {
                "width" => params.width = bounded(value, "width", 16, MAX_RENDER_WIDTH)?,
                "height" => params.height = bounded(value, "height", 16, MAX_RENDER_HEIGHT)?,
                "fps" => params.fps = bounded(value, "fps", 1, MAX_RENDER_FPS)?,
                "profile" => {
                    let profile = value.as_str().unwrap_or("");
                    if !RENDER_PROFILES.contains(&profile) {
                        return Err(ExecutorError::new(
                            "render_profile_unknown",
                            format!("unknown render profile '{profile}'"),
                            "use preview, draft, or final",
                        ));
                    }
                    params.profile = profile.to_string();
                }
                other => {
                    return Err(ExecutorError::new(
                        "render_params_unknown",
                        format!("unknown render_chunk param '{other}'"),
                        "supported params: width, height, fps, profile",
                    ));
                }
            }
        }
        Ok(params)
    }
}

fn bounded(value: &Value, name: &str, min: u64, max: u64) -> Result<u64, ExecutorError> {
    let number = value.as_u64().ok_or_else(|| {
        ExecutorError::new(
            "render_params_shape",
            format!("render_chunk param '{name}' must be a non-negative integer"),
            "pass plain integers for width/height/fps",
        )
    })?;
    if number < min || number > max {
        return Err(ExecutorError::new(
            "render_params_range",
            format!("render_chunk param '{name}' {number} outside {min}..={max}"),
            "choose settings inside the worker's render bounds",
        ));
    }
    Ok(number)
}

/// One frame's manifest record. Name is derived from the
/// absolute frame number, matching the chunk manifest
/// discipline of the plan/render path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderedFrame {
    pub frame: u64,
    pub name: String,
    pub size_bytes: usize,
    pub sha256: String,
}

pub fn frame_name(frame: u64) -> String {
    format!("frame-{frame:06}.png")
}

/// The handler body, separated from registration so the
/// integrator can also call it from `host check`
/// directly. Returns (manifest bytes, receipt JSON) in
/// the registry's handler shape.
pub fn render_chunk<R: ChunkRenderer>(
    renderer: &mut R,
    envelope: &JobEnvelope,
    progress: &mut dyn FnMut(u16),
) -> Result<(Vec<u8>, Value), ExecutorError> {
    if envelope.kind != ExecutorKind::RenderChunk {
        return Err(ExecutorError::new(
            "render_kind_mismatch",
            format!(
                "render_chunk handler received a {} envelope",
                envelope.kind.as_str()
            ),
            "route by envelope kind through the registry",
        ));
    }
    envelope.validate()?;
    let params = RenderParams::from_envelope(envelope)?;
    let project = envelope.project.clone().unwrap_or_default();
    let start = envelope.start_frame.unwrap_or(0);
    let end = envelope.end_frame.unwrap_or(0);
    let total = end - start;
    let mut frames = Vec::new();
    for (index, frame) in (start..end).enumerate() {
        let bytes = renderer
            .render_frame(&project, frame, &params)
            .map_err(|error| {
                ExecutorError::new(
                "render_frame_failed",
                format!("frame {frame} of {start}..{end} failed: {error}"),
                "fix the project/renderer and resubmit the chunk; no partial manifest was produced",
            )
            })?;
        if bytes.is_empty() {
            return Err(ExecutorError::new(
                "render_frame_empty",
                format!("frame {frame} rendered zero bytes"),
                "a renderer that produced nothing did not render; check the project",
            ));
        }
        if bytes.len() > MAX_FRAME_BYTES {
            return Err(ExecutorError::new(
                "render_frame_too_large",
                format!(
                    "frame {frame} is {} bytes, cap is {MAX_FRAME_BYTES}",
                    bytes.len()
                ),
                "render at bounded settings; move media through artifact storage",
            ));
        }
        frames.push(RenderedFrame {
            frame,
            name: frame_name(frame),
            size_bytes: bytes.len(),
            sha256: sha256_hex(&bytes),
        });
        let done = (index as u64 + 1) * 1000 / total;
        progress(done.min(1000) as u16);
    }
    let manifest = json!({
        "version": RENDER_MANIFEST_VERSION,
        "kind": "render_chunk",
        "project": project,
        "start_frame": start,
        "end_frame": end,
        "frame_count": total,
        "output_name": envelope.output_name,
        "params": params,
        "frames": frames,
    });
    let bytes = serde_json::to_vec(&manifest).map_err(|error| {
        ExecutorError::new(
            "render_manifest_encode",
            format!("render manifest encode: {error}"),
            "manifest fields are worker-generated; report this as a bug",
        )
    })?;
    let receipt = json!({
        "frames_rendered": total,
        "manifest_sha256": sha256_hex(&bytes),
        "profile": params.profile,
    });
    Ok((bytes, receipt))
}

/// Register the render handler on a registry. Grants are
/// deliberately not touched: capability granting is the
/// operator's startup decision, and `build_registry`
/// below is the path that pairs selection with grants.
pub fn register_render_chunk<R: ChunkRenderer + 'static>(
    registry: &mut ExecutorRegistry,
    mut renderer: R,
) {
    registry.register(
        ExecutorKind::RenderChunk,
        move |_job: &ClaimedJob, envelope: &JobEnvelope, progress: &mut dyn FnMut(u16)| {
            render_chunk(&mut renderer, envelope, progress)
        },
    );
}

/// Parsed `--executor` selection: the kinds this worker
/// advertises and will claim. Order is first-seen;
/// duplicates collapse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutorSelection {
    pub kinds: Vec<ExecutorKind>,
}

impl ExecutorSelection {
    pub fn parse(text: &str) -> Result<Self, ExecutorError> {
        let mut kinds: Vec<ExecutorKind> = Vec::new();
        for part in text.split(',') {
            let part = part.trim();
            if part.is_empty() {
                return Err(ExecutorError::new(
                    "executor_selection_empty",
                    format!("executor selection '{text}' has an empty entry"),
                    "pass e.g. --executor render_chunk,encode_chunk",
                ));
            }
            let kind = ExecutorKind::parse(part)?;
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        if kinds.is_empty() {
            return Err(ExecutorError::new(
                "executor_selection_empty",
                "executor selection is empty".to_string(),
                "pass e.g. --executor render_chunk",
            ));
        }
        Ok(Self { kinds })
    }

    pub fn contains(&self, kind: ExecutorKind) -> bool {
        self.kinds.contains(&kind)
    }

    pub fn to_arg(&self) -> String {
        self.kinds
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn to_json(&self) -> Value {
        json!({
            "executor_kinds": self.kinds.iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
        })
    }
}

/// Build a registry from a selection and the handlers
/// the host actually has. Selecting a kind with no
/// handler, or supplying a handler that was not
/// selected, are both startup refusals — advertised
/// kinds and executable kinds must be the same set.
/// Capabilities for selected kinds are granted here
/// because selection *is* the operator's grant decision
/// for this worker process.
pub fn build_registry(
    selection: &ExecutorSelection,
    render: Option<Box<dyn ChunkRenderer>>,
    registry: &mut ExecutorRegistry,
) -> Result<(), ExecutorError> {
    if selection.contains(ExecutorKind::RenderChunk) {
        match render {
            Some(renderer) => register_render_chunk(registry, BoxedRenderer(renderer)),
            None => {
                return Err(ExecutorError::new(
                    "executor_handler_missing",
                    "render_chunk selected but no renderer was supplied".to_string(),
                    "start the worker where the render path is available, or drop render_chunk",
                ));
            }
        }
    } else if render.is_some() {
        return Err(ExecutorError::new(
            "executor_handler_unselected",
            "a renderer was supplied but render_chunk was not selected".to_string(),
            "select render_chunk or do not supply a renderer; advertised kinds must match executable kinds",
        ));
    }
    for kind in &selection.kinds {
        if *kind != ExecutorKind::RenderChunk && !registry.kinds().contains(kind) {
            return Err(ExecutorError::new(
                "executor_handler_missing",
                format!(
                    "{} selected but no handler was registered for it",
                    kind.as_str()
                ),
                "register the handler at worker startup or drop the kind from --executor",
            ));
        }
        registry.grant_all_for(*kind);
    }
    Ok(())
}

struct BoxedRenderer(Box<dyn ChunkRenderer>);

impl ChunkRenderer for BoxedRenderer {
    fn render_frame(
        &mut self,
        project: &str,
        frame: u64,
        params: &RenderParams,
    ) -> Result<Vec<u8>, String> {
        self.0.render_frame(project, frame, params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind3_worker_executors::ExecutorOutput;

    fn envelope(params: Value) -> JobEnvelope {
        JobEnvelope {
            version: 1,
            kind: ExecutorKind::RenderChunk,
            custom_name: None,
            project: Some("projects/examples/fox-dialogue".to_string()),
            start_frame: Some(10),
            end_frame: Some(13),
            output_name: Some("chunk-000".to_string()),
            params,
        }
    }

    fn claimed(envelope: &JobEnvelope) -> ClaimedJob {
        ClaimedJob {
            job_id: "job-render-1".to_string(),
            lease_expires_ms: 60_000,
            payload: serde_json::to_vec(envelope).unwrap(),
        }
    }

    #[test]
    fn render_chunk_manifest_is_deterministic_and_digested() {
        let mut registry = ExecutorRegistry::new();
        let selection = ExecutorSelection::parse("render").unwrap();
        let renderer: Box<dyn ChunkRenderer> =
            Box::new(|project: &str, frame: u64, _params: &RenderParams| {
                Ok(format!("{project}:{frame}").into_bytes())
            });
        build_registry(&selection, Some(renderer), &mut registry).unwrap();
        assert_eq!(registry.kinds(), vec![ExecutorKind::RenderChunk]);

        let job = claimed(&envelope(json!({"profile": "final", "fps": 24})));
        let mut progress_seen = Vec::new();
        let output = registry
            .execute_envelope(&job, &mut |permille| progress_seen.push(permille))
            .unwrap();
        let output: ExecutorOutput = serde_json::from_slice(&output).unwrap();
        assert_eq!(output.kind, ExecutorKind::RenderChunk);
        assert_eq!(output.receipt["frames_rendered"], 3);
        assert_eq!(output.receipt["profile"], "final");
        assert!(progress_seen.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(progress_seen.last(), Some(&1000));

        // Same chunk, same manifest bytes: idempotent commit.
        let mut renderer = |project: &str, frame: u64, _params: &RenderParams| {
            Ok::<Vec<u8>, String>(format!("{project}:{frame}").into_bytes())
        };
        let (manifest_a, _) =
            render_chunk(&mut renderer, &envelope(json!({"fps": 24})), &mut |_| {}).unwrap();
        let (manifest_b, _) =
            render_chunk(&mut renderer, &envelope(json!({"fps": 24})), &mut |_| {}).unwrap();
        assert_eq!(manifest_a, manifest_b);
        let manifest: Value = serde_json::from_slice(&manifest_a).unwrap();
        assert_eq!(manifest["frames"][0]["name"], "frame-000010.png");
        assert_eq!(
            manifest["frames"][0]["sha256"],
            sha256_hex(b"projects/examples/fox-dialogue:10")
        );
        assert_eq!(manifest["params"]["width"], 1920);
    }

    #[test]
    fn frame_failure_aborts_without_partial_manifest() {
        let mut renderer = |_project: &str, frame: u64, _params: &RenderParams| {
            if frame == 11 {
                Err("renderer exploded (injected)".to_string())
            } else {
                Ok(b"png-bytes".to_vec())
            }
        };
        let error = render_chunk(&mut renderer, &envelope(Value::Null), &mut |_| {}).unwrap_err();
        assert_eq!(error.code, "render_frame_failed");
        assert!(error.message.contains("frame 11"));

        let mut empty =
            |_project: &str, _frame: u64, _params: &RenderParams| Ok::<Vec<u8>, String>(Vec::new());
        let error = render_chunk(&mut empty, &envelope(Value::Null), &mut |_| {}).unwrap_err();
        assert_eq!(error.code, "render_frame_empty");
    }

    #[test]
    fn params_validated_before_any_frame_runs() {
        let mut calls = 0usize;
        let mut renderer = |_project: &str, _frame: u64, _params: &RenderParams| {
            calls += 1;
            Ok::<Vec<u8>, String>(b"png".to_vec())
        };
        for (params, code) in [
            (json!({"codec": "h264"}), "render_params_unknown"),
            (json!({"width": 8}), "render_params_range"),
            (json!({"fps": 0}), "render_params_range"),
            (json!({"profile": "ultra"}), "render_profile_unknown"),
            (json!({"width": "wide"}), "render_params_shape"),
        ] {
            let error = render_chunk(&mut renderer, &envelope(params), &mut |_| {}).unwrap_err();
            assert_eq!(error.code, code);
        }
        assert_eq!(calls, 0);
    }

    #[test]
    fn selection_parsing_and_registry_pairing() {
        let selection = ExecutorSelection::parse("render_chunk, encode, render").unwrap();
        assert_eq!(
            selection.kinds,
            vec![ExecutorKind::RenderChunk, ExecutorKind::EncodeChunk]
        );
        assert_eq!(selection.to_arg(), "render_chunk,encode_chunk");
        assert_eq!(
            ExecutorSelection::parse("").unwrap_err().code,
            "executor_selection_empty"
        );
        assert_eq!(
            ExecutorSelection::parse("render,,echo").unwrap_err().code,
            "executor_selection_empty"
        );
        assert!(ExecutorSelection::parse("bogus").is_err());

        // Selected without handler: startup refusal.
        let mut registry = ExecutorRegistry::new();
        let error = build_registry(&selection, None, &mut registry).unwrap_err();
        assert_eq!(error.code, "executor_handler_missing");
        // Handler without selection: also refused.
        let echo_only = ExecutorSelection::parse("echo").unwrap();
        let renderer: Box<dyn ChunkRenderer> =
            Box::new(|_p: &str, _f: u64, _params: &RenderParams| Ok(b"png".to_vec()));
        let mut registry = ExecutorRegistry::echo_only();
        let error = build_registry(&echo_only, Some(renderer), &mut registry).unwrap_err();
        assert_eq!(error.code, "executor_handler_unselected");
        // Echo selected with echo handler present: grants
        // nothing (echo needs none) and advertises echo.
        let mut registry = ExecutorRegistry::echo_only();
        build_registry(&echo_only, None, &mut registry).unwrap();
        assert_eq!(registry.kinds(), vec![ExecutorKind::Echo]);
    }
}
