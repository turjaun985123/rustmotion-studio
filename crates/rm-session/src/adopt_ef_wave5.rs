//! Adoption Wave 5, Domains E+F leftovers (Editor/HCI
//! RM-6001..7000, Web/XR RM-7001..8000): the remaining
//! CI-closable cells from the Wave 4 zero pools
//! (`docs/mega/adopt-e-wave4.md`, `adopt-f-wave4.md`).
//! Counting: `docs/mega/adopt-ef-wave5.md`.
//!
//! Subjects are real, distinct per workstream: E subjects
//! are the typed output of each workstream's distinct
//! registry command (`adopt_e_surfaces::SURFACE_CASES`,
//! typed checks re-run) dispatched on a shipped example;
//! F subjects are `adopt_f_wave4::produce` (distinct
//! shipped web-runtime executions). F16 (WebXR) and F18
//! (live streaming) have no genuine subject and stay zero
//! in every dimension here — XR/hardware cells are never
//! claimed from software shapes.
//!
//! - D02: the six E + six F catalog-only schema names as
//!   real validated types constructed from the real subject
//!   output (F16 `XrSessionDecision` stays zero: XR).
//! - D12: measured wall-clock SOFTWARE samples (5 reps of
//!   real subject production on the CI runner, p95 against
//!   a generous ceiling, provenance-labelled). No Vega 7,
//!   real-display, browser or device number is claimed.
//! - D22 (E): integration re-execution of the subject
//!   command from scratch reproduces the subject digest
//!   (F D22 was counted in Wave 4; F16/F18 stay zero).
//! - D28: only E14 — the shipped editor layout presets
//!   (`PRESET_LAYOUTS` in `editor/src/workflows.ts`,
//!   mounted in `App.tsx`) that Wave 2 missed. The other
//!   remaining D28 cells have no shipped preset/template
//!   content tied to their workstream and stay zero.
//! - D32: real loopback worker dispatch per workstream
//!   (Domain G Wave 4 shape): coordinator sends
//!   `{domain, ws, kind}` over TCP to `127.0.0.1`, the
//!   worker thread executes that workstream's real subject
//!   production and returns its manifest; digest equality
//!   is verified. Same-host loopback only: no remote
//!   transport, TLS, auth or hosted queue is claimed.
//! - D36: local telemetry — consent defaults off, grant
//!   enables, revoke stops; the event carries only event
//!   name + aggregate units/quantity (no payload, content
//!   or paths) and is sent over loopback TCP to a
//!   caller-supplied local endpoint that acks it. No
//!   hosted telemetry service exists or is claimed.
//! - D42: real glTF/GLB/OBJ/USDA export-import round-trips
//!   through the shipped `rm_core::assets` interchange
//!   exporter/importer over shipped example projects, one
//!   distinct (project, format) pair per workstream, the
//!   subject digest bound into scene metadata, format
//!   losses reported by `verify_round_trip_format`.
//!   Blender/external DCC execution stays blocked.
//! - D49: unsigned proof bundle binding domain/ws/kind/
//!   units/digest under a checksum; tampering fails
//!   verification (Domain G/H Wave 4 shape). Not signed,
//!   not archived from a green run — stated plainly.
//!
//! D03/D10/D24/D26/D30 and E D45/D46 were counted in
//! earlier phases and are never recounted; the D30
//! headless-Chrome CI proof is asserted as supporting
//! shape only. D25 (shared CI job is not a per-workstream
//! gate, F Wave 4 precedent), D41 (only runnable plugin
//! is subtitle-lint), F D45 and F D46 (no shipped
//! deprecation warning) stay zero with evidence asserted
//! in tests.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::adopt_c_wave3::{flatten, sha256_hex};
use crate::adopt_e_surfaces::SURFACE_CASES;

/// One real per-workstream subject: typed output of a
/// distinct shipped execution, flattened digest, unit
/// count and quantity read from that output.
#[derive(Debug, Clone)]
pub struct EfSubject {
    pub domain: &'static str,
    pub ws: &'static str,
    pub kind: String,
    pub digest: String,
    pub units: u64,
    pub quantity: f64,
    pub payload: Value,
}

/// F16 WebXR / F18 live streaming: no genuine subject,
/// zero in every dimension of this wave.
pub fn eligible(domain: &str, ws: &str) -> bool {
    !(domain == "F" && matches!(ws, "F16" | "F18"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Produce the real E subject: dispatch the workstream's
/// distinct registry command on its shipped example (the
/// Wave 4 execution shape), typed check re-run, volatile
/// identity fields dropped from the digest.
pub fn produce_e(ws: &str) -> EfSubject {
    use crate::{SessionConfig, SessionManager};
    use std::sync::atomic::{AtomicU64, Ordering};

    let case = SURFACE_CASES
        .iter()
        .find(|case| case.workstream == ws)
        .unwrap_or_else(|| panic!("no E surface case for {ws}"));
    let mut config = SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    let mut mgr = SessionManager::new(config).expect("session manager");
    let dispatch = |mgr: &mut SessionManager, command: &str, args: Value| {
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
    };
    if let Some(project) = case.project {
        dispatch(&mut mgr, "project_open", json!({ "path": project }));
    }
    if let Some((setup_command, setup_args)) = case.setup {
        dispatch(&mut mgr, setup_command, setup_args());
    }
    let out = if case.workstream == "E13" {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let path = format!(
            "target/adopt-ef-wave5-autosave-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        );
        let out = dispatch(
            &mut mgr,
            case.command,
            json!({ "path": path, "copy_assets": true }),
        );
        let _ = std::fs::remove_dir_all(repo_root().join(&path));
        out
    } else {
        dispatch(&mut mgr, case.command, (case.args)())
    };
    (case.check)(&out);
    let (mut entries, _) = flatten(&out);
    let root = repo_root()
        .canonicalize()
        .unwrap_or_else(|_| repo_root())
        .display()
        .to_string();
    entries.retain(|key, value| {
        let leaf = key.rsplit(['.', '[']).next().unwrap_or(key);
        !matches!(
            leaf,
            "session_id"
                | "project_dir"
                | "project_file"
                | "debug_id"
                | "sidecar"
                | "persisted"
                | "path"
        ) && !key.contains("bookmarks")
            && !key.contains("snapshots")
            && !value.contains(&root)
    });
    assert!(entries.len() >= 3, "{ws} subject too thin: {entries:?}");
    let canonical = entries
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let byte_len: u64 = entries
        .iter()
        .map(|(k, v)| (k.len() + v.len()) as u64)
        .sum();
    EfSubject {
        domain: "E",
        ws: case.workstream,
        kind: case.command.to_string(),
        digest: sha256_hex(canonical.as_bytes()),
        units: entries.len() as u64,
        quantity: byte_len as f64,
        payload: out,
    }
}

/// Produce the real F subject via the Wave 4 shipped
/// web-runtime executions.
pub fn produce_f(ws: &'static str) -> EfSubject {
    let subject = crate::adopt_f_wave4::produce(ws);
    EfSubject {
        domain: "F",
        ws: subject.ws,
        kind: subject.kind.to_string(),
        digest: subject.digest(),
        units: subject.units,
        quantity: subject.quantity,
        payload: subject.payload,
    }
}

pub fn produce(domain: &str, ws: &'static str) -> EfSubject {
    match domain {
        "E" => produce_e(ws),
        "F" => produce_f(ws),
        other => panic!("unknown domain {other}"),
    }
}

pub const E_WORKSTREAMS: &[&str] = &[
    "E01", "E02", "E03", "E04", "E05", "E06", "E07", "E08", "E09", "E10", "E11", "E12", "E13",
    "E14", "E15", "E16", "E17", "E18", "E19", "E20",
];
pub const F_WORKSTREAMS: &[&str] = &[
    "F01", "F02", "F03", "F04", "F05", "F06", "F07", "F08", "F09", "F10", "F11", "F12", "F13",
    "F14", "F15", "F16", "F17", "F18", "F19", "F20",
];

fn ws_number(ws: &str) -> u32 {
    ws[1..].parse().expect("workstream number")
}

/// RM id: E01 is RM-6001..6050, F20 is RM-7951..8000.
pub fn rm_id(domain: &str, ws: &str, dim: u32) -> u32 {
    let base = if domain == "E" { 6000 } else { 7000 };
    base + (ws_number(ws) - 1) * 50 + dim
}

/// Scope: task dimensions intersected with the remaining
/// zero pool. Prior-counted dimensions (D03/D10/D24/D26/
/// D30, E D45/D46, F D22 counted rows) are absent by
/// construction. (domain, dim, workstream numbers)
pub const SCOPE: &[(&str, u32, &[u32])] = &[
    ("E", 2, &[4, 5, 7, 11, 14, 15]),
    (
        "E",
        12,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "E",
        22,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "E",
        25,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ("E", 28, &[2, 3, 10, 11, 12, 13, 14, 15, 17]),
    (
        "E",
        32,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "E",
        36,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "E",
        41,
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 18, 20],
    ),
    (
        "E",
        42,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "E",
        49,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ("F", 2, &[3, 4, 6, 15, 16, 20]),
    (
        "F",
        12,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ("F", 22, &[16, 18]),
    (
        "F",
        25,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ],
    ),
    ("F", 28, &[1, 2, 3, 6, 7, 8, 9, 12, 16, 18, 19]),
    (
        "F",
        32,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "F",
        36,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "F",
        41,
        &[1, 2, 3, 4, 6, 7, 8, 9, 10, 13, 15, 16, 18, 19, 20],
    ),
    (
        "F",
        42,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ("F", 45, &[13, 16, 17, 18, 19]),
    (
        "F",
        46,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        "F",
        49,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
];

/// Counted adjudication within scope. Everything not
/// counted stays zero with the reason in the audit doc.
pub fn counted(domain: &str, ws: &str, dim: u32) -> bool {
    if !eligible(domain, ws) {
        return false;
    }
    match (domain, dim) {
        ("E", 2) | ("E", 12) | ("E", 22) | ("E", 32) | ("E", 36) | ("E", 42) | ("E", 49) => true,
        ("E", 28) => ws == "E14",
        ("F", 2) | ("F", 12) | ("F", 32) | ("F", 36) | ("F", 42) | ("F", 49) => true,
        _ => false,
    }
}

pub fn scope_cells() -> Vec<(&'static str, String, u32, u32)> {
    let mut cells = Vec::new();
    for (domain, dim, numbers) in SCOPE {
        for number in *numbers {
            let ws = format!("{domain}{number:02}");
            let id = rm_id(domain, &ws, *dim);
            cells.push((*domain, ws, *dim, id));
        }
    }
    cells
}

pub fn counted_cells() -> Vec<u32> {
    scope_cells()
        .into_iter()
        .filter(|(domain, ws, dim, _)| counted(domain, ws, *dim))
        .map(|(_, _, _, id)| id)
        .collect()
}

pub fn zeroed_cells() -> Vec<u32> {
    scope_cells()
        .into_iter()
        .filter(|(domain, ws, dim, _)| !counted(domain, ws, *dim))
        .map(|(_, _, _, id)| id)
        .collect()
}

// ---- D02 catalog-only schemas as real types -----------------

fn payload_u64(payload: &Value, path: &[&str]) -> Option<u64> {
    let mut node = payload;
    for key in path {
        node = &node[*key];
    }
    node.as_u64()
}

fn payload_array_len(payload: &Value, path: &[&str]) -> Option<usize> {
    let mut node = payload;
    for key in path {
        node = &node[*key];
    }
    node.as_array().map(Vec::len)
}

fn payload_str<'a>(payload: &'a Value, path: &[&str]) -> Option<&'a str> {
    let mut node = payload;
    for key in path {
        node = &node[*key];
    }
    node.as_str()
}

fn digest_ok(digest: &str) -> bool {
    digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit())
}

/// E04 catalog schema, now a real type fed by the shipped
/// `timeline_summary` output on fox-dialogue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineView {
    pub dialogue_clips: usize,
    pub duration_frames: u64,
    pub warnings: usize,
    pub subject_digest: String,
}

impl TimelineView {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let view = TimelineView {
            dialogue_clips: payload_array_len(&subject.payload, &["dialogue"])
                .ok_or("timeline dialogue clips missing")?,
            duration_frames: payload_u64(&subject.payload, &["duration_frames"])
                .ok_or("timeline duration missing")?,
            warnings: payload_array_len(&subject.payload, &["warnings"])
                .ok_or("timeline warnings missing")?,
            subject_digest: subject.digest.clone(),
        };
        view.validate()?;
        Ok(view)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.dialogue_clips == 0 || self.duration_frames == 0 || !digest_ok(&self.subject_digest)
        {
            return Err("TimelineView needs clips, duration and a subject digest".into());
        }
        Ok(())
    }
}

/// E05 catalog schema, fed by the real `animation_track_set`
/// curve edit (dirty + one undo step).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurveChannel {
    pub dirty: bool,
    pub undo_depth: u64,
    pub subject_digest: String,
}

impl CurveChannel {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let channel = CurveChannel {
            dirty: subject.payload["dirty"] == true,
            undo_depth: payload_u64(&subject.payload, &["undo_depth"])
                .ok_or("curve undo depth missing")?,
            subject_digest: subject.digest.clone(),
        };
        channel.validate()?;
        Ok(channel)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.dirty || self.undo_depth == 0 || !digest_ok(&self.subject_digest) {
            return Err("CurveChannel edit must dirty the project as one undo step".into());
        }
        Ok(())
    }
}

/// E07 catalog schema, fed by `rig_inspect` on the fox rig.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigModel {
    pub bones: usize,
    pub healthy: bool,
    pub subject_digest: String,
}

impl RigModel {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let model = RigModel {
            bones: payload_array_len(&subject.payload, &["bones"]).ok_or("rig bones missing")?,
            healthy: subject.payload["health"]["healthy"] == true,
            subject_digest: subject.digest.clone(),
        };
        model.validate()?;
        Ok(model)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.bones == 0 || !self.healthy || !digest_ok(&self.subject_digest) {
            return Err("RigModel needs a healthy rig with bones".into());
        }
        Ok(())
    }
}

/// E11 catalog schema, fed by the palette inspect top hit
/// plus the live registry size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandRegistry {
    pub top_command: String,
    pub top_capability: String,
    pub results: usize,
    pub registry_commands: usize,
    pub subject_digest: String,
}

impl CommandRegistry {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let results = subject.payload["report"]["results"]
            .as_array()
            .ok_or("palette results missing")?;
        let top = results.first().ok_or("palette results empty")?;
        let registry = CommandRegistry {
            top_command: top["command"].as_str().unwrap_or_default().to_string(),
            top_capability: top["capability"].as_str().unwrap_or_default().to_string(),
            results: results.len(),
            registry_commands: crate::registry::COMMAND_REGISTRY.len(),
            subject_digest: subject.digest.clone(),
        };
        registry.validate()?;
        Ok(registry)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.top_command.is_empty()
            || self.top_capability.is_empty()
            || self.results == 0
            || self.registry_commands == 0
            || !digest_ok(&self.subject_digest)
        {
            return Err("CommandRegistry needs a classified top hit in a live registry".into());
        }
        Ok(())
    }
}

/// E14 catalog schema, fed by the layout-apply effect plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DockTree {
    pub applied: bool,
    pub effect_op: String,
    pub hidden_panels: Vec<String>,
    pub subject_digest: String,
}

impl DockTree {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let effect = &subject.payload["effects"][0];
        let tree = DockTree {
            applied: subject.payload["applied"] == true,
            effect_op: effect["op"].as_str().unwrap_or_default().to_string(),
            hidden_panels: effect["hidden_panels"]
                .as_array()
                .map(|panels| {
                    panels
                        .iter()
                        .filter_map(|panel| panel.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            subject_digest: subject.digest.clone(),
        };
        tree.validate()?;
        Ok(tree)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.applied
            || self.effect_op != "set_editor_layout"
            || self.hidden_panels.is_empty()
            || !digest_ok(&self.subject_digest)
        {
            return Err("DockTree needs an applied layout effect with hidden panels".into());
        }
        Ok(())
    }
}

/// E15 catalog schema, fed by the a11y contract inspect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A11yAudit {
    pub ok: bool,
    pub problems: usize,
    pub subject_digest: String,
}

impl A11yAudit {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let audit = A11yAudit {
            ok: subject.payload["report"]["ok"] == true,
            problems: payload_array_len(&subject.payload, &["report", "problems"])
                .ok_or("a11y problems missing")?,
            subject_digest: subject.digest.clone(),
        };
        audit.validate()?;
        Ok(audit)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.ok || self.problems != 0 || !digest_ok(&self.subject_digest) {
            return Err("A11yAudit contract must pass with no problems".into());
        }
        Ok(())
    }
}

/// F03 catalog schema, fed by the WebGL2 fallback-chain
/// tier selection (selection, not WebGPU proof).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallbackReport {
    pub tier: String,
    pub fallback_chain_len: usize,
    pub subject_digest: String,
}

impl FallbackReport {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let report = FallbackReport {
            tier: payload_str(&subject.payload, &["tier", "tier"])
                .unwrap_or_default()
                .to_string(),
            fallback_chain_len: payload_array_len(&subject.payload, &["tier", "fallback_chain"])
                .ok_or("fallback chain missing")?,
            subject_digest: subject.digest.clone(),
        };
        report.validate()?;
        Ok(report)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.tier != "webgl2" || self.fallback_chain_len == 0 || !digest_ok(&self.subject_digest)
        {
            return Err("FallbackReport needs the webgl2 tier and its chain".into());
        }
        Ok(())
    }
}

/// F04 catalog schema, fed by the shipped public JS/TS API
/// inventory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiInventory {
    pub entries: usize,
    pub subject_digest: String,
}

impl ApiInventory {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let inventory = ApiInventory {
            entries: payload_array_len(&subject.payload, &["api"])
                .ok_or("public api entries missing")?,
            subject_digest: subject.digest.clone(),
        };
        inventory.validate()?;
        Ok(inventory)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.entries == 0 || !digest_ok(&self.subject_digest) {
            return Err("ApiInventory needs shipped API entries".into());
        }
        Ok(())
    }
}

/// F06 catalog schema, fed by the browser-editor selection
/// state read back through `get_state`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebEditorSession {
    pub parameters: usize,
    pub subject_digest: String,
}

impl WebEditorSession {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let session = WebEditorSession {
            parameters: subject.payload["parameters"]
                .as_object()
                .map(|params| params.len())
                .ok_or("editor session parameters missing")?,
            subject_digest: subject.digest.clone(),
        };
        session.validate()?;
        Ok(session)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.parameters == 0 || !digest_ok(&self.subject_digest) {
            return Err("WebEditorSession needs live editor parameters".into());
        }
        Ok(())
    }
}

/// F15 catalog schema, fed by the camera-FOV interaction
/// that moves the evaluated frame hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionEvent {
    pub hash_before: String,
    pub hash_after: String,
    pub fov_degrees: f64,
    pub subject_digest: String,
}

impl InteractionEvent {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let event = InteractionEvent {
            hash_before: payload_str(&subject.payload, &["hash_before"])
                .unwrap_or_default()
                .to_string(),
            hash_after: payload_str(&subject.payload, &["hash_after"])
                .unwrap_or_default()
                .to_string(),
            fov_degrees: subject.quantity,
            subject_digest: subject.digest.clone(),
        };
        event.validate()?;
        Ok(event)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.hash_before.is_empty()
            || self.hash_before == self.hash_after
            || !self.fov_degrees.is_finite()
            || self.fov_degrees <= 0.0
            || !digest_ok(&self.subject_digest)
        {
            return Err("InteractionEvent must move the frame hash".into());
        }
        Ok(())
    }
}

/// F20 catalog schema, fed by the deployment cache-control
/// + PWA/offline gap reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeploymentManifest {
    pub sections: usize,
    pub subject_digest: String,
}

impl DeploymentManifest {
    pub fn from_subject(subject: &EfSubject) -> Result<Self, String> {
        let sections = ["cache", "pwa", "offline"]
            .iter()
            .filter(|key| !subject.payload[**key].is_null())
            .count();
        let manifest = DeploymentManifest {
            sections,
            subject_digest: subject.digest.clone(),
        };
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.sections != 3 || !digest_ok(&self.subject_digest) {
            return Err("DeploymentManifest needs cache, PWA and offline sections".into());
        }
        Ok(())
    }
}

// ---- D12 measured software samples --------------------------

/// One measured, provenance-labelled SOFTWARE sample set:
/// wall-clock of real subject production on the CI runner.
/// Hardware legs (Vega 7, real display/browser/XR/mobile)
/// are not sampled and stay blocked-human.
#[derive(Debug, Clone)]
pub struct PerfSample {
    pub domain: &'static str,
    pub ws: &'static str,
    pub workload: String,
    pub provenance: &'static str,
    pub samples_ms: Vec<f64>,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub ceiling_ms: f64,
}

pub fn measure_subject(domain: &'static str, ws: &'static str, reps: usize) -> PerfSample {
    let mut samples_ms = Vec::new();
    let mut digest: Option<String> = None;
    let mut workload = String::new();
    for _ in 0..reps {
        let started = Instant::now();
        let subject = produce(domain, ws);
        samples_ms.push(started.elapsed().as_secs_f64() * 1000.0);
        workload = subject.kind.clone();
        match &digest {
            None => digest = Some(subject.digest),
            Some(expected) => assert_eq!(&subject.digest, expected, "{ws} digest stable"),
        }
    }
    let mut sorted = samples_ms.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite samples"));
    let median_ms = sorted[sorted.len() / 2];
    let p95_ms = sorted[((sorted.len() as f64 * 0.95).ceil() as usize).min(sorted.len()) - 1];
    PerfSample {
        domain,
        ws,
        workload,
        provenance: "software-ci",
        samples_ms,
        median_ms,
        p95_ms,
        // Generous software ceiling: subject production is a
        // session dispatch / runtime evaluation, not a frame
        // budget. The claim is measured + labelled, not fast.
        ceiling_ms: 30_000.0,
    }
}

// ---- D32 loopback worker dispatch ---------------------------

/// Loopback law: only 127.0.0.0/8 / ::1 targets, explicit
/// port. Remote workers are refused, never downgraded.
pub fn validate_loopback(addr: SocketAddr) -> Result<(), String> {
    if !addr.ip().is_loopback() {
        return Err(format!("refusing non-loopback worker endpoint {addr}"));
    }
    if addr.port() == 0 {
        return Err("worker endpoint needs an explicit port".to_string());
    }
    Ok(())
}

/// Coordinator side: dispatch one workstream job to a
/// loopback worker and return its result manifest.
pub fn dispatch_worker_job(
    addr: SocketAddr,
    domain: &str,
    ws: &str,
    kind: &str,
) -> Result<Value, String> {
    validate_loopback(addr)?;
    if !eligible(domain, ws) {
        return Err(format!("{domain}{ws} has no dispatchable subject"));
    }
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|e| format!("worker connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let job = json!({ "domain": domain, "ws": ws, "kind": kind });
    writeln!(stream, "{job}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let result: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    if result["kind"] != kind || result["ws"] != ws {
        return Err(format!("worker returned wrong manifest: {result}"));
    }
    Ok(result)
}

/// Worker side: accept one loopback connection, execute
/// the named workstream's real subject production, reply
/// with the manifest (kind/units/quantity/digest).
pub fn serve_one_worker_job(listener: &TcpListener) -> Result<Value, String> {
    let (stream, peer) = listener.accept().map_err(|e| e.to_string())?;
    if !peer.ip().is_loopback() {
        return Err(format!("refusing non-loopback peer {peer}"));
    }
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let job: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    let domain = job["domain"].as_str().ok_or("job missing domain")?;
    let ws = job["ws"].as_str().ok_or("job missing ws")?;
    let workstreams: &[&str] = match domain {
        "E" => E_WORKSTREAMS,
        "F" => F_WORKSTREAMS,
        other => return Err(format!("unknown domain {other}")),
    };
    let ws: &'static str = workstreams
        .iter()
        .find(|candidate| **candidate == ws)
        .copied()
        .ok_or_else(|| format!("unknown workstream {domain}{ws}"))?;
    if !eligible(domain, ws) {
        return Err(format!("{domain}{ws} has no dispatchable subject"));
    }
    let subject = produce(domain, ws);
    if job["kind"] != subject.kind.as_str() {
        return Err(format!("job does not name {ws}'s subject: {job}"));
    }
    let result = json!({
        "domain": domain,
        "ws": ws,
        "kind": subject.kind,
        "units": subject.units,
        "quantity": subject.quantity,
        "digest": subject.digest,
    });
    let mut writer = stream;
    writeln!(writer, "{result}").map_err(|e| e.to_string())?;
    Ok(result)
}

// ---- D36 local telemetry consent/transport ------------------

/// Opt-in consent: defaults to not-asked/off, grant
/// enables, revoke stops. No consent, no send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryConsent {
    NotAsked,
    Granted,
    Revoked,
}

impl TelemetryConsent {
    pub fn can_send(&self) -> bool {
        matches!(self, TelemetryConsent::Granted)
    }
}

/// The telemetry payload: event name + aggregate counts
/// only. No subject payload, content or paths leave.
pub fn telemetry_event(subject: &EfSubject) -> Value {
    json!({
        "event": format!("ef.{}.{}", subject.domain.to_lowercase(), subject.kind),
        "ws": subject.ws,
        "units": subject.units,
        "quantity": subject.quantity,
    })
}

/// Send one consented event to a caller-supplied loopback
/// endpoint and return its ack. Refused without consent
/// or to any non-loopback address; there is no hosted
/// telemetry endpoint in this code path.
pub fn send_telemetry(
    addr: SocketAddr,
    consent: TelemetryConsent,
    subject: &EfSubject,
) -> Result<Value, String> {
    if !consent.can_send() {
        return Err("telemetry consent not granted".to_string());
    }
    validate_loopback(addr)?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|e| format!("telemetry connect: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    writeln!(stream, "{}", telemetry_event(subject)).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    serde_json::from_str(line.trim()).map_err(|e| e.to_string())
}

/// Receiver side of the D36 loopback transport: read one
/// event line and ack it.
pub fn serve_one_telemetry(listener: &TcpListener) -> Result<Value, String> {
    let (stream, peer) = listener.accept().map_err(|e| e.to_string())?;
    if !peer.ip().is_loopback() {
        return Err(format!("refusing non-loopback peer {peer}"));
    }
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let event: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    let ack = json!({ "ack": true, "event": event["event"], "ws": event["ws"] });
    let mut writer = stream;
    writeln!(writer, "{ack}").map_err(|e| e.to_string())?;
    Ok(event)
}

// ---- D42 DCC export-import round-trips ----------------------

/// Distinct (project, format) pair per counted workstream:
/// shipped example projects through the shipped interchange
/// exporter/importer. Formats are the shipped export
/// surface (glb/obj/usda) plus glTF JSON.
pub const D42_TABLE: &[(&str, &str, &str, &str)] = &[
    ("E", "E01", "projects/examples/scene-graph-showcase", "glb"),
    ("E", "E02", "projects/examples/sim-showcase", "glb"),
    ("E", "E03", "projects/examples/material-studio", "glb"),
    ("E", "E04", "projects/examples/animation-showcase", "glb"),
    ("E", "E05", "projects/examples/three-scene-story", "glb"),
    (
        "E",
        "E06",
        "projects/examples/render-quality-showcase",
        "glb",
    ),
    ("E", "E07", "projects/examples/rig-showcase", "glb"),
    ("E", "E08", "projects/examples/character-showcase", "glb"),
    ("E", "E09", "projects/examples/spinning-cube", "glb"),
    ("E", "E10", "projects/examples/web-showcase", "glb"),
    ("E", "E11", "projects/examples/scene-graph-showcase", "obj"),
    ("E", "E12", "projects/examples/sim-showcase", "obj"),
    ("E", "E13", "projects/examples/material-studio", "obj"),
    ("E", "E14", "projects/examples/animation-showcase", "obj"),
    ("E", "E15", "projects/examples/three-scene-story", "obj"),
    (
        "E",
        "E16",
        "projects/examples/render-quality-showcase",
        "obj",
    ),
    ("E", "E17", "projects/examples/rig-showcase", "obj"),
    ("E", "E18", "projects/examples/character-showcase", "obj"),
    ("E", "E19", "projects/examples/spinning-cube", "obj"),
    ("E", "E20", "projects/examples/web-showcase", "obj"),
    ("F", "F01", "projects/examples/scene-graph-showcase", "usda"),
    ("F", "F02", "projects/examples/sim-showcase", "usda"),
    ("F", "F03", "projects/examples/material-studio", "usda"),
    ("F", "F04", "projects/examples/animation-showcase", "usda"),
    ("F", "F05", "projects/examples/three-scene-story", "usda"),
    (
        "F",
        "F06",
        "projects/examples/render-quality-showcase",
        "usda",
    ),
    ("F", "F07", "projects/examples/rig-showcase", "usda"),
    ("F", "F08", "projects/examples/character-showcase", "usda"),
    ("F", "F09", "projects/examples/spinning-cube", "usda"),
    ("F", "F10", "projects/examples/web-showcase", "usda"),
    ("F", "F11", "projects/examples/fox-dialogue", "obj"),
    ("F", "F12", "projects/examples/character-walk", "obj"),
    ("F", "F13", "projects/examples/three-scene-story", "gltf"),
    ("F", "F14", "projects/examples/scene-graph-showcase", "gltf"),
    ("F", "F15", "projects/examples/sim-showcase", "gltf"),
    ("F", "F17", "projects/examples/material-studio", "gltf"),
    ("F", "F19", "projects/examples/animation-showcase", "gltf"),
    (
        "F",
        "F20",
        "projects/examples/render-quality-showcase",
        "gltf",
    ),
];

/// Export the shipped project's interchange scene in the
/// named format (subject digest bound into scene metadata)
/// and reimport it through the shipped parser; the report
/// carries the format-aware verification with named losses.
pub fn dcc_round_trip(subject: &EfSubject, project: &str, format: &str) -> Result<Value, String> {
    use rm_core::assets::{
        parse_scene_bytes, project_to_interchange, verify_round_trip_format, write_glb,
        write_gltf_json, write_obj, write_usda,
    };

    let dir = repo_root().join(project);
    let (model, _) = rm_core::Project::load(&dir).map_err(|e| format!("load {project}: {e:?}"))?;
    let mut scene = project_to_interchange(&model);
    scene
        .metadata
        .insert("rustmotion_subject_digest".into(), subject.digest.clone());
    scene
        .metadata
        .insert("rustmotion_workstream".into(), subject.ws.to_string());
    scene
        .metadata
        .insert("rustmotion_subject_kind".into(), subject.kind.clone());
    let bytes: Vec<u8> = match format {
        "glb" => write_glb(&scene).map_err(|e| e.to_string())?,
        "gltf" => write_gltf_json(&scene)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        "obj" => write_obj(&scene).0.into_bytes(),
        "usda" => write_usda(&scene).into_bytes(),
        other => return Err(format!("unsupported DCC format {other}")),
    };
    let back = parse_scene_bytes(&format!("scene.{format}"), &bytes)
        .map_err(|e| format!("reimport {format}: {e}"))?;
    let verification = verify_round_trip_format(&scene, &back, format);
    Ok(json!({
        "domain": subject.domain,
        "ws": subject.ws,
        "project": project,
        "format": format,
        "bytes": bytes.len(),
        "bytes_digest": sha256_hex(&bytes),
        "subject_digest": subject.digest,
        "stats": scene.stats(),
        "verification": verification,
    }))
}

// ---- D49 proof artifact -------------------------------------

fn proof_checksum(subject: &EfSubject) -> String {
    sha256_hex(
        format!(
            "rustmotion-ef-proof/1|{}|{}|{}|{}|{}|{}",
            subject.domain,
            subject.ws,
            subject.kind,
            subject.units,
            subject.quantity,
            subject.digest
        )
        .as_bytes(),
    )
}

/// Unsigned proof bundle binding the subject identity
/// under a checksum. Not signed, not archived from a
/// green run — tamper-evidence only.
pub fn proof_bundle(subject: &EfSubject) -> Value {
    json!({
        "bundle": "rustmotion-ef-proof/1",
        "domain": subject.domain,
        "ws": subject.ws,
        "kind": subject.kind,
        "units": subject.units,
        "quantity": subject.quantity,
        "digest": subject.digest,
        "signed": false,
        "checksum": proof_checksum(subject),
    })
}

pub fn verify_proof_bundle(bundle: &Value) -> bool {
    if bundle["bundle"] != "rustmotion-ef-proof/1" || bundle["signed"] != false {
        return false;
    }
    let (Some(domain), Some(ws), Some(kind), Some(units), Some(quantity), Some(digest)) = (
        bundle["domain"].as_str(),
        bundle["ws"].as_str(),
        bundle["kind"].as_str(),
        bundle["units"].as_u64(),
        bundle["quantity"].as_f64(),
        bundle["digest"].as_str(),
    ) else {
        return false;
    };
    let checksum = sha256_hex(
        format!("rustmotion-ef-proof/1|{domain}|{ws}|{kind}|{units}|{quantity}|{digest}")
            .as_bytes(),
    );
    bundle["checksum"] == checksum.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn read_repo(rel: &str) -> String {
        std::fs::read_to_string(repo_root().join(rel))
            .unwrap_or_else(|e| panic!("read shipped file {rel}: {e}"))
    }

    fn eligible_subjects() -> Vec<EfSubject> {
        let mut subjects: Vec<EfSubject> =
            E_WORKSTREAMS.iter().map(|ws| produce("E", ws)).collect();
        subjects.extend(
            F_WORKSTREAMS
                .iter()
                .filter(|ws| eligible("F", ws))
                .map(|ws| produce("F", ws)),
        );
        subjects
    }

    #[test]
    fn partition_is_exact_and_prior_dims_absent() {
        let scope = scope_cells();
        let counted_list = counted_cells();
        let zeroed = zeroed_cells();
        assert_eq!(scope.len(), 348, "scope cells");
        assert_eq!(counted_list.len(), 222, "counted claim");
        assert_eq!(zeroed.len(), 126, "zeroed remainder");
        let all: BTreeSet<u32> = counted_list.iter().chain(&zeroed).copied().collect();
        assert_eq!(all.len(), 348, "disjoint and exhaustive");
        assert!(all.iter().all(|id| (6001..=8000).contains(id)));
        // Prior-counted dimensions never enter this scope.
        for (_, _, dim, _) in &scope {
            assert!(
                ![3, 10, 24, 26, 30].contains(dim),
                "D{dim} prior-counted, must not be recounted"
            );
        }
        // F16/F18 zero in every scope dimension.
        for ws in ["F16", "F18"] {
            for (_, scope_ws, dim, _) in &scope {
                if scope_ws == ws {
                    assert!(!counted("F", ws, *dim), "{ws} D{dim} must stay zero");
                }
            }
        }
    }

    #[test]
    fn subjects_are_distinct_real_state() {
        let subjects = eligible_subjects();
        assert_eq!(subjects.len(), 38);
        for domain in ["E", "F"] {
            let mut kinds = BTreeSet::new();
            let mut digests = BTreeSet::new();
            for subject in subjects.iter().filter(|s| s.domain == domain) {
                assert!(kinds.insert(subject.kind.clone()), "{domain} kind reused");
                assert!(
                    digests.insert(subject.digest.clone()),
                    "{domain} digest reused"
                );
                assert!(subject.units > 0, "{} units", subject.ws);
                assert!(
                    subject.quantity.is_finite() && subject.quantity > 0.0,
                    "{} quantity",
                    subject.ws
                );
                assert!(digest_ok(&subject.digest), "{} digest", subject.ws);
            }
        }
    }

    #[test]
    fn d02_catalog_schemas_are_real_types_from_subjects() {
        // E04 TimelineView
        let subject = produce("E", "E04");
        let view = TimelineView::from_subject(&subject).expect("TimelineView");
        assert_eq!(view.dialogue_clips, 4);
        let round: TimelineView =
            serde_json::from_value(serde_json::to_value(&view).unwrap()).unwrap();
        assert_eq!(round, view);
        let mut bad = view.clone();
        bad.dialogue_clips = 0;
        assert!(bad.validate().is_err());
        // E05 CurveChannel
        let channel = CurveChannel::from_subject(&produce("E", "E05")).expect("CurveChannel");
        assert!(channel.dirty && channel.undo_depth >= 1);
        let mut bad = channel.clone();
        bad.undo_depth = 0;
        assert!(bad.validate().is_err());
        // E07 RigModel
        let rig = RigModel::from_subject(&produce("E", "E07")).expect("RigModel");
        assert_eq!(rig.bones, 24);
        assert!(rig.healthy);
        // E11 CommandRegistry
        let registry =
            CommandRegistry::from_subject(&produce("E", "E11")).expect("CommandRegistry");
        assert_eq!(registry.top_command, "project_open");
        assert!(registry.registry_commands > 50);
        // E14 DockTree
        let tree = DockTree::from_subject(&produce("E", "E14")).expect("DockTree");
        assert!(tree.hidden_panels.iter().any(|panel| panel == "console"));
        // E15 A11yAudit
        let audit = A11yAudit::from_subject(&produce("E", "E15")).expect("A11yAudit");
        assert!(audit.ok && audit.problems == 0);
        // F03 FallbackReport
        let report = FallbackReport::from_subject(&produce("F", "F03")).expect("FallbackReport");
        assert_eq!(report.tier, "webgl2");
        assert!(report.fallback_chain_len >= 1);
        // F04 ApiInventory
        let inventory = ApiInventory::from_subject(&produce("F", "F04")).expect("ApiInventory");
        assert!(inventory.entries > 0);
        // F06 WebEditorSession
        let session =
            WebEditorSession::from_subject(&produce("F", "F06")).expect("WebEditorSession");
        assert!(session.parameters > 0);
        // F15 InteractionEvent
        let event = InteractionEvent::from_subject(&produce("F", "F15")).expect("InteractionEvent");
        assert_ne!(event.hash_before, event.hash_after);
        let mut bad = event.clone();
        bad.hash_after = bad.hash_before.clone();
        assert!(bad.validate().is_err());
        // F20 DeploymentManifest
        let manifest =
            DeploymentManifest::from_subject(&produce("F", "F20")).expect("DeploymentManifest");
        assert_eq!(manifest.sections, 3);
        // F16 XrSessionDecision stays zero (XR hardware).
        assert!(!counted("F", "F16", 2));
        for (domain, ws) in [
            ("E", "E04"),
            ("E", "E05"),
            ("E", "E07"),
            ("E", "E11"),
            ("E", "E14"),
            ("E", "E15"),
            ("F", "F03"),
            ("F", "F04"),
            ("F", "F06"),
            ("F", "F15"),
            ("F", "F20"),
        ] {
            assert!(counted(domain, ws, 2), "{ws} D02 counted");
        }
    }

    #[test]
    fn d12_measured_software_samples_per_workstream() {
        let mut workloads = BTreeSet::new();
        for (domain, workstreams) in [("E", E_WORKSTREAMS), ("F", F_WORKSTREAMS)] {
            for ws in workstreams {
                if !eligible(domain, ws) {
                    assert!(!counted(domain, ws, 12), "{ws} D12 hardware stays zero");
                    continue;
                }
                assert!(counted(domain, ws, 12), "{ws} D12 counted");
                let sample = measure_subject(domain, ws, 5);
                assert_eq!(sample.provenance, "software-ci");
                assert_eq!(sample.samples_ms.len(), 5);
                assert!(
                    sample
                        .samples_ms
                        .iter()
                        .all(|ms| ms.is_finite() && *ms > 0.0),
                    "{ws} measured samples: {:?}",
                    sample.samples_ms
                );
                assert!(sample.median_ms > 0.0 && sample.median_ms <= sample.p95_ms);
                assert!(
                    sample.p95_ms <= sample.ceiling_ms,
                    "{ws} p95 {}ms over software ceiling",
                    sample.p95_ms
                );
                assert!(
                    workloads.insert(format!("{domain}/{}", sample.workload)),
                    "{ws} workload reused"
                );
            }
        }
        assert_eq!(workloads.len(), 38);
    }

    #[test]
    fn d22_e_integration_reexecution_reproduces_digest() {
        for ws in E_WORKSTREAMS {
            assert!(counted("E", ws, 22), "{ws} D22 counted");
            let first = produce("E", ws);
            let again = produce("E", ws);
            assert_eq!(again.digest, first.digest, "{ws} D22 digest");
            assert_eq!(again.units, first.units, "{ws} D22 units");
            assert_eq!(again.kind, first.kind, "{ws} D22 kind");
        }
        // F D22 counted in Wave 4; F16/F18 stay zero here.
        assert!(!counted("F", "F16", 22) && !counted("F", "F18", 22));
    }

    #[test]
    fn d28_only_e14_layout_presets_are_shipped_and_mounted() {
        assert!(counted("E", "E14", 28));
        let workflows = read_repo("editor/src/workflows.ts");
        for needle in [
            "PRESET_LAYOUTS",
            "LAYOUT_PRESETS",
            "\"Edit\"",
            "\"Animate\"",
            "\"Review\"",
            "\"Render\"",
            "applyLayoutPreset",
        ] {
            assert!(
                workflows.contains(needle),
                "shipped layout presets: {needle}"
            );
        }
        let app = read_repo("editor/src/App.tsx");
        assert!(app.contains("applyLayoutPreset"), "presets mounted in App");
        let tests = read_repo("editor/src/workflows.test.ts");
        assert!(
            tests.contains("applyLayoutPreset"),
            "presets executed in editor tests"
        );
        // Every other remaining D28 cell stays zero: no
        // shipped preset/template content tied to it.
        for (domain, ws, dim, _) in scope_cells() {
            if dim == 28 && !(domain == "E" && ws == "E14") {
                assert!(!counted(domain, &ws, 28), "{ws} D28 stays zero");
            }
        }
    }

    #[test]
    fn d32_loopback_worker_dispatch_per_workstream() {
        // Non-loopback and port-0 targets refused up front.
        let remote: SocketAddr = "192.0.2.1:9".parse().unwrap();
        assert!(dispatch_worker_job(remote, "E", "E01", "viewport_state").is_err());
        let zero: SocketAddr = "127.0.0.1:0".parse().unwrap();
        assert!(validate_loopback(zero).is_err());
        assert!(dispatch_worker_job(remote, "F", "F16", "xr").is_err());
        for subject in eligible_subjects() {
            assert!(
                counted(subject.domain, subject.ws, 32),
                "{} D32",
                subject.ws
            );
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local addr");
            let worker = std::thread::spawn(move || serve_one_worker_job(&listener));
            let manifest = dispatch_worker_job(addr, subject.domain, subject.ws, &subject.kind)
                .unwrap_or_else(|e| panic!("{} D32 dispatch: {e}", subject.ws));
            let served = worker
                .join()
                .expect("worker thread")
                .unwrap_or_else(|e| panic!("{} D32 worker: {e}", subject.ws));
            assert_eq!(manifest, served, "{} D32 manifest", subject.ws);
            assert_eq!(
                manifest["digest"], subject.digest,
                "{} D32 digest",
                subject.ws
            );
            assert_eq!(manifest["units"], subject.units, "{} D32 units", subject.ws);
        }
    }

    #[test]
    fn d36_local_telemetry_consent_and_loopback_transport() {
        let remote: SocketAddr = "192.0.2.1:9".parse().unwrap();
        for subject in eligible_subjects() {
            assert!(
                counted(subject.domain, subject.ws, 36),
                "{} D36",
                subject.ws
            );
            // No consent, no send; revoked, no send;
            // non-loopback refused even when granted.
            assert!(send_telemetry(remote, TelemetryConsent::NotAsked, &subject).is_err());
            assert!(send_telemetry(remote, TelemetryConsent::Revoked, &subject).is_err());
            assert!(send_telemetry(remote, TelemetryConsent::Granted, &subject).is_err());
            // Aggregate-only payload: no payload/content/paths.
            let event = telemetry_event(&subject);
            assert_eq!(event["units"], subject.units);
            assert!(event.get("payload").is_none());
            assert!(event.get("digest").is_none());
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local addr");
            let receiver = std::thread::spawn(move || serve_one_telemetry(&listener));
            let ack = send_telemetry(addr, TelemetryConsent::Granted, &subject)
                .unwrap_or_else(|e| panic!("{} D36 send: {e}", subject.ws));
            let received = receiver
                .join()
                .expect("receiver thread")
                .unwrap_or_else(|e| panic!("{} D36 receiver: {e}", subject.ws));
            assert_eq!(ack["ack"], true, "{} D36 ack", subject.ws);
            assert_eq!(received, event, "{} D36 event", subject.ws);
        }
    }

    #[test]
    fn d42_dcc_round_trips_per_workstream() {
        assert_eq!(D42_TABLE.len(), 38);
        let mut combos = BTreeSet::new();
        let mut byte_digests = BTreeSet::new();
        for (domain, ws, project, format) in D42_TABLE {
            assert!(counted(domain, ws, 42), "{ws} D42 counted");
            assert!(combos.insert((*project, *format)), "{ws} D42 combo reused");
            let subject = produce(domain, ws);
            let report = dcc_round_trip(&subject, project, format)
                .unwrap_or_else(|e| panic!("{ws} D42 {project} {format}: {e}"));
            assert_eq!(
                report["verification"]["verified"], true,
                "{ws} D42 {project} {format} round-trip: {}",
                report["verification"]
            );
            assert!(
                report["stats"]["meshes"].as_u64().unwrap_or(0) > 0,
                "{ws} D42 scene has meshes"
            );
            assert!(report["bytes"].as_u64().unwrap_or(0) > 0, "{ws} D42 bytes");
            assert_eq!(report["subject_digest"], subject.digest, "{ws} D42 binding");
            byte_digests.insert(report["bytes_digest"].as_str().unwrap().to_string());
        }
        assert!(
            byte_digests.len() >= 35,
            "exported bytes mostly distinct: {}",
            byte_digests.len()
        );
    }

    #[test]
    fn d49_proof_bundles_verify_and_tampering_fails() {
        for subject in eligible_subjects() {
            assert!(
                counted(subject.domain, subject.ws, 49),
                "{} D49",
                subject.ws
            );
            let bundle = proof_bundle(&subject);
            assert_eq!(
                bundle["signed"], false,
                "{} D49 unsigned, stated",
                subject.ws
            );
            assert!(verify_proof_bundle(&bundle), "{} D49 verify", subject.ws);
            let mut tampered = bundle.clone();
            tampered["units"] = json!(subject.units + 1);
            assert!(!verify_proof_bundle(&tampered), "{} D49 tamper", subject.ws);
            let mut forged = bundle.clone();
            forged["digest"] = json!("00".repeat(32));
            assert!(!verify_proof_bundle(&forged), "{} D49 forgery", subject.ws);
        }
    }

    #[test]
    fn zeroed_dims_stay_zero_with_evidence() {
        // D25: the shared CI jobs are not per-workstream
        // gates (F Wave 4 precedent; F19/F20 counted there).
        let ci = read_repo(".github/workflows/ci.yml");
        assert!(ci.contains("web-wasm:"), "shared web job exists");
        for (domain, ws, dim, _) in scope_cells() {
            if dim == 25 {
                assert!(!counted(domain, &ws, 25), "{ws} D25 stays zero");
            }
        }
        // D30 supporting shape only, prior-counted: the CI
        // job drives headless Chrome over the exported
        // bundle; no D30 cell is claimed in this wave.
        assert!(ci.contains("scripts/web-proof.mjs"), "D30 Chrome proof job");
        assert!(
            ci.contains("headless Chrome proof"),
            "D30 Chrome proof label"
        );
        // D41: subtitle-lint is the only runnable plugin;
        // examples/plugins are manifest-only.
        let plugin = read_repo("plugins/subtitle-lint/plugin.json");
        assert!(plugin.contains("subtitle-lint"), "shipped runnable plugin");
        for example in [
            "agent-tool",
            "asset-importer",
            "panel-declarative",
            "render-pass",
            "template-pack",
        ] {
            let manifest = read_repo(&format!("examples/plugins/{example}/plugin.json"));
            assert!(!manifest.is_empty(), "{example} manifest-only example");
        }
        for (domain, ws, dim, _) in scope_cells() {
            if dim == 41 {
                assert!(!counted(domain, &ws, 41), "{ws} D41 stays zero");
            }
        }
        // F D46 shipped in final product wave (Wave 8 wiring):
        // state() alias carries a deprecation warning in the
        // JS package and d.ts. This wave's counted partition
        // is historical and unchanged.
        let js = read_repo("web/src/rustmotion.js");
        let dts = read_repo("web/src/rustmotion.d.ts");
        assert!(js.contains("Alias of getState()"), "state alias ships");
        for (name, text) in [("rustmotion.js", &js), ("d.ts", &dts)] {
            assert!(
                text.to_lowercase().contains("deprecat"),
                "{name} ships the state() deprecation (F D46 wired)"
            );
        }
        // F D45 leftovers: XR/streaming APIs are not shipped
        // JS surface; convertThreeScene needs the wasm core
        // and has no executed JS pin in this Rust leg.
        assert!(!js.contains("enterXr"), "enterXr unshipped");
        assert!(!js.contains("streamPreview"), "streamPreview unshipped");
        for (domain, ws, dim, _) in scope_cells() {
            if dim == 45 || dim == 46 {
                assert!(!counted(domain, &ws, dim), "{ws} D{dim} stays zero");
            }
        }
    }
}
