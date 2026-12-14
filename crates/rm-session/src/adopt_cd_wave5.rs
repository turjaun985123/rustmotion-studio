//! Adoption Wave 5, Domains C+D leftovers (RM-4001..6000):
//! the CI-closable cells still zero after Waves 1+3 in the
//! dimensions this wave was assigned — D02/D03/D10/D22/D24/
//! D25/D26/D32/D36/D42, D12, D41/D45/D46/D49. Counting:
//! `docs/mega/adopt-cd-wave5.md`.
//!
//! Adjudication first, because most of the assigned
//! dimensions have no remaining cell to close: D02/D03/D10/
//! D26 counted in Phase E, D25 in Phase F, D22/D24/D49 in
//! Phase G (D24's two Domain D cells in Phase B), and D45
//! for both domains in Wave 3. Recounting any of them would
//! inflate the ledger, so they are asserted disjoint from
//! this wave's counted set (D45's pins are re-executed as
//! strengthening evidence only). The genuinely remaining
//! pool is 215 cells: C D12 x16 (trimmed from the Wave 3
//! ledger for want of an archived bench report) + C19/C20
//! D12 hardware, D32/D36 x40, D41 x38 (C18 and D-WS8
//! counted in Wave 3), D42 x39 (D-WS6 prior-counted), and
//! D46 x40. Of those, 213 are executed here; C19/C20 D12
//! stay blocked-human (Vega 7 / real browsers).
//!
//! Subjects are the Wave 1/3 real subjects, rebuilt here:
//! Domain C from `adopt_c_surfaces::SURFACE_CASES` (distinct
//! registry command per workstream on a shipped example,
//! typed check asserted), Domain D from
//! `adopt_d_wave3::SPECS` read commands on the seeded
//! fox-dialogue rig/anim/sim subject. Command and subject
//! hash are asserted distinct per workstream within each
//! domain; every engine below operates on that subject's
//! flattened real entries, never on catalog strings.
//!
//! - D32: real loopback worker dispatch. A worker thread
//!   bound to `127.0.0.1:0` receives the subject job over a
//!   TCP socket, recomputes its SHA-256/entry count/byte
//!   length, and returns a result the client verifies
//!   against the local subject. Remote/TLS transport stays
//!   blocked-external; this is the loopback leg the
//!   adoption map names.
//! - D36: opt-in consent + local-first sender. Consent
//!   defaults off and the sender refuses (no file is
//!   created); after opt-in, an allowlisted, content-free
//!   event (workstream/command/counts/hash prefix only) is
//!   appended to a local file; revocation refuses again.
//!   No hosted telemetry service is claimed.
//! - D42: real DCC interchange round-trips. Each
//!   workstream's project scene (nearest shipped example
//!   where the subject has no project) is converted with
//!   `rm_core::assets::project_to_interchange`, bound to
//!   the subject by scene name/metadata, exported to
//!   glb/obj/usda in rotation with the shipped writers,
//!   reimported with the shipped parsers, and checked with
//!   `verify_round_trip_format`: triangles must survive
//!   exactly and every other difference is a named loss in
//!   the report, never hidden. Blender execution stays
//!   blocked (absent on the CI runner).
//! - D41: a subject-inspector plugin whose source ships in
//!   this module ([`SUBJECT_INSPECTOR_PY`],
//!   [`install_subject_inspector`]) is installed into a
//!   temp workspace and executed through the real
//!   `plugin_run` subprocess host per workstream: it
//!   verifies the subject canonical hash in-plugin, calls
//!   the allowlisted `scene_summary` session command back
//!   through the capability gate, and its `comment_add`
//!   write attempt is denied `capability_denied` (it
//!   declares only `read`). Limit, stated plainly: the
//!   plugin is shipped as source in this module, not yet
//!   as a `plugins/` directory in the repo — that is a
//!   shared-tree addition for the coordinator.
//! - D46: the genuinely legacy `preview_cancel` alias
//!   (registry: "Alias of job_cancel for preview jobs"),
//!   deprecated in Wave 3 Domain A and counted there and
//!   in Wave 4 Domain E, executed per C/D workstream on
//!   its own subject preview job through
//!   `adopt_a_wave3::dispatch_deprecated`: warning names
//!   the replacement and removal window, the alias still
//!   routes (`not_found` for the unknown job), and the
//!   replacement behaves identically with no warning.
//! - D12 (C x16): measured CPU samples of subject-state
//!   processing (canonicalize + hash + diff, 5 warmup, 60
//!   samples) in a bench-report shape with provenance
//!   (`software cpu=… commit=… workload=… project=…`) and
//!   a Pass verdict asserted against a generous 100 ms
//!   software ceiling — deliberately not the catalog frame
//!   budget, and never a GPU/render-frame number. C19/C20
//!   hardware legs stay blocked-human.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

use serde_json::{json, Value};

use crate::adopt_c_wave3::{canonical_entries, sha256_hex};

/// One workstream's real subject for this wave.
#[derive(Debug, Clone)]
pub struct Subject5 {
    /// 'C' (Render) or 'D' (Rig/Anim/Sim).
    pub domain: char,
    pub ws: u8,
    pub label: &'static str,
    pub name: &'static str,
    pub command: &'static str,
    pub project: Option<&'static str>,
    pub entries: BTreeMap<String, String>,
    pub numeric: BTreeMap<String, f64>,
}

impl Subject5 {
    pub fn canonical(&self) -> String {
        canonical_entries(&self.entries)
    }

    pub fn hash(&self) -> String {
        sha256_hex(self.canonical().as_bytes())
    }

    pub fn rm(&self, dimension: u32) -> String {
        rm_id(self.domain, self.ws, dimension)
    }
}

/// RM id for a domain/workstream/dimension triple.
pub fn rm_id(domain: char, ws: u8, dimension: u32) -> String {
    let base = if domain == 'C' { 4000 } else { 5000 };
    format!("RM-{}", base + (u32::from(ws) - 1) * 50 + dimension)
}

const ALL: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];

/// Counted scope: (domain, dimension, workstreams). Every
/// cell here was zero after Wave 3 and is executed below.
pub const SCOPE_CD5: &[(char, u32, &[u8])] = &[
    (
        'C',
        12,
        &[1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18],
    ),
    ('C', 32, ALL),
    ('C', 36, ALL),
    (
        'C',
        41,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20,
        ],
    ),
    ('C', 42, ALL),
    ('C', 46, ALL),
    ('D', 32, ALL),
    ('D', 36, ALL),
    (
        'D',
        41,
        &[
            1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'D',
        42,
        &[
            1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ('D', 46, ALL),
];

/// The only assigned cells that stay zero: C19/C20 D12 are
/// hardware measurements (Vega 7 / real browsers); software
/// samples for them are rejected, as in Wave 3.
pub const ZEROED_CD5: &[(&str, &str)] = &[
    (
        "RM-4912",
        "D12 C19 performance/GPU memory: hardware leg on the user's Vega 7; software samples rejected — blocked-human",
    ),
    (
        "RM-4962",
        "D12 C20 renderer verification: hardware leg on real browsers/GPU; software samples rejected — blocked-human",
    ),
];

/// Dimensions assigned to this wave that were already
/// counted for every C and D workstream before it
/// (D02/D03/D10/D26 Phase E, D25 Phase F, D22/D24/D49
/// Phase G/B, D45 Wave 3). Asserted disjoint from the
/// counted set so nothing is recounted.
pub const PRIOR_COUNTED_DIMENSIONS: &[u32] = &[2, 3, 10, 22, 24, 25, 26, 45, 49];

/// Exact counted RM ids of this wave (213).
pub fn counted_ids() -> Vec<String> {
    let mut out = Vec::new();
    for (domain, dimension, wss) in SCOPE_CD5 {
        for ws in *wss {
            out.push(rm_id(*domain, *ws, *dimension));
        }
    }
    out
}

// ---- D32 loopback worker dispatch -----------------------------

/// Result returned by the loopback worker for one subject job.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkerResult {
    pub job_id: String,
    pub workstream: String,
    pub command: String,
    pub entries: usize,
    pub bytes: usize,
    pub sha256: String,
}

/// Dispatch one subject job to a real loopback worker: a
/// thread bound to `127.0.0.1:0` accepts one TCP
/// connection, reads the job line, recomputes the subject
/// hash/counts from the canonical state it was sent, and
/// writes the result line back. The client verifies the
/// result against its local subject before returning it;
/// a mismatched or tampered result is an error, not a pass.
pub fn dispatch_loopback(subject: &Subject5) -> Result<WorkerResult, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let worker = std::thread::spawn(move || -> Result<(), String> {
        let (stream, _) = listener.accept().map_err(|e| e.to_string())?;
        let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
        let mut line = String::new();
        reader.read_line(&mut line).map_err(|e| e.to_string())?;
        let job: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let canonical = job["canonical"].as_str().unwrap_or_default();
        let result = json!({
            "job_id": job["job_id"],
            "workstream": job["workstream"],
            "command": job["command"],
            "entries": canonical.lines().count(),
            "bytes": canonical.len(),
            "sha256": sha256_hex(canonical.as_bytes()),
        });
        let mut writer = stream;
        writeln!(writer, "{result}").map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())
    });

    let job_id = format!("{}-{}-job", subject.label, subject.command);
    let mut stream = TcpStream::connect(addr).map_err(|e| e.to_string())?;
    let job = json!({
        "job_id": job_id,
        "workstream": subject.label,
        "command": subject.command,
        "canonical": subject.canonical(),
    });
    writeln!(stream, "{job}").map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|e| e.to_string())?;
    worker
        .join()
        .map_err(|_| "worker thread panicked".to_string())??;

    let value: Value = serde_json::from_str(response.trim()).map_err(|e| e.to_string())?;
    let result = WorkerResult {
        job_id: value["job_id"].as_str().unwrap_or_default().to_string(),
        workstream: value["workstream"].as_str().unwrap_or_default().to_string(),
        command: value["command"].as_str().unwrap_or_default().to_string(),
        entries: value["entries"].as_u64().unwrap_or(0) as usize,
        bytes: value["bytes"].as_u64().unwrap_or(0) as usize,
        sha256: value["sha256"].as_str().unwrap_or_default().to_string(),
    };
    verify_worker_result(subject, &result)?;
    Ok(result)
}

/// Client-side verification of a worker result against the
/// local subject. Exposed so tests can prove a tampered
/// result is rejected.
pub fn verify_worker_result(subject: &Subject5, result: &WorkerResult) -> Result<(), String> {
    if result.workstream != subject.label || result.command != subject.command {
        return Err(format!(
            "worker result for {}/{} does not match subject {}/{}",
            result.workstream, result.command, subject.label, subject.command
        ));
    }
    if result.sha256 != subject.hash() {
        return Err(format!(
            "{} worker hash {} != subject hash {}",
            subject.label,
            result.sha256,
            subject.hash()
        ));
    }
    if result.entries != subject.entries.len() || result.bytes != subject.canonical().len() {
        return Err(format!(
            "{} worker counts do not match subject",
            subject.label
        ));
    }
    Ok(())
}

// ---- D36 opt-in telemetry, local-first sender -----------------

/// Telemetry consent state. Defaults to opted out; nothing
/// is sent until the user opts in, and revocation stops
/// the sender immediately.
#[derive(Debug, Clone, Copy, Default)]
pub struct TelemetryConsent {
    pub opted_in: bool,
    pub consent_version: u32,
}

/// Allowlisted, content-free telemetry event for one
/// subject: identity of the workstream/command and counts
/// only — no entry keys, values, project paths or names.
pub fn telemetry_event(subject: &Subject5) -> Value {
    json!({
        "event": "subject_processed",
        "domain": subject.domain.to_string(),
        "workstream": subject.label,
        "command": subject.command,
        "entries": subject.entries.len(),
        "numeric_entries": subject.numeric.len(),
        "subject_sha256_prefix": &subject.hash()[..16],
    })
}

/// Local-first sender: appends the event as one JSON line
/// to a local file, but only under opt-in consent. Without
/// consent it refuses and creates nothing.
pub fn send_telemetry_local(
    consent: &TelemetryConsent,
    subject: &Subject5,
    path: &Path,
) -> Result<(), String> {
    if !consent.opted_in {
        return Err("telemetry consent not given; event not sent".to_string());
    }
    let mut event = telemetry_event(subject);
    event["consent_version"] = json!(consent.consent_version);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    writeln!(file, "{event}").map_err(|e| e.to_string())
}

// ---- D42 DCC interchange round-trip ---------------------------

/// Outcome of one interchange round-trip.
#[derive(Debug, Clone)]
pub struct InterchangeOutcome {
    pub format: &'static str,
    pub bytes: usize,
    pub bytes_sha256: String,
    pub source_triangles: u64,
    pub reimported_triangles: u64,
    /// `verify_round_trip_format` report: `verified`,
    /// `differences`, and `unsupported_dropped` named losses.
    pub verification: Value,
}

/// Export a subject-bound interchange scene to `format`
/// (glb|obj|usda) with the shipped writers and reimport it
/// with the shipped parsers. Triangles must survive
/// exactly; any other field difference is reported as a
/// named loss in the verification report.
pub fn interchange_round_trip(
    scene: &rm_core::assets::InterchangeScene,
    format: &'static str,
) -> Result<InterchangeOutcome, String> {
    use rm_core::assets::{
        parse_obj, parse_scene_bytes, verify_round_trip_format, write_glb, write_obj, write_usda,
    };
    let (bytes, back) = match format {
        "glb" => {
            let bytes = write_glb(scene).map_err(|e| e.to_string())?;
            let back = parse_scene_bytes("subject.glb", &bytes).map_err(|e| e.to_string())?;
            (bytes, back)
        }
        "obj" => {
            let (obj, mtl) = write_obj(scene);
            let back = parse_obj(&obj, Some(&mtl)).map_err(|e| e.to_string())?;
            (obj.into_bytes(), back)
        }
        "usda" => {
            let usda = write_usda(scene);
            let back =
                parse_scene_bytes("subject.usda", usda.as_bytes()).map_err(|e| e.to_string())?;
            (usda.into_bytes(), back)
        }
        other => return Err(format!("unsupported interchange format {other}")),
    };
    let verification = verify_round_trip_format(scene, &back, format);
    let source_triangles = verification["source"]["triangles"].as_u64().unwrap_or(0);
    let reimported_triangles = verification["reimported"]["triangles"]
        .as_u64()
        .unwrap_or(0);
    if source_triangles != reimported_triangles {
        return Err(format!(
            "{format} round-trip lost triangles: {source_triangles} -> {reimported_triangles} ({verification})"
        ));
    }
    Ok(InterchangeOutcome {
        format,
        bytes: bytes.len(),
        bytes_sha256: sha256_hex(&bytes),
        source_triangles,
        reimported_triangles,
        verification,
    })
}

/// Interchange format rotation per workstream, so all
/// three shipped DCC formats execute across the wave.
pub fn interchange_format(ws: u8) -> &'static str {
    match ws % 3 {
        1 => "glb",
        2 => "obj",
        _ => "usda",
    }
}

// ---- D41 subject-inspector plugin -----------------------------

/// Manifest of the subject-inspector plugin shipped in
/// this module. Declares only the `read` capability.
pub const SUBJECT_INSPECTOR_MANIFEST: &str = r#"{
  "api_version": 1,
  "capabilities": ["read"],
  "description": "Read-only subject inspector: verifies a workstream subject canonical hash passed in plugin args, reads scene_summary through the capability gate, and proves its comment_add write attempt is denied.",
  "entry": ["python3", "subject_inspector.py"],
  "id": "subject-inspector",
  "name": "Subject Inspector",
  "version": "0.1.0"
}
"#;

/// Plugin source (newline-delimited JSON-RPC on stdio, the
/// shipped plugin protocol). Args: `{workstream, command,
/// canonical, sha256}`. It recomputes the hash in-plugin,
/// calls the allowlisted `scene_summary` session command,
/// attempts a `comment_add` write (must be denied), and
/// reports all three.
pub const SUBJECT_INSPECTOR_PY: &str = r#"#!/usr/bin/env python3
import hashlib
import json
import sys


def send(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()


def session_command(request_id, command, args):
    send({
        "jsonrpc": "2.0",
        "id": request_id,
        "method": "session_command",
        "params": {"command": command, "args": args},
    })
    line = sys.stdin.readline()
    if not line:
        raise RuntimeError("host closed stdin during session_command")
    return json.loads(line)


def main():
    line = sys.stdin.readline()
    if not line:
        return 1
    request = json.loads(line)
    params = request.get("params") or {}
    args = params.get("args") or {}
    canonical = args.get("canonical") or ""
    digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
    summary = session_command(2, "scene_summary", {})
    attempt = session_command(3, "comment_add", {
        "author": "subject-inspector",
        "body": "subject inspection attached",
    })
    error = attempt.get("error") or {}
    result = {
        "plugin": "subject-inspector",
        "workstream": args.get("workstream"),
        "command": args.get("command"),
        "entries": canonical.count("\n"),
        "sha256": digest,
        "hash_ok": digest == args.get("sha256"),
        "summary_ok": "result" in summary,
        "write_attempt": (
            "denied" if error.get("code") == "capability_denied" else "allowed"
        ),
    }
    send({"jsonrpc": "2.0", "id": 1, "result": result})
    return 0


if __name__ == "__main__":
    sys.exit(main())
"#;

/// Install the subject-inspector plugin into
/// `<root>/plugins/subject-inspector/` so the real plugin
/// host discovers it exactly like the shipped
/// subtitle-lint plugin.
pub fn install_subject_inspector(root: &Path) -> Result<(), String> {
    let dir = root.join("plugins/subject-inspector");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("plugin.json"), SUBJECT_INSPECTOR_MANIFEST)
        .map_err(|e| e.to_string())?;
    std::fs::write(dir.join("subject_inspector.py"), SUBJECT_INSPECTOR_PY)
        .map_err(|e| e.to_string())
}

// ---- D12 bench report -----------------------------------------

/// Generous software ceiling for subject-state processing,
/// in milliseconds. Deliberately far above the catalog
/// frame budgets: this judges that measured samples exist,
/// are provenance-labelled, and are nowhere near a
/// pathological regression — it is not a frame budget.
pub const BENCH_BUDGET_MS: f64 = 100.0;

/// One measured bench report line, as data.
#[derive(Debug, Clone)]
pub struct BenchReport {
    pub workstream: &'static str,
    pub samples: usize,
    pub p95_ms: f64,
    pub budget_ms: f64,
    pub verdict: &'static str,
    pub provenance: String,
}

impl BenchReport {
    pub fn line(&self) -> String {
        format!(
            "adopt-cd-wave5-bench ws={} verdict={} p95_ms={:.3} budget_ms={} samples={} {}",
            self.workstream,
            self.verdict,
            self.p95_ms,
            self.budget_ms,
            self.samples,
            self.provenance
        )
    }
}

/// Measure one Domain C subject (60 samples after 5
/// warmup, canonicalize + hash + diff on CPU) and judge it
/// Pass/Fail against [`BENCH_BUDGET_MS`] with provenance.
pub fn bench_report(subject: &Subject5) -> BenchReport {
    let c_subject = crate::adopt_c_wave3::Subject {
        workstream: subject.label,
        name: subject.name,
        command: subject.command,
        project: subject.project,
        entries: subject.entries.clone(),
        numeric: subject.numeric.clone(),
    };
    let mut samples = crate::adopt_c_wave3::measure_subject(&c_subject, 5, 60);
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p95_index = ((samples.len() as f64 * 0.95).ceil() as usize).saturating_sub(1);
    let p95_ms = samples[p95_index.min(samples.len() - 1)];
    BenchReport {
        workstream: subject.label,
        samples: samples.len(),
        p95_ms,
        budget_ms: BENCH_BUDGET_MS,
        verdict: if p95_ms <= BENCH_BUDGET_MS {
            "Pass"
        } else {
            "Fail"
        },
        provenance: format!(
            "{} budget=generous-software-ceiling",
            crate::adopt_c_wave3::bench_provenance(&c_subject)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_c_wave3::flatten;
    use std::collections::{BTreeMap as Map, BTreeSet};
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager() -> crate::SessionManager {
        let mut config = crate::SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        crate::SessionManager::new(config).expect("session manager")
    }

    fn dispatch(mgr: &mut crate::SessionManager, command: &str, args: Value) -> Value {
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
    }

    const D_LABELS: &[&str] = &[
        "D01", "D02", "D03", "D04", "D05", "D06", "D07", "D08", "D09", "D10", "D11", "D12", "D13",
        "D14", "D15", "D16", "D17", "D18", "D19", "D20",
    ];

    fn animation_system_json() -> Value {
        json!({
            "layers": [{
                "id": "base", "name": "Base",
                "tracks": [{
                    "id": "track-fov", "name": "Camera FOV",
                    "target": "camera.fov_degrees",
                    "keys": [
                        {"time": 0.0, "value": {"Scalar": 45.0}},
                        {"time": 2.0, "value": {"Scalar": 30.0}}
                    ]
                }]
            }],
            "clips": [{
                "id": "clip-walk", "name": "Walk", "owner": "fox",
                "start_frame": 35, "end_frame": 200
            }],
            "strips": [{
                "id": "strip-walk", "clip_id": "clip-walk",
                "start_frame": 35, "duration_frames": 165
            }],
            "state_machines": [{
                "id": "fox-loco", "name": "Fox locomotion",
                "character": "fox", "entry": "idle",
                "states": [
                    {"id": "idle", "name": "Idle", "clip": "Survey"},
                    {"id": "walk", "name": "Walk", "clip": "Walk"}
                ],
                "transitions": [{
                    "id": "idle-walk", "from": "idle", "to": "walk",
                    "conditions": [{"parameter": "speed", "op": "Greater", "value": 0.5}],
                    "duration_frames": 10
                }]
            }],
            "parameters": [{
                "name": "speed", "kind": "Float", "default_value": 0.0,
                "keys": [{"frame": 0, "value": 0.0}, {"frame": 60, "value": 1.6}]
            }],
            "procedural": [{
                "id": "proc-bob", "kind": "Spring", "target": "fox.bob",
                "amplitude": 0.1, "frequency_hz": 2.0, "seed": 42,
                "damping": 0.4, "stiffness": 40.0
            }]
        })
    }

    /// Seeded Domain D subject manager (Wave 3 fixture):
    /// fox-dialogue + quadruped rig + IK chain + acting
    /// profile + animation/simulation/crowd state, all
    /// through real session dispatch.
    fn seeded_d_manager() -> crate::SessionManager {
        let mut mgr = manager();
        dispatch(
            &mut mgr,
            "project_open",
            json!({"path": "projects/examples/fox-dialogue"}),
        );
        dispatch(
            &mut mgr,
            "rig_template",
            json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
        );
        dispatch(
            &mut mgr,
            "rig_ik_set",
            json!({"chain": {
                "id": "plant", "kind": "FootPlant",
                "bones": ["left_upper_leg", "left_lower_leg", "left_foot"],
                "target": [0.0, 0.0, 0.0]
            }}),
        );
        let mut profile = rm_core::acting::CharacterProfile::new("fox-acting", "fox");
        profile.locomotion = Some(
            serde_json::from_value(json!({
                "idle_clip": "Survey", "walk_clip": "Walk", "run_clip": "Run",
                "speed_keys": [
                    {"frame": 0, "value": 0.0},
                    {"frame": 60, "value": 1.6},
                    {"frame": 200, "value": 1.6}
                ]
            }))
            .expect("locomotion config"),
        );
        profile.facial.channels = rm_core::acting::default_facial_channels();
        profile.facial.expression_presets = rm_core::acting::default_expression_presets();
        profile.dialogue.auto_visemes = true;
        dispatch(
            &mut mgr,
            "character_profile_set",
            json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
        );
        dispatch(
            &mut mgr,
            "animation_set",
            json!({"animation": animation_system_json()}),
        );
        dispatch(
            &mut mgr,
            "sim_set",
            json!({"simulation": {
                "cloths": [{"id": "cape", "cols": 10, "rows": 8, "pins": [[0, 0], [9, 0]]}],
                "bodies": [{"id": "crate", "mass": 2.0, "position": {"x": 0.0, "y": 1.0, "z": 0.0}}],
                "emitters": [{"id": "sparks", "rate": 120.0, "burst": 24}]
            }}),
        );
        dispatch(
            &mut mgr,
            "character_crowd_set",
            json!({"groups": [{
                "id": "herd", "character": "fox", "count": 12,
                "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
            }]}),
        );
        mgr
    }

    fn d_args(ws: u8) -> Value {
        match ws {
            1 => json!({"from_asset": true, "character": "fox"}),
            3 => json!({"template": "biped"}),
            4 => json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
            5 => json!({"frame": 30}),
            6 => json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
            7 => json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
            9 => json!({"frame": 90}),
            12 => json!({"target": "camera.fov_degrees", "fps": 24}),
            13 => json!({"frame": 90}),
            15 => json!({"frame": 30}),
            17 => json!({"profile": "standard"}),
            18 => json!({"frames": 30}),
            19 => {
                let keys: Vec<Value> = (0..=60u64)
                    .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
                    .collect();
                json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12})
            }
            _ => json!({}),
        }
    }

    /// All 40 real subjects, collected once per test process.
    fn subjects() -> &'static [Subject5] {
        static SUBJECTS: std::sync::OnceLock<Vec<Subject5>> = std::sync::OnceLock::new();
        SUBJECTS.get_or_init(|| {
            let mut out = Vec::new();
            for (index, case) in crate::adopt_c_surfaces::SURFACE_CASES.iter().enumerate() {
                let mut mgr = manager();
                if let Some(project) = case.project {
                    dispatch(&mut mgr, "project_open", json!({"path": project}));
                }
                let value = dispatch(&mut mgr, case.command, (case.args)());
                (case.check)(&value);
                let (entries, numeric) = flatten(&value);
                assert!(
                    entries.len() >= 3,
                    "{} {} subject too thin",
                    case.workstream,
                    case.command
                );
                out.push(Subject5 {
                    domain: 'C',
                    ws: (index + 1) as u8,
                    label: case.workstream,
                    name: case.name,
                    command: case.command,
                    project: case.project,
                    entries,
                    numeric,
                });
            }
            let mut mgr = seeded_d_manager();
            for spec in crate::adopt_d_wave3::SPECS {
                let value = dispatch(&mut mgr, spec.read_cmd, d_args(spec.ws));
                let (entries, numeric) = flatten(&value);
                assert!(
                    entries.len() >= 2,
                    "D{:02} {} subject too thin: {value}",
                    spec.ws,
                    spec.read_cmd
                );
                out.push(Subject5 {
                    domain: 'D',
                    ws: spec.ws,
                    label: D_LABELS[(spec.ws - 1) as usize],
                    name: spec.name,
                    command: spec.read_cmd,
                    project: Some("projects/examples/fox-dialogue"),
                    entries,
                    numeric,
                });
            }
            assert_eq!(out.len(), 40);
            out
        })
    }

    fn in_scope(domain: char, dimension: u32) -> Vec<&'static Subject5> {
        let wss = SCOPE_CD5
            .iter()
            .find(|(d, dim, _)| *d == domain && *dim == dimension)
            .map(|(_, _, wss)| *wss)
            .expect("dimension in scope");
        subjects()
            .iter()
            .filter(|s| s.domain == domain && wss.contains(&s.ws))
            .collect()
    }

    #[test]
    fn partition_exact_distinct_and_no_recount() {
        let counted = counted_ids();
        assert_eq!(counted.len(), 213, "213 counted cells");
        let counted_set: BTreeSet<&str> = counted.iter().map(String::as_str).collect();
        assert_eq!(counted_set.len(), 213, "counted ids distinct");
        let zeroed: BTreeSet<&str> = ZEROED_CD5.iter().map(|(id, _)| *id).collect();
        assert_eq!(zeroed.len(), 2);
        assert!(counted_set.is_disjoint(&zeroed));
        // Assigned dimensions already counted for every
        // workstream must not be recounted.
        for domain in ['C', 'D'] {
            for dimension in PRIOR_COUNTED_DIMENSIONS {
                for ws in ALL {
                    assert!(
                        !counted_set.contains(rm_id(domain, *ws, *dimension).as_str()),
                        "{} D{dimension} recounts a prior-counted cell",
                        rm_id(domain, *ws, *dimension)
                    );
                }
            }
        }
        // Prior-counted partials inside counted dimensions.
        for id in ["RM-4412", "RM-4462", "RM-4891", "RM-5391", "RM-5292"] {
            assert!(
                !counted_set.contains(id),
                "{id} prior-counted, not recounted"
            );
        }
        // Distinct command + subject hash per workstream
        // within each domain; every command registered.
        for domain in ['C', 'D'] {
            let mut commands = BTreeSet::new();
            let mut hashes = BTreeSet::new();
            for subject in subjects().iter().filter(|s| s.domain == domain) {
                assert!(commands.insert(subject.command), "dup {}", subject.command);
                assert!(
                    hashes.insert(subject.hash()),
                    "dup subject {}",
                    subject.label
                );
                assert!(
                    crate::registry::COMMAND_REGISTRY
                        .iter()
                        .any(|info| info.name == subject.command),
                    "{} not registered",
                    subject.command
                );
            }
            assert_eq!(commands.len(), 20);
        }
        // D45 strengthening (not counted): Wave 3 pins for
        // both domains still match the live registry.
        for pins in [
            crate::adopt_c_wave3::D45_PINS_C,
            crate::adopt_d_wave3::D45_PINS_D,
        ] {
            let problems = crate::adopt_a_surfaces::registry_compat_problems(pins);
            assert!(problems.is_empty(), "D45 pin drift: {problems:?}");
        }
    }

    #[test]
    fn d32_loopback_worker_dispatch_per_workstream() {
        let mut job_ids = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 32) {
                let result = dispatch_loopback(subject)
                    .unwrap_or_else(|e| panic!("{} D32 loopback: {e}", subject.label));
                assert_eq!(result.workstream, subject.label);
                assert_eq!(result.sha256, subject.hash());
                assert_eq!(result.entries, subject.entries.len());
                assert!(job_ids.insert(result.job_id.clone()), "dup job id");
                assert!(hashes.insert(result.sha256.clone()), "dup worker hash");
                // Tampered result is rejected by the client.
                let mut tampered = result.clone();
                tampered.sha256 = sha256_hex(b"tampered");
                assert!(verify_worker_result(subject, &tampered).is_err());
            }
        }
        assert_eq!(job_ids.len(), 40, "D32 x40 loopback jobs");
    }

    #[test]
    fn d36_opt_in_telemetry_local_sender_per_workstream() {
        let dir = std::env::temp_dir().join(format!("adopt-cd-wave5-d36-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("telemetry.jsonl");

        // Default consent is off: sender refuses, no file.
        let mut consent = TelemetryConsent::default();
        assert!(!consent.opted_in);
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 36) {
                assert!(send_telemetry_local(&consent, subject, &path).is_err());
            }
        }
        assert!(!path.exists(), "no telemetry file without consent");

        // Opt in: one allowlisted event per workstream.
        consent.opted_in = true;
        consent.consent_version = 1;
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 36) {
                send_telemetry_local(&consent, subject, &path)
                    .unwrap_or_else(|e| panic!("{} D36 send: {e}", subject.label));
            }
        }
        let text = std::fs::read_to_string(&path).expect("telemetry file");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 40, "D36 x40 events");
        let mut seen = BTreeSet::new();
        for line in lines {
            let event: Value = serde_json::from_str(line).expect("event json");
            let keys: BTreeSet<&str> = event
                .as_object()
                .expect("event object")
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                keys,
                BTreeSet::from([
                    "command",
                    "consent_version",
                    "domain",
                    "entries",
                    "event",
                    "numeric_entries",
                    "subject_sha256_prefix",
                    "workstream",
                ]),
                "allowlisted keys only: {event}"
            );
            assert_eq!(event["consent_version"], 1);
            assert!(seen.insert(format!(
                "{}:{}",
                event["domain"].as_str().unwrap_or_default(),
                event["workstream"].as_str().unwrap_or_default()
            )));
        }
        assert_eq!(seen.len(), 40, "distinct event per workstream");

        // Revocation stops the sender immediately.
        consent.opted_in = false;
        let subject = &subjects()[0];
        assert!(send_telemetry_local(&consent, subject, &path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn d42_interchange_round_trips_per_workstream() {
        // Nearest shipped example where the subject itself
        // has no project (C03/C12/C13/C15/C19).
        fn project_for(subject: &Subject5) -> &'static str {
            subject.project.unwrap_or(match subject.label {
                "C15" => "projects/examples/material-studio",
                "C19" => "projects/examples/sim-showcase",
                _ => "projects/examples/scene-graph-showcase",
            })
        }
        let mut scenes: Map<&'static str, rm_core::assets::InterchangeScene> = Map::new();
        let mut byte_hashes = BTreeSet::new();
        let mut formats = BTreeSet::new();
        let mut done = 0;
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 42) {
                let project = project_for(subject);
                let base = scenes.entry(project).or_insert_with(|| {
                    let (model, _) =
                        rm_core::Project::load(&repo_root().join(project)).expect("load project");
                    rm_core::assets::project_to_interchange(&model)
                });
                let mut scene = base.clone();
                scene.name = format!(
                    "{}-{}-{}",
                    subject.label,
                    subject.command,
                    &subject.hash()[..8]
                );
                scene
                    .metadata
                    .insert("subject_sha256".to_string(), subject.hash());
                scene
                    .metadata
                    .insert("workstream".to_string(), subject.label.to_string());
                // Subject marker: a named triangle node whose
                // placement encodes the workstream and entry
                // count, so the exported bytes are distinct
                // per workstream even where a format drops
                // scene name/metadata (OBJ).
                let marker_mesh = scene.meshes.len();
                scene.meshes.push(rm_core::assets::IxMesh {
                    name: format!("{}-{}-marker", subject.label, subject.command),
                    positions: vec![[0.0, 0.0, 0.0], [0.25, 0.0, 0.0], [0.0, 0.25, 0.0]],
                    normals: vec![],
                    uvs: vec![],
                    colors: vec![],
                    indices: vec![0, 1, 2],
                    material: None,
                    morph_targets: vec![],
                    joints: vec![],
                    weights: vec![],
                });
                scene.nodes.push(rm_core::assets::IxNode {
                    name: format!("{}-{}-marker", subject.label, subject.command),
                    parent: None,
                    translation: [
                        f32::from(subject.ws) + if subject.domain == 'D' { 100.0 } else { 0.0 },
                        subject.entries.len() as f32 / 100.0,
                        0.0,
                    ],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    scale: [1.0, 1.0, 1.0],
                    mesh: Some(marker_mesh),
                    camera: None,
                    light: None,
                    skin: None,
                    morph_weights: vec![],
                    extras: Map::new(),
                });
                let format = interchange_format(subject.ws);
                let outcome = interchange_round_trip(&scene, format)
                    .unwrap_or_else(|e| panic!("{} D42 {format} round-trip: {e}", subject.label));
                assert!(outcome.bytes > 0, "{} D42 empty export", subject.label);
                assert_eq!(
                    outcome.source_triangles, outcome.reimported_triangles,
                    "{} D42 triangles survive {format}",
                    subject.label
                );
                assert!(
                    outcome.verification["unsupported_dropped"].is_array()
                        && outcome.verification["differences"].is_array(),
                    "{} D42 named losses reported: {}",
                    subject.label,
                    outcome.verification
                );
                assert!(
                    byte_hashes.insert(outcome.bytes_sha256),
                    "{} D42 export not distinct",
                    subject.label
                );
                formats.insert(format);
                done += 1;
            }
        }
        assert_eq!(done, 39, "D42 x39 (D-WS6 prior-counted)");
        assert_eq!(formats, BTreeSet::from(["glb", "obj", "usda"]));
    }

    #[test]
    fn d41_subject_inspector_plugin_per_workstream() {
        // Temp workspace: copied fox project + the plugin
        // shipped in this module, discovered by the real
        // plugin host exactly like subtitle-lint.
        let root = std::env::temp_dir().join(format!("adopt-cd-wave5-d41-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        install_subject_inspector(&root).expect("install plugin");

        let mut config = crate::SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = crate::SessionManager::new(config).expect("manager");
        dispatch(&mut mgr, "project_open", json!({"path": "fox"}));
        let listed = dispatch(&mut mgr, "plugins_list", json!({}));
        assert!(
            listed["plugins"]
                .as_array()
                .expect("plugin list")
                .iter()
                .any(|p| p["id"] == "subject-inspector"),
            "subject-inspector discovered: {listed}"
        );

        let mut done = 0;
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 41) {
                let outcome = dispatch(
                    &mut mgr,
                    "plugin_run",
                    json!({
                        "id": "subject-inspector",
                        "args": {
                            "workstream": subject.label,
                            "command": subject.command,
                            "canonical": subject.canonical(),
                            "sha256": subject.hash(),
                        }
                    }),
                );
                let result = &outcome["result"];
                assert_eq!(result["workstream"], subject.label, "{} D41", subject.label);
                assert_eq!(result["command"], subject.command, "{} D41", subject.label);
                assert_eq!(
                    result["hash_ok"], true,
                    "{} D41 hash: {result}",
                    subject.label
                );
                assert_eq!(
                    result["entries"].as_u64().unwrap_or(0) as usize,
                    subject.entries.len(),
                    "{} D41 entries",
                    subject.label
                );
                assert_eq!(
                    result["summary_ok"], true,
                    "{} D41 scene_summary callback: {result}",
                    subject.label
                );
                assert_eq!(
                    result["write_attempt"], "denied",
                    "{} D41 write denied by capability gate: {result}",
                    subject.label
                );
                done += 1;
            }
        }
        assert_eq!(done, 38, "D41 x38 (C18/D-WS8 counted in Wave 3)");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d46_preview_cancel_alias_per_workstream() {
        use crate::adopt_a_wave3::{deprecation_warning, dispatch_deprecated};
        let mut mgr = manager();
        // The deprecated name is genuinely shipped as an
        // alias of the replacement.
        let registry = dispatch(&mut mgr, "command_registry", json!({}));
        let rows = registry["commands"].as_array().expect("registry rows");
        let alias = rows
            .iter()
            .find(|r| r["name"] == "preview_cancel")
            .expect("preview_cancel is a shipped command");
        assert!(
            alias["description"]
                .as_str()
                .is_some_and(|d| d.contains("Alias of job_cancel")),
            "registry describes preview_cancel as the legacy alias: {alias}"
        );
        assert_eq!(deprecation_warning("job_cancel"), None);

        let mut done = 0;
        for domain in ['C', 'D'] {
            for subject in in_scope(domain, 46) {
                // Distinct subject preview job per workstream.
                let job_id = format!(
                    "{}-{}-{}-preview",
                    subject.label,
                    subject.command,
                    &subject.hash()[..8]
                );
                let (warning, result) =
                    dispatch_deprecated(&mut mgr, "preview_cancel", &json!({"job_id": job_id}));
                let warning =
                    warning.unwrap_or_else(|| panic!("{} D46 deprecation warning", subject.label));
                assert!(
                    warning.contains("preview_cancel")
                        && warning.contains("job_cancel")
                        && warning.contains("0.3.0"),
                    "{} D46 warning names replacement + window: {warning}",
                    subject.label
                );
                let err = result.expect_err("unknown preview job is not_found");
                assert_eq!(err.code, "not_found", "{} D46 alias routed", subject.label);
                // Replacement: identical behaviour, no warning.
                let (warning, result) =
                    dispatch_deprecated(&mut mgr, "job_cancel", &json!({"job_id": job_id}));
                assert_eq!(warning, None, "{} D46 replacement unwarned", subject.label);
                let err = result.expect_err("unknown job is not_found");
                assert_eq!(
                    err.code, "not_found",
                    "{} D46 replacement routed",
                    subject.label
                );
                done += 1;
            }
        }
        assert_eq!(done, 40, "D46 x40");
    }

    #[test]
    fn d12_bench_report_measured_provenance_pass() {
        let mut done = 0;
        for subject in in_scope('C', 12) {
            let report = bench_report(subject);
            eprintln!("{}", report.line());
            assert_eq!(report.samples, 60, "{} D12 samples", subject.label);
            assert!(
                report.p95_ms.is_finite() && report.p95_ms >= 0.0,
                "{} D12 measured p95",
                subject.label
            );
            assert_eq!(
                report.verdict, "Pass",
                "{} D12 p95 {:.3}ms over generous {}ms ceiling",
                subject.label, report.p95_ms, report.budget_ms
            );
            assert!(
                report.provenance.starts_with("software ")
                    && report.provenance.contains("cpu=")
                    && report.provenance.contains("commit=")
                    && report
                        .provenance
                        .contains(&format!("workload=subject-state:{}", subject.command))
                    && report
                        .provenance
                        .contains("budget=generous-software-ceiling"),
                "{} D12 provenance: {}",
                subject.label,
                report.provenance
            );
            done += 1;
        }
        assert_eq!(done, 16, "D12 x16 (C09/C10 prior, C19/C20 hardware)");
    }
}
